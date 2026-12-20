# Записи 830001–831000

[По модулям](README.md) · [Предыдущий том](symbols-0830.md) · [Следующий том](symbols-0832.md)

<a id="sym-830001"></a>

## UE_AVA_TYPE_EXTERNAL

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.h, строка 11 · prototype

```
UE_AVA_TYPE_EXTERNAL(IAvaDetailsProvider)
```

[Одноимённые определения макроса](macros.md#macro-1901)

<a id="sym-830002"></a>

## UE_AVA_TYPE_EXTERNAL

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.h, строка 12 · prototype

```
UE_AVA_TYPE_EXTERNAL(IDetailKeyframeHandler)
```

[Одноимённые определения макроса](macros.md#macro-1901)

<a id="sym-830003"></a>

## FAvaDetailsExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.h, строка 17 · prototype

```
FAvaDetailsExtension::UE_AVA_INHERITS(FAvaDetailsExtension,FAvaEditorExtension,IAvaDetailsProvider,IDetailKeyframeHandler)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830004"></a>

## FAvaDetailsExtension::GetDetailsModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.h, строка 20 · prototype

```
FEditorModeTools * FAvaDetailsExtension::GetDetailsModeTools() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829993)

Комментарий исходника

```
~ Begin IAvaDetailsProvider
```

<a id="sym-830005"></a>

## FAvaDetailsExtension::GetDetailsKeyframeHandler

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.h, строка 21 · prototype

```
TSharedPtr<IDetailKeyframeHandler> FAvaDetailsExtension::GetDetailsKeyframeHandler() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829994)

<a id="sym-830006"></a>

## FAvaDetailsExtension::IsPropertyKeyingEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.h, строка 25 · prototype

```
bool FAvaDetailsExtension::IsPropertyKeyingEnabled() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829995)

Комментарий исходника

```
~ Begin IDetailKeyframeHandler
```

<a id="sym-830007"></a>

## FAvaDetailsExtension::IsPropertyKeyable

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.h, строка 26 · prototype

```
bool FAvaDetailsExtension::IsPropertyKeyable(const UClass * InObjectClass,const IPropertyHandle & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829996)

<a id="sym-830008"></a>

## FAvaDetailsExtension::OnKeyPropertyClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.h, строка 27 · prototype

```
void FAvaDetailsExtension::OnKeyPropertyClicked(const IPropertyHandle & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0830.md#sym-829997)

<a id="sym-830009"></a>

## FAvaDetailsExtension::IsPropertyAnimated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.h, строка 28 · prototype

```
bool FAvaDetailsExtension::IsPropertyAnimated(const IPropertyHandle & InPropertyHandle,UObject * InParentObject) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829998)

<a id="sym-830010"></a>

## FAvaDetailsExtension::GetPropertyKeyedStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.h, строка 29 · prototype

```
EPropertyKeyedStatus FAvaDetailsExtension::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829999)

<a id="sym-830011"></a>

## FAvaDetailsExtension::GetSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.h, строка 33 · prototype

```
TSharedPtr<ISequencer> FAvaDetailsExtension::GetSequencer() const
```

[Разбор связанной реализации](symbols-0830.md#sym-830000)

<a id="sym-830012"></a>

## FAvaCategoryHiderCustomization::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaCategoryHiderCustomization.cpp, строка 9 · function

```
void FAvaCategoryHiderCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Передаёт управление HideCategories с аргументами DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает HideCategories(DetailBuilder)
```

<a id="sym-830013"></a>

## FAvaCategoryHiderCustomization::HideCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaCategoryHiderCustomization.cpp, строка 14 · function

```
void FAvaCategoryHiderCustomization::HideCategories(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 14–33

```
16 Вызывает DetailBuilder.HideCategory("Physics")
17 Вызывает DetailBuilder.HideCategory("Collision")
18 Вызывает DetailBuilder.HideCategory("Activation")
19 Вызывает DetailBuilder.HideCategory("Cooking")
20 Вызывает DetailBuilder.HideCategory("HLOD")
21 Вызывает DetailBuilder.HideCategory("LOD")
22 Вызывает DetailBuilder.HideCategory("Navigation")
23 Вызывает DetailBuilder.HideCategory("Replication")
24 Вызывает DetailBuilder.HideCategory("Actor")
25 Вызывает DetailBuilder.HideCategory("WorldPartition")
26 Вызывает DetailBuilder.HideCategory("Input")
27 Вызывает DetailBuilder.HideCategory("AssetUserData")
28 Вызывает DetailBuilder.HideCategory("Mobile")
29 Вызывает DetailBuilder.HideCategory("RayTracing")
30 Вызывает DetailBuilder.HideCategory("DataLayers")
32 Вызывает DetailBuilder.HideCategory("Materials")
```

<a id="sym-830014"></a>

## FAvaCategoryHiderCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaCategoryHiderCustomization.h, строка 10 · function

```
TSharedRef<IDetailCustomization> FAvaCategoryHiderCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FAvaCategoryHiderCustomization>()
```

<a id="sym-830015"></a>

## FAvaCategoryHiderCustomization::~FAvaCategoryHiderCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaCategoryHiderCustomization.h, строка 15 · prototype

```
FAvaCategoryHiderCustomization::~FAvaCategoryHiderCustomization()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-830016"></a>

## FAvaCategoryHiderCustomization::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaCategoryHiderCustomization.h, строка 17 · prototype

```
void FAvaCategoryHiderCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0831.md#sym-830012)

<a id="sym-830017"></a>

## FAvaCategoryHiderCustomization::HideCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaCategoryHiderCustomization.h, строка 19 · prototype

```
void FAvaCategoryHiderCustomization::HideCategories(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0831.md#sym-830013)

<a id="sym-830018"></a>

## FAvaMeshesDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 30 · function

```
void FAvaMeshesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST с фрагментами · строки 30–321

```
32 Объявляет — TSharedRef<IPropertyHandle> MeshDatasHandle = InDetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UAvaShapeDynamicMeshBase, MeshDatas), UAvaShapeDynamicMeshBase::StaticClass() );
37 Вызывает InDetailBuilder.HideProperty(MeshDatasHandle)
39 Объявляет — TSharedRef<IPropertyHandle> UsePrimaryMaterialEverywhereHandle = InDetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UAvaShapeDynamicMeshBase, bUsePrimaryMaterialEverywhere), UAvaShapeDynamicMeshBase::StaticClass() );
44 Вызывает InDetailBuilder.HideProperty(UsePrimaryMaterialEverywhereHandle)
46 Записывает в MeshGeneratorsWeak значение InDetailBuilder.GetObjectsOfTypeBeingCustomized<UAvaShapeDynamicMeshBase>()
49 Объявляет — IDetailCategoryBuilder& ShapeCategoryBuilder = InDetailBuilder.EditCategory(FName("Shape"));
50 Объявляет — IDetailCategoryBuilder& MaterialCategoryBuilder = InDetailBuilder.EditCategory(FName("Material"));
51 Вызывает MaterialCategoryBuilder.SetSortOrder(ShapeCategoryBuilder.GetSortOrder() + 1)
54 Объявляет — TMap<int32, FName> MeshSectionNames;
55 Объявляет — bool bFirstElement = true;
56 Цикл — for (TArray<TWeakObjectPtr<UAvaShapeDynamicMeshBase>>::TIterator It(MeshGeneratorsWeak); It; ++It)
58   Если (UAvaShapeDynamicMeshBase* MeshGenerator = It->Get())
60     Если (bFirstElement)
62       Объявляет — const TArray<FName> MeshNames = MeshGenerator->GetMeshSectionNames();
63       Перебор — for (int32 Index : MeshGenerator->GetMeshesIndexes())
65         Если (MeshNames.IsValidIndex(Index))
67           Вызывает MeshSectionNames.Add(Index, MeshNames[Index])
70       Записывает в bFirstElement значение false
72     Иначе
74       Объявляет — const TSet<int32> MeshIndex = MeshGenerator->GetMeshesIndexes();
75       Цикл — for (TMap<int32, FName>::TIterator MeshIt(MeshSectionNames); MeshIt; ++MeshIt)
77         Если (!MeshIndex.Contains(MeshIt->Key))
79           Вызывает MeshIt.RemoveCurrent()
84   Иначе
86     Вызывает It.RemoveCurrent()
90 Если (!MeshGeneratorsWeak.IsEmpty() && !MeshSectionNames.IsEmpty())
92   Объявляет — TSharedPtr<IPropertyHandleMap> MapHandle = MeshDatasHandle->AsMap();
93   Вызывает check(MapHandle.IsValid())
95   Объявляет — uint32 NumSections = 0;
96   Вызывает MapHandle->GetNumElements(NumSections)
97   Цикл — for (int32 Index = 0; Index < static_cast<int32>(NumSections); ++Index)
99     Если (!MeshSectionNames.Contains(Index))
101       Переходит к следующей итерации — continue;
104     Объявляет — TSharedPtr<IPropertyHandle> MeshPropertyHandle = MapHandle->GetElement(Index);
106     Если (!MeshPropertyHandle.IsValid())
108       Переходит к следующей итерации — continue;
111     Объявляет — const FString MeshName = Index != 0 ? MeshSectionNames[Index].ToString() + TEXT(" ") : TEXT("");
114     Объявляет — TSharedPtr<IPropertyHandle> MaterialTypeHandle = MeshPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaShapeMeshData, MaterialType));
115     Вызывает check(MaterialTypeHandle.IsValid())
117     Объявляет — FString MaterialTypeName = MeshName + TEXT("Material Type");
118     Объявляет — FDetailWidgetRow& MaterialTypeRow = MaterialCategoryBuilder.AddCustomRow(FText::FromString(MaterialTypeName));
120     Операция — MaterialTypeRow.NameContent()[MaterialTypeHandle->CreatePropertyNameWidget(FText::FromString(MaterialTypeName))]
121     Операция — MaterialTypeRow.ValueContent()[MaterialTypeHandle->CreatePropertyValueWidget()]
122     Вызывает MaterialTypeRow.Visibility(MakeAttributeLambda([=]() { return MaterialTypeHandle->IsEditable() ? EVisibility::Visible : EVisibility::Hidden; }))
127     Объявляет — TSharedPtr<IPropertyHandle> MaterialHandle = MeshPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaShapeMeshData, Material));
128     Вызывает check(MaterialHandle.IsValid())
130     Объявляет — FString MaterialName = MeshName + TEXT("Material Asset");
131     Объявляет — FDetailWidgetRow& MaterialRow = MaterialCategoryBuilder.AddCustomRow(FText::FromString(MaterialName));
133     Операция — MaterialRow.NameContent() [ MaterialHandle->CreatePropertyNameWidget(FText::FromString(MaterialName)) ]
138     Операция — MaterialRow.ValueContent() [ SNew(SAvaDynamicMaterialWidget, MaterialHandle.ToSharedRef()) ]
143     Вызывает MaterialRow.Visibility(MakeAttributeLambda([MaterialHandle]() { return MaterialHandle->IsEditable() ? EVisibility::Visible : EVisibility::Hidden; }))
149     Объявляет — TSharedPtr<IPropertyHandle> ParametricMaterialHandle = MeshPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaShapeMeshData, ParametricMaterial));
150     Вызывает check(ParametricMaterialHandle.IsValid())
152     Объявляет — uint32 NumChildren = 0;
153     Вызывает ParametricMaterialHandle->GetNumChildren(NumChildren)
155     Цикл — for (uint32 ChildIdx = 0; ChildIdx < NumChildren; ChildIdx++)
157       Объявляет — TSharedPtr<IPropertyHandle> ParametricChildHandle = ParametricMaterialHandle->GetChildHandle(ChildIdx);
158       Вызывает check(ParametricChildHandle.IsValid())
160       Объявляет — TAttribute<EVisibility> VisibilityAttribute = MakeAttributeLambda([ParametricMaterialHandle, ParametricChildHandle]() { return ParametricMaterialHandle->IsEditable() ? (ParametricChildHandle->IsEditable() ? EVisibility::Visible : EVisibility::Hidden) : EVisibility::Hidden; });
165       Если (ParametricChildHandle->GetProperty() && ParametricChildHandle->GetProperty()->GetFName() == TEXT("Texture") && CanSizeToTexture())
169         Объявляет — FDetailWidgetRow& ParametricTextureRow = MaterialCategoryBuilder.AddCustomRow(ParametricChildHandle->GetPropertyDisplayName());
170         Вызывает ParametricTextureRow.PropertyHandleList({ParametricChildHandle})
171         Вызывает ParametricTextureRow.Visibility(VisibilityAttribute)
173         Операция — ParametricTextureRow.NameContent() [ ParametricChildHandle->CreatePropertyNameWidget() ]
178         Вызывает ParametricChildHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FAvaMeshesDetailCustomization::OnTexturePropertyChanged))
180         Объявляет — const FText AutoUpdateTooltip = LOCTEXT("AutoSizeToTexture.Tooltip", "EDITOR-ONLY : Auto update the size to texture modifier when this texture property changes");
182         Операция — ParametricTextureRow.ValueContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .MaxDesiredWidth(250) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ParametricChildHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(2.f, 0.f) .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SButton) .ContentPadding(1.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("SizeToTextureTooltip", "EDITOR-ONLY : Find or Add a size to texture modifier and link this texture to it")) .OnClicked(this, &FAvaMeshesDetailCustomization::OnSizeToTextureClicked) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SizeToTextureLabel", "Size to Texture")) ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Padding(1.f) .ToolTipText(AutoUpdateTooltip) .IsChecked(this, &FAvaMeshesDetailCustomization::OnIsAutoSizeToTextureChecked) .OnCheckStateChanged(this, &FAvaMeshesDetailCustomization::OnAutoSizeToTextureStateChanged) ] + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("AutoSizeToTexture.Label", "Auto Update")) .ToolTipText(AutoUpdateTooltip) ] ] ] ]
241       Иначе
243         Объявляет — IDetailPropertyRow& NewParametricRow = MaterialCategoryBuilder.AddProperty(ParametricChildHandle.ToSharedRef());
244         Объявляет — FString ParametricRowName = MeshName + ParametricChildHandle->GetPropertyDisplayName().ToString();
245         Вызывает NewParametricRow.DisplayName(FText::FromString(ParametricRowName))
246         Вызывает NewParametricRow.Visibility(VisibilityAttribute)
251     Объявляет — TSharedPtr<IPropertyHandle> UsePrimaryUVParamsHandle = MeshPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaShapeMeshData, bOverridePrimaryUVParams));
252     Вызывает check(UsePrimaryUVParamsHandle.IsValid())
254     Объявляет — FString UsePrimaryParamsName = MeshName + TEXT("Override UV");
255     Объявляет — FDetailWidgetRow& UsePrimaryUVParamsRow = MaterialCategoryBuilder.AddCustomRow(FText::FromString(UsePrimaryParamsName));
257     Операция — UsePrimaryUVParamsRow.NameContent()[UsePrimaryUVParamsHandle->CreatePropertyNameWidget(FText::FromString(UsePrimaryParamsName))]
258     Операция — UsePrimaryUVParamsRow.ValueContent()[UsePrimaryUVParamsHandle->CreatePropertyValueWidget()]
259     Вызывает UsePrimaryUVParamsRow.Visibility(MakeAttributeLambda([=]() { return UsePrimaryUVParamsHandle->IsEditable() ? EVisibility::Visible : EVisibility::Hidden; }))
264     Если (Index == 0 && MeshSectionNames.Num() > 1)
266       Вызывает MaterialCategoryBuilder.AddProperty(UsePrimaryMaterialEverywhereHandle)
270     Объявляет — TSharedPtr<IPropertyHandle> MaterialUVHandle = MeshPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaShapeMeshData, MaterialUVParams));
271     Вызывает check(MaterialUVHandle.IsValid())
273     Объявляет — IDetailPropertyRow& MaterialUVRow = MaterialCategoryBuilder.AddProperty(MaterialUVHandle.ToSharedRef());
274     Объявляет — FString MaterialUVName = MeshName + TEXT("Material UV");
275     Вызывает MaterialUVRow.DisplayName(FText::FromString(MaterialUVName))
276     Вызывает MaterialUVRow.Visibility(MakeAttributeLambda([=]() { return MaterialUVHandle->IsEditable() ? EVisibility::Visible : EVisibility::Hidden; }))
280     Если (Index < MeshSectionNames.Num())
283       Объявляет — FDetailWidgetRow& SeparatorRow = MaterialCategoryBuilder.AddCustomRow(FText::GetEmpty());
284       Операция — SeparatorRow.WholeRowContent()[ SNullWidget::NullWidget ]
289       Вызывает SeparatorRow.Visibility(MakeAttributeLambda([=]() { return UsePrimaryUVParamsHandle->IsEditable() || MaterialUVHandle->IsEditable() ? EVisibility::Visible : EVisibility::Hidden; }))
295   Объявляет — const FText ExportRowText = LOCTEXT("ExportMesh", "Export Mesh");
296   Объявляет — FDetailWidgetRow& ExportRow = ShapeCategoryBuilder.AddCustomRow(ExportRowText, /** Advanced */true);
298   Операция — ExportRow .NameContent() [ SNew(STextBlock) .Text(ExportRowText) .Font(InDetailBuilder.GetDetailFont()) ] .ValueContent() .VAlign(VAlign_Center) .MaxDesiredWidth(250) [ SNew(SButton) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("ConvertToStaticMeshTooltip", "Create a new StaticMesh asset using current geometry from this DynamicMeshComponent. Does not modify instance.")) .OnClicked(this, &FAvaMeshesDetailCustomization::OnConvertToStaticMeshClicked) .IsEnabled(this, &FAvaMeshesDetailCustomization::CanConvertToStaticMesh) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ConvertToStaticMesh", "Create Static Mesh")) ] ]
```

<a id="sym-830019"></a>

## FAvaMeshesDetailCustomization::CustomizeDetails::__anonbbb12cba0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 122 · function

```
FAvaMeshesDetailCustomization::CustomizeDetails::__anonbbb12cba0102()
```

Лямбда AST · строки 122–124

```
122 Захват лямбды — [=]
123 Возвращает MaterialTypeHandle->IsEditable() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-830020"></a>

## FAvaMeshesDetailCustomization::CustomizeDetails::__anonbbb12cba0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 144 · function

```
FAvaMeshesDetailCustomization::CustomizeDetails::__anonbbb12cba0202()
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [MaterialHandle]
145 Возвращает MaterialHandle->IsEditable() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-830021"></a>

## FAvaMeshesDetailCustomization::CustomizeDetails::__anonbbb12cba0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 161 · function

```
FAvaMeshesDetailCustomization::CustomizeDetails::__anonbbb12cba0302()
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [ParametricMaterialHandle, ParametricChildHandle]
162 Возвращает ParametricMaterialHandle->IsEditable() ? (ParametricChildHandle->IsEditable() ? EVisibility::Visible : EVisibility::Hidden) : EVisibility::Hidden
```

<a id="sym-830022"></a>

## FAvaMeshesDetailCustomization::CustomizeDetails::__anonbbb12cba0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 259 · function

```
FAvaMeshesDetailCustomization::CustomizeDetails::__anonbbb12cba0402()
```

Лямбда AST · строки 259–261

```
259 Захват лямбды — [=]
260 Возвращает UsePrimaryUVParamsHandle->IsEditable() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-830023"></a>

## FAvaMeshesDetailCustomization::CustomizeDetails::__anonbbb12cba0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 276 · function

```
FAvaMeshesDetailCustomization::CustomizeDetails::__anonbbb12cba0502()
```

Лямбда AST · строки 276–278

```
276 Захват лямбды — [=]
277 Возвращает MaterialUVHandle->IsEditable() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-830024"></a>

## FAvaMeshesDetailCustomization::CustomizeDetails::__anonbbb12cba0602

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 289 · function

```
FAvaMeshesDetailCustomization::CustomizeDetails::__anonbbb12cba0602()
```

Лямбда AST · строки 289–291

```
289 Захват лямбды — [=]
290 Возвращает UsePrimaryUVParamsHandle->IsEditable() || MaterialUVHandle->IsEditable() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-830025"></a>

## FAvaMeshesDetailCustomization::OnConvertToStaticMeshClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 323 · function

```
FReply FAvaMeshesDetailCustomization::OnConvertToStaticMeshClicked()
```

AST · строки 323–389

```
325 Если (!CanConvertToStaticMesh())
327   Возвращает FReply::Handled()
330 Объявляет — UAvaShapeDynamicMeshBase* DynMesh = MeshGeneratorsWeak[0].Get();
332 Если (!DynMesh)
334   Возвращает FReply::Handled()
338 Объявляет — FString NewNameSuggestion = TEXT("SM_MotionDesign") + DynMesh->GetMeshName();
339 Объявляет — FString PackageName = FString(TEXT("/Game/Meshes/")) + NewNameSuggestion;
340 Объявляет — FString AssetName;
342 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
343 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackageName, TEXT(""), PackageName, AssetName)
345 Объявляет — TSharedPtr<SDlgPickAssetPath> PickAssetPathWidget = SNew(SDlgPickAssetPath) .Title(LOCTEXT("ConvertToStaticMeshPickName", "Choose New StaticMesh Location")) .DefaultAssetPath(FText::FromString(PackageName));
350 Если (PickAssetPathWidget->ShowModal() != EAppReturnType::Ok)
352   Возвращает FReply::Handled()
356 Объявляет — FString UserPackageName = PickAssetPathWidget->GetFullAssetPath().ToString();
357 Объявляет — FName MeshName(*FPackageName::GetLongPackageAssetName(UserPackageName));
360 Если (MeshName == NAME_None)
363   Записывает в UserPackageName значение PackageName
364   Записывает в MeshName значение *AssetName
367 Объявляет — const UE::Geometry::FDynamicMesh3* MeshIn = DynMesh->GetShapeMeshComponent()->GetMesh();
370 Если (!MeshIn || MeshIn->TriangleCount() == 0)
372   Возвращает FReply::Handled()
376 Объявляет — UPackage* Package = CreatePackage(*UserPackageName);
377 Вызывает check(Package)
380 Объявляет — UStaticMesh* StaticMesh = NewObject<UStaticMesh>(Package, MeshName, RF_Public | RF_Standalone);
382 Если (DynMesh->ExportToStaticMesh(StaticMesh))
385   Вызывает FAssetRegistryModule::AssetCreated(StaticMesh)
388 Возвращает FReply::Handled()
```

<a id="sym-830026"></a>

## FAvaMeshesDetailCustomization::CanSizeToTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 391 · function

```
bool FAvaMeshesDetailCustomization::CanSizeToTexture() const
```

AST · строки 391–412

```
393 Объявляет — bool bAllowed = false;
395 Перебор — for (const TWeakObjectPtr<UAvaShapeDynamicMeshBase>& MeshGeneratorWeak : MeshGeneratorsWeak)
397   Если (const UAvaShapeDynamicMeshBase* MeshGenerator = MeshGeneratorWeak.Get())
399     Если (MeshGenerator->IsA<UAvaShape2DDynMeshBase>())
401       Записывает в bAllowed значение true
403     Иначе
405       Записывает в bAllowed значение false
406       Выходит из ближайшего цикла или switch — break;
411 Возвращает bAllowed
```

<a id="sym-830027"></a>

## FAvaMeshesDetailCustomization::OnSizeToTextureClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 414 · function

```
FReply FAvaMeshesDetailCustomization::OnSizeToTextureClicked()
```

AST · строки 414–427

```
416 Если (!CanSizeToTexture())
418   Возвращает FReply::Handled()
421 Перебор — for (const TWeakObjectPtr<UAvaShapeDynamicMeshBase>& MeshGeneratorWeak : MeshGeneratorsWeak)
423   Вызывает ApplySizeToTexture(MeshGeneratorWeak.Get())
426 Возвращает FReply::Handled()
```

<a id="sym-830028"></a>

## FAvaMeshesDetailCustomization::OnIsAutoSizeToTextureChecked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 429 · function

```
ECheckBoxState FAvaMeshesDetailCustomization::OnIsAutoSizeToTextureChecked() const
```

AST · строки 429–460

```
431 Объявляет — TOptional<ECheckBoxState> State;
433 Перебор — for (const TWeakObjectPtr<UAvaShapeDynamicMeshBase>& MeshGeneratorWeak : MeshGeneratorsWeak)
435   Объявляет — const UAvaShapeDynamicMeshBase* MeshGenerator = MeshGeneratorWeak.Get();
436   Если (!MeshGenerator)
438     Переходит к следующей итерации — continue;
441   Если (!MeshGenerator->IsA<UAvaShape2DDynMeshBase>())
443     Переходит к следующей итерации — continue;
446   Объявляет — const ECheckBoxState AutoState = MeshGenerator->ComponentTags.Contains(AutoUpdateTextureMetadata) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
448   Если (!State.IsSet())
450     Записывает в State значение AutoState
452   Иначе
452     Если (State.GetValue() != AutoState)
454       Записывает в State значение ECheckBoxState::Undetermined
455       Выходит из ближайшего цикла или switch — break;
459 Возвращает State.Get(ECheckBoxState::Undetermined)
```

<a id="sym-830029"></a>

## FAvaMeshesDetailCustomization::OnTexturePropertyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 462 · function

```
void FAvaMeshesDetailCustomization::OnTexturePropertyChanged()
```

AST · строки 462–490

```
465 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this](float) { for (const TWeakObjectPtr<UAvaShapeDynamicMeshBase>& MeshGeneratorWeak : MeshGeneratorsWeak) { UAvaShapeDynamicMeshBase* MeshGenerator = MeshGeneratorWeak.Get(); if (!MeshGenerator) { continue; } if (!MeshGenerator->IsA<UAvaShape2DDynMeshBase>()) { continue; } if (!MeshGenerator->ComponentTags.Contains(AutoUpdateTextureMetadata)) { continue; } ApplySizeToTexture(MeshGenerator); } return false; // Stop }))
```

<a id="sym-830030"></a>

## FAvaMeshesDetailCustomization::OnTexturePropertyChanged::__anonbbb12cba0702

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 466 · function

```
FAvaMeshesDetailCustomization::OnTexturePropertyChanged::__anonbbb12cba0702(float)
```

Лямбда AST · строки 466–489

```
465 Захват лямбды — [this]
467 Перебор — for (const TWeakObjectPtr<UAvaShapeDynamicMeshBase>& MeshGeneratorWeak : MeshGeneratorsWeak)
469   Объявляет — UAvaShapeDynamicMeshBase* MeshGenerator = MeshGeneratorWeak.Get();
470   Если (!MeshGenerator)
472     Переходит к следующей итерации — continue;
475   Если (!MeshGenerator->IsA<UAvaShape2DDynMeshBase>())
477     Переходит к следующей итерации — continue;
480   Если (!MeshGenerator->ComponentTags.Contains(AutoUpdateTextureMetadata))
482     Переходит к следующей итерации — continue;
485   Вызывает ApplySizeToTexture(MeshGenerator)
488 Возвращает false
```

<a id="sym-830031"></a>

## FAvaMeshesDetailCustomization::OnAutoSizeToTextureStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 492 · function

```
void FAvaMeshesDetailCustomization::OnAutoSizeToTextureStateChanged(ECheckBoxState InState)
```

AST · строки 492–516

```
494 Перебор — for (const TWeakObjectPtr<UAvaShapeDynamicMeshBase>& MeshGeneratorWeak : MeshGeneratorsWeak)
496   Объявляет — UAvaShapeDynamicMeshBase* MeshGenerator = MeshGeneratorWeak.Get();
497   Если (!MeshGenerator)
499     Переходит к следующей итерации — continue;
502   Если (!MeshGenerator->IsA<UAvaShape2DDynMeshBase>())
504     Переходит к следующей итерации — continue;
507   Если (InState == ECheckBoxState::Checked)
509     Вызывает MeshGenerator->ComponentTags.AddUnique(AutoUpdateTextureMetadata)
511   Иначе
513     Вызывает MeshGenerator->ComponentTags.Remove(AutoUpdateTextureMetadata)
```

<a id="sym-830032"></a>

## FAvaMeshesDetailCustomization::ApplySizeToTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 518 · function

```
void FAvaMeshesDetailCustomization::ApplySizeToTexture(UAvaShapeDynamicMeshBase * InMeshGenerator)
```

AST · строки 518–560

```
520 Если (!InMeshGenerator)
522   Завершает вызов без значения
525 Объявляет — const FAvaShapeParametricMaterial* PrimaryParametricMaterial = InMeshGenerator->GetParametricMaterialPtr(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY);
526 Если (!PrimaryParametricMaterial)
528   Завершает вызов без значения
531 Объявляет — AActor* ShapeActor = InMeshGenerator->GetShapeActor();
532 Если (!ShapeActor)
534   Завершает вызов без значения
537 Объявляет — UActorModifierCoreStack* Stack = nullptr;
538 Если (!UActorModifierCoreLibrary::FindModifierStack(ShapeActor, Stack, /** CreateIfNone */true))
540   Завершает вызов без значения
543 Объявляет — UActorModifierCoreBase* SizeToTextureModifier = UActorModifierCoreLibrary::FindModifierByClass(Stack, UAvaSizeToTextureModifier::StaticClass());
544 Если (!SizeToTextureModifier)
546   Объявляет — FActorModifierCoreInsertOperation InsertOp;
547   Записывает в InsertOp.ModifierClass значение UAvaSizeToTextureModifier::StaticClass()
548   Записывает в InsertOp.InsertPosition значение EActorModifierCoreStackPosition::After
549   Записывает в InsertOp.InsertPositionContext значение nullptr
551   Если (!UActorModifierCoreLibrary::InsertModifier(Stack, InsertOp, SizeToTextureModifier))
553     Завершает вызов без значения
557 Объявляет — UAvaSizeToTextureModifier* SizeToTextureModifierCasted = Cast<UAvaSizeToTextureModifier>(SizeToTextureModifier);
558 Вызывает SizeToTextureModifierCasted->SetTexture(PrimaryParametricMaterial->GetTexture())
559 Вызывает InMeshGenerator->SetMaterialUVMode(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY, EAvaShapeUVMode::Stretch)
```

<a id="sym-830033"></a>

## FAvaMeshesDetailCustomization::CanConvertToStaticMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.cpp, строка 562 · function

```
bool FAvaMeshesDetailCustomization::CanConvertToStaticMesh() const
```

AST · строки 562–565

```
564 Возвращает MeshGeneratorsWeak.Num() == 1 && MeshGeneratorsWeak[0].IsValid()
```

<a id="sym-830034"></a>

## FAvaMeshesDetailCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.h, строка 20 · function

```
TSharedRef<IDetailCustomization> FAvaMeshesDetailCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FAvaMeshesDetailCustomization>()
```

<a id="sym-830035"></a>

## FAvaMeshesDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.h, строка 26 · prototype

```
void FAvaMeshesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0831.md#sym-830018)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-830036"></a>

## FAvaMeshesDetailCustomization::CanConvertToStaticMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.h, строка 33 · prototype

```
bool FAvaMeshesDetailCustomization::CanConvertToStaticMesh() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830033)

Комментарий исходника

```
Enable or disable the button when selected object is not compatible
```

<a id="sym-830037"></a>

## FAvaMeshesDetailCustomization::OnConvertToStaticMeshClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.h, строка 36 · prototype

```
FReply FAvaMeshesDetailCustomization::OnConvertToStaticMeshClicked()
```

[Разбор связанной реализации](symbols-0831.md#sym-830025)

Комментарий исходника

```
Handler when the convert button is clicked
```

<a id="sym-830038"></a>

## FAvaMeshesDetailCustomization::CanSizeToTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.h, строка 38 · prototype

```
bool FAvaMeshesDetailCustomization::CanSizeToTexture() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830026)

<a id="sym-830039"></a>

## FAvaMeshesDetailCustomization::OnSizeToTextureClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.h, строка 39 · prototype

```
FReply FAvaMeshesDetailCustomization::OnSizeToTextureClicked()
```

[Разбор связанной реализации](symbols-0831.md#sym-830027)

<a id="sym-830040"></a>

## FAvaMeshesDetailCustomization::OnIsAutoSizeToTextureChecked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.h, строка 40 · prototype

```
ECheckBoxState FAvaMeshesDetailCustomization::OnIsAutoSizeToTextureChecked() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830028)

<a id="sym-830041"></a>

## FAvaMeshesDetailCustomization::OnTexturePropertyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.h, строка 41 · prototype

```
void FAvaMeshesDetailCustomization::OnTexturePropertyChanged()
```

[Разбор связанной реализации](symbols-0831.md#sym-830029)

<a id="sym-830042"></a>

## FAvaMeshesDetailCustomization::OnAutoSizeToTextureStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.h, строка 42 · prototype

```
void FAvaMeshesDetailCustomization::OnAutoSizeToTextureStateChanged(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0831.md#sym-830031)

<a id="sym-830043"></a>

## FAvaMeshesDetailCustomization::ApplySizeToTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaMeshesDetailCustomization.h, строка 43 · prototype

```
void FAvaMeshesDetailCustomization::ApplySizeToTexture(UAvaShapeDynamicMeshBase * InMeshGenerator)
```

[Разбор связанной реализации](symbols-0831.md#sym-830032)

<a id="sym-830044"></a>

## FAvaSceneSettingsCustomization::MakeDefaultInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaSceneSettingsCustomization.cpp, строка 14 · function

```
TSharedRef<IDetailCustomization> FAvaSceneSettingsCustomization::MakeDefaultInstance()
```

Возвращает результат FAvaSceneSettingsCustomization::MakeInstance с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FAvaSceneSettingsCustomization::MakeInstance(nullptr)
```

<a id="sym-830045"></a>

## FAvaSceneSettingsCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaSceneSettingsCustomization.cpp, строка 19 · function

```
TSharedRef<IDetailCustomization> FAvaSceneSettingsCustomization::MakeInstance(TWeakPtr<IAvaEditor> InEditorWeak)
```

AST · строки 19–22

```
21 Возвращает MakeShared<FAvaSceneSettingsCustomization>(InEditorWeak)
```

<a id="sym-830046"></a>

## FAvaSceneSettingsCustomization::FAvaSceneSettingsCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaSceneSettingsCustomization.cpp, строка 24 · function

```
FAvaSceneSettingsCustomization::FAvaSceneSettingsCustomization(const TWeakPtr<IAvaEditor> & InEditorWeak)
```

AST · строки 24–27

```
25 Инициализирует — : EditorWeak(InEditorWeak)
26 Пустое тело функции.
```

<a id="sym-830047"></a>

## FAvaSceneSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaSceneSettingsCustomization.cpp, строка 29 · function

```
void FAvaSceneSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 29–52

```
31 Если (TSharedPtr<IPropertyHandle> SceneRigHandle = InDetailBuilder.GetProperty(UAvaSceneSettings::GetSceneRigPropertyName()))
33   Вызывает IAvaSceneRigEditorModule::Get().CustomizeSceneRig(SceneRigHandle.ToSharedRef(), InDetailBuilder)
36 Если (TSharedPtr<IPropertyHandle> AttributesHandle = InDetailBuilder.GetProperty(UAvaSceneSettings::GetSceneAttributesPropertyName()))
38   Вызывает IAvaAttributeEditorModule::Get().CustomizeAttributes(AttributesHandle.ToSharedRef(), InDetailBuilder)
41 Если (TSharedPtr<IAvaEditor> Editor = EditorWeak.Pin())
43   Перебор — for (const TSharedRef<IAvaEditorExtension>& Extension : Editor->GetExtensions())
45     Объявляет — FName CategoryName = Extension->GetCategoryName();
46     Если (!CategoryName.IsNone())
48       Вызывает Extension->ExtendSettingsCategory(InDetailBuilder.EditCategory(CategoryName))
```

<a id="sym-830048"></a>

## FAvaSceneSettingsCustomization::MakeDefaultInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaSceneSettingsCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FAvaSceneSettingsCustomization::MakeDefaultInstance()
```

[Разбор связанной реализации](symbols-0831.md#sym-830044)

<a id="sym-830049"></a>

## FAvaSceneSettingsCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaSceneSettingsCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FAvaSceneSettingsCustomization::MakeInstance(TWeakPtr<IAvaEditor> InEditorWeak)
```

[Разбор связанной реализации](symbols-0831.md#sym-830045)

<a id="sym-830050"></a>

## FAvaSceneSettingsCustomization::FAvaSceneSettingsCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaSceneSettingsCustomization.h, строка 18 · prototype

```
FAvaSceneSettingsCustomization::FAvaSceneSettingsCustomization(const TWeakPtr<IAvaEditor> & InEditorWeak)
```

[Разбор связанной реализации](symbols-0831.md#sym-830046)

<a id="sym-830051"></a>

## FAvaSceneSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaSceneSettingsCustomization.h, строка 21 · prototype

```
void FAvaSceneSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0831.md#sym-830047)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-830052"></a>

## FAvaVectorPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 21 · function

```
void FAvaVectorPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 21–238

```
25 Записывает в VectorPropertyHandle значение StructPropertyHandle
26 Объявляет — const FString Type = StructPropertyHandle->GetProperty()->GetCPPType();
27 Записывает в bIsVector3d значение Type == "FVector"
28 Записывает в SelectedObjectNum значение VectorPropertyHandle->GetNumPerObjectValues()
30 Если (SelectedObjectNum > 0)
32   Объявляет — TArray<UObject*> OuterObjects;
33   Вызывает VectorPropertyHandle->GetOuterObjects(OuterObjects)
36   Если (OuterObjects.Num() > 0)
38     Если (UAvaEditorSubsystem* AvaEditorSubsystem = UAvaEditorSubsystem::Get(OuterObjects[0]))
40       Если (TSharedPtr<FAvaViewportExtension> ViewportExtension = AvaEditorSubsystem->FindExtension<FAvaViewportExtension>())
42         Объявляет — TArray<TSharedPtr<IAvaViewportClient>> ViewportClients = ViewportExtension->GetViewportClients();
44         Если (!ViewportClients.IsEmpty())
46           Записывает в ViewportClient значение ViewportClients[0]
54 Операция — HeaderRow.NameContent()[StructPropertyHandle->CreatePropertyNameWidget()]
57 Записывает в HeaderRow.ValueWidget.HorizontalAlignment значение EHorizontalAlignment::HAlign_Fill
58 Записывает в HeaderRow.ValueWidget.VerticalAlignment значение EVerticalAlignment::VAlign_Fill
60 Объявляет — FName RatioNone(TEXT("Ratio"));
61 Вызывает RatioNone.SetNumber(static_cast<int32>(ERatioMode::None))
62 Вызывает RatioModes.Add(RatioNone)
64 Объявляет — FName RatioXY(TEXT("Ratio"));
65 Вызывает RatioXY.SetNumber(static_cast<int32>(ERatioMode::PreserveXY))
66 Вызывает RatioModes.Add(RatioXY)
68 Если (bIsVector3d)
70   Объявляет — FName RatioXZ(TEXT("Ratio"));
71   Вызывает RatioXZ.SetNumber(static_cast<int32>(ERatioMode::PreserveXZ))
72   Вызывает RatioModes.Add(RatioXZ)
74   Объявляет — FName RatioYZ(TEXT("Ratio"));
75   Вызывает RatioYZ.SetNumber(static_cast<int32>(ERatioMode::PreserveYZ))
76   Вызывает RatioModes.Add(RatioYZ)
78   Объявляет — FName RatioXYZ(TEXT("Ratio"));
79   Вызывает RatioXYZ.SetNumber(static_cast<int32>(ERatioMode::PreserveXYZ))
80   Вызывает RatioModes.Add(RatioXYZ)
83 Объявляет — const TSharedPtr<SWidget> PreserveRatioWidget = SNew(SBox) .MinDesiredWidth(60.f) .Visibility(this, &FAvaVectorPropertyTypeCustomization::GetRatioWidgetVisibility) [ SNew(SComboBox<FName>) .ComboBoxStyle(&FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>(TEXT("ComboBox"))) .OptionsSource(&RatioModes) .HasDownArrow(false) .InitiallySelectedItem(GetRatioCurrentItem()) .ToolTipText(LOCTEXT("PreserveRatioTooltip", "Select the ratio mode to lock for the component axis")) .ContentPadding(0.f) .OnGenerateWidget(this, &FAvaVectorPropertyTypeCustomization::OnGenerateRatioWidget) .OnSelectionChanged(this, &FAvaVectorPropertyTypeCustomization::OnRatioSelectionChanged) .Content() [ OnGenerateRatioWidget(NAME_None) ] ];
102 Если (bIsVector3d)
104   Записывает в bPixelSizeProperty значение VectorPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UAvaShape3DDynMeshBase, PixelSize3D)
106   Записывает в VectorComponentPropertyHandles значение { StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FVector, X)), StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FVector, Y)), StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FVector, Z)), }
113   Если (StructPropertyHandle->HasMetaData("ClampMin"))
115     Записывает в MinVectorClamp значение FVector(StructPropertyHandle->GetFloatMetaData("ClampMin"))
118   Если (StructPropertyHandle->HasMetaData("ClampMax"))
120     Записывает в MaxVectorClamp значение FVector(StructPropertyHandle->GetFloatMetaData("ClampMax"))
123   Объявляет — float SpinDelta = 1.f;
124   Если (StructPropertyHandle->HasMetaData("Delta"))
126     Записывает в SpinDelta значение StructPropertyHandle->GetFloatMetaData("Delta")
129   Иначе
129     Если (MinVectorClamp.IsSet() && MaxVectorClamp.IsSet())
131       Записывает в SpinDelta значение (MaxVectorClamp->X - MinVectorClamp->X) / 100.f
134   Операция — HeaderRow.ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 2.f, 0.f) [ PreserveRatioWidget.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SNumericVectorInputBox3D) .Font(IDetailLayoutBuilder::GetDetailFont()) .X(this, &FAvaVectorPropertyTypeCustomization::GetVectorComponent, static_cast<uint8>(0)) // X .Y(this, &FAvaVectorPropertyTypeCustomization::GetVectorComponent, static_cast<uint8>(1)) // Y .Z(this, &FAvaVectorPropertyTypeCustomization::GetVectorComponent, static_cast<uint8>(2)) // Z .bColorAxisLabels(true) .MinVector(MinVectorClamp) .MaxVector(MaxVectorClamp) .MinSliderVector(MinVectorClamp) .MaxSliderVector(MaxVectorClamp) .OnXChanged(this, &FAvaVectorPropertyTypeCustomization::SetVectorComponent, static_cast<uint8>(0)) .OnYChanged(this, &FAvaVectorPropertyTypeCustomization::SetVectorComponent, static_cast<uint8>(1)) .OnZChanged(this, &FAvaVectorPropertyTypeCustomization::SetVectorComponent, static_cast<uint8>(2)) .OnXCommitted(this, &FAvaVectorPropertyTypeCustomization::SetVectorComponent, static_cast<uint8>(0)) .OnYCommitted(this, &FAvaVectorPropertyTypeCustomization::SetVectorComponent, static_cast<uint8>(1)) .OnZCommitted(this, &FAvaVectorPropertyTypeCustomization::SetVectorComponent, static_cast<uint8>(2)) .AllowSpin(true) .SpinDelta(SpinDelta) .IsEnabled(this, &FAvaVectorPropertyTypeCustomization::CanEditValue) .OnBeginSliderMovement(this, &FAvaVectorPropertyTypeCustomization::OnBeginSliderMovement) .OnEndSliderMovement(this, &FAvaVectorPropertyTypeCustomization::OnEndSliderMovement) ] ]
172 Иначе
174   Записывает в bPixelSizeProperty значение VectorPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UAvaShape2DDynMeshBase, PixelSize2D)
176   Записывает в VectorComponentPropertyHandles значение { StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FVector2D, X)), StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FVector2D, Y)), }
182   Если (StructPropertyHandle->HasMetaData("ClampMin"))
184     Записывает в MinVector2DClamp значение FVector2D(StructPropertyHandle->GetFloatMetaData("ClampMin"))
187   Если (StructPropertyHandle->HasMetaData("ClampMax"))
189     Записывает в MaxVector2DClamp значение FVector2D(StructPropertyHandle->GetFloatMetaData("ClampMax"))
192   Объявляет — float SpinDelta = 1.f;
193   Если (StructPropertyHandle->HasMetaData("Delta"))
195     Записывает в SpinDelta значение StructPropertyHandle->GetFloatMetaData("Delta")
198   Иначе
198     Если (MinVector2DClamp.IsSet() && MaxVector2DClamp.IsSet())
200       Записывает в SpinDelta значение (MaxVector2DClamp->X - MinVector2DClamp->X) / 100.f
203   Операция — HeaderRow.ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 2.f, 0.f) [ PreserveRatioWidget.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SNumericVectorInputBox2D) .Font(IDetailLayoutBuilder::GetDetailFont()) .X(this, &FAvaVectorPropertyTypeCustomization::GetVectorComponent, static_cast<uint8>(0)) // X .Y(this, &FAvaVectorPropertyTypeCustomization::GetVectorComponent, static_cast<uint8>(1)) // Y .bColorAxisLabels(true) .MinVector(MinVector2DClamp) .MaxVector(MaxVector2DClamp) .MinSliderVector(MinVector2DClamp) .MaxSliderVector(MaxVector2DClamp) .OnXChanged(this, &FAvaVectorPropertyTypeCustomization::SetVectorComponent, static_cast<uint8>(0)) .OnYChanged(this, &FAvaVectorPropertyTypeCustomization::SetVectorComponent, static_cast<uint8>(1)) .OnXCommitted(this, &FAvaVectorPropertyTypeCustomization::SetVectorComponent, static_cast<uint8>(0)) .OnYCommitted(this, &FAvaVectorPropertyTypeCustomization::SetVectorComponent, static_cast<uint8>(1)) .AllowSpin(true) .SpinDelta(SpinDelta) .IsEnabled(this, &FAvaVectorPropertyTypeCustomization::CanEditValue) .OnBeginSliderMovement(this, &FAvaVectorPropertyTypeCustomization::OnBeginSliderMovement) .OnEndSliderMovement(this, &FAvaVectorPropertyTypeCustomization::OnEndSliderMovement) ] ]
```

<a id="sym-830053"></a>

## FAvaVectorPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 240 · function

```
void FAvaVectorPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 240–243

```
242 Пустое тело функции.
```

<a id="sym-830054"></a>

## FAvaVectorPropertyTypeCustomization::GetRatioModeBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 245 · function

```
const FSlateBrush * FAvaVectorPropertyTypeCustomization::GetRatioModeBrush(const ERatioMode InMode) const
```

AST · строки 245–258

```
247 Если (InMode == ERatioMode::None)
249   Возвращает FAvaEditorStyle::Get().GetBrush("Icons.Unlock")
252 Если (InMode == ERatioMode::PreserveXY || InMode == ERatioMode::PreserveXZ || InMode == ERatioMode::PreserveYZ)
254   Возвращает FAvaEditorStyle::Get().GetBrush("Icons.Lock2d")
257 Возвращает FAvaEditorStyle::Get().GetBrush("Icons.Lock3d")
```

<a id="sym-830055"></a>

## FAvaVectorPropertyTypeCustomization::GetRatioModeDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 260 · function

```
FText FAvaVectorPropertyTypeCustomization::GetRatioModeDisplayText(const ERatioMode InMode) const
```

AST · строки 260–284

```
262 Объявляет — FText DisplayText = FText::GetEmpty();
264 Выбор ветви — switch (InMode)
266   Ветка ERatioMode::PreserveXY
267     Записывает в DisplayText значение FText::FromString("XY ")
268     Выходит из ближайшего цикла или switch — break;
269   Ветка ERatioMode::PreserveYZ
270     Записывает в DisplayText значение FText::FromString("YZ ")
271     Выходит из ближайшего цикла или switch — break;
272   Ветка ERatioMode::PreserveXZ
273     Записывает в DisplayText значение FText::FromString("XZ ")
274     Выходит из ближайшего цикла или switch — break;
275   Ветка ERatioMode::PreserveXYZ
276     Записывает в DisplayText значение FText::FromString("XYZ")
277     Выходит из ближайшего цикла или switch — break;
278   Ветка default
279     Записывает в DisplayText значение FText::FromString("Free")
280     Выходит из ближайшего цикла или switch — break;
283 Возвращает DisplayText
```

<a id="sym-830056"></a>

## FAvaVectorPropertyTypeCustomization::GetCurrentRatioModeBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 286 · function

```
const FSlateBrush * FAvaVectorPropertyTypeCustomization::GetCurrentRatioModeBrush() const
```

AST · строки 286–289

```
288 Возвращает GetRatioModeBrush(GetRatioModeMetadata())
```

<a id="sym-830057"></a>

## FAvaVectorPropertyTypeCustomization::GetCurrentRatioModeDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 291 · function

```
FText FAvaVectorPropertyTypeCustomization::GetCurrentRatioModeDisplayText() const
```

AST · строки 291–294

```
293 Возвращает GetRatioModeDisplayText(GetRatioModeMetadata())
```

<a id="sym-830058"></a>

## FAvaVectorPropertyTypeCustomization::GetRatioModeMetadata

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 296 · function

```
ERatioMode FAvaVectorPropertyTypeCustomization::GetRatioModeMetadata() const
```

AST · строки 296–321

```
298 Объявляет — ERatioMode RatioMode = ERatioMode::None;
300 Если (VectorPropertyHandle.IsValid() && VectorPropertyHandle->IsValidHandle())
302   Объявляет — const FString& MetadataValue = VectorPropertyHandle->GetMetaData(PropertyMetadata);
304   Если (MetadataValue.Contains(TEXT("X")))
306     Обновляет RatioMode операцией |= с ERatioMode::X
309   Если (MetadataValue.Contains(TEXT("Y")))
311     Обновляет RatioMode операцией |= с ERatioMode::Y
314   Если (bIsVector3d && MetadataValue.Contains(TEXT("Z")))
316     Обновляет RatioMode операцией |= с ERatioMode::Z
320 Возвращает RatioMode
```

<a id="sym-830059"></a>

## FAvaVectorPropertyTypeCustomization::SetRatioModeMetadata

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 323 · function

```
void FAvaVectorPropertyTypeCustomization::SetRatioModeMetadata(ERatioMode InMode) const
```

AST · строки 323–348

```
325 Если (VectorPropertyHandle.IsValid() && VectorPropertyHandle->IsValidHandle())
327   Объявляет — FProperty* VectorProperty = VectorPropertyHandle->GetProperty();
329   Объявляет — FString NewMetadataValue = TEXT("");
331   Если ((InMode & ERatioMode::X) != ERatioMode::None)
333     Обновляет NewMetadataValue операцией += с TEXT("X")
336   Если ((InMode & ERatioMode::Y) != ERatioMode::None)
338     Обновляет NewMetadataValue операцией += с TEXT("Y")
341   Если (bIsVector3d && (InMode & ERatioMode::Z) != ERatioMode::None)
343     Обновляет NewMetadataValue операцией += с TEXT("Z")
346   Вызывает VectorProperty->SetMetaData(PropertyMetadata, *NewMetadataValue)
```

<a id="sym-830060"></a>

## FAvaVectorPropertyTypeCustomization::GetRatioWidgetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 350 · function

```
EVisibility FAvaVectorPropertyTypeCustomization::GetRatioWidgetVisibility() const
```

AST · строки 350–361

```
352 Если (VectorPropertyHandle.IsValid() && VectorPropertyHandle->IsValidHandle())
355   Возвращает VectorPropertyHandle->HasMetaData(PropertyMetadata) ? EVisibility::Visible : EVisibility::Collapsed
360 Возвращает EVisibility::Collapsed
```

<a id="sym-830061"></a>

## FAvaVectorPropertyTypeCustomization::GetVectorComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 363 · function

```
TOptional<double> FAvaVectorPropertyTypeCustomization::GetVectorComponent(const uint8 InComponent) const
```

AST · строки 363–389

```
365 Если (!VectorPropertyHandle.IsValid() || SelectedObjectNum == 0)
367   Возвращает TOptional<double>()
370 Если (!VectorComponentPropertyHandles.IsValidIndex(InComponent) || !VectorComponentPropertyHandles[InComponent].IsValid())
372   Возвращает TOptional<double>()
375 Объявляет — double OutValue = 0.f;
377 Если (VectorComponentPropertyHandles[InComponent]->GetValue(OutValue) != FPropertyAccess::Success)
379   Возвращает TOptional<double>()
383 Если (bPixelSizeProperty)
385   Возвращает MeshSizeToPixelSize(OutValue)
388 Возвращает OutValue
```

<a id="sym-830062"></a>

## FAvaVectorPropertyTypeCustomization::SetVectorComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 391 · function

```
void FAvaVectorPropertyTypeCustomization::SetVectorComponent(double InNewValue,const uint8 InComponent)
```

AST · строки 391–397

```
393 Если (bMovingSlider)
395   Вызывает SetVectorComponent(InNewValue, ETextCommit::Default, InComponent)
```

<a id="sym-830063"></a>

## FAvaVectorPropertyTypeCustomization::SetVectorComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 399 · function

```
void FAvaVectorPropertyTypeCustomization::SetVectorComponent(double InNewValue,ETextCommit::Type InCommitType,const uint8 InComponent)
```

AST · строки 399–445

```
401 Объявляет — const bool bFinalCommit = InCommitType == ETextCommit::OnEnter || InCommitType == ETextCommit::OnUserMovedFocus;
402 Если (!bFinalCommit && InCommitType != ETextCommit::Default)
404   Завершает вызов без значения
406 Если (!VectorPropertyHandle.IsValid())
408   Завершает вызов без значения
411 Если ((!bIsVector3d && Begin2DValues.Num() == 0) || (bIsVector3d && Begin3DValues.Num() == 0))
414   Вызывает InitVectorValuesForRatio()
416 Если (SelectedObjectNum == 0)
418   Завершает вызов без значения
421 Записывает в LastComponentValueSet значение InComponent
422 Если (DebounceValueSet > 0 && !bFinalCommit)
424   Операция — DebounceValueSet--
425   Завершает вызов без значения
427 Записывает в DebounceValueSet значение FMath::Clamp(SelectedObjectNum > 1 ? (SelectedObjectNum * MULTI_OBJECT_DEBOUNCE) : SINGLE_OBJECT_DEBOUNCE, 0, 255)
429 Если (bPixelSizeProperty)
431   Записывает в InNewValue значение PixelSizeToMeshSize(InNewValue)
433 Если (!bMovingSlider)
435   Вызывает GEditor->BeginTransaction(VectorPropertyHandle->GetPropertyDisplayName())
438 Объявляет — const EPropertyValueSetFlags::Type Flags = bMovingSlider ? EPropertyValueSetFlags::InteractiveChange : EPropertyValueSetFlags::NotTransactable;
439 Вызывает SetComponentValue(InNewValue, InComponent, Flags)
440 Если (!bMovingSlider)
442   Вызывает GEditor->EndTransaction()
443   Вызывает ResetVectorValuesForRatio()
```

<a id="sym-830064"></a>

## FAvaVectorPropertyTypeCustomization::OnBeginSliderMovement

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 447 · function

```
void FAvaVectorPropertyTypeCustomization::OnBeginSliderMovement()
```

AST · строки 447–454

```
449 Записывает в LastComponentValueSet значение INVALID_COMPONENT_IDX
450 Записывает в DebounceValueSet значение 0
451 Вызывает InitVectorValuesForRatio()
452 Записывает в bMovingSlider значение true
453 Вызывает GEditor->BeginTransaction(VectorPropertyHandle->GetPropertyDisplayName())
```

<a id="sym-830065"></a>

## FAvaVectorPropertyTypeCustomization::OnEndSliderMovement

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 456 · function

```
void FAvaVectorPropertyTypeCustomization::OnEndSliderMovement(double InNewValue)
```

AST · строки 456–471

```
458 Записывает в DebounceValueSet значение 0
459 Записывает в bMovingSlider значение false
461 Если (LastComponentValueSet != INVALID_COMPONENT_IDX)
463   Вызывает SetVectorComponent(InNewValue, ETextCommit::OnEnter, LastComponentValueSet)
466 Цикл с условием — while(GEditor->IsTransactionActive())
468   Вызывает GEditor->EndTransaction()
470 Вызывает ResetVectorValuesForRatio()
```

<a id="sym-830066"></a>

## FAvaVectorPropertyTypeCustomization::OnGenerateRatioWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 473 · function

```
TSharedRef<SWidget> FAvaVectorPropertyTypeCustomization::OnGenerateRatioWidget(FName InRatioMode)
```

AST · строки 473–529

```
475 Объявляет — TSharedPtr<SImage> ImageWidget;
476 Объявляет — TSharedPtr<STextBlock> TextWidget;
478 Объявляет — const FVector2d ImageSize(16.f);
480 Если (InRatioMode.IsNone())
482   Записывает в ImageWidget значение SNew(SImage) .ColorAndOpacity(FAppStyle::GetSlateColor("SelectionColor")) .DesiredSizeOverride(ImageSize) .Image(this, &FAvaVectorPropertyTypeCustomization::GetCurrentRatioModeBrush)
487   Записывает в TextWidget значение SNew(STextBlock) .Justification(ETextJustify::Right) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .Text(this, &FAvaVectorPropertyTypeCustomization::GetCurrentRatioModeDisplayText)
492 Иначе
494   Объявляет — const ERatioMode RatioMode = static_cast<ERatioMode>(InRatioMode.GetNumber());
496   Записывает в ImageWidget значение SNew(SImage) .ColorAndOpacity(FAppStyle::GetSlateColor("SelectionColor")) .DesiredSizeOverride(ImageSize) .Image(GetRatioModeBrush(RatioMode))
501   Записывает в TextWidget значение SNew(STextBlock) .Justification(ETextJustify::Center) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .Text(GetRatioModeDisplayText(RatioMode))
507 Возвращает SNew(SHorizontalBox) .Visibility(EVisibility::Visible) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f) [ SNew(SScaleBox) .Visibility(EVisibility::HitTestInvisible) .Stretch(EStretch::UserSpecified) .UserSpecifiedScale(1.f) [ ImageWidget.ToSharedRef() ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(8.f, 0.f, 0.f, 0.f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Center) [ TextWidget.ToSharedRef() ]
```

<a id="sym-830067"></a>

## FAvaVectorPropertyTypeCustomization::OnRatioSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 531 · function

```
void FAvaVectorPropertyTypeCustomization::OnRatioSelectionChanged(FName InRatioMode,ESelectInfo::Type InSelectInfo) const
```

AST · строки 531–538

```
533 Если (!InRatioMode.IsNone())
535   Объявляет — const ERatioMode RatioMode = static_cast<ERatioMode>(InRatioMode.GetNumber());
536   Вызывает SetRatioModeMetadata(RatioMode)
```

<a id="sym-830068"></a>

## FAvaVectorPropertyTypeCustomization::GetRatioCurrentItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 540 · function

```
FName FAvaVectorPropertyTypeCustomization::GetRatioCurrentItem() const
```

AST · строки 540–546

```
542 Объявляет — const ERatioMode CurrentRatioMode = GetRatioModeMetadata();
543 Объявляет — FName RatioName(TEXT("Ratio"));
544 Вызывает RatioName.SetNumber(static_cast<int32>(CurrentRatioMode))
545 Возвращает RatioName
```

<a id="sym-830069"></a>

## FAvaVectorPropertyTypeCustomization::CanEditValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 548 · function

```
bool FAvaVectorPropertyTypeCustomization::CanEditValue() const
```

AST · строки 548–566

```
550 Если (!VectorPropertyHandle.IsValid())
552   Возвращает false
555 Если (bPixelSizeProperty && SelectedObjectNum > 0 && ViewportClient.IsValid())
557   Если (FAvaViewportUtils::IsValidViewportSize(ViewportClient.Pin()->GetVirtualViewportSize()))
559     Возвращает VectorPropertyHandle->IsEditable()
562   Возвращает false
565 Возвращает VectorPropertyHandle->IsEditable()
```

<a id="sym-830070"></a>

## FAvaVectorPropertyTypeCustomization::InitVectorValuesForRatio

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 568 · function

```
void FAvaVectorPropertyTypeCustomization::InitVectorValuesForRatio()
```

AST · строки 568–609

```
570 Вызывает Begin2DValues.Empty()
571 Вызывает Begin3DValues.Empty()
573 Объявляет — TArray<FString> OutValues;
574 Вызывает VectorPropertyHandle->GetPerObjectValues(OutValues)
575 Записывает в SelectedObjectNum значение VectorPropertyHandle->GetNumPerObjectValues()
577 Если (SelectedObjectNum > 0)
579   Перебор — for (const FString& Val : OutValues)
581     Если (bIsVector3d)
583       Объявляет — FVector Vector;
584       Если (Vector.InitFromString(Val))
586         Вызывает Begin3DValues.Add(Vector)
588       Иначе
590         Объявляет — TOptional<FVector> OptionalVector;
591         Вызывает Begin3DValues.Add(OptionalVector)
594     Иначе
596       Объявляет — FVector2D Vector;
597       Если (Vector.InitFromString(Val))
599         Вызывает Begin2DValues.Add(Vector)
601       Иначе
603         Объявляет — TOptional<FVector2D> OptionalVector;
604         Вызывает Begin2DValues.Add(OptionalVector)
```

<a id="sym-830071"></a>

## FAvaVectorPropertyTypeCustomization::ResetVectorValuesForRatio

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 611 · function

```
void FAvaVectorPropertyTypeCustomization::ResetVectorValuesForRatio()
```

AST · строки 611–615

```
613 Вызывает Begin2DValues.Empty()
614 Вызывает Begin3DValues.Empty()
```

<a id="sym-830072"></a>

## FAvaVectorPropertyTypeCustomization::SetComponentValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 617 · function

```
void FAvaVectorPropertyTypeCustomization::SetComponentValue(const double InNewValue,const uint8 InComponent,const EPropertyValueSetFlags::Type InFlags)
```

AST · строки 617–709

```
619 Объявляет — const ERatioMode RatioMode = GetRatioModeMetadata();
622 Объявляет — bool bPreserveRatio = false;
623 Выбор ветви — switch (InComponent)
625   Ветка 0
626     Записывает в bPreserveRatio значение ((RatioMode & ERatioMode::X) != ERatioMode::None)
627     Выходит из ближайшего цикла или switch — break;
628   Ветка 1
629     Записывает в bPreserveRatio значение ((RatioMode & ERatioMode::Y) != ERatioMode::None)
630     Выходит из ближайшего цикла или switch — break;
631   Ветка 2
632     Записывает в bPreserveRatio значение ((RatioMode & ERatioMode::Z) != ERatioMode::None)
633     Выходит из ближайшего цикла или switch — break;
634   Ветка default
635     Выходит из ближайшего цикла или switch — break;
638 Объявляет — const TArray<bool> PreserveRatios { (RatioMode & ERatioMode::X) != ERatioMode::None && bPreserveRatio, (RatioMode & ERatioMode::Y) != ERatioMode::None && bPreserveRatio, (RatioMode & ERatioMode::Z) != ERatioMode::None && bPreserveRatio };
646 Объявляет — const uint8 MaxComponentCount = bIsVector3d ? 3 : 2;
648 Объявляет — TArray<TArray<FString>> ComponentValues;
649 Вызывает ComponentValues.SetNum(MaxComponentCount)
651 Цикл — for (int32 ObjIdx = 0; ObjIdx < SelectedObjectNum; ObjIdx++)
653   Если (!bIsVector3d && !Begin2DValues.IsValidIndex(ObjIdx) && !Begin2DValues[ObjIdx].IsSet())
655     Переходит к следующей итерации — continue;
657   Если (bIsVector3d && !Begin3DValues.IsValidIndex(ObjIdx) && !Begin3DValues[ObjIdx].IsSet())
659     Переходит к следующей итерации — continue;
663   Объявляет — const double ClampedRatio = GetClampedRatioValueChange(ObjIdx, InNewValue, InComponent, PreserveRatios);
666   Цикл — for (uint8 ComponentIdx = 0; ComponentIdx < MaxComponentCount; ComponentIdx++)
669     Если (!bPreserveRatio && ComponentIdx != InComponent)
671       Переходит к следующей итерации — continue;
675     Объявляет — const double NewComponentValue = GetClampedComponentValue(ObjIdx, InNewValue, ClampedRatio, ComponentIdx, InComponent);
677     Выбор ветви — switch(ComponentIdx)
679       Ветка 0
680         Если (PreserveRatios[0] || ComponentIdx == InComponent)
682           Вызывает ComponentValues[ComponentIdx].Emplace(FString::SanitizeFloat(NewComponentValue))
684         Выходит из ближайшего цикла или switch — break;
685       Ветка 1
686         Если (PreserveRatios[1] || ComponentIdx == InComponent)
688           Вызывает ComponentValues[ComponentIdx].Emplace(FString::SanitizeFloat(NewComponentValue))
690         Выходит из ближайшего цикла или switch — break;
691       Ветка 2
692         Если (PreserveRatios[2] || ComponentIdx == InComponent)
694           Вызывает ComponentValues[ComponentIdx].Emplace(FString::SanitizeFloat(NewComponentValue))
696         Выходит из ближайшего цикла или switch — break;
697       Ветка default
697         Операция — ;
702 Цикл — for (int32 Index = 0; Index < VectorComponentPropertyHandles.Num(); Index++)
704   Если (!ComponentValues[Index].IsEmpty() && VectorComponentPropertyHandles[Index].IsValid())
706     Вызывает VectorComponentPropertyHandles[Index]->SetPerObjectValues(ComponentValues[Index], InFlags)
```

<a id="sym-830073"></a>

## FAvaVectorPropertyTypeCustomization::GetClampedRatioValueChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 711 · function

```
double FAvaVectorPropertyTypeCustomization::GetClampedRatioValueChange(const int32 InObjectIdx,const double InNewValue,const uint8 InComponent,const TArray<bool> & InPreserveRatios) const
```

AST · строки 711–786

```
713 Объявляет — double Ratio = 1;
715 Если (bIsVector3d)
717   Объявляет — FVector BeginValue = Begin3DValues[InObjectIdx].GetValue();
718   Если (BeginValue[InComponent] != 0)
720     Записывает в Ratio значение InNewValue / BeginValue[InComponent]
723   Если (MinVectorClamp.IsSet() || MaxVectorClamp.IsSet())
725     Цикл — for (int32 ComponentIdx = 0; ComponentIdx < 3; ComponentIdx++)
727       Если (InPreserveRatios[ComponentIdx] || ComponentIdx == InComponent)
729         Объявляет — const double EndValue = BeginValue[ComponentIdx] * Ratio;
730         Если (MinVectorClamp.IsSet())
732           Объявляет — const double MinValue = MinVectorClamp.GetValue()[ComponentIdx];
733           Если (EndValue < MinValue)
735             Записывает в Ratio значение MinValue / BeginValue[ComponentIdx]
738         Если (MaxVectorClamp.IsSet())
740           Объявляет — const double MaxValue = MaxVectorClamp.GetValue()[ComponentIdx];
741           Если (EndValue > MaxValue)
743             Записывает в Ratio значение MaxValue / BeginValue[ComponentIdx]
750 Иначе
752   Объявляет — FVector2D BeginValue = Begin2DValues[InObjectIdx].GetValue();
753   Если (BeginValue[InComponent] != 0)
755     Записывает в Ratio значение InNewValue / BeginValue[InComponent]
758   Если (MinVector2DClamp.IsSet() || MaxVector2DClamp.IsSet())
760     Цикл — for (int32 ComponentIdx = 0; ComponentIdx < 2; ComponentIdx++)
762       Если (InPreserveRatios[ComponentIdx] || ComponentIdx == InComponent)
764         Объявляет — const double EndValue = BeginValue[ComponentIdx] * Ratio;
765         Если (MinVector2DClamp.IsSet())
767           Объявляет — const double MinValue = MinVector2DClamp.GetValue()[ComponentIdx];
768           Если (EndValue < MinValue)
770             Записывает в Ratio значение MinValue / BeginValue[ComponentIdx]
773         Если (MaxVector2DClamp.IsSet())
775           Объявляет — const double MaxValue = MaxVector2DClamp.GetValue()[ComponentIdx];
776           Если (EndValue > MaxValue)
778             Записывает в Ratio значение MaxValue / BeginValue[ComponentIdx]
785 Возвращает Ratio
```

<a id="sym-830074"></a>

## FAvaVectorPropertyTypeCustomization::GetClampedComponentValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 788 · function

```
double FAvaVectorPropertyTypeCustomization::GetClampedComponentValue(const int32 InObjectIdx,double InNewValue,const double InRatio,const uint8 InComponentIdx,const uint8 InOriginalComponent)
```

AST · строки 788–819

```
790 Объявляет — const double OldValue = (bIsVector3d ? Begin3DValues[InObjectIdx].GetValue()[InComponentIdx] : Begin2DValues[InObjectIdx].GetValue()[InComponentIdx]);
791 Объявляет — const double SliderOriginalValue = (bIsVector3d ? Begin3DValues[InObjectIdx].GetValue()[InOriginalComponent] : Begin2DValues[InObjectIdx].GetValue()[InOriginalComponent]);
792 Если (SliderOriginalValue == 0 && OldValue == 0)
794   Если (bIsVector3d)
796     Если (MinVectorClamp.IsSet())
798       Записывает в InNewValue значение FMath::Max(InNewValue, MinVectorClamp.GetValue()[InComponentIdx])
800     Если (MaxVectorClamp.IsSet())
802       Записывает в InNewValue значение FMath::Min(InNewValue, MaxVectorClamp.GetValue()[InComponentIdx])
805   Иначе
807     Если (MinVector2DClamp.IsSet())
809       Записывает в InNewValue значение FMath::Max(InNewValue, MinVector2DClamp.GetValue()[InComponentIdx])
811     Если (MaxVector2DClamp.IsSet())
813       Записывает в InNewValue значение FMath::Min(InNewValue, MaxVector2DClamp.GetValue()[InComponentIdx])
816   Возвращает InNewValue
818 Возвращает OldValue * InRatio
```

<a id="sym-830075"></a>

## FAvaVectorPropertyTypeCustomization::MeshSizeToPixelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 821 · function

```
double FAvaVectorPropertyTypeCustomization::MeshSizeToPixelSize(double InMeshSize) const
```

AST · строки 821–834

```
823 Если (ViewportClient.IsValid())
825   Объявляет — double PixelSize;
827   Если (FAvaEditorViewportUtils::MeshSizeToPixelSize(ViewportClient.Pin().ToSharedRef(), InMeshSize, PixelSize))
829     Возвращает PixelSize
833 Возвращает InMeshSize
```

<a id="sym-830076"></a>

## FAvaVectorPropertyTypeCustomization::PixelSizeToMeshSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.cpp, строка 836 · function

```
double FAvaVectorPropertyTypeCustomization::PixelSizeToMeshSize(double InPixelSize) const
```

AST · строки 836–849

```
838 Если (ViewportClient.IsValid())
840   Объявляет — double MeshSize;
842   Если (FAvaEditorViewportUtils::PixelSizeToMeshSize(ViewportClient.Pin().ToSharedRef(), InPixelSize, MeshSize))
844     Возвращает MeshSize
848 Возвращает InPixelSize
```

<a id="sym-830077"></a>

## FAvaVectorPropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 22 · function

```
bool FAvaVectorPropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

AST · строки 22–26

```
24 Объявляет — static const FName PropertyMetaTag = TEXT("MotionDesignVectorWidget");
25 Возвращает InPropertyHandle.HasMetaData(PropertyMetaTag)
```

<a id="sym-830078"></a>

## FAvaVectorPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 55 · function

```
TSharedRef<IPropertyTypeCustomization> FAvaVectorPropertyTypeCustomization::MakeInstance()
```

AST · строки 55–58

```
57 Возвращает MakeShared<FAvaVectorPropertyTypeCustomization>()
```

<a id="sym-830079"></a>

## FAvaVectorPropertyTypeCustomization::FAvaVectorPropertyTypeCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 60 · function

```
FAvaVectorPropertyTypeCustomization::FAvaVectorPropertyTypeCustomization()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-830080"></a>

## FAvaVectorPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 65 · prototype

```
void FAvaVectorPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0831.md#sym-830052)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-830081"></a>

## FAvaVectorPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 68 · prototype

```
void FAvaVectorPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0831.md#sym-830053)

<a id="sym-830082"></a>

## FAvaVectorPropertyTypeCustomization::GetVectorComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 74 · prototype

```
TOptional<double> FAvaVectorPropertyTypeCustomization::GetVectorComponent(const uint8 InComponent) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830061)

<a id="sym-830083"></a>

## FAvaVectorPropertyTypeCustomization::SetVectorComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 75 · prototype

```
void FAvaVectorPropertyTypeCustomization::SetVectorComponent(double InNewValue,const uint8 InComponent)
```

[Разбор связанной реализации](symbols-0831.md#sym-830062)

<a id="sym-830084"></a>

## FAvaVectorPropertyTypeCustomization::SetVectorComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 76 · prototype

```
void FAvaVectorPropertyTypeCustomization::SetVectorComponent(double InNewValue,ETextCommit::Type InCommitType,const uint8 InComponent)
```

[Разбор связанной реализации](symbols-0831.md#sym-830063)

<a id="sym-830085"></a>

## FAvaVectorPropertyTypeCustomization::OnBeginSliderMovement

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 78 · prototype

```
void FAvaVectorPropertyTypeCustomization::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-0831.md#sym-830064)

<a id="sym-830086"></a>

## FAvaVectorPropertyTypeCustomization::OnEndSliderMovement

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 79 · prototype

```
void FAvaVectorPropertyTypeCustomization::OnEndSliderMovement(double InNewValue)
```

[Разбор связанной реализации](symbols-0831.md#sym-830065)

<a id="sym-830087"></a>

## FAvaVectorPropertyTypeCustomization::OnGenerateRatioWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 81 · prototype

```
TSharedRef<SWidget> FAvaVectorPropertyTypeCustomization::OnGenerateRatioWidget(FName InRatioMode)
```

[Разбор связанной реализации](symbols-0831.md#sym-830066)

<a id="sym-830088"></a>

## FAvaVectorPropertyTypeCustomization::OnRatioSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 82 · prototype

```
void FAvaVectorPropertyTypeCustomization::OnRatioSelectionChanged(FName InRatioMode,ESelectInfo::Type InSelectInfo) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830067)

<a id="sym-830089"></a>

## FAvaVectorPropertyTypeCustomization::GetRatioCurrentItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 83 · prototype

```
FName FAvaVectorPropertyTypeCustomization::GetRatioCurrentItem() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830068)

<a id="sym-830090"></a>

## FAvaVectorPropertyTypeCustomization::GetRatioWidgetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 84 · prototype

```
EVisibility FAvaVectorPropertyTypeCustomization::GetRatioWidgetVisibility() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830060)

<a id="sym-830091"></a>

## FAvaVectorPropertyTypeCustomization::GetRatioModeBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 86 · prototype

```
const FSlateBrush * FAvaVectorPropertyTypeCustomization::GetRatioModeBrush(const ERatioMode InMode) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830054)

<a id="sym-830092"></a>

## FAvaVectorPropertyTypeCustomization::GetRatioModeDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 87 · prototype

```
FText FAvaVectorPropertyTypeCustomization::GetRatioModeDisplayText(const ERatioMode InMode) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830055)

<a id="sym-830093"></a>

## FAvaVectorPropertyTypeCustomization::GetCurrentRatioModeBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 89 · prototype

```
const FSlateBrush * FAvaVectorPropertyTypeCustomization::GetCurrentRatioModeBrush() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830056)

<a id="sym-830094"></a>

## FAvaVectorPropertyTypeCustomization::GetCurrentRatioModeDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 90 · prototype

```
FText FAvaVectorPropertyTypeCustomization::GetCurrentRatioModeDisplayText() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830057)

<a id="sym-830095"></a>

## FAvaVectorPropertyTypeCustomization::GetRatioModeMetadata

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 92 · prototype

```
ERatioMode FAvaVectorPropertyTypeCustomization::GetRatioModeMetadata() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830058)

<a id="sym-830096"></a>

## FAvaVectorPropertyTypeCustomization::SetRatioModeMetadata

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 93 · prototype

```
void FAvaVectorPropertyTypeCustomization::SetRatioModeMetadata(ERatioMode InMode) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830059)

<a id="sym-830097"></a>

## FAvaVectorPropertyTypeCustomization::CanEditValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 95 · prototype

```
bool FAvaVectorPropertyTypeCustomization::CanEditValue() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830069)

<a id="sym-830098"></a>

## FAvaVectorPropertyTypeCustomization::InitVectorValuesForRatio

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 96 · prototype

```
void FAvaVectorPropertyTypeCustomization::InitVectorValuesForRatio()
```

[Разбор связанной реализации](symbols-0831.md#sym-830070)

<a id="sym-830099"></a>

## FAvaVectorPropertyTypeCustomization::ResetVectorValuesForRatio

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 97 · prototype

```
void FAvaVectorPropertyTypeCustomization::ResetVectorValuesForRatio()
```

[Разбор связанной реализации](symbols-0831.md#sym-830071)

<a id="sym-830100"></a>

## FAvaVectorPropertyTypeCustomization::SetComponentValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 99 · prototype

```
void FAvaVectorPropertyTypeCustomization::SetComponentValue(const double InNewValue,const uint8 InComponent,const EPropertyValueSetFlags::Type InFlags)
```

[Разбор связанной реализации](symbols-0831.md#sym-830072)

<a id="sym-830101"></a>

## FAvaVectorPropertyTypeCustomization::GetClampedRatioValueChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 102 · prototype

```
double FAvaVectorPropertyTypeCustomization::GetClampedRatioValueChange(const int32 InObjectIdx,const double InNewValue,const uint8 InComponent,const TArray<bool> & InPreserveRatios) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830073)

Комментарий исходника

```
get the correct clamped ratio if a component hit min/max value
```

<a id="sym-830102"></a>

## FAvaVectorPropertyTypeCustomization::GetClampedComponentValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 105 · prototype

```
double FAvaVectorPropertyTypeCustomization::GetClampedComponentValue(const int32 InObjectIdx,double InNewValue,const double InRatio,const uint8 InComponentIdx,const uint8 InOriginalComponent)
```

[Разбор связанной реализации](symbols-0831.md#sym-830074)

Комментарий исходника

```
get the new clamped value if a component original value is zero since ratio * 0 = 0
```

<a id="sym-830103"></a>

## FAvaVectorPropertyTypeCustomization::MeshSizeToPixelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 108 · prototype

```
double FAvaVectorPropertyTypeCustomization::MeshSizeToPixelSize(double InMeshSize) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830075)

Комментарий исходника

```
special case for the pixel property only available in editor
```

<a id="sym-830104"></a>

## FAvaVectorPropertyTypeCustomization::PixelSizeToMeshSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaVectorPropertyTypeCustomization.h, строка 110 · prototype

```
double FAvaVectorPropertyTypeCustomization::PixelSizeToMeshSize(double InPixelSize) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830076)

<a id="sym-830105"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 28 · function

```
TSharedRef<IPropertyTypeCustomization> FAvaViewportQualitySettingsPropertyTypeCustomization::MakeInstance()
```

AST · строки 28–31

```
30 Возвращает MakeShared<FAvaViewportQualitySettingsPropertyTypeCustomization>()
```

<a id="sym-830106"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 33 · function

```
void FAvaViewportQualitySettingsPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 33–48

```
35 Записывает в StructPropertyHandle значение InStructPropertyHandle
37 Если (InStructPropertyHandle->GetBoolMetaData(TEXT("HideHeader")))
39   Вызывает HeaderRow.Visibility(EVisibility::Collapsed)
41 Иначе
43   Операция — HeaderRow.NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-830107"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 50 · function

```
void FAvaViewportQualitySettingsPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InOutDetailBuilder,IPropertyTypeCustomizationUtils & InOutStructCustomizationUtils)
```

AST · строки 50–123

```
54 Если (InStructPropertyHandle->GetBoolMetaData(TEXT("ShowPresets")))
56   Операция — InOutDetailBuilder.AddCustomRow(LOCTEXT("Presets", "Presets")) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SComboButton) .ToolTipText(LOCTEXT("EditorSettingToolTip", "Open the Motion Design editor settings to edit viewport quality presets")) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ContentPadding(FMargin(2.f)) .HasDownArrow(false) .MenuPlacement(MenuPlacement_BelowAnchor) .OnComboBoxOpened(this, &FAvaViewportQualitySettingsPropertyTypeCustomization::OpenEditorSettings) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush(TEXT("Icons.Settings"))) ] ] + SHorizontalBox::Slot() .Padding(FMargin(3.f, 0.f, 0.f, 0.f)) [ SAssignNew(PresetsWrapBox, SWrapBox) .UseAllottedSize(true) .Orientation(Orient_Horizontal) ] ] ]
90   Вызывает RefreshPresets()
93 Объявляет — const TSharedPtr<IPropertyHandle> FeaturesProperty = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaViewportQualitySettings, Features));
94 Объявляет — const TSharedRef<FDetailArrayBuilder> FeaturesArrayBuilder = MakeShared<FDetailArrayBuilder>(FeaturesProperty.ToSharedRef(), /*InGenerateHeader*/ false, /*InDisplayResetToDefault*/ true, /*InDisplayElementNum*/ false);
96 Вызывает FeaturesArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateLambda([](TSharedRef<IPropertyHandle> InElementPropertyHandle, const int32 InArrayIndex, IDetailChildrenBuilder& InOutChildrenBuilder) { TSharedPtr<IPropertyHandle> NameProperty = InElementPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaViewportQualitySettingsFeature, Name)); TSharedPtr<IPropertyHandle> ValueProperty = InElementPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaViewportQualitySettingsFeature, bEnabled)); FString FeatureName; NameProperty->GetValue(FeatureName); FText NameText, TooltipText; FAvaViewportQualitySettings::FeatureNameAndTooltipText(FeatureName, NameText, TooltipText); InOutChildrenBuilder.AddProperty(InElementPropertyHandle) .ToolTip(TooltipText) .CustomWidget() .NameContent() [ SNew(STextBlock) .Text(NameText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ ValueProperty->CreatePropertyValueWidget(/*bDisplayDefaultPropertyButtons=*/false) ]; }))
122 Вызывает InOutDetailBuilder.AddCustomBuilder(FeaturesArrayBuilder)
```

<a id="sym-830108"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::CustomizeChildren::__anone75923a30102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 97 · function

```
FAvaViewportQualitySettingsPropertyTypeCustomization::CustomizeChildren::__anone75923a30102(TSharedRef<IPropertyHandle> InElementPropertyHandle, const int32 InArrayIndex, IDetailChildrenBuilder& InOutChildrenBuilder)
```

Лямбда AST · строки 97–120

```
96 Захват лямбды — []
98 Объявляет — TSharedPtr<IPropertyHandle> NameProperty = InElementPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaViewportQualitySettingsFeature, Name));
99 Объявляет — TSharedPtr<IPropertyHandle> ValueProperty = InElementPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaViewportQualitySettingsFeature, bEnabled));
101 Объявляет — FString FeatureName;
102 Вызывает NameProperty->GetValue(FeatureName)
104 Объявляет — FText NameText, TooltipText;
105 Вызывает FAvaViewportQualitySettings::FeatureNameAndTooltipText(FeatureName, NameText, TooltipText)
107 Операция — InOutChildrenBuilder.AddProperty(InElementPropertyHandle) .ToolTip(TooltipText) .CustomWidget() .NameContent() [ SNew(STextBlock) .Text(NameText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ ValueProperty->CreatePropertyValueWidget(/*bDisplayDefaultPropertyButtons=*/false) ]
```

<a id="sym-830109"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::RefreshPresets

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 125 · function

```
void FAvaViewportQualitySettingsPropertyTypeCustomization::RefreshPresets()
```

AST · строки 125–184

```
127 Если (!PresetsWrapBox.IsValid())
129   Завершает вызов без значения
132 Вызывает PresetsWrapBox->ClearChildren()
134 Объявляет — auto AddSlotToWrapBox = [this](const FText& InDisplayName , FOnClicked InOnClicked = FOnClicked(), const TAttribute<bool>& InIsEnabled = true) { if (!InOnClicked.IsBound()) { InOnClicked = FOnClicked::CreateSP(this, &FAvaViewportQualitySettingsPropertyTypeCustomization::HandlePresetButtonClick, InDisplayName); } PresetsWrapBox->AddSlot() [ SNew(SBox) .Padding(2.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .OnClicked(InOnClicked) .IsEnabled(InIsEnabled) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("SmallText")) .Text(InDisplayName) ] ] ]; };
159 Вызывает AddSlotToWrapBox(LOCTEXT("PresetDefaults", "Defaults") , FOnClicked::CreateSP(this, &FAvaViewportQualitySettingsPropertyTypeCustomization::HandleDefaultsButtonClick) , TAttribute<bool>::CreateSP(this, &FAvaViewportQualitySettingsPropertyTypeCustomization::IsDefaultsButtonEnabled))
163 Вызывает AddSlotToWrapBox(LOCTEXT("PresetAll", "All") , FOnClicked::CreateSP(this, &FAvaViewportQualitySettingsPropertyTypeCustomization::HandleEnableAllButtonClick) , TAttribute<bool>::CreateSP(this, &FAvaViewportQualitySettingsPropertyTypeCustomization::IsAllButtonEnabled))
167 Вызывает AddSlotToWrapBox(LOCTEXT("PresetNone", "None") , FOnClicked::CreateSP(this, &FAvaViewportQualitySettingsPropertyTypeCustomization::HandleDisableAllButtonClick) , TAttribute<bool>::CreateSP(this, &FAvaViewportQualitySettingsPropertyTypeCustomization::IsNoneButtonEnabled))
171 Операция — PresetsWrapBox->AddSlot() .Padding(5.f, 0.f) [ SNew(SSeparator) .Orientation(Orient_Vertical) ]
178 Перебор — for (const FAvaViewportQualitySettingsPreset& Preset : UAvaEditorSettings::Get()->ViewportQualitySettingsPresets)
180   Вызывает AddSlotToWrapBox(Preset.PresetName , FOnClicked() , TAttribute<bool>::CreateSP(this, &FAvaViewportQualitySettingsPropertyTypeCustomization::IsPresetButtonEnabled, Preset.PresetName))
```

<a id="sym-830110"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::RefreshPresets::__anone75923a30202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 136 · function

```
FAvaViewportQualitySettingsPropertyTypeCustomization::RefreshPresets::__anone75923a30202(const FText& InDisplayName , FOnClicked InOnClicked = FOnClicked(), const TAttribute<bool>& InIsEnabled = true)
```

Лямбда AST · строки 136–157

```
134 Захват лямбды — [this]
137 Если (!InOnClicked.IsBound())
139   Записывает в InOnClicked значение FOnClicked::CreateSP(this, &FAvaViewportQualitySettingsPropertyTypeCustomization::HandlePresetButtonClick, InDisplayName)
141 Операция — PresetsWrapBox->AddSlot() [ SNew(SBox) .Padding(2.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .OnClicked(InOnClicked) .IsEnabled(InIsEnabled) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("SmallText")) .Text(InDisplayName) ] ] ]
```

<a id="sym-830111"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::GetStructRef

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 186 · function

```
FAvaViewportQualitySettings & FAvaViewportQualitySettingsPropertyTypeCustomization::GetStructRef() const
```

Границы Ctags · строки 186–194

```
188 Вызывает check(StructPropertyHandle.IsValid())
190 Объявляет — void* OutAddress = nullptr;
191 Вызывает StructPropertyHandle->GetValueData(OutAddress)
193 Возвращает *reinterpret_cast<FAvaViewportQualitySettings*>(OutAddress)
```

<a id="sym-830112"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::HandleDefaultsButtonClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 196 · function

```
FReply FAvaViewportQualitySettingsPropertyTypeCustomization::HandleDefaultsButtonClick()
```

AST · строки 196–201

```
198 Записывает в GetStructRef() значение UAvaEditorSettings::Get()->DefaultViewportQualitySettings
200 Возвращает FReply::Handled()
```

<a id="sym-830113"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::HandleEnableAllButtonClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 203 · function

```
FReply FAvaViewportQualitySettingsPropertyTypeCustomization::HandleEnableAllButtonClick()
```

AST · строки 203–211

```
205 Перебор — for (FAvaViewportQualitySettingsFeature& Feature : GetStructRef().Features)
207   Записывает в Feature.bEnabled значение true
210 Возвращает FReply::Handled()
```

<a id="sym-830114"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::HandleDisableAllButtonClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 213 · function

```
FReply FAvaViewportQualitySettingsPropertyTypeCustomization::HandleDisableAllButtonClick()
```

AST · строки 213–221

```
215 Перебор — for (FAvaViewportQualitySettingsFeature& Feature : GetStructRef().Features)
217   Записывает в Feature.bEnabled значение false
220 Возвращает FReply::Handled()
```

<a id="sym-830115"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::HandlePresetButtonClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 223 · function

```
FReply FAvaViewportQualitySettingsPropertyTypeCustomization::HandlePresetButtonClick(const FText InPresetName)
```

AST · строки 223–240

```
225 Объявляет — UAvaEditorSettings* const EditorSettings = UAvaEditorSettings::Get();
227 Объявляет — FAvaViewportQualitySettingsPreset* const FoundPreset = EditorSettings->ViewportQualitySettingsPresets.FindByPredicate( [InPresetName](const FAvaViewportQualitySettingsPreset& InPreset) { return InPreset.PresetName.EqualTo(InPresetName); });
232 Если (!FoundPreset)
234   Возвращает FReply::Unhandled()
237 Записывает в GetStructRef() значение FoundPreset->QualitySettings
239 Возвращает FReply::Handled()
```

<a id="sym-830116"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::HandlePresetButtonClick::__anone75923a30302

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 229 · function

```
FAvaViewportQualitySettingsPropertyTypeCustomization::HandlePresetButtonClick::__anone75923a30302(const FAvaViewportQualitySettingsPreset& InPreset)
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [InPresetName]
230 Возвращает InPreset.PresetName.EqualTo(InPresetName)
```

<a id="sym-830117"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::IsDefaultsButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 242 · function

```
bool FAvaViewportQualitySettingsPropertyTypeCustomization::IsDefaultsButtonEnabled() const
```

AST · строки 242–245

```
244 Возвращает UAvaEditorSettings::Get()->DefaultViewportQualitySettings != GetStructRef()
```

<a id="sym-830118"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::IsAllButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 247 · function

```
bool FAvaViewportQualitySettingsPropertyTypeCustomization::IsAllButtonEnabled() const
```

AST · строки 247–258

```
249 Перебор — for (FAvaViewportQualitySettingsFeature& Feature : GetStructRef().Features)
251   Если (!Feature.bEnabled)
253     Возвращает true
257 Возвращает false
```

<a id="sym-830119"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::IsNoneButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 260 · function

```
bool FAvaViewportQualitySettingsPropertyTypeCustomization::IsNoneButtonEnabled() const
```

AST · строки 260–271

```
262 Перебор — for (FAvaViewportQualitySettingsFeature& Feature : GetStructRef().Features)
264   Если (Feature.bEnabled)
266     Возвращает true
270 Возвращает false
```

<a id="sym-830120"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::IsPresetButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 273 · function

```
bool FAvaViewportQualitySettingsPropertyTypeCustomization::IsPresetButtonEnabled(const FText InPresetName) const
```

AST · строки 273–286

```
275 Объявляет — const FAvaViewportQualitySettings& StructRef = GetStructRef();
277 Перебор — for (const FAvaViewportQualitySettingsPreset& Preset : UAvaEditorSettings::Get()->ViewportQualitySettingsPresets)
279   Если (Preset.PresetName.EqualTo(InPresetName))
281     Возвращает Preset.QualitySettings != StructRef
285 Возвращает true
```

<a id="sym-830121"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::OpenEditorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.cpp, строка 288 · function

```
void FAvaViewportQualitySettingsPropertyTypeCustomization::OpenEditorSettings() const
```

AST · строки 288–297

```
290 Если (ISettingsModule* const SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>(TEXT("Settings")))
292   Если (const UAvaEditorSettings* const Settings = GetDefault<UAvaEditorSettings>())
294     Вызывает SettingsModule->ShowViewer(Settings->GetContainerName(), Settings->GetCategoryName(), Settings->GetSectionName())
```

<a id="sym-830122"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAvaViewportQualitySettingsPropertyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0831.md#sym-830105)

<a id="sym-830123"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 18 · prototype

```
void FAvaViewportQualitySettingsPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0831.md#sym-830106)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-830124"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 19 · prototype

```
void FAvaViewportQualitySettingsPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & DetailBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0831.md#sym-830107)

<a id="sym-830125"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::RefreshPresets

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 23 · prototype

```
void FAvaViewportQualitySettingsPropertyTypeCustomization::RefreshPresets()
```

[Разбор связанной реализации](symbols-0831.md#sym-830109)

<a id="sym-830126"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::GetStructRef

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 25 · prototype

```
FAvaViewportQualitySettings & FAvaViewportQualitySettingsPropertyTypeCustomization::GetStructRef() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830111)

<a id="sym-830127"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::HandleDefaultsButtonClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 27 · prototype

```
FReply FAvaViewportQualitySettingsPropertyTypeCustomization::HandleDefaultsButtonClick()
```

[Разбор связанной реализации](symbols-0831.md#sym-830112)

<a id="sym-830128"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::HandleEnableAllButtonClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 28 · prototype

```
FReply FAvaViewportQualitySettingsPropertyTypeCustomization::HandleEnableAllButtonClick()
```

[Разбор связанной реализации](symbols-0831.md#sym-830113)

<a id="sym-830129"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::HandleDisableAllButtonClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 29 · prototype

```
FReply FAvaViewportQualitySettingsPropertyTypeCustomization::HandleDisableAllButtonClick()
```

[Разбор связанной реализации](symbols-0831.md#sym-830114)

<a id="sym-830130"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::HandlePresetButtonClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 30 · prototype

```
FReply FAvaViewportQualitySettingsPropertyTypeCustomization::HandlePresetButtonClick(const FText InPresetName)
```

[Разбор связанной реализации](symbols-0831.md#sym-830115)

<a id="sym-830131"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::IsDefaultsButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 32 · prototype

```
bool FAvaViewportQualitySettingsPropertyTypeCustomization::IsDefaultsButtonEnabled() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830117)

<a id="sym-830132"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::IsAllButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 33 · prototype

```
bool FAvaViewportQualitySettingsPropertyTypeCustomization::IsAllButtonEnabled() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830118)

<a id="sym-830133"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::IsNoneButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 34 · prototype

```
bool FAvaViewportQualitySettingsPropertyTypeCustomization::IsNoneButtonEnabled() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830119)

<a id="sym-830134"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::IsPresetButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 35 · prototype

```
bool FAvaViewportQualitySettingsPropertyTypeCustomization::IsPresetButtonEnabled(const FText InPresetName) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830120)

<a id="sym-830135"></a>

## FAvaViewportQualitySettingsPropertyTypeCustomization::OpenEditorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Customizations/AvaViewportQualitySettingsPropertyTypeCustomization.h, строка 37 · prototype

```
void FAvaViewportQualitySettingsPropertyTypeCustomization::OpenEditorSettings() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830121)

<a id="sym-830136"></a>

## IAvaDetailsProvider::GetDetailsModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/IAvaDetailsProvider.h, строка 13 · prototype

```
FEditorModeTools * IAvaDetailsProvider::GetDetailsModeTools() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-830137"></a>

## IAvaDetailsProvider::GetDetailsKeyframeHandler

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/IAvaDetailsProvider.h, строка 15 · prototype

```
TSharedPtr<IDetailKeyframeHandler> IAvaDetailsProvider::GetDetailsKeyframeHandler() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-830138"></a>

## SAvaDynamicMaterialWidget::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.cpp, строка 19 · function

```
void SAvaDynamicMaterialWidget::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 19–77

```
21 Записывает в PropertyHandle значение InPropertyHandle
23 Объявляет — TArray<UObject*> OuterObjects;
24 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
26 Если (OuterObjects.IsEmpty())
28   Завершает вызов без значения
31 Объявляет — UObject* Value = nullptr;
32 Вызывает InPropertyHandle->GetValue(Value)
34 Объявляет — UDynamicMaterialInstance* Instance = GetDynamicMaterialInstance();
37 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(10.f, 5.f, 10.f, 5.f) [ SNew(SObjectPropertyEntryBox) .Visibility(this, &SAvaDynamicMaterialWidget::GetPickerVisibility) .AllowClear(true) .AllowedClass(UMaterialInterface::StaticClass()) .DisplayBrowse(true) .DisplayThumbnail(true) .DisplayCompactSize(false) .DisplayUseSelected(true) .EnableContentPicker(true) .ThumbnailPool(UThumbnailManager::Get().GetSharedThumbnailPool()) .ObjectPath(this, &SAvaDynamicMaterialWidget::GetAssetPath) .OnObjectChanged(this, &SAvaDynamicMaterialWidget::OnAssetChanged) ] + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(10.f, 5.f, 10.f, 5.f) .AutoHeight() [ SNew(SButton) .Visibility(this, &SAvaDynamicMaterialWidget::GetButtonVisibility) .OnClicked(this, &SAvaDynamicMaterialWidget::OnButtonClicked) .Content() [ SNew(STextBlock) .Text(LOCTEXT("OpenMaterialDesigner", "Edit with Material Designer")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] ]
```

<a id="sym-830139"></a>

## SAvaDynamicMaterialWidget::GetAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.cpp, строка 79 · function

```
UObject * SAvaDynamicMaterialWidget::GetAsset() const
```

AST · строки 79–93

```
81 Объявляет — TArray<UObject*> OuterObjects;
82 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
84 Если (OuterObjects.IsEmpty())
86   Возвращает nullptr
89 Объявляет — UObject* Value = nullptr;
90 Вызывает PropertyHandle->GetValue(Value)
92 Возвращает Value
```

<a id="sym-830140"></a>

## SAvaDynamicMaterialWidget::GetDynamicMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.cpp, строка 95 · function

```
UDynamicMaterialInstance * SAvaDynamicMaterialWidget::GetDynamicMaterialInstance() const
```

AST · строки 95–98

```
97 Возвращает Cast<UDynamicMaterialInstance>(GetAsset())
```

<a id="sym-830141"></a>

## SAvaDynamicMaterialWidget::SetAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.cpp, строка 100 · function

```
void SAvaDynamicMaterialWidget::SetAsset(UObject * NewAsset)
```

AST · строки 100–111

```
102 Объявляет — TArray<UObject*> OuterObjects;
103 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
105 Если (OuterObjects.IsEmpty())
107   Завершает вызов без значения
110 Вызывает PropertyHandle->SetValueFromFormattedString(NewAsset ? NewAsset->GetPathName() : "")
```

<a id="sym-830142"></a>

## SAvaDynamicMaterialWidget::SetDynamicMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.cpp, строка 113 · function

```
void SAvaDynamicMaterialWidget::SetDynamicMaterialInstance(UDynamicMaterialInstance * NewInstance)
```

Передаёт управление SetAsset с аргументами NewInstance. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает SetAsset(NewInstance)
```

<a id="sym-830143"></a>

## SAvaDynamicMaterialWidget::GetPickerVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.cpp, строка 118 · function

```
EVisibility SAvaDynamicMaterialWidget::GetPickerVisibility() const
```

AST · строки 118–126

```
120 Если (GetDynamicMaterialInstance())
122   Возвращает EVisibility::Collapsed
125 Возвращает EVisibility::Visible
```

<a id="sym-830144"></a>

## SAvaDynamicMaterialWidget::GetButtonVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.cpp, строка 128 · function

```
EVisibility SAvaDynamicMaterialWidget::GetButtonVisibility() const
```

AST · строки 128–136

```
130 Если (GetDynamicMaterialInstance())
132   Возвращает EVisibility::Visible
135 Возвращает EVisibility::Collapsed
```

<a id="sym-830145"></a>

## SAvaDynamicMaterialWidget::OnButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.cpp, строка 138 · function

```
FReply SAvaDynamicMaterialWidget::OnButtonClicked()
```

AST · строки 138–146

```
140 Если (GetDynamicMaterialInstance())
142   Возвращает OpenDynamicMaterialInstanceTab()
145 Возвращает CreateDynamicMaterialInstance()
```

<a id="sym-830146"></a>

## SAvaDynamicMaterialWidget::CreateDynamicMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.cpp, строка 148 · function

```
FReply SAvaDynamicMaterialWidget::CreateDynamicMaterialInstance()
```

AST · строки 148–181

```
150 Объявляет — UDynamicMaterialInstance* Instance = GetDynamicMaterialInstance();
153 Если (Instance)
155   Возвращает FReply::Unhandled()
158 Объявляет — TArray<UObject*> OuterObjects;
159 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
161 Если (OuterObjects.IsEmpty())
163   Возвращает FReply::Unhandled()
166 Объявляет — UDynamicMaterialInstanceFactory* DynamicMaterialInstanceFactory = NewObject<UDynamicMaterialInstanceFactory>();
167 Вызывает check(DynamicMaterialInstanceFactory)
169 Объявляет — UDynamicMaterialInstance* NewInstance = Cast<UDynamicMaterialInstance>(DynamicMaterialInstanceFactory->FactoryCreateNew( UDynamicMaterialInstance::StaticClass(), OuterObjects[0], "DynamicMaterialInstance", RF_Transactional, nullptr, GWarn ));
178 Вызывает PropertyHandle->SetValueFromFormattedString(NewInstance->GetPathName())
180 Возвращает OpenDynamicMaterialInstanceTab()
```

<a id="sym-830147"></a>

## SAvaDynamicMaterialWidget::ClearDynamicMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.cpp, строка 183 · function

```
FReply SAvaDynamicMaterialWidget::ClearDynamicMaterialInstance()
```

AST · строки 183–196

```
185 Объявляет — UDynamicMaterialInstance* Instance = GetDynamicMaterialInstance();
188 Если (!Instance)
190   Возвращает FReply::Unhandled()
193 Вызывает SetDynamicMaterialInstance(nullptr)
195 Возвращает FReply::Handled()
```

<a id="sym-830148"></a>

## SAvaDynamicMaterialWidget::OpenDynamicMaterialInstanceTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.cpp, строка 198 · function

```
FReply SAvaDynamicMaterialWidget::OpenDynamicMaterialInstanceTab()
```

AST · строки 198–250

```
200 Объявляет — UDynamicMaterialInstance* Instance = GetDynamicMaterialInstance();
203 Если (!Instance)
205   Возвращает FReply::Unhandled()
208 Объявляет — const IDynamicMaterialEditorModule& MaterialDesignerModule = IDynamicMaterialEditorModule::Get();
209 Объявляет — constexpr bool bInvokeTab = true;
211 Объявляет — TArray<UObject*> Outers;
212 Вызывает PropertyHandle->GetOuterObjects(Outers)
214 Если (Outers.Num() == 0)
216   Вызывает MaterialDesignerModule.OpenMaterialModel(Instance->GetMaterialModelBase(), nullptr, bInvokeTab)
217   Возвращает FReply::Handled()
220 Объявляет — UWorld* OuterWorld = Outers[0]->GetWorld();
221 Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Outers[0]);
223 Если (!PrimitiveComponent)
225   Если (UAvaShapeDynamicMeshBase* ShapeMesh = Cast<UAvaShapeDynamicMeshBase>(Outers[0]))
227     Записывает в PrimitiveComponent значение ShapeMesh->GetShapeMeshComponent()
230   Если (!PrimitiveComponent)
232     Вызывает MaterialDesignerModule.OpenMaterialModel(Instance->GetMaterialModelBase(), nullptr, bInvokeTab)
233     Возвращает FReply::Handled()
237 Объявляет — const int32 NumMaterials = PrimitiveComponent->GetNumMaterials();
239 Цикл — for (int32 Index = 0; Index < NumMaterials; ++Index)
241   Если (PrimitiveComponent->GetMaterial(Index) == Instance)
243     Вызывает MaterialDesignerModule.OpenMaterialObjectProperty({PrimitiveComponent, Index}, OuterWorld, bInvokeTab)
244     Возвращает FReply::Handled()
248 Вызывает MaterialDesignerModule.OpenMaterialModel(Instance->GetMaterialModelBase(), OuterWorld, bInvokeTab)
249 Возвращает FReply::Handled()
```

<a id="sym-830149"></a>

## SAvaDynamicMaterialWidget::GetAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.cpp, строка 252 · function

```
FString SAvaDynamicMaterialWidget::GetAssetPath() const
```

AST · строки 252–257

```
254 Объявляет — UObject* Asset = GetAsset();
256 Возвращает Asset ? Asset->GetPathName() : ""
```

<a id="sym-830150"></a>

## SAvaDynamicMaterialWidget::OnAssetChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.cpp, строка 259 · function

```
void SAvaDynamicMaterialWidget::OnAssetChanged(const FAssetData & AssetData)
```

AST · строки 259–262

```
261 Вызывает SetAsset(AssetData.GetAsset())
```

<a id="sym-830151"></a>

## SAvaDynamicMaterialWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 15 · function

```
SAvaDynamicMaterialWidget::SLATE_BEGIN_ARGS(SAvaDynamicMaterialWidget)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-830152"></a>

## SAvaDynamicMaterialWidget::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 16 · prototype

```
SAvaDynamicMaterialWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-830153"></a>

## SAvaDynamicMaterialWidget::GetAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 23 · prototype

```
UObject * SAvaDynamicMaterialWidget::GetAsset() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830139)

<a id="sym-830154"></a>

## SAvaDynamicMaterialWidget::SetAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 24 · prototype

```
void SAvaDynamicMaterialWidget::SetAsset(UObject * NewAsset)
```

[Разбор связанной реализации](symbols-0831.md#sym-830141)

<a id="sym-830155"></a>

## SAvaDynamicMaterialWidget::GetDynamicMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 26 · prototype

```
UDynamicMaterialInstance * SAvaDynamicMaterialWidget::GetDynamicMaterialInstance() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830140)

<a id="sym-830156"></a>

## SAvaDynamicMaterialWidget::SetDynamicMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 27 · prototype

```
void SAvaDynamicMaterialWidget::SetDynamicMaterialInstance(UDynamicMaterialInstance * NewInstance)
```

[Разбор связанной реализации](symbols-0831.md#sym-830142)

<a id="sym-830157"></a>

## SAvaDynamicMaterialWidget::OnButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 29 · prototype

```
FReply SAvaDynamicMaterialWidget::OnButtonClicked()
```

[Разбор связанной реализации](symbols-0831.md#sym-830145)

<a id="sym-830158"></a>

## SAvaDynamicMaterialWidget::CreateDynamicMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 30 · prototype

```
FReply SAvaDynamicMaterialWidget::CreateDynamicMaterialInstance()
```

[Разбор связанной реализации](symbols-0831.md#sym-830146)

<a id="sym-830159"></a>

## SAvaDynamicMaterialWidget::ClearDynamicMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 31 · prototype

```
FReply SAvaDynamicMaterialWidget::ClearDynamicMaterialInstance()
```

[Разбор связанной реализации](symbols-0831.md#sym-830147)

<a id="sym-830160"></a>

## SAvaDynamicMaterialWidget::OpenDynamicMaterialInstanceTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 32 · prototype

```
FReply SAvaDynamicMaterialWidget::OpenDynamicMaterialInstanceTab()
```

[Разбор связанной реализации](symbols-0831.md#sym-830148)

<a id="sym-830161"></a>

## SAvaDynamicMaterialWidget::GetButtonVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 34 · prototype

```
EVisibility SAvaDynamicMaterialWidget::GetButtonVisibility() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830144)

<a id="sym-830162"></a>

## SAvaDynamicMaterialWidget::GetPickerVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 35 · prototype

```
EVisibility SAvaDynamicMaterialWidget::GetPickerVisibility() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830143)

<a id="sym-830163"></a>

## SAvaDynamicMaterialWidget::GetAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 36 · prototype

```
FString SAvaDynamicMaterialWidget::GetAssetPath() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830149)

<a id="sym-830164"></a>

## SAvaDynamicMaterialWidget::OnAssetChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/Widgets/SAvaDynamicMaterialWidget.h, строка 37 · prototype

```
void SAvaDynamicMaterialWidget::OnAssetChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0831.md#sym-830150)

<a id="sym-830165"></a>

## FAvaEditorProvider::GetSceneObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/EditorProvider/AvaEditorProvider.cpp, строка 10 · function

```
UObject * FAvaEditorProvider::GetSceneObject(UWorld * InWorld,EAvaEditorObjectQueryType InQueryType)
```

AST · строки 10–27

```
12 Если (!InWorld)
14   Возвращает nullptr
17 Объявляет — ULevel* SceneLevel = InWorld->PersistentLevel;
19 Объявляет — const UAvaEditorSettings* EditorSettings = UAvaEditorSettings::Get();
20 Если (EditorSettings && EditorSettings->bEnableLevelContextSwitching)
22   Записывает в SceneLevel значение InWorld->GetCurrentLevel()
25 Объявляет — const bool bCreateSceneIfNotFound = InQueryType == EAvaEditorObjectQueryType::CreateIfNotFound;
26 Возвращает AAvaScene::GetScene(SceneLevel, bCreateSceneIfNotFound)
```

<a id="sym-830166"></a>

## FAvaEditorProvider::ShouldAutoActivateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/EditorProvider/AvaEditorProvider.cpp, строка 29 · function

```
bool FAvaEditorProvider::ShouldAutoActivateScene(UObject * InSceneObject) const
```

AST · строки 29–36

```
31 Если (AAvaScene* Scene = Cast<AAvaScene>(InSceneObject))
33   Возвращает Scene->ShouldAutoStartMode()
35 Возвращает IAvaEditorProvider::ShouldAutoActivateScene(InSceneObject)
```

<a id="sym-830167"></a>

## FAvaEditorProvider::SetAutoActivateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/EditorProvider/AvaEditorProvider.cpp, строка 38 · function

```
void FAvaEditorProvider::SetAutoActivateScene(UObject * InSceneObject,bool bInAutoActivateScene) const
```

AST · строки 38–45

```
40 Если (AAvaScene* Scene = Cast<AAvaScene>(InSceneObject))
42   Вызывает Scene->Modify()
43   Вызывает Scene->SetAutoStartMode(bInAutoActivateScene)
```

<a id="sym-830168"></a>

## FAvaEditorProvider::GetActorsToEdit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/EditorProvider/AvaEditorProvider.cpp, строка 47 · function

```
void FAvaEditorProvider::GetActorsToEdit(TArray<AActor * > & InOutActorsToEdit) const
```

Передаёт управление FAvaEditorActorUtils::GetActorsToEdit с аргументами InOutActorsToEdit. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает FAvaEditorActorUtils::GetActorsToEdit(InOutActorsToEdit)
```

<a id="sym-830169"></a>

## FAvaEditorProvider::OnSceneActivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/EditorProvider/AvaEditorProvider.cpp, строка 52 · function

```
void FAvaEditorProvider::OnSceneActivated()
```

Передаёт управление AAvaScene::NotifySceneEvent с аргументами AAvaScene::ESceneAction::Activated. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает AAvaScene::NotifySceneEvent(AAvaScene::ESceneAction::Activated)
```

<a id="sym-830170"></a>

## FAvaEditorProvider::OnSceneDeactivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/EditorProvider/AvaEditorProvider.cpp, строка 57 · function

```
void FAvaEditorProvider::OnSceneDeactivated()
```

Передаёт управление AAvaScene::NotifySceneEvent с аргументами AAvaScene::ESceneAction::Deactivated. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает AAvaScene::NotifySceneEvent(AAvaScene::ESceneAction::Deactivated)
```

<a id="sym-830171"></a>

## FAvaEditorProvider::GetSceneObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/EditorProvider/AvaEditorProvider.h, строка 12 · prototype

```
UObject * FAvaEditorProvider::GetSceneObject(UWorld * InWorld,EAvaEditorObjectQueryType InQueryType)
```

[Разбор связанной реализации](symbols-0831.md#sym-830165)

Комментарий исходника

```
~ Begin IAvaEditorProvider
```

<a id="sym-830172"></a>

## FAvaEditorProvider::ShouldAutoActivateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/EditorProvider/AvaEditorProvider.h, строка 13 · prototype

```
bool FAvaEditorProvider::ShouldAutoActivateScene(UObject * InSceneObject) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830166)

<a id="sym-830173"></a>

## FAvaEditorProvider::SetAutoActivateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/EditorProvider/AvaEditorProvider.h, строка 14 · prototype

```
void FAvaEditorProvider::SetAutoActivateScene(UObject * InSceneObject,bool bInAutoActivateScene) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830167)

<a id="sym-830174"></a>

## FAvaEditorProvider::GetActorsToEdit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/EditorProvider/AvaEditorProvider.h, строка 15 · prototype

```
void FAvaEditorProvider::GetActorsToEdit(TArray<AActor * > & InOutActorsToEdit) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830168)

<a id="sym-830175"></a>

## FAvaEditorProvider::OnSceneActivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/EditorProvider/AvaEditorProvider.h, строка 16 · prototype

```
void FAvaEditorProvider::OnSceneActivated()
```

[Разбор связанной реализации](symbols-0831.md#sym-830169)

<a id="sym-830176"></a>

## FAvaEditorProvider::OnSceneDeactivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/EditorProvider/AvaEditorProvider.h, строка 17 · prototype

```
void FAvaEditorProvider::OnSceneDeactivated()
```

[Разбор связанной реализации](symbols-0831.md#sym-830170)

<a id="sym-830177"></a>

## UAvaCameraActorTool::UAvaCameraActorTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaCameraActorTool.cpp, строка 9 · function

```
UAvaCameraActorTool::UAvaCameraActorTool()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-830178"></a>

## UAvaCameraActorTool::DefaultAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaCameraActorTool.cpp, строка 13 · function

```
void UAvaCameraActorTool::DefaultAction()
```

AST · строки 13–38

```
15 Вызывает Super::DefaultAction()
17 Если (IsValid(SpawnedActor))
19   Если (IToolsContextQueriesAPI* ContextAPI = GetToolManager()->GetContextQueriesAPI())
21     Если (UWorld* World = ContextAPI->GetCurrentEditingWorld())
23       Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAvaViewportClient(GetViewport(EAvaViewportStatus::Focused)))
25         Если (const FEditorViewportClient* EditorViewportClient = AvaViewportClient->AsEditorViewportClient())
27           Объявляет — const FViewportCameraTransform ViewTransform = EditorViewportClient->GetViewTransform();
29           Вызывает SpawnedActor->SetActorLocationAndRotation( ViewTransform.GetLocation(), ViewTransform.GetRotation() )
```

<a id="sym-830179"></a>

## UAvaCameraActorTool::UAvaCameraActorTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaCameraActorTool.h, строка 14 · prototype

```
UAvaCameraActorTool::UAvaCameraActorTool()
```

[Разбор связанной реализации](symbols-0831.md#sym-830177)

<a id="sym-830180"></a>

## UAvaCameraActorTool::DefaultAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaCameraActorTool.h, строка 18 · prototype

```
void UAvaCameraActorTool::DefaultAction()
```

[Разбор связанной реализации](symbols-0831.md#sym-830178)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-830181"></a>

## FAvaInteractiveToolsExtension::~FAvaInteractiveToolsExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.cpp, строка 31 · function

```
FAvaInteractiveToolsExtension::~FAvaInteractiveToolsExtension()
```

Передаёт управление UnregisterToolDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает UnregisterToolDelegates()
```

<a id="sym-830182"></a>

## FAvaInteractiveToolsExtension::PostInvokeTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.cpp, строка 36 · function

```
void FAvaInteractiveToolsExtension::PostInvokeTabs()
```

AST · строки 36–42

```
38 Если (FEditorModeTools* const ModeTools = GetEditorModeTools())
40   Вызывает ModeTools->ActivateMode(IAvalancheInteractiveToolsModule::EM_AvaInteractiveToolsEdModeId)
```

<a id="sym-830183"></a>

## FAvaInteractiveToolsExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.cpp, строка 44 · function

```
void FAvaInteractiveToolsExtension::Activate()
```

AST · строки 44–51

```
46 Вызывает FAvaEditorExtension::Activate()
48 Вызывает RegisterToolDelegates()
49 Вызывает RegisterCategories(IAvalancheInteractiveToolsModule::GetPtr())
50 Вызывает RegisterTools(IAvalancheInteractiveToolsModule::GetPtr())
```

<a id="sym-830184"></a>

## FAvaInteractiveToolsExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.cpp, строка 53 · function

```
void FAvaInteractiveToolsExtension::Deactivate()
```

AST · строки 53–64

```
58 Если (FEditorModeTools* const ModeTools = GetEditorModeTools())
60   Вызывает ModeTools->DestroyMode(IAvalancheInteractiveToolsModule::EM_AvaInteractiveToolsEdModeId)
63 Вызывает UnregisterToolDelegates()
```

<a id="sym-830185"></a>

## FAvaInteractiveToolsExtension::RegisterToolDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.cpp, строка 66 · function

```
void FAvaInteractiveToolsExtension::RegisterToolDelegates()
```

AST · строки 66–70

```
68 Вызывает FAvaInteractiveToolsDelegates::GetRegisterCategoriesDelegate().AddRaw(this, &FAvaInteractiveToolsExtension::RegisterCategories)
69 Вызывает FAvaInteractiveToolsDelegates::GetRegisterToolsDelegate().AddRaw(this, &FAvaInteractiveToolsExtension::RegisterTools)
```

<a id="sym-830186"></a>

## FAvaInteractiveToolsExtension::UnregisterToolDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.cpp, строка 72 · function

```
void FAvaInteractiveToolsExtension::UnregisterToolDelegates()
```

AST · строки 72–76

```
74 Вызывает FAvaInteractiveToolsDelegates::GetRegisterCategoriesDelegate().RemoveAll(this)
75 Вызывает FAvaInteractiveToolsDelegates::GetRegisterToolsDelegate().RemoveAll(this)
```

<a id="sym-830187"></a>

## FAvaInteractiveToolsExtension::RegisterCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.cpp, строка 78 · function

```
void FAvaInteractiveToolsExtension::RegisterCategories(IAvalancheInteractiveToolsModule * InModule)
```

AST · строки 78–87

```
80 Объявляет — using namespace UE::AvaEditor::Private;
82 Объявляет — const FAvaEditorCommands& EditorCommands = FAvaEditorCommands::Get();
84 Вызывает InModule->RegisterCategory(StaticMeshCategory, EditorCommands.StaticMeshToolsCategory)
85 Вызывает InModule->RegisterCategory(CamerasCategory, EditorCommands.CameraToolsCategory)
86 Вызывает InModule->RegisterCategory(LightsCategory, EditorCommands.LightsToolsCategory)
```

<a id="sym-830188"></a>

## FAvaInteractiveToolsExtension::RegisterTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.cpp, строка 89 · function

```
void FAvaInteractiveToolsExtension::RegisterTools(IAvalancheInteractiveToolsModule * InModule)
```

AST · строки 89–174

```
91 Объявляет — using namespace UE::AvaEditor::Private;
93 Объявляет — const FAvaEditorCommands& EditorCommands = FAvaEditorCommands::Get();
95 Вызывает InModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryNameActor, UAvaInteractiveToolsActorToolBuilder::CreateToolParameters<AMediaPlate>( IAvalancheInteractiveToolsModule::CategoryNameActor, EditorCommands.MediaPlateTool, FString(TEXT("Media Plate Tool")), 7000))
99 Объявляет — int32 Priority = 0;
101 Вызывает InModule->RegisterTool(StaticMeshCategory, UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters(StaticMeshCategory, EditorCommands.CubeTool, FString(TEXT("Static Mesh Cube Tool")), Priority += 1000, TEXT("/Script/Engine.StaticMesh'/Engine/BasicShapes/Cube.Cube'")))
105 Вызывает InModule->RegisterTool(StaticMeshCategory, UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters(StaticMeshCategory, EditorCommands.SphereTool, FString(TEXT("Static Mesh Sphere Tool")), Priority += 1000, TEXT("/Script/Engine.StaticMesh'/Engine/BasicShapes/Sphere.Sphere'")))
109 Вызывает InModule->RegisterTool(StaticMeshCategory, UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters(StaticMeshCategory, EditorCommands.CylinderTool, FString(TEXT("Static Mesh Cylinder Tool")), Priority += 1000, TEXT("/Script/Engine.StaticMesh'/Engine/BasicShapes/Cylinder.Cylinder'")))
113 Вызывает InModule->RegisterTool(StaticMeshCategory, UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters(StaticMeshCategory, EditorCommands.ConeTool, FString(TEXT("Static Mesh Cone Tool")), Priority += 1000, TEXT("/Script/Engine.StaticMesh'/Engine/BasicShapes/Cone.Cone'")))
117 Вызывает InModule->RegisterTool(StaticMeshCategory, UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters(StaticMeshCategory, EditorCommands.PlaneTool, FString(TEXT("Static Mesh Plane Tool")), Priority += 1000, TEXT("/Script/Engine.StaticMesh'/Engine/BasicShapes/Plane.Plane'")))
121 Вызывает InModule->RegisterTool(StaticMeshCategory, UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters(StaticMeshCategory, EditorCommands.CycloramaTool, FString(TEXT("Static Mesh Cyclorama Tool")), Priority += 1000, TEXT("/Script/Engine.StaticMesh'/Avalanche/Toolkit/SM_Cyc_02.SM_Cyc_02'")))
125 Записывает в Priority значение 0
127 Вызывает InModule->RegisterTool(CamerasCategory, UAvaInteractiveToolsActorToolBuilder::CreateToolParameters<ACameraActor>( CamerasCategory, EditorCommands.CameraTool, FString(TEXT("Standard Camera Tool")), Priority += 1000, UAvaCameraActorTool::StaticClass()))
132 Вызывает InModule->RegisterTool(CamerasCategory, UAvaInteractiveToolsActorToolBuilder::CreateToolParameters<AAvaCineCameraActor>( CamerasCategory, EditorCommands.CineCameraTool, FString(TEXT("Cine Camera Tool")), Priority += 1000, UAvaCameraActorTool::StaticClass()))
137 Вызывает InModule->RegisterTool(CamerasCategory, UAvaInteractiveToolsActorToolBuilder::CreateToolParameters<ACameraRig_Crane>( CamerasCategory, EditorCommands.CameraRigCraneTool, FString(TEXT("Camera Rig Crane Tool")), Priority += 1000))
141 Вызывает InModule->RegisterTool(CamerasCategory, UAvaInteractiveToolsActorToolBuilder::CreateToolParameters<ACameraRig_Rail>( CamerasCategory, EditorCommands.CameraRigRailTool, FString(TEXT("Camera Rig Rail Tool")), Priority += 1000))
145 Вызывает InModule->RegisterTool(CamerasCategory, UAvaInteractiveToolsActorToolBuilder::CreateToolParameters<ACameraShakeSourceActor>( CamerasCategory, EditorCommands.CameraShakeSourceTool, FString(TEXT("Camera Shake Source Tool")), Priority += 1000))
149 Вызывает InModule->RegisterTool(CamerasCategory, UAvaInteractiveToolsActorToolBuilder::CreateToolParameters<AAvaPostProcessVolume>( CamerasCategory, EditorCommands.AvaPostProcessVolumeTool, FString(TEXT("Motion Design Post Process Volume Tool")), Priority += 1000))
153 Записывает в Priority значение 0
155 Вызывает InModule->RegisterTool(LightsCategory, UAvaInteractiveToolsActorToolBuilder::CreateToolParameters<APointLight>( LightsCategory, EditorCommands.PointLightTool, FString(TEXT("Point Light Tool")), Priority += 1000))
159 Вызывает InModule->RegisterTool(LightsCategory, UAvaInteractiveToolsActorToolBuilder::CreateToolParameters<ADirectionalLight>( LightsCategory, EditorCommands.DirectionalLightTool, FString(TEXT("Directional Light Tool")), Priority += 1000))
163 Вызывает InModule->RegisterTool(LightsCategory, UAvaInteractiveToolsActorToolBuilder::CreateToolParameters<ASpotLight>( LightsCategory, EditorCommands.SpotLightTool, FString(TEXT("Spot Light Tool")), Priority += 1000))
167 Вызывает InModule->RegisterTool(LightsCategory, UAvaInteractiveToolsActorToolBuilder::CreateToolParameters<ARectLight>( LightsCategory, EditorCommands.RectLightTool, FString(TEXT("Rect Light Tool")), Priority += 1000))
171 Вызывает InModule->RegisterTool(LightsCategory, UAvaInteractiveToolsActorToolBuilder::CreateToolParameters<ASkyLight>( LightsCategory, EditorCommands.SkyLightTool, FString(TEXT("Sky Light Tool")), Priority += 1000))
```

<a id="sym-830189"></a>

## FAvaInteractiveToolsExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.h, строка 15 · prototype

```
FAvaInteractiveToolsExtension::UE_AVA_INHERITS(FAvaInteractiveToolsExtension,FAvaEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830190"></a>

## FAvaInteractiveToolsExtension::PostInvokeTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.h, строка 20 · prototype

```
void FAvaInteractiveToolsExtension::PostInvokeTabs()
```

[Разбор связанной реализации](symbols-0831.md#sym-830182)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-830191"></a>

## FAvaInteractiveToolsExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.h, строка 21 · prototype

```
void FAvaInteractiveToolsExtension::Activate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830183)

<a id="sym-830192"></a>

## FAvaInteractiveToolsExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.h, строка 22 · prototype

```
void FAvaInteractiveToolsExtension::Deactivate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830184)

<a id="sym-830193"></a>

## FAvaInteractiveToolsExtension::RegisterToolDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.h, строка 26 · prototype

```
void FAvaInteractiveToolsExtension::RegisterToolDelegates()
```

[Разбор связанной реализации](symbols-0831.md#sym-830185)

<a id="sym-830194"></a>

## FAvaInteractiveToolsExtension::UnregisterToolDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.h, строка 28 · prototype

```
void FAvaInteractiveToolsExtension::UnregisterToolDelegates()
```

[Разбор связанной реализации](symbols-0831.md#sym-830186)

<a id="sym-830195"></a>

## FAvaInteractiveToolsExtension::RegisterCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.h, строка 30 · prototype

```
void FAvaInteractiveToolsExtension::RegisterCategories(IAvalancheInteractiveToolsModule * InModule)
```

[Разбор связанной реализации](symbols-0831.md#sym-830187)

<a id="sym-830196"></a>

## FAvaInteractiveToolsExtension::RegisterTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/InteractiveTools/AvaInteractiveToolsExtension.h, строка 32 · prototype

```
void FAvaInteractiveToolsExtension::RegisterTools(IAvalancheInteractiveToolsModule * InModule)
```

[Разбор связанной реализации](symbols-0831.md#sym-830188)

<a id="sym-830197"></a>

## FAvaLevelMaterialDesignerExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.cpp, строка 23 · function

```
void FAvaLevelMaterialDesignerExtension::Activate()
```

AST · строки 23–33

```
25 Вызывает FAvaMaterialDesignerExtension::Activate()
27 Объявляет — using namespace UE::AvaEditor::Private;
29 Операция — ++AvaLevelMaterialDesignerExtensionInstances
30 Записывает в bIsActive значение true
32 Вызывает InitContentBrowserExtension()
```

<a id="sym-830198"></a>

## FAvaLevelMaterialDesignerExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.cpp, строка 35 · function

```
void FAvaLevelMaterialDesignerExtension::Deactivate()
```

AST · строки 35–48

```
37 Вызывает FAvaMaterialDesignerExtension::Deactivate()
39 Объявляет — using namespace UE::AvaEditor::Private;
41 Если (bIsActive)
43   Записывает в AvaLevelMaterialDesignerExtensionInstances значение FMath::Max(AvaLevelMaterialDesignerExtensionInstances - 1, 0)
44   Записывает в bIsActive значение false
47 Вызывает DeinitContentBrowserExtension()
```

<a id="sym-830199"></a>

## FAvaLevelMaterialDesignerExtension::InitContentBrowserExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.cpp, строка 50 · function

```
void FAvaLevelMaterialDesignerExtension::InitContentBrowserExtension()
```

AST · строки 50–62

```
52 Объявляет — using namespace UE::AvaEditor::Private;
55 Если (AvaLevelMaterialDesignerExtensionInstances == 1)
57   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
58   Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
59   Вызывает CBMenuExtenderDelegates.Add(FContentBrowserMenuExtender_SelectedAssets::CreateStatic(&FAvaLevelMaterialDesignerExtension::OnExtendContentBrowserAssetSelectionMenu))
60   Записывает в ContentBrowserExtenderDelegateHandle значение CBMenuExtenderDelegates.Last().GetHandle()
```

<a id="sym-830200"></a>

## FAvaLevelMaterialDesignerExtension::DeinitContentBrowserExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.cpp, строка 64 · function

```
void FAvaLevelMaterialDesignerExtension::DeinitContentBrowserExtension()
```

AST · строки 64–81

```
66 Объявляет — using namespace UE::AvaEditor::Private;
69 Если (AvaLevelMaterialDesignerExtensionInstances == 0 && ContentBrowserExtenderDelegateHandle.IsValid())
71   Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::GetModulePtr<FContentBrowserModule>("ContentBrowser"))
73     Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule->GetAllAssetViewContextMenuExtenders();
75     Вызывает CBMenuExtenderDelegates.RemoveAll([](const FContentBrowserMenuExtender_SelectedAssets& InDelegate) { return InDelegate.GetHandle() == ContentBrowserExtenderDelegateHandle; })
```

<a id="sym-830201"></a>

## FAvaLevelMaterialDesignerExtension::DeinitContentBrowserExtension::__anon34eafd750102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.cpp, строка 76 · function

```
FAvaLevelMaterialDesignerExtension::DeinitContentBrowserExtension::__anon34eafd750102(const FContentBrowserMenuExtender_SelectedAssets& InDelegate)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Возвращает InDelegate.GetHandle() == ContentBrowserExtenderDelegateHandle
```

<a id="sym-830202"></a>

## FAvaLevelMaterialDesignerExtension::OnExtendContentBrowserAssetSelectionMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.cpp, строка 83 · function

```
TSharedRef<FExtender> FAvaLevelMaterialDesignerExtension::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & InSelectedAssets)
```

AST · строки 83–105

```
85 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
87 Если (InSelectedAssets.Num() == 1)
89   Если (InSelectedAssets[0].IsInstanceOf<UTexture>(EResolveClass::Yes))
91     Вызывает Extender->AddMenuExtension("GetAssetActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda( [InSelectedAssets](FMenuBuilder& InMenuBuilder) { InMenuBuilder.AddMenuEntry( LOCTEXT("AddTextureToScene", "Add Texture To Scene"), LOCTEXT("AddTextureToSceneTooltip", "Creates a parametric shape in the scene the same size as the texture and creates a Material Designer asset on using this texture."), FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()), FUIAction(FExecuteAction::CreateStatic(&FAvaLevelMaterialDesignerExtension::AddTextureToSene, InSelectedAssets[0])) ); }) )
104 Возвращает Extender
```

<a id="sym-830203"></a>

## FAvaLevelMaterialDesignerExtension::OnExtendContentBrowserAssetSelectionMenu::__anon34eafd750202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.cpp, строка 92 · function

```
FAvaLevelMaterialDesignerExtension::OnExtendContentBrowserAssetSelectionMenu::__anon34eafd750202(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 92–99

```
92 Захват лямбды — [InSelectedAssets]
93 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("AddTextureToScene", "Add Texture To Scene"), LOCTEXT("AddTextureToSceneTooltip", "Creates a parametric shape in the scene the same size as the texture and creates a Material Designer asset on using this texture."), FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()), FUIAction(FExecuteAction::CreateStatic(&FAvaLevelMaterialDesignerExtension::AddTextureToSene, InSelectedAssets[0])) )
```

<a id="sym-830204"></a>

## FAvaLevelMaterialDesignerExtension::AddTextureToSene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.cpp, строка 107 · function

```
void FAvaLevelMaterialDesignerExtension::AddTextureToSene(FAssetData InAssetData)
```

AST · строки 107–167

```
109 Объявляет — const TArray<TSharedPtr<IAvaViewportClient>> LevelViewportClients = FAvaLevelViewportExtension::GetLevelEditorViewportClients();
111 Если (LevelViewportClients.IsEmpty() || !LevelViewportClients[0].IsValid())
113   Завершает вызов без значения
116 Объявляет — TSharedRef<IAvaViewportClient> LevelViewportClient = LevelViewportClients[0].ToSharedRef();
118 Объявляет — UWorld* World = LevelViewportClient->GetViewportWorld();
120 Если (!World)
122   Завершает вызов без значения
125 Объявляет — UAvaMaterialDesignerTextureAssetFactory* AssetFactory = NewObject<UAvaMaterialDesignerTextureAssetFactory>(GetTransientPackage());
126 Вызывает check(AssetFactory)
127 Вызывает AssetFactory->SetCameraRotation(LevelViewportClient->GetViewportViewTransform().Rotator())
129 Объявляет — FText ErrorMsg;
131 Если (!AssetFactory->CanCreateActorFrom(InAssetData, ErrorMsg))
133   Вызывает UE_LOGF(AvaLog, Warning, "%ls", *ErrorMsg.ToString())
134   Завершает вызов без значения
137 Объявляет — UTexture* Texture = Cast<UTexture>(InAssetData.GetAsset());
139 Если (!Texture)
141   Завершает вызов без значения
144 Объявляет — FActorSpawnParameters SpawnParameters;
145 Записывает в SpawnParameters.bNoFail значение true
147 Объявляет — AActor* TextureActor = AssetFactory->CreateActor(Texture, World->PersistentLevel.Get(), FTransform::Identity, SpawnParameters);
149 Если (!TextureActor)
151   Завершает вызов без значения
154 Объявляет — const FVector2D ViewportSize = LevelViewportClient->GetFrustumSizeAtDistance( (LevelViewportClient->GetViewportViewTransform().GetLocation() - TextureActor->GetActorLocation()).Size() );
158 Если (Texture->GetSurfaceWidth() > ViewportSize.X || Texture->GetSurfaceHeight() > ViewportSize.Y)
160   Вызывает FAvaScreenAlignmentUtils::FitActorToScreen( LevelViewportClient, *TextureActor, /* Stretch to fit */ false, /* Align to nearest axis */ true )
```

<a id="sym-830205"></a>

## FAvaLevelMaterialDesignerExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.h, строка 18 · prototype

```
FAvaLevelMaterialDesignerExtension::UE_AVA_INHERITS(FAvaLevelMaterialDesignerExtension,FAvaMaterialDesignerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830206"></a>

## FAvaLevelMaterialDesignerExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.h, строка 21 · prototype

```
void FAvaLevelMaterialDesignerExtension::Activate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830197)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-830207"></a>

## FAvaLevelMaterialDesignerExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.h, строка 22 · prototype

```
void FAvaLevelMaterialDesignerExtension::Deactivate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830198)

<a id="sym-830208"></a>

## FAvaLevelMaterialDesignerExtension::InitContentBrowserExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.h, строка 28 · prototype

```
void FAvaLevelMaterialDesignerExtension::InitContentBrowserExtension()
```

[Разбор связанной реализации](symbols-0831.md#sym-830199)

<a id="sym-830209"></a>

## FAvaLevelMaterialDesignerExtension::DeinitContentBrowserExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.h, строка 30 · prototype

```
void FAvaLevelMaterialDesignerExtension::DeinitContentBrowserExtension()
```

[Разбор связанной реализации](symbols-0831.md#sym-830200)

<a id="sym-830210"></a>

## FAvaLevelMaterialDesignerExtension::OnExtendContentBrowserAssetSelectionMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.h, строка 32 · prototype

```
TSharedRef<FExtender> FAvaLevelMaterialDesignerExtension::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & InSelectedAssets)
```

[Разбор связанной реализации](symbols-0831.md#sym-830202)

<a id="sym-830211"></a>

## FAvaLevelMaterialDesignerExtension::AddTextureToSene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaLevelMaterialDesignerExtension.h, строка 34 · prototype

```
void FAvaLevelMaterialDesignerExtension::AddTextureToSene(FAssetData InAssetData)
```

[Разбор связанной реализации](symbols-0831.md#sym-830204)

<a id="sym-830212"></a>

## FAvaMaterialDesignerExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerExtension.cpp, строка 22 · function

```
void FAvaMaterialDesignerExtension::Activate()
```

AST · строки 22–27

```
24 Вызывает FAvaEditorExtension::Activate()
26 Вызывает InitWorldSubsystem()
```

<a id="sym-830213"></a>

## FAvaMaterialDesignerExtension::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerExtension.cpp, строка 29 · function

```
void FAvaMaterialDesignerExtension::ExtendToolbarMenu(UToolMenu & InMenu)
```

AST · строки 29–42

```
31 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(DefaultSectionName);
33 Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton( TEXT("OpenMaterialDesigner"), FExecuteAction::CreateSP(this, &FAvaMaterialDesignerExtension::OpenEditor), LOCTEXT("OpenMaterialDesignerLabel", "Material Designer"), LOCTEXT("OpenMaterialDesignerTooltip", "Open the Material Designer tab."), FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()) ));
41 Записывает в Entry.StyleNameOverride значение "CalloutToolbar"
```

<a id="sym-830214"></a>

## FAvaMaterialDesignerExtension::IsDynamicMaterialModelValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerExtension.cpp, строка 44 · function

```
bool FAvaMaterialDesignerExtension::IsDynamicMaterialModelValid(UDynamicMaterialModelBase * InMaterialModel)
```

AST · строки 44–76

```
46 Если (!IsValid(InMaterialModel))
48   Возвращает false
51 Если (GetWorld() != InMaterialModel->GetWorld())
53   Возвращает false
56 Объявляет — UAvaShapeDynamicMeshBase* const DynamicMesh = InMaterialModel->GetTypedOuter<UAvaShapeDynamicMeshBase>();
59 Если (!DynamicMesh)
61   Возвращает true
64 Перебор — for (int32 MeshIndex : DynamicMesh->GetMeshesIndexes())
66   Если (UDynamicMaterialInstance* const MeshInstance = Cast<UDynamicMaterialInstance>(DynamicMesh->GetMaterial(MeshIndex)))
68     Если (MeshInstance->GetMaterialModelBase() == InMaterialModel)
70       Возвращает true
75 Возвращает false
```

<a id="sym-830215"></a>

## FAvaMaterialDesignerExtension::SetDynamicMaterialValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerExtension.cpp, строка 78 · function

```
bool FAvaMaterialDesignerExtension::SetDynamicMaterialValue(const FDMObjectMaterialProperty & InObjectMaterialProperty,UDynamicMaterialInstance * InMaterial)
```

AST · строки 78–104

```
80 Если (!InObjectMaterialProperty.IsValid() || !IsValid(InMaterial))
82   Возвращает false
85 Если (const UActorComponent* const ActorComponent = Cast<UActorComponent>(InObjectMaterialProperty.GetOuter()))
87   Если (const AAvaShapeActor* const ShapeActor = Cast<AAvaShapeActor>(ActorComponent->GetOwner()))
89     Объявляет — UAvaShapeDynamicMeshBase* const DynamicMesh = ShapeActor->GetDynamicMesh();
90     Если (DynamicMesh && DynamicMesh->GetMeshesIndexes().Contains(InObjectMaterialProperty.GetIndex()))
92       Если (!InMaterial->IsAsset())
94         Вызывает InMaterial->Rename(nullptr, DynamicMesh)
97       Вызывает DynamicMesh->SetMaterial(InObjectMaterialProperty.GetIndex(), InMaterial)
98       Возвращает true
103 Возвращает false
```

<a id="sym-830216"></a>

## FAvaMaterialDesignerExtension::InitWorldSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerExtension.cpp, строка 106 · function

```
void FAvaMaterialDesignerExtension::InitWorldSubsystem()
```

AST · строки 106–129

```
108 Объявляет — const UWorld* const World = GetWorld();
109 Объявляет — const TSharedPtr<IAvaEditor> Editor = GetEditor();
111 Если (!IsValid(World) || !Editor.IsValid())
113   Завершает вызов без значения
116 Объявляет — UDMWorldSubsystem* const DMWorldSubsystem = World->GetSubsystem<UDMWorldSubsystem>();
117 Если (!DMWorldSubsystem)
119   Завершает вызов без значения
122 Если (const TSharedPtr<FAvaDetailsExtension> DetailsExtension = Editor->FindExtension<FAvaDetailsExtension>())
124   Вызывает DMWorldSubsystem->SetKeyframeHandler(DetailsExtension->GetDetailsKeyframeHandler())
127 Вызывает DMWorldSubsystem->GetIsValidDelegate().BindSP(this, &FAvaMaterialDesignerExtension::IsDynamicMaterialModelValid)
128 Вызывает DMWorldSubsystem->GetMaterialValueSetterDelegate().BindSP(this, &FAvaMaterialDesignerExtension::SetDynamicMaterialValue)
```

<a id="sym-830217"></a>

## FAvaMaterialDesignerExtension::OpenEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerExtension.cpp, строка 131 · function

```
void FAvaMaterialDesignerExtension::OpenEditor()
```

AST · строки 131–148

```
133 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
135 Если (!Editor.IsValid())
137   Завершает вызов без значения
140 Объявляет — UWorld* World = Editor->GetWorld();
142 Если (!World)
144   Завершает вызов без значения
147 Вызывает IDynamicMaterialEditorModule::Get().OpenEditor(World)
```

<a id="sym-830218"></a>

## FAvaMaterialDesignerExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerExtension.h, строка 14 · prototype

```
FAvaMaterialDesignerExtension::UE_AVA_INHERITS(FAvaMaterialDesignerExtension,FAvaEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830219"></a>

## FAvaMaterialDesignerExtension::OpenEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerExtension.h, строка 16 · prototype

```
void FAvaMaterialDesignerExtension::OpenEditor()
```

[Разбор связанной реализации](symbols-0831.md#sym-830217)

<a id="sym-830220"></a>

## FAvaMaterialDesignerExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerExtension.h, строка 19 · prototype

```
void FAvaMaterialDesignerExtension::Activate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830212)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-830221"></a>

## FAvaMaterialDesignerExtension::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerExtension.h, строка 20 · prototype

```
void FAvaMaterialDesignerExtension::ExtendToolbarMenu(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830213)

<a id="sym-830222"></a>

## FAvaMaterialDesignerExtension::IsDynamicMaterialModelValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerExtension.h, строка 24 · prototype

```
bool FAvaMaterialDesignerExtension::IsDynamicMaterialModelValid(UDynamicMaterialModelBase * InMaterialModel)
```

[Разбор связанной реализации](symbols-0831.md#sym-830214)

<a id="sym-830223"></a>

## FAvaMaterialDesignerExtension::SetDynamicMaterialValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerExtension.h, строка 26 · prototype

```
bool FAvaMaterialDesignerExtension::SetDynamicMaterialValue(const FDMObjectMaterialProperty & InObjectMaterialProperty,UDynamicMaterialInstance * InMaterial)
```

[Разбор связанной реализации](symbols-0831.md#sym-830215)

<a id="sym-830224"></a>

## FAvaMaterialDesignerExtension::InitWorldSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerExtension.h, строка 28 · prototype

```
void FAvaMaterialDesignerExtension::InitWorldSubsystem()
```

[Разбор связанной реализации](symbols-0831.md#sym-830216)

<a id="sym-830225"></a>

## UAvaMaterialDesignerTextureAssetFactory::UAvaMaterialDesignerTextureAssetFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerTextureAssetFactory.cpp, строка 27 · function

```
UAvaMaterialDesignerTextureAssetFactory::UAvaMaterialDesignerTextureAssetFactory()
```

AST · строки 27–33

```
29 Записывает в NewActorClass значение AAvaShapeActor::StaticClass()
30 Записывает в bShowInEditorQuickMenu значение false
31 Записывает в bFactoryEnabled значение false
32 Записывает в CameraRotation значение FRotator::ZeroRotator
```

<a id="sym-830226"></a>

## UAvaMaterialDesignerTextureAssetFactory::SetCameraRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerTextureAssetFactory.cpp, строка 35 · function

```
void UAvaMaterialDesignerTextureAssetFactory::SetCameraRotation(const FRotator & InRotation)
```

Выполняет присваивание CameraRotation из InRotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в CameraRotation значение InRotation
```

<a id="sym-830227"></a>

## UAvaMaterialDesignerTextureAssetFactory::CanCreateActorFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerTextureAssetFactory.cpp, строка 40 · function

```
bool UAvaMaterialDesignerTextureAssetFactory::CanCreateActorFrom(const FAssetData & InAssetData,FText & OutErrorMsg)
```

AST · строки 40–50

```
42 Если (!InAssetData.IsValid())
44   Возвращает false
47 Объявляет — UClass* Class = InAssetData.GetClass();
49 Возвращает (Class && Class->IsChildOf<UTexture>())
```

<a id="sym-830228"></a>

## UAvaMaterialDesignerTextureAssetFactory::SpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerTextureAssetFactory.cpp, строка 52 · function

```
AActor * UAvaMaterialDesignerTextureAssetFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 52–217

```
55 Объявляет — AActor* InNewActor = Super::SpawnActor(InAsset, InLevel, InTransform, InSpawnParams);
57 Объявляет — UTexture* Texture = Cast<UTexture>(InAsset);
59 Если (!Texture)
61   Возвращает InNewActor
64 Объявляет — AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(InNewActor);
66 Если (!ShapeActor)
68   Возвращает InNewActor
71 Объявляет — UAvaShapeDynamicMeshBase* DynMesh = ShapeActor->GetDynamicMesh();
72 Объявляет — UAvaShapeRectangleDynamicMesh* RectangleMesh = Cast<UAvaShapeRectangleDynamicMesh>(DynMesh);
75 Если (RectangleMesh)
77   Возвращает InNewActor
81 Если (DynMesh)
83   Возвращает InNewActor
86 Объявляет — FVector ActorForward = InNewActor->GetActorForwardVector();
87 Записывает в ActorForward.Z значение 0.f
88 Вызывает ActorForward.Normalize()
90 Объявляет — FVector CameraForward = CameraRotation.Vector();
91 Записывает в CameraForward.Z значение 0.f
92 Вызывает CameraForward.Normalize()
94 Если (ActorForward.Dot(CameraForward) < 0)
96   Вызывает InNewActor->AddActorWorldRotation(FRotator(0, 180, 0))
99 Записывает в RectangleMesh значение NewObject<UAvaShapeRectangleDynamicMesh>(ShapeActor)
100 Вызывает ShapeActor->SetDynamicMesh(RectangleMesh)
101 Вызывает RectangleMesh->SetSize2D({Texture->GetSurfaceWidth(), Texture->GetSurfaceHeight()})
102 Вызывает RectangleMesh->SetMaterial(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY, nullptr)
104 Объявляет — UDynamicMeshComponent* MeshComponent = ShapeActor->GetShapeMeshComponent();
105 Вызывает check(MeshComponent)
107 Объявляет — UDynamicMaterialInstanceFactory* InstanceFactory = NewObject<UDynamicMaterialInstanceFactory>();
108 Вызывает check(InstanceFactory)
110 Объявляет — UDynamicMaterialInstance* NewInstance = Cast<UDynamicMaterialInstance>(InstanceFactory->FactoryCreateNew( UDynamicMaterialInstance::StaticClass(), MeshComponent, NAME_None, RF_Transactional, nullptr, GWarn));
112 Вызывает check(NewInstance)
114 Объявляет — UDynamicMaterialModel* Model = Cast<UDynamicMaterialModel>(NewInstance->GetMaterialModel());
116 Если (!Model)
118   Возвращает InNewActor
121 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(Model);
123 Если (!EditorOnlyData)
125   Возвращает InNewActor
130 Объявляет — bool bHasAlphaChannel = true;
132 Если (UTexture2D* Texture2D = Cast<UTexture2D>(Texture))
134   Записывает в bHasAlphaChannel значение Texture2D->HasAlphaChannel()
137 Если (bHasAlphaChannel)
139   Вызывает EditorOnlyData->SetChannelListPreset(TEXT("Translucent"))
141 Иначе
143   Вызывает EditorOnlyData->SetChannelListPreset(TEXT("Emissive"))
146 Вызывает EditorOnlyData->OnWizardComplete()
148 Объявляет — const UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForMaterialProperty(EDMMaterialPropertyType::EmissiveColor);
150 Если (!Slot)
152   Возвращает InNewActor
155 Объявляет — const UDMMaterialLayerObject* Layer = Slot->GetLayer(0);
157 Если (!Layer)
159   Возвращает InNewActor
162 Объявляет — UDMMaterialStage* BaseStage = Layer->GetStage(EDMMaterialLayerStage::Base);
164 Если (!BaseStage || !BaseStage->IsComponentValid())
166   Возвращает InNewActor
169 Объявляет — UDMMaterialStageBlend* Blend = Cast<UDMMaterialStageBlend>(BaseStage->GetSource());
171 Если (!Blend)
173   Возвращает InNewActor
176 Объявляет — UDMMaterialStageInputExpression* NewInput = UDMMaterialStageInputExpression::ChangeStageInput_Expression( BaseStage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
185 Если (!NewInput)
187   Возвращает InNewActor
190 Объявляет — UDMMaterialSubStage* SubStage = NewInput->GetSubStage();
192 Если (!SubStage)
194   Возвращает InNewActor
197 Объявляет — UDMMaterialStageInputValue* NewInputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( SubStage, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Texture, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
205 Объявляет — UDMMaterialValueTexture* TextureValue = Cast<UDMMaterialValueTexture>(NewInputValue->GetValue());
207 Если (!TextureValue)
209   Возвращает InNewActor
212 Вызывает TextureValue->SetValue(Texture)
213 Вызывает RectangleMesh->SetMaterial(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY, NewInstance)
214 Вызывает RectangleMesh->SetMaterialUVMode(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY, EAvaShapeUVMode::Stretch)
216 Возвращает InNewActor
```

<a id="sym-830229"></a>

## UAvaMaterialDesignerTextureAssetFactory::GetDefaultActorLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerTextureAssetFactory.cpp, строка 219 · function

```
FString UAvaMaterialDesignerTextureAssetFactory::GetDefaultActorLabel(UObject * InAsset) const
```

AST · строки 219–228

```
221 Если (InAsset)
223   Возвращает InAsset->GetName()
226 Объявляет — static const FString DefaultName = TEXT("Rectangle");
227 Возвращает DefaultName
```

<a id="sym-830230"></a>

## UAvaMaterialDesignerTextureAssetFactory::UAvaMaterialDesignerTextureAssetFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerTextureAssetFactory.h, строка 16 · prototype

```
UAvaMaterialDesignerTextureAssetFactory::UAvaMaterialDesignerTextureAssetFactory()
```

[Разбор связанной реализации](symbols-0831.md#sym-830225)

<a id="sym-830231"></a>

## UAvaMaterialDesignerTextureAssetFactory::SetCameraRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerTextureAssetFactory.h, строка 18 · prototype

```
void UAvaMaterialDesignerTextureAssetFactory::SetCameraRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0831.md#sym-830226)

<a id="sym-830232"></a>

## UAvaMaterialDesignerTextureAssetFactory::CanCreateActorFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerTextureAssetFactory.h, строка 21 · prototype

```
bool UAvaMaterialDesignerTextureAssetFactory::CanCreateActorFrom(const FAssetData & InAssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0831.md#sym-830227)

Комментарий исходника

```
~ Begin UActorFactory
```

<a id="sym-830233"></a>

## UAvaMaterialDesignerTextureAssetFactory::SpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerTextureAssetFactory.h, строка 29 · prototype

```
AActor * UAvaMaterialDesignerTextureAssetFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0831.md#sym-830228)

Комментарий исходника

```
~ Begin UActorFactory
```

<a id="sym-830234"></a>

## UAvaMaterialDesignerTextureAssetFactory::GetDefaultActorLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/MaterialDesigner/AvaMaterialDesignerTextureAssetFactory.h, строка 30 · prototype

```
FString UAvaMaterialDesignerTextureAssetFactory::GetDefaultActorLabel(UObject * InAsset) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830229)

<a id="sym-830235"></a>

## FAvaOperatorStackExtension::FAvaOperatorStackExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.cpp, строка 21 · function

```
FAvaOperatorStackExtension::FAvaOperatorStackExtension()
```

AST · строки 21–24

```
22 Инициализирует — : AnimatorCommands(MakeShared<FUICommandList>())
23 Пустое тело функции.
```

<a id="sym-830236"></a>

## FAvaOperatorStackExtension::FindOrOpenTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.cpp, строка 26 · function

```
TSharedPtr<SDockTab> FAvaOperatorStackExtension::FindOrOpenTab(bool bInOpen) const
```

AST · строки 26–60

```
28 Объявляет — const TSharedPtr<IAvaEditor>& Editor = GetEditor();
29 Если (!Editor.IsValid())
31   Возвращает nullptr
34 Объявляет — const TSharedPtr<FTabManager> TabManager = Editor->GetTabManager();
35 Если (!TabManager.IsValid())
37   Возвращает nullptr
40 Объявляет — TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(UOperatorStackEditorSubsystem::TabId);
42 Если (!Tab.IsValid() && bInOpen)
44   Записывает в Tab значение TabManager->TryInvokeTab(UOperatorStackEditorSubsystem::TabId)
47 Если (!Tab.IsValid())
49   Возвращает nullptr
52 Объявляет — const TSharedRef<SOperatorStackEditorWidget> Widget = StaticCastSharedRef<SOperatorStackEditorWidget>(Tab->GetContent());
54 Если (const TSharedPtr<FAvaDetailsExtension> DetailsExtension = Editor->FindExtension<FAvaDetailsExtension>())
56   Вызывает Widget->SetKeyframeHandler(DetailsExtension->GetDetailsKeyframeHandler())
59 Возвращает Tab
```

<a id="sym-830237"></a>

## FAvaOperatorStackExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.cpp, строка 62 · function

```
void FAvaOperatorStackExtension::Activate()
```

AST · строки 62–70

```
64 Вызывает FAvaEditorExtension::Activate()
66 Если (!FindOrOpenTab(/** Open */false))
68   Вызывает UOperatorStackEditorSubsystem::OnOperatorStackSpawned().AddSP(this, &FAvaOperatorStackExtension::OnOperatorStackSpawned)
```

<a id="sym-830238"></a>

## FAvaOperatorStackExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.cpp, строка 72 · function

```
void FAvaOperatorStackExtension::Deactivate()
```

AST · строки 72–77

```
74 Вызывает FAvaEditorExtension::Deactivate()
76 Вызывает UOperatorStackEditorSubsystem::OnOperatorStackSpawned().RemoveAll(this)
```

<a id="sym-830239"></a>

## FAvaOperatorStackExtension::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.cpp, строка 79 · function

```
void FAvaOperatorStackExtension::RegisterTabSpawners(const TSharedRef<IAvaEditor> & InEditor) const
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-830240"></a>

## FAvaOperatorStackExtension::ExtendLevelEditorLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.cpp, строка 83 · function

```
void FAvaOperatorStackExtension::ExtendLevelEditorLayout(FLayoutExtender & InExtender) const
```

AST · строки 83–88

```
85 Вызывает InExtender.ExtendLayout(LevelEditorTabIds::LevelEditorSceneOutliner , ELayoutExtensionPosition::After , FTabManager::FTab(UOperatorStackEditorSubsystem::TabId, ETabState::ClosedTab))
```

<a id="sym-830241"></a>

## FAvaOperatorStackExtension::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.cpp, строка 90 · function

```
void FAvaOperatorStackExtension::ExtendToolbarMenu(UToolMenu & InMenu)
```

AST · строки 90–103

```
92 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(DefaultSectionName);
94 Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton( TEXT("OpenOperatorStackButton"), FExecuteAction::CreateSPLambda(this, [this]() { FindOrOpenTab(/** Open */true); }), LOCTEXT("OpenOperatorStackLabel", "Operator Stack"), LOCTEXT("OpenOperatorStackTooltip", "Open the operator stack tab."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.UserDefinedStruct") ));
102 Записывает в Entry.StyleNameOverride значение "CalloutToolbar"
```

<a id="sym-830242"></a>

## FAvaOperatorStackExtension::ExtendToolbarMenu::__anon1827a9010102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.cpp, строка 96 · function

```
FAvaOperatorStackExtension::ExtendToolbarMenu::__anon1827a9010102()
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [this]
96 Вызывает FindOrOpenTab(/** Open */true)
```

<a id="sym-830243"></a>

## FAvaOperatorStackExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.cpp, строка 105 · function

```
void FAvaOperatorStackExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 105–116

```
107 Вызывает InCommandList->Append(AnimatorCommands)
109 Объявляет — const FAvaLevelViewportCommands& ViewportCommands = FAvaLevelViewportCommands::GetExternal();
111 Вызывает AnimatorCommands->MapAction(ViewportCommands.DisableAnimators , FExecuteAction::CreateSP(this, &FAvaOperatorStackExtension::EnableAnimators, false))
114 Вызывает AnimatorCommands->MapAction(ViewportCommands.EnableAnimators , FExecuteAction::CreateSP(this, &FAvaOperatorStackExtension::EnableAnimators, true))
```

<a id="sym-830244"></a>

## FAvaOperatorStackExtension::EnableAnimators

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.cpp, строка 118 · function

```
void FAvaOperatorStackExtension::EnableAnimators(bool bInEnable) const
```

AST · строки 118–156

```
120 Объявляет — const UWorld* const World = GetWorld();
121 Если (!IsValid(World))
123   Завершает вызов без значения
126 Объявляет — const FEditorModeTools* ModeTools = GetEditorModeTools();
127 Если (!ModeTools)
129   Завершает вызов без значения
132 Объявляет — const UTypedElementSelectionSet* SelectionSet = ModeTools->GetEditorSelectionSet();
133 Если (!SelectionSet)
135   Завершает вызов без значения
138 Объявляет — const TSet<AActor*> SelectedActors(SelectionSet->GetSelectedObjects<AActor>());
140 Объявляет — UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get();
142 Если (!AnimatorSubsystem)
144   Завершает вызов без значения
148 Если (!SelectedActors.IsEmpty())
150   Вызывает AnimatorSubsystem->SetActorAnimatorsEnabled(SelectedActors, bInEnable, true)
152 Иначе
154   Вызывает AnimatorSubsystem->SetLevelAnimatorsEnabled(World, bInEnable, true)
```

<a id="sym-830245"></a>

## FAvaOperatorStackExtension::OnOperatorStackSpawned

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.cpp, строка 158 · function

```
void FAvaOperatorStackExtension::OnOperatorStackSpawned(TSharedRef<SOperatorStackEditorWidget> InWidget)
```

Передаёт управление FindOrOpenTab с аргументами /** Open */false. Сам вызов записан как отдельная инструкция.

AST · строки 158–162

```
161 Вызывает FindOrOpenTab(/** Open */false)
```

<a id="sym-830246"></a>

## FAvaOperatorStackExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.h, строка 13 · prototype

```
FAvaOperatorStackExtension::UE_AVA_INHERITS(FAvaOperatorStackExtension,FAvaEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830247"></a>

## FAvaOperatorStackExtension::FAvaOperatorStackExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.h, строка 15 · prototype

```
FAvaOperatorStackExtension::FAvaOperatorStackExtension()
```

[Разбор связанной реализации](symbols-0831.md#sym-830235)

<a id="sym-830248"></a>

## FAvaOperatorStackExtension::FindOrOpenTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.h, строка 17 · prototype

```
TSharedPtr<SDockTab> FAvaOperatorStackExtension::FindOrOpenTab(bool bInOpen) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830236)

<a id="sym-830249"></a>

## FAvaOperatorStackExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.h, строка 20 · prototype

```
void FAvaOperatorStackExtension::Activate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830237)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-830250"></a>

## FAvaOperatorStackExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.h, строка 21 · prototype

```
void FAvaOperatorStackExtension::Deactivate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830238)

<a id="sym-830251"></a>

## FAvaOperatorStackExtension::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.h, строка 22 · prototype

```
void FAvaOperatorStackExtension::RegisterTabSpawners(const TSharedRef<IAvaEditor> & InEditor) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830239)

<a id="sym-830252"></a>

## FAvaOperatorStackExtension::ExtendLevelEditorLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.h, строка 23 · prototype

```
void FAvaOperatorStackExtension::ExtendLevelEditorLayout(FLayoutExtender & InExtender) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830240)

<a id="sym-830253"></a>

## FAvaOperatorStackExtension::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.h, строка 24 · prototype

```
void FAvaOperatorStackExtension::ExtendToolbarMenu(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830241)

<a id="sym-830254"></a>

## FAvaOperatorStackExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.h, строка 25 · prototype

```
void FAvaOperatorStackExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0831.md#sym-830243)

<a id="sym-830255"></a>

## FAvaOperatorStackExtension::EnableAnimators

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.h, строка 29 · prototype

```
void FAvaOperatorStackExtension::EnableAnimators(bool bInEnable) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830244)

<a id="sym-830256"></a>

## FAvaOperatorStackExtension::OnOperatorStackSpawned

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/OperatorStack/AvaOperatorStackExtension.h, строка 30 · prototype

```
void FAvaOperatorStackExtension::OnOperatorStackSpawned(TSharedRef<SOperatorStackEditorWidget> InWidget)
```

[Разбор связанной реализации](symbols-0831.md#sym-830245)

<a id="sym-830257"></a>

## FAvaOutlinerExtension::StaticStartup

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 45 · function

```
void FAvaOutlinerExtension::StaticStartup()
```

AST · строки 45–72

```
47 Если (!IAvaOutlinerModule::IsLoaded())
49   Вызывает UE_LOGF(AvaLog, Error, "Outliner module not loaded")
50   Завершает вызов без значения
53 Объявляет — IAvaOutlinerModule& OutlinerModule = IAvaOutlinerModule::Get();
55 Вызывает OutlinerModule.GetItemProxyRegistry().RegisterItemProxyWithDefaultFactory<FAvaOutlinerMaterialDesignerProxy, 5>()
57 Вызывает OutlinerModule.GetOnExtendItemProxiesForItem().AddLambda( [](IAvaOutliner& InOutliner, const FAvaOutlinerItemPtr& InItemPtr, TArray<TSharedPtr<FAvaOutlinerItemProxy>>& OutItemProxies) { if (FAvaOutlinerComponent* ComponentItem = InItemPtr->CastTo<FAvaOutlinerComponent>()) { if (UPrimitiveComponent* const PrimitiveComponent = Cast<UPrimitiveComponent>(ComponentItem->GetComponent())) { if (TSharedPtr<FAvaOutlinerItemProxy> MaterialItemProxy = InOutliner.GetOrCreateItemProxy<FAvaOutlinerMaterialDesignerProxy>(InItemPtr)) { OutItemProxies.Add(MaterialItemProxy); } } } } )
```

<a id="sym-830258"></a>

## FAvaOutlinerExtension::StaticStartup::__anona16460010102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 59 · function

```
FAvaOutlinerExtension::StaticStartup::__anona16460010102(IAvaOutliner& InOutliner, const FAvaOutlinerItemPtr& InItemPtr, TArray<TSharedPtr<FAvaOutlinerItemProxy>>& OutItemProxies)
```

Лямбда AST · строки 59–70

```
58 Захват лямбды — []
60 Если (FAvaOutlinerComponent* ComponentItem = InItemPtr->CastTo<FAvaOutlinerComponent>())
62   Если (UPrimitiveComponent* const PrimitiveComponent = Cast<UPrimitiveComponent>(ComponentItem->GetComponent()))
64     Если (TSharedPtr<FAvaOutlinerItemProxy> MaterialItemProxy = InOutliner.GetOrCreateItemProxy<FAvaOutlinerMaterialDesignerProxy>(InItemPtr))
66       Вызывает OutItemProxies.Add(MaterialItemProxy)
```

<a id="sym-830259"></a>

## FAvaOutlinerExtension::FAvaOutlinerExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 74 · function

```
FAvaOutlinerExtension::FAvaOutlinerExtension()
```

AST · строки 74–77

```
75 Инициализирует — : OutlinerCommands(MakeShared<FUICommandList>())
76 Пустое тело функции.
```

<a id="sym-830260"></a>

## FAvaOutlinerExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 79 · function

```
void FAvaOutlinerExtension::Activate()
```

AST · строки 79–93

```
81 Если (UWorld* const World = GetWorld())
83   Если (UAvaOutlinerSubsystem* OutlinerSubsystem = World->GetSubsystem<UAvaOutlinerSubsystem>())
85     Записывает в AvaOutliner значение OutlinerSubsystem->GetOrCreateOutliner(*this)
86     Вызывает AvaOutliner->SetBaseCommandList(OutlinerCommands)
88   Иначе
90     Вызывает UE_LOGF(AvaLog, Warning, "Missing outliner world subsystem on extension activation.")
```

<a id="sym-830261"></a>

## FAvaOutlinerExtension::PostInvokeTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 95 · function

```
void FAvaOutlinerExtension::PostInvokeTabs()
```

AST · строки 95–101

```
97 Если (AvaOutliner.IsValid())
99   Вызывает AvaOutliner->Refresh()
```

<a id="sym-830262"></a>

## FAvaOutlinerExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 103 · function

```
void FAvaOutlinerExtension::Deactivate()
```

Передаёт управление AvaOutliner.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает AvaOutliner.Reset()
```

<a id="sym-830263"></a>

## FAvaOutlinerExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 108 · function

```
void FAvaOutlinerExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 108–114

```
110 Вызывает InCommandList->Append(OutlinerCommands)
112 Вызывает OutlinerCommands->MapAction(FAvaEditorCommands::Get().GroupActors , FExecuteAction::CreateSP(this, &FAvaOutlinerExtension::GroupSelection))
```

<a id="sym-830264"></a>

## FAvaOutlinerExtension::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 116 · function

```
void FAvaOutlinerExtension::RegisterTabSpawners(const TSharedRef<IAvaEditor> & InEditor) const
```

AST · строки 116–122

```
118 Цикл — for (int32 Index = 0; Index < FAvaOutlinerTabSpawner::MaxTabCount; ++Index)
120   Вызывает InEditor->AddTabSpawner<FAvaOutlinerTabSpawner>(Index, InEditor)
```

<a id="sym-830265"></a>

## FAvaOutlinerExtension::ExtendLevelEditorLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 124 · function

```
void FAvaOutlinerExtension::ExtendLevelEditorLayout(FLayoutExtender & InExtender) const
```

AST · строки 124–132

```
126 Цикл — for (int32 Index = 0; Index < FAvaOutlinerTabSpawner::MaxTabCount; ++Index)
128   Вызывает InExtender.ExtendLayout(LevelEditorTabIds::LevelEditorSceneOutliner , ELayoutExtensionPosition::Before , FTabManager::FTab(FAvaOutlinerTabSpawner::GetTabID(Index), ETabState::ClosedTab))
```

<a id="sym-830266"></a>

## FAvaOutlinerExtension::Save

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 134 · function

```
void FAvaOutlinerExtension::Save()
```

AST · строки 134–146

```
136 Объявляет — AAvaScene* const Scene = GetSceneObject<AAvaScene>();
137 Если (!AvaOutliner.IsValid() || !Scene)
139   Завершает вызов без значения
142 Объявляет — FMemoryWriter Writer(Scene->GetOutlinerData());
143 Вызывает AvaOutliner->Serialize(Writer)
144 Вызывает Writer.FlushCache()
145 Вызывает Writer.Close()
```

<a id="sym-830267"></a>

## FAvaOutlinerExtension::Load

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 148 · function

```
void FAvaOutlinerExtension::Load()
```

AST · строки 148–161

```
150 Объявляет — AAvaScene* const Scene = GetSceneObject<AAvaScene>();
151 Если (!AvaOutliner.IsValid() || !Scene || Scene->GetOutlinerData().IsEmpty())
153   Завершает вызов без значения
156 Объявляет — FMemoryReader Reader(Scene->GetOutlinerData());
157 Вызывает Reader.Seek(0)
158 Вызывает AvaOutliner->Serialize(Reader)
159 Вызывает Reader.FlushCache()
160 Вызывает Reader.Close()
```

<a id="sym-830268"></a>

## FAvaOutlinerExtension::NotifyOnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 163 · function

```
void FAvaOutlinerExtension::NotifyOnSelectionChanged(const FAvaEditorSelection & InSelection)
```

AST · строки 163–169

```
165 Если (AvaOutliner.IsValid())
167   Вызывает AvaOutliner->OnObjectSelectionChanged(InSelection)
```

<a id="sym-830269"></a>

## FAvaOutlinerExtension::OnCopyActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 171 · function

```
void FAvaOutlinerExtension::OnCopyActors(FString & OutCopyData,TConstArrayView<AActor * > InActorsToCopy)
```

AST · строки 171–177

```
173 Если (AvaOutliner.IsValid())
175   Вызывает AvaOutliner->OnActorsCopied(OutCopyData, InActorsToCopy)
```

<a id="sym-830270"></a>

## FAvaOutlinerExtension::PrePasteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 179 · function

```
void FAvaOutlinerExtension::PrePasteActors()
```

AST · строки 179–186

```
182 Если (AvaOutliner.IsValid())
184   Вызывает AvaOutliner->SetIgnoreNotify(FAvaOutlinerExtension::NotifyFlags, /*bIgnore*/true)
```

<a id="sym-830271"></a>

## FAvaOutlinerExtension::PostPasteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 188 · function

```
void FAvaOutlinerExtension::PostPasteActors(bool bInPasteSucceeded)
```

AST · строки 188–194

```
190 Если (AvaOutliner.IsValid())
192   Вызывает AvaOutliner->SetIgnoreNotify(FAvaOutlinerExtension::NotifyFlags, /*bIgnore*/false)
```

<a id="sym-830272"></a>

## FAvaOutlinerExtension::OnPasteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 196 · function

```
void FAvaOutlinerExtension::OnPasteActors(FStringView InPastedData,TConstArrayView<FAvaEditorPastedActor> InPastedActors)
```

AST · строки 196–214

```
198 Если (!AvaOutliner.IsValid())
200   Завершает вызов без значения
203 Объявляет — constexpr bool bIncludeDuplicatedActors = false;
204 Объявляет — TMap<FName, AActor*> PastedActors = FAvaEditorPastedActor::BuildPastedActorMap(InPastedActors, bIncludeDuplicatedActors);
205 Объявляет — TMap<AActor*, AActor*> DuplicatedActors = FAvaEditorPastedActor::BuildDuplicatedActorMap(InPastedActors);
207 Вызывает AvaOutliner->SetIgnoreNotify(FAvaOutlinerExtension::NotifyFlags, /*bIgnore*/false)
210 Вызывает AvaOutliner->OnActorsDuplicated(DuplicatedActors)
213 Вызывает AvaOutliner->OnActorsPasted(InPastedData, PastedActors)
```

<a id="sym-830273"></a>

## FAvaOutlinerExtension::ShouldLockOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 216 · function

```
bool FAvaOutlinerExtension::ShouldLockOutliner() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 216–219

```
218 Возвращает false
```

<a id="sym-830274"></a>

## FAvaOutlinerExtension::CanOutlinerProcessActorSpawn

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 221 · function

```
bool FAvaOutlinerExtension::CanOutlinerProcessActorSpawn(AActor * InActor) const
```

AST · строки 221–237

```
223 Если (!IsValid(InActor) || InActor->bIsEditorPreviewActor)
225   Возвращает false
228 Объявляет — const TSharedPtr<IAvaEditor> Editor = GetEditor();
229 Если (!Editor.IsValid())
231   Возвращает false
234 Объявляет — const TSharedPtr<FAvaViewportExtension> ViewportExtension = Editor->FindExtension<FAvaViewportExtension>();
236 Возвращает !ViewportExtension.IsValid() || !ViewportExtension->IsDroppingPreviewActor()
```

<a id="sym-830275"></a>

## FAvaOutlinerExtension::ShouldHideItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 239 · function

```
bool FAvaOutlinerExtension::ShouldHideItem(const FAvaOutlinerItemPtr & InItem) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 239–243

```
242 Возвращает false
```

<a id="sym-830276"></a>

## FAvaOutlinerExtension::OutlinerDuplicateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 245 · function

```
void FAvaOutlinerExtension::OutlinerDuplicateActors(const TArray<AActor * > & InTemplateActors)
```

AST · строки 245–252

```
247 Если (const TSharedPtr<IAvaEditor> Editor = GetEditor())
250   Вызывает Editor->EditDuplicate()
```

<a id="sym-830277"></a>

## FAvaOutlinerExtension::OutlinerDeleteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 254 · function

```
void FAvaOutlinerExtension::OutlinerDeleteActors(const TArray<AActor * > & InDeleteActors)
```

AST · строки 254–261

```
256 Если (const TSharedPtr<IAvaEditor> Editor = GetEditor())
259   Вызывает Editor->EditDelete()
```

<a id="sym-830278"></a>

## FAvaOutlinerExtension::GetOutlinerModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 263 · function

```
FEditorModeTools * FAvaOutlinerExtension::GetOutlinerModeTools() const
```

Возвращает результат GetEditorModeTools без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает GetEditorModeTools()
```

<a id="sym-830279"></a>

## FAvaOutlinerExtension::GetSceneTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 268 · function

```
FAvaSceneTree * FAvaOutlinerExtension::GetSceneTree() const
```

AST · строки 268–272

```
270 Объявляет — IAvaSceneInterface* const SceneInterface = GetSceneObject<IAvaSceneInterface>();
271 Возвращает SceneInterface ? &SceneInterface->GetSceneTree() : nullptr
```

<a id="sym-830280"></a>

## FAvaOutlinerExtension::GetOutlinerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 274 · function

```
UWorld * FAvaOutlinerExtension::GetOutlinerWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает GetWorld()
```

<a id="sym-830281"></a>

## FAvaOutlinerExtension::GetOutlinerDefaultActorSpawnTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 279 · function

```
FTransform FAvaOutlinerExtension::GetOutlinerDefaultActorSpawnTransform() const
```

AST · строки 279–283

```
282 Возвращает FTransform::Identity
```

<a id="sym-830282"></a>

## FAvaOutlinerExtension::ExtendOutlinerToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 285 · function

```
void FAvaOutlinerExtension::ExtendOutlinerToolBar(UToolMenu * InToolBarMenu)
```

AST · строки 285–302

```
287 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
288 Если (!Editor.IsValid())
290   Завершает вызов без значения
293 Если (FToolMenuSection* const MainSection = InToolBarMenu->FindSection("Main"))
295   Объявляет — FToolMenuEntry GroupActorsEntry = FToolMenuEntry::InitToolBarButton(FAvaEditorCommands::Get().GroupActors);
296   Записывает в GroupActorsEntry.Icon значение FSlateIconFinder::FindIconForClass(AAvaNullActor::StaticClass())
297   Записывает в GroupActorsEntry.InsertPosition значение FToolMenuInsert("ViewOptions", EToolMenuInsertType::Before)
298   Вызывает GroupActorsEntry.SetCommandList(Editor->GetCommandList())
300   Вызывает MainSection->AddEntry(GroupActorsEntry)
```

<a id="sym-830283"></a>

## FAvaOutlinerExtension::ExtendOutlinerItemContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 304 · function

```
void FAvaOutlinerExtension::ExtendOutlinerItemContextMenu(UToolMenu * InItemContextMenu)
```

AST · строки 304–337

```
306 Объявляет — UAvaOutlinerItemsContext* const ItemsContext = InItemContextMenu->FindContext<UAvaOutlinerItemsContext>();
307 Если (!ItemsContext || ItemsContext->GetItems().IsEmpty())
309   Завершает вызов без значения
312 Объявляет — FToolMenuSection* ContextActionsSection = InItemContextMenu->FindSection("ContextActions");
313 Если (!ContextActionsSection)
315   Записывает в ContextActionsSection значение &InItemContextMenu->AddSection("ContextActions" , LOCTEXT("ContextActions", "Context Actions") , FToolMenuInsert(NAME_None, EToolMenuInsertType::First))
322 Объявляет — const FAvaEditorCommands& AvaEditorCommands = FAvaEditorCommands::Get();
324 Вызывает ContextActionsSection->AddMenuEntry( AvaEditorCommands.OpenAdvancedRenamerTool_SelectedActors, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Rename") )
331 Вызывает ContextActionsSection->AddMenuEntry( AvaEditorCommands.OpenAdvancedRenamerTool_SharedClassActors, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Rename") )
```

<a id="sym-830284"></a>

## FAvaOutlinerExtension::ExtendOutlinerItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 339 · function

```
void FAvaOutlinerExtension::ExtendOutlinerItemFilters(TArray<TSharedPtr<IAvaOutlinerItemFilter>> & OutItemFilters)
```

AST · строки 339–399

```
341 Вызывает OutItemFilters.Add(MakeShared<FAvaOutlinerItemTypeFilter>(TEXT("Null") , TArray<TSubclassOf<UObject>>{ AAvaNullActor::StaticClass() } , EAvaOutlinerTypeFilterMode::MatchesType , nullptr , LOCTEXT("NullActorFilterTooltip", "Null Actor")))
347 Вызывает OutItemFilters.Add(MakeShared<FAvaOutlinerItemTypeFilter>(TEXT("Modifiers") , TArray<TSubclassOf<UObject>>{ UActorModifierCoreBase::StaticClass() } , EAvaOutlinerTypeFilterMode::MatchesType | EAvaOutlinerTypeFilterMode::ContainerOfType , FSlateIconFinder::FindIconForClass(UActorModifierCoreBase::StaticClass()).GetIcon() , LOCTEXT("ModifiersFilterTooltip", "Modifiers")))
353 Вызывает OutItemFilters.Add(MakeShared<FAvaOutlinerItemTypeFilter>(TEXT("Materials") , TArray<TSubclassOf<UObject>>{ UMaterialInterface::StaticClass() } , EAvaOutlinerTypeFilterMode::MatchesType | EAvaOutlinerTypeFilterMode::ContainerOfType , FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()).GetIcon() , LOCTEXT("MaterialsFilterTooltip", "Materials")))
359 Вызывает OutItemFilters.Add(MakeShared<FAvaOutlinerItemTypeFilter>(TEXT("Animations") , TArray<TSubclassOf<UObject>>{ UAvaSequence::StaticClass() } , EAvaOutlinerTypeFilterMode::MatchesType | EAvaOutlinerTypeFilterMode::ContainerOfType , FSlateIcon(FAppStyle::GetAppStyleSetName(), "UMGEditor.AnimTabIcon").GetIcon() , LOCTEXT("AnimationsFilterTooltip", "Animations")))
365 Вызывает OutItemFilters.Add(MakeShared<FAvaOutlinerItemTypeFilter>(TEXT("Text") , TArray<TSubclassOf<UObject>>{ AAvaTextActor::StaticClass(), AText3DActor::StaticClass() }))
368 Вызывает OutItemFilters.Add(MakeShared<FAvaOutlinerItemTypeFilter>(TEXT("BlueprintActors") , TArray<TSubclassOf<UObject>>{ AActor::StaticClass() } , EAvaOutlinerTypeFilterMode::MatchesType , nullptr , LOCTEXT("BlueprintActorFilterTooltip", "Blueprint Actor") , EClassFlags::CLASS_CompiledFromBlueprint))
375 Вызывает OutItemFilters.Add(MakeShared<FAvaOutlinerItemTypeFilter>(TEXT("ToolboxShapes") , TArray<TSubclassOf<UObject>>{ AAvaShapeActor::StaticClass() } , EAvaOutlinerTypeFilterMode::MatchesType , nullptr , LOCTEXT("ToolboxActorFilterTooltip", "Toolbox Actor")))
381 Вызывает OutItemFilters.Add(MakeShared<FAvaOutlinerItemTypeFilter>(TEXT("Lights") , TArray<TSubclassOf<UObject>>{ ALight::StaticClass(), ASkyLight::StaticClass() } , EAvaOutlinerTypeFilterMode::MatchesType , FSlateIconFinder::FindIconForClass(APointLight::StaticClass()).GetIcon()))
386 Вызывает OutItemFilters.Add(MakeShared<FAvaOutlinerItemTypeFilter>(TEXT("Camera") , TArray<TSubclassOf<UObject>>{ ACameraActor::StaticClass() }))
389 Вызывает OutItemFilters.Add(MakeShared<FAvaOutlinerItemTypeFilter>(TEXT("StaticMesh") , TArray<TSubclassOf<UObject>>{ AStaticMeshActor::StaticClass() }))
392 Вызывает OutItemFilters.Add(MakeShared<FAvaOutlinerItemTypeFilter>(TEXT("SkeletalMesh") , TArray<TSubclassOf<UObject>>{ ASkeletalMeshActor::StaticClass() }))
395 Вызывает OutItemFilters.Add(MakeShared<FAvaOutlinerItemTypeFilter>(TEXT("SceneRig") , FAvaOutlinerItemTypeFilterPassDelegate::CreateSP(this, &FAvaOutlinerExtension::OnSceneRigFilterPass) , FAppStyle::GetBrush(TEXT("LandscapeEditor.NoiseTool")) , LOCTEXT("SceneRigFilterTooltip", "Scene Rig Actors")))
```

<a id="sym-830285"></a>

## FAvaOutlinerExtension::OnSceneRigFilterPass

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 401 · function

```
bool FAvaOutlinerExtension::OnSceneRigFilterPass(FAvaOutlinerFilterType InItem) const
```

AST · строки 401–408

```
403 Если (const FAvaOutlinerActor* const OutlinerActor = InItem.CastTo<FAvaOutlinerActor>())
405   Возвращает IAvaSceneRigEditorModule::Get().IsActiveSceneRigActor(GetWorld(), OutlinerActor->GetActor())
407 Возвращает false
```

<a id="sym-830286"></a>

## FAvaOutlinerExtension::OnOutlinerItemCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 410 · function

```
TOptional<EItemDropZone> FAvaOutlinerExtension::OnOutlinerItemCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem) const
```

AST · строки 410–415

```
414 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-830287"></a>

## FAvaOutlinerExtension::OnOutlinerItemAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 417 · function

```
FReply FAvaOutlinerExtension::OnOutlinerItemAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–422

```
421 Возвращает FReply::Unhandled()
```

<a id="sym-830288"></a>

## FAvaOutlinerExtension::NotifyOutlinerItemRenamed

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 424 · function

```
void FAvaOutlinerExtension::NotifyOutlinerItemRenamed(const FAvaOutlinerItemPtr & InItem)
```

AST · строки 424–440

```
426 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
427 Если (!InItem.IsValid() || !Editor.IsValid())
429   Завершает вызов без значения
433 Объявляет — const FAvaOutlinerObject* ObjectItem = InItem->CastTo<FAvaOutlinerObject>();
434 Объявляет — const TSharedPtr<FAvaSequencerExtension> SequencerExtension = Editor->FindExtension<FAvaSequencerExtension>();
436 Если (ObjectItem && SequencerExtension.IsValid())
438   Вызывает SequencerExtension->OnObjectRenamed(ObjectItem->GetObject(), ObjectItem->GetDisplayName())
```

<a id="sym-830289"></a>

## FAvaOutlinerExtension::NotifyOutlinerItemLockChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 442 · function

```
void FAvaOutlinerExtension::NotifyOutlinerItemLockChanged(const FAvaOutlinerItemPtr & InItem)
```

AST · строки 442–445

```
443 Пустое тело функции.
```

<a id="sym-830290"></a>

## FAvaOutlinerExtension::GetTransformRule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 447 · function

```
const FAttachmentTransformRules & FAvaOutlinerExtension::GetTransformRule(bool bIsPrimaryTransformRule) const
```

Границы Ctags · строки 447–452

```
449 Объявляет — const bool bKeepRelativeWhenGrouping = UAvaEditorSettings::Get()->bKeepRelativeTransformWhenGrouping;
450 Объявляет — const bool bReturnRelative = bIsPrimaryTransformRule == bKeepRelativeWhenGrouping;
451 Возвращает bReturnRelative ? FAttachmentTransformRules::KeepRelativeTransform : FAttachmentTransformRules::KeepWorldTransform
```

<a id="sym-830291"></a>

## FAvaOutlinerExtension::GroupSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.cpp, строка 454 · function

```
void FAvaOutlinerExtension::GroupSelection()
```

AST · строки 454–486

```
456 Объявляет — UWorld* const World = GetOutlinerWorld();
457 Если (!IsValid(World))
459   Завершает вызов без значения
462 Объявляет — FScopedTransaction Transaction(LOCTEXT("EditGroup", "Group"));
463 Вызывает AvaOutliner->SetIgnoreNotify(EAvaOutlinerIgnoreNotifyFlags::Spawn, true)
465 Объявляет — FTransform SpawnTransform;
466 Объявляет — TOptional<FAttachmentTransformRules> TransformRules;
468 Если (UAvaEditorSettings::Get()->bKeepRelativeTransformWhenGrouping)
470   Записывает в SpawnTransform значение FTransform::Identity
471   Записывает в TransformRules значение FAttachmentTransformRules::KeepRelativeTransform
473 Иначе
475   Вызывает SpawnTransform.SetLocation(GetOutlinerModeTools()->GetWidgetLocation())
476   Записывает в TransformRules значение FAttachmentTransformRules::KeepWorldTransform
479 Объявляет — AActor* const GroupActor = World->SpawnActor(AAvaNullActor::StaticClass(), &SpawnTransform);
481 Вызывает AvaOutliner->SetIgnoreNotify(EAvaOutlinerIgnoreNotifyFlags::Spawn, false)
482 Вызывает AvaOutliner->GroupSelection(GroupActor, TransformRules)
485 Вызывает AvaOutliner->Refresh()
```

<a id="sym-830292"></a>

## UE_AVA_TYPE_EXTERNAL

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 12 · prototype

```
UE_AVA_TYPE_EXTERNAL(IAvaOutlinerProvider)
```

[Одноимённые определения макроса](macros.md#macro-1901)

<a id="sym-830293"></a>

## FAvaOutlinerExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 20 · prototype

```
FAvaOutlinerExtension::UE_AVA_INHERITS(FAvaOutlinerExtension,FAvaEditorExtension,IAvaOutlinerProvider)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830294"></a>

## FAvaOutlinerExtension::StaticStartup

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 22 · prototype

```
void FAvaOutlinerExtension::StaticStartup()
```

[Разбор связанной реализации](symbols-0831.md#sym-830257)

<a id="sym-830295"></a>

## FAvaOutlinerExtension::FAvaOutlinerExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 24 · prototype

```
FAvaOutlinerExtension::FAvaOutlinerExtension()
```

[Разбор связанной реализации](symbols-0831.md#sym-830259)

<a id="sym-830296"></a>

## FAvaOutlinerExtension::GetAvaOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 26 · function

```
TSharedPtr<IAvaOutliner> FAvaOutlinerExtension::GetAvaOutliner() const
```

AST · строки 26–26

```
26 Возвращает AvaOutliner
```

<a id="sym-830297"></a>

## FAvaOutlinerExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 29 · prototype

```
void FAvaOutlinerExtension::Activate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830260)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-830298"></a>

## FAvaOutlinerExtension::PostInvokeTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 30 · prototype

```
void FAvaOutlinerExtension::PostInvokeTabs()
```

[Разбор связанной реализации](symbols-0831.md#sym-830261)

<a id="sym-830299"></a>

## FAvaOutlinerExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 31 · prototype

```
void FAvaOutlinerExtension::Deactivate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830262)

<a id="sym-830300"></a>

## FAvaOutlinerExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 32 · prototype

```
void FAvaOutlinerExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0831.md#sym-830263)

<a id="sym-830301"></a>

## FAvaOutlinerExtension::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 33 · prototype

```
void FAvaOutlinerExtension::RegisterTabSpawners(const TSharedRef<IAvaEditor> & InEditor) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830264)

<a id="sym-830302"></a>

## FAvaOutlinerExtension::ExtendLevelEditorLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 34 · prototype

```
void FAvaOutlinerExtension::ExtendLevelEditorLayout(FLayoutExtender & InExtender) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830265)

<a id="sym-830303"></a>

## FAvaOutlinerExtension::Save

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 35 · prototype

```
void FAvaOutlinerExtension::Save()
```

[Разбор связанной реализации](symbols-0831.md#sym-830266)

<a id="sym-830304"></a>

## FAvaOutlinerExtension::Load

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 36 · prototype

```
void FAvaOutlinerExtension::Load()
```

[Разбор связанной реализации](symbols-0831.md#sym-830267)

<a id="sym-830305"></a>

## FAvaOutlinerExtension::NotifyOnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 37 · prototype

```
void FAvaOutlinerExtension::NotifyOnSelectionChanged(const FAvaEditorSelection & InSelection)
```

[Разбор связанной реализации](symbols-0831.md#sym-830268)

<a id="sym-830306"></a>

## FAvaOutlinerExtension::OnCopyActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 38 · prototype

```
void FAvaOutlinerExtension::OnCopyActors(FString & OutCopyData,TConstArrayView<AActor * > InActorsToCopy)
```

[Разбор связанной реализации](symbols-0831.md#sym-830269)

<a id="sym-830307"></a>

## FAvaOutlinerExtension::PrePasteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 39 · prototype

```
void FAvaOutlinerExtension::PrePasteActors()
```

[Разбор связанной реализации](symbols-0831.md#sym-830270)

<a id="sym-830308"></a>

## FAvaOutlinerExtension::PostPasteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 40 · prototype

```
void FAvaOutlinerExtension::PostPasteActors(bool bInPasteSucceeded)
```

[Разбор связанной реализации](symbols-0831.md#sym-830271)

<a id="sym-830309"></a>

## FAvaOutlinerExtension::OnPasteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 41 · prototype

```
void FAvaOutlinerExtension::OnPasteActors(FStringView InPastedData,TConstArrayView<FAvaEditorPastedActor> InPastedActors)
```

[Разбор связанной реализации](symbols-0831.md#sym-830272)

<a id="sym-830310"></a>

## FAvaOutlinerExtension::ShouldCreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 45 · function

```
bool FAvaOutlinerExtension::ShouldCreateWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-830311"></a>

## FAvaOutlinerExtension::ShouldLockOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 46 · prototype

```
bool FAvaOutlinerExtension::ShouldLockOutliner() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830273)

<a id="sym-830312"></a>

## FAvaOutlinerExtension::CanOutlinerProcessActorSpawn

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 47 · prototype

```
bool FAvaOutlinerExtension::CanOutlinerProcessActorSpawn(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830274)

<a id="sym-830313"></a>

## FAvaOutlinerExtension::ShouldHideItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 48 · prototype

```
bool FAvaOutlinerExtension::ShouldHideItem(const FAvaOutlinerItemPtr & InItem) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830275)

<a id="sym-830314"></a>

## FAvaOutlinerExtension::OutlinerDuplicateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 49 · prototype

```
void FAvaOutlinerExtension::OutlinerDuplicateActors(const TArray<AActor * > & InTemplateActors)
```

[Разбор связанной реализации](symbols-0831.md#sym-830276)

<a id="sym-830315"></a>

## FAvaOutlinerExtension::OutlinerDeleteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 50 · prototype

```
void FAvaOutlinerExtension::OutlinerDeleteActors(const TArray<AActor * > & InDeleteActors)
```

[Разбор связанной реализации](symbols-0831.md#sym-830277)

<a id="sym-830316"></a>

## FAvaOutlinerExtension::GetOutlinerModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 51 · prototype

```
FEditorModeTools * FAvaOutlinerExtension::GetOutlinerModeTools() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830278)

<a id="sym-830317"></a>

## FAvaOutlinerExtension::GetSceneTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 52 · prototype

```
FAvaSceneTree * FAvaOutlinerExtension::GetSceneTree() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830279)

<a id="sym-830318"></a>

## FAvaOutlinerExtension::GetOutlinerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 53 · prototype

```
UWorld * FAvaOutlinerExtension::GetOutlinerWorld() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830280)

<a id="sym-830319"></a>

## FAvaOutlinerExtension::GetOutlinerDefaultActorSpawnTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 54 · prototype

```
FTransform FAvaOutlinerExtension::GetOutlinerDefaultActorSpawnTransform() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830281)

<a id="sym-830320"></a>

## FAvaOutlinerExtension::ExtendOutlinerToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 55 · prototype

```
void FAvaOutlinerExtension::ExtendOutlinerToolBar(UToolMenu * InToolBarMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830282)

<a id="sym-830321"></a>

## FAvaOutlinerExtension::ExtendOutlinerItemContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 56 · prototype

```
void FAvaOutlinerExtension::ExtendOutlinerItemContextMenu(UToolMenu * InItemContextMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830283)

<a id="sym-830322"></a>

## FAvaOutlinerExtension::ExtendOutlinerItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 57 · prototype

```
void FAvaOutlinerExtension::ExtendOutlinerItemFilters(TArray<TSharedPtr<class IAvaOutlinerItemFilter>> & OutItemFilters)
```

[Разбор связанной реализации](symbols-0831.md#sym-830284)

<a id="sym-830323"></a>

## FAvaOutlinerExtension::OnOutlinerItemCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 58 · prototype

```
TOptional<EItemDropZone> FAvaOutlinerExtension::OnOutlinerItemCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830286)

<a id="sym-830324"></a>

## FAvaOutlinerExtension::OnOutlinerItemAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 59 · prototype

```
FReply FAvaOutlinerExtension::OnOutlinerItemAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

[Разбор связанной реализации](symbols-0831.md#sym-830287)

<a id="sym-830325"></a>

## FAvaOutlinerExtension::NotifyOutlinerItemRenamed

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 60 · prototype

```
void FAvaOutlinerExtension::NotifyOutlinerItemRenamed(const FAvaOutlinerItemPtr & InItem)
```

[Разбор связанной реализации](symbols-0831.md#sym-830288)

<a id="sym-830326"></a>

## FAvaOutlinerExtension::NotifyOutlinerItemLockChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 61 · prototype

```
void FAvaOutlinerExtension::NotifyOutlinerItemLockChanged(const FAvaOutlinerItemPtr & InItem)
```

[Разбор связанной реализации](symbols-0831.md#sym-830289)

<a id="sym-830327"></a>

## FAvaOutlinerExtension::GetTransformRule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 62 · prototype

```
const FAttachmentTransformRules & FAvaOutlinerExtension::GetTransformRule(bool bIsPrimaryTransformRule) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830290)

<a id="sym-830328"></a>

## FAvaOutlinerExtension::GroupSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 66 · prototype

```
void FAvaOutlinerExtension::GroupSelection()
```

[Разбор связанной реализации](symbols-0831.md#sym-830291)

<a id="sym-830329"></a>

## FAvaOutlinerExtension::OnSceneRigFilterPass

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerExtension.h, строка 68 · prototype

```
bool FAvaOutlinerExtension::OnSceneRigFilterPass(FAvaOutlinerFilterType InItem) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830285)

<a id="sym-830330"></a>

## FAvaOutlinerMaterialDesigner::FAvaOutlinerMaterialDesigner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerMaterialDesigner.cpp, строка 16 · function

```
FAvaOutlinerMaterialDesigner::FAvaOutlinerMaterialDesigner(IAvaOutliner & InOutliner,UMaterialInterface * InMaterial,const FAvaOutlinerItemPtr & InReferencingItem,int32 InMaterialIndex)
```

AST · строки 16–22

```
20 Инициализирует — : FAvaOutlinerMaterial(InOutliner, InMaterial, InReferencingItem, InMaterialIndex)
21 Пустое тело функции.
```

<a id="sym-830331"></a>

## FAvaOutlinerMaterialDesigner::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerMaterialDesigner.cpp, строка 24 · function

```
void FAvaOutlinerMaterialDesigner::Select(FAvaOutlinerScopedSelection & InSelection) const
```

AST · строки 24–33

```
26 Вызывает FAvaOutlinerObjectReference::Select(InSelection)
28 Если (UDynamicMaterialInstance* MaterialDesignerAsset = Cast<UDynamicMaterialInstance>(Material.Get()))
30   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
31   Вызывает AssetTools.OpenEditorForAssets({MaterialDesignerAsset})
```

<a id="sym-830332"></a>

## FAvaOutlinerMaterialDesigner::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerMaterialDesigner.h, строка 18 · prototype

```
FAvaOutlinerMaterialDesigner::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerMaterialDesigner,FAvaOutlinerMaterial)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-830333"></a>

## FAvaOutlinerMaterialDesigner::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerMaterialDesigner.h, строка 26 · prototype

```
void FAvaOutlinerMaterialDesigner::Select(FAvaOutlinerScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830331)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-830334"></a>

## FAvaOutlinerMaterialDesignerProxy::FAvaOutlinerMaterialDesignerProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerMaterialDesignerProxy.cpp, строка 15 · function

```
FAvaOutlinerMaterialDesignerProxy::FAvaOutlinerMaterialDesignerProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

AST · строки 15–18

```
16 Инициализирует — : FAvaOutlinerMaterialProxy(InOutliner, InParentItem)
17 Пустое тело функции.
```

<a id="sym-830335"></a>

## FAvaOutlinerMaterialDesignerProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerMaterialDesignerProxy.cpp, строка 20 · function

```
void FAvaOutlinerMaterialDesignerProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

AST · строки 20–81

```
22 Если (const FAvaOutlinerComponent* const ComponentItem = InParent->CastTo<FAvaOutlinerComponent>())
24   Если (UPrimitiveComponent* const PrimitiveComponent = Cast<UPrimitiveComponent>(ComponentItem->GetComponent()))
26     Объявляет — TArray<UMaterialInterface*> Materials;
27     Вызывает PrimitiveComponent->GetUsedMaterials(Materials)
29     Цикл — for (int32 Index = 0; Index < Materials.Num(); ++Index)
31       Объявляет — UMaterialInterface* const Material = Materials[Index];
32       Если (!Material || !Material->IsA<UDynamicMaterialInstance>())
34         Переходит к следующей итерации — continue;
40       Объявляет — FAvaOutlinerItemPtr MaterialItem = Outliner.FindOrAdd<FAvaOutlinerMaterial>(Material, InParent, Index);
43       Если (!MaterialItem->IsExactlyA<FAvaOutlinerMaterialDesigner>())
45         Вызывает MaterialItem->GetOwnerOutliner()->UnregisterItem(MaterialItem->GetItemId())
47         Если (FAvaOutlinerItemPtr Parent = MaterialItem->GetParent())
49           Объявляет — FAvaOutlinerRemoveItemParams RemoveParams;
50           Записывает в RemoveParams.Item значение MaterialItem
51           Вызывает Parent->RemoveChild(RemoveParams)
54         Записывает в MaterialItem значение Outliner.FindOrAdd<FAvaOutlinerMaterialDesigner>(Material, InParent, Index)
55         Вызывает MaterialItem->SetParent(SharedThis(this))
57         Объявляет — FAvaOutlinerAddItemParams AddParams;
58         Вызывает AddParams.Items.Add(MaterialItem)
59         Записывает в AddParams.Flags значение EAvaOutlinerAddItemFlags::None
60         Вызывает AddChildren(AddParams)
64       Объявляет — const int32 CurrentIndex = OutChildren.IndexOfByPredicate( [MaterialItemId = MaterialItem->GetItemId()](const FAvaOutlinerItemPtr& InElement) { return MaterialItemId == InElement->GetItemId(); });
70       Если (CurrentIndex == INDEX_NONE)
72         Вызывает OutChildren.Add(MaterialItem)
74       Иначе
76         Записывает в OutChildren[CurrentIndex] значение MaterialItem
```

<a id="sym-830336"></a>

## FAvaOutlinerMaterialDesignerProxy::GetProxiedItems::__anon70df1c860102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerMaterialDesignerProxy.cpp, строка 66 · function

```
FAvaOutlinerMaterialDesignerProxy::GetProxiedItems::__anon70df1c860102(const FAvaOutlinerItemPtr& InElement)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [MaterialItemId = MaterialItem->GetItemId()]
67 Возвращает MaterialItemId == InElement->GetItemId()
```

<a id="sym-830337"></a>

## FAvaOutlinerMaterialDesignerProxy::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerMaterialDesignerProxy.h, строка 11 · prototype

```
FAvaOutlinerMaterialDesignerProxy::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerMaterialDesignerProxy,FAvaOutlinerMaterialProxy)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-830338"></a>

## FAvaOutlinerMaterialDesignerProxy::FAvaOutlinerMaterialDesignerProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerMaterialDesignerProxy.h, строка 13 · prototype

```
FAvaOutlinerMaterialDesignerProxy::FAvaOutlinerMaterialDesignerProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

[Разбор связанной реализации](symbols-0831.md#sym-830334)

<a id="sym-830339"></a>

## FAvaOutlinerMaterialDesignerProxy::~FAvaOutlinerMaterialDesignerProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerMaterialDesignerProxy.h, строка 15 · prototype

```
FAvaOutlinerMaterialDesignerProxy::~FAvaOutlinerMaterialDesignerProxy()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-830340"></a>

## FAvaOutlinerMaterialDesignerProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerMaterialDesignerProxy.h, строка 18 · prototype

```
void FAvaOutlinerMaterialDesignerProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

[Разбор связанной реализации](symbols-0831.md#sym-830335)

Комментарий исходника

```
~ Begin FAvaOutlinerItemProxy
```

<a id="sym-830341"></a>

## FAvaOutlinerTabSpawner::GetTabID

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerTabSpawner.cpp, строка 14 · function

```
FName FAvaOutlinerTabSpawner::GetTabID(int32 InOutlinerId)
```

AST · строки 14–17

```
16 Возвращает *FString::Printf(TEXT("AvaOutliner%d"), InOutlinerId + 1)
```

<a id="sym-830342"></a>

## FAvaOutlinerTabSpawner::FAvaOutlinerTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerTabSpawner.cpp, строка 19 · function

```
FAvaOutlinerTabSpawner::FAvaOutlinerTabSpawner(int32 InOutlinerId,const TSharedRef<IAvaEditor> & InEditor)
```

AST · строки 19–28

```
20 Инициализирует — : FAvaTabSpawner(InEditor, FAvaOutlinerTabSpawner::GetTabID(InOutlinerId)) , OutlinerViewId(InOutlinerId)
23 Записывает в TabLabel значение FText::Format(LOCTEXT("OtherTabLabels", "Motion Design Outliner {0}"), FText::AsNumber(OutlinerViewId + 1))
25 Записывает в TabTooltipText значение LOCTEXT("TabTooltip", "Motion Design Outliner")
27 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner")
```

<a id="sym-830343"></a>

## FAvaOutlinerTabSpawner::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerTabSpawner.cpp, строка 30 · function

```
TSharedRef<SWidget> FAvaOutlinerTabSpawner::CreateTabBody()
```

AST · строки 30–61

```
32 Объявляет — const TSharedPtr<IAvaEditor> Editor = EditorWeak.Pin();
33 Если (!Editor.IsValid())
35   Возвращает GetNullWidget()
38 Объявляет — const TSharedPtr<FAvaOutlinerExtension> OutlinerExtension = Editor->FindExtension<FAvaOutlinerExtension>();
39 Если (!OutlinerExtension.IsValid())
41   Возвращает GetNullWidget()
44 Объявляет — const TSharedPtr<IAvaOutliner> Outliner = OutlinerExtension->GetAvaOutliner();
45 Если (!Outliner.IsValid())
47   Возвращает GetNullWidget()
50 Объявляет — TSharedPtr<IAvaOutlinerView> OutlinerView = Outliner->GetOutlinerView(OutlinerViewId);
51 Если (!OutlinerView.IsValid())
53   Записывает в OutlinerView значение Outliner->RegisterOutlinerView(OutlinerViewId)
56 Если (!ensure(OutlinerView.IsValid()))
58   Возвращает GetNullWidget()
60 Возвращает OutlinerView->GetOutlinerWidget()
```

<a id="sym-830344"></a>

## FAvaOutlinerTabSpawner::RegisterTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerTabSpawner.cpp, строка 63 · function

```
FTabSpawnerEntry & FAvaOutlinerTabSpawner::RegisterTabSpawner(const TSharedRef<FTabManager> & InTabManager,const TSharedPtr<FWorkspaceItem> & InWorkspaceMenu)
```

Границы Ctags · строки 63–77

```
65 Объявляет — TSharedRef<FWorkspaceItem> GroupItem = InWorkspaceMenu.ToSharedRef();
67 Если (const TSharedPtr<IAvaEditor> Editor = EditorWeak.Pin())
69   Если (const TSharedPtr<FWorkspaceItem>& OutlinerCategory = Editor->GetOutlinerCategory())
71     Записывает в GroupItem значение OutlinerCategory.ToSharedRef()
75 Возвращает FAvaTabSpawner::RegisterTabSpawner(InTabManager, nullptr) .SetGroup(GroupItem)
```

<a id="sym-830345"></a>

## FAvaOutlinerTabSpawner::GetTabID

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerTabSpawner.h, строка 11 · prototype

```
FName FAvaOutlinerTabSpawner::GetTabID(int32 InOutlinerId=0)
```

[Разбор связанной реализации](symbols-0831.md#sym-830341)

<a id="sym-830346"></a>

## FAvaOutlinerTabSpawner::FAvaOutlinerTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerTabSpawner.h, строка 13 · prototype

```
FAvaOutlinerTabSpawner::FAvaOutlinerTabSpawner(int32 InOutlinerId,const TSharedRef<IAvaEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0831.md#sym-830342)

<a id="sym-830347"></a>

## FAvaOutlinerTabSpawner::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerTabSpawner.h, строка 16 · prototype

```
TSharedRef<SWidget> FAvaOutlinerTabSpawner::CreateTabBody()
```

[Разбор связанной реализации](symbols-0831.md#sym-830343)

Комментарий исходника

```
~ Begin IAvaTabSpawner
```

<a id="sym-830348"></a>

## FAvaOutlinerTabSpawner::RegisterTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Outliner/AvaOutlinerTabSpawner.h, строка 17 · prototype

```
FTabSpawnerEntry & FAvaOutlinerTabSpawner::RegisterTabSpawner(const TSharedRef<FTabManager> & InTabManager,const TSharedPtr<FWorkspaceItem> & InWorkspaceMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830344)

<a id="sym-830349"></a>

## FAvaRCExtension::GetRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.cpp, строка 19 · function

```
URemoteControlPreset * FAvaRCExtension::GetRemoteControlPreset() const
```

AST · строки 19–23

```
21 Объявляет — const IAvaSceneInterface* const Scene = GetSceneObject<IAvaSceneInterface>();
22 Возвращает Scene ? Scene->GetRemoteControlPreset() : nullptr
```

<a id="sym-830350"></a>

## FAvaRCExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.cpp, строка 25 · function

```
void FAvaRCExtension::Activate()
```

AST · строки 25–29

```
27 Вызывает RegisterSignatureCustomization()
28 Вызывает OpenRemoteControlTab(/*bCreateIfNotFound*/false)
```

<a id="sym-830351"></a>

## FAvaRCExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.cpp, строка 31 · function

```
void FAvaRCExtension::Deactivate()
```

AST · строки 31–35

```
33 Вызывает CloseRemoteControlTab()
34 Вызывает UnregisterSignatureCustomization()
```

<a id="sym-830352"></a>

## FAvaRCExtension::ExtendLevelEditorLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.cpp, строка 37 · function

```
void FAvaRCExtension::ExtendLevelEditorLayout(FLayoutExtender & InExtender) const
```

AST · строки 37–44

```
39 Объявляет — const FName RemoteControlTabId(TEXT("RemoteControl_RemoteControlPanel"));
41 Вызывает InExtender.ExtendLayout(LevelEditorTabIds::Sequencer , ELayoutExtensionPosition::Before , FTabManager::FTab(RemoteControlTabId, ETabState::ClosedTab))
```

<a id="sym-830353"></a>

## FAvaRCExtension::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.cpp, строка 46 · function

```
void FAvaRCExtension::ExtendToolbarMenu(UToolMenu & InMenu)
```

AST · строки 46–67

```
48 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(DefaultSectionName);
50 Объявляет — const FSlateIcon RemoteControlIcon(TEXT("RemoteControlPanelStyle"), "Icons.RemoteControlPanel");
52 Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton(TEXT("RemoteControlButton") , FExecuteAction::CreateSP(this, &FAvaRCExtension::OpenRemoteControlTab, /*bCreateIfNotFound*/true) , LOCTEXT("RemoteControlLabel" , "Remote Control") , LOCTEXT("RemoteControlTooltip", "Opens the Remote Control Editor for the given Scene") , RemoteControlIcon));
58 Записывает в Entry.StyleNameOverride значение "CalloutToolbar"
60 Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton(TEXT("RemoteControlComboButton") , FUIAction() , FNewToolMenuDelegate::CreateSP(this, &FAvaRCExtension::GenerateRemoteControlOptions) , LOCTEXT("RemoteControlOptionsLabel", "Remote Control Options") , LOCTEXT("RemoteControlOptionsTooltip", "Remote Control Options") , RemoteControlIcon , /*bSimpleComboBox*/true))
```

<a id="sym-830354"></a>

## FAvaRCExtension::OnSceneObjectChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.cpp, строка 69 · function

```
void FAvaRCExtension::OnSceneObjectChanged(UObject * InOldSceneObject,UObject * InNewSceneObject)
```

AST · строки 69–107

```
71 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
72 Если (!Editor.IsValid())
74   Завершает вызов без значения
77 Объявляет — TSharedPtr<IToolkitHost> ToolkitHost = Editor->GetToolkitHost();
78 Если (!ToolkitHost.IsValid())
80   Завершает вызов без значения
83 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
84 Вызывает check(AssetEditorSubsystem)
86 Если (const IAvaSceneInterface* OldScene = Cast<IAvaSceneInterface>(InOldSceneObject))
88   Если (URemoteControlPreset* OldPreset = OldScene->GetRemoteControlPreset())
90     Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(OldPreset)
94 Если (const IAvaSceneInterface* NewScene = Cast<IAvaSceneInterface>(InNewSceneObject))
96   Если (URemoteControlPreset* NewPreset = NewScene->GetRemoteControlPreset())
102     Записывает в NewPreset->SelectedWorld значение InNewSceneObject->GetTypedOuter<UWorld>()
104     Вызывает AssetEditorSubsystem->OpenEditorForAsset(NewPreset, EToolkitMode::WorldCentric, ToolkitHost)
```

<a id="sym-830355"></a>

## FAvaRCExtension::OpenRemoteControlTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.cpp, строка 109 · function

```
void FAvaRCExtension::OpenRemoteControlTab(bool bInCreateIfNotFound) const
```

AST · строки 109–156

```
111 Объявляет — IAvaSceneInterface* const Scene = GetSceneObject<IAvaSceneInterface>();
112 Если (!Scene)
114   Завершает вызов без значения
117 Объявляет — URemoteControlPreset* RemoteControlPreset = Scene->GetRemoteControlPreset();
118 Если (!RemoteControlPreset)
120   Если (!bInCreateIfNotFound)
122     Завершает вызов без значения
125   Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo , LOCTEXT("CreateRCPresetMessage", "Remote Control Preset is not present in this level. Do you wish to create it?") , LOCTEXT("CreateRCPresetTitle", "Create Remote Control Preset"));
129   Если (Response != EAppReturnType::Yes)
131     Завершает вызов без значения
134   Записывает в RemoteControlPreset значение Scene->GetOrCreateRemoteControlPreset()
135   Если (!RemoteControlPreset)
137     Завершает вызов без значения
141 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
142 Если (!Editor.IsValid())
144   Завершает вызов без значения
147 Объявляет — TSharedPtr<IToolkitHost> ToolkitHost = Editor->GetToolkitHost();
148 Если (!ToolkitHost.IsValid())
150   Завершает вызов без значения
153 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
154 Вызывает check(AssetEditorSubsystem)
155 Вызывает AssetEditorSubsystem->OpenEditorForAsset(RemoteControlPreset, EToolkitMode::WorldCentric, ToolkitHost)
```

<a id="sym-830356"></a>

## FAvaRCExtension::CloseRemoteControlTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.cpp, строка 158 · function

```
void FAvaRCExtension::CloseRemoteControlTab() const
```

AST · строки 158–167

```
160 Если (URemoteControlPreset* const RemoteControlPreset = GetRemoteControlPreset())
162   Если (UAssetEditorSubsystem* const AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
164     Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(RemoteControlPreset)
```

<a id="sym-830357"></a>

## FAvaRCExtension::RegisterSignatureCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.cpp, строка 169 · function

```
void FAvaRCExtension::RegisterSignatureCustomization()
```

AST · строки 169–175

```
171 Вызывает UnregisterSignatureCustomization()
173 Записывает в SignatureCustomization значение MakeShared<FAvaRCSignatureCustomization>()
174 Вызывает IRemoteControlUIModule::Get().RegisterSignatureCustomization(SignatureCustomization)
```

<a id="sym-830358"></a>

## FAvaRCExtension::UnregisterSignatureCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.cpp, строка 177 · function

```
void FAvaRCExtension::UnregisterSignatureCustomization()
```

AST · строки 177–190

```
179 Если (!SignatureCustomization.IsValid())
181   Завершает вызов без значения
184 Если (IRemoteControlUIModule* RCUIModule = FModuleManager::GetModulePtr<IRemoteControlUIModule>(TEXT("RemoteControlUI")))
186   Вызывает RCUIModule->UnregisterSignatureCustomization(SignatureCustomization)
189 Вызывает SignatureCustomization.Reset()
```

<a id="sym-830359"></a>

## FAvaRCExtension::CanDeleteRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.cpp, строка 192 · function

```
bool FAvaRCExtension::CanDeleteRemoteControlPreset() const
```

AST · строки 192–195

```
194 Возвращает !!GetRemoteControlPreset()
```

<a id="sym-830360"></a>

## FAvaRCExtension::DeleteRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.cpp, строка 197 · function

```
void FAvaRCExtension::DeleteRemoteControlPreset()
```

AST с фрагментами · строки 197–217

```
199 Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo , LOCTEXT("DeleteRemoteControlMessage", "Do you wish to delete the Remote Control Preset? (experimental)") , LOCTEXT("DeleteRemoteControlTitle", "Delete Remote Control Preset"));
203 Если (Response != EAppReturnType::Yes)
205   Завершает вызов без значения
208 Вызывает CloseRemoteControlTab()
210 Если (IAvaSceneInterface* const Scene = GetSceneObject<IAvaSceneInterface>())
212   Объявляет — constexpr bool bCallModify = true;
213   Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS Scene->DestroyRemoteControlPreset(bCallModify);
215   Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-830361"></a>

## FAvaRCExtension::GenerateRemoteControlOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.cpp, строка 219 · function

```
void FAvaRCExtension::GenerateRemoteControlOptions(UToolMenu * InMenu)
```

AST · строки 219–230

```
221 Объявляет — FToolMenuSection& GeneralSection = InMenu->FindOrAddSection(TEXT("GeneralSection"), LOCTEXT("GeneralSectionLabel", "General"));
223 Вызывает GeneralSection.AddMenuEntry(TEXT("DeleteRemoteControl") , LOCTEXT("DeleteRemoteControlLabel", "Delete Remote Control (experimental)") , LOCTEXT("DeleteRemoteControlTooltip", "Deletes the existing embedded Remote Control.") , TAttribute<FSlateIcon>() , FUIAction(FExecuteAction::CreateSP(this, &FAvaRCExtension::DeleteRemoteControlPreset) , FCanExecuteAction::CreateSP(this, &FAvaRCExtension::CanDeleteRemoteControlPreset)) , EUserInterfaceActionType::Button)
```

<a id="sym-830362"></a>

## FAvaRCExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 14 · prototype

```
FAvaRCExtension::UE_AVA_INHERITS(FAvaRCExtension,FAvaEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830363"></a>

## FAvaRCExtension::~FAvaRCExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 16 · prototype

```
FAvaRCExtension::~FAvaRCExtension()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-830364"></a>

## FAvaRCExtension::GetRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 18 · prototype

```
URemoteControlPreset * FAvaRCExtension::GetRemoteControlPreset() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830349)

<a id="sym-830365"></a>

## FAvaRCExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 21 · prototype

```
void FAvaRCExtension::Activate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830350)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-830366"></a>

## FAvaRCExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 22 · prototype

```
void FAvaRCExtension::Deactivate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830351)

<a id="sym-830367"></a>

## FAvaRCExtension::ExtendLevelEditorLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 23 · prototype

```
void FAvaRCExtension::ExtendLevelEditorLayout(FLayoutExtender & InExtender) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830352)

<a id="sym-830368"></a>

## FAvaRCExtension::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 24 · prototype

```
void FAvaRCExtension::ExtendToolbarMenu(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830353)

<a id="sym-830369"></a>

## FAvaRCExtension::OnSceneObjectChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 25 · prototype

```
void FAvaRCExtension::OnSceneObjectChanged(UObject * InOldSceneObject,UObject * InNewSceneObject)
```

[Разбор связанной реализации](symbols-0831.md#sym-830354)

<a id="sym-830370"></a>

## FAvaRCExtension::OpenRemoteControlTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 29 · prototype

```
void FAvaRCExtension::OpenRemoteControlTab(bool bInCreateIfNotFound) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830355)

<a id="sym-830371"></a>

## FAvaRCExtension::CloseRemoteControlTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 30 · prototype

```
void FAvaRCExtension::CloseRemoteControlTab() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830356)

<a id="sym-830372"></a>

## FAvaRCExtension::RegisterSignatureCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 32 · prototype

```
void FAvaRCExtension::RegisterSignatureCustomization()
```

[Разбор связанной реализации](symbols-0831.md#sym-830357)

<a id="sym-830373"></a>

## FAvaRCExtension::UnregisterSignatureCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 33 · prototype

```
void FAvaRCExtension::UnregisterSignatureCustomization()
```

[Разбор связанной реализации](symbols-0831.md#sym-830358)

<a id="sym-830374"></a>

## FAvaRCExtension::CanDeleteRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 36 · prototype

```
bool FAvaRCExtension::CanDeleteRemoteControlPreset() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830359)

Комментарий исходника

```
Determines whether the scene's rc preset can be deleted
```

<a id="sym-830375"></a>

## FAvaRCExtension::DeleteRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 39 · prototype

```
void FAvaRCExtension::DeleteRemoteControlPreset()
```

[Разбор связанной реализации](symbols-0831.md#sym-830360)

Комментарий исходника

```
Deletes the scene's rc preset (if any)
```

<a id="sym-830376"></a>

## FAvaRCExtension::GenerateRemoteControlOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCExtension.h, строка 42 · prototype

```
void FAvaRCExtension::GenerateRemoteControlOptions(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830361)

Комментарий исходника

```
Generates the sub-menu options for remote control
```

<a id="sym-830377"></a>

## FAvaRCSignatureCustomization::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCSignatureCustomization.cpp, строка 8 · function

```
bool FAvaRCSignatureCustomization::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,IRCSignatureItem * InSignatureItem) const
```

AST · строки 8–11

```
10 Возвращает InDragDropEvent.GetOperationAs<FAvaOutlinerItemDragDropOp>().IsValid()
```

<a id="sym-830378"></a>

## FAvaRCSignatureCustomization::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCSignatureCustomization.cpp, строка 13 · function

```
FReply FAvaRCSignatureCustomization::AcceptDrop(const FDragDropEvent & InDragDropEvent,IRCSignatureItem * InSignatureItem) const
```

AST · строки 13–27

```
16 Если (TSharedPtr<FAvaOutlinerItemDragDropOp> OutlinerDragDrop = InDragDropEvent.GetOperationAs<FAvaOutlinerItemDragDropOp>())
18   Объявляет — TArray<TWeakObjectPtr<AActor>> DragDropActors;
19   Вызывает OutlinerDragDrop->GetDragDropOpActors(DragDropActors)
21   Объявляет — TArray<TWeakObjectPtr<UObject>> DragDropObjects(MoveTemp(DragDropActors));
22   Вызывает InSignatureItem->ApplySignature(DragDropObjects)
23   Возвращает FReply::Handled()
26 Возвращает FReply::Unhandled()
```

<a id="sym-830379"></a>

## FAvaRCSignatureCustomization::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCSignatureCustomization.h, строка 10 · prototype

```
bool FAvaRCSignatureCustomization::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,IRCSignatureItem * InSignatureItem) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830377)

Комментарий исходника

```
~ Begin IRCSignatureCustomization
```

<a id="sym-830380"></a>

## FAvaRCSignatureCustomization::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/RemoteControl/AvaRCSignatureCustomization.h, строка 11 · prototype

```
FReply FAvaRCSignatureCustomization::AcceptDrop(const FDragDropEvent & InDragDropEvent,IRCSignatureItem * InSignatureItem) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830378)

<a id="sym-830381"></a>

## FAvaOutlinerSVGActorContextMenu::OnExtendOutlinerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/SVGImporter/AvaOutlinerSVGActorContextMenu.cpp, строка 11 · function

```
void FAvaOutlinerSVGActorContextMenu::OnExtendOutlinerContextMenu(UToolMenu * InToolMenu)
```

AST · строки 11–25

```
13 Если (!InToolMenu)
15   Завершает вызов без значения
18 Объявляет — TSet<TWeakObjectPtr<AActor>> OutObjects;
19 Вызывает GetActorItems(InToolMenu, OutObjects)
21 Если (!OutObjects.IsEmpty())
23   Вызывает AddSVGActorMenuEntries(InToolMenu, OutObjects)
```

<a id="sym-830382"></a>

## FAvaOutlinerSVGActorContextMenu::GetActorItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/SVGImporter/AvaOutlinerSVGActorContextMenu.cpp, строка 27 · function

```
void FAvaOutlinerSVGActorContextMenu::GetActorItems(const UToolMenu * InToolMenu,TSet<TWeakObjectPtr<AActor>> & InActors)
```

AST · строки 27–50

```
29 Если (const UAvaOutlinerItemsContext* OutlinerItemsContext = InToolMenu->Context.FindContext<UAvaOutlinerItemsContext>())
31   Если (!IsValid(OutlinerItemsContext))
33     Завершает вызов без значения
36   Перебор — for (FAvaOutlinerItemWeakPtr ItemWeak : OutlinerItemsContext->GetItems())
38     Объявляет — const TSharedPtr<IAvaOutlinerItem> Item = ItemWeak.Pin();
41     Если (const FAvaOutlinerActor* ActorItem = Item->CastTo<FAvaOutlinerActor>())
43       Если (AActor* Actor = ActorItem->GetActor())
45         Вызывает InActors.Add(Actor)
```

<a id="sym-830383"></a>

## FAvaOutlinerSVGActorContextMenu::AddSVGActorMenuEntries

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/SVGImporter/AvaOutlinerSVGActorContextMenu.cpp, строка 52 · function

```
void FAvaOutlinerSVGActorContextMenu::AddSVGActorMenuEntries(UToolMenu * InToolMenu,const TSet<TWeakObjectPtr<AActor>> & InActors)
```

AST · строки 52–55

```
54 Вызывает ISVGImporterEditorModule::Get().AddSVGActorMenuEntries(InToolMenu, InActors)
```

<a id="sym-830384"></a>

## FAvaOutlinerSVGActorContextMenu::OnExtendOutlinerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/SVGImporter/AvaOutlinerSVGActorContextMenu.h, строка 14 · prototype

```
void FAvaOutlinerSVGActorContextMenu::OnExtendOutlinerContextMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830381)

Комментарий исходника

```
Extend outliner context menu
```

<a id="sym-830385"></a>

## FAvaOutlinerSVGActorContextMenu::GetActorItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/SVGImporter/AvaOutlinerSVGActorContextMenu.h, строка 17 · prototype

```
void FAvaOutlinerSVGActorContextMenu::GetActorItems(const UToolMenu * InToolMenu,TSet<TWeakObjectPtr<AActor>> & InActors)
```

[Разбор связанной реализации](symbols-0831.md#sym-830382)

<a id="sym-830386"></a>

## FAvaOutlinerSVGActorContextMenu::AddSVGActorMenuEntries

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/SVGImporter/AvaOutlinerSVGActorContextMenu.h, строка 18 · prototype

```
void FAvaOutlinerSVGActorContextMenu::AddSVGActorMenuEntries(UToolMenu * InToolMenu,const TSet<TWeakObjectPtr<AActor>> & InActors)
```

[Разбор связанной реализации](symbols-0831.md#sym-830383)

<a id="sym-830387"></a>

## UE::AvaEditor::Private::InitDefaultSceneActor_DefaultRoot

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 60 · prototype

```
void UE::AvaEditor::Private::InitDefaultSceneActor_DefaultRoot(TSharedRef<IAvaEditor> InEditor,const FAvaSceneDefaultActorList & InActorResponses,AActor * InActor)
```

[Разбор связанной реализации](symbols-0831.md#sym-830393)

<a id="sym-830388"></a>

## UE::AvaEditor::Private::InitDefaultSceneActor_DirectionalLight

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 61 · prototype

```
void UE::AvaEditor::Private::InitDefaultSceneActor_DirectionalLight(TSharedRef<IAvaEditor> InEditor,const FAvaSceneDefaultActorList & InActorResponses,AActor * InActor)
```

[Разбор связанной реализации](symbols-0831.md#sym-830394)

<a id="sym-830389"></a>

## UE::AvaEditor::Private::InitDefaultSceneActor_SkyLight

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 62 · prototype

```
void UE::AvaEditor::Private::InitDefaultSceneActor_SkyLight(TSharedRef<IAvaEditor> InEditor,const FAvaSceneDefaultActorList & InActorResponses,AActor * InActor)
```

[Разбор связанной реализации](symbols-0831.md#sym-830395)

<a id="sym-830390"></a>

## UE::AvaEditor::Private::InitDefaultSceneActor_PostProcessVolume

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 63 · prototype

```
void UE::AvaEditor::Private::InitDefaultSceneActor_PostProcessVolume(TSharedRef<IAvaEditor> InEditor,const FAvaSceneDefaultActorList & InActorResponses,AActor * InActor)
```

[Разбор связанной реализации](symbols-0831.md#sym-830396)

<a id="sym-830391"></a>

## UE::AvaEditor::Private::InitDefaultSceneActor_Camera

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 64 · prototype

```
void UE::AvaEditor::Private::InitDefaultSceneActor_Camera(TSharedRef<IAvaEditor> InEditor,const FAvaSceneDefaultActorList & InActorResponses,AActor * InActor)
```

[Разбор связанной реализации](symbols-0831.md#sym-830397)

<a id="sym-830392"></a>

## UE::AvaEditor::Private::GetActorFromResponses

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 110 · function

```
AActor * UE::AvaEditor::Private::GetActorFromResponses(TSharedRef<IAvaEditor> InEditor,const FAvaSceneDefaultActorList & InActorResponses,FName InName)
```

AST · строки 110–118

```
112 Если (const TSharedRef<FAvaSceneDefaultActorResponse>* ActorInput = InActorResponses.Find(InName))
114   Возвращает (*ActorInput)->SelectedActor.Get()
117 Возвращает nullptr
```

<a id="sym-830393"></a>

## UE::AvaEditor::Private::InitDefaultSceneActor_DefaultRoot

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 120 · function

```
void UE::AvaEditor::Private::InitDefaultSceneActor_DefaultRoot(TSharedRef<IAvaEditor> InEditor,const FAvaSceneDefaultActorList & InActorResponses,AActor * InActor)
```

AST · строки 120–129

```
122 Если (!InActor)
124   Завершает вызов без значения
127 Вызывает InActor->SetActorLocation(FVector(-500, 0, 250))
128 Вызывает InActor->SetActorLabel(TEXT("Default Scene"))
```

<a id="sym-830394"></a>

## UE::AvaEditor::Private::InitDefaultSceneActor_DirectionalLight

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 131 · function

```
void UE::AvaEditor::Private::InitDefaultSceneActor_DirectionalLight(TSharedRef<IAvaEditor> InEditor,const FAvaSceneDefaultActorList & InActorResponses,AActor * InActor)
```

AST · строки 131–159

```
133 Объявляет — ADirectionalLight* DirectionalLight = Cast<ADirectionalLight>(InActor);
135 Если (!DirectionalLight)
137   Завершает вызов без значения
140 Объявляет — using namespace UE::AvaEditor::Private;
142 Объявляет — ULightComponent* const LightComponent = DirectionalLight->GetLightComponent();
144 Вызывает LightComponent->SetIntensity(DefaultSceneProfile.DirectionalLightIntensity)
145 Вызывает LightComponent->SetLightColor(DefaultSceneProfile.DirectionalLightColor.ToFColor(true))
146 Вызывает LightComponent->SetMobility(EComponentMobility::Movable)
148 Если (AActor* DefaultRoot = GetActorFromResponses(InEditor, InActorResponses, DefaultSceneActorNames::DefaultRoot))
150   Объявляет — static FTransform Transform = { FRotator::ZeroRotator, FVector(0, 0, 50), FVector::OneVector };
156   Вызывает DirectionalLight->AttachToActor(DefaultRoot, FAttachmentTransformRules::KeepWorldTransform)
157   Вызывает DirectionalLight->SetActorRelativeTransform(Transform)
```

<a id="sym-830395"></a>

## UE::AvaEditor::Private::InitDefaultSceneActor_SkyLight

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 161 · function

```
void UE::AvaEditor::Private::InitDefaultSceneActor_SkyLight(TSharedRef<IAvaEditor> InEditor,const FAvaSceneDefaultActorList & InActorResponses,AActor * InActor)
```

AST · строки 161–199

```
163 Объявляет — ASkyLight* SkyLight = Cast<ASkyLight>(InActor);
165 Если (!SkyLight)
167   Завершает вызов без значения
170 Объявляет — USkyLightComponent* const SkyLightComponent = SkyLight->GetLightComponent();
171 Записывает в SkyLightComponent->bLowerHemisphereIsBlack значение false
172 Записывает в SkyLightComponent->SourceType значение ESkyLightSourceType::SLS_SpecifiedCubemap
173 Записывает в SkyLightComponent->Mobility значение EComponentMobility::Movable
174 Записывает в SkyLightComponent->Intensity значение DefaultSceneProfile.SkyLightIntensity
175 Записывает в SkyLightComponent->SourceCubemapAngle значение DefaultSceneProfile.LightingRigRotation
178 Объявляет — UObject* LoadedObject = LoadObject<UObject>(nullptr, *DefaultSceneProfile.EnvironmentCubeMapPath);
180 Цикл с условием — while (const UObjectRedirector* Redirector = Cast<UObjectRedirector>(LoadedObject))
182   Записывает в LoadedObject значение Redirector->DestinationObject
185 Вызывает SkyLightComponent->SetCubemap(Cast<UTextureCube>(LoadedObject))
186 Вызывает SkyLightComponent->SetVisibility(DefaultSceneProfile.bUseSkyLighting, true)
188 Если (AActor* DefaultRoot = GetActorFromResponses(InEditor, InActorResponses, DefaultSceneActorNames::DefaultRoot))
190   Объявляет — static FTransform Transform = { FRotator::ZeroRotator, FVector(0, 0, 100), FVector::OneVector };
196   Вызывает SkyLight->AttachToActor(DefaultRoot, FAttachmentTransformRules::KeepWorldTransform)
197   Вызывает SkyLight->SetActorRelativeTransform(Transform)
```

<a id="sym-830396"></a>

## UE::AvaEditor::Private::InitDefaultSceneActor_PostProcessVolume

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 201 · function

```
void UE::AvaEditor::Private::InitDefaultSceneActor_PostProcessVolume(TSharedRef<IAvaEditor> InEditor,const FAvaSceneDefaultActorList & InActorResponses,AActor * InActor)
```

AST · строки 201–219

```
203 Если (!InActor)
205   Завершает вызов без значения
208 Если (AActor* DefaultRoot = GetActorFromResponses(InEditor, InActorResponses, DefaultSceneActorNames::DefaultRoot))
210   Объявляет — static FTransform Transform = { FRotator::ZeroRotator, FVector(0, 0, 150), FVector::OneVector };
216   Вызывает InActor->AttachToActor(DefaultRoot, FAttachmentTransformRules::KeepWorldTransform)
217   Вызывает InActor->SetActorRelativeTransform(Transform)
```

<a id="sym-830397"></a>

## UE::AvaEditor::Private::InitDefaultSceneActor_Camera

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 221 · function

```
void UE::AvaEditor::Private::InitDefaultSceneActor_Camera(TSharedRef<IAvaEditor> InEditor,const FAvaSceneDefaultActorList & InActorResponses,AActor * InActor)
```

AST · строки 221–254

```
223 Объявляет — AAvaCineCameraActor* Camera = Cast<AAvaCineCameraActor>(InActor);
225 Если (!Camera)
227   Завершает вызов без значения
230 Если (AActor* DefaultRoot = GetActorFromResponses(InEditor, InActorResponses, DefaultSceneActorNames::DefaultRoot))
232   Объявляет — FTransform Transform = FTransform::Identity;
233   Вызывает Transform.SetLocation(FVector(-UAvaEditorSettings::Get()->CameraDistance, 0, 0))
235   Вызывает Camera->AttachToActor(DefaultRoot, FAttachmentTransformRules::KeepWorldTransform)
236   Вызывает Camera->SetActorRelativeTransform(Transform)
239 Вызывает Camera->Configure(UAvaEditorSettings::Get()->CameraDistance)
240 Вызывает Camera->SetLockLocation(true)
242 Объявляет — TSharedPtr<FAvaViewportExtension> ViewportExtension = InEditor->FindExtension<FAvaViewportExtension>();
244 Перебор — for (const TSharedPtr<IAvaViewportClient>& ViewportClient : ViewportExtension->GetViewportClients())
246   Если (!ViewportClient->IsMotionDesignViewport())
248     Переходит к следующей итерации — continue;
251   Вызывает ViewportClient->SetViewTarget(Camera)
252   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-830398"></a>

## UE::AvaEditor::Private::GeneratorInitialActorResponses

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 256 · function

```
TMap<FName,TSharedRef<FAvaSceneDefaultActorResponse>> UE::AvaEditor::Private::GeneratorInitialActorResponses(UWorld * InWorld)
```

AST · строки 256–318

```
258 Объявляет — TMap<FName, TSharedRef<FAvaSceneDefaultActorResponse>> ActorResponses;
261 Объявляет — TMap<FObjectKey, TTuple<TArray<TWeakObjectPtr<AActor>>, int32>> FoundActors;
263 Перебор — for (const TPair<FName, FAvaSceneDefaultActor>& DefaultPair : DefaultSceneActors)
265   Объявляет — UClass* const Class = DefaultPair.Value.ClassWeak.Get();
266   Если (!Class)
268     Переходит к следующей итерации — continue;
271   Объявляет — TSharedRef<FAvaSceneDefaultActorResponse> ActorResponse = MakeShared<FAvaSceneDefaultActorResponse>();
272   Записывает в ActorResponse->ActorClassWeak значение Class
273   Записывает в ActorResponse->Description значение DefaultPair.Value.Description
275   Объявляет — const FObjectKey ClassKey = FObjectKey(Class);
277   Если (TTuple<TArray<TWeakObjectPtr<AActor>>, int32>* const FoundActorsPtr = FoundActors.Find(ClassKey))
279     Объявляет — const TArray<TWeakObjectPtr<AActor>>& ActorList = FoundActorsPtr->Key;
280     Объявляет — int32& ActorIndex = FoundActorsPtr->Value;
282     Если (ActorList.IsValidIndex(ActorIndex))
284       Записывает в ActorResponse->SelectedActor значение ActorList[ActorIndex]
285       Операция — ++ActorIndex
287       Записывает в ActorResponse->Response значение EAvaSceneDefaultActorResponse::ReplaceActor
290   Иначе
293     Вызывает ActorResponse->AvailableActors.Reset()
295     Перебор — for (AActor* Actor : FActorRange(InWorld))
298       Если (Actor->GetClass() == Class)
300         Вызывает ActorResponse->AvailableActors.Add(Actor)
304     Если (!ActorResponse->AvailableActors.IsEmpty())
306       Записывает в ActorResponse->SelectedActor значение ActorResponse->AvailableActors[0]
307       Записывает в ActorResponse->Response значение DefaultPair.Value.DesiredResponse
311     Вызывает FoundActors.Add(ClassKey, {ActorResponse->AvailableActors, 1})
314   Вызывает ActorResponses.Add(DefaultPair.Key, ActorResponse)
317 Возвращает ActorResponses
```

<a id="sym-830399"></a>

## UE::AvaEditor::Private::ShowActorResponsesWindow

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 320 · function

```
bool UE::AvaEditor::Private::ShowActorResponsesWindow(UWorld * InWorld,TMap<FName,TSharedRef<FAvaSceneDefaultActorResponse>> & InOutResponses)
```

AST · строки 320–347

```
322 Объявляет — TArray<TSharedRef<FAvaSceneDefaultActorResponse>> ResponseValues;
323 Вызывает InOutResponses.GenerateValueArray(ResponseValues)
325 Объявляет — TSharedPtr<SAvaSceneDefaultActorResponses> UserResponsesWidget = SNew(SAvaSceneDefaultActorResponses, InWorld, ResponseValues);
327 Объявляет — const TAttribute<FText> WindowTitle = LOCTEXT("UserResponsesWindowTitle", "Configure Default Scene Actors");
329 Объявляет — const float Height = DefaultSceneActors.Num() * 30.f + 80.f;
331 Объявляет — const TSharedRef<SWindow> UserResponsesWindow = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2f(575.0f, Height)) .SizingRule(ESizingRule::FixedSize) .SupportsMaximize(false) .SupportsMinimize(false) .FocusWhenFirstShown(true) .Content() [ UserResponsesWidget.ToSharedRef() ];
344 Вызывает FSlateApplication::Get().AddModalWindow(UserResponsesWindow, nullptr, false)
346 Возвращает UserResponsesWidget->WasAccepted()
```

<a id="sym-830400"></a>

## UE::AvaEditor::Private::CreateNewSceneActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 349 · function

```
void UE::AvaEditor::Private::CreateNewSceneActors(UWorld * InWorld,TMap<FName,TSharedRef<FAvaSceneDefaultActorResponse>> & InOutResponses)
```

AST · строки 349–411

```
351 Перебор — for (TPair<FName, TSharedRef<FAvaSceneDefaultActorResponse>>& ResponsePair : InOutResponses)
353   Объявляет — const FAvaSceneDefaultActor* DefaultSceneActor = DefaultSceneActors.Find(ResponsePair.Key);
355   Если (!DefaultSceneActor)
357     Переходит к следующей итерации — continue;
360   Объявляет — FString NewActorLabel;
362   Выбор ветви — switch (ResponsePair.Value->Response)
364     Ветка EAvaSceneDefaultActorResponse::UpdateActor
365       Переходит к следующей итерации — continue;
367     Ветка EAvaSceneDefaultActorResponse::SkipActor
368       Записывает в ResponsePair.Value->SelectedActor значение nullptr
369       Выходит из ближайшего цикла или switch — break;
371     Ветка EAvaSceneDefaultActorResponse::ReplaceActor
372       Если (AActor* OldActor = ResponsePair.Value->SelectedActor.Get())
374         Записывает в NewActorLabel значение OldActor->GetActorLabel(/* Create if none */ false)
375         Вызывает OldActor->Destroy()
380     Ветка EAvaSceneDefaultActorResponse::CreateNewActor
382       Объявляет — FActorSpawnParameters SpawnParameters;
383       Записывает в SpawnParameters.bNoFail значение true
385       Объявляет — AActor* NewActor = nullptr;
387       Если (UClass* ActorClass = DefaultSceneActor->ClassWeak.Get())
389         Записывает в NewActor значение InWorld->SpawnActor(ActorClass, nullptr, SpawnParameters)
391         Если (NewActor)
393           Если (AVolume* VolumeActor = Cast<AVolume>(NewActor))
395             Объявляет — UCubeBuilder* Builder = NewObject<UCubeBuilder>();
396             Вызывает UActorFactory::CreateBrushForVolumeActor(VolumeActor, Builder)
399           Если (!NewActorLabel.IsEmpty())
401             Вызывает NewActor->SetActorLabel(NewActorLabel)
406       Записывает в ResponsePair.Value->SelectedActor значение NewActor
407       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-830401"></a>

## UE::AvaEditor::Private::ApplyActorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 413 · function

```
void UE::AvaEditor::Private::ApplyActorSettings(TSharedRef<IAvaEditor> InEditor,TMap<FName,TSharedRef<FAvaSceneDefaultActorResponse>> & InResponses)
```

AST · строки 413–431

```
415 Перебор — for (TPair<FName, TSharedRef<FAvaSceneDefaultActorResponse>>& ResponsePair : InResponses)
417   Если (ResponsePair.Value->Response == EAvaSceneDefaultActorResponse::SkipActor)
419     Переходит к следующей итерации — continue;
422   Объявляет — const FAvaSceneDefaultActor* DefaultSceneActor = DefaultSceneActors.Find(ResponsePair.Key);
424   Если (!DefaultSceneActor)
426     Переходит к следующей итерации — continue;
429   Вызывает DefaultSceneActor->InitDelegate.ExecuteIfBound(InEditor, InResponses, ResponsePair.Value->SelectedActor.Get())
```

<a id="sym-830402"></a>

## FAvaSceneDefaults::CreateDefaultScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.cpp, строка 434 · function

```
void FAvaSceneDefaults::CreateDefaultScene(TSharedRef<IAvaEditor> InEditor,UWorld * InWorld)
```

AST · строки 434–450

```
436 Если (!InWorld)
438   Завершает вызов без значения
441 Объявляет — using namespace UE::AvaEditor::Private;
443 Объявляет — TMap<FName, TSharedRef<FAvaSceneDefaultActorResponse>> ActorResponses = GeneratorInitialActorResponses(InWorld);
445 Если (ShowActorResponsesWindow(InWorld, ActorResponses))
447   Вызывает CreateNewSceneActors(InWorld, ActorResponses)
448   Вызывает ApplyActorSettings(InEditor, ActorResponses)
```

<a id="sym-830403"></a>

## FAvaSceneDefaults::CreateDefaultScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneDefaults.h, строка 36 · prototype

```
void FAvaSceneDefaults::CreateDefaultScene(TSharedRef<IAvaEditor> InEditor,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0831.md#sym-830402)

<a id="sym-830404"></a>

## FAvaSceneExtension::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneExtension.cpp, строка 16 · function

```
void FAvaSceneExtension::ExtendToolbarMenu(UToolMenu & InMenu)
```

AST · строки 16–27

```
18 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(DefaultSectionName);
20 Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton(TEXT("CreateDefaultsButton") , FExecuteAction::CreateSP(this, &FAvaSceneExtension::SpawnDefaultScene) , LOCTEXT("CreateDefaultSceneLabel", "Create Defaults") , LOCTEXT("CreateDefaultSceneTooltip", "Open the Spawn Defaults menu to add a basic scene setup.") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.SpawnActor_16x")));
26 Записывает в Entry.StyleNameOverride значение "CalloutToolbar"
```

<a id="sym-830405"></a>

## FAvaSceneExtension::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneExtension.cpp, строка 29 · function

```
void FAvaSceneExtension::RegisterTabSpawners(const TSharedRef<IAvaEditor> & InEditor) const
```

AST · строки 29–32

```
31 Вызывает InEditor->AddTabSpawner<FAvaSceneSettingsTabSpawner>(InEditor)
```

<a id="sym-830406"></a>

## FAvaSceneExtension::ExtendLevelEditorLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneExtension.cpp, строка 34 · function

```
void FAvaSceneExtension::ExtendLevelEditorLayout(FLayoutExtender & InExtender) const
```

AST · строки 34–39

```
36 Вызывает InExtender.ExtendLayout(LevelEditorTabIds::LevelEditorSelectionDetails , ELayoutExtensionPosition::After , FTabManager::FTab(FAvaSceneSettingsTabSpawner::GetTabID(), ETabState::ClosedTab))
```

<a id="sym-830407"></a>

## FAvaSceneExtension::SpawnDefaultScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneExtension.cpp, строка 41 · function

```
void FAvaSceneExtension::SpawnDefaultScene()
```

AST · строки 41–60

```
43 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
45 Если (!Editor.IsValid())
47   Завершает вызов без значения
50 Объявляет — UWorld* const World = GetWorld();
52 Если (!IsValid(World))
54   Завершает вызов без значения
57 Объявляет — FScopedTransaction Transaction(LOCTEXT("SpawnDefaultScene", "Spawn Default Scene"));
59 Вызывает FAvaSceneDefaults::CreateDefaultScene(Editor.ToSharedRef(), World)
```

<a id="sym-830408"></a>

## FAvaSceneExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneExtension.h, строка 10 · prototype

```
FAvaSceneExtension::UE_AVA_INHERITS(FAvaSceneExtension,FAvaEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830409"></a>

## FAvaSceneExtension::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneExtension.h, строка 13 · prototype

```
void FAvaSceneExtension::ExtendToolbarMenu(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830404)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-830410"></a>

## FAvaSceneExtension::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneExtension.h, строка 14 · prototype

```
void FAvaSceneExtension::RegisterTabSpawners(const TSharedRef<IAvaEditor> & InEditor) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830405)

<a id="sym-830411"></a>

## FAvaSceneExtension::ExtendLevelEditorLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneExtension.h, строка 15 · prototype

```
void FAvaSceneExtension::ExtendLevelEditorLayout(FLayoutExtender & InExtender) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830406)

<a id="sym-830412"></a>

## FAvaSceneExtension::SpawnDefaultScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneExtension.h, строка 19 · prototype

```
void FAvaSceneExtension::SpawnDefaultScene()
```

[Разбор связанной реализации](symbols-0831.md#sym-830407)

<a id="sym-830413"></a>

## FAvaSceneRigExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.cpp, строка 24 · function

```
void FAvaSceneRigExtension::Activate()
```

AST · строки 24–31

```
26 Если (IAvaOutlinerModule::IsLoaded())
28   Записывает в OutlinerItemContextMenuDelegate значение IAvaOutlinerModule::Get().GetOnExtendOutlinerItemContextMenu() .AddSP(this, &FAvaSceneRigExtension::ExtendOutlinerItemContextMenu)
```

<a id="sym-830414"></a>

## FAvaSceneRigExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.cpp, строка 33 · function

```
void FAvaSceneRigExtension::Deactivate()
```

AST · строки 33–40

```
35 Если (IAvaOutlinerModule::IsLoaded() && OutlinerItemContextMenuDelegate.IsValid())
37   Вызывает IAvaOutlinerModule::Get().GetOnExtendOutlinerItemContextMenu().Remove(OutlinerItemContextMenuDelegate)
38   Вызывает OutlinerItemContextMenuDelegate.Reset()
```

<a id="sym-830415"></a>

## FAvaSceneRigExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.cpp, строка 42 · function

```
void FAvaSceneRigExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 42–64

```
44 Вызывает FAvaEditorExtension::BindCommands(InCommandList)
46 Объявляет — const FAvaSceneRigEditorCommands& SceneRigEditorCommands = FAvaSceneRigEditorCommands::GetExternal();
48 Вызывает InCommandList->MapAction( SceneRigEditorCommands.PromptToSaveSceneRigFromOutlinerItems, FExecuteAction::CreateSP(this, &FAvaSceneRigExtension::PromptToSaveSceneRigFromOutlinerItems), FCanExecuteAction::CreateSP(this, &FAvaSceneRigExtension::CanSaveSceneRigFromOutlinerItems))
53 Вызывает InCommandList->MapAction( SceneRigEditorCommands.AddOutlinerItemsToSceneRig, FExecuteAction::CreateSP(this, &FAvaSceneRigExtension::AddOutlinerItemsToSceneRig), FCanExecuteAction::CreateSP(this, &FAvaSceneRigExtension::CanAddOutlinerItemsToSceneRig))
58 Вызывает InCommandList->MapAction( SceneRigEditorCommands.RemoveOutlinerItemsToSceneRig, FExecuteAction::CreateSP(this, &FAvaSceneRigExtension::RemoveOutlinerItemsFromSceneRig), FCanExecuteAction::CreateSP(this, &FAvaSceneRigExtension::CanRemoveOutlinerItemsFromSceneRig))
63 Записывает в CommandListWeak значение InCommandList
```

<a id="sym-830416"></a>

## FAvaSceneRigExtension::ExtendOutlinerItemContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.cpp, строка 66 · function

```
void FAvaSceneRigExtension::ExtendOutlinerItemContextMenu(UToolMenu * const InToolMenu)
```

AST · строки 66–102

```
68 Если (!InToolMenu)
70   Завершает вызов без значения
73 Объявляет — UAvaOutlinerItemsContext* const ItemsContext = InToolMenu->FindContext<UAvaOutlinerItemsContext>();
74 Если (!ItemsContext)
76   Завершает вызов без значения
79 Объявляет — const TConstArrayView<FAvaOutlinerItemWeakPtr> SelectedItems = ItemsContext->GetItems();
80 Если (SelectedItems.IsEmpty())
82   Завершает вызов без значения
85 Записывает в ItemsContextWeak значение ItemsContext
87 Объявляет — const TArray<AActor*> SelectedActors = OutlinerItemsToActors(ItemsContextWeak.Get()->GetItems(), true);
88 Если (!SelectedActors.IsEmpty() && UAvaSceneRigSubsystem::AreActorsSupported(SelectedActors))
90   Объявляет — const FAvaSceneRigEditorCommands& SceneRigEditorCommands = FAvaSceneRigEditorCommands::GetExternal();
92   Объявляет — FToolMenuSection& NewSection = InToolMenu->AddSection(TEXT("SceneRig"), LOCTEXT("SceneRig", "Scene Rig") , FToolMenuInsert(TEXT("ContextActions"), EToolMenuInsertType::After));
95   Объявляет — FToolMenuEntry SceneRigMenuEntry = NewSection.AddSubMenu(TEXT("SceneRig") , LOCTEXT("SceneRig", "Scene Rig") , LOCTEXT("SceneRigToolTip", "Scene Rig") , FNewToolMenuDelegate::CreateSP(this, &FAvaSceneRigExtension::CreateSubMenu) , false , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("LandscapeEditor.NoiseTool")));
```

<a id="sym-830417"></a>

## FAvaSceneRigExtension::CreateSubMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.cpp, строка 104 · function

```
void FAvaSceneRigExtension::CreateSubMenu(UToolMenu * const InToolMenu)
```

AST · строки 104–153

```
106 Вызывает InToolMenu->AddDynamicSection(TEXT("SceneRig"), FNewToolMenuDelegate::CreateSPLambda(this, [this](UToolMenu* const InToolMenu) { const TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin(); const FAvaSceneRigEditorCommands& SceneRigEditorCommands = FAvaSceneRigEditorCommands::GetExternal(); FToolMenuSection& NewSection = InToolMenu->AddSection(TEXT("SceneRig"), LOCTEXT("SceneRigActions", "Scene Rig")); if (UWorld* const World = GetWorld()) { if (UAvaSceneRigSubsystem* const SceneRigSubsystem = UAvaSceneRigSubsystem::ForWorld(World)) { if (const ULevelStreaming* const StreamingLevel = SceneRigSubsystem->FindFirstActiveSceneRig()) { TArray<AActor*> SelectedActors; if (const UAvaOutlinerItemsContext* const ItemsContext = ItemsContextWeak.Get()) { const TConstArrayView<FAvaOutlinerItemWeakPtr> SelectedItems = ItemsContext->GetItems(); SelectedActors = OutlinerItemsToActors(ItemsContext->GetItems(), true); } if (!SelectedActors.IsEmpty()) { NewSection.AddMenuEntryWithCommandList(SceneRigEditorCommands.RemoveOutlinerItemsToSceneRig , CommandList , LOCTEXT("RemoveFromSceneRig", "Remove from Scene Rig") , SceneRigEditorCommands.RemoveOutlinerItemsToSceneRig->GetDescription() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("MeshPaint.NextTexture.Small"))); NewSection.AddMenuEntryWithCommandList(SceneRigEditorCommands.AddOutlinerItemsToSceneRig , CommandList , LOCTEXT("MoveToSceneRig", "Move to Scene Rig") , SceneRigEditorCommands.AddOutlinerItemsToSceneRig->GetDescription() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("MeshPaint.PreviousTexture.Small"))); NewSection.AddSeparator(NAME_None); } } } } NewSection.AddMenuEntryWithCommandList(SceneRigEditorCommands.PromptToSaveSceneRigFromOutlinerItems , CommandList , SceneRigEditorCommands.PromptToSaveSceneRigFromOutlinerItems->GetLabel() , SceneRigEditorCommands.PromptToSaveSceneRigFromOutlinerItems->GetDescription() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("AssetEditor.SaveAssetAs"))); }))
```

<a id="sym-830418"></a>

## FAvaSceneRigExtension::CreateSubMenu::__anoneda6fffb0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.cpp, строка 107 · function

```
FAvaSceneRigExtension::CreateSubMenu::__anoneda6fffb0102(UToolMenu* const InToolMenu)
```

Лямбда AST · строки 107–152

```
106 Захват лямбды — [this]
108 Объявляет — const TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin();
109 Объявляет — const FAvaSceneRigEditorCommands& SceneRigEditorCommands = FAvaSceneRigEditorCommands::GetExternal();
111 Объявляет — FToolMenuSection& NewSection = InToolMenu->AddSection(TEXT("SceneRig"), LOCTEXT("SceneRigActions", "Scene Rig"));
113 Если (UWorld* const World = GetWorld())
115   Если (UAvaSceneRigSubsystem* const SceneRigSubsystem = UAvaSceneRigSubsystem::ForWorld(World))
117     Если (const ULevelStreaming* const StreamingLevel = SceneRigSubsystem->FindFirstActiveSceneRig())
119       Объявляет — TArray<AActor*> SelectedActors;
121       Если (const UAvaOutlinerItemsContext* const ItemsContext = ItemsContextWeak.Get())
123         Объявляет — const TConstArrayView<FAvaOutlinerItemWeakPtr> SelectedItems = ItemsContext->GetItems();
124         Записывает в SelectedActors значение OutlinerItemsToActors(ItemsContext->GetItems(), true)
127       Если (!SelectedActors.IsEmpty())
129         Вызывает NewSection.AddMenuEntryWithCommandList(SceneRigEditorCommands.RemoveOutlinerItemsToSceneRig , CommandList , LOCTEXT("RemoveFromSceneRig", "Remove from Scene Rig") , SceneRigEditorCommands.RemoveOutlinerItemsToSceneRig->GetDescription() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("MeshPaint.NextTexture.Small")))
135         Вызывает NewSection.AddMenuEntryWithCommandList(SceneRigEditorCommands.AddOutlinerItemsToSceneRig , CommandList , LOCTEXT("MoveToSceneRig", "Move to Scene Rig") , SceneRigEditorCommands.AddOutlinerItemsToSceneRig->GetDescription() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("MeshPaint.PreviousTexture.Small")))
141         Вызывает NewSection.AddSeparator(NAME_None)
147 Вызывает NewSection.AddMenuEntryWithCommandList(SceneRigEditorCommands.PromptToSaveSceneRigFromOutlinerItems , CommandList , SceneRigEditorCommands.PromptToSaveSceneRigFromOutlinerItems->GetLabel() , SceneRigEditorCommands.PromptToSaveSceneRigFromOutlinerItems->GetDescription() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("AssetEditor.SaveAssetAs")))
```

<a id="sym-830419"></a>

## FAvaSceneRigExtension::PromptToSaveSceneRigFromOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.cpp, строка 155 · function

```
void FAvaSceneRigExtension::PromptToSaveSceneRigFromOutlinerItems()
```

AST · строки 155–190

```
157 Если (!CanSaveSceneRigFromOutlinerItems())
159   Завершает вызов без значения
162 Объявляет — const UAvaOutlinerItemsContext* const ItemsContext = ItemsContextWeak.Get();
163 Если (!ItemsContext)
165   Завершает вызов без значения
168 Объявляет — UWorld* const World = GetWorld();
169 Если (!World)
171   Завершает вызов без значения
174 Объявляет — const TArray<AActor*> SelectedActors = OutlinerItemsToActors(ItemsContext->GetItems());
175 Если (SelectedActors.IsEmpty())
177   Завершает вызов без значения
180 Объявляет — IAvaSceneRigEditorModule& SceneRigEditorModule = IAvaSceneRigEditorModule::Get();
182 Объявляет — const FSoftObjectPath NewAssetPath = SceneRigEditorModule.CreateSceneRigAssetWithDialog();
183 Если (NewAssetPath.IsValid())
185   Если (SceneRigEditorModule.SetActiveSceneRig(World, NewAssetPath))
187     Вызывает SceneRigEditorModule.AddActiveSceneRigActors(World, SelectedActors)
```

<a id="sym-830420"></a>

## FAvaSceneRigExtension::CanSaveSceneRigFromOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.cpp, строка 192 · function

```
bool FAvaSceneRigExtension::CanSaveSceneRigFromOutlinerItems() const
```

AST · строки 192–202

```
194 Объявляет — TArray<AActor*> SelectedActors;
196 Если (const TObjectPtr<UAvaOutlinerItemsContext> ItemsContext = ItemsContextWeak.Get())
198   Записывает в SelectedActors значение OutlinerItemsToActors(ItemsContext->GetItems())
201 Возвращает !SelectedActors.IsEmpty() && UAvaSceneRigSubsystem::AreActorsSupported(SelectedActors)
```

<a id="sym-830421"></a>

## FAvaSceneRigExtension::AddOutlinerItemsToSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.cpp, строка 204 · function

```
void FAvaSceneRigExtension::AddOutlinerItemsToSceneRig()
```

AST · строки 204–255

```
206 Если (!CanAddOutlinerItemsToSceneRig())
208   Завершает вызов без значения
211 Объявляет — const UAvaOutlinerItemsContext* const ItemsContext = ItemsContextWeak.Get();
212 Если (!ItemsContext)
214   Завершает вызов без значения
217 Объявляет — const TArray<AActor*> SelectedActors = OutlinerItemsToActors(ItemsContext->GetItems());
218 Если (SelectedActors.IsEmpty())
220   Завершает вызов без значения
223 Объявляет — UWorld* const World = GetWorld();
224 Если (!World)
226   Завершает вызов без значения
229 Объявляет — UAvaSceneRigSubsystem* const SceneRigSubsystem = UAvaSceneRigSubsystem::ForWorld(World);
230 Если (!SceneRigSubsystem)
232   Завершает вызов без значения
235 Объявляет — IAvaSceneRigEditorModule& SceneRigEditorModule = IAvaSceneRigEditorModule::Get();
237 Если (ULevelStreaming* const SceneRig = SceneRigSubsystem->FindFirstActiveSceneRig())
239   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddSceneRig", "Add Scene Rig Actors"));
240   Вызывает SceneRig->Modify()
242   Вызывает SceneRigEditorModule.AddActiveSceneRigActors(World, SelectedActors)
244 Иначе
246   Объявляет — const FSoftObjectPath NewAssetPath = SceneRigEditorModule.CreateSceneRigAssetWithDialog();
247   Если (NewAssetPath.IsValid())
249     Если (SceneRigEditorModule.SetActiveSceneRig(World, NewAssetPath))
251       Вызывает SceneRigEditorModule.AddActiveSceneRigActors(World, SelectedActors)
```

<a id="sym-830422"></a>

## FAvaSceneRigExtension::CanAddOutlinerItemsToSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.cpp, строка 257 · function

```
bool FAvaSceneRigExtension::CanAddOutlinerItemsToSceneRig() const
```

AST · строки 257–284

```
259 Объявляет — const UAvaOutlinerItemsContext* const ItemsContext = ItemsContextWeak.Get();
260 Если (!ItemsContext)
262   Возвращает false
265 Объявляет — const TArray<AActor*> SelectedActors = OutlinerItemsToActors(ItemsContext->GetItems());
266 Если (SelectedActors.IsEmpty() || !UAvaSceneRigSubsystem::AreActorsSupported(SelectedActors))
268   Возвращает false
271 Объявляет — const UAvaSceneRigSubsystem* const SceneRigSubsystem = UAvaSceneRigSubsystem::ForWorld(GetWorld());
272 Если (!SceneRigSubsystem)
274   Возвращает false
277 Объявляет — UWorld* const SceneRigAsset = SceneRigSubsystem->FindFirstActiveSceneRigAsset();
278 Если (!SceneRigAsset || !SceneRigAsset->PersistentLevel)
280   Возвращает false
283 Возвращает !UAvaSceneRigSubsystem::AreAllActorsInLevel(SceneRigAsset->PersistentLevel, SelectedActors)
```

<a id="sym-830423"></a>

## FAvaSceneRigExtension::RemoveOutlinerItemsFromSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.cpp, строка 286 · function

```
void FAvaSceneRigExtension::RemoveOutlinerItemsFromSceneRig()
```

AST · строки 286–323

```
288 Если (!CanRemoveOutlinerItemsFromSceneRig())
290   Завершает вызов без значения
293 Объявляет — const UAvaOutlinerItemsContext* const ItemsContext = ItemsContextWeak.Get();
294 Если (!ItemsContext)
296   Завершает вызов без значения
299 Объявляет — UWorld* const World = GetWorld();
300 Если (!World)
302   Завершает вызов без значения
305 Объявляет — UAvaSceneRigSubsystem* const SceneRigSubsystem = UAvaSceneRigSubsystem::ForWorld(World);
306 Если (!SceneRigSubsystem)
308   Завершает вызов без значения
311 Объявляет — ULevelStreaming* const SceneRig = SceneRigSubsystem->FindFirstActiveSceneRig();
312 Если (!SceneRig)
314   Завершает вызов без значения
317 Объявляет — const TArray<AActor*> SelectedActors = OutlinerItemsToActors(ItemsContext->GetItems());
319 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveSceneRig", "Remove Scene Rig"));
320 Вызывает SceneRig->Modify()
322 Вызывает IAvaSceneRigEditorModule::Get().RemoveActiveSceneRigActors(World, SelectedActors)
```

<a id="sym-830424"></a>

## FAvaSceneRigExtension::CanRemoveOutlinerItemsFromSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.cpp, строка 325 · function

```
bool FAvaSceneRigExtension::CanRemoveOutlinerItemsFromSceneRig() const
```

AST · строки 325–353

```
327 Объявляет — const UAvaOutlinerItemsContext* const ItemsContext = ItemsContextWeak.Get();
328 Если (!ItemsContext)
330   Возвращает false
333 Объявляет — const TArray<AActor*> SelectedActors = OutlinerItemsToActors(ItemsContext->GetItems());
335 Если (SelectedActors.IsEmpty() || !UAvaSceneRigSubsystem::AreActorsSupported(SelectedActors))
337   Возвращает false
340 Объявляет — const UAvaSceneRigSubsystem* const SceneRigSubsystem = UAvaSceneRigSubsystem::ForWorld(GetWorld());
341 Если (!SceneRigSubsystem)
343   Возвращает false
346 Объявляет — UWorld* const SceneRigAsset = SceneRigSubsystem->FindFirstActiveSceneRigAsset();
347 Если (!SceneRigAsset || !SceneRigAsset->PersistentLevel)
349   Возвращает false
352 Возвращает UAvaSceneRigSubsystem::AreSomeActorsInLevel(SceneRigAsset->PersistentLevel, SelectedActors)
```

<a id="sym-830425"></a>

## FAvaSceneRigExtension::OutlinerItemsToActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.cpp, строка 355 · function

```
TArray<AActor * > FAvaSceneRigExtension::OutlinerItemsToActors(const TConstArrayView<FAvaOutlinerItemWeakPtr> & InOutlinerItems,const bool bInIncludeLocked)
```

AST · строки 355–378

```
358 Объявляет — TArray<AActor*> OutActors;
360 Перебор — for (const FAvaOutlinerItemWeakPtr& ItemWeak : InOutlinerItems)
362   Если (const FAvaOutlinerItemPtr& Item = ItemWeak.Pin())
364     Если (const FAvaOutlinerActor* const ActorItem = Item->CastTo<FAvaOutlinerActor>())
366       Если (bInIncludeLocked || !ActorItem->IsLocked())
368         Если (AActor* const Actor = ActorItem->GetActor())
370           Вызывает OutActors.Add(Actor)
377 Возвращает OutActors
```

<a id="sym-830426"></a>

## FAvaSceneRigExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.h, строка 19 · prototype

```
FAvaSceneRigExtension::UE_AVA_INHERITS(FAvaSceneRigExtension,FAvaEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830427"></a>

## FAvaSceneRigExtension::PromptToSaveSceneRigFromOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.h, строка 21 · prototype

```
void FAvaSceneRigExtension::PromptToSaveSceneRigFromOutlinerItems()
```

[Разбор связанной реализации](symbols-0831.md#sym-830419)

<a id="sym-830428"></a>

## FAvaSceneRigExtension::CanSaveSceneRigFromOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.h, строка 22 · prototype

```
bool FAvaSceneRigExtension::CanSaveSceneRigFromOutlinerItems() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830420)

<a id="sym-830429"></a>

## FAvaSceneRigExtension::AddOutlinerItemsToSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.h, строка 24 · prototype

```
void FAvaSceneRigExtension::AddOutlinerItemsToSceneRig()
```

[Разбор связанной реализации](symbols-0831.md#sym-830421)

<a id="sym-830430"></a>

## FAvaSceneRigExtension::CanAddOutlinerItemsToSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.h, строка 25 · prototype

```
bool FAvaSceneRigExtension::CanAddOutlinerItemsToSceneRig() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830422)

<a id="sym-830431"></a>

## FAvaSceneRigExtension::RemoveOutlinerItemsFromSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.h, строка 27 · prototype

```
void FAvaSceneRigExtension::RemoveOutlinerItemsFromSceneRig()
```

[Разбор связанной реализации](symbols-0831.md#sym-830423)

<a id="sym-830432"></a>

## FAvaSceneRigExtension::CanRemoveOutlinerItemsFromSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.h, строка 28 · prototype

```
bool FAvaSceneRigExtension::CanRemoveOutlinerItemsFromSceneRig() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830424)

<a id="sym-830433"></a>

## FAvaSceneRigExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.h, строка 31 · prototype

```
void FAvaSceneRigExtension::Activate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830413)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-830434"></a>

## FAvaSceneRigExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.h, строка 32 · prototype

```
void FAvaSceneRigExtension::Deactivate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830414)

<a id="sym-830435"></a>

## FAvaSceneRigExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.h, строка 33 · prototype

```
void FAvaSceneRigExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0831.md#sym-830415)

<a id="sym-830436"></a>

## FAvaSceneRigExtension::OutlinerItemsToActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.h, строка 37 · prototype

```
TArray<AActor * > FAvaSceneRigExtension::OutlinerItemsToActors(const TConstArrayView<FAvaOutlinerItemWeakPtr> & InOutlinerItems,const bool bInIncludeLocked=false)
```

[Разбор связанной реализации](symbols-0831.md#sym-830425)

<a id="sym-830437"></a>

## FAvaSceneRigExtension::ExtendOutlinerItemContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.h, строка 40 · prototype

```
void FAvaSceneRigExtension::ExtendOutlinerItemContextMenu(UToolMenu * const InToolMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830416)

<a id="sym-830438"></a>

## FAvaSceneRigExtension::CreateSubMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneRigExtension.h, строка 42 · prototype

```
void FAvaSceneRigExtension::CreateSubMenu(UToolMenu * const InToolMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830417)

<a id="sym-830439"></a>

## FAvaSceneSettingsTabSpawner::GetTabID

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneSettingsTabSpawner.cpp, строка 14 · function

```
FName FAvaSceneSettingsTabSpawner::GetTabID()
```

Возвращает результат TEXT с аргументами "AvalancheSceneSettingsTabSpawner". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает TEXT("AvalancheSceneSettingsTabSpawner")
```

<a id="sym-830440"></a>

## FAvaSceneSettingsTabSpawner::FAvaSceneSettingsTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneSettingsTabSpawner.cpp, строка 19 · function

```
FAvaSceneSettingsTabSpawner::FAvaSceneSettingsTabSpawner(const TSharedRef<IAvaEditor> & InEditor)
```

AST · строки 19–25

```
20 Инициализирует — : FAvaTabSpawner(InEditor, FAvaSceneSettingsTabSpawner::GetTabID())
22 Записывает в TabLabel значение LOCTEXT("TabLabel", "Scene Settings")
23 Записывает в TabTooltipText значение LOCTEXT("TabTooltip", "Scene Settings")
24 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.World")
```

<a id="sym-830441"></a>

## FAvaSceneSettingsTabSpawner::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneSettingsTabSpawner.cpp, строка 27 · function

```
TSharedRef<SWidget> FAvaSceneSettingsTabSpawner::CreateTabBody()
```

AST · строки 27–59

```
29 Объявляет — const TSharedPtr<IAvaEditor> Editor = EditorWeak.Pin();
30 Если (!Editor.IsValid())
32   Возвращает GetNullWidget()
35 Объявляет — IAvaSceneInterface* SceneObject = Cast<IAvaSceneInterface>(Editor->GetSceneObject());
36 Если (!SceneObject)
38   Возвращает GetNullWidget()
41 Объявляет — UAvaSceneSettings* SceneSettings = SceneObject->GetSceneSettings();
42 Если (!SceneSettings)
44   Возвращает GetNullWidget()
47 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
49 Объявляет — FDetailsViewArgs DetailsViewArgs;
50 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
52 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
54 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UAvaSceneSettings::StaticClass() , FOnGetDetailCustomizationInstance::CreateStatic(&FAvaSceneSettingsCustomization::MakeInstance, EditorWeak))
57 Вызывает DetailsView->SetObject(SceneSettings)
58 Возвращает DetailsView
```

<a id="sym-830442"></a>

## FAvaSceneSettingsTabSpawner::GetTabID

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneSettingsTabSpawner.h, строка 10 · prototype

```
FName FAvaSceneSettingsTabSpawner::GetTabID()
```

[Разбор связанной реализации](symbols-0831.md#sym-830439)

<a id="sym-830443"></a>

## FAvaSceneSettingsTabSpawner::FAvaSceneSettingsTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneSettingsTabSpawner.h, строка 12 · prototype

```
FAvaSceneSettingsTabSpawner::FAvaSceneSettingsTabSpawner(const TSharedRef<IAvaEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0831.md#sym-830440)

<a id="sym-830444"></a>

## FAvaSceneSettingsTabSpawner::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/AvaSceneSettingsTabSpawner.h, строка 15 · prototype

```
TSharedRef<SWidget> FAvaSceneSettingsTabSpawner::CreateTabBody()
```

[Разбор связанной реализации](symbols-0831.md#sym-830441)

Комментарий исходника

```
~ Begin IAvaTabSpawner
```

<a id="sym-830445"></a>

## SAvaSceneDefaultActorResponseRow::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 23 · function

```
void SAvaSceneDefaultActorResponseRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<SAvaSceneDefaultActorResponses> & InActorResponses,const TSharedRef<FAvaSceneDefaultActorResponse> & InActorResponse)
```

AST · строки 23–30

```
26 Записывает в ActorResponsesWeak значение InActorResponses
27 Записывает в ActorResponse значение InActorResponse
29 Вызывает SMultiColumnTableRow<TSharedRef<FAvaSceneDefaultActorResponse>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-830446"></a>

## SAvaSceneDefaultActorResponseRow::GenerateWidgetForColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 32 · function

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 32–70

```
34 Если (!ActorResponse.IsValid())
36   Возвращает SNullWidget::NullWidget
39 Если (InColumnName == SAvaSceneDefaultActorResponses::DescriptionRowName)
41   Возвращает GenerateRow_Description()
44 Если (InColumnName == SAvaSceneDefaultActorResponses::TargetActorRowName)
46   Возвращает GenerateRow_Actor()
49 Если (InColumnName == SAvaSceneDefaultActorResponses::CreateNewRowName)
51   Возвращает GenerateRow_CreateNew()
54 Если (InColumnName == SAvaSceneDefaultActorResponses::ReplaceRowName)
56   Возвращает GenerateRow_Replace()
59 Если (InColumnName == SAvaSceneDefaultActorResponses::UpdateRowName)
61   Возвращает GenerateRow_Update()
64 Если (InColumnName == SAvaSceneDefaultActorResponses::EnabledRowName)
66   Возвращает GenerateRow_Enabled()
69 Возвращает SNullWidget::NullWidget
```

<a id="sym-830447"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_Description

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 72 · function

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateRow_Description()
```

AST · строки 72–108

```
74 Объявляет — using namespace UE::AvaEditor::Private;
76 Объявляет — FSlateIcon ActorIcon = FSlateIconFinder::FindIconForClass(AActor::StaticClass());
78 Если (ActorResponse.IsValid())
80   Если (UClass* ActorClass = ActorResponse->ActorClassWeak.Get())
82     Записывает в ActorIcon значение FSlateIconFinder::FindIconForClass(ActorClass)
86 Возвращает SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(AvaSceneDefaultActorResponseRowPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f)) .Image(ActorIcon.GetIcon()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f, 0.f, 0.f, .0f) [ SNew(STextBlock) .Text(ActorResponse->Description) .ColorAndOpacity(this, &SAvaSceneDefaultActorResponseRow::GetDescriptionColor) ] ]
```

<a id="sym-830448"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_Actor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 110 · function

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateRow_Actor()
```

AST · строки 110–165

```
112 Объявляет — using namespace UE::AvaEditor::Private;
114 Объявляет — TSharedPtr<SWidget> ActorContent;
115 Объявляет — TSharedPtr<SAvaSceneDefaultActorResponses> ActorResponses = ActorResponsesWeak.Pin();
117 Если (!ActorResponse.IsValid() || ActorResponse->AvailableActors.IsEmpty() || !ActorResponses.IsValid())
119   Записывает в ActorContent значение SNew(STextBlock) .Text(LOCTEXT("Error", "Error"))
122 Иначе
124   Объявляет — auto ActorHasValidClass = [](const AActor* InActor, TWeakObjectPtr<UClass> InClass) { return InActor->GetClass() == InClass.Get(); };
129   Объявляет — TSharedRef<SWidget> Picker = PropertyCustomizationHelpers::MakeActorPickerAnchorButton( FOnGetActorFilters::CreateLambda( [InClass = ActorResponse->ActorClassWeak, ActorHasValidClass](TSharedPtr<FSceneOutlinerFilters>& OutFilters) { OutFilters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda(ActorHasValidClass, InClass)); }), FOnActorSelected::CreateSP(this, &SAvaSceneDefaultActorResponseRow::OnActorPickerSelected) );
138   Вызывает Picker->SetEnabled(ActorResponse->AvailableActors.Num() > 1)
140   Записывает в ActorContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &SAvaSceneDefaultActorResponseRow::GetActorSelectRowLabel) .ColorAndOpacity(this, &SAvaSceneDefaultActorResponseRow::GetActorSelectRowColor) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f, 0.f, 0.f, 0.f) [ Picker ]
157 Возвращает SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(AvaSceneDefaultActorResponseRowPadding) .Visibility(this, &SAvaSceneDefaultActorResponseRow::GetActorSelectVisibility) [ ActorContent.ToSharedRef() ]
```

<a id="sym-830449"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_Actor::__anon708a74540102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 125 · function

```
SAvaSceneDefaultActorResponseRow::GenerateRow_Actor::__anon708a74540102(const AActor* InActor, TWeakObjectPtr<UClass> InClass)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — []
126 Возвращает InActor->GetClass() == InClass.Get()
```

<a id="sym-830450"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_Actor::__anon708a74540202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 132 · function

```
SAvaSceneDefaultActorResponseRow::GenerateRow_Actor::__anon708a74540202(TSharedPtr<FSceneOutlinerFilters>& OutFilters)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [InClass = ActorResponse->ActorClassWeak, ActorHasValidClass]
133 Вызывает OutFilters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda(ActorHasValidClass, InClass))
```

<a id="sym-830451"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_CreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 167 · function

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateRow_CreateNew()
```

AST · строки 167–182

```
169 Объявляет — using namespace UE::AvaEditor::Private;
171 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(AvaSceneDefaultActorResponseRowPadding) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked(this, &SAvaSceneDefaultActorResponseRow::GetCreateNewCheckBoxState) .Visibility(this, &SAvaSceneDefaultActorResponseRow::GetCreateNewCheckBoxVisibility) .OnCheckStateChanged(this, &SAvaSceneDefaultActorResponseRow::OnCreateNewCheckBoxChanged) ]
```

<a id="sym-830452"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_Replace

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 184 · function

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateRow_Replace()
```

AST · строки 184–199

```
186 Объявляет — using namespace UE::AvaEditor::Private;
188 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(AvaSceneDefaultActorResponseRowPadding) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked(this, &SAvaSceneDefaultActorResponseRow::GetReplaceCheckBoxState) .Visibility(this, &SAvaSceneDefaultActorResponseRow::GetReplaceCheckBoxVisibility) .OnCheckStateChanged(this, &SAvaSceneDefaultActorResponseRow::OnReplaceCheckBoxChanged) ]
```

<a id="sym-830453"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_Update

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 201 · function

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateRow_Update()
```

AST · строки 201–216

```
203 Объявляет — using namespace UE::AvaEditor::Private;
205 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(AvaSceneDefaultActorResponseRowPadding) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked(this, &SAvaSceneDefaultActorResponseRow::GetUpdateCheckBoxState) .Visibility(this, &SAvaSceneDefaultActorResponseRow::GetUpdateCheckBoxVisibility) .OnCheckStateChanged(this, &SAvaSceneDefaultActorResponseRow::OnUpdateCheckBoxChanged) ]
```

<a id="sym-830454"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_Enabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 218 · function

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateRow_Enabled()
```

AST · строки 218–231

```
220 Объявляет — using namespace UE::AvaEditor::Private;
222 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(AvaSceneDefaultActorResponseRowPadding) [ SNew(SCheckBox) .IsChecked(this, &SAvaSceneDefaultActorResponseRow::GetEnabledCheckBoxState) .OnCheckStateChanged(this, &SAvaSceneDefaultActorResponseRow::OnEnabledCheckBoxChanged) ]
```

<a id="sym-830455"></a>

## SAvaSceneDefaultActorResponseRow::GetDescriptionColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 233 · function

```
FSlateColor SAvaSceneDefaultActorResponseRow::GetDescriptionColor() const
```

AST · строки 233–244

```
235 Объявляет — static const FSlateColor Normal = FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText").ColorAndOpacity;
236 Объявляет — static const FSlateColor Ignored = FSlateColor(EStyleColor::AccentGray);
238 Если (ActorResponse.IsValid() && ActorResponse->Response != EAvaSceneDefaultActorResponse::SkipActor)
240   Возвращает Normal
243 Возвращает Ignored
```

<a id="sym-830456"></a>

## SAvaSceneDefaultActorResponseRow::GetCreateNewCheckBoxState

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 246 · function

```
ECheckBoxState SAvaSceneDefaultActorResponseRow::GetCreateNewCheckBoxState() const
```

AST · строки 246–256

```
248 Если (ActorResponse.IsValid())
250   Возвращает ActorResponse->Response == EAvaSceneDefaultActorResponse::CreateNewActor ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
255 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-830457"></a>

## SAvaSceneDefaultActorResponseRow::GetCreateNewCheckBoxVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 258 · function

```
EVisibility SAvaSceneDefaultActorResponseRow::GetCreateNewCheckBoxVisibility() const
```

AST · строки 258–266

```
260 Если (ActorResponse.IsValid() && ActorResponse->Response != EAvaSceneDefaultActorResponse::SkipActor)
262   Возвращает EVisibility::Visible
265 Возвращает EVisibility::Hidden
```

<a id="sym-830458"></a>

## SAvaSceneDefaultActorResponseRow::OnCreateNewCheckBoxChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 268 · function

```
void SAvaSceneDefaultActorResponseRow::OnCreateNewCheckBoxChanged(ECheckBoxState InState)
```

AST · строки 268–274

```
270 Если (ActorResponse.IsValid() && InState == ECheckBoxState::Checked)
272   Записывает в ActorResponse->Response значение EAvaSceneDefaultActorResponse::CreateNewActor
```

<a id="sym-830459"></a>

## SAvaSceneDefaultActorResponseRow::GetReplaceCheckBoxState

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 276 · function

```
ECheckBoxState SAvaSceneDefaultActorResponseRow::GetReplaceCheckBoxState() const
```

AST · строки 276–286

```
278 Если (ActorResponse.IsValid())
280   Возвращает ActorResponse->Response == EAvaSceneDefaultActorResponse::ReplaceActor ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
285 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-830460"></a>

## SAvaSceneDefaultActorResponseRow::GetReplaceCheckBoxVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 288 · function

```
EVisibility SAvaSceneDefaultActorResponseRow::GetReplaceCheckBoxVisibility() const
```

AST · строки 288–297

```
290 Если (ActorResponse.IsValid() && !ActorResponse->AvailableActors.IsEmpty() && ActorResponse->Response != EAvaSceneDefaultActorResponse::SkipActor)
293   Возвращает EVisibility::Visible
296 Возвращает EVisibility::Hidden
```

<a id="sym-830461"></a>

## SAvaSceneDefaultActorResponseRow::OnReplaceCheckBoxChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 299 · function

```
void SAvaSceneDefaultActorResponseRow::OnReplaceCheckBoxChanged(ECheckBoxState InState)
```

AST · строки 299–305

```
301 Если (ActorResponse.IsValid() && InState == ECheckBoxState::Checked)
303   Записывает в ActorResponse->Response значение EAvaSceneDefaultActorResponse::ReplaceActor
```

<a id="sym-830462"></a>

## SAvaSceneDefaultActorResponseRow::GetUpdateCheckBoxState

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 307 · function

```
ECheckBoxState SAvaSceneDefaultActorResponseRow::GetUpdateCheckBoxState() const
```

AST · строки 307–317

```
309 Если (ActorResponse.IsValid())
311   Возвращает ActorResponse->Response == EAvaSceneDefaultActorResponse::UpdateActor ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
316 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-830463"></a>

## SAvaSceneDefaultActorResponseRow::GetUpdateCheckBoxVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 319 · function

```
EVisibility SAvaSceneDefaultActorResponseRow::GetUpdateCheckBoxVisibility() const
```

AST · строки 319–328

```
321 Если (ActorResponse.IsValid() && !ActorResponse->AvailableActors.IsEmpty() && ActorResponse->Response != EAvaSceneDefaultActorResponse::SkipActor)
324   Возвращает EVisibility::Visible
327 Возвращает EVisibility::Hidden
```

<a id="sym-830464"></a>

## SAvaSceneDefaultActorResponseRow::OnUpdateCheckBoxChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 330 · function

```
void SAvaSceneDefaultActorResponseRow::OnUpdateCheckBoxChanged(ECheckBoxState InState)
```

AST · строки 330–336

```
332 Если (ActorResponse.IsValid() && InState == ECheckBoxState::Checked)
334   Записывает в ActorResponse->Response значение EAvaSceneDefaultActorResponse::UpdateActor
```

<a id="sym-830465"></a>

## SAvaSceneDefaultActorResponseRow::GetEnabledCheckBoxState

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 338 · function

```
ECheckBoxState SAvaSceneDefaultActorResponseRow::GetEnabledCheckBoxState() const
```

AST · строки 338–349

```
340 Если (ActorResponse.IsValid())
343   Возвращает ActorResponse->Response == EAvaSceneDefaultActorResponse::SkipActor ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
348 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-830466"></a>

## SAvaSceneDefaultActorResponseRow::OnEnabledCheckBoxChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 351 · function

```
void SAvaSceneDefaultActorResponseRow::OnEnabledCheckBoxChanged(ECheckBoxState InState)
```

AST · строки 351–369

```
353 Если (!ActorResponse.IsValid())
355   Завершает вызов без значения
359 Выбор ветви — switch (InState)
361   Ветка ECheckBoxState::Unchecked
362     Записывает в ActorResponse->Response значение EAvaSceneDefaultActorResponse::SkipActor
363     Выходит из ближайшего цикла или switch — break;
365   Ветка ECheckBoxState::Checked
366     Записывает в ActorResponse->Response значение EAvaSceneDefaultActorResponse::CreateNewActor
367     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-830467"></a>

## SAvaSceneDefaultActorResponseRow::GetActorSelectVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 371 · function

```
EVisibility SAvaSceneDefaultActorResponseRow::GetActorSelectVisibility() const
```

AST · строки 371–381

```
373 Если (ActorResponse.IsValid() && !ActorResponse->AvailableActors.IsEmpty() && (ActorResponse->Response == EAvaSceneDefaultActorResponse::ReplaceActor || ActorResponse->Response == EAvaSceneDefaultActorResponse::UpdateActor))
377   Возвращает EVisibility::Visible
380 Возвращает EVisibility::Hidden
```

<a id="sym-830468"></a>

## SAvaSceneDefaultActorResponseRow::OnActorPickerSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 383 · function

```
void SAvaSceneDefaultActorResponseRow::OnActorPickerSelected(AActor * InActor)
```

AST · строки 383–403

```
385 Вызывает SelectedActorLabel.Reset()
386 Вызывает SelectedActorColor.Reset()
388 Если (!ActorResponse.IsValid())
390   Завершает вызов без значения
393 Записывает в ActorResponse->SelectedActor значение InActor
395 Если (!HasSelectedActor())
397   Записывает в ActorResponse->Response значение EAvaSceneDefaultActorResponse::CreateNewActor
399 Иначе
399   Если (ActorResponse->Response != EAvaSceneDefaultActorResponse::UpdateActor)
401     Записывает в ActorResponse->Response значение EAvaSceneDefaultActorResponse::ReplaceActor
```

<a id="sym-830469"></a>

## SAvaSceneDefaultActorResponseRow::GetActorSelectRowColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 405 · function

```
FSlateColor SAvaSceneDefaultActorResponseRow::GetActorSelectRowColor() const
```

AST · строки 405–443

```
407 Если (!SelectedActorColor.IsSet())
409   Объявляет — static const FSlateColor Valid = FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText").ColorAndOpacity;
410   Объявляет — static const FSlateColor Invalid = FSlateColor(EStyleColor::AccentRed);
412   Если (!ActorResponse.IsValid())
414     Записывает в SelectedActorColor значение Invalid
416   Иначе
416     Если (!IsSelectableActor(ActorResponse->SelectedActor))
418       Записывает в SelectedActorColor значение Valid
420     Иначе
420       Если (TSharedPtr<SAvaSceneDefaultActorResponses> ActorResponses = ActorResponsesWeak.Pin())
422         Объявляет — int32 MatchCount = 0;
424         Перебор — for (const TSharedRef<FAvaSceneDefaultActorResponse>& ActorResponseIter : ActorResponses->GetResponses())
426           Если (IsSelectableActor(ActorResponseIter->SelectedActor) && ActorResponseIter->Response != EAvaSceneDefaultActorResponse::ReplaceActor && ActorResponseIter->SelectedActor == ActorResponse->SelectedActor)
430             Операция — ++MatchCount
434         Записывает в SelectedActorColor значение (MatchCount < 2) ? Valid : Invalid
436       Иначе
438         Записывает в SelectedActorColor значение Invalid
442 Возвращает SelectedActorColor.GetValue()
```

<a id="sym-830470"></a>

## SAvaSceneDefaultActorResponseRow::GetActorSelectRowLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 445 · function

```
FText SAvaSceneDefaultActorResponseRow::GetActorSelectRowLabel() const
```

AST · строки 445–462

```
447 Если (!SelectedActorLabel.IsSet())
449   Если (ActorResponse.IsValid())
451     Если (IsSelectableActor(ActorResponse->SelectedActor))
453       Записывает в SelectedActorLabel значение FText::FromString(ActorResponse->SelectedActor->GetActorNameOrLabel())
454       Возвращает SelectedActorLabel.GetValue()
458   Записывает в SelectedActorLabel значение INVTEXT("-")
461 Возвращает SelectedActorLabel.GetValue()
```

<a id="sym-830471"></a>

## SAvaSceneDefaultActorResponseRow::HasSelectedActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 464 · function

```
bool SAvaSceneDefaultActorResponseRow::HasSelectedActor() const
```

AST · строки 464–472

```
466 Если (ActorResponse.IsValid())
468   Возвращает IsSelectableActor(ActorResponse->SelectedActor)
471 Возвращает false
```

<a id="sym-830472"></a>

## SAvaSceneDefaultActorResponseRow::IsSelectableActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.cpp, строка 474 · function

```
bool SAvaSceneDefaultActorResponseRow::IsSelectableActor(TWeakObjectPtr<AActor> InActor)
```

AST · строки 474–477

```
476 Возвращает !!InActor.Get()
```

<a id="sym-830473"></a>

## SAvaSceneDefaultActorResponseRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 21 · function

```
SAvaSceneDefaultActorResponseRow::SLATE_BEGIN_ARGS(SAvaSceneDefaultActorResponseRow)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-830474"></a>

## SAvaSceneDefaultActorResponseRow::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 25 · prototype

```
void SAvaSceneDefaultActorResponseRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<SAvaSceneDefaultActorResponses> & InActorResponses,const TSharedRef<FAvaSceneDefaultActorResponse> & InActorResponse)
```

[Разбор связанной реализации](symbols-0831.md#sym-830445)

<a id="sym-830475"></a>

## SAvaSceneDefaultActorResponseRow::GenerateWidgetForColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 29 · prototype

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0831.md#sym-830446)

Комментарий исходника

```
~ Begin SMultiColumnTableRow
```

<a id="sym-830476"></a>

## SAvaSceneDefaultActorResponseRow::IsSelectableActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 32 · prototype

```
bool SAvaSceneDefaultActorResponseRow::IsSelectableActor(TWeakObjectPtr<AActor> InActor)
```

[Разбор связанной реализации](symbols-0831.md#sym-830472)

<a id="sym-830477"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_Description

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 47 · prototype

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateRow_Description()
```

[Разбор связанной реализации](symbols-0831.md#sym-830447)

<a id="sym-830478"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_Actor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 48 · prototype

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateRow_Actor()
```

[Разбор связанной реализации](symbols-0831.md#sym-830448)

<a id="sym-830479"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_CreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 49 · prototype

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateRow_CreateNew()
```

[Разбор связанной реализации](symbols-0831.md#sym-830451)

<a id="sym-830480"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_Replace

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 50 · prototype

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateRow_Replace()
```

[Разбор связанной реализации](symbols-0831.md#sym-830452)

<a id="sym-830481"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_Update

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 51 · prototype

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateRow_Update()
```

[Разбор связанной реализации](symbols-0831.md#sym-830453)

<a id="sym-830482"></a>

## SAvaSceneDefaultActorResponseRow::GenerateRow_Enabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 52 · prototype

```
TSharedRef<SWidget> SAvaSceneDefaultActorResponseRow::GenerateRow_Enabled()
```

[Разбор связанной реализации](symbols-0831.md#sym-830454)

<a id="sym-830483"></a>

## SAvaSceneDefaultActorResponseRow::GetDescriptionColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 54 · prototype

```
FSlateColor SAvaSceneDefaultActorResponseRow::GetDescriptionColor() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830455)

<a id="sym-830484"></a>

## SAvaSceneDefaultActorResponseRow::GetCreateNewCheckBoxState

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 56 · prototype

```
ECheckBoxState SAvaSceneDefaultActorResponseRow::GetCreateNewCheckBoxState() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830456)

<a id="sym-830485"></a>

## SAvaSceneDefaultActorResponseRow::GetCreateNewCheckBoxVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 57 · prototype

```
EVisibility SAvaSceneDefaultActorResponseRow::GetCreateNewCheckBoxVisibility() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830457)

<a id="sym-830486"></a>

## SAvaSceneDefaultActorResponseRow::OnCreateNewCheckBoxChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 58 · prototype

```
void SAvaSceneDefaultActorResponseRow::OnCreateNewCheckBoxChanged(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0831.md#sym-830458)

<a id="sym-830487"></a>

## SAvaSceneDefaultActorResponseRow::GetReplaceCheckBoxState

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 60 · prototype

```
ECheckBoxState SAvaSceneDefaultActorResponseRow::GetReplaceCheckBoxState() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830459)

<a id="sym-830488"></a>

## SAvaSceneDefaultActorResponseRow::GetReplaceCheckBoxVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 61 · prototype

```
EVisibility SAvaSceneDefaultActorResponseRow::GetReplaceCheckBoxVisibility() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830460)

<a id="sym-830489"></a>

## SAvaSceneDefaultActorResponseRow::OnReplaceCheckBoxChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 62 · prototype

```
void SAvaSceneDefaultActorResponseRow::OnReplaceCheckBoxChanged(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0831.md#sym-830461)

<a id="sym-830490"></a>

## SAvaSceneDefaultActorResponseRow::GetUpdateCheckBoxState

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 64 · prototype

```
ECheckBoxState SAvaSceneDefaultActorResponseRow::GetUpdateCheckBoxState() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830462)

<a id="sym-830491"></a>

## SAvaSceneDefaultActorResponseRow::GetUpdateCheckBoxVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 65 · prototype

```
EVisibility SAvaSceneDefaultActorResponseRow::GetUpdateCheckBoxVisibility() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830463)

<a id="sym-830492"></a>

## SAvaSceneDefaultActorResponseRow::OnUpdateCheckBoxChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 66 · prototype

```
void SAvaSceneDefaultActorResponseRow::OnUpdateCheckBoxChanged(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0831.md#sym-830464)

<a id="sym-830493"></a>

## SAvaSceneDefaultActorResponseRow::GetEnabledCheckBoxState

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 68 · prototype

```
ECheckBoxState SAvaSceneDefaultActorResponseRow::GetEnabledCheckBoxState() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830465)

<a id="sym-830494"></a>

## SAvaSceneDefaultActorResponseRow::OnEnabledCheckBoxChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 69 · prototype

```
void SAvaSceneDefaultActorResponseRow::OnEnabledCheckBoxChanged(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0831.md#sym-830466)

<a id="sym-830495"></a>

## SAvaSceneDefaultActorResponseRow::GetActorSelectVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 71 · prototype

```
EVisibility SAvaSceneDefaultActorResponseRow::GetActorSelectVisibility() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830467)

<a id="sym-830496"></a>

## SAvaSceneDefaultActorResponseRow::OnActorPickerSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 72 · prototype

```
void SAvaSceneDefaultActorResponseRow::OnActorPickerSelected(AActor * InActor)
```

[Разбор связанной реализации](symbols-0831.md#sym-830468)

<a id="sym-830497"></a>

## SAvaSceneDefaultActorResponseRow::GetActorSelectRowColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 74 · prototype

```
FSlateColor SAvaSceneDefaultActorResponseRow::GetActorSelectRowColor() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830469)

<a id="sym-830498"></a>

## SAvaSceneDefaultActorResponseRow::GetActorSelectRowLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 75 · prototype

```
FText SAvaSceneDefaultActorResponseRow::GetActorSelectRowLabel() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830470)

<a id="sym-830499"></a>

## SAvaSceneDefaultActorResponseRow::HasSelectedActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponseRow.h, строка 77 · prototype

```
bool SAvaSceneDefaultActorResponseRow::HasSelectedActor() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830471)

<a id="sym-830500"></a>

## SAvaSceneDefaultActorResponses::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.cpp, строка 74 · function

```
void SAvaSceneDefaultActorResponses::Construct(const FArguments & InArgs,UWorld * InWorld,const TArray<TSharedRef<FAvaSceneDefaultActorResponse>> & InResponses)
```

AST · строки 74–161

```
76 Объявляет — using namespace UE::AvaEditor::Private;
78 Записывает в World значение InWorld
79 Записывает в Responses значение InResponses
80 Записывает в bAccepted значение false
82 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow);
84 Перебор — for (const FAvaSceneDefaultActorResponseColumnData& PerColumnData : ColumnData)
86   Если (PerColumnData.Name != EnabledRowName)
88     Вызывает HeaderRow->AddColumn( SHeaderRow::Column(PerColumnData.Name) .DefaultLabel(PerColumnData.Description) .DefaultTooltip(PerColumnData.Tooltip) .FillWidth(PerColumnData.FillWidth) .FixedWidth(PerColumnData.FixedWidth) .HAlignHeader(HAlign_Center) )
97   Иначе
99     Вызывает HeaderRow->AddColumn( SHeaderRow::Column(PerColumnData.Name) .FillWidth(PerColumnData.FillWidth) .FixedWidth(PerColumnData.FixedWidth) .HAlignHeader(HAlign_Center) .HeaderContent() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(PerColumnData.Tooltip) [ SNew(SCheckBox) .IsChecked(this, &SAvaSceneDefaultActorResponses::GetEnableAllCheckState) .OnCheckStateChanged(this, &SAvaSceneDefaultActorResponses::OnEnableAllChecked) ] ] )
120 Записывает в ListView значение SNew(SListView<TSharedRef<FAvaSceneDefaultActorResponse>>) .HeaderRow(HeaderRow) .ListItemsSource(&Responses) .Orientation(Orient_Vertical) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SAvaSceneDefaultActorResponses::GenerateRow)
127 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ ListView.ToSharedRef() ] + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f, 10.f) [ SNew(SButton) .Text(LOCTEXT("Spawn", "Spawn")) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .OnClicked(this, &SAvaSceneDefaultActorResponses::OnOkayClick) .IsEnabled(this, &SAvaSceneDefaultActorResponses::IsOkayEnabled) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f, 10.f) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .ButtonStyle(FAppStyle::Get(), "Button") .OnClicked(this, &SAvaSceneDefaultActorResponses::OnCancelClick) ] ] ]
```

<a id="sym-830501"></a>

## SAvaSceneDefaultActorResponses::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.cpp, строка 163 · function

```
FReply SAvaSceneDefaultActorResponses::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 163–172

```
165 Если (InKeyEvent.GetKey() == EKeys::Escape)
167   Вызывает CloseWindow()
168   Возвращает FReply::Handled()
171 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-830502"></a>

## SAvaSceneDefaultActorResponses::GenerateRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.cpp, строка 174 · function

```
TSharedRef<ITableRow> SAvaSceneDefaultActorResponses::GenerateRow(TSharedRef<FAvaSceneDefaultActorResponse> InListItem,const TSharedRef<STableViewBase> & InListView)
```

AST · строки 174–178

```
177 Возвращает SNew(SAvaSceneDefaultActorResponseRow, InListView, SharedThis(this), InListItem)
```

<a id="sym-830503"></a>

## SAvaSceneDefaultActorResponses::IsOkayEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.cpp, строка 180 · function

```
bool SAvaSceneDefaultActorResponses::IsOkayEnabled() const
```

AST · строки 180–208

```
182 Объявляет — TSet<AActor*> OverriddenActors;
184 Перебор — for (const TSharedRef<FAvaSceneDefaultActorResponse>& ActorResponse : Responses)
186   Если (ActorResponse->Response != EAvaSceneDefaultActorResponse::ReplaceActor && ActorResponse->Response != EAvaSceneDefaultActorResponse::UpdateActor)
189     Переходит к следующей итерации — continue;
192   Объявляет — AActor* Actor = ActorResponse->SelectedActor.Get();
194   Если (!Actor)
196     Переходит к следующей итерации — continue;
199   Если (OverriddenActors.Contains(Actor))
201     Возвращает false
204   Вызывает OverriddenActors.Add(Actor)
207 Возвращает true
```

<a id="sym-830504"></a>

## SAvaSceneDefaultActorResponses::OnOkayClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.cpp, строка 210 · function

```
FReply SAvaSceneDefaultActorResponses::OnOkayClick()
```

AST · строки 210–216

```
212 Записывает в bAccepted значение true
213 Вызывает CloseWindow()
215 Возвращает FReply::Handled()
```

<a id="sym-830505"></a>

## SAvaSceneDefaultActorResponses::OnCancelClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.cpp, строка 218 · function

```
FReply SAvaSceneDefaultActorResponses::OnCancelClick()
```

AST · строки 218–223

```
220 Вызывает CloseWindow()
222 Возвращает FReply::Handled()
```

<a id="sym-830506"></a>

## SAvaSceneDefaultActorResponses::CloseWindow

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.cpp, строка 225 · function

```
void SAvaSceneDefaultActorResponses::CloseWindow()
```

AST · строки 225–231

```
227 Если (TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(SharedThis(this)))
229   Вызывает FSlateApplication::Get().RequestDestroyWindow(Window.ToSharedRef())
```

<a id="sym-830507"></a>

## SAvaSceneDefaultActorResponses::GetEnableAllCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.cpp, строка 233 · function

```
ECheckBoxState SAvaSceneDefaultActorResponses::GetEnableAllCheckState() const
```

AST · строки 233–254

```
235 Объявляет — ECheckBoxState State = ECheckBoxState::Undetermined;
237 Перебор — for (const TSharedRef<FAvaSceneDefaultActorResponse>& ActorResponse : Responses)
239   Объявляет — const ECheckBoxState ActorResponseCheckState = ActorResponse->Response == EAvaSceneDefaultActorResponse::SkipActor ? ECheckBoxState::Unchecked : ECheckBoxState::Checked;
243   Если (State == ECheckBoxState::Undetermined)
245     Записывает в State значение ActorResponseCheckState
247   Иначе
247     Если (State != ActorResponseCheckState)
249       Возвращает ECheckBoxState::Undetermined
253 Возвращает State
```

<a id="sym-830508"></a>

## SAvaSceneDefaultActorResponses::OnEnableAllChecked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.cpp, строка 256 · function

```
void SAvaSceneDefaultActorResponses::OnEnableAllChecked(ECheckBoxState InState)
```

AST · строки 256–271

```
258 Перебор — for (const TSharedRef<FAvaSceneDefaultActorResponse>& ActorResponse : Responses)
260   Выбор ветви — switch (InState)
262     Ветка ECheckBoxState::Unchecked
263       Записывает в ActorResponse->Response значение EAvaSceneDefaultActorResponse::SkipActor
264       Выходит из ближайшего цикла или switch — break;
266     Ветка ECheckBoxState::Checked
267       Записывает в ActorResponse->Response значение EAvaSceneDefaultActorResponse::CreateNewActor
268       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-830509"></a>

## SAvaSceneDefaultActorResponses::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.h, строка 19 · function

```
SAvaSceneDefaultActorResponses::SLATE_BEGIN_ARGS(SAvaSceneDefaultActorResponses)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-830510"></a>

## SAvaSceneDefaultActorResponses::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.h, строка 30 · prototype

```
void SAvaSceneDefaultActorResponses::Construct(const FArguments & InArgs,UWorld * InWorld,const TArray<TSharedRef<FAvaSceneDefaultActorResponse>> & InResponses)
```

[Разбор связанной реализации](symbols-0831.md#sym-830500)

<a id="sym-830511"></a>

## SAvaSceneDefaultActorResponses::GetWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.h, строка 32 · function

```
UWorld * SAvaSceneDefaultActorResponses::GetWorld() const
```

Возвращает результат World.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает World.Get()
```

<a id="sym-830512"></a>

## SAvaSceneDefaultActorResponses::GetResponses

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.h, строка 34 · function

```
const TArray<TSharedRef<FAvaSceneDefaultActorResponse>> & SAvaSceneDefaultActorResponses::GetResponses() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Responses
```

<a id="sym-830513"></a>

## SAvaSceneDefaultActorResponses::WasAccepted

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.h, строка 36 · function

```
bool SAvaSceneDefaultActorResponses::WasAccepted() const
```

AST · строки 36–36

```
36 Возвращает bAccepted
```

<a id="sym-830514"></a>

## SAvaSceneDefaultActorResponses::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.h, строка 39 · prototype

```
FReply SAvaSceneDefaultActorResponses::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0831.md#sym-830501)

Комментарий исходника

```
~ Start SWidget
```

<a id="sym-830515"></a>

## SAvaSceneDefaultActorResponses::GenerateRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.h, строка 49 · prototype

```
TSharedRef<ITableRow> SAvaSceneDefaultActorResponses::GenerateRow(TSharedRef<FAvaSceneDefaultActorResponse> InListItem,const TSharedRef<STableViewBase> & InListView)
```

[Разбор связанной реализации](symbols-0831.md#sym-830502)

<a id="sym-830516"></a>

## SAvaSceneDefaultActorResponses::IsOkayEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.h, строка 51 · prototype

```
bool SAvaSceneDefaultActorResponses::IsOkayEnabled() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830503)

<a id="sym-830517"></a>

## SAvaSceneDefaultActorResponses::OnOkayClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.h, строка 53 · prototype

```
FReply SAvaSceneDefaultActorResponses::OnOkayClick()
```

[Разбор связанной реализации](symbols-0831.md#sym-830504)

<a id="sym-830518"></a>

## SAvaSceneDefaultActorResponses::OnCancelClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.h, строка 55 · prototype

```
FReply SAvaSceneDefaultActorResponses::OnCancelClick()
```

[Разбор связанной реализации](symbols-0831.md#sym-830505)

<a id="sym-830519"></a>

## SAvaSceneDefaultActorResponses::CloseWindow

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.h, строка 57 · prototype

```
void SAvaSceneDefaultActorResponses::CloseWindow()
```

[Разбор связанной реализации](symbols-0831.md#sym-830506)

<a id="sym-830520"></a>

## SAvaSceneDefaultActorResponses::GetEnableAllCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.h, строка 59 · prototype

```
ECheckBoxState SAvaSceneDefaultActorResponses::GetEnableAllCheckState() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830507)

<a id="sym-830521"></a>

## SAvaSceneDefaultActorResponses::OnEnableAllChecked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Scene/SAvaSceneDefaultActorResponses.h, строка 61 · prototype

```
void SAvaSceneDefaultActorResponses::OnEnableAllChecked(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0831.md#sym-830508)

<a id="sym-830522"></a>

## FAvaPivotSetOperation::FAvaPivotSetOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaPivotSetOperation.cpp, строка 14 · function

```
FAvaPivotSetOperation::FAvaPivotSetOperation(UWorld * InWorld,EAvaPivotBoundsType InBoundsType,PivotSetCallbackType InPivotSetPredicate)
```

AST · строки 14–19

```
16 Записывает в World значение InWorld
17 Записывает в BoundsType значение InBoundsType
18 Записывает в PivotSetCallback значение InPivotSetPredicate
```

<a id="sym-830523"></a>

## FAvaPivotSetOperation::SetPivot

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaPivotSetOperation.cpp, строка 21 · function

```
void FAvaPivotSetOperation::SetPivot()
```

AST · строки 21–98

```
23 Записывает в SelectionProvider значение UAvaSelectionProviderSubsystem::Get(World, /* bInGenerateErrors */ true)
25 Если (!SelectionProvider)
27   Завершает вызов без значения
30 Записывает в BoundsProvider значение UAvaBoundsProviderSubsystem::Get(World, /* bInGenerateErrors */ true)
32 Если (!BoundsProvider)
34   Завершает вызов без значения
37 Записывает в SelectedActors значение SelectionProvider->GetSelectedActors()
39 Если (SelectedActors.IsEmpty())
41   Завершает вызов без значения
45 Вызывает SelectedActorSet.Reserve(SelectedActors.Num())
47 Вызывает Algo::Transform( SelectedActors, SelectedActorSet, [](const TWeakObjectPtr<AActor>& InElement) { return InElement.Get(); } )
54 Вызывает ValidActors.Reserve(SelectedActorSet.Num())
55 Вызывает ValidActorsSet.Reserve(SelectedActorSet.Num())
57 Вызывает GenerateValidActors()
59 Если (ValidActors.Num() == 0)
61   Завершает вызов без значения
64 Если (BoundsType == EAvaPivotBoundsType::Selection)
66   Записывает в AxisAlignedBounds значение BoundsProvider->GetSelectionBounds(true)
68   Если (!AxisAlignedBounds.IsValid)
70     Завершает вызов без значения
74   Записывает в AxisAlignedTransform значение SelectedActors[0]->GetActorTransform()
77   Объявляет — bool bHasCommonParent = true;
78   Объявляет — AActor* CommonParent = ValidActors[0]->GetAttachParentActor();
80   Перебор — for (AActor* ValidActor : ValidActors)
82     Если (ValidActor->GetAttachParentActor() != CommonParent)
84       Записывает в bHasCommonParent значение false
85       Выходит из ближайшего цикла или switch — break;
90   Если (bHasCommonParent)
92     Вызывает SetPivotCommonParent(CommonParent)
93     Завершает вызов без значения
97 Вызывает SetPivotIndividual()
```

<a id="sym-830524"></a>

## FAvaPivotSetOperation::SetPivot::__anon291290b50102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaPivotSetOperation.cpp, строка 50 · function

```
FAvaPivotSetOperation::SetPivot::__anon291290b50102(const TWeakObjectPtr<AActor>& InElement)
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — []
50 Возвращает InElement.Get()
```

<a id="sym-830525"></a>

## FAvaPivotSetOperation::GenerateValidActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaPivotSetOperation.cpp, строка 100 · function

```
void FAvaPivotSetOperation::GenerateValidActors()
```

AST · строки 100–131

```
102 Перебор — for (const TWeakObjectPtr<AActor>& SelectedActorWeak : SelectedActors)
104   Если (AActor* SelectedActor = SelectedActorWeak.Get())
106     Объявляет — TSet<AActor*> ActorChain;
107     Объявляет — bool bFoundSelectedParent = false;
109     Цикл — for (AActor* ParentActor = SelectedActor; IsValid(ParentActor); ParentActor = ParentActor->GetAttachParentActor())
111       Если ((ParentActor != SelectedActor && SelectedActorSet.Contains(ParentActor)) || InvalidActors.Contains(ParentActor))
113         Записывает в bFoundSelectedParent значение true
114         Выходит из ближайшего цикла или switch — break;
117       Вызывает ActorChain.Add(ParentActor)
120     Если (bFoundSelectedParent)
122       Вызывает InvalidActors.Append(ActorChain)
124     Иначе
126       Вызывает ValidActors.Add(SelectedActor)
127       Вызывает ValidActorsSet.Add(SelectedActor)
```

<a id="sym-830526"></a>

## FAvaPivotSetOperation::SetPivotCommonParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaPivotSetOperation.cpp, строка 133 · function

```
void FAvaPivotSetOperation::SetPivotCommonParent(AActor * InCommonParent)
```

AST · строки 133–208

```
135 Объявляет — TMap<AActor*, FTransform> OldChildrenTransforms;
136 Вызывает OldChildrenTransforms.Reserve(ValidActors.Num())
138 Перебор — for (AActor* ValidActor : ValidActors)
140   Вызывает OldChildrenTransforms.Emplace(ValidActor, ValidActor->GetActorTransform())
144 Если (!IsValid(InCommonParent) || !InCommonParent->IsA<AAvaNullActor>())
146   Записывает в InCommonParent значение SpawnPivot(ValidActors[0]->GetLevel())
148   Если (!InCommonParent)
150     Завершает вызов без значения
153   Объявляет — FVector PivotLocation = AxisAlignedBounds.GetCenter();
156   Вызывает PivotSetCallback(AxisAlignedBounds, PivotLocation)
159   Записывает в PivotLocation значение AxisAlignedTransform.TransformPositionNoScale(PivotLocation)
161   Вызывает InCommonParent->SetActorLocation(PivotLocation)
162   Вызывает InCommonParent->SetActorRotation(SelectedActors[0]->GetActorRotation())
165 Иначе
167   Объявляет — TConstArrayView<TWeakObjectPtr<AActor>> PivotChildren = SelectionProvider->GetAttachedActors(InCommonParent, false);
169   Перебор — for (const TWeakObjectPtr<AActor>& PivotChildWeak : PivotChildren)
171     Если (AActor* PivotChild = PivotChildWeak.Get())
174       Если (!ValidActorsSet.Contains(PivotChild))
176         Вызывает OldChildrenTransforms.Emplace(PivotChild, PivotChild->GetActorTransform())
181   Объявляет — FVector PivotLocation = AxisAlignedTransform.InverseTransformPositionNoScale(InCommonParent->GetActorLocation());
184   Вызывает PivotSetCallback(AxisAlignedBounds, PivotLocation)
187   Записывает в PivotLocation значение AxisAlignedTransform.TransformPositionNoScale(PivotLocation)
189   Вызывает InCommonParent->SetActorLocation(PivotLocation)
193 Перебор — for (AActor* ValidActor : ValidActors)
195   Объявляет — AActor* AttachParent = ValidActor->GetAttachParentActor();
197   Если (AttachParent != InCommonParent)
199     Вызывает ValidActor->AttachToActor(InCommonParent, FAttachmentTransformRules::SnapToTargetIncludingScale)
204 Перебор — for (const TPair<AActor*, FTransform>& Pair : OldChildrenTransforms)
206   Вызывает Pair.Key->SetActorTransform(Pair.Value)
```

<a id="sym-830527"></a>

## FAvaPivotSetOperation::SetPivotIndividual

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaPivotSetOperation.cpp, строка 210 · function

```
void FAvaPivotSetOperation::SetPivotIndividual()
```

AST · строки 210–337

```
212 Если (ValidActors.Num() > 1)
214   Объявляет — const FText MessageBoxTitle = LOCTEXT("MoveMultiplePivotsTitle", "Move Multiple Pivots");
216   Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo , LOCTEXT("MoveMultiplePivotsMessage", "You are about move/create multiple pivots. Are you sure?") , MessageBoxTitle);
220   Выбор ветви — switch (Response)
222     Ветка EAppReturnType::Yes
223       Выходит из ближайшего цикла или switch — break;
226     Ветка default
227       Завершает вызов без значения
231 Перебор — for (AActor* ValidActor : ValidActors)
233   Выбор ветви — switch (BoundsType)
235     Ветка EAvaPivotBoundsType::Actor
236       Записывает в AxisAlignedBounds значение BoundsProvider->GetActorLocalBounds(ValidActor)
238       Если (!AxisAlignedBounds.IsValid)
240         Переходит к следующей итерации — continue;
243       Записывает в AxisAlignedTransform значение ValidActor->GetActorTransform()
244       Выходит из ближайшего цикла или switch — break;
246     Ветка EAvaPivotBoundsType::ActorAndChildren
247       Записывает в AxisAlignedBounds значение BoundsProvider->GetActorAndChildrenLocalBounds(ValidActor)
249       Если (!AxisAlignedBounds.IsValid)
251         Переходит к следующей итерации — continue;
254       Записывает в AxisAlignedTransform значение ValidActor->GetActorTransform()
255       Выходит из ближайшего цикла или switch — break;
257     Ветка EAvaPivotBoundsType::Selection
259       Выходит из ближайшего цикла или switch — break;
261     Ветка default
262       Вызывает checkNoEntry()
263       Завершает вызов без значения
266   Объявляет — AActor* Parent = ValidActor->GetAttachParentActor();
267   Объявляет — AAvaNullActor* ParentPivot = Cast<AAvaNullActor>(Parent);
268   Объявляет — bool bIsNewPivot = false;
269   Объявляет — const FTransform CurrentActorTransform = ValidActor->GetActorTransform();
270   Объявляет — TMap<AActor*, FTransform> OldChildrenTransforms;
273   Если (IsValid(ParentPivot))
275     Объявляет — TConstArrayView<TWeakObjectPtr<AActor>> PivotChildren = SelectionProvider->GetAttachedActors(ParentPivot, false);
277     Перебор — for (const TWeakObjectPtr<AActor>& PivotChildWeak : PivotChildren)
279       Если (AActor* PivotChild = PivotChildWeak.Get())
281         Если (PivotChild != ValidActor)
283           Вызывает OldChildrenTransforms.Emplace(PivotChild, PivotChild->GetActorTransform())
289   Иначе
291     Записывает в bIsNewPivot значение true
292     Записывает в ParentPivot значение SpawnPivot(ValidActor->GetLevel())
294     Если (!ParentPivot)
296       Переходит к следующей итерации — continue;
300     Вызывает ValidActor->AttachToActor(ParentPivot, FAttachmentTransformRules::SnapToTargetIncludingScale)
302     Если (Parent)
304       Вызывает ParentPivot->AttachToComponent( ValidActor->GetRootComponent()->GetAttachParent(), FAttachmentTransformRules::SnapToTargetIncludingScale )
312   Объявляет — FVector PivotLocation = AxisAlignedTransform.InverseTransformPositionNoScale(ParentPivot->GetActorLocation());
315   Вызывает PivotSetCallback(AxisAlignedBounds, PivotLocation)
318   Записывает в PivotLocation значение AxisAlignedTransform.TransformPositionNoScale(PivotLocation)
321   Вызывает ParentPivot->SetActorLocation(PivotLocation)
323   Если (bIsNewPivot)
325     Вызывает ParentPivot->SetActorRotation(CurrentActorTransform.GetRotation())
329   Вызывает ValidActor->SetActorTransform(CurrentActorTransform)
332   Перебор — for (const TPair<AActor*, FTransform>& Pair : OldChildrenTransforms)
334     Вызывает Pair.Key->SetActorTransform(Pair.Value)
```

<a id="sym-830528"></a>

## FAvaPivotSetOperation::SpawnPivot

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaPivotSetOperation.cpp, строка 339 · function

```
AAvaNullActor * FAvaPivotSetOperation::SpawnPivot(ULevel * InLevel)
```

AST · строки 339–354

```
341 Объявляет — FActorSpawnParameters SpawnParams;
342 Записывает в SpawnParams.OverrideLevel значение InLevel
343 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
344 Записывает в SpawnParams.bNoFail значение true
346 Объявляет — AAvaNullActor* NewPivot = World->SpawnActor<AAvaNullActor>(SpawnParams);
348 Если (!ensureMsgf(NewPivot, TEXT("Unable to spawn new null actor as pivot.")))
350   Возвращает nullptr
350   Операция — ;
353 Возвращает NewPivot
```

<a id="sym-830529"></a>

## FAvaPivotSetOperation::FAvaPivotSetOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaPivotSetOperation.h, строка 32 · prototype

```
FAvaPivotSetOperation::FAvaPivotSetOperation(UWorld * InWorld,EAvaPivotBoundsType InBoundsType,PivotSetCallbackType InPivotSetPredicate)
```

[Разбор связанной реализации](symbols-0831.md#sym-830522)

<a id="sym-830530"></a>

## FAvaPivotSetOperation::SetPivot

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaPivotSetOperation.h, строка 34 · prototype

```
void FAvaPivotSetOperation::SetPivot()
```

[Разбор связанной реализации](symbols-0831.md#sym-830523)

<a id="sym-830531"></a>

## FAvaPivotSetOperation::GenerateValidActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaPivotSetOperation.h, строка 61 · prototype

```
void FAvaPivotSetOperation::GenerateValidActors()
```

[Разбор связанной реализации](symbols-0831.md#sym-830525)

<a id="sym-830532"></a>

## FAvaPivotSetOperation::SetPivotCommonParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaPivotSetOperation.h, строка 63 · prototype

```
void FAvaPivotSetOperation::SetPivotCommonParent(AActor * InCommonParent)
```

[Разбор связанной реализации](symbols-0831.md#sym-830526)

<a id="sym-830533"></a>

## FAvaPivotSetOperation::SetPivotIndividual

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaPivotSetOperation.h, строка 65 · prototype

```
void FAvaPivotSetOperation::SetPivotIndividual()
```

[Разбор связанной реализации](symbols-0831.md#sym-830527)

<a id="sym-830534"></a>

## FAvaPivotSetOperation::SpawnPivot

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaPivotSetOperation.h, строка 67 · prototype

```
AAvaNullActor * FAvaPivotSetOperation::SpawnPivot(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0831.md#sym-830528)

<a id="sym-830535"></a>

## FAvaSelectionProviderExtension::~FAvaSelectionProviderExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.cpp, строка 16 · function

```
FAvaSelectionProviderExtension::~FAvaSelectionProviderExtension()
```

AST · строки 16–22

```
18 Если (GEngine)
20   Вызывает GEngine->OnLevelActorAttached().RemoveAll(this)
```

<a id="sym-830536"></a>

## FAvaSelectionProviderExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.cpp, строка 24 · function

```
void FAvaSelectionProviderExtension::Activate()
```

AST · строки 24–32

```
26 Вызывает FAvaEditorExtension::Activate()
28 Если (GEngine)
30   Вызывает GEngine->OnLevelActorAttached().AddSP(this, &FAvaSelectionProviderExtension::OnLevelAttachmentChange)
```

<a id="sym-830537"></a>

## FAvaSelectionProviderExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.cpp, строка 34 · function

```
void FAvaSelectionProviderExtension::Deactivate()
```

AST · строки 34–42

```
36 Вызывает FAvaEditorExtension::Deactivate()
38 Если (GEngine)
40   Вызывает GEngine->OnLevelActorAttached().RemoveAll(this)
```

<a id="sym-830538"></a>

## FAvaSelectionProviderExtension::NotifyOnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.cpp, строка 44 · function

```
void FAvaSelectionProviderExtension::NotifyOnSelectionChanged(const FAvaEditorSelection & InSelection)
```

AST · строки 44–76

```
46 Объявляет — UAvaSelectionProviderSubsystem* SelectionProvider = UAvaSelectionProviderSubsystem::Get(this, /* bInGenerateErrors */ true);
48 Если (!SelectionProvider)
50   Завершает вызов без значения
53 Вызывает SelectionProvider->UpdateSelection(InSelection)
55 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
57 Если (!Editor.IsValid())
59   Завершает вызов без значения
62 Объявляет — TSharedPtr<FAvaViewportExtension> ViewportExtension = Editor->FindExtension<FAvaViewportExtension>();
64 Если (!ViewportExtension.IsValid())
66   Завершает вызов без значения
69 Перебор — for (const TSharedPtr<IAvaViewportClient>& AvaViewportClient : ViewportExtension->GetViewportClients())
71   Если (AvaViewportClient.IsValid())
73     Вызывает AvaViewportClient->OnActorSelectionChanged()
```

<a id="sym-830539"></a>

## FAvaSelectionProviderExtension::OnLevelAttachmentChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.cpp, строка 78 · function

```
void FAvaSelectionProviderExtension::OnLevelAttachmentChange(AActor * InAttachedActor,const AActor * InAttachedToActor)
```

AST · строки 78–88

```
80 Объявляет — UAvaSelectionProviderSubsystem* SelectionProvider = UAvaSelectionProviderSubsystem::Get(this, /* bInGenerateErrors */ true);
82 Если (!SelectionProvider)
84   Завершает вызов без значения
87 Вызывает SelectionProvider->ClearAttachedActorCache()
```

<a id="sym-830540"></a>

## FAvaSelectionProviderExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.cpp, строка 90 · function

```
void FAvaSelectionProviderExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 90–277

```
92 Вызывает FAvaEditorExtension::BindCommands(InCommandList)
94 Объявляет — const FAvaEditorCommands& AvaEditorCommands = FAvaEditorCommands::Get();
95 Объявляет — FUICommandList& CommandListRef = *InCommandList;
98 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotTopLeftActor, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(-1, 1), EAvaPivotBoundsType::Actor) )
103 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotTopMiddleActor, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(0, 1), EAvaPivotBoundsType::Actor) )
108 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotTopRightActor, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(1, 1), EAvaPivotBoundsType::Actor) )
113 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotMiddleLeftActor, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(-1, 0), EAvaPivotBoundsType::Actor) )
118 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotCenterActor, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(0, 0), EAvaPivotBoundsType::Actor) )
123 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotMiddleRightActor, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(1, 0), EAvaPivotBoundsType::Actor) )
128 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotBottomLeftActor, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(-1, -1), EAvaPivotBoundsType::Actor) )
133 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotBottomMiddleActor, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(0, -1), EAvaPivotBoundsType::Actor) )
138 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotBottomRightActor, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(1, -1), EAvaPivotBoundsType::Actor) )
143 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotDepthFrontActor, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetDepthPivot, 1.0, EAvaPivotBoundsType::Actor) )
148 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotDepthMiddleActor, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetDepthPivot, 0.0, EAvaPivotBoundsType::Actor) )
153 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotDepthBackActor, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetDepthPivot, -1.0, EAvaPivotBoundsType::Actor) )
158 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotTopLeftActorAndChildren, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(-1, 1), EAvaPivotBoundsType::ActorAndChildren) )
163 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotTopMiddleActorAndChildren, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(0, 1), EAvaPivotBoundsType::ActorAndChildren) )
168 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotTopRightActorAndChildren, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(1, 1), EAvaPivotBoundsType::ActorAndChildren) )
173 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotMiddleLeftActorAndChildren, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(-1, 0), EAvaPivotBoundsType::ActorAndChildren) )
178 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotCenterActorAndChildren, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(0, 0), EAvaPivotBoundsType::ActorAndChildren) )
183 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotMiddleRightActorAndChildren, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(1, 0), EAvaPivotBoundsType::ActorAndChildren) )
188 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotBottomLeftActorAndChildren, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(-1, -1), EAvaPivotBoundsType::ActorAndChildren) )
193 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotBottomMiddleActorAndChildren, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(0, -1), EAvaPivotBoundsType::ActorAndChildren) )
198 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotBottomRightActorAndChildren, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(1, -1), EAvaPivotBoundsType::ActorAndChildren) )
203 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotDepthFrontActorAndChildren, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetDepthPivot, 1.0, EAvaPivotBoundsType::ActorAndChildren) )
208 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotDepthMiddleActorAndChildren, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetDepthPivot, 0.0, EAvaPivotBoundsType::ActorAndChildren) )
213 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotDepthBackActorAndChildren, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetDepthPivot, -1.0, EAvaPivotBoundsType::ActorAndChildren) )
218 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotTopLeftSelection, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(-1, 1), EAvaPivotBoundsType::Selection) )
223 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotTopMiddleSelection, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(0, 1), EAvaPivotBoundsType::Selection) )
228 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotTopRightSelection, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(1, 1), EAvaPivotBoundsType::Selection) )
233 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotMiddleLeftSelection, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(-1, 0), EAvaPivotBoundsType::Selection) )
238 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotCenterSelection, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(0, 0), EAvaPivotBoundsType::Selection) )
243 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotMiddleRightSelection, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(1, 0), EAvaPivotBoundsType::Selection) )
248 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotBottomLeftSelection, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(-1, -1), EAvaPivotBoundsType::Selection) )
253 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotBottomMiddleSelection, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(0, -1), EAvaPivotBoundsType::Selection) )
258 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotBottomRightSelection, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetPlanePivot, FVector2D(1, -1), EAvaPivotBoundsType::Selection) )
263 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotDepthFrontSelection, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetDepthPivot, 1.0, EAvaPivotBoundsType::Selection) )
268 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotDepthMiddleSelection, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetDepthPivot, 0.0, EAvaPivotBoundsType::Selection) )
273 Вызывает CommandListRef.MapAction( AvaEditorCommands.PivotDepthBackSelection, FExecuteAction::CreateSP(this, &FAvaSelectionProviderExtension::SetDepthPivot, -1.0, EAvaPivotBoundsType::Selection) )
```

<a id="sym-830541"></a>

## FAvaSelectionProviderExtension::SetPlanePivot

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.cpp, строка 279 · function

```
void FAvaSelectionProviderExtension::SetPlanePivot(FVector2D InPivotUV,EAvaPivotBoundsType InBoundsType)
```

AST · строки 279–295

```
281 Объявляет — FAvaPivotSetOperation PivotOperation( GetWorld(), InBoundsType, [InPivotUV](const FBox AxisAlignedBounds, FVector& InOutPivotLocation) { const FVector AxisAlignedBoundsCenter = AxisAlignedBounds.GetCenter(); const FVector AxisAlignedBoundsSize = AxisAlignedBounds.GetSize(); InOutPivotLocation.Y = AxisAlignedBoundsCenter.Y + (InPivotUV.X * 0.5) * AxisAlignedBoundsSize.Y; InOutPivotLocation.Z = AxisAlignedBoundsCenter.Z + (InPivotUV.Y * 0.5) * AxisAlignedBoundsSize.Z; } );
294 Вызывает PivotOperation.SetPivot()
```

<a id="sym-830542"></a>

## FAvaSelectionProviderExtension::SetPlanePivot::__anonb1ad5fd40102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.cpp, строка 285 · function

```
FAvaSelectionProviderExtension::SetPlanePivot::__anonb1ad5fd40102(const FBox AxisAlignedBounds, FVector& InOutPivotLocation)
```

Лямбда AST · строки 285–291

```
284 Захват лямбды — [InPivotUV]
286 Объявляет — const FVector AxisAlignedBoundsCenter = AxisAlignedBounds.GetCenter();
287 Объявляет — const FVector AxisAlignedBoundsSize = AxisAlignedBounds.GetSize();
289 Записывает в InOutPivotLocation.Y значение AxisAlignedBoundsCenter.Y + (InPivotUV.X * 0.5) * AxisAlignedBoundsSize.Y
290 Записывает в InOutPivotLocation.Z значение AxisAlignedBoundsCenter.Z + (InPivotUV.Y * 0.5) * AxisAlignedBoundsSize.Z
```

<a id="sym-830543"></a>

## FAvaSelectionProviderExtension::SetDepthPivot

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.cpp, строка 297 · function

```
void FAvaSelectionProviderExtension::SetDepthPivot(double InPivotUV,EAvaPivotBoundsType InBoundsType)
```

AST · строки 297–312

```
299 Объявляет — FAvaPivotSetOperation PivotOperation( GetWorld(), InBoundsType, [InPivotUV](const FBox AxisAlignedBounds, FVector& InOutPivotLocation) { const FVector AxisAlignedBoundsCenter = AxisAlignedBounds.GetCenter(); const FVector AxisAlignedBoundsSize = AxisAlignedBounds.GetSize(); InOutPivotLocation.X = AxisAlignedBoundsCenter.X + (InPivotUV * 0.5) * AxisAlignedBoundsSize.X; } );
311 Вызывает PivotOperation.SetPivot()
```

<a id="sym-830544"></a>

## FAvaSelectionProviderExtension::SetDepthPivot::__anonb1ad5fd40202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.cpp, строка 303 · function

```
FAvaSelectionProviderExtension::SetDepthPivot::__anonb1ad5fd40202(const FBox AxisAlignedBounds, FVector& InOutPivotLocation)
```

Лямбда AST · строки 303–308

```
302 Захват лямбды — [InPivotUV]
304 Объявляет — const FVector AxisAlignedBoundsCenter = AxisAlignedBounds.GetCenter();
305 Объявляет — const FVector AxisAlignedBoundsSize = AxisAlignedBounds.GetSize();
307 Записывает в InOutPivotLocation.X значение AxisAlignedBoundsCenter.X + (InPivotUV * 0.5) * AxisAlignedBoundsSize.X
```

<a id="sym-830545"></a>

## FAvaSelectionProviderExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.h, строка 14 · prototype

```
FAvaSelectionProviderExtension::UE_AVA_INHERITS(FAvaSelectionProviderExtension,FAvaEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830546"></a>

## FAvaSelectionProviderExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.h, строка 19 · prototype

```
void FAvaSelectionProviderExtension::Activate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830536)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-830547"></a>

## FAvaSelectionProviderExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.h, строка 20 · prototype

```
void FAvaSelectionProviderExtension::Deactivate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830537)

<a id="sym-830548"></a>

## FAvaSelectionProviderExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.h, строка 21 · prototype

```
void FAvaSelectionProviderExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0831.md#sym-830540)

<a id="sym-830549"></a>

## FAvaSelectionProviderExtension::NotifyOnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.h, строка 22 · prototype

```
void FAvaSelectionProviderExtension::NotifyOnSelectionChanged(const FAvaEditorSelection & InSelection)
```

[Разбор связанной реализации](symbols-0831.md#sym-830538)

<a id="sym-830550"></a>

## FAvaSelectionProviderExtension::SetPlanePivot

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.h, строка 26 · prototype

```
void FAvaSelectionProviderExtension::SetPlanePivot(FVector2D InPivotUV,EAvaPivotBoundsType InBoundsType)
```

[Разбор связанной реализации](symbols-0831.md#sym-830541)

Комментарий исходника

```
InPivotUV should be a UV-style value between -1 and 1 based on the bounds of the selection.
```

<a id="sym-830551"></a>

## FAvaSelectionProviderExtension::SetDepthPivot

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.h, строка 29 · prototype

```
void FAvaSelectionProviderExtension::SetDepthPivot(double InPivotUV,EAvaPivotBoundsType InBoundsType)
```

[Разбор связанной реализации](symbols-0831.md#sym-830543)

Комментарий исходника

```
InPivotUV should be a UV-style value between -1 and 1 based on the bounds of the selection.
```

<a id="sym-830552"></a>

## FAvaSelectionProviderExtension::OnLevelAttachmentChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Selection/AvaSelectionProviderExtension.h, строка 32 · prototype

```
void FAvaSelectionProviderExtension::OnLevelAttachmentChange(AActor * InAttachedActor,const AActor * InAttachedToActor)
```

[Разбор связанной реализации](symbols-0831.md#sym-830539)

<a id="sym-830553"></a>

## UE::AvaEditor::Private::OpenSequenceEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 34 · function

```
ILevelSequenceEditorToolkit * UE::AvaEditor::Private::OpenSequenceEditor(ULevelSequence * InSequence)
```

AST · строки 34–58

```
36 Вызывает check(InSequence)
38 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
39 Вызывает check(AssetEditorSubsystem)
41 Объявляет — constexpr bool bFocusIfOpen = false;
42 Объявляет — IAssetEditorInstance* AssetEditor = AssetEditorSubsystem->FindEditorForAsset(InSequence, bFocusIfOpen);
45 Если (AssetEditor)
47   Возвращает static_cast<ILevelSequenceEditorToolkit*>(AssetEditor)
50 Вызывает AssetEditorSubsystem->OpenEditorForAsset(InSequence)
52 Записывает в AssetEditor значение AssetEditorSubsystem->FindEditorForAsset(InSequence, bFocusIfOpen)
53 Если (ensureAlwaysMsgf(AssetEditor, TEXT("Unable to find Editor for Sequence: %s"), *InSequence->GetName()))
55   Возвращает static_cast<ILevelSequenceEditorToolkit*>(AssetEditor)
57 Возвращает nullptr
```

<a id="sym-830554"></a>

## FAvaLevelSequencerExtension::FAvaLevelSequencerExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 61 · function

```
FAvaLevelSequencerExtension::FAvaLevelSequencerExtension()
```

AST · строки 61–65

```
62 Инициализирует — : FAvaSequencerExtension(LevelEditorTabIds::Sequencer, /*bSupportsDrawerWidget*/false) , SequencerController(FAvaSequencerUtils::CreateSequencerController())
64 Пустое тело функции.
```

<a id="sym-830555"></a>

## FAvaLevelSequencerExtension::~FAvaLevelSequencerExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 67 · function

```
FAvaLevelSequencerExtension::~FAvaLevelSequencerExtension()
```

Передаёт управление RemoveCinematicsToolbarExtension без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает RemoveCinematicsToolbarExtension()
```

<a id="sym-830556"></a>

## FAvaLevelSequencerExtension::MakeSequencerArgs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 72 · function

```
FAvaSequencerArgs FAvaLevelSequencerExtension::MakeSequencerArgs() const
```

AST · строки 72–85

```
74 Объявляет — FAvaSequencerArgs Args = FAvaSequencerExtension::MakeSequencerArgs();
76 Записывает в Args.SequencerController значение SequencerController
79 Записывает в Args.bUseCustomCleanPlaybackMode значение false
82 Записывает в Args.bCanProcessSequencerSelections значение false
84 Возвращает Args
```

<a id="sym-830557"></a>

## FAvaLevelSequencerExtension::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 87 · function

```
void FAvaLevelSequencerExtension::Construct(const TSharedRef<IAvaEditor> & InEditor)
```

AST · строки 87–91

```
89 Вызывает FAvaSequencerExtension::Construct(InEditor)
90 Вызывает AddCinematicsToolbarExtension()
```

<a id="sym-830558"></a>

## FAvaLevelSequencerExtension::ExtendLevelEditorLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 93 · function

```
void FAvaLevelSequencerExtension::ExtendLevelEditorLayout(FLayoutExtender & InExtender) const
```

AST · строки 93–96

```
94 Пустое тело функции.
```

<a id="sym-830559"></a>

## FAvaLevelSequencerExtension::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 98 · function

```
void FAvaLevelSequencerExtension::RegisterTabSpawners(const TSharedRef<IAvaEditor> & InEditor) const
```

AST · строки 98–101

```
99 Пустое тело функции.
```

<a id="sym-830560"></a>

## FAvaLevelSequencerExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 103 · function

```
void FAvaLevelSequencerExtension::Activate()
```

AST · строки 103–114

```
105 Если (!OnAssetEditorOpenedHandle.IsValid())
107   Объявляет — UAssetEditorSubsystem* const AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
108   Вызывает check(AssetEditorSubsystem)
110   Записывает в OnAssetEditorOpenedHandle значение AssetEditorSubsystem->OnAssetEditorOpened().AddSP(this, &FAvaLevelSequencerExtension::OnAssetEditorOpened)
113 Вызывает FAvaSequencerExtension::Activate()
```

<a id="sym-830561"></a>

## FAvaLevelSequencerExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 116 · function

```
void FAvaLevelSequencerExtension::Deactivate()
```

AST · строки 116–143

```
119 Объявляет — UAssetEditorSubsystem* const AssetEditorSubsystem = GEditor ? GEditor->GetEditorSubsystem<UAssetEditorSubsystem>() : nullptr;
121 Если (AssetEditorSubsystem)
123   Вызывает RestoreTabContent()
126 Вызывает FAvaSequencerExtension::Deactivate()
128 Если (AssetEditorSubsystem)
130   Если (OnAssetEditorOpenedHandle.IsValid())
132     Вызывает AssetEditorSubsystem->OnAssetEditorOpened().Remove(OnAssetEditorOpenedHandle)
133     Вызывает OnAssetEditorOpenedHandle.Reset()
138   Если (UAvaSequence* ViewedSequence = Cast<UAvaSequence>(GetViewedSequence()))
140     Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(ViewedSequence)
```

<a id="sym-830562"></a>

## FAvaLevelSequencerExtension::PostInvokeTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 145 · function

```
void FAvaLevelSequencerExtension::PostInvokeTabs()
```

AST · строки 145–150

```
147 Вызывает FAvaSequencerExtension::PostInvokeTabs()
148 Вызывает OpenSequencerWithViewedSequence()
149 Вызывает ApplyTabContent()
```

<a id="sym-830563"></a>

## FAvaLevelSequencerExtension::GetExternalSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 152 · function

```
TSharedPtr<ISequencer> FAvaLevelSequencerExtension::GetExternalSequencer() const
```

AST · строки 152–159

```
154 Если (ILevelSequenceEditorToolkit* Toolkit = OpenSequencerWithViewedSequence())
156   Возвращает Toolkit->GetSequencer()
158 Возвращает nullptr
```

<a id="sym-830564"></a>

## FAvaLevelSequencerExtension::OnViewedSequenceChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 161 · function

```
void FAvaLevelSequencerExtension::OnViewedSequenceChanged(UAvaSequence * InOldSequence,UAvaSequence * InNewSequence)
```

AST · строки 161–179

```
163 Объявляет — IAvaSequenceProvider* SequenceProvider = GetSequenceProvider();
164 Если (!SequenceProvider || !InNewSequence)
166   Завершает вызов без значения
169 Объявляет — UObject* const Outer = SequenceProvider->ToUObject();
171 Объявляет — bool bIsOldOwnedByProvider = InOldSequence && InOldSequence->GetOuter() == Outer;
172 Объявляет — bool bIsNewOwnedByProvider = InNewSequence->GetOuter() == Outer;
175 Если (!bIsOldOwnedByProvider || !bIsNewOwnedByProvider)
177   Вызывает OpenSequencerWithViewedSequence()
```

<a id="sym-830565"></a>

## FAvaLevelSequencerExtension::GetViewedSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 181 · function

```
ULevelSequence * FAvaLevelSequencerExtension::GetViewedSequence() const
```

AST с фрагментами · строки 181–219

```
183 Если (!AvaSequencer.IsValid())
185   Возвращает ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence()
188 Объявляет — ULevelSequence* OutSequence = nullptr;
190 Операция — ON_SCOPE_EXIT { static bool bReentrant = false
193 Если (!bReentrant && AvaSequencer.IsValid())
195   Объявляет — TGuardValue<bool> ReentrantGuard(bReentrant, true);
196   Вызывает AvaSequencer->SetViewedSequence(Cast<UAvaSequence>(OutSequence))
```

<a id="sym-830566"></a>

## FAvaLevelSequencerExtension::OpenSequencerWithViewedSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 221 · function

```
ILevelSequenceEditorToolkit * FAvaLevelSequencerExtension::OpenSequencerWithViewedSequence() const
```

AST · строки 221–228

```
223 Если (ULevelSequence* Sequence = GetViewedSequence())
225   Возвращает UE::AvaEditor::Private::OpenSequenceEditor(Sequence)
227 Возвращает nullptr
```

<a id="sym-830567"></a>

## FAvaLevelSequencerExtension::OnAssetEditorOpened

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 230 · function

```
void FAvaLevelSequencerExtension::OnAssetEditorOpened(UObject * InObject)
```

AST · строки 230–240

```
232 Если (ULevelSequence* LevelSequence = Cast<ULevelSequence>(InObject))
234   Если (AvaSequencer.IsValid())
236     Вызывает AvaSequencer->SetViewedSequence(Cast<UAvaSequence>(LevelSequence))
238   Вызывает ApplyTabContent()
```

<a id="sym-830568"></a>

## FAvaLevelSequencerExtension::ApplyTabContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 242 · function

```
void FAvaLevelSequencerExtension::ApplyTabContent()
```

AST · строки 242–262

```
244 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
245 Если (!Editor.IsValid())
247   Завершает вызов без значения
250 Объявляет — TSharedPtr<FTabManager> TabManager = Editor->GetTabManager();
251 Если (!TabManager.IsValid())
253   Завершает вызов без значения
256 Объявляет — TSharedPtr<SDockTab> SequencerTab = TabManager->TryInvokeTab(LevelEditorTabIds::Sequencer);
257 Если (SequencerTab.IsValid())
259   Записывает в SequencerTabWeak значение SequencerTab
260   Вызывает SequencerTab->SetContent(FAvaSequencerTabSpawner(Editor.ToSharedRef(), GetSequencerTabId()).CreateTabBody())
```

<a id="sym-830569"></a>

## FAvaLevelSequencerExtension::RestoreTabContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 264 · function

```
void FAvaLevelSequencerExtension::RestoreTabContent()
```

AST · строки 264–281

```
266 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
267 Если (!Sequencer.IsValid())
269   Завершает вызов без значения
272 Объявляет — TSharedPtr<SDockTab> SequencerTab = SequencerTabWeak.Pin();
273 Если (!SequencerTab.IsValid())
275   Завершает вызов без значения
278 Вызывает SequencerTab->SetContent(Sequencer->GetSequencerWidget())
279 Вызывает SequencerTabWeak.Reset()
280 Вызывает SequencerTabContentWeak.Reset()
```

<a id="sym-830570"></a>

## FAvaLevelSequencerExtension::AddCinematicsToolbarExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 283 · function

```
void FAvaLevelSequencerExtension::AddCinematicsToolbarExtension()
```

AST · строки 283–326

```
285 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
286 Если (!ToolMenus)
288   Завершает вызов без значения
291 Объявляет — UToolMenu* const ToolMenu = ToolMenus->ExtendMenu(UE::AvaEditor::Private::CinematicToolbarName);
292 Если (!ToolMenu)
294   Завершает вызов без значения
297 Объявляет — FToolMenuSection& AvaSequenceSection = ToolMenu->AddSection(UE::AvaEditor::Private::AvaSequenceSectionName , LOCTEXT("AvaSequenceSectionLabel", "Edit Motion Design Sequence") , FToolMenuInsert(UE::AvaEditor::Private::CinematicExtensionName, EToolMenuInsertType::Before));
301 Вызывает AvaSequenceSection.AddDynamicEntry("AvaSequenceEntry", FNewToolMenuSectionDelegate::CreateSPLambda(this, [this](FToolMenuSection& InSection) { if (!IsEditorActive()) { return; } ULevelEditorMenuContext* const Context = InSection.Context.FindContext<ULevelEditorMenuContext>(); if (!Context) { return; } UAvaSceneSubsystem* SceneSubsystem = FAvaWorldSubsystemUtils::GetWorldSubsystem<UAvaSceneSubsystem>(Context->GetLevelEditor().Pin().Get()); if (!SceneSubsystem) { return; } if (IAvaSceneInterface* SceneInterface = SceneSubsystem->GetSceneInterface()) { AddSequenceEntries(InSection, SceneInterface->GetSequenceProvider()); } }))
```

<a id="sym-830571"></a>

## FAvaLevelSequencerExtension::AddCinematicsToolbarExtension::__anonb5b0c0eb0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 303 · function

```
FAvaLevelSequencerExtension::AddCinematicsToolbarExtension::__anonb5b0c0eb0102(FToolMenuSection& InSection)
```

Лямбда AST · строки 303–325

```
302 Захват лямбды — [this]
304 Если (!IsEditorActive())
306   Завершает вызов без значения
309 Объявляет — ULevelEditorMenuContext* const Context = InSection.Context.FindContext<ULevelEditorMenuContext>();
310 Если (!Context)
312   Завершает вызов без значения
315 Объявляет — UAvaSceneSubsystem* SceneSubsystem = FAvaWorldSubsystemUtils::GetWorldSubsystem<UAvaSceneSubsystem>(Context->GetLevelEditor().Pin().Get());
316 Если (!SceneSubsystem)
318   Завершает вызов без значения
321 Если (IAvaSceneInterface* SceneInterface = SceneSubsystem->GetSceneInterface())
323   Вызывает AddSequenceEntries(InSection, SceneInterface->GetSequenceProvider())
```

<a id="sym-830572"></a>

## FAvaLevelSequencerExtension::RemoveCinematicsToolbarExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 328 · function

```
void FAvaLevelSequencerExtension::RemoveCinematicsToolbarExtension()
```

AST · строки 328–348

```
330 Если (!UObjectInitialized())
332   Завершает вызов без значения
335 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
336 Если (!ToolMenus)
338   Завершает вызов без значения
341 Объявляет — UToolMenu* ToolMenu = ToolMenus->FindMenu(UE::AvaEditor::Private::CinematicToolbarName);
342 Если (!ToolMenu)
344   Завершает вызов без значения
347 Вызывает ToolMenu->RemoveSection(UE::AvaEditor::Private::AvaSequenceSectionName)
```

<a id="sym-830573"></a>

## FAvaLevelSequencerExtension::AddSequenceEntries

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 350 · function

```
void FAvaLevelSequencerExtension::AddSequenceEntries(FToolMenuSection & InSection,IAvaSequenceProvider * InSequenceProvider)
```

AST · строки 350–381

```
352 Если (!InSequenceProvider)
354   Завершает вызов без значения
357 Объявляет — auto OpenSequenceEditor = [](TWeakObjectPtr<UAvaSequence> InSequence) { if (UAvaSequence* Sequence = InSequence.Get()) { UE::AvaEditor::Private::OpenSequenceEditor(InSequence.Get()); } };
365 Объявляет — const FSlateIcon ClassIcon = FSlateIconFinder::FindIconForClass(UAvaSequence::StaticClass());
366 Перебор — for (UAvaSequence* Sequence : InSequenceProvider->GetSequences())
368   Объявляет — TWeakObjectPtr<UAvaSequence> SequenceWeak = Sequence;
369   Если (!SequenceWeak.IsValid())
371     Переходит к следующей итерации — continue;
374   Вызывает InSection.AddMenuEntry(Sequence->GetFName() , Sequence->GetDisplayName() , TAttribute<FText>() , ClassIcon , FExecuteAction::CreateLambda(OpenSequenceEditor, SequenceWeak) , EUserInterfaceActionType::Button)
```

<a id="sym-830574"></a>

## FAvaLevelSequencerExtension::AddSequenceEntries::__anonb5b0c0eb0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.cpp, строка 358 · function

```
FAvaLevelSequencerExtension::AddSequenceEntries::__anonb5b0c0eb0202(TWeakObjectPtr<UAvaSequence> InSequence)
```

Лямбда AST · строки 358–363

```
357 Захват лямбды — []
359 Если (UAvaSequence* Sequence = InSequence.Get())
361   Вызывает UE::AvaEditor::Private::OpenSequenceEditor(InSequence.Get())
```

<a id="sym-830575"></a>

## FAvaLevelSequencerExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 20 · prototype

```
FAvaLevelSequencerExtension::UE_AVA_INHERITS(FAvaLevelSequencerExtension,FAvaSequencerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830576"></a>

## FAvaLevelSequencerExtension::FAvaLevelSequencerExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 22 · prototype

```
FAvaLevelSequencerExtension::FAvaLevelSequencerExtension()
```

[Разбор связанной реализации](symbols-0831.md#sym-830554)

<a id="sym-830577"></a>

## FAvaLevelSequencerExtension::MakeSequencerArgs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 27 · prototype

```
FAvaSequencerArgs FAvaLevelSequencerExtension::MakeSequencerArgs() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830556)

Комментарий исходника

```
~ Begin FAvaSequencerExtension
```

<a id="sym-830578"></a>

## FAvaLevelSequencerExtension::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 31 · prototype

```
void FAvaLevelSequencerExtension::Construct(const TSharedRef<IAvaEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0831.md#sym-830557)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-830579"></a>

## FAvaLevelSequencerExtension::ExtendLevelEditorLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 32 · prototype

```
void FAvaLevelSequencerExtension::ExtendLevelEditorLayout(FLayoutExtender & InExtender) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830558)

<a id="sym-830580"></a>

## FAvaLevelSequencerExtension::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 33 · prototype

```
void FAvaLevelSequencerExtension::RegisterTabSpawners(const TSharedRef<IAvaEditor> & InEditor) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830559)

<a id="sym-830581"></a>

## FAvaLevelSequencerExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 34 · prototype

```
void FAvaLevelSequencerExtension::Activate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830560)

<a id="sym-830582"></a>

## FAvaLevelSequencerExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 35 · prototype

```
void FAvaLevelSequencerExtension::Deactivate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830561)

<a id="sym-830583"></a>

## FAvaLevelSequencerExtension::PostInvokeTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 36 · prototype

```
void FAvaLevelSequencerExtension::PostInvokeTabs()
```

[Разбор связанной реализации](symbols-0831.md#sym-830562)

<a id="sym-830584"></a>

## FAvaLevelSequencerExtension::GetExternalSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 40 · prototype

```
TSharedPtr<ISequencer> FAvaLevelSequencerExtension::GetExternalSequencer() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830563)

Комментарий исходника

```
~ Begin IAvaSequencerProvider
```

<a id="sym-830585"></a>

## FAvaLevelSequencerExtension::OnViewedSequenceChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 41 · prototype

```
void FAvaLevelSequencerExtension::OnViewedSequenceChanged(UAvaSequence * InOldSequence,UAvaSequence * InNewSequence)
```

[Разбор связанной реализации](symbols-0831.md#sym-830564)

<a id="sym-830586"></a>

## FAvaLevelSequencerExtension::GetViewedSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 45 · prototype

```
ULevelSequence * FAvaLevelSequencerExtension::GetViewedSequence() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830565)

<a id="sym-830587"></a>

## FAvaLevelSequencerExtension::OpenSequencerWithViewedSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 47 · prototype

```
ILevelSequenceEditorToolkit * FAvaLevelSequencerExtension::OpenSequencerWithViewedSequence() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830566)

<a id="sym-830588"></a>

## FAvaLevelSequencerExtension::OnAssetEditorOpened

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 49 · prototype

```
void FAvaLevelSequencerExtension::OnAssetEditorOpened(UObject * InObject)
```

[Разбор связанной реализации](symbols-0831.md#sym-830567)

<a id="sym-830589"></a>

## FAvaLevelSequencerExtension::ApplyTabContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 51 · prototype

```
void FAvaLevelSequencerExtension::ApplyTabContent()
```

[Разбор связанной реализации](symbols-0831.md#sym-830568)

<a id="sym-830590"></a>

## FAvaLevelSequencerExtension::RestoreTabContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 53 · prototype

```
void FAvaLevelSequencerExtension::RestoreTabContent()
```

[Разбор связанной реализации](symbols-0831.md#sym-830569)

<a id="sym-830591"></a>

## FAvaLevelSequencerExtension::AddCinematicsToolbarExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 55 · prototype

```
void FAvaLevelSequencerExtension::AddCinematicsToolbarExtension()
```

[Разбор связанной реализации](symbols-0831.md#sym-830570)

<a id="sym-830592"></a>

## FAvaLevelSequencerExtension::RemoveCinematicsToolbarExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 57 · prototype

```
void FAvaLevelSequencerExtension::RemoveCinematicsToolbarExtension()
```

[Разбор связанной реализации](symbols-0831.md#sym-830572)

<a id="sym-830593"></a>

## FAvaLevelSequencerExtension::AddSequenceEntries

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaLevelSequencerExtension.h, строка 59 · prototype

```
void FAvaLevelSequencerExtension::AddSequenceEntries(FToolMenuSection & InSection,IAvaSequenceProvider * InSequenceProvider)
```

[Разбор связанной реализации](symbols-0831.md#sym-830573)

<a id="sym-830594"></a>

## FAvaSequencerExtension::FAvaSequencerExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 26 · function

```
FAvaSequencerExtension::FAvaSequencerExtension()
```

AST · строки 26–30

```
27 Инициализирует — : SequencerTabId(FAvaSequencerTabSpawner::GetTabID()) , bSupportsDrawerWidget(true)
29 Пустое тело функции.
```

<a id="sym-830595"></a>

## FAvaSequencerExtension::FAvaSequencerExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 32 · function

```
FAvaSequencerExtension::FAvaSequencerExtension(FName InSequencerTabId,bool bInSupportsDrawerWidget)
```

AST · строки 32–36

```
33 Инициализирует — : SequencerTabId(InSequencerTabId) , bSupportsDrawerWidget(bInSupportsDrawerWidget)
35 Пустое тело функции.
```

<a id="sym-830596"></a>

## FAvaSequencerExtension::GetSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 38 · function

```
TSharedPtr<ISequencer> FAvaSequencerExtension::GetSequencer() const
```

AST · строки 38–41

```
40 Возвращает AvaSequencer.IsValid() ? AvaSequencer->GetSequencerPtr() : TSharedPtr<ISequencer>()
```

<a id="sym-830597"></a>

## FAvaSequencerExtension::OnObjectRenamed

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 43 · function

```
void FAvaSequencerExtension::OnObjectRenamed(UObject * InRenamedObject,const FText & InDisplayNameText)
```

AST · строки 43–58

```
45 Если (!InRenamedObject || !AvaSequencer.IsValid())
47   Завершает вызов без значения
50 Если (const TSharedPtr<ISequencer> Sequencer = AvaSequencer->GetSequencerPtr())
52   Объявляет — const FGuid ObjectGuid = Sequencer->FindObjectId(*InRenamedObject, Sequencer->GetFocusedTemplateID());
53   Если (ObjectGuid.IsValid())
55     Вызывает Sequencer->SetDisplayName(ObjectGuid, InDisplayNameText)
```

<a id="sym-830598"></a>

## FAvaSequencerExtension::MakeSequencerArgs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 60 · function

```
FAvaSequencerArgs FAvaSequencerExtension::MakeSequencerArgs() const
```

Возвращает результат FAvaSequencerArgs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FAvaSequencerArgs()
```

<a id="sym-830599"></a>

## FAvaSequencerExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 65 · function

```
void FAvaSequencerExtension::Activate()
```

AST · строки 65–83

```
67 Если (UWorld* const World = GetWorld())
69   Если (UAvaSequencerSubsystem* SequencerSubsystem = World->GetSubsystem<UAvaSequencerSubsystem>())
71     Записывает в AvaSequencer значение SequencerSubsystem->GetOrCreateSequencer(*this, MakeSequencerArgs())
72     Вызывает ConditionallyCreateDefaultSequences()
73     Вызывает ValidateDirectorBlueprints()
75   Иначе
77     Вызывает UE_LOGF(AvaLog, Warning, "Missing sequencer world subsystem on extension activation.")
80   Вызывает RegisterSequenceDrawerWidget()
81   Вызывает BindDelegates()
```

<a id="sym-830600"></a>

## FAvaSequencerExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 85 · function

```
void FAvaSequencerExtension::Deactivate()
```

AST · строки 85–93

```
87 Вызывает UnbindDelegates()
88 Вызывает UnregisterSequenceDrawerWidget()
92 Вызывает AvaSequencer.Reset()
```

<a id="sym-830601"></a>

## FAvaSequencerExtension::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 95 · function

```
void FAvaSequencerExtension::Cleanup()
```

AST · строки 95–111

```
97 Объявляет — const IAvaSequenceProvider* SequenceProvider = GetSequenceProvider();
98 Если (!SequenceProvider)
100   Завершает вызов без значения
104 Перебор — for (UAvaSequence* Sequence : SequenceProvider->GetSequences())
106   Если (Sequence)
108     Вызывает Sequence->Cleanup()
```

<a id="sym-830602"></a>

## FAvaSequencerExtension::OnSceneObjectCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 113 · function

```
void FAvaSequencerExtension::OnSceneObjectCreated(UObject * InSceneObject)
```

Выполняет присваивание bCreateDefaultSequences из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в bCreateDefaultSequences значение true
```

<a id="sym-830603"></a>

## FAvaSequencerExtension::OnSceneObjectChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 118 · function

```
void FAvaSequencerExtension::OnSceneObjectChanged(UObject * InOldSceneObject,UObject * InNewSceneObject)
```

AST · строки 118–133

```
120 Если (IAvaSequenceProvider* SequenceProvider = Cast<IAvaSequenceProvider>(InNewSceneObject))
122   Вызывает SequenceProvider->RebuildSequenceTree()
124   Объявляет — const TArray<TObjectPtr<UAvaSequence>>& Sequences = SequenceProvider->GetSequences();
127   Если (!Sequences.IsEmpty() && AvaSequencer.IsValid())
129     Вызывает AvaSequencer->SetViewedSequence(Sequences[0])
130     Вызывает AvaSequencer->NotifyOnSequenceTreeChanged()
```

<a id="sym-830604"></a>

## FAvaSequencerExtension::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 135 · function

```
void FAvaSequencerExtension::RegisterTabSpawners(const TSharedRef<IAvaEditor> & InEditor) const
```

AST · строки 135–138

```
137 Вызывает InEditor->AddTabSpawner<FAvaSequencerTabSpawner>(InEditor, GetSequencerTabId())
```

<a id="sym-830605"></a>

## FAvaSequencerExtension::ExtendLevelEditorLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 140 · function

```
void FAvaSequencerExtension::ExtendLevelEditorLayout(FLayoutExtender & InExtender) const
```

AST · строки 140–145

```
142 Вызывает InExtender.ExtendLayout(LevelEditorTabIds::Sequencer , ELayoutExtensionPosition::Before , FTabManager::FTab(GetSequencerTabId(), ETabState::OpenedTab))
```

<a id="sym-830606"></a>

## FAvaSequencerExtension::NotifyOnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 147 · function

```
void FAvaSequencerExtension::NotifyOnSelectionChanged(const FAvaEditorSelection & InSelection)
```

AST · строки 147–153

```
149 Если (AvaSequencer.IsValid())
151   Вызывает AvaSequencer->OnEditorSelectionChanged(InSelection)
```

<a id="sym-830607"></a>

## FAvaSequencerExtension::OnCopyActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 155 · function

```
void FAvaSequencerExtension::OnCopyActors(FString & OutExtensionData,TConstArrayView<AActor * > InActorsToCopy)
```

AST · строки 155–161

```
157 Если (AvaSequencer.IsValid())
159   Вызывает AvaSequencer->OnActorsCopied(OutExtensionData, InActorsToCopy)
```

<a id="sym-830608"></a>

## FAvaSequencerExtension::OnPasteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 163 · function

```
void FAvaSequencerExtension::OnPasteActors(FStringView InPastedData,TConstArrayView<FAvaEditorPastedActor> InPastedActors)
```

AST · строки 163–171

```
165 Если (AvaSequencer.IsValid())
167   Объявляет — constexpr bool bIncludeDuplicatedActors = true;
168   Объявляет — TMap<FName, AActor*> PastedActors = FAvaEditorPastedActor::BuildPastedActorMap(InPastedActors, bIncludeDuplicatedActors);
169   Вызывает AvaSequencer->OnActorsPasted(InPastedData, PastedActors)
```

<a id="sym-830609"></a>

## FAvaSequencerExtension::GetSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 173 · function

```
IAvaSequenceProvider * FAvaSequencerExtension::GetSequenceProvider() const
```

AST · строки 173–176

```
175 Возвращает GetSceneObject<IAvaSequenceProvider>()
```

<a id="sym-830610"></a>

## FAvaSequencerExtension::GetSequencerModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 178 · function

```
FEditorModeTools * FAvaSequencerExtension::GetSequencerModeTools() const
```

Возвращает результат GetEditorModeTools без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает GetEditorModeTools()
```

<a id="sym-830611"></a>

## FAvaSequencerExtension::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 183 · function

```
IAvaSequencePlaybackObject * FAvaSequencerExtension::GetPlaybackObject() const
```

AST · строки 183–190

```
185 Если (IAvaSceneInterface* const Scene = GetSceneObject<IAvaSceneInterface>())
187   Возвращает Scene->GetPlaybackObject()
189 Возвращает nullptr
```

<a id="sym-830612"></a>

## FAvaSequencerExtension::GetSequencerToolkitHost

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 192 · function

```
TSharedPtr<IToolkitHost> FAvaSequencerExtension::GetSequencerToolkitHost() const
```

Возвращает результат GetToolkitHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает GetToolkitHost()
```

<a id="sym-830613"></a>

## FAvaSequencerExtension::GetPlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 197 · function

```
UObject * FAvaSequencerExtension::GetPlaybackContext() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает GetWorld()
```

<a id="sym-830614"></a>

## FAvaSequencerExtension::CanEditOrPlaySequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 202 · function

```
bool FAvaSequencerExtension::CanEditOrPlaySequences() const
```

AST · строки 202–206

```
204 Объявляет — const bool bPlayInEditorActive = GEditor && GEditor->PlayWorld != nullptr;
205 Возвращает !bPlayInEditorActive
```

<a id="sym-830615"></a>

## FAvaSequencerExtension::ExportSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 208 · function

```
void FAvaSequencerExtension::ExportSequences(TConstArrayView<UAvaSequence * > InSequencesToExport)
```

AST · строки 208–226

```
210 Объявляет — IAssetTools& AssetTools = IAssetTools::Get();
212 Перебор — for (UAvaSequence* const SourceSequence : InSequencesToExport)
214   Если (!SourceSequence)
216     Переходит к следующей итерации — continue;
219   Если (UPackage* const SourcePackage = SourceSequence->GetPackage())
221     Вызывает AssetTools.DuplicateAsset(SourceSequence->GetName() + TEXT("_Exported") , FPackageName::GetLongPackagePath(SourcePackage->GetName()) , SourceSequence)
```

<a id="sym-830616"></a>

## FAvaSequencerExtension::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 228 · function

```
void FAvaSequencerExtension::BindDelegates()
```

AST · строки 228–237

```
230 Объявляет — IAvaSequenceProvider* const SequenceProvider = GetSequenceProvider();
231 Если (!SequenceProvider || !AvaSequencer.IsValid())
233   Завершает вызов без значения
235 Вызывает UnbindDelegates()
236 Вызывает SequenceProvider->GetOnSequenceTreeRebuilt().AddSP(AvaSequencer.ToSharedRef(), &IAvaSequencer::NotifyOnSequenceTreeChanged)
```

<a id="sym-830617"></a>

## FAvaSequencerExtension::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 239 · function

```
void FAvaSequencerExtension::UnbindDelegates()
```

AST · строки 239–247

```
241 Объявляет — IAvaSequenceProvider* const SequenceProvider = GetSequenceProvider();
242 Если (!SequenceProvider || !AvaSequencer.IsValid())
244   Завершает вызов без значения
246 Вызывает SequenceProvider->GetOnSequenceTreeRebuilt().RemoveAll(AvaSequencer.Get())
```

<a id="sym-830618"></a>

## FAvaSequencerExtension::GetSequenceDrawerWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 249 · function

```
TSharedRef<SWidget> FAvaSequencerExtension::GetSequenceDrawerWidget()
```

AST · строки 249–268

```
251 Если (!ensureAlways(bSupportsDrawerWidget))
253   Возвращает SNullWidget::NullWidget
256 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
257 Если (!Editor.IsValid())
259   Возвращает SNullWidget::NullWidget
262 Если (!SequencerDrawerWidget.IsValid())
264   Записывает в SequencerDrawerWidget значение FAvaSequencerTabSpawner(Editor.ToSharedRef(), GetSequencerTabId(), true).CreateTabBody()
267 Возвращает SequencerDrawerWidget.ToSharedRef()
```

<a id="sym-830619"></a>

## FAvaSequencerExtension::RegisterSequenceDrawerWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 270 · function

```
void FAvaSequencerExtension::RegisterSequenceDrawerWidget()
```

AST · строки 270–290

```
272 Если (!bSupportsDrawerWidget)
274   Завершает вызов без значения
277 Объявляет — TSharedPtr<IToolkitHost> ToolkitHost = GetToolkitHost();
278 Если (!ToolkitHost.IsValid())
280   Завершает вызов без значения
283 Объявляет — FWidgetDrawerConfig DrawerConfig(GetSequencerTabId());
284 Вызывает DrawerConfig.GetDrawerContentDelegate.BindSP(this, &FAvaSequencerExtension::GetSequenceDrawerWidget)
285 Записывает в DrawerConfig.ButtonText значение LOCTEXT("SequencerStatusBarButtonText", "Sequencer")
286 Записывает в DrawerConfig.ToolTipText значение LOCTEXT("SequencerStatusBarTooltip", "Opens the Sequencer Drawer Widget")
287 Записывает в DrawerConfig.Icon значение FAppStyle::Get().GetBrush("UMGEditor.AnimTabIcon")
289 Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->RegisterDrawer(ToolkitHost->GetStatusBarName(), MoveTemp(DrawerConfig), 1)
```

<a id="sym-830620"></a>

## FAvaSequencerExtension::UnregisterSequenceDrawerWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 292 · function

```
void FAvaSequencerExtension::UnregisterSequenceDrawerWidget()
```

AST · строки 292–315

```
294 Если (!bSupportsDrawerWidget)
296   Вызывает ensureAlways(!SequencerDrawerWidget.IsValid())
297   Завершает вызов без значения
300 Вызывает SequencerDrawerWidget.Reset()
302 Объявляет — TSharedPtr<IToolkitHost> ToolkitHost = GetToolkitHost();
303 Если (!ToolkitHost.IsValid())
305   Завершает вызов без значения
308 Если (GEditor)
310   Если (UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>())
312     Вызывает StatusBarSubsystem->UnregisterDrawer(ToolkitHost->GetStatusBarName(), GetSequencerTabId())
```

<a id="sym-830621"></a>

## FAvaSequencerExtension::ConditionallyCreateDefaultSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 317 · function

```
void FAvaSequencerExtension::ConditionallyCreateDefaultSequences()
```

AST · строки 317–339

```
319 Если (!bCreateDefaultSequences || !AvaSequencer.IsValid())
321   Завершает вызов без значения
324 Объявляет — const UAvaSequencerSettings* const SequencerSettings = GetDefault<UAvaSequencerSettings>();
325 Если (!SequencerSettings)
327   Завершает вызов без значения
331 Объявляет — const UAvaTransitionEditorSettings* TransitionEditorSettings = GetDefault<UAvaTransitionEditorSettings>();
332 Если (TransitionEditorSettings && TransitionEditorSettings->ShouldCreateTransitionLogicDefaultScene())
334   Объявляет — const TArray<const FAvaSequencePreset*> SequencePresets = SequencerSettings->GatherPresetsFromGroup(UAvaSequencerSettings::TransitionLogicStarterGroup);
335   Вызывает AvaSequencer->AddSequenceFromPresets(SequencePresets)
338 Записывает в bCreateDefaultSequences значение false
```

<a id="sym-830622"></a>

## FAvaSequencerExtension::ValidateDirectorBlueprints

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.cpp, строка 341 · function

```
void FAvaSequencerExtension::ValidateDirectorBlueprints()
```

AST · строки 341–361

```
343 Объявляет — IAvaSequenceProvider* SequenceProvider = GetSequenceProvider();
344 Если (!SequenceProvider)
346   Завершает вызов без значения
349 Перебор — for (UAvaSequence* Sequence : SequenceProvider->GetSequences())
351   Объявляет — UBlueprint* Blueprint = Sequence ? Sequence->GetDirectorBlueprint() : nullptr;
353   Если (Blueprint && Blueprint->GetOuter() != Sequence)
355     Если (Blueprint->Rename(nullptr, Sequence, REN_Test))
357       Вызывает Blueprint->Rename(nullptr, Sequence)
```

<a id="sym-830623"></a>

## UE_AVA_TYPE_EXTERNAL

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 16 · prototype

```
UE_AVA_TYPE_EXTERNAL(IAvaSequencerProvider)
```

[Одноимённые определения макроса](macros.md#macro-1901)

<a id="sym-830624"></a>

## FAvaSequencerExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 21 · prototype

```
FAvaSequencerExtension::UE_AVA_INHERITS(FAvaSequencerExtension,FAvaEditorExtension,IAvaSequencerProvider)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830625"></a>

## FAvaSequencerExtension::FAvaSequencerExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 23 · prototype

```
FAvaSequencerExtension::FAvaSequencerExtension()
```

[Разбор связанной реализации](symbols-0831.md#sym-830594)

<a id="sym-830626"></a>

## FAvaSequencerExtension::FAvaSequencerExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 25 · prototype

```
FAvaSequencerExtension::FAvaSequencerExtension(FName InSequencerTabId,bool bInSupportsDrawerWidget)
```

[Разбор связанной реализации](symbols-0831.md#sym-830595)

<a id="sym-830627"></a>

## FAvaSequencerExtension::GetSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 27 · prototype

```
TSharedPtr<ISequencer> FAvaSequencerExtension::GetSequencer() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830596)

<a id="sym-830628"></a>

## FAvaSequencerExtension::OnObjectRenamed

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 29 · prototype

```
void FAvaSequencerExtension::OnObjectRenamed(UObject * InRenamedObject,const FText & InDisplayNameText)
```

[Разбор связанной реализации](symbols-0831.md#sym-830597)

<a id="sym-830629"></a>

## FAvaSequencerExtension::GetSequencerTabId

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 31 · function

```
FName FAvaSequencerExtension::GetSequencerTabId() const
```

AST · строки 31–31

```
31 Возвращает SequencerTabId
```

<a id="sym-830630"></a>

## FAvaSequencerExtension::MakeSequencerArgs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 33 · prototype

```
FAvaSequencerArgs FAvaSequencerExtension::MakeSequencerArgs() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830598)

<a id="sym-830631"></a>

## FAvaSequencerExtension::GetAvaSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 36 · function

```
TSharedPtr<IAvaSequencer> FAvaSequencerExtension::GetAvaSequencer() const
```

AST · строки 36–36

```
36 Возвращает AvaSequencer
```

<a id="sym-830632"></a>

## FAvaSequencerExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 37 · prototype

```
void FAvaSequencerExtension::Activate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830599)

<a id="sym-830633"></a>

## FAvaSequencerExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 38 · prototype

```
void FAvaSequencerExtension::Deactivate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830600)

<a id="sym-830634"></a>

## FAvaSequencerExtension::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 39 · prototype

```
void FAvaSequencerExtension::Cleanup()
```

[Разбор связанной реализации](symbols-0831.md#sym-830601)

<a id="sym-830635"></a>

## FAvaSequencerExtension::OnSceneObjectCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 40 · prototype

```
void FAvaSequencerExtension::OnSceneObjectCreated(UObject * InSceneObject)
```

[Разбор связанной реализации](symbols-0831.md#sym-830602)

<a id="sym-830636"></a>

## FAvaSequencerExtension::OnSceneObjectChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 41 · prototype

```
void FAvaSequencerExtension::OnSceneObjectChanged(UObject * InOldSceneObject,UObject * InNewSceneObject)
```

[Разбор связанной реализации](symbols-0831.md#sym-830603)

<a id="sym-830637"></a>

## FAvaSequencerExtension::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 42 · prototype

```
void FAvaSequencerExtension::RegisterTabSpawners(const TSharedRef<IAvaEditor> & InEditor) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830604)

<a id="sym-830638"></a>

## FAvaSequencerExtension::ExtendLevelEditorLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 43 · prototype

```
void FAvaSequencerExtension::ExtendLevelEditorLayout(FLayoutExtender & InExtender) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830605)

<a id="sym-830639"></a>

## FAvaSequencerExtension::NotifyOnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 44 · prototype

```
void FAvaSequencerExtension::NotifyOnSelectionChanged(const FAvaEditorSelection & InSelection)
```

[Разбор связанной реализации](symbols-0831.md#sym-830606)

<a id="sym-830640"></a>

## FAvaSequencerExtension::OnCopyActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 45 · prototype

```
void FAvaSequencerExtension::OnCopyActors(FString & OutExtensionData,TConstArrayView<AActor * > InActorsToCopy)
```

[Разбор связанной реализации](symbols-0831.md#sym-830607)

<a id="sym-830641"></a>

## FAvaSequencerExtension::OnPasteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 46 · prototype

```
void FAvaSequencerExtension::OnPasteActors(FStringView InPastedData,TConstArrayView<FAvaEditorPastedActor> InPastedActors)
```

[Разбор связанной реализации](symbols-0831.md#sym-830608)

<a id="sym-830642"></a>

## FAvaSequencerExtension::GetSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 50 · prototype

```
IAvaSequenceProvider * FAvaSequencerExtension::GetSequenceProvider() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830609)

Комментарий исходника

```
~ Begin IAvaSequencerProvider
```

<a id="sym-830643"></a>

## FAvaSequencerExtension::GetSequencerModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 51 · prototype

```
FEditorModeTools * FAvaSequencerExtension::GetSequencerModeTools() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830610)

<a id="sym-830644"></a>

## FAvaSequencerExtension::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 52 · prototype

```
IAvaSequencePlaybackObject * FAvaSequencerExtension::GetPlaybackObject() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830611)

<a id="sym-830645"></a>

## FAvaSequencerExtension::GetSequencerToolkitHost

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 53 · prototype

```
TSharedPtr<IToolkitHost> FAvaSequencerExtension::GetSequencerToolkitHost() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830612)

<a id="sym-830646"></a>

## FAvaSequencerExtension::GetPlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 54 · prototype

```
UObject * FAvaSequencerExtension::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830613)

<a id="sym-830647"></a>

## FAvaSequencerExtension::CanEditOrPlaySequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 55 · prototype

```
bool FAvaSequencerExtension::CanEditOrPlaySequences() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830614)

<a id="sym-830648"></a>

## FAvaSequencerExtension::ExportSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 56 · prototype

```
void FAvaSequencerExtension::ExportSequences(TConstArrayView<UAvaSequence * > InSequencesToExport)
```

[Разбор связанной реализации](symbols-0831.md#sym-830615)

<a id="sym-830649"></a>

## FAvaSequencerExtension::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 63 · prototype

```
void FAvaSequencerExtension::BindDelegates()
```

[Разбор связанной реализации](symbols-0831.md#sym-830616)

<a id="sym-830650"></a>

## FAvaSequencerExtension::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 65 · prototype

```
void FAvaSequencerExtension::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0831.md#sym-830617)

<a id="sym-830651"></a>

## FAvaSequencerExtension::GetSequenceDrawerWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 67 · prototype

```
TSharedRef<SWidget> FAvaSequencerExtension::GetSequenceDrawerWidget()
```

[Разбор связанной реализации](symbols-0831.md#sym-830618)

<a id="sym-830652"></a>

## FAvaSequencerExtension::RegisterSequenceDrawerWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 69 · prototype

```
void FAvaSequencerExtension::RegisterSequenceDrawerWidget()
```

[Разбор связанной реализации](symbols-0831.md#sym-830619)

<a id="sym-830653"></a>

## FAvaSequencerExtension::UnregisterSequenceDrawerWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 71 · prototype

```
void FAvaSequencerExtension::UnregisterSequenceDrawerWidget()
```

[Разбор связанной реализации](symbols-0831.md#sym-830620)

<a id="sym-830654"></a>

## FAvaSequencerExtension::ConditionallyCreateDefaultSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 74 · prototype

```
void FAvaSequencerExtension::ConditionallyCreateDefaultSequences()
```

[Разбор связанной реализации](symbols-0831.md#sym-830621)

Комментарий исходника

```
Creates the default sequences gotten from the default preset group to use
```

<a id="sym-830655"></a>

## FAvaSequencerExtension::ValidateDirectorBlueprints

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerExtension.h, строка 77 · prototype

```
void FAvaSequencerExtension::ValidateDirectorBlueprints()
```

[Разбор связанной реализации](symbols-0831.md#sym-830622)

Комментарий исходника

```
Temporary fix ensuring that any Director Blueprint that got renamed to the incorrect outer gets fixed to the correct outer
```

<a id="sym-830656"></a>

## FAvaSequencerTabSpawner::GetTabID

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerTabSpawner.cpp, строка 17 · function

```
FName FAvaSequencerTabSpawner::GetTabID()
```

Возвращает результат TEXT с аргументами "AvalancheAnimation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TEXT("AvalancheAnimation")
```

<a id="sym-830657"></a>

## FAvaSequencerTabSpawner::FAvaSequencerTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerTabSpawner.cpp, строка 22 · function

```
FAvaSequencerTabSpawner::FAvaSequencerTabSpawner(const TSharedRef<IAvaEditor> & InEditor,FName InTabId,bool bInIsDrawerTab)
```

AST · строки 22–29

```
23 Инициализирует — : FAvaTabSpawner(InEditor, InTabId) , bIsDrawerTab(bInIsDrawerTab)
26 Записывает в TabLabel значение LOCTEXT("TabLabel", "Motion Design Animation")
27 Записывает в TabTooltipText значение LOCTEXT("TabTooltip", "Motion Design Animation")
28 Записывает в TabIcon значение FSlateIcon(FUMGStyle::GetStyleSetName(), "Animations.TabIcon")
```

<a id="sym-830658"></a>

## FAvaSequencerTabSpawner::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerTabSpawner.cpp, строка 31 · function

```
TSharedRef<SWidget> FAvaSequencerTabSpawner::CreateTabBody()
```

AST · строки 31–70

```
33 Объявляет — const TSharedPtr<IAvaEditor> Editor = EditorWeak.Pin();
34 Если (!ensure(Editor.IsValid()))
36   Возвращает GetNullWidget()
39 Объявляет — const TSharedPtr<FAvaSequencerExtension> SequencerExtension = Editor->FindExtension<FAvaSequencerExtension>();
40 Если (!ensure(SequencerExtension.IsValid()))
42   Возвращает GetNullWidget()
45 Объявляет — const TSharedPtr<IAvaSequencer> AvaSequencer = SequencerExtension->GetAvaSequencer();
46 Если (!ensure(AvaSequencer.IsValid()))
48   Возвращает GetNullWidget()
51 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(bIsDrawerTab ? 8.f : 2.f, 2.f)) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ AvaSequencer->CreateSequenceWidget() ] +SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(FMargin(1.f, 3.f)) [ CreateDrawerDockButton(Editor.ToSharedRef()) ] ]
```

<a id="sym-830659"></a>

## FAvaSequencerTabSpawner::CreateDrawerDockButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerTabSpawner.cpp, строка 72 · function

```
TSharedRef<SWidget> FAvaSequencerTabSpawner::CreateDrawerDockButton(TSharedRef<IAvaEditor> InEditor) const
```

AST · строки 72–103

```
74 Если (!bIsDrawerTab)
76   Возвращает SNullWidget::NullWidget
79 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("DockInLayoutTooltip", "Docks animation drawer in tab.")) .ContentPadding(FMargin(3.f, 1.f)) .OnClicked(InEditor, &IAvaEditor::DockInLayout, GetId()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Layout")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("DockInLayoutLabel", "Dock in Layout")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-830660"></a>

## FAvaSequencerTabSpawner::GetTabID

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerTabSpawner.h, строка 10 · prototype

```
FName FAvaSequencerTabSpawner::GetTabID()
```

[Разбор связанной реализации](symbols-0831.md#sym-830656)

<a id="sym-830661"></a>

## FAvaSequencerTabSpawner::FAvaSequencerTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerTabSpawner.h, строка 12 · prototype

```
FAvaSequencerTabSpawner::FAvaSequencerTabSpawner(const TSharedRef<IAvaEditor> & InEditor,FName InTabId,bool bInIsDrawerTab=false)
```

[Разбор связанной реализации](symbols-0831.md#sym-830657)

<a id="sym-830662"></a>

## FAvaSequencerTabSpawner::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerTabSpawner.h, строка 15 · prototype

```
TSharedRef<SWidget> FAvaSequencerTabSpawner::CreateTabBody()
```

[Разбор связанной реализации](symbols-0831.md#sym-830658)

Комментарий исходника

```
~ Begin IAvaTabSpawner
```

<a id="sym-830663"></a>

## FAvaSequencerTabSpawner::CreateDrawerDockButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Sequencer/AvaSequencerTabSpawner.h, строка 18 · prototype

```
TSharedRef<SWidget> FAvaSequencerTabSpawner::CreateDrawerDockButton(TSharedRef<IAvaEditor> InEditor) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830659)

<a id="sym-830664"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 33 · prototype

```
END_DEFINE_SPEC(AvalancheEditorAligmentPalettes)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-830665"></a>

## AvalancheEditorAligmentPalettes::Define

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 35 · function

```
void AvalancheEditorAligmentPalettes::Define()
```

AST · строки 35–401

```
37 Вызывает BeforeEach([this] { TestUtils.Init(); // Spawn actors Actors.Empty(); Actors.Append(TestUtils.SpawnTestDynamicMeshActors(ActorCount)); // Define Camera Camera = MakeShared<FAvaViewportWorldCoordinateConverterProviderPerspective>(CameraLocation, Rotation, ViewportSize, FieldOfView); })
49 Вызывает AfterEach([this] { TestUtils.Destroy(); })
54 Вызывает Describe("Horizontal Alignmetn", [this] { BeforeEach([this] { // Define Actor locations ActorLocations = TestUtils.GenerateRandomVectors(ActorCount); // Place Actors on the scene TestUtils.SetActorLocations(Actors, ActorLocations); // Store initial Actor locations InitialActorLocations = TestUtils.GetActorLocations(Actors); }); It("Left: Should align actors to leftmost Actor in array accrding to camera's position", [this] { // Find Leftmost Actor according to the Camera const int32 LeftmostActorIndex = TestUtils.GetLowestAxisActorForCamera(InitialActorLocations, CameraLocation, AxisY); // Apply alignment to the Array of actors FAvaScreenAlignmentUtils::AlignActorsHorizontal(Camera.ToSharedRef(), Actors, EAvaHorizontalAlignment::Left, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); // Test X and Z not changed for (int32 LocationIndex = 0; LocationIndex < Actors.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); } // Test Y Aligned correctly for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ActorIndex++) { if (ActorIndex == LeftmostActorIndex) { TestEqual("Leftmost Actor remained unchanged", NewActorLocations[ActorIndex].Y, InitialActorLocations[ActorIndex].Y); } else { TestEqual("Actor is aligned as expected", NewActorLocations[ActorIndex].Y, TestUtils.GetExpectedAxisValue(InitialActorLocations[LeftmostActorIndex], InitialActorLocations[ActorIndex], CameraLocation.X, AxisY), 0.001); } } }); It("Right: Should align actors to rightmost Actor in array according to camera's position", [this] { // Find Rightmost Actor according to the Camera const int32 RightmostActorIndex = TestUtils.GetHighestAxisActorForCamera(InitialActorLocations, CameraLocation, AxisY); // Apply alignment to the Array of actors FAvaScreenAlignmentUtils::AlignActorsHorizontal(Camera.ToSharedRef(), Actors, EAvaHorizontalAlignment::Right, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); // Test X and Z not changed for (int32 LocationIndex = 0; LocationIndex < Actors.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); } // Test Y Aligned correctly for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ActorIndex++) { if (ActorIndex == RightmostActorIndex) { TestEqual("Rightmost Actor remained unchanged", NewActorLocations[ActorIndex].Y, InitialActorLocations[ActorIndex].Y, 0.001); } else { TestEqual("Actor is aligned as expected", NewActorLocations[ActorIndex].Y, TestUtils.GetExpectedAxisValue(InitialActorLocations[RightmostActorIndex], InitialActorLocations[ActorIndex], CameraLocation.X, AxisY), 0.001); } } }); It("Center: Should align array of actors horizontally in the center according to camera's position", [this] { // Find anchor location for further expected actors alignment locations calculations const FVector CenterAnchorActor = TestUtils.GetCenterAnchorLocation(InitialActorLocations, CameraLocation, AxisY); // Apply alignment to the Array of actors FAvaScreenAlignmentUtils::AlignActorsHorizontal(Camera.ToSharedRef(), Actors, EAvaHorizontalAlignment::Center, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); // Test Y Aligned correctly and X, Z were not effected for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); TestEqual("Y axis aligned as expected", NewActorLocations[LocationIndex].Y, TestUtils.GetExpectedAxisValue(CenterAnchorActor, InitialActorLocations[LocationIndex], CameraLocation.X, AxisY), 0.001); } }); })
150 Вызывает Describe("Vertical Alignment", [this] { BeforeEach([this] { // Define Actor locations ActorLocations = TestUtils.GenerateRandomVectors(ActorCount); // Place Actors on the scene TestUtils.SetActorLocations(Actors, ActorLocations); // Store initial Actor locations; InitialActorLocations = TestUtils.GetActorLocations(Actors); }); It("Bottom: Should align actors to bottom most Actor in array according to camera's position", [this] { const int32 BottommostActorIndex = TestUtils.GetLowestAxisActorForCamera(InitialActorLocations, CameraLocation, AxisZ); FAvaScreenAlignmentUtils::AlignActorsVertical(Camera.ToSharedRef(), Actors, EAvaVerticalAlignment::Bottom, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); // Test X and Y not changed for (int32 LocationIndex = 0; LocationIndex < Actors.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); } // Test Z Aligned correctly for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ActorIndex++) { if (ActorIndex == BottommostActorIndex) { TestEqual("Bottommost Actor remained unchanged", NewActorLocations[ActorIndex].Z, InitialActorLocations[ActorIndex].Z); } else { TestEqual("Actor is aligned as expected", NewActorLocations[ActorIndex].Z, TestUtils.GetExpectedAxisValue(InitialActorLocations[BottommostActorIndex], InitialActorLocations[ActorIndex], CameraLocation.X, AxisZ), 0.001); } } }); It("Top: Should align actors to top most Actor in array according to camera's position", [this] { // Find Topmost Actor according to the Camera const int32 TopmostActorIndex = TestUtils.GetHighestAxisActorForCamera(InitialActorLocations, CameraLocation, AxisZ); FAvaScreenAlignmentUtils::AlignActorsVertical(Camera.ToSharedRef(), Actors, EAvaVerticalAlignment::Top, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); // Test X and Y not changed for (int32 LocationIndex = 0; LocationIndex < Actors.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); } // Test Z Aligned correctly for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ActorIndex++) { if (ActorIndex == TopmostActorIndex) { TestEqual("Rightmost Actor remained unchanged", NewActorLocations[ActorIndex].Z, InitialActorLocations[ActorIndex].Z, 0.001); } else { TestEqual("Actor is aligned as expected", NewActorLocations[ActorIndex].Z, TestUtils.GetExpectedAxisValue(InitialActorLocations[TopmostActorIndex], InitialActorLocations[ActorIndex], CameraLocation.X, AxisZ), 0.001); } } }); It("Center:  Should align array of actors vertically in the center according to camera's position", [this] { const FVector CenterAnchorActor = TestUtils.GetCenterAnchorLocation(InitialActorLocations, CameraLocation, AxisZ); FAvaScreenAlignmentUtils::AlignActorsVertical(Camera.ToSharedRef(), Actors, EAvaVerticalAlignment::Center, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); // Test Z Aligned correctly and X, Y were not effected for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); TestEqual("Z axis aligned as expected", NewActorLocations[LocationIndex].Z, TestUtils.GetExpectedAxisValue(CenterAnchorActor, InitialActorLocations[LocationIndex], CameraLocation.X, AxisZ), 0.001); } }); })
241 Вызывает Describe("Depth Alignment", [this] { BeforeEach([this] { // Define Actor locations ActorLocations = TestUtils.GenerateRandomVectors(ActorCount); // Place Actors on the scene TestUtils.SetActorLocations(Actors, ActorLocations); // Store initial Actor locations; InitialActorLocations = TestUtils.GetActorLocations(Actors); }); It("Should align array of actors in depth to the Front according to camera's position", [this] { const int32 ExpectedFrontActorIndex = TestUtils.GetLowestAxisActor(ActorLocations, AxisX); FAvaScreenAlignmentUtils::AlignActorsDepth(Camera.ToSharedRef(), Actors, EAvaDepthAlignment::Front, EAvaAlignmentSizeMode::Self); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); TestEqual("X (Depth) axis aligned as expected", NewActorLocations[LocationIndex].X, ActorLocations[ExpectedFrontActorIndex].X, 0.001); } }); It("Should align array of actors in depth to the Back according to camera's position", [this] { const int32 ExpectedBackActorIndex = TestUtils.GetHighestAxisActor(ActorLocations, AxisX); FAvaScreenAlignmentUtils::AlignActorsDepth(Camera.ToSharedRef(), Actors, EAvaDepthAlignment::Back, EAvaAlignmentSizeMode::Self); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); TestEqual("X (Depth) axis aligned as expected", NewActorLocations[LocationIndex].X, ActorLocations[ExpectedBackActorIndex].X, 0.001); } }); It("Should align array of actors in depth to the Center according to camera's position", [this] { const int32 ExpectedFrontActorIndex = TestUtils.GetLowestAxisActor(ActorLocations, AxisX); const int32 ExpectedBackActorIndex = TestUtils.GetHighestAxisActor(ActorLocations, AxisX); const double ExpectedCenteredDepthValue = (ActorLocations[ExpectedBackActorIndex].X + ActorLocations[ExpectedFrontActorIndex].X) / 2; FAvaScreenAlignmentUtils::AlignActorsDepth(Camera.ToSharedRef(), Actors, EAvaDepthAlignment::Center, EAvaAlignmentSizeMode::Self); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); TestEqual("X (Depth) axis aligned as expected", NewActorLocations[LocationIndex].X, ExpectedCenteredDepthValue, 0.001); } }); })
303 Вызывает Describe("Distribute Actors", [this] { BeforeEach([this] { // Define Actor locations ActorLocations = TestUtils.GenerateRandomVectors(ActorCount); // Place Actors on the scene TestUtils.SetActorLocations(Actors, ActorLocations); // Store initial Actor locations; InitialActorLocations = TestUtils.GetActorLocations(Actors); }); It("Distribute Actors: Horizontal", [this] { const FVector CenterAnchorActor = TestUtils.GetCenterAnchorLocation(InitialActorLocations, CameraLocation, AxisY); const int32 LeftmostActorIndex = TestUtils.GetLowestAxisActorForCamera(ActorLocations, CameraLocation, AxisY); const int32 RightmostActorIndex = TestUtils.GetHighestAxisActorForCamera(ActorLocations, CameraLocation, AxisY); FAvaScreenAlignmentUtils::DistributeActorsHorizontal(Camera.ToSharedRef(), Actors, EAvaAlignmentSizeMode::Self, EAvaActorDistributionMode::CenterDistance, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); } for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { if (LocationIndex == LeftmostActorIndex || LocationIndex == RightmostActorIndex) { TestEqual("Y value didn't change for edge actor", ActorLocations[LocationIndex].Y, NewActorLocations[LocationIndex].Y); } else { TestEqual("Y value calculated correctly for the actor in the middle", NewActorLocations[LocationIndex].Y, TestUtils.GetExpectedAxisValue(CenterAnchorActor, InitialActorLocations[LocationIndex], CameraLocation.X, AxisY), 0.001); } } }); It("Distribute Actors: Vertical", [this] { const FVector CenterAnchorActor = TestUtils.GetCenterAnchorLocation(InitialActorLocations, CameraLocation, AxisZ); const int32 LowestActorIndex = TestUtils.GetLowestAxisActorForCamera(ActorLocations, CameraLocation, AxisZ); const int32 HighestActorIndex = TestUtils.GetHighestAxisActorForCamera(ActorLocations, CameraLocation, AxisZ); FAvaScreenAlignmentUtils::DistributeActorsVertical(Camera.ToSharedRef(), Actors, EAvaAlignmentSizeMode::Self, EAvaActorDistributionMode::CenterDistance, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); } for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { if (LocationIndex == LowestActorIndex || LocationIndex == HighestActorIndex) { TestEqual("Z value didn't change for edge actor", ActorLocations[LocationIndex].Z, NewActorLocations[LocationIndex].Z); } else { TestEqual("Z value calculated correctly for the actor in the middle", NewActorLocations[LocationIndex].Z, TestUtils.GetExpectedAxisValue(CenterAnchorActor, InitialActorLocations[LocationIndex], CameraLocation.X, AxisZ), 0.001); } } }); It("Distribute Actors: Depth", [this] { const int32 FrontmostActorIndex = TestUtils.GetLowestAxisActorForCamera(ActorLocations, CameraLocation, AxisX); const int32 BackmostActorIndex = TestUtils.GetHighestAxisActorForCamera(ActorLocations, CameraLocation, AxisX); const double ExpectedAxisXValue = (ActorLocations[FrontmostActorIndex].X + ActorLocations[BackmostActorIndex].X) / 2; FAvaScreenAlignmentUtils::DistributeActorsDepth(Camera.ToSharedRef(), Actors, EAvaAlignmentSizeMode::Self, EAvaActorDistributionMode::CenterDistance); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); } for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { if (LocationIndex == FrontmostActorIndex || LocationIndex == BackmostActorIndex) { TestEqual("X value didn't change for edge actor", ActorLocations[LocationIndex].X, NewActorLocations[LocationIndex].X); } else { TestEqual("X value calculated correctly for the actor in the middle", NewActorLocations[LocationIndex].X, ExpectedAxisXValue); } } }); })
```

<a id="sym-830666"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 38 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50102
```

Лямбда AST · строки 38–47

```
37 Захват лямбды — [this]
39 Вызывает TestUtils.Init()
42 Вызывает Actors.Empty()
43 Вызывает Actors.Append(TestUtils.SpawnTestDynamicMeshActors(ActorCount))
46 Записывает в Camera значение MakeShared<FAvaViewportWorldCoordinateConverterProviderPerspective>(CameraLocation, Rotation, ViewportSize, FieldOfView)
```

<a id="sym-830667"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 50 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50202
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [this]
51 Вызывает TestUtils.Destroy()
```

<a id="sym-830668"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50302

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 55 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50302
```

Лямбда AST · строки 55–148

```
54 Захват лямбды — [this]
56 Вызывает BeforeEach([this] { // Define Actor locations ActorLocations = TestUtils.GenerateRandomVectors(ActorCount); // Place Actors on the scene TestUtils.SetActorLocations(Actors, ActorLocations); // Store initial Actor locations InitialActorLocations = TestUtils.GetActorLocations(Actors); })
68 Вызывает It("Left: Should align actors to leftmost Actor in array accrding to camera's position", [this] { // Find Leftmost Actor according to the Camera const int32 LeftmostActorIndex = TestUtils.GetLowestAxisActorForCamera(InitialActorLocations, CameraLocation, AxisY); // Apply alignment to the Array of actors FAvaScreenAlignmentUtils::AlignActorsHorizontal(Camera.ToSharedRef(), Actors, EAvaHorizontalAlignment::Left, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); // Test X and Z not changed for (int32 LocationIndex = 0; LocationIndex < Actors.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); } // Test Y Aligned correctly for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ActorIndex++) { if (ActorIndex == LeftmostActorIndex) { TestEqual("Leftmost Actor remained unchanged", NewActorLocations[ActorIndex].Y, InitialActorLocations[ActorIndex].Y); } else { TestEqual("Actor is aligned as expected", NewActorLocations[ActorIndex].Y, TestUtils.GetExpectedAxisValue(InitialActorLocations[LeftmostActorIndex], InitialActorLocations[ActorIndex], CameraLocation.X, AxisY), 0.001); } } })
99 Вызывает It("Right: Should align actors to rightmost Actor in array according to camera's position", [this] { // Find Rightmost Actor according to the Camera const int32 RightmostActorIndex = TestUtils.GetHighestAxisActorForCamera(InitialActorLocations, CameraLocation, AxisY); // Apply alignment to the Array of actors FAvaScreenAlignmentUtils::AlignActorsHorizontal(Camera.ToSharedRef(), Actors, EAvaHorizontalAlignment::Right, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); // Test X and Z not changed for (int32 LocationIndex = 0; LocationIndex < Actors.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); } // Test Y Aligned correctly for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ActorIndex++) { if (ActorIndex == RightmostActorIndex) { TestEqual("Rightmost Actor remained unchanged", NewActorLocations[ActorIndex].Y, InitialActorLocations[ActorIndex].Y, 0.001); } else { TestEqual("Actor is aligned as expected", NewActorLocations[ActorIndex].Y, TestUtils.GetExpectedAxisValue(InitialActorLocations[RightmostActorIndex], InitialActorLocations[ActorIndex], CameraLocation.X, AxisY), 0.001); } } })
130 Вызывает It("Center: Should align array of actors horizontally in the center according to camera's position", [this] { // Find anchor location for further expected actors alignment locations calculations const FVector CenterAnchorActor = TestUtils.GetCenterAnchorLocation(InitialActorLocations, CameraLocation, AxisY); // Apply alignment to the Array of actors FAvaScreenAlignmentUtils::AlignActorsHorizontal(Camera.ToSharedRef(), Actors, EAvaHorizontalAlignment::Center, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); // Test Y Aligned correctly and X, Z were not effected for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); TestEqual("Y axis aligned as expected", NewActorLocations[LocationIndex].Y, TestUtils.GetExpectedAxisValue(CenterAnchorActor, InitialActorLocations[LocationIndex], CameraLocation.X, AxisY), 0.001); } })
```

<a id="sym-830669"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50302::__anonb41768b50402

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 57 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50302::__anonb41768b50402
```

Лямбда AST · строки 57–66

```
56 Захват лямбды — [this]
59 Записывает в ActorLocations значение TestUtils.GenerateRandomVectors(ActorCount)
62 Вызывает TestUtils.SetActorLocations(Actors, ActorLocations)
65 Записывает в InitialActorLocations значение TestUtils.GetActorLocations(Actors)
```

<a id="sym-830670"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50302::__anonb41768b50502

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 69 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50302::__anonb41768b50502
```

Лямбда AST · строки 69–97

```
68 Захват лямбды — [this]
71 Объявляет — const int32 LeftmostActorIndex = TestUtils.GetLowestAxisActorForCamera(InitialActorLocations, CameraLocation, AxisY);
74 Вызывает FAvaScreenAlignmentUtils::AlignActorsHorizontal(Camera.ToSharedRef(), Actors, EAvaHorizontalAlignment::Left, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors)
76 Объявляет — TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors);
79 Цикл — for (int32 LocationIndex = 0; LocationIndex < Actors.Num(); LocationIndex++)
81   Вызывает TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X)
82   Вызывает TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z)
86 Цикл — for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ActorIndex++)
88   Если (ActorIndex == LeftmostActorIndex)
90     Вызывает TestEqual("Leftmost Actor remained unchanged", NewActorLocations[ActorIndex].Y, InitialActorLocations[ActorIndex].Y)
92   Иначе
94     Вызывает TestEqual("Actor is aligned as expected", NewActorLocations[ActorIndex].Y, TestUtils.GetExpectedAxisValue(InitialActorLocations[LeftmostActorIndex], InitialActorLocations[ActorIndex], CameraLocation.X, AxisY), 0.001)
```

<a id="sym-830671"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50302::__anonb41768b50602

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 100 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50302::__anonb41768b50602
```

Лямбда AST · строки 100–128

```
99 Захват лямбды — [this]
102 Объявляет — const int32 RightmostActorIndex = TestUtils.GetHighestAxisActorForCamera(InitialActorLocations, CameraLocation, AxisY);
105 Вызывает FAvaScreenAlignmentUtils::AlignActorsHorizontal(Camera.ToSharedRef(), Actors, EAvaHorizontalAlignment::Right, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors)
107 Объявляет — TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors);
110 Цикл — for (int32 LocationIndex = 0; LocationIndex < Actors.Num(); LocationIndex++)
112   Вызывает TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X)
113   Вызывает TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z)
117 Цикл — for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ActorIndex++)
119   Если (ActorIndex == RightmostActorIndex)
121     Вызывает TestEqual("Rightmost Actor remained unchanged", NewActorLocations[ActorIndex].Y, InitialActorLocations[ActorIndex].Y, 0.001)
123   Иначе
125     Вызывает TestEqual("Actor is aligned as expected", NewActorLocations[ActorIndex].Y, TestUtils.GetExpectedAxisValue(InitialActorLocations[RightmostActorIndex], InitialActorLocations[ActorIndex], CameraLocation.X, AxisY), 0.001)
```

<a id="sym-830672"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50302::__anonb41768b50702

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 131 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50302::__anonb41768b50702
```

Лямбда AST · строки 131–147

```
130 Захват лямбды — [this]
133 Объявляет — const FVector CenterAnchorActor = TestUtils.GetCenterAnchorLocation(InitialActorLocations, CameraLocation, AxisY);
136 Вызывает FAvaScreenAlignmentUtils::AlignActorsHorizontal(Camera.ToSharedRef(), Actors, EAvaHorizontalAlignment::Center, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors)
138 Объявляет — TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors);
141 Цикл — for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++)
143   Вызывает TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X)
144   Вызывает TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z)
145   Вызывает TestEqual("Y axis aligned as expected", NewActorLocations[LocationIndex].Y, TestUtils.GetExpectedAxisValue(CenterAnchorActor, InitialActorLocations[LocationIndex], CameraLocation.X, AxisY), 0.001)
```

<a id="sym-830673"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50802

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 151 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50802
```

Лямбда AST · строки 151–239

```
150 Захват лямбды — [this]
152 Вызывает BeforeEach([this] { // Define Actor locations ActorLocations = TestUtils.GenerateRandomVectors(ActorCount); // Place Actors on the scene TestUtils.SetActorLocations(Actors, ActorLocations); // Store initial Actor locations; InitialActorLocations = TestUtils.GetActorLocations(Actors); })
164 Вызывает It("Bottom: Should align actors to bottom most Actor in array according to camera's position", [this] { const int32 BottommostActorIndex = TestUtils.GetLowestAxisActorForCamera(InitialActorLocations, CameraLocation, AxisZ); FAvaScreenAlignmentUtils::AlignActorsVertical(Camera.ToSharedRef(), Actors, EAvaVerticalAlignment::Bottom, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); // Test X and Y not changed for (int32 LocationIndex = 0; LocationIndex < Actors.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); } // Test Z Aligned correctly for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ActorIndex++) { if (ActorIndex == BottommostActorIndex) { TestEqual("Bottommost Actor remained unchanged", NewActorLocations[ActorIndex].Z, InitialActorLocations[ActorIndex].Z); } else { TestEqual("Actor is aligned as expected", NewActorLocations[ActorIndex].Z, TestUtils.GetExpectedAxisValue(InitialActorLocations[BottommostActorIndex], InitialActorLocations[ActorIndex], CameraLocation.X, AxisZ), 0.001); } } })
193 Вызывает It("Top: Should align actors to top most Actor in array according to camera's position", [this] { // Find Topmost Actor according to the Camera const int32 TopmostActorIndex = TestUtils.GetHighestAxisActorForCamera(InitialActorLocations, CameraLocation, AxisZ); FAvaScreenAlignmentUtils::AlignActorsVertical(Camera.ToSharedRef(), Actors, EAvaVerticalAlignment::Top, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); // Test X and Y not changed for (int32 LocationIndex = 0; LocationIndex < Actors.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); } // Test Z Aligned correctly for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ActorIndex++) { if (ActorIndex == TopmostActorIndex) { TestEqual("Rightmost Actor remained unchanged", NewActorLocations[ActorIndex].Z, InitialActorLocations[ActorIndex].Z, 0.001); } else { TestEqual("Actor is aligned as expected", NewActorLocations[ActorIndex].Z, TestUtils.GetExpectedAxisValue(InitialActorLocations[TopmostActorIndex], InitialActorLocations[ActorIndex], CameraLocation.X, AxisZ), 0.001); } } })
223 Вызывает It("Center:  Should align array of actors vertically in the center according to camera's position", [this] { const FVector CenterAnchorActor = TestUtils.GetCenterAnchorLocation(InitialActorLocations, CameraLocation, AxisZ); FAvaScreenAlignmentUtils::AlignActorsVertical(Camera.ToSharedRef(), Actors, EAvaVerticalAlignment::Center, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); // Test Z Aligned correctly and X, Y were not effected for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); TestEqual("Z axis aligned as expected", NewActorLocations[LocationIndex].Z, TestUtils.GetExpectedAxisValue(CenterAnchorActor, InitialActorLocations[LocationIndex], CameraLocation.X, AxisZ), 0.001); } })
```

<a id="sym-830674"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50802::__anonb41768b50902

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 153 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50802::__anonb41768b50902
```

Лямбда AST · строки 153–162

```
152 Захват лямбды — [this]
155 Записывает в ActorLocations значение TestUtils.GenerateRandomVectors(ActorCount)
158 Вызывает TestUtils.SetActorLocations(Actors, ActorLocations)
161 Записывает в InitialActorLocations значение TestUtils.GetActorLocations(Actors)
```

<a id="sym-830675"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50802::__anonb41768b50a02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 165 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50802::__anonb41768b50a02
```

Лямбда AST · строки 165–191

```
164 Захват лямбды — [this]
166 Объявляет — const int32 BottommostActorIndex = TestUtils.GetLowestAxisActorForCamera(InitialActorLocations, CameraLocation, AxisZ);
168 Вызывает FAvaScreenAlignmentUtils::AlignActorsVertical(Camera.ToSharedRef(), Actors, EAvaVerticalAlignment::Bottom, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors)
170 Объявляет — TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors);
173 Цикл — for (int32 LocationIndex = 0; LocationIndex < Actors.Num(); LocationIndex++)
175   Вызывает TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X)
176   Вызывает TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y)
180 Цикл — for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ActorIndex++)
182   Если (ActorIndex == BottommostActorIndex)
184     Вызывает TestEqual("Bottommost Actor remained unchanged", NewActorLocations[ActorIndex].Z, InitialActorLocations[ActorIndex].Z)
186   Иначе
188     Вызывает TestEqual("Actor is aligned as expected", NewActorLocations[ActorIndex].Z, TestUtils.GetExpectedAxisValue(InitialActorLocations[BottommostActorIndex], InitialActorLocations[ActorIndex], CameraLocation.X, AxisZ), 0.001)
```

<a id="sym-830676"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50802::__anonb41768b50b02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 194 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50802::__anonb41768b50b02
```

Лямбда AST · строки 194–221

```
193 Захват лямбды — [this]
196 Объявляет — const int32 TopmostActorIndex = TestUtils.GetHighestAxisActorForCamera(InitialActorLocations, CameraLocation, AxisZ);
198 Вызывает FAvaScreenAlignmentUtils::AlignActorsVertical(Camera.ToSharedRef(), Actors, EAvaVerticalAlignment::Top, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors)
200 Объявляет — TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors);
203 Цикл — for (int32 LocationIndex = 0; LocationIndex < Actors.Num(); LocationIndex++)
205   Вызывает TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X)
206   Вызывает TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y)
210 Цикл — for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ActorIndex++)
212   Если (ActorIndex == TopmostActorIndex)
214     Вызывает TestEqual("Rightmost Actor remained unchanged", NewActorLocations[ActorIndex].Z, InitialActorLocations[ActorIndex].Z, 0.001)
216   Иначе
218     Вызывает TestEqual("Actor is aligned as expected", NewActorLocations[ActorIndex].Z, TestUtils.GetExpectedAxisValue(InitialActorLocations[TopmostActorIndex], InitialActorLocations[ActorIndex], CameraLocation.X, AxisZ), 0.001)
```

<a id="sym-830677"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50802::__anonb41768b50c02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 224 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50802::__anonb41768b50c02
```

Лямбда AST · строки 224–238

```
223 Захват лямбды — [this]
225 Объявляет — const FVector CenterAnchorActor = TestUtils.GetCenterAnchorLocation(InitialActorLocations, CameraLocation, AxisZ);
227 Вызывает FAvaScreenAlignmentUtils::AlignActorsVertical(Camera.ToSharedRef(), Actors, EAvaVerticalAlignment::Center, EAvaAlignmentSizeMode::Self, EAvaAlignmentContext::SelectedActors)
229 Объявляет — TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors);
232 Цикл — for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++)
234   Вызывает TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X)
235   Вызывает TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y)
236   Вызывает TestEqual("Z axis aligned as expected", NewActorLocations[LocationIndex].Z, TestUtils.GetExpectedAxisValue(CenterAnchorActor, InitialActorLocations[LocationIndex], CameraLocation.X, AxisZ), 0.001)
```

<a id="sym-830678"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50d02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 242 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50d02
```

Лямбда AST · строки 242–301

```
241 Захват лямбды — [this]
243 Вызывает BeforeEach([this] { // Define Actor locations ActorLocations = TestUtils.GenerateRandomVectors(ActorCount); // Place Actors on the scene TestUtils.SetActorLocations(Actors, ActorLocations); // Store initial Actor locations; InitialActorLocations = TestUtils.GetActorLocations(Actors); })
255 Вызывает It("Should align array of actors in depth to the Front according to camera's position", [this] { const int32 ExpectedFrontActorIndex = TestUtils.GetLowestAxisActor(ActorLocations, AxisX); FAvaScreenAlignmentUtils::AlignActorsDepth(Camera.ToSharedRef(), Actors, EAvaDepthAlignment::Front, EAvaAlignmentSizeMode::Self); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); TestEqual("X (Depth) axis aligned as expected", NewActorLocations[LocationIndex].X, ActorLocations[ExpectedFrontActorIndex].X, 0.001); } })
270 Вызывает It("Should align array of actors in depth to the Back according to camera's position", [this] { const int32 ExpectedBackActorIndex = TestUtils.GetHighestAxisActor(ActorLocations, AxisX); FAvaScreenAlignmentUtils::AlignActorsDepth(Camera.ToSharedRef(), Actors, EAvaDepthAlignment::Back, EAvaAlignmentSizeMode::Self); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); TestEqual("X (Depth) axis aligned as expected", NewActorLocations[LocationIndex].X, ActorLocations[ExpectedBackActorIndex].X, 0.001); } })
285 Вызывает It("Should align array of actors in depth to the Center according to camera's position", [this] { const int32 ExpectedFrontActorIndex = TestUtils.GetLowestAxisActor(ActorLocations, AxisX); const int32 ExpectedBackActorIndex = TestUtils.GetHighestAxisActor(ActorLocations, AxisX); const double ExpectedCenteredDepthValue = (ActorLocations[ExpectedBackActorIndex].X + ActorLocations[ExpectedFrontActorIndex].X) / 2; FAvaScreenAlignmentUtils::AlignActorsDepth(Camera.ToSharedRef(), Actors, EAvaDepthAlignment::Center, EAvaAlignmentSizeMode::Self); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); TestEqual("X (Depth) axis aligned as expected", NewActorLocations[LocationIndex].X, ExpectedCenteredDepthValue, 0.001); } })
```

<a id="sym-830679"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50d02::__anonb41768b50e02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 244 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50d02::__anonb41768b50e02
```

Лямбда AST · строки 244–253

```
243 Захват лямбды — [this]
246 Записывает в ActorLocations значение TestUtils.GenerateRandomVectors(ActorCount)
249 Вызывает TestUtils.SetActorLocations(Actors, ActorLocations)
252 Записывает в InitialActorLocations значение TestUtils.GetActorLocations(Actors)
```

<a id="sym-830680"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50d02::__anonb41768b50f02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 256 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50d02::__anonb41768b50f02
```

Лямбда AST · строки 256–268

```
255 Захват лямбды — [this]
257 Объявляет — const int32 ExpectedFrontActorIndex = TestUtils.GetLowestAxisActor(ActorLocations, AxisX);
259 Вызывает FAvaScreenAlignmentUtils::AlignActorsDepth(Camera.ToSharedRef(), Actors, EAvaDepthAlignment::Front, EAvaAlignmentSizeMode::Self)
260 Объявляет — TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors);
262 Цикл — for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++)
264   Вызывает TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y)
265   Вызывает TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z)
266   Вызывает TestEqual("X (Depth) axis aligned as expected", NewActorLocations[LocationIndex].X, ActorLocations[ExpectedFrontActorIndex].X, 0.001)
```

<a id="sym-830681"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50d02::__anonb41768b51002

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 271 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50d02::__anonb41768b51002
```

Лямбда AST · строки 271–283

```
270 Захват лямбды — [this]
272 Объявляет — const int32 ExpectedBackActorIndex = TestUtils.GetHighestAxisActor(ActorLocations, AxisX);
274 Вызывает FAvaScreenAlignmentUtils::AlignActorsDepth(Camera.ToSharedRef(), Actors, EAvaDepthAlignment::Back, EAvaAlignmentSizeMode::Self)
275 Объявляет — TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors);
277 Цикл — for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++)
279   Вызывает TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y)
280   Вызывает TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z)
281   Вызывает TestEqual("X (Depth) axis aligned as expected", NewActorLocations[LocationIndex].X, ActorLocations[ExpectedBackActorIndex].X, 0.001)
```

<a id="sym-830682"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b50d02::__anonb41768b51102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 286 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b50d02::__anonb41768b51102
```

Лямбда AST · строки 286–300

```
285 Захват лямбды — [this]
287 Объявляет — const int32 ExpectedFrontActorIndex = TestUtils.GetLowestAxisActor(ActorLocations, AxisX);
288 Объявляет — const int32 ExpectedBackActorIndex = TestUtils.GetHighestAxisActor(ActorLocations, AxisX);
289 Объявляет — const double ExpectedCenteredDepthValue = (ActorLocations[ExpectedBackActorIndex].X + ActorLocations[ExpectedFrontActorIndex].X) / 2;
291 Вызывает FAvaScreenAlignmentUtils::AlignActorsDepth(Camera.ToSharedRef(), Actors, EAvaDepthAlignment::Center, EAvaAlignmentSizeMode::Self)
292 Объявляет — TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors);
294 Цикл — for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++)
296   Вызывает TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y)
297   Вызывает TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z)
298   Вызывает TestEqual("X (Depth) axis aligned as expected", NewActorLocations[LocationIndex].X, ExpectedCenteredDepthValue, 0.001)
```

<a id="sym-830683"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b51202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 304 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b51202
```

Лямбда AST · строки 304–400

```
303 Захват лямбды — [this]
305 Вызывает BeforeEach([this] { // Define Actor locations ActorLocations = TestUtils.GenerateRandomVectors(ActorCount); // Place Actors on the scene TestUtils.SetActorLocations(Actors, ActorLocations); // Store initial Actor locations; InitialActorLocations = TestUtils.GetActorLocations(Actors); })
317 Вызывает It("Distribute Actors: Horizontal", [this] { const FVector CenterAnchorActor = TestUtils.GetCenterAnchorLocation(InitialActorLocations, CameraLocation, AxisY); const int32 LeftmostActorIndex = TestUtils.GetLowestAxisActorForCamera(ActorLocations, CameraLocation, AxisY); const int32 RightmostActorIndex = TestUtils.GetHighestAxisActorForCamera(ActorLocations, CameraLocation, AxisY); FAvaScreenAlignmentUtils::DistributeActorsHorizontal(Camera.ToSharedRef(), Actors, EAvaAlignmentSizeMode::Self, EAvaActorDistributionMode::CenterDistance, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); } for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { if (LocationIndex == LeftmostActorIndex || LocationIndex == RightmostActorIndex) { TestEqual("Y value didn't change for edge actor", ActorLocations[LocationIndex].Y, NewActorLocations[LocationIndex].Y); } else { TestEqual("Y value calculated correctly for the actor in the middle", NewActorLocations[LocationIndex].Y, TestUtils.GetExpectedAxisValue(CenterAnchorActor, InitialActorLocations[LocationIndex], CameraLocation.X, AxisY), 0.001); } } })
345 Вызывает It("Distribute Actors: Vertical", [this] { const FVector CenterAnchorActor = TestUtils.GetCenterAnchorLocation(InitialActorLocations, CameraLocation, AxisZ); const int32 LowestActorIndex = TestUtils.GetLowestAxisActorForCamera(ActorLocations, CameraLocation, AxisZ); const int32 HighestActorIndex = TestUtils.GetHighestAxisActorForCamera(ActorLocations, CameraLocation, AxisZ); FAvaScreenAlignmentUtils::DistributeActorsVertical(Camera.ToSharedRef(), Actors, EAvaAlignmentSizeMode::Self, EAvaActorDistributionMode::CenterDistance, EAvaAlignmentContext::SelectedActors); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X); } for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { if (LocationIndex == LowestActorIndex || LocationIndex == HighestActorIndex) { TestEqual("Z value didn't change for edge actor", ActorLocations[LocationIndex].Z, NewActorLocations[LocationIndex].Z); } else { TestEqual("Z value calculated correctly for the actor in the middle", NewActorLocations[LocationIndex].Z, TestUtils.GetExpectedAxisValue(CenterAnchorActor, InitialActorLocations[LocationIndex], CameraLocation.X, AxisZ), 0.001); } } })
373 Вызывает It("Distribute Actors: Depth", [this] { const int32 FrontmostActorIndex = TestUtils.GetLowestAxisActorForCamera(ActorLocations, CameraLocation, AxisX); const int32 BackmostActorIndex = TestUtils.GetHighestAxisActorForCamera(ActorLocations, CameraLocation, AxisX); const double ExpectedAxisXValue = (ActorLocations[FrontmostActorIndex].X + ActorLocations[BackmostActorIndex].X) / 2; FAvaScreenAlignmentUtils::DistributeActorsDepth(Camera.ToSharedRef(), Actors, EAvaAlignmentSizeMode::Self, EAvaActorDistributionMode::CenterDistance); TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors); for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y); TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z); } for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++) { if (LocationIndex == FrontmostActorIndex || LocationIndex == BackmostActorIndex) { TestEqual("X value didn't change for edge actor", ActorLocations[LocationIndex].X, NewActorLocations[LocationIndex].X); } else { TestEqual("X value calculated correctly for the actor in the middle", NewActorLocations[LocationIndex].X, ExpectedAxisXValue); } } })
```

<a id="sym-830684"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b51202::__anonb41768b51302

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 306 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b51202::__anonb41768b51302
```

Лямбда AST · строки 306–315

```
305 Захват лямбды — [this]
308 Записывает в ActorLocations значение TestUtils.GenerateRandomVectors(ActorCount)
311 Вызывает TestUtils.SetActorLocations(Actors, ActorLocations)
314 Записывает в InitialActorLocations значение TestUtils.GetActorLocations(Actors)
```

<a id="sym-830685"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b51202::__anonb41768b51402

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 318 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b51202::__anonb41768b51402
```

Лямбда AST · строки 318–343

```
317 Захват лямбды — [this]
319 Объявляет — const FVector CenterAnchorActor = TestUtils.GetCenterAnchorLocation(InitialActorLocations, CameraLocation, AxisY);
320 Объявляет — const int32 LeftmostActorIndex = TestUtils.GetLowestAxisActorForCamera(ActorLocations, CameraLocation, AxisY);
321 Объявляет — const int32 RightmostActorIndex = TestUtils.GetHighestAxisActorForCamera(ActorLocations, CameraLocation, AxisY);
323 Вызывает FAvaScreenAlignmentUtils::DistributeActorsHorizontal(Camera.ToSharedRef(), Actors, EAvaAlignmentSizeMode::Self, EAvaActorDistributionMode::CenterDistance, EAvaAlignmentContext::SelectedActors)
324 Объявляет — TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors);
326 Цикл — for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++)
328   Вызывает TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X)
329   Вызывает TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z)
332 Цикл — for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++)
334   Если (LocationIndex == LeftmostActorIndex || LocationIndex == RightmostActorIndex)
336     Вызывает TestEqual("Y value didn't change for edge actor", ActorLocations[LocationIndex].Y, NewActorLocations[LocationIndex].Y)
338   Иначе
340     Вызывает TestEqual("Y value calculated correctly for the actor in the middle", NewActorLocations[LocationIndex].Y, TestUtils.GetExpectedAxisValue(CenterAnchorActor, InitialActorLocations[LocationIndex], CameraLocation.X, AxisY), 0.001)
```

<a id="sym-830686"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b51202::__anonb41768b51502

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 346 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b51202::__anonb41768b51502
```

Лямбда AST · строки 346–371

```
345 Захват лямбды — [this]
347 Объявляет — const FVector CenterAnchorActor = TestUtils.GetCenterAnchorLocation(InitialActorLocations, CameraLocation, AxisZ);
348 Объявляет — const int32 LowestActorIndex = TestUtils.GetLowestAxisActorForCamera(ActorLocations, CameraLocation, AxisZ);
349 Объявляет — const int32 HighestActorIndex = TestUtils.GetHighestAxisActorForCamera(ActorLocations, CameraLocation, AxisZ);
351 Вызывает FAvaScreenAlignmentUtils::DistributeActorsVertical(Camera.ToSharedRef(), Actors, EAvaAlignmentSizeMode::Self, EAvaActorDistributionMode::CenterDistance, EAvaAlignmentContext::SelectedActors)
352 Объявляет — TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors);
354 Цикл — for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++)
356   Вызывает TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y)
357   Вызывает TestEqual("X axis was not affected", NewActorLocations[LocationIndex].X, InitialActorLocations[LocationIndex].X)
360 Цикл — for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++)
362   Если (LocationIndex == LowestActorIndex || LocationIndex == HighestActorIndex)
364     Вызывает TestEqual("Z value didn't change for edge actor", ActorLocations[LocationIndex].Z, NewActorLocations[LocationIndex].Z)
366   Иначе
368     Вызывает TestEqual("Z value calculated correctly for the actor in the middle", NewActorLocations[LocationIndex].Z, TestUtils.GetExpectedAxisValue(CenterAnchorActor, InitialActorLocations[LocationIndex], CameraLocation.X, AxisZ), 0.001)
```

<a id="sym-830687"></a>

## AvalancheEditorAligmentPalettes::Define::__anonb41768b51202::__anonb41768b51602

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/AvaEditorPalettes.spec.cpp, строка 374 · function

```
AvalancheEditorAligmentPalettes::Define::__anonb41768b51202::__anonb41768b51602
```

Лямбда AST · строки 374–399

```
373 Захват лямбды — [this]
375 Объявляет — const int32 FrontmostActorIndex = TestUtils.GetLowestAxisActorForCamera(ActorLocations, CameraLocation, AxisX);
376 Объявляет — const int32 BackmostActorIndex = TestUtils.GetHighestAxisActorForCamera(ActorLocations, CameraLocation, AxisX);
377 Объявляет — const double ExpectedAxisXValue = (ActorLocations[FrontmostActorIndex].X + ActorLocations[BackmostActorIndex].X) / 2;
379 Вызывает FAvaScreenAlignmentUtils::DistributeActorsDepth(Camera.ToSharedRef(), Actors, EAvaAlignmentSizeMode::Self, EAvaActorDistributionMode::CenterDistance)
380 Объявляет — TArray<FVector> NewActorLocations = TestUtils.GetActorLocations(Actors);
382 Цикл — for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++)
384   Вызывает TestEqual("Y axis was not affected", NewActorLocations[LocationIndex].Y, InitialActorLocations[LocationIndex].Y)
385   Вызывает TestEqual("Z axis was not affected", NewActorLocations[LocationIndex].Z, InitialActorLocations[LocationIndex].Z)
388 Цикл — for (int32 LocationIndex = 0; LocationIndex < InitialActorLocations.Num(); LocationIndex++)
390   Если (LocationIndex == FrontmostActorIndex || LocationIndex == BackmostActorIndex)
392     Вызывает TestEqual("X value didn't change for edge actor", ActorLocations[LocationIndex].X, NewActorLocations[LocationIndex].X)
394   Иначе
396     Вызывает TestEqual("X value calculated correctly for the actor in the middle", NewActorLocations[LocationIndex].X, ExpectedAxisXValue)
```

<a id="sym-830688"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaEditorTest)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
General Motion Design Editor unit test log
```

<a id="sym-830689"></a>

## FAvaEditorTestUtils::GetActorLocations

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 15 · function

```
TArray<FVector> FAvaEditorTestUtils::GetActorLocations(const TArray<AActor * > & InActors)
```

AST · строки 15–29

```
17 Объявляет — TArray<FVector> ActorLocations;
18 Вызывает ActorLocations.Reserve(InActors.Num())
20 Перебор — for (const AActor* Actor : InActors)
22   Если (IsValid(Actor))
24     Вызывает ActorLocations.Add(Actor->GetActorLocation())
28 Возвращает ActorLocations
```

<a id="sym-830690"></a>

## FAvaEditorTestUtils::SetActorLocations

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 31 · function

```
void FAvaEditorTestUtils::SetActorLocations(const TArray<AActor * > & InActors,const TArray<FVector> & InLocations)
```

AST · строки 31–47

```
33 Объявляет — const int32 ActorCount = InActors.Num();
34 Объявляет — const int32 LocationCount = InLocations.Num();
36 Если (ActorCount <= LocationCount)
38   Цикл — for (int32 ActorIdx = 0; ActorIdx < ActorCount; ActorIdx++)
40     Вызывает InActors[ActorIdx]->SetActorLocation(InLocations[ActorIdx])
43 Иначе
45   Вызывает UE_LOGF(LogAvaEditorTest, Error, "Number of locations %d exceed number of given actors %d", LocationCount, ActorCount)
```

<a id="sym-830691"></a>

## FAvaEditorTestUtils::GenerateRandomVectors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 49 · function

```
TArray<FVector> FAvaEditorTestUtils::GenerateRandomVectors(int32 InVectorCount)
```

AST · строки 49–60

```
51 Объявляет — TArray<FVector> ResultVectors;
52 Вызывает ResultVectors.Reserve(InVectorCount)
54 Цикл — for (int32 VectorCount = 0; VectorCount < InVectorCount; VectorCount++)
56   Вызывает ResultVectors.Add({GetRandomValue(), GetRandomValue(), GetRandomValue()})
59 Возвращает ResultVectors
```

<a id="sym-830692"></a>

## FAvaEditorTestUtils::GetLowestAxisActorForCamera

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 62 · function

```
int32 FAvaEditorTestUtils::GetLowestAxisActorForCamera(const TArray<FVector> & InActorLocations,const FVector & InCameraLocation,int32 InAlignmentAxis)
```

AST · строки 62–85

```
64 Объявляет — int32 LowestActorIndex = GetLowestAxisActor(InActorLocations, InAlignmentAxis);
67 Объявляет — const double LowestAxisValue = InActorLocations[LowestActorIndex][InAlignmentAxis];
70 Объявляет — static constexpr bool bIsLowestAxisValue = true;
72 Если (LowestAxisValue < 0)
74   Записывает в LowestActorIndex значение GetHighestTangentAngleActorIndex(InActorLocations, InCameraLocation, LowestActorIndex, bIsLowestAxisValue, InAlignmentAxis)
76 Иначе
79   Если (LowestAxisValue != 0)
81     Записывает в LowestActorIndex значение GetLowestTangentAngleActorIndex(InActorLocations, InCameraLocation, LowestActorIndex, bIsLowestAxisValue, InAlignmentAxis)
84 Возвращает LowestActorIndex
```

<a id="sym-830693"></a>

## FAvaEditorTestUtils::GetHighestAxisActorForCamera

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 87 · function

```
int32 FAvaEditorTestUtils::GetHighestAxisActorForCamera(const TArray<FVector> & InActorLocations,const FVector & InCameraLocation,int32 InAlignmentAxis)
```

AST · строки 87–111

```
89 Объявляет — int32 HighestAxisActorIndex = GetHighestAxisActor(InActorLocations, InAlignmentAxis);
92 Объявляет — const double HighestYValue = InActorLocations[HighestAxisActorIndex][InAlignmentAxis];
95 Объявляет — static constexpr bool bIsLowestAxisValue = false;
97 Если (HighestYValue > 0)
99   Записывает в HighestAxisActorIndex значение GetHighestTangentAngleActorIndex(InActorLocations, InCameraLocation, HighestAxisActorIndex, bIsLowestAxisValue, InAlignmentAxis)
101 Иначе
104   Если (HighestYValue != 0)
106     Записывает в HighestAxisActorIndex значение GetLowestTangentAngleActorIndex(InActorLocations, InCameraLocation, HighestAxisActorIndex, bIsLowestAxisValue, InAlignmentAxis)
110 Возвращает HighestAxisActorIndex
```

<a id="sym-830694"></a>

## FAvaEditorTestUtils::GetLowestAxisActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 113 · function

```
int32 FAvaEditorTestUtils::GetLowestAxisActor(const TArray<FVector> & InActorLocations,int32 InAlignmentAxis)
```

AST · строки 113–134

```
115 Объявляет — int32 LowestActorIndex = 0;
117 Если (!ensureMsgf(!InActorLocations.IsEmpty(), TEXT("No actor locations passed in.")))
119   Возвращает LowestActorIndex
122 Объявляет — double LowestAxisValue = InActorLocations[0][InAlignmentAxis];
124 Цикл — for (int32 LocationIndex = 0; LocationIndex < InActorLocations.Num(); LocationIndex++)
126   Если (InActorLocations[LocationIndex][InAlignmentAxis] < LowestAxisValue)
128     Записывает в LowestAxisValue значение InActorLocations[LocationIndex][InAlignmentAxis]
129     Записывает в LowestActorIndex значение LocationIndex
133 Возвращает LowestActorIndex
```

<a id="sym-830695"></a>

## FAvaEditorTestUtils::GetHighestAxisActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 136 · function

```
int32 FAvaEditorTestUtils::GetHighestAxisActor(const TArray<FVector> & InActorLocations,int32 InAlignmentAxis)
```

AST · строки 136–158

```
138 Объявляет — int32 HighestAxisActorIndex = 0;
140 Если (!ensureMsgf(!InActorLocations.IsEmpty(), TEXT("No actor locations passed in.")))
142   Возвращает HighestAxisActorIndex
145 Объявляет — double HighestYValue = InActorLocations[0][InAlignmentAxis];
148 Цикл — for (int32 LocationIndex = 0; LocationIndex < InActorLocations.Num(); LocationIndex++)
150   Если (InActorLocations[LocationIndex][InAlignmentAxis] > HighestYValue)
152     Записывает в HighestYValue значение InActorLocations[LocationIndex][InAlignmentAxis]
153     Записывает в HighestAxisActorIndex значение LocationIndex
157 Возвращает HighestAxisActorIndex
```

<a id="sym-830696"></a>

## FAvaEditorTestUtils::GetCenterAnchorLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 160 · function

```
FVector FAvaEditorTestUtils::GetCenterAnchorLocation(const TArray<FVector> & InActorLocations,const FVector & InCameraLocation,int32 InAlignmentAxis)
```

AST с фрагментами · строки 160–188

```
163 Объявляет — const int32 LowestActorIndex = GetLowestAxisActorForCamera(InActorLocations, InCameraLocation, InAlignmentAxis);
164 Объявляет — const int32 HighestActorIndex = GetHighestAxisActorForCamera(InActorLocations, InCameraLocation, InAlignmentAxis);
166 Объявляет — const double LowestTangentAngle = CalculateTangentAngle(InCameraLocation.X, InActorLocations[LowestActorIndex], InAlignmentAxis);
167 Объявляет — const double LowestEdgeXValue = InCameraLocation.X - InActorLocations[HighestActorIndex].X;
168 Объявляет — const double CorrespondingEdgeAxisBelow = LowestTangentAngle * LowestEdgeXValue;
169 Объявляет — const double CenterValue = (CorrespondingEdgeAxisBelow + InActorLocations[HighestActorIndex][InAlignmentAxis]) / 2;
170 Объявляет — FVector ResultLocation;
172 Выбор ветви — switch (InAlignmentAxis)
175   Ветка 1
175     Записывает в ResultLocation значение FVector(InActorLocations[HighestActorIndex].X, CenterValue, InActorLocations[HighestActorIndex].Z)
176     Выходит из ближайшего цикла или switch — break;
179   Ветка 2
179     Записывает в ResultLocation значение FVector(InActorLocations[HighestActorIndex].X, InActorLocations[HighestActorIndex].Y, CenterValue)
180     Выходит из ближайшего цикла или switch — break;
183   Ветка default
183     Вызывает checkNoEntry()
187 Возвращает ResultLocation
```

<a id="sym-830697"></a>

## FAvaEditorTestUtils::GetExpectedAxisValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 190 · function

```
double FAvaEditorTestUtils::GetExpectedAxisValue(const FVector & InAnchorActorLocation,const FVector & InTargetActorLocation,double InCameraLocationX,int32 InAlignmentAxis)
```

AST · строки 190–199

```
193 Объявляет — const double AnchorAdjacentX = InCameraLocationX - InAnchorActorLocation.X;
194 Объявляет — const double AnchorOppositeValue = InAnchorActorLocation[InAlignmentAxis];
195 Объявляет — const double ResultAdjacentX = InCameraLocationX - InTargetActorLocation.X;
196 Объявляет — const double ResultOppositeValue = (AnchorOppositeValue / AnchorAdjacentX) * ResultAdjacentX;
198 Возвращает ResultOppositeValue
```

<a id="sym-830698"></a>

## FAvaEditorTestUtils::GetRandomValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 201 · function

```
double FAvaEditorTestUtils::GetRandomValue(int32 InMinValue,int32 InMaxValue)
```

Возвращает результат FMath::RandRange с аргументами InMinValue, InMaxValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает FMath::RandRange(InMinValue, InMaxValue)
```

<a id="sym-830699"></a>

## FAvaEditorTestUtils::CalculateTangentAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 206 · function

```
double FAvaEditorTestUtils::CalculateTangentAngle(double InCameraDepthLocation,const FVector & InActorLocation,int32 InAlignmentAxis)
```

AST · строки 206–214

```
209 Объявляет — const double AdjacentX = InCameraDepthLocation - InActorLocation.X;
210 Объявляет — const double OppositeValue = InActorLocation[InAlignmentAxis];
211 Объявляет — const double TangentAngle = OppositeValue / AdjacentX;
213 Возвращает TangentAngle
```

<a id="sym-830700"></a>

## FAvaEditorTestUtils::GetHighestTangentAngleActorIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 216 · function

```
int32 FAvaEditorTestUtils::GetHighestTangentAngleActorIndex(const TArray<FVector> & InActorLocations,const FVector & InCameraLocation,int32 InEdgeActorIndex,bool bInIsLowestAxisValue,int32 InAlignmentAxis)
```

AST · строки 216–246

```
218 Объявляет — int32 ResultIndex = InEdgeActorIndex;
219 Объявляет — double BiggestTangentAngle = CalculateTangentAngle(InCameraLocation.X, InActorLocations[InEdgeActorIndex], InAlignmentAxis);
220 Объявляет — bool bSteerHighOrLowValue;
223 Цикл — for (int32 LocationIndex = 0; LocationIndex < InActorLocations.Num(); LocationIndex++)
225   Если (bInIsLowestAxisValue)
228     Записывает в bSteerHighOrLowValue значение InActorLocations[LocationIndex][InAlignmentAxis] < 0
230   Иначе
233     Записывает в bSteerHighOrLowValue значение InActorLocations[LocationIndex][InAlignmentAxis] > 0
236   Объявляет — const double TangentAngle = CalculateTangentAngle(InCameraLocation.X, InActorLocations[LocationIndex], InAlignmentAxis);
238   Если (bSteerHighOrLowValue && FMath::Abs(TangentAngle) >= FMath::Abs(BiggestTangentAngle))
240     Записывает в BiggestTangentAngle значение TangentAngle
241     Записывает в ResultIndex значение LocationIndex
245 Возвращает ResultIndex
```

<a id="sym-830701"></a>

## FAvaEditorTestUtils::GetLowestTangentAngleActorIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Tests/Framework/AvaEditorTestUtils.cpp, строка 248 · function

```
int32 FAvaEditorTestUtils::GetLowestTangentAngleActorIndex(const TArray<FVector> & InActorLocations,const FVector & InCameraLocation,int32 InEdgeActorIndex,bool bInIsLowestAxisValue,int32 InAlignmentAxis)
```

AST · строки 248–278

```
250 Объявляет — int32 ResultIndex = InEdgeActorIndex;
251 Объявляет — double SmallestTangentAngle = CalculateTangentAngle(InCameraLocation.X, InActorLocations[InEdgeActorIndex], InAlignmentAxis);
252 Объявляет — bool bSteerHighOrLowValue;
255 Цикл — for (int32 LocationIndex = 0; LocationIndex < InActorLocations.Num(); LocationIndex++)
257   Если (bInIsLowestAxisValue)
260     Записывает в bSteerHighOrLowValue значение InActorLocations[LocationIndex][InAlignmentAxis] > 0
262   Иначе
265     Записывает в bSteerHighOrLowValue значение InActorLocations[LocationIndex][InAlignmentAxis] < 0
268   Объявляет — const double TangentAngle = CalculateTangentAngle(InCameraLocation.X, InActorLocations[LocationIndex], InAlignmentAxis);
270   Если (bSteerHighOrLowValue && FMath::Abs(TangentAngle) <= FMath::Abs(SmallestTangentAngle))
272     Записывает в SmallestTangentAngle значение TangentAngle
273     Записывает в ResultIndex значение LocationIndex
277 Возвращает ResultIndex
```

<a id="sym-830702"></a>

## UAvaTickerActorTool::UAvaTickerActorTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Ticker/AvaTickerActorTool.cpp, строка 8 · function

```
UAvaTickerActorTool::UAvaTickerActorTool()
```

AST · строки 8–11

```
10 Записывает в ActorClass значение AAvaTickerActor::StaticClass()
```

<a id="sym-830703"></a>

## UAvaTickerActorTool::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Ticker/AvaTickerActorTool.cpp, строка 13 · function

```
void UAvaTickerActorTool::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 13–21

```
15 Вызывает Super::OnRegisterTool(InAITModule)
17 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
18 Записывает в ToolParameters.UICommand значение FAvaEditorCommands::Get().TickerTool
20 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryNameActor, MoveTemp(ToolParameters))
```

<a id="sym-830704"></a>

## UAvaTickerActorTool::UAvaTickerActorTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Ticker/AvaTickerActorTool.h, строка 14 · prototype

```
UAvaTickerActorTool::UAvaTickerActorTool()
```

[Разбор связанной реализации](symbols-0831.md#sym-830702)

<a id="sym-830705"></a>

## UAvaTickerActorTool::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Ticker/AvaTickerActorTool.h, строка 17 · prototype

```
void UAvaTickerActorTool::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0831.md#sym-830703)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-830706"></a>

## UE::AvaEditor::Private::AddSceneTypeCondition

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 37 · function

```
void UE::AvaEditor::Private::AddSceneTypeCondition(UStateTreeState & InState,EAvaTransitionComparisonResult InComparisonType)
```

AST · строки 37–45

```
39 Объявляет — TStateTreeEditorNode<FAvaTransitionSceneMatchCondition>& ConditionNode = InState.AddEnterCondition<FAvaTransitionSceneMatchCondition>();
41 Объявляет — FAvaTransitionSceneMatchCondition::FInstanceDataType& Condition = ConditionNode.GetInstanceData();
43 Записывает в Condition.SceneComparisonType значение InComparisonType
44 Записывает в ConditionNode.ExpressionOperand значение EStateTreeExpressionOperand::Or
```

<a id="sym-830707"></a>

## UE::AvaEditor::Private::AddTransitionCondition

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 47 · function

```
void UE::AvaEditor::Private::AddTransitionCondition(UStateTreeState & InState,EAvaTransitionType InTransitionType)
```

AST · строки 47–51

```
49 Объявляет — FAvaTransitionTypeMatchCondition::FInstanceDataType& Condition = InState.AddEnterCondition<FAvaTransitionTypeMatchCondition>().GetInstanceData();
50 Записывает в Condition.TransitionType значение InTransitionType
```

<a id="sym-830708"></a>

## UE::AvaEditor::Private::SetStateCompletedResult

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 53 · function

```
void UE::AvaEditor::Private::SetStateCompletedResult(UStateTreeState & InState,EStateTreeTransitionType InStateTransitionType)
```

AST · строки 53–57

```
55 Вызывает InState.Transitions.Empty(1)
56 Вызывает InState.AddTransition(EStateTreeTransitionTrigger::OnStateCompleted, InStateTransitionType)
```

<a id="sym-830709"></a>

## UE::AvaEditor::Private::AddPlayTask

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 59 · function

```
FAvaSequencePlayParams & UE::AvaEditor::Private::AddPlayTask(UStateTreeState & InState,const FAvaTagHandle & InSequenceTag)
```

Границы Ctags · строки 59–68

```
61 Объявляет — FAvaTransitionPlaySequenceTask::FInstanceDataType& PlayTask = InState.AddTask<FAvaTransitionPlaySequenceTask>().GetInstanceData();
63 Записывает в PlayTask.QueryType значение EAvaTransitionSequenceQueryType::Tag
64 Записывает в PlayTask.SequenceTag значение InSequenceTag
65 Записывает в PlayTask.WaitType значение EAvaTransitionSequenceWaitType::WaitUntilStop
67 Возвращает PlayTask.PlaySettings
```

<a id="sym-830710"></a>

## FAvaTransitionExtension::StaticStartup

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 75 · function

```
void FAvaTransitionExtension::StaticStartup()
```

AST · строки 75–95

```
77 Вызывает RundownExtension.Startup()
79 Объявляет — IRemoteControlUIModule& RemoteControlUIModule = IRemoteControlUIModule::Get();
81 Записывает в PropertyFilterHandle значение RemoteControlUIModule.AddPropertyFilter(FOnDisplayExposeIcon::CreateLambda( [](const FRCExposesPropertyArgs& InPropertyArgs)->bool { if (InPropertyArgs.PropertyHandle.IsValid()) { if (const UClass* BaseClass = InPropertyArgs.PropertyHandle->GetOuterBaseClass()) { // filter out any property coming from State Tree return !BaseClass->IsChildOf<UStateTreeEditorData>() && !BaseClass->IsChildOf<UStateTreeState>(); } } return true; }))
```

<a id="sym-830711"></a>

## FAvaTransitionExtension::StaticStartup::__anon12306af30102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 83 · function

```
bool FAvaTransitionExtension::StaticStartup::__anon12306af30102(const FRCExposesPropertyArgs& InPropertyArgs)
```

Лямбда AST · строки 83–94

```
82 Захват лямбды — []
84 Если (InPropertyArgs.PropertyHandle.IsValid())
86   Если (const UClass* BaseClass = InPropertyArgs.PropertyHandle->GetOuterBaseClass())
89     Возвращает !BaseClass->IsChildOf<UStateTreeEditorData>() && !BaseClass->IsChildOf<UStateTreeState>()
93 Возвращает true
```

<a id="sym-830712"></a>

## FAvaTransitionExtension::StaticShutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 97 · function

```
void FAvaTransitionExtension::StaticShutdown()
```

AST · строки 97–106

```
99 Вызывает RundownExtension.Shutdown()
101 Если (IRemoteControlUIModule* RemoteControlUIModule = FModuleManager::Get().GetModulePtr<IRemoteControlUIModule>(TEXT("RemoteControlUI")))
103   Вызывает RemoteControlUIModule->RemovePropertyFilter(PropertyFilterHandle)
104   Вызывает PropertyFilterHandle.Reset()
```

<a id="sym-830713"></a>

## FAvaTransitionExtension::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 108 · function

```
void FAvaTransitionExtension::Construct(const TSharedRef<IAvaEditor> & InEditor)
```

AST · строки 108–114

```
110 Вызывает FAvaEditorExtension::Construct(InEditor)
112 Вызывает IAvaTransitionEditorModule::Get().GetOnBuildDefaultTransitionTree() .BindSP(this, &FAvaTransitionExtension::BuildDefaultTransitionTree)
```

<a id="sym-830714"></a>

## FAvaTransitionExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 116 · function

```
void FAvaTransitionExtension::Activate()
```

AST · строки 116–126

```
118 Если (UWorld* const World = GetWorld())
120   Если (UAvaTransitionSubsystem* TransitionSubsystem = World->GetSubsystem<UAvaTransitionSubsystem>())
123     Вызывает TransitionSubsystem->GetOrCreateTransitionBehavior()
```

<a id="sym-830715"></a>

## FAvaTransitionExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 128 · function

```
void FAvaTransitionExtension::Deactivate()
```

Передаёт управление CloseTransitionEditor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает CloseTransitionEditor()
```

<a id="sym-830716"></a>

## FAvaTransitionExtension::GetCategoryName

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 133 · function

```
FName FAvaTransitionExtension::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "TransitionLogic". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает TEXT("TransitionLogic")
```

<a id="sym-830717"></a>

## FAvaTransitionExtension::ExtendSettingsCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 138 · function

```
void FAvaTransitionExtension::ExtendSettingsCategory(IDetailCategoryBuilder & InCategoryBuilder)
```

AST · строки 138–152

```
140 Если (IAvaTransitionBehavior* TransitionBehavior = GetTransitionBehavior())
142   Объявляет — const TArray<UObject*> TransitionBehaviorObjects = { &TransitionBehavior->AsUObject() };
144   Вызывает InCategoryBuilder.SetDisplayName(LOCTEXT("CategoryDisplayName", "Transition Logic"))
146   Вызывает TransitionBehavior->ForEachDetailsEditableProperty( [&InCategoryBuilder, &TransitionBehaviorObjects](const IAvaTransitionBehavior::FPropertyContext& InPropertyContext) { InCategoryBuilder.AddExternalObjectProperty(TransitionBehaviorObjects, InPropertyContext.Name); })
```

<a id="sym-830718"></a>

## FAvaTransitionExtension::ExtendSettingsCategory::__anon12306af30202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 148 · function

```
FAvaTransitionExtension::ExtendSettingsCategory::__anon12306af30202(const IAvaTransitionBehavior::FPropertyContext& InPropertyContext)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [&InCategoryBuilder, &TransitionBehaviorObjects]
149 Вызывает InCategoryBuilder.AddExternalObjectProperty(TransitionBehaviorObjects, InPropertyContext.Name)
```

<a id="sym-830719"></a>

## FAvaTransitionExtension::OnSceneObjectCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 154 · function

```
void FAvaTransitionExtension::OnSceneObjectCreated(UObject * InSceneObject)
```

AST · строки 154–215

```
156 Объявляет — const UAvaTransitionEditorSettings* TransitionEditorSettings = GetDefault<UAvaTransitionEditorSettings>();
157 Если (!TransitionEditorSettings || !TransitionEditorSettings->ShouldCreateTransitionLogicDefaultScene())
159   Завершает вызов без значения
162 Объявляет — UWorld* const World = GetWorld();
163 Если (!World)
165   Завершает вызов без значения
168 Объявляет — UAvaTransitionSubsystem* const TransitionSubsystem = World->GetSubsystem<UAvaTransitionSubsystem>();
169 Если (!TransitionSubsystem)
171   Завершает вызов без значения
174 Объявляет — IAvaTransitionBehavior* const TransitionBehavior = TransitionSubsystem->GetOrCreateTransitionBehavior();
175 Если (!TransitionBehavior)
177   Завершает вызов без значения
181 Вызывает TransitionBehavior->SetEnabled(true)
182 Вызывает TransitionBehavior->SetInstancingMode(EAvaTransitionInstancingMode::Reuse)
185 Объявляет — FActorSpawnParameters SpawnParameters;
186 Записывает в SpawnParameters.InitialActorLabel значение TEXT("Layer 1 Content")
187 Объявляет — AAvaNullActor* const Layer1Actor = World->SpawnActor<AAvaNullActor>(SpawnParameters);
190 Объявляет — UActorModifierCoreStack* ModifierStack;
191 Если (UActorModifierCoreLibrary::FindModifierStack(Layer1Actor, ModifierStack, /*bCreateIfNone*/true))
193   Объявляет — constexpr const TCHAR* SubLayerModifierClassPath = TEXT("/Avalanche/TransitionLogic/SubLayer/BP_SubLayerModifier.BP_SubLayerModifier_C");
195   Объявляет — FActorModifierCoreInsertOperation InsertOperation;
196   Записывает в InsertOperation.ModifierClass значение StaticLoadClass(UActorModifierCoreBase::StaticClass(), nullptr, SubLayerModifierClassPath)
198   Объявляет — UActorModifierCoreBase* Modifier;
199   Если (UActorModifierCoreLibrary::InsertModifier(ModifierStack, InsertOperation, Modifier))
201     Объявляет — auto SetSequenceName = [Modifier, ModifierClass = InsertOperation.ModifierClass](FName InPropertyName, FAvaSequenceName InSequenceName) { FStructProperty* const StructProperty = CastField<FStructProperty>(ModifierClass->FindPropertyByName(InPropertyName)); if (StructProperty && StructProperty->Struct == FAvaSequenceName::StaticStruct()) { StructProperty->SetValue_InContainer(Modifier, &InSequenceName); } };
211     Вызывает SetSequenceName(TEXT("Change In Sequence"), FAvaSequenceName(UAvaSequencerSettings::DefaultChangeInName))
212     Вызывает SetSequenceName(TEXT("Change Out Sequence"), FAvaSequenceName(UAvaSequencerSettings::DefaultChangeOutName))
```

<a id="sym-830720"></a>

## FAvaTransitionExtension::OnSceneObjectCreated::__anon12306af30302

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 203 · function

```
FAvaTransitionExtension::OnSceneObjectCreated::__anon12306af30302(FName InPropertyName, FAvaSequenceName InSequenceName)
```

Лямбда AST · строки 203–209

```
202 Захват лямбды — [Modifier, ModifierClass = InsertOperation.ModifierClass]
204 Объявляет — FStructProperty* const StructProperty = CastField<FStructProperty>(ModifierClass->FindPropertyByName(InPropertyName));
205 Если (StructProperty && StructProperty->Struct == FAvaSequenceName::StaticStruct())
207   Вызывает StructProperty->SetValue_InContainer(Modifier, &InSequenceName)
```

<a id="sym-830721"></a>

## FAvaTransitionExtension::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 217 · function

```
void FAvaTransitionExtension::ExtendToolbarMenu(UToolMenu & InMenu)
```

AST · строки 217–238

```
219 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(DefaultSectionName);
221 Объявляет — FSlateIcon TransitionTreeIcon = FSlateIconFinder::FindCustomIconForClass(UAvaTransitionTree::StaticClass(), TEXT("ClassThumbnail"));
223 Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton(TEXT("TransitionLogicButton") , FExecuteAction::CreateSP(this, &FAvaTransitionExtension::OpenTransitionEditor) , LOCTEXT("TransitionLogicLabel", "Transition Logic") , LOCTEXT("TransitionLogicTooltip", "Opens the Transition Logic Editor for the given Scene") , TransitionTreeIcon));
229 Записывает в Entry.StyleNameOverride значение TEXT("CalloutToolbar")
231 Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton(TEXT("TransitionLogicComboButton") , FUIAction() , FNewToolMenuDelegate::CreateSP(this, &FAvaTransitionExtension::GenerateTransitionLogicOptions) , LOCTEXT("TransitionLogicOptionsLabel", "Transition Logic Options") , LOCTEXT("TransitionLogicOptionsTooltip", "Transition Logic Options") , TransitionTreeIcon , /*bSimpleComboBox*/true))
```

<a id="sym-830722"></a>

## FAvaTransitionExtension::ExtendCreateSceneOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 240 · function

```
void FAvaTransitionExtension::ExtendCreateSceneOptions(UToolMenu * InMenu)
```

AST · строки 240–269

```
242 Объявляет — auto ToggleCreateTLDefaultScene = []()->void { if (UAvaTransitionEditorSettings* TransitionEditorSettings = GetMutableDefault<UAvaTransitionEditorSettings>()) { FScopedTransaction Transaction(LOCTEXT("ToggleTransitionTreeEnabled", "Toggle Transition Tree Enabled")); TransitionEditorSettings->Modify(); TransitionEditorSettings->ToggleCreateTransitionLogicDefaultScene(); TransitionEditorSettings->SaveConfig(); } };
253 Объявляет — auto ShouldCreateTLDefaultScene = []()->bool { const UAvaTransitionEditorSettings* TransitionEditorSettings = GetDefault<UAvaTransitionEditorSettings>(); return TransitionEditorSettings && TransitionEditorSettings->ShouldCreateTransitionLogicDefaultScene(); };
259 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(DefaultSectionName);
261 Вызывает Section.AddMenuEntry(TEXT("CreateTransitionLogicDefaultScene") , LOCTEXT("CreateTransitionLogicDefaultSceneLabel", "Create Transition Logic Default Scene") , LOCTEXT("CreateTransitionLogicDefaultSceneTooltip", "Determines whether to create the default setup for Transition Logic when creating the Motion Design Scene") , TAttribute<FSlateIcon>() , FUIAction(FExecuteAction::CreateLambda(ToggleCreateTLDefaultScene) , FCanExecuteAction() , FIsActionChecked::CreateLambda(ShouldCreateTLDefaultScene)) , EUserInterfaceActionType::ToggleButton)
```

<a id="sym-830723"></a>

## FAvaTransitionExtension::ExtendCreateSceneOptions::__anon12306af30402

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 243 · function

```
void FAvaTransitionExtension::ExtendCreateSceneOptions::__anon12306af30402()
```

Лямбда AST · строки 243–251

```
242 Захват лямбды — []
244 Если (UAvaTransitionEditorSettings* TransitionEditorSettings = GetMutableDefault<UAvaTransitionEditorSettings>())
246   Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleTransitionTreeEnabled", "Toggle Transition Tree Enabled"));
247   Вызывает TransitionEditorSettings->Modify()
248   Вызывает TransitionEditorSettings->ToggleCreateTransitionLogicDefaultScene()
249   Вызывает TransitionEditorSettings->SaveConfig()
```

<a id="sym-830724"></a>

## FAvaTransitionExtension::ExtendCreateSceneOptions::__anon12306af30502

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 254 · function

```
bool FAvaTransitionExtension::ExtendCreateSceneOptions::__anon12306af30502()
```

Лямбда AST · строки 254–257

```
253 Захват лямбды — []
255 Объявляет — const UAvaTransitionEditorSettings* TransitionEditorSettings = GetDefault<UAvaTransitionEditorSettings>();
256 Возвращает TransitionEditorSettings && TransitionEditorSettings->ShouldCreateTransitionLogicDefaultScene()
```

<a id="sym-830725"></a>

## FAvaTransitionExtension::GetTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 271 · function

```
IAvaTransitionBehavior * FAvaTransitionExtension::GetTransitionBehavior() const
```

AST · строки 271–278

```
273 Если (UAvaTransitionSubsystem* TransitionSubsystem = FAvaWorldSubsystemUtils::GetWorldSubsystem<UAvaTransitionSubsystem>(this))
275   Возвращает TransitionSubsystem->GetTransitionBehavior()
277 Возвращает nullptr
```

<a id="sym-830726"></a>

## FAvaTransitionExtension::BuildDefaultTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 280 · function

```
void FAvaTransitionExtension::BuildDefaultTransitionTree(UAvaTransitionTreeEditorData & InTreeEditorData)
```

AST · строки 280–346

```
282 Объявляет — using namespace UE::AvaEditor::Private;
284 Объявляет — UStateTreeState& RootState = InTreeEditorData.AddRootState();
285 Вызывает SetStateCompletedResult(RootState, EStateTreeTransitionType::Succeeded)
287 Объявляет — const FAvaSequenceDefaultTags& DefaultTags = FAvaSequenceDefaultTags::Get();
291 Объявляет — UStateTreeState& State = RootState.AddChildState(TEXT("Same scene transition"));
292 Вызывает AddSceneTypeCondition(State, EAvaTransitionComparisonResult::Same)
294 Объявляет — const FAvaTagHandle ChangeTag = DefaultTags.Change.MakeTagHandle();
295 Объявляет — const FAvaSequenceTime MarkTime = FAvaSequenceTime(TEXT("A"));
299 Объявляет — UStateTreeState& ChangeOut = State.AddChildState(TEXT("Change Out"));
300 Вызывает AddTransitionCondition(ChangeOut , EAvaTransitionType::Out)
301 Вызывает SetStateCompletedResult(ChangeOut, EStateTreeTransitionType::Succeeded)
303 Объявляет — FAvaSequencePlayParams& PlaySettings = AddPlayTask(ChangeOut, ChangeTag);
304 Записывает в PlaySettings.Start.bHasTimeConstraint значение false
305 Записывает в PlaySettings.End значение MarkTime
310 Объявляет — UStateTreeState& ChangeIn = State.AddChildState(TEXT("Change In"));
311 Вызывает AddTransitionCondition(ChangeIn , EAvaTransitionType::In)
313 Объявляет — UStateTreeState& WaitState = ChangeIn.AddChildState(TEXT("Wait for change out"));
314 Вызывает SetStateCompletedResult(WaitState, EStateTreeTransitionType::NextSelectableState)
316 Объявляет — FAvaTransitionWaitForLayerTask::FInstanceDataType& WaitTask = WaitState.AddTask<FAvaTransitionWaitForLayerTask>().GetInstanceData();
317 Записывает в WaitTask.LayerType значение EAvaTransitionLayerCompareType::Same
319 Объявляет — UStateTreeState& PlayChangeInState = ChangeIn.AddChildState(TEXT("Play change in"));
320 Вызывает SetStateCompletedResult(PlayChangeInState, EStateTreeTransitionType::Succeeded)
322 Объявляет — FAvaSequencePlayParams& PlaySettings = AddPlayTask(PlayChangeInState, ChangeTag);
323 Записывает в PlaySettings.Start значение MarkTime
324 Записывает в PlaySettings.End.bHasTimeConstraint значение false
330 Объявляет — UStateTreeState& State = RootState.AddChildState(TEXT("Different or no scene transition"));
331 Вызывает AddSceneTypeCondition(State, EAvaTransitionComparisonResult::Different)
332 Вызывает AddSceneTypeCondition(State, EAvaTransitionComparisonResult::None)
335 Объявляет — UStateTreeState& Out = State.AddChildState(TEXT("Out"));
336 Вызывает AddTransitionCondition(Out , EAvaTransitionType::Out)
337 Вызывает SetStateCompletedResult(Out, EStateTreeTransitionType::Succeeded)
338 Вызывает AddPlayTask(Out, DefaultTags.Out.MakeTagHandle())
341 Объявляет — UStateTreeState& In = State.AddChildState(TEXT("In"));
342 Вызывает AddTransitionCondition(In , EAvaTransitionType::In)
343 Вызывает SetStateCompletedResult(In, EStateTreeTransitionType::Succeeded)
344 Вызывает AddPlayTask(In, DefaultTags.In.MakeTagHandle())
```

<a id="sym-830727"></a>

## FAvaTransitionExtension::OpenTransitionEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 348 · function

```
void FAvaTransitionExtension::OpenTransitionEditor()
```

AST · строки 348–356

```
350 Если (const IAvaTransitionBehavior* TransitionBehavior = GetTransitionBehavior())
352   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
353   Вызывает check(AssetEditorSubsystem)
354   Вызывает AssetEditorSubsystem->OpenEditorForAsset(TransitionBehavior->GetTransitionTree())
```

<a id="sym-830728"></a>

## FAvaTransitionExtension::CloseTransitionEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 358 · function

```
void FAvaTransitionExtension::CloseTransitionEditor()
```

AST · строки 358–367

```
360 Если (const IAvaTransitionBehavior* TransitionBehavior = GetTransitionBehavior())
362   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
364     Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(TransitionBehavior->GetTransitionTree())
```

<a id="sym-830729"></a>

## FAvaTransitionExtension::GenerateTransitionLogicOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.cpp, строка 369 · function

```
void FAvaTransitionExtension::GenerateTransitionLogicOptions(UToolMenu * InMenu)
```

AST · строки 369–375

```
371 Если (IAvaTransitionEditorModule::IsLoaded())
373   Вызывает IAvaTransitionEditorModule::Get().GenerateTransitionTreeOptionsMenu(InMenu, GetTransitionBehavior())
```

<a id="sym-830730"></a>

## FAvaTransitionExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 15 · prototype

```
FAvaTransitionExtension::UE_AVA_INHERITS(FAvaTransitionExtension,FAvaEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830731"></a>

## FAvaTransitionExtension::StaticStartup

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 17 · prototype

```
void FAvaTransitionExtension::StaticStartup()
```

[Разбор связанной реализации](symbols-0831.md#sym-830710)

<a id="sym-830732"></a>

## FAvaTransitionExtension::StaticShutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 18 · prototype

```
void FAvaTransitionExtension::StaticShutdown()
```

[Разбор связанной реализации](symbols-0831.md#sym-830712)

<a id="sym-830733"></a>

## FAvaTransitionExtension::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 21 · prototype

```
void FAvaTransitionExtension::Construct(const TSharedRef<IAvaEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0831.md#sym-830713)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-830734"></a>

## FAvaTransitionExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 22 · prototype

```
void FAvaTransitionExtension::Activate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830714)

<a id="sym-830735"></a>

## FAvaTransitionExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 23 · prototype

```
void FAvaTransitionExtension::Deactivate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830715)

<a id="sym-830736"></a>

## FAvaTransitionExtension::GetCategoryName

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 24 · prototype

```
FName FAvaTransitionExtension::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830716)

<a id="sym-830737"></a>

## FAvaTransitionExtension::ExtendSettingsCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 25 · prototype

```
void FAvaTransitionExtension::ExtendSettingsCategory(IDetailCategoryBuilder & InCategoryBuilder)
```

[Разбор связанной реализации](symbols-0831.md#sym-830717)

<a id="sym-830738"></a>

## FAvaTransitionExtension::OnSceneObjectCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 26 · prototype

```
void FAvaTransitionExtension::OnSceneObjectCreated(UObject * InSceneObject)
```

[Разбор связанной реализации](symbols-0831.md#sym-830719)

<a id="sym-830739"></a>

## FAvaTransitionExtension::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 27 · prototype

```
void FAvaTransitionExtension::ExtendToolbarMenu(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830721)

<a id="sym-830740"></a>

## FAvaTransitionExtension::ExtendCreateSceneOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 28 · prototype

```
void FAvaTransitionExtension::ExtendCreateSceneOptions(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830722)

<a id="sym-830741"></a>

## FAvaTransitionExtension::GetTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 32 · prototype

```
IAvaTransitionBehavior * FAvaTransitionExtension::GetTransitionBehavior() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830725)

<a id="sym-830742"></a>

## FAvaTransitionExtension::BuildDefaultTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 34 · prototype

```
void FAvaTransitionExtension::BuildDefaultTransitionTree(UAvaTransitionTreeEditorData & InTreeEditorData)
```

[Разбор связанной реализации](symbols-0831.md#sym-830726)

<a id="sym-830743"></a>

## FAvaTransitionExtension::OpenTransitionEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 36 · prototype

```
void FAvaTransitionExtension::OpenTransitionEditor()
```

[Разбор связанной реализации](symbols-0831.md#sym-830727)

<a id="sym-830744"></a>

## FAvaTransitionExtension::CloseTransitionEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 38 · prototype

```
void FAvaTransitionExtension::CloseTransitionEditor()
```

[Разбор связанной реализации](symbols-0831.md#sym-830728)

<a id="sym-830745"></a>

## FAvaTransitionExtension::GenerateTransitionLogicOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionExtension.h, строка 40 · prototype

```
void FAvaTransitionExtension::GenerateTransitionLogicOptions(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830729)

<a id="sym-830746"></a>

## FAvaTransitionRundownExtension::FAvaTransitionRundownExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.cpp, строка 20 · function

```
FAvaTransitionRundownExtension::FAvaTransitionRundownExtension()
```

AST · строки 20–23

```
21 Инициализирует — : ExtensionSectionName(TEXT("AvaTransitionRundownExtension"))
22 Пустое тело функции.
```

<a id="sym-830747"></a>

## FAvaTransitionRundownExtension::~FAvaTransitionRundownExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.cpp, строка 25 · function

```
FAvaTransitionRundownExtension::~FAvaTransitionRundownExtension()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Shutdown()
```

<a id="sym-830748"></a>

## FAvaTransitionRundownExtension::Startup

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.cpp, строка 30 · function

```
void FAvaTransitionRundownExtension::Startup()
```

AST · строки 30–43

```
32 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
33 Вызывает check(ToolMenus)
35 Объявляет — UToolMenu* PageContextMenu = ToolMenus->ExtendMenu(IAvaMediaEditorModule::GetRundownPageMenuName());
36 Вызывает check(PageContextMenu)
38 Записывает в PageContextMenuWeak значение PageContextMenu
40 Вызывает PageContextMenu->AddDynamicSection(ExtensionSectionName , FNewToolMenuDelegate::CreateRaw(this, &FAvaTransitionRundownExtension::ExtendPageContextMenu) , FToolMenuInsert(TEXT("PageListOperations"), EToolMenuInsertType::After))
```

<a id="sym-830749"></a>

## FAvaTransitionRundownExtension::Shutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.cpp, строка 45 · function

```
void FAvaTransitionRundownExtension::Shutdown()
```

AST · строки 45–52

```
47 Если (UToolMenu* ToolMenu = PageContextMenuWeak.Get())
49   Вызывает ToolMenu->RemoveSection(ExtensionSectionName)
50   Записывает в PageContextMenuWeak значение nullptr
```

<a id="sym-830750"></a>

## FAvaTransitionRundownExtension::ExtendPageContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.cpp, строка 54 · function

```
void FAvaTransitionRundownExtension::ExtendPageContextMenu(UToolMenu * InMenu)
```

AST · строки 54–79

```
56 Если (!InMenu)
58   Завершает вызов без значения
61 Объявляет — UAvaRundownPageContext* PageContext = InMenu->FindContext<UAvaRundownPageContext>();
62 Если (!PageContext)
64   Завершает вызов без значения
67 Объявляет — TWeakPtr<FAvaRundownEditor> PlaylistEditorWeak = PageContext->GetRundownEditor();
68 Если (!PlaylistEditorWeak.IsValid())
70   Завершает вызов без значения
73 Объявляет — FToolMenuSection& Section = InMenu->AddSection(TEXT("TransitionLogicSection"), LOCTEXT("TransitionLogicSectionLabel", "Transition Logic"));
74 Вызывает Section.AddMenuEntry(TEXT("OpenTransitionLogic") , LOCTEXT("OpenTransitionLogicLabel", "Open Transition Logic") , LOCTEXT("OpenTransitionLogicTooltip", "Opens the Transition Logic Editor for the selected pages") , FSlateIconFinder::FindIconForClass(UAvaTransitionTree::StaticClass()) , FExecuteAction::CreateRaw(this, &FAvaTransitionRundownExtension::OpenTransitionTree, PlaylistEditorWeak))
```

<a id="sym-830751"></a>

## FAvaTransitionRundownExtension::OpenTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.cpp, строка 81 · function

```
void FAvaTransitionRundownExtension::OpenTransitionTree(TWeakPtr<FAvaRundownEditor> InPlaylistEditorWeak)
```

AST · строки 81–120

```
83 Объявляет — TSharedPtr<FAvaRundownEditor> PlaylistEditor = InPlaylistEditorWeak.Pin();
84 Если (!PlaylistEditor.IsValid())
86   Вызывает UE_LOGF(LogAvaTransition, Warning, "Unable to open Transition Logic. Rundown Editor is invalid")
87   Завершает вызов без значения
90 Объявляет — UAvaRundown* Playlist = PlaylistEditor->GetRundown();
91 Если (!Playlist)
93   Вызывает UE_LOGF(LogAvaTransition, Warning, "Unable to open Transition Logic. Rundown is invalid")
94   Завершает вызов без значения
97 Объявляет — TConstArrayView<int32> SelectedPageIds = PlaylistEditor->GetSelectedPagesOnFocusedWidget();
98 Если (SelectedPageIds.IsEmpty())
100   Вызывает UE_LOGF(LogAvaTransition, Log, "Rundown '%ls' did not have selected pages on focused widget.", *Playlist->GetName())
101   Завершает вызов без значения
104 Объявляет — const FString PlaylistName = Playlist->GetName();
106 Перебор — for (int32 PageId : SelectedPageIds)
108   Объявляет — const FAvaRundownPage& Page = Playlist->GetPage(PageId);
109   Если (!Page.IsValidPage())
111     Завершает вызов без значения
114   Объявляет — TArray<FSoftObjectPath> PageAssetPaths = Page.GetAssetPaths(Playlist);
115   Перебор — for (const FSoftObjectPath& PageAssetPath : PageAssetPaths)
117     Вызывает OpenTransitionTree(PageAssetPath, *PlaylistName, PageId)
```

<a id="sym-830752"></a>

## FAvaTransitionRundownExtension::OpenTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.cpp, строка 122 · function

```
void FAvaTransitionRundownExtension::OpenTransitionTree(const FSoftObjectPath & InPageAssetPath,const TCHAR * InPlaylistName,int32 InPageId)
```

AST · строки 122–175

```
124 Если (!FAvaPlaybackUtils::IsMapAsset(InPageAssetPath.GetLongPackageName()))
126   Вызывает UE_LOGF(LogAvaTransition, Warning , "Page asset path '%ls' (Page Id: '%d', Rundown '%ls) is not a map asset and will not be processed" , *InPageAssetPath.ToString() , InPageId , InPlaylistName)
131   Завершает вызов без значения
134 Объявляет — UWorld* const World = Cast<UWorld>(InPageAssetPath.TryLoad());
135 Если (!World)
137   Вызывает UE_LOGF(LogAvaTransition, Warning , "World path '%ls' (Page Id: '%d', Rundown '%ls) did not load a valid world and will not be processed" , *InPageAssetPath.ToString() , InPageId , InPlaylistName)
142   Завершает вызов без значения
145 Объявляет — IAvaTransitionBehavior* TransitionBehavior = UAvaTransitionSubsystem::FindTransitionBehavior(World->PersistentLevel);
146 Если (!TransitionBehavior)
148   Вызывает UE_LOGF(LogAvaTransition, Warning , "World '%ls' (Page Id: '%d', Rundown '%ls) does not have a valid Transition Behavior" , *InPageAssetPath.ToString() , InPageId , InPlaylistName)
153   Завершает вызов без значения
156 Объявляет — UAvaTransitionTree* TransitionTree = TransitionBehavior->GetTransitionTree();
157 Если (!TransitionTree)
159   Вызывает UE_LOGF(LogAvaTransition, Warning , "Transition Behavior of World '%ls' (Page Id: '%d', Rundown '%ls) did not have a valid Transition Tree" , *InPageAssetPath.ToString() , InPageId , InPlaylistName)
164   Завершает вызов без значения
167 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
168 Вызывает check(AssetEditorSubsystem)
170 Вызывает AssetEditorSubsystem->OpenEditorForAsset(TransitionTree , EToolkitMode::Standalone , TSharedPtr<IToolkitHost>() , /*bShowProgressWindow*/true , EAssetTypeActivationOpenedMethod::View)
```

<a id="sym-830753"></a>

## FAvaTransitionRundownExtension::FAvaTransitionRundownExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.h, строка 15 · prototype

```
FAvaTransitionRundownExtension::FAvaTransitionRundownExtension()
```

[Разбор связанной реализации](symbols-0831.md#sym-830746)

<a id="sym-830754"></a>

## FAvaTransitionRundownExtension::~FAvaTransitionRundownExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.h, строка 17 · prototype

```
FAvaTransitionRundownExtension::~FAvaTransitionRundownExtension()
```

[Разбор связанной реализации](symbols-0831.md#sym-830747)

<a id="sym-830755"></a>

## FAvaTransitionRundownExtension::Startup

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.h, строка 19 · prototype

```
void FAvaTransitionRundownExtension::Startup()
```

[Разбор связанной реализации](symbols-0831.md#sym-830748)

<a id="sym-830756"></a>

## FAvaTransitionRundownExtension::Shutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.h, строка 21 · prototype

```
void FAvaTransitionRundownExtension::Shutdown()
```

[Разбор связанной реализации](symbols-0831.md#sym-830749)

<a id="sym-830757"></a>

## FAvaTransitionRundownExtension::ExtendPageContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.h, строка 24 · prototype

```
void FAvaTransitionRundownExtension::ExtendPageContextMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830750)

<a id="sym-830758"></a>

## FAvaTransitionRundownExtension::OpenTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.h, строка 26 · prototype

```
void FAvaTransitionRundownExtension::OpenTransitionTree(TWeakPtr<FAvaRundownEditor> InPlaylistEditorWeak)
```

[Разбор связанной реализации](symbols-0831.md#sym-830751)

<a id="sym-830759"></a>

## FAvaTransitionRundownExtension::OpenTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Transition/AvaTransitionRundownExtension.h, строка 28 · prototype

```
void FAvaTransitionRundownExtension::OpenTransitionTree(const FSoftObjectPath & InPageAssetPath,const TCHAR * InPlaylistName,int32 InPageId)
```

[Разбор связанной реализации](symbols-0831.md#sym-830752)

<a id="sym-830760"></a>

## UE::AvaEditor::Private::FixupInvalidFocusedLevelEditorViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 34 · function

```
void UE::AvaEditor::Private::FixupInvalidFocusedLevelEditorViewport()
```

AST · строки 34–94

```
36 Объявляет — const FLevelEditorModule* LevelEditorModule = FAvaLevelEditorUtils::GetLevelEditorModule();
37 Если (!LevelEditorModule)
39   Завершает вызов без значения
42 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetFirstLevelEditor();
43 Если (!LevelEditor.IsValid())
45   Завершает вызов без значения
48 Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
49 Если (Viewports.IsEmpty())
51   Завершает вызов без значения
54 Объявляет — const bool bHasValidFocusedViewport = Viewports.ContainsByPredicate( [FocusedViewportClient = LevelEditor->GetEditorModeManager().GetFocusedViewportClient()](const TSharedPtr<SLevelViewport>& InViewport) { return InViewport.IsValid() && InViewport->GetViewportClient().Get() == FocusedViewportClient; });
61 Если (bHasValidFocusedViewport)
63   Завершает вызов без значения
66 Объявляет — FEditorViewportClient* ViewportClientToFocus = nullptr;
69 Перебор — for (const TSharedPtr<SLevelViewport>& Viewport : Viewports)
71   Если (Viewport->IsVisible())
73     Объявляет — TSharedPtr<FEditorViewportClient> ViewportClient = Viewport->GetViewportClient();
74     Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(ViewportClient.Get());
76     Если (AvaViewportClient && AvaViewportClient->IsMotionDesignViewport())
78       Записывает в ViewportClientToFocus значение ViewportClient.Get()
79       Выходит из ближайшего цикла или switch — break;
85 Если (!ViewportClientToFocus)
87   Записывает в ViewportClientToFocus значение GCurrentLevelEditingViewportClient
90 Если (ensure(ViewportClientToFocus))
92   Вызывает ViewportClientToFocus->ReceivedFocus(ViewportClientToFocus->Viewport)
```

<a id="sym-830761"></a>

## UE::AvaEditor::Private::FixupInvalidFocusedLevelEditorViewport::__anonf88e5e750102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 56 · function

```
UE::AvaEditor::Private::FixupInvalidFocusedLevelEditorViewport::__anonf88e5e750102(const TSharedPtr<SLevelViewport>& InViewport)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [FocusedViewportClient = LevelEditor->GetEditorModeManager().GetFocusedViewportClient()]
57 Возвращает InViewport.IsValid() && InViewport->GetViewportClient().Get() == FocusedViewportClient
```

<a id="sym-830762"></a>

## FAvaLevelViewportExtension::~FAvaLevelViewportExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 97 · function

```
FAvaLevelViewportExtension::~FAvaLevelViewportExtension()
```

AST · строки 97–110

```
99 Если (FLevelEditorModule* LevelEditorModule = FAvaLevelEditorUtils::GetLevelEditorModule())
101   Вызывает LevelEditorModule->UnregisterViewportType(FAvaLevelViewportLayoutEntity::GetStaticType())
102   Если (OnMapChangedHandle.IsValid())
104     Вызывает LevelEditorModule->OnMapChanged().Remove(OnMapChangedHandle)
105     Вызывает OnMapChangedHandle.Reset()
109 Вызывает UnbindCameraCutDelegate()
```

<a id="sym-830763"></a>

## FAvaLevelViewportExtension::IsCameraCutEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 112 · function

```
bool FAvaLevelViewportExtension::IsCameraCutEnabled() const
```

AST · строки 112–126

```
114 Если (TSharedPtr<IAvaEditor> Editor = GetEditor())
116   Если (TSharedPtr<FAvaSequencerExtension> SequencerExtension = Editor->FindExtension<FAvaSequencerExtension>())
118     Если (TSharedPtr<ISequencer> Sequencer = SequencerExtension->GetSequencer())
120       Возвращает Sequencer->IsPerspectiveViewportCameraCutEnabled()
125 Возвращает false
```

<a id="sym-830764"></a>

## FAvaLevelViewportExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 128 · function

```
void FAvaLevelViewportExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 128–145

```
130 Вызывает FAvaViewportExtension::BindCommands(InCommandList)
132 Вызывает InCommandList->MapAction(FAvaEditorCommands::Get().SwitchViewports , FExecuteAction::CreateSP(this, &FAvaLevelViewportExtension::OnSwitchViewports))
135 Объявляет — const FAvaLevelViewportCommands& LevelViewportCommands = FAvaLevelViewportCommands::GetExternal();
137 Вызывает InCommandList->MapAction(LevelViewportCommands.ResetLocation , FExecuteAction::CreateSP(this, &FAvaLevelViewportExtension::ExecuteResetLocation))
140 Вызывает InCommandList->MapAction(LevelViewportCommands.ResetRotation , FExecuteAction::CreateSP(this, &FAvaLevelViewportExtension::ExecuteResetRotation))
143 Вызывает InCommandList->MapAction(LevelViewportCommands.ResetScale , FExecuteAction::CreateSP(this, &FAvaLevelViewportExtension::ExecuteResetScale))
```

<a id="sym-830765"></a>

## FAvaLevelViewportExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 147 · function

```
void FAvaLevelViewportExtension::Activate()
```

AST · строки 147–166

```
149 Вызывает FAvaViewportExtension::Activate()
151 Если (FLevelEditorModule* LevelEditorModule = FAvaLevelEditorUtils::LoadLevelEditorModule())
153   Вызывает LevelEditorModule->RegisterViewportType(FAvaLevelViewportLayoutEntity::GetStaticType(), MakeViewportTypeDefinition())
154   Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetFirstLevelEditor())
156     Перебор — for (TSharedPtr<SLevelViewport> LevelViewport : LevelEditor->GetViewports())
158       Вызывает StaticCastSharedPtr<UE::AvaEditor::Private::SAvaLevelViewportExposeBinds>(LevelViewport)->BindCommands()
163 Вызывает CheckValidViewportType()
165 Вызывает BindCameraCutDelegate()
```

<a id="sym-830766"></a>

## FAvaLevelViewportExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 168 · function

```
void FAvaLevelViewportExtension::Deactivate()
```

AST · строки 168–200

```
170 Вызывает FAvaViewportExtension::Deactivate()
173 Если (!FAvaEditorCommands::IsRegistered() || !FAvaEditorCommands::Get().SetMotionDesignViewportType.IsValid())
175   Завершает вызов без значения
178 Если (FLevelEditorModule* LevelEditorModule = FAvaLevelEditorUtils::GetLevelEditorModule())
180   Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetFirstLevelEditor())
182     Объявляет — TSharedPtr<FUICommandInfo> ToggleViewportCommandInfo = FAvaEditorCommands::Get().SetMotionDesignViewportType;
184     Перебор — for (TSharedPtr<SLevelViewport> LevelViewport : LevelEditor->GetViewports())
186       Если (LevelViewport.IsValid())
188         Если (TSharedPtr<FUICommandList> CommandList = LevelViewport->GetCommandList())
190           Вызывает CommandList->UnmapAction(ToggleViewportCommandInfo)
196   Вызывает LevelEditorModule->UnregisterViewportType(FAvaLevelViewportLayoutEntity::GetStaticType())
199 Вызывает UnbindCameraCutDelegate()
```

<a id="sym-830767"></a>

## FAvaLevelViewportExtension::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 202 · function

```
void FAvaLevelViewportExtension::Construct(const TSharedRef<IAvaEditor> & InEditor)
```

AST · строки 202–210

```
204 Вызывает FAvaViewportExtension::Construct(InEditor)
206 Если (FLevelEditorModule* LevelEditorModule = FAvaLevelEditorUtils::LoadLevelEditorModule())
208   Записывает в OnMapChangedHandle значение LevelEditorModule->OnMapChanged().AddSP(this, &FAvaLevelViewportExtension::OnMapChanged)
```

<a id="sym-830768"></a>

## FAvaLevelViewportExtension::GetViewportClients

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 212 · function

```
TArray<TSharedPtr<IAvaViewportClient>> FAvaLevelViewportExtension::GetViewportClients() const
```

Возвращает результат GetLevelEditorViewportClients без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает GetLevelEditorViewportClients()
```

<a id="sym-830769"></a>

## FAvaLevelViewportExtension::NotifyOnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 217 · function

```
void FAvaLevelViewportExtension::NotifyOnSelectionChanged(const FAvaEditorSelection & InSelection)
```

AST · строки 217–250

```
219 Объявляет — FEditorModeTools* const ModeTools = GetEditorModeTools();
221 Если (!ModeTools)
223   Завершает вызов без значения
227 Если (InSelection.GetChangedSelection() != InSelection.GetSelection<AActor>())
229   Завершает вызов без значения
232 Объявляет — const TArray<AActor*> SelectedActors = InSelection.GetSelectedObjects<AActor>();
234 Если (SelectedActors.IsEmpty())
236   Завершает вызов без значения
239 Объявляет — const double ActorCountInverse = 1.0 / static_cast<double>(SelectedActors.Num());
240 Объявляет — FVector PivotLocation(EForceInit::ForceInitToZero);
242 Перебор — for (AActor* const Actor : SelectedActors)
244   Обновляет PivotLocation операцией += с Actor->GetActorLocation() * ActorCountInverse
247 Объявляет — constexpr bool bIncludeGridBase = false;
248 Вызывает ModeTools->SetPivotLocation(PivotLocation, bIncludeGridBase)
249 Вызывает GUnrealEd->SetPivotMovedIndependently(true)
```

<a id="sym-830770"></a>

## FAvaLevelViewportExtension::IsDroppingPreviewActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 252 · function

```
bool FAvaLevelViewportExtension::IsDroppingPreviewActor() const
```

Возвращает результат FLevelEditorViewportClient::IsDroppingPreviewActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает FLevelEditorViewportClient::IsDroppingPreviewActor()
```

<a id="sym-830771"></a>

## FAvaLevelViewportExtension::GetLevelEditorViewportClients

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 257 · function

```
TArray<TSharedPtr<IAvaViewportClient>> FAvaLevelViewportExtension::GetLevelEditorViewportClients()
```

AST · строки 257–287

```
259 Объявляет — TArray<TSharedPtr<IAvaViewportClient>> AvaViewportClients;
261 Если (FLevelEditorModule* LevelEditorModule = FAvaLevelEditorUtils::GetLevelEditorModule())
263   Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetLevelEditorInstance().Pin())
265     Если (TSharedPtr<SLevelViewport> ActiveLevelViewport = LevelEditor->GetActiveViewportInterface())
267       Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(ActiveLevelViewport->GetViewportClient().Get()))
269         Вызывает AvaViewportClients.Add(AvaViewportClient)
272       Перебор — for (TSharedPtr<SLevelViewport> LevelViewport : LevelEditor->GetViewports())
274         Если (LevelViewport != ActiveLevelViewport)
276           Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(LevelViewport->GetViewportClient().Get()))
278             Вызывает AvaViewportClients.Add(AvaViewportClient)
286 Возвращает AvaViewportClients
```

<a id="sym-830772"></a>

## FAvaLevelViewportExtension::SetDefaultViewportType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 289 · function

```
void FAvaLevelViewportExtension::SetDefaultViewportType()
```

AST · строки 289–292

```
291 Вызывает SetViewportType(FLevelViewportCommands::Get().SetDefaultViewportType.ToSharedRef(), /* Set Active Camera */ false)
```

<a id="sym-830773"></a>

## FAvaLevelViewportExtension::SetMotionDesignViewportType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 294 · function

```
void FAvaLevelViewportExtension::SetMotionDesignViewportType()
```

AST · строки 294–297

```
296 Вызывает SetViewportType(FAvaEditorCommands::Get().SetMotionDesignViewportType.ToSharedRef(), /* Set Active Camera */ true)
```

<a id="sym-830774"></a>

## FAvaLevelViewportExtension::SetViewportType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 299 · function

```
void FAvaLevelViewportExtension::SetViewportType(const TSharedRef<FUICommandInfo> & InViewportCommand,bool bInSetActiveCamera)
```

AST · строки 299–337

```
301 Объявляет — FLevelEditorModule* LevelEditorModule = FAvaLevelEditorUtils::GetLevelEditorModule();
303 Если (!LevelEditorModule)
305   Завершает вызов без значения
308 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetLevelEditorInstance().Pin();
310 Если (!LevelEditor.IsValid())
312   Завершает вызов без значения
315 Объявляет — TSharedPtr<FUICommandList> CommandList;
316 Если (TSharedPtr<SLevelViewport> ActiveLevelViewport = LevelEditor->GetActiveViewportInterface())
318   Записывает в CommandList значение ActiveLevelViewport->GetCommandList()
321 Если (!CommandList.IsValid())
323   Завершает вызов без значения
326 Вызывает CommandList->ExecuteAction(InViewportCommand)
328 Вызывает UE::AvaEditor::Private::FixupInvalidFocusedLevelEditorViewport()
330 Если (bInSetActiveCamera)
332   Если (AActor* LastCameraCutActor = LastCameraCutActorWeak.Get())
334     Вызывает SetActiveCamera(LastCameraCutActor, true)
```

<a id="sym-830775"></a>

## FAvaLevelViewportExtension::MakeViewportTypeDefinition

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 339 · function

```
FViewportTypeDefinition FAvaLevelViewportExtension::MakeViewportTypeDefinition()
```

AST · строки 339–347

```
341 Возвращает FViewportTypeDefinition( [](const FAssetEditorViewportConstructionArgs& InArgs, TSharedPtr<ILevelEditor> InLevelEditor) { return MakeShared<FAvaLevelViewportLayoutEntity>(InArgs, InLevelEditor); } , FAvaEditorCommands::Get().SetMotionDesignViewportType)
```

<a id="sym-830776"></a>

## FAvaLevelViewportExtension::MakeViewportTypeDefinition::__anonf88e5e750202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 343 · function

```
FAvaLevelViewportExtension::MakeViewportTypeDefinition::__anonf88e5e750202(const FAssetEditorViewportConstructionArgs& InArgs, TSharedPtr<ILevelEditor> InLevelEditor)
```

Лямбда AST · строки 343–345

```
342 Захват лямбды — []
344 Возвращает MakeShared<FAvaLevelViewportLayoutEntity>(InArgs, InLevelEditor)
```

<a id="sym-830777"></a>

## FAvaLevelViewportExtension::OnSwitchViewports

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 349 · function

```
void FAvaLevelViewportExtension::OnSwitchViewports()
```

AST · строки 349–390

```
351 Объявляет — FLevelEditorModule* LevelEditorModule = FAvaLevelEditorUtils::GetLevelEditorModule();
352 Если (!LevelEditorModule)
354   Завершает вызов без значения
357 Объявляет — TSharedPtr<SLevelViewport> ViewportWidget = LevelEditorModule->GetFirstActiveLevelViewport();
358 Если (!ViewportWidget.IsValid())
360   Завершает вызов без значения
363 Объявляет — UWorld* const ViewportWorld = ViewportWidget->GetWorld();
364 Если (!ViewportWorld || ViewportWorld != GetWorld())
366   Завершает вызов без значения
369 Объявляет — TSharedPtr<FEditorViewportClient> ViewportClient = ViewportWidget->GetViewportClient();
370 Если (!ViewportClient)
372   Завершает вызов без значения
375 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(ViewportClient.Get());
376 Если (!AvaViewportClient.IsValid())
378   Завершает вызов без значения
381 Объявляет — UObject* const SceneObject = GetSceneObject();
382 Если (!SceneObject || AvaViewportClient->IsMotionDesignViewport())
384   Вызывает SetDefaultViewportType()
386 Иначе
388   Вызывает SetMotionDesignViewportType()
```

<a id="sym-830778"></a>

## FAvaLevelViewportExtension::OnMapChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 392 · function

```
void FAvaLevelViewportExtension::OnMapChanged(UWorld * InWorld,EMapChangeType InChangeType)
```

AST · строки 392–405

```
394 Если (InChangeType == EMapChangeType::SaveMap || InChangeType == EMapChangeType::TearDownWorld)
396   Завершает вызов без значения
399 Вызывает CheckValidViewportType()
401 Если (AActor* LastCameraCutActor = LastCameraCutActorWeak.Get())
403   Вызывает SetActiveCamera(LastCameraCutActor, true)
```

<a id="sym-830779"></a>

## FAvaLevelViewportExtension::CheckValidViewportType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 407 · function

```
void FAvaLevelViewportExtension::CheckValidViewportType()
```

AST · строки 407–446

```
409 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
412 Если (Editor.IsValid() && Editor->IsActive() && GetSceneObject())
414   Если (GetDefault<UAvaEditorSettings>()->bAutoActivateMotionDesignViewport)
416     Вызывает SetMotionDesignViewportType()
419   Завершает вызов без значения
423 Объявляет — FLevelEditorModule* LevelEditorModule = FAvaLevelEditorUtils::GetLevelEditorModule();
424 Если (!LevelEditorModule)
426   Завершает вызов без значения
429 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetLevelEditorInstance().Pin();
430 Если (!LevelEditor.IsValid())
432   Завершает вызов без значения
436 Перебор — for (TSharedPtr<SLevelViewport> LevelViewport : LevelEditor->GetViewports())
438   Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(LevelViewport->GetViewportClient().Get());
439   Если (AvaViewportClient.IsValid() && AvaViewportClient->IsMotionDesignViewport())
441     Вызывает LevelViewport->GetCommandList()->ExecuteAction(FLevelViewportCommands::Get().SetDefaultViewportType.ToSharedRef())
445 Вызывает UE::AvaEditor::Private::FixupInvalidFocusedLevelEditorViewport()
```

<a id="sym-830780"></a>

## FAvaLevelViewportExtension::BindCameraCutDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 448 · function

```
void FAvaLevelViewportExtension::BindCameraCutDelegate()
```

AST · строки 448–465

```
450 Если (TSharedPtr<IAvaEditor> Editor = GetEditor())
452   Если (TSharedPtr<FAvaSequencerExtension> SequencerExtension = Editor->FindExtension<FAvaSequencerExtension>())
454     Если (TSharedPtr<ISequencer> Sequencer = SequencerExtension->GetSequencer())
456       Вызывает Sequencer->OnCameraCut().AddSP(this, &FAvaLevelViewportExtension::OnCameraCut)
461 Если (AActor* LastCameraCutActor = LastCameraCutActorWeak.Get())
463   Вызывает SetActiveCamera(LastCameraCutActor, true)
```

<a id="sym-830781"></a>

## FAvaLevelViewportExtension::UnbindCameraCutDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 467 · function

```
void FAvaLevelViewportExtension::UnbindCameraCutDelegate()
```

AST · строки 467–479

```
469 Если (TSharedPtr<IAvaEditor> Editor = GetEditor())
471   Если (TSharedPtr<FAvaSequencerExtension> SequencerExtension = Editor->FindExtension<FAvaSequencerExtension>())
473     Если (TSharedPtr<ISequencer> Sequencer = SequencerExtension->GetSequencer())
475       Вызывает Sequencer->OnCameraCut().RemoveAll(this)
```

<a id="sym-830782"></a>

## FAvaLevelViewportExtension::OnCameraCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 481 · function

```
void FAvaLevelViewportExtension::OnCameraCut(UObject * InCameraObject,bool bInJumpCut)
```

AST · строки 481–511

```
491 Если (InCameraObject == LastCameraCutActorWeak.Get())
493   Завершает вызов без значения
496 Записывает в LastCameraCutActorWeak значение nullptr
498 Если (!IsValid(InCameraObject))
500   Завершает вызов без значения
503 Объявляет — AActor* Actor = Cast<AActor>(InCameraObject);
505 Если (!Actor)
507   Завершает вызов без значения
510 Вызывает SetActiveCamera(Actor, bInJumpCut)
```

<a id="sym-830783"></a>

## FAvaLevelViewportExtension::SetActiveCamera

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 513 · function

```
void FAvaLevelViewportExtension::SetActiveCamera(AActor * InActiveCameraActor,bool bInJumpCut)
```

AST · строки 513–530

```
515 Записывает в LastCameraCutActorWeak значение InActiveCameraActor
518 Если (!IsCameraCutEnabled())
520   Завершает вызов без значения
523 Перебор — for (TSharedPtr<IAvaViewportClient> ViewportClient : GetViewportClients())
525   Если (ViewportClient->IsMotionDesignViewport())
527     Вызывает ViewportClient->OnCameraCut(InActiveCameraActor, bInJumpCut)
```

<a id="sym-830784"></a>

## FAvaLevelViewportExtension::ExecuteResetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 532 · function

```
void FAvaLevelViewportExtension::ExecuteResetLocation()
```

AST · строки 532–577

```
534 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
536 Если (!Editor.IsValid())
538   Завершает вызов без значения
541 Объявляет — FEditorModeTools* ModeTools = GetEditorModeTools();
543 Если (!ModeTools)
545   Завершает вызов без значения
548 Объявляет — USelection* ActorSelection = ModeTools->GetSelectedActors();
550 Если (!ActorSelection)
552   Завершает вызов без значения
555 Объявляет — TArray<AActor*> SelectedActors;
556 Вызывает ActorSelection->GetSelectedObjects<AActor>(SelectedActors)
558 Если (SelectedActors.IsEmpty())
560   Завершает вызов без значения
563 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetLocation", "Reset Actor Location"));
565 Перебор — for (AActor* Actor : SelectedActors)
567   Вызывает FActorElementEditorViewportInteractionCustomization::ApplyDeltaToActor( Actor, /* bIsDelta */ false, /* Location */ &FVector::ZeroVector, /* Rotation */ nullptr, /* Scale */ nullptr, /* Pivot */ FVector::ZeroVector, FInputDeviceState() )
```

<a id="sym-830785"></a>

## FAvaLevelViewportExtension::ExecuteResetRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 579 · function

```
void FAvaLevelViewportExtension::ExecuteResetRotation()
```

AST · строки 579–624

```
581 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
583 Если (!Editor.IsValid())
585   Завершает вызов без значения
588 Объявляет — FEditorModeTools* ModeTools = GetEditorModeTools();
590 Если (!ModeTools)
592   Завершает вызов без значения
595 Объявляет — USelection* ActorSelection = ModeTools->GetSelectedActors();
597 Если (!ActorSelection)
599   Завершает вызов без значения
602 Объявляет — TArray<AActor*> SelectedActors;
603 Вызывает ActorSelection->GetSelectedObjects<AActor>(SelectedActors)
605 Если (SelectedActors.IsEmpty())
607   Завершает вызов без значения
610 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetRotation", "Reset Actor Rotation"));
612 Перебор — for (AActor* Actor : SelectedActors)
614   Вызывает FActorElementEditorViewportInteractionCustomization::ApplyDeltaToActor( Actor, /* bIsDelta */ false, /* Location */ nullptr, /* Rotation */ &FRotator::ZeroRotator, /* Scale */ nullptr, /* Pivot */ FVector::ZeroVector, FInputDeviceState() )
```

<a id="sym-830786"></a>

## FAvaLevelViewportExtension::ExecuteResetScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.cpp, строка 626 · function

```
void FAvaLevelViewportExtension::ExecuteResetScale()
```

AST · строки 626–671

```
628 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
630 Если (!Editor.IsValid())
632   Завершает вызов без значения
635 Объявляет — FEditorModeTools* ModeTools = GetEditorModeTools();
637 Если (!ModeTools)
639   Завершает вызов без значения
642 Объявляет — USelection* ActorSelection = ModeTools->GetSelectedActors();
644 Если (!ActorSelection)
646   Завершает вызов без значения
649 Объявляет — TArray<AActor*> SelectedActors;
650 Вызывает ActorSelection->GetSelectedObjects<AActor>(SelectedActors)
652 Если (SelectedActors.IsEmpty())
654   Завершает вызов без значения
657 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetScale", "Reset Actor Scale"));
659 Перебор — for (AActor* Actor : SelectedActors)
661   Вызывает FActorElementEditorViewportInteractionCustomization::ApplyDeltaToActor( Actor, /* bIsDelta */ false, /* Location */ nullptr, /* Rotation */ nullptr, /* Scale */ &FVector::OneVector, /* Pivot */ FVector::ZeroVector, FInputDeviceState() )
```

<a id="sym-830787"></a>

## FAvaLevelViewportExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 21 · prototype

```
FAvaLevelViewportExtension::UE_AVA_INHERITS(FAvaLevelViewportExtension,FAvaViewportExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830788"></a>

## FAvaLevelViewportExtension::GetLevelEditorViewportClients

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 23 · prototype

```
TArray<TSharedPtr<IAvaViewportClient>> FAvaLevelViewportExtension::GetLevelEditorViewportClients()
```

[Разбор связанной реализации](symbols-0831.md#sym-830771)

<a id="sym-830789"></a>

## FAvaLevelViewportExtension::SetDefaultViewportType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 25 · prototype

```
void FAvaLevelViewportExtension::SetDefaultViewportType()
```

[Разбор связанной реализации](symbols-0831.md#sym-830772)

<a id="sym-830790"></a>

## FAvaLevelViewportExtension::SetMotionDesignViewportType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 26 · prototype

```
void FAvaLevelViewportExtension::SetMotionDesignViewportType()
```

[Разбор связанной реализации](symbols-0831.md#sym-830773)

<a id="sym-830791"></a>

## FAvaLevelViewportExtension::SetViewportType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 27 · prototype

```
void FAvaLevelViewportExtension::SetViewportType(const TSharedRef<FUICommandInfo> & InViewportCommand,bool bInSetActiveCamera)
```

[Разбор связанной реализации](symbols-0831.md#sym-830774)

<a id="sym-830792"></a>

## FAvaLevelViewportExtension::IsCameraCutEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 31 · prototype

```
bool FAvaLevelViewportExtension::IsCameraCutEnabled() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830763)

<a id="sym-830793"></a>

## FAvaLevelViewportExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 34 · prototype

```
void FAvaLevelViewportExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0831.md#sym-830764)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-830794"></a>

## FAvaLevelViewportExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 35 · prototype

```
void FAvaLevelViewportExtension::Activate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830765)

<a id="sym-830795"></a>

## FAvaLevelViewportExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 36 · prototype

```
void FAvaLevelViewportExtension::Deactivate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830766)

<a id="sym-830796"></a>

## FAvaLevelViewportExtension::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 40 · prototype

```
void FAvaLevelViewportExtension::Construct(const TSharedRef<IAvaEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0831.md#sym-830767)

Комментарий исходника

```
~ Begin IAvaViewportExtension
```

<a id="sym-830797"></a>

## FAvaLevelViewportExtension::GetViewportClients

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 41 · prototype

```
TArray<TSharedPtr<IAvaViewportClient>> FAvaLevelViewportExtension::GetViewportClients() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830768)

<a id="sym-830798"></a>

## FAvaLevelViewportExtension::NotifyOnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 42 · prototype

```
void FAvaLevelViewportExtension::NotifyOnSelectionChanged(const FAvaEditorSelection & InSelection)
```

[Разбор связанной реализации](symbols-0831.md#sym-830769)

<a id="sym-830799"></a>

## FAvaLevelViewportExtension::IsDroppingPreviewActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 46 · prototype

```
bool FAvaLevelViewportExtension::IsDroppingPreviewActor() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830770)

Комментарий исходника

```
~ Begin IAvaViewportProvider
```

<a id="sym-830800"></a>

## FAvaLevelViewportExtension::MakeViewportTypeDefinition

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 52 · prototype

```
FViewportTypeDefinition FAvaLevelViewportExtension::MakeViewportTypeDefinition()
```

[Разбор связанной реализации](symbols-0831.md#sym-830775)

<a id="sym-830801"></a>

## FAvaLevelViewportExtension::OnSwitchViewports

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 56 · prototype

```
void FAvaLevelViewportExtension::OnSwitchViewports()
```

[Разбор связанной реализации](symbols-0831.md#sym-830777)

<a id="sym-830802"></a>

## FAvaLevelViewportExtension::OnMapChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 58 · prototype

```
void FAvaLevelViewportExtension::OnMapChanged(UWorld * InWorld,EMapChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0831.md#sym-830778)

<a id="sym-830803"></a>

## FAvaLevelViewportExtension::CheckValidViewportType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 60 · prototype

```
void FAvaLevelViewportExtension::CheckValidViewportType()
```

[Разбор связанной реализации](symbols-0831.md#sym-830779)

<a id="sym-830804"></a>

## FAvaLevelViewportExtension::BindCameraCutDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 62 · prototype

```
void FAvaLevelViewportExtension::BindCameraCutDelegate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830780)

<a id="sym-830805"></a>

## FAvaLevelViewportExtension::UnbindCameraCutDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 63 · prototype

```
void FAvaLevelViewportExtension::UnbindCameraCutDelegate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830781)

<a id="sym-830806"></a>

## FAvaLevelViewportExtension::OnCameraCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 65 · prototype

```
void FAvaLevelViewportExtension::OnCameraCut(UObject * InCameraObject,bool bInJumpCut)
```

[Разбор связанной реализации](symbols-0831.md#sym-830782)

<a id="sym-830807"></a>

## FAvaLevelViewportExtension::SetActiveCamera

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 67 · prototype

```
void FAvaLevelViewportExtension::SetActiveCamera(AActor * InActiveCameraActor,bool bInJumpCut)
```

[Разбор связанной реализации](symbols-0831.md#sym-830783)

<a id="sym-830808"></a>

## FAvaLevelViewportExtension::ExecuteResetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 69 · prototype

```
void FAvaLevelViewportExtension::ExecuteResetLocation()
```

[Разбор связанной реализации](symbols-0831.md#sym-830784)

<a id="sym-830809"></a>

## FAvaLevelViewportExtension::ExecuteResetRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 70 · prototype

```
void FAvaLevelViewportExtension::ExecuteResetRotation()
```

[Разбор связанной реализации](symbols-0831.md#sym-830785)

<a id="sym-830810"></a>

## FAvaLevelViewportExtension::ExecuteResetScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaLevelViewportExtension.h, строка 71 · prototype

```
void FAvaLevelViewportExtension::ExecuteResetScale()
```

[Разбор связанной реализации](symbols-0831.md#sym-830786)

<a id="sym-830811"></a>

## IAvaViewportProvider::UE_AVA_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaViewportExtension.h, строка 14 · prototype

```
IAvaViewportProvider::UE_AVA_TYPE(IAvaViewportProvider)
```

[Одноимённые определения макроса](macros.md#macro-1900)

<a id="sym-830812"></a>

## IAvaViewportProvider::~IAvaViewportProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaViewportExtension.h, строка 16 · prototype

```
IAvaViewportProvider::~IAvaViewportProvider()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-830813"></a>

## IAvaViewportProvider::IsDroppingPreviewActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaViewportExtension.h, строка 19 · prototype

```
bool IAvaViewportProvider::IsDroppingPreviewActor() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-830814"></a>

## FAvaViewportExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaViewportExtension.h, строка 25 · prototype

```
FAvaViewportExtension::UE_AVA_INHERITS(FAvaViewportExtension,FAvaEditorExtension,IAvaViewportProvider)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830815"></a>

## FAvaViewportExtension::GetViewportClients

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/Viewport/AvaViewportExtension.h, строка 27 · function

```
TArray<TSharedPtr<IAvaViewportClient>> FAvaViewportExtension::GetViewportClients() const
```

AST · строки 27–27

```
27 Возвращает {}
```

<a id="sym-830816"></a>

## UAvaEdMode::UAvaEdMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.cpp, строка 14 · function

```
UAvaEdMode::UAvaEdMode()
```

AST · строки 14–17

```
16 Записывает в Info значение FEditorModeInfo(UAvaEdMode::ModeID, LOCTEXT("ModeDisplayName", "Motion Design"), FSlateIcon(), false)
```

<a id="sym-830817"></a>

## UAvaEdMode::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.cpp, строка 19 · function

```
void UAvaEdMode::Initialize()
```

AST · строки 19–27

```
21 Вызывает Super::Initialize()
23 Если (UAvaEditorSubsystem* EditorSubsystem = UAvaEditorSubsystem::Get(Owner))
25   Записывает в EditorWeak значение EditorSubsystem->GetActiveEditor()
```

<a id="sym-830818"></a>

## UAvaEdMode::UsesToolkits

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.cpp, строка 29 · function

```
bool UAvaEdMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–42

```
41 Возвращает false
```

<a id="sym-830819"></a>

## UAvaEdMode::CreateToolkit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.cpp, строка 44 · function

```
void UAvaEdMode::CreateToolkit()
```

AST · строки 44–47

```
46 Записывает в Toolkit значение MakeShared<FAvaEdModeToolkit>(this)
```

<a id="sym-830820"></a>

## UAvaEdMode::ProcessEditCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.cpp, строка 49 · function

```
bool UAvaEdMode::ProcessEditCut()
```

AST · строки 49–53

```
51 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
52 Возвращает Editor.IsValid() && Editor->EditCut()
```

<a id="sym-830821"></a>

## UAvaEdMode::ProcessEditCopy

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.cpp, строка 55 · function

```
bool UAvaEdMode::ProcessEditCopy()
```

AST · строки 55–59

```
57 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
58 Возвращает Editor.IsValid() && Editor->EditCopy()
```

<a id="sym-830822"></a>

## UAvaEdMode::ProcessEditPaste

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.cpp, строка 61 · function

```
bool UAvaEdMode::ProcessEditPaste()
```

AST · строки 61–65

```
63 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
64 Возвращает Editor.IsValid() && Editor->EditPaste()
```

<a id="sym-830823"></a>

## UAvaEdMode::ProcessEditDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.cpp, строка 67 · function

```
bool UAvaEdMode::ProcessEditDuplicate()
```

AST · строки 67–71

```
69 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
70 Возвращает Editor.IsValid() && Editor->EditDuplicate()
```

<a id="sym-830824"></a>

## UAvaEdMode::ProcessEditDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.cpp, строка 73 · function

```
bool UAvaEdMode::ProcessEditDelete()
```

AST · строки 73–77

```
75 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
76 Возвращает Editor.IsValid() && Editor->EditDelete()
```

<a id="sym-830825"></a>

## UAvaEdMode::GetToolkitCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.cpp, строка 79 · function

```
TSharedPtr<FUICommandList> UAvaEdMode::GetToolkitCommands() const
```

AST · строки 79–87

```
81 Если (Toolkit.IsValid())
83   Возвращает Toolkit->GetToolkitCommands()
86 Возвращает nullptr
```

<a id="sym-830826"></a>

## UAvaEdMode::UAvaEdMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 23 · prototype

```
UAvaEdMode::UAvaEdMode()
```

[Разбор связанной реализации](symbols-0831.md#sym-830816)

<a id="sym-830827"></a>

## UAvaEdMode::~UAvaEdMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 25 · prototype

```
UAvaEdMode::~UAvaEdMode()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-830828"></a>

## UAvaEdMode::GetEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 27 · function

```
TSharedPtr<IAvaEditor> UAvaEdMode::GetEditor() const
```

Возвращает результат EditorWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает EditorWeak.Pin()
```

<a id="sym-830829"></a>

## UAvaEdMode::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 30 · prototype

```
void UAvaEdMode::Initialize()
```

[Разбор связанной реализации](symbols-0831.md#sym-830817)

Комментарий исходника

```
~ Begin UEdMode
```

<a id="sym-830830"></a>

## UAvaEdMode::IsCompatibleWith

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 31 · function

```
bool UAvaEdMode::IsCompatibleWith(FEditorModeID InOtherModeID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-830831"></a>

## UAvaEdMode::GetActionEditCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 32 · function

```
EEditAction::Type UAvaEdMode::GetActionEditCut()
```

AST · строки 32–32

```
32 Возвращает EEditAction::Process
```

<a id="sym-830832"></a>

## UAvaEdMode::GetActionEditCopy

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 33 · function

```
EEditAction::Type UAvaEdMode::GetActionEditCopy()
```

AST · строки 33–33

```
33 Возвращает EEditAction::Process
```

<a id="sym-830833"></a>

## UAvaEdMode::GetActionEditPaste

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 34 · function

```
EEditAction::Type UAvaEdMode::GetActionEditPaste()
```

AST · строки 34–34

```
34 Возвращает EEditAction::Process
```

<a id="sym-830834"></a>

## UAvaEdMode::GetActionEditDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 35 · function

```
EEditAction::Type UAvaEdMode::GetActionEditDuplicate()
```

AST · строки 35–35

```
35 Возвращает EEditAction::Process
```

<a id="sym-830835"></a>

## UAvaEdMode::GetActionEditDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 36 · function

```
EEditAction::Type UAvaEdMode::GetActionEditDelete()
```

AST · строки 36–36

```
36 Возвращает EEditAction::Process
```

<a id="sym-830836"></a>

## UAvaEdMode::UsesToolkits

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 37 · prototype

```
bool UAvaEdMode::UsesToolkits() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830818)

<a id="sym-830837"></a>

## UAvaEdMode::CreateToolkit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 38 · prototype

```
void UAvaEdMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0831.md#sym-830819)

<a id="sym-830838"></a>

## UAvaEdMode::ProcessEditCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 39 · prototype

```
bool UAvaEdMode::ProcessEditCut()
```

[Разбор связанной реализации](symbols-0831.md#sym-830820)

<a id="sym-830839"></a>

## UAvaEdMode::ProcessEditCopy

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 40 · prototype

```
bool UAvaEdMode::ProcessEditCopy()
```

[Разбор связанной реализации](symbols-0831.md#sym-830821)

<a id="sym-830840"></a>

## UAvaEdMode::ProcessEditPaste

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 41 · prototype

```
bool UAvaEdMode::ProcessEditPaste()
```

[Разбор связанной реализации](symbols-0831.md#sym-830822)

<a id="sym-830841"></a>

## UAvaEdMode::ProcessEditDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 42 · prototype

```
bool UAvaEdMode::ProcessEditDuplicate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830823)

<a id="sym-830842"></a>

## UAvaEdMode::ProcessEditDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 43 · prototype

```
bool UAvaEdMode::ProcessEditDelete()
```

[Разбор связанной реализации](symbols-0831.md#sym-830824)

<a id="sym-830843"></a>

## UAvaEdMode::GetToolkitCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdMode.h, строка 46 · prototype

```
TSharedPtr<FUICommandList> UAvaEdMode::GetToolkitCommands() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830825)

<a id="sym-830844"></a>

## FAvaEdModeToolkit::FAvaEdModeToolkit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdModeToolkit.cpp, строка 16 · function

```
FAvaEdModeToolkit::FAvaEdModeToolkit(UAvaEdMode * InEdMode)
```

AST · строки 16–19

```
17 Инициализирует — : EdModeWeak(InEdMode)
18 Пустое тело функции.
```

<a id="sym-830845"></a>

## FAvaEdModeToolkit::GetToolkitFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdModeToolkit.cpp, строка 21 · function

```
FName FAvaEdModeToolkit::GetToolkitFName() const
```

AST · строки 21–24

```
23 Возвращает UE::AvaEditorCore::Private::ToolkitName
```

<a id="sym-830846"></a>

## FAvaEdModeToolkit::GetBaseToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdModeToolkit.cpp, строка 26 · function

```
FText FAvaEdModeToolkit::GetBaseToolkitName() const
```

AST · строки 26–29

```
28 Возвращает UE::AvaEditorCore::Private::ToolkitBaseName
```

<a id="sym-830847"></a>

## FAvaEdModeToolkit::ExtendSecondaryModeToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdModeToolkit.cpp, строка 31 · function

```
void FAvaEdModeToolkit::ExtendSecondaryModeToolbar(UToolMenu * InToolbarMenu)
```

AST · строки 31–49

```
33 Если (!InToolbarMenu)
35   Завершает вызов без значения
38 Объявляет — UAvaEdMode* EdMode = EdModeWeak.Get();
39 Если (!EdMode)
41   Завершает вызов без значения
44 Если (TSharedPtr<IAvaEditor> Editor = EdMode->GetEditor())
46   Вызывает Editor->ExtendToolbarMenu(InToolbarMenu)
48 Вызывает IAvaEditorCoreModule::Get().GetOnExtendEditorToolbar().Broadcast(*InToolbarMenu)
```

<a id="sym-830848"></a>

## FAvaEdModeToolkit::FAvaEdModeToolkit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdModeToolkit.h, строка 12 · prototype

```
FAvaEdModeToolkit::FAvaEdModeToolkit(UAvaEdMode * InEdMode)
```

[Разбор связанной реализации](symbols-0831.md#sym-830844)

<a id="sym-830849"></a>

## FAvaEdModeToolkit::GetToolkitFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdModeToolkit.h, строка 15 · prototype

```
FName FAvaEdModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830845)

Комментарий исходника

```
~ Begin IToolkit
```

<a id="sym-830850"></a>

## FAvaEdModeToolkit::GetBaseToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdModeToolkit.h, строка 16 · prototype

```
FText FAvaEdModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830846)

<a id="sym-830851"></a>

## FAvaEdModeToolkit::RequestModeUITabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdModeToolkit.h, строка 20 · function

```
void FAvaEdModeToolkit::RequestModeUITabs()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-830852"></a>

## FAvaEdModeToolkit::InvokeUI

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdModeToolkit.h, строка 21 · function

```
void FAvaEdModeToolkit::InvokeUI()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-830853"></a>

## FAvaEdModeToolkit::ExtendSecondaryModeToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEdModeToolkit.h, строка 22 · prototype

```
void FAvaEdModeToolkit::ExtendSecondaryModeToolbar(UToolMenu * InToolbarMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830847)

<a id="sym-830854"></a>

## UE::AvaEditorCore::Private::FAvaActorEditActionScope::FAvaActorEditActionScope

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 45 · function

```
UE::AvaEditorCore::Private::FAvaActorEditActionScope::FAvaActorEditActionScope(const IAvaEditor & InEditor)
```

AST · строки 45–54

```
47 Записывает в ToolkitHost значение InEditor.GetToolkitHost()
48 Если (ToolkitHost.IsValid())
50   Записывает в CommonActions значение ToolkitHost->GetCommonActions()
51   Записывает в World значение ToolkitHost->GetWorld()
52   Записывает в ActorSelection значение ToolkitHost->GetEditorModeManager().GetSelectedActors()
```

<a id="sym-830855"></a>

## UE::AvaEditorCore::Private::FAvaActorEditActionScope::HasSelectedComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 56 · function

```
bool UE::AvaEditorCore::Private::FAvaActorEditActionScope::HasSelectedComponents() const
```

AST · строки 56–76

```
58 Объявляет — USelection* const ComponentSelection = ToolkitHost.IsValid() ? ToolkitHost->GetEditorModeManager().GetSelectedComponents() : nullptr;
62 Если (!ComponentSelection)
64   Возвращает false
67 Цикл — for (FSelectionIterator Iter(*ComponentSelection); Iter; ++Iter)
69   Если (::IsValid(*Iter))
71     Возвращает true
75 Возвращает false
```

<a id="sym-830856"></a>

## UE::AvaEditorCore::Private::FAvaActorEditActionScope::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 78 · function

```
bool UE::AvaEditorCore::Private::FAvaActorEditActionScope::IsValid() const
```

AST · строки 78–81

```
80 Возвращает ToolkitHost.IsValid() && CommonActions && World && ActorSelection
```

<a id="sym-830857"></a>

## UE::AvaEditorCore::Private::FAvaActorEditSelectionScope::FAvaActorEditSelectionScope

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 93 · function

```
UE::AvaEditorCore::Private::FAvaActorEditSelectionScope::FAvaActorEditSelectionScope(USelection & InActorSelection)
```

AST · строки 93–100

```
93 Инициализирует — : ActorSelection(InActorSelection)
95 Вызывает ActorSelection.GetSelectedObjects(InitialSelection)
96 Если (UTypedElementSelectionSet* const SelectionSet = ActorSelection.GetElementSelectionSet())
98   Записывает в ClearNewPendingChange значение SelectionSet->GetScopedClearNewPendingChange()
```

<a id="sym-830858"></a>

## UE::AvaEditorCore::Private::FAvaActorEditSelectionScope::~FAvaActorEditSelectionScope

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 102 · function

```
UE::AvaEditorCore::Private::FAvaActorEditSelectionScope::~FAvaActorEditSelectionScope()
```

Передаёт управление SetActorSelection с аргументами InitialSelection. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает SetActorSelection(InitialSelection)
```

<a id="sym-830859"></a>

## UE::AvaEditorCore::Private::FAvaActorEditSelectionScope::SetActorSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 107 · function

```
void UE::AvaEditorCore::Private::FAvaActorEditSelectionScope::SetActorSelection(TConstArrayView<AActor * > InActors)
```

AST · строки 107–116

```
109 Вызывает ActorSelection.BeginBatchSelectOperation()
110 Вызывает ActorSelection.DeselectAll()
111 Перебор — for (AActor* const Actor : InActors)
113   Вызывает ActorSelection.Select(Actor)
115 Вызывает ActorSelection.EndBatchSelectOperation(/*bNotify*/false)
```

<a id="sym-830860"></a>

## UE::AvaEditorCore::Private::FAvaActorEditSelectionScope::GetSelectedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 118 · function

```
TArray<AActor * > UE::AvaEditorCore::Private::FAvaActorEditSelectionScope::GetSelectedActors() const
```

AST · строки 118–123

```
120 Объявляет — TArray<AActor*> SelectedActors;
121 Вызывает ActorSelection.GetSelectedObjects(SelectedActors)
122 Возвращает SelectedActors
```

<a id="sym-830861"></a>

## UE::AvaEditorCore::Private::FAvaActorEditTagScope::FAvaActorEditTagScope

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 135 · function

```
UE::AvaEditorCore::Private::FAvaActorEditTagScope::FAvaActorEditTagScope(TConstArrayView<AActor * > InActors)
```

AST · строки 135–141

```
135 Инициализирует — : Actors(InActors)
137 Перебор — for (AActor* const Actor : Actors)
139   Вызывает Actor->Tags.Push(*TSoftObjectPtr<AActor>(Actor).ToString())
```

<a id="sym-830862"></a>

## UE::AvaEditorCore::Private::FAvaActorEditTagScope::~FAvaActorEditTagScope

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 143 · function

```
UE::AvaEditorCore::Private::FAvaActorEditTagScope::~FAvaActorEditTagScope()
```

AST · строки 143–150

```
145 Перебор — for (AActor* const Actor : Actors)
147   Объявляет — const FName LastTag = Actor->Tags.Pop();
148   Вызывает check(LastTag == *TSoftObjectPtr<AActor>(Actor).ToString())
```

<a id="sym-830863"></a>

## FAvaEditor::FAvaEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 157 · function

```
FAvaEditor::FAvaEditor(FAvaEditorBuilder & Initializer)
```

AST · строки 157–161

```
158 Инициализирует — : Provider(MoveTemp(Initializer.Provider).ToSharedRef()) , EditorExtensions(MoveTemp(Initializer.Extensions))
160 Пустое тело функции.
```

<a id="sym-830864"></a>

## FAvaEditor::~FAvaEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 163 · function

```
FAvaEditor::~FAvaEditor()
```

AST · строки 163–169

```
165 Вызывает FAvaEditor::UnregisterTabSpawners()
166 Вызывает UnbindDelegates()
167 Вызывает EditorExtensions.Reset()
168 Вызывает FAvaEditorExtensionTypeRegistry::Get().RemoveStaleEntries()
```

<a id="sym-830865"></a>

## FAvaEditor::InvokeTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 171 · function

```
void FAvaEditor::InvokeTabs()
```

AST · строки 171–228

```
173 Объявляет — const TSharedPtr<IToolkitHost> ToolkitHost = GetToolkitHost();
174 Объявляет — const TSharedPtr<FTabManager> TabManager = GetTabManager();
176 Если (!ToolkitHost.IsValid() || !TabManager.IsValid())
178   Завершает вызов без значения
181 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = TabManager->PersistLayout();
185 Операция — class FLayout : public FTabManager::FLayout { public: TConstArrayView<TSharedRef<FTabManager::FArea>> GetAreas() { return Areas; } }
186 Операция — class FSplitter : public FTabManager::FSplitter { public: TConstArrayView<TSharedRef<FTabManager::FLayoutNode>> GetChildNodes() { return ChildNodes; } }
187 Операция — class FStack : public FTabManager::FStack { public: TConstArrayView<FTabManager::FTab> GetTabs() { return Tabs; } }
189 Объявляет — TArray<FTabId> TabsToInvoke;
192 Объявляет — TArray<TSharedRef<FTabManager::FSplitter>> Splitters(StaticCastSharedRef<FLayout>(Layout)->GetAreas());
194 Цикл с условием — while (!Splitters.IsEmpty())
196   Объявляет — const TSharedRef<FTabManager::FSplitter> Splitter = Splitters.Pop();
198   Перебор — for (const TSharedRef<FTabManager::FLayoutNode>& Child : StaticCastSharedRef<FSplitter>(Splitter)->GetChildNodes())
200     Если (TSharedPtr<FTabManager::FStack> ChildStack = Child->AsStack())
202       Перебор — for (const FTabManager::FTab& Tab : StaticCastSharedPtr<FStack>(ChildStack)->GetTabs())
204         Если (Tab.TabState == ETabState::OpenedTab && TabSpawners.Contains(Tab.TabId.TabType))
206           Вызывает TabsToInvoke.Add(Tab.TabId)
211     Иначе
211       Если (TSharedPtr<FTabManager::FSplitter> ChildSplitter = Child->AsSplitter())
213         Вызывает Splitters.Add(ChildSplitter.ToSharedRef())
218 Перебор — for (const FTabId& TabId : TabsToInvoke)
222   Если (TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(TabId))
224     Вызывает Tab->RequestCloseTab()
226   Вызывает TabManager->TryInvokeTab(TabId)
```

<a id="sym-830866"></a>

## FAvaEditor::InvokeTabs::FLayout::GetAreas

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 185 · function

```
TConstArrayView<TSharedRef<FTabManager::FArea>> FAvaEditor::InvokeTabs::FLayout::GetAreas()
```

AST · строки 185–185

```
185 Возвращает Areas
```

<a id="sym-830867"></a>

## FAvaEditor::InvokeTabs::FSplitter::GetChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 186 · function

```
TConstArrayView<TSharedRef<FTabManager::FLayoutNode>> FAvaEditor::InvokeTabs::FSplitter::GetChildNodes()
```

AST · строки 186–186

```
186 Возвращает ChildNodes
```

<a id="sym-830868"></a>

## FAvaEditor::InvokeTabs::FStack::GetTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 187 · function

```
TConstArrayView<FTabManager::FTab> FAvaEditor::InvokeTabs::FStack::GetTabs()
```

AST · строки 187–187

```
187 Возвращает Tabs
```

<a id="sym-830869"></a>

## FAvaEditor::ForEachExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 230 · function

```
void FAvaEditor::ForEachExtension(TFunctionRef<void (const TSharedRef<IAvaEditorExtension> &)> InFunc) const
```

AST · строки 230–236

```
232 Перебор — for (const TPair<FAvaTypeId, TSharedRef<IAvaEditorExtension>>& Pair : EditorExtensions)
234   Вызывает InFunc(Pair.Value)
```

<a id="sym-830870"></a>

## FAvaEditor::NotifySceneActivationEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 238 · function

```
void FAvaEditor::NotifySceneActivationEvent()
```

AST · строки 238–248

```
240 Если (bIsActive)
242   Вызывает Provider->OnSceneActivated()
244 Иначе
246   Вызывает Provider->OnSceneDeactivated()
```

<a id="sym-830871"></a>

## FAvaEditor::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 250 · function

```
void FAvaEditor::Construct()
```

AST · строки 250–257

```
252 Вызывает ForEachExtension( [This = SharedThis(this)](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->Construct(This); })
```

<a id="sym-830872"></a>

## FAvaEditor::Construct::__anon641c45810102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 254 · function

```
FAvaEditor::Construct::__anon641c45810102(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — [This = SharedThis(this)]
255 Вызывает InExtension->Construct(This)
```

<a id="sym-830873"></a>

## FAvaEditor::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 259 · function

```
void FAvaEditor::Activate(TSharedPtr<IToolkitHost> InOverrideToolkitHost)
```

AST · строки 259–320

```
261 Если (!CanActivate())
263   Завершает вызов без значения
266 Объявляет — TGuardValue<bool> StateChangeGuard(bActiveStateChanging, true);
268 Записывает в bIsActive значение true
270 Вызывает NotifySceneActivationEvent()
272 Вызывает BindDelegates()
274 Если (InOverrideToolkitHost.IsValid())
276   Вызывает SetToolkitHost(InOverrideToolkitHost.ToSharedRef())
279 Объявляет — const TSharedPtr<IToolkitHost> ToolkitHost = GetToolkitHost();
280 Вызывает checkf(ToolkitHost.IsValid(), TEXT("Toolkit Host must be valid when Initializing Ava Editor"))
282 Если (UAvaEditorSubsystem* AvaEditorSubsystem = UAvaEditorSubsystem::Get(GetWorld()))
284   Вызывает AvaEditorSubsystem->OnEditorActivated(SharedThis(this))
287 Объявляет — FEditorModeTools& ModeTools = ToolkitHost->GetEditorModeManager();
288 Вызывает ModeTools.ActivateMode(UAvaEdMode::ModeID)
291 Вызывает ModeTools.SetSupportsViewportITF(false)
294 Если (UModeManagerInteractiveToolsContext* ToolsContext = ModeTools.GetInteractiveToolsContext())
296   Вызывает ToolsContext->SetViewportInteractionsEnabled(false)
299 Вызывает RegisterTabSpawners()
301 Если (UAvaEdMode* const AvaEdMode = Cast<UAvaEdMode>(ModeTools.GetActiveScriptableMode(UAvaEdMode::ModeID)))
303   Если (TSharedPtr<FUICommandList> ToolkitCommands = AvaEdMode->GetToolkitCommands())
305     Вызывает BindCommands(ToolkitCommands.ToSharedRef())
309 Вызывает ForEachExtension([](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->Activate(); })
314 Вызывает InvokeTabs()
316 Вызывает ForEachExtension([](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->PostInvokeTabs(); })
```

<a id="sym-830874"></a>

## FAvaEditor::Activate::__anon641c45810202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 310 · function

```
FAvaEditor::Activate::__anon641c45810202(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — []
311 Вызывает InExtension->Activate()
```

<a id="sym-830875"></a>

## FAvaEditor::Activate::__anon641c45810302

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 317 · function

```
FAvaEditor::Activate::__anon641c45810302(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — []
318 Вызывает InExtension->PostInvokeTabs()
```

<a id="sym-830876"></a>

## FAvaEditor::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 322 · function

```
void FAvaEditor::Deactivate()
```

AST · строки 322–357

```
324 Если (!CanDeactivate())
326   Завершает вызов без значения
329 Объявляет — TGuardValue<bool> StateChangeGuard(bActiveStateChanging, true);
331 Записывает в bIsActive значение false
333 Вызывает NotifySceneActivationEvent()
335 Вызывает UnbindDelegates()
337 Вызывает DeactivateExtensions()
339 Если (UAvaEditorSubsystem* AvaEditorSubsystem = UAvaEditorSubsystem::Get(GetWorld()))
341   Вызывает AvaEditorSubsystem->OnEditorDeactivated()
344 Если (FEditorModeTools* const ModeTools = GetEditorModeTools())
346   Вызывает ModeTools->DeactivateMode(UAvaEdMode::ModeID)
349   Вызывает ModeTools->SetSupportsViewportITF(true)
352   Если (UModeManagerInteractiveToolsContext* ToolsContext = ModeTools->GetInteractiveToolsContext())
354     Вызывает ToolsContext->SetViewportInteractionsEnabled(true)
```

<a id="sym-830877"></a>

## FAvaEditor::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 359 · function

```
void FAvaEditor::Cleanup()
```

AST · строки 359–365

```
361 Вызывает ForEachExtension([](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->Cleanup(); })
```

<a id="sym-830878"></a>

## FAvaEditor::Cleanup::__anon641c45810402

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 362 · function

```
FAvaEditor::Cleanup::__anon641c45810402(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 362–364

```
361 Захват лямбды — []
363 Вызывает InExtension->Cleanup()
```

<a id="sym-830879"></a>

## FAvaEditor::CanActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 367 · function

```
bool FAvaEditor::CanActivate() const
```

AST · строки 367–370

```
369 Возвращает !IsActive() && !bActiveStateChanging
```

<a id="sym-830880"></a>

## FAvaEditor::ShouldAutoActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 372 · function

```
bool FAvaEditor::ShouldAutoActivate() const
```

AST · строки 372–375

```
374 Возвращает Provider->ShouldAutoActivateScene(GetSceneObject(EAvaEditorObjectQueryType::SearchOnly))
```

<a id="sym-830881"></a>

## FAvaEditor::SetAutoActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 377 · function

```
void FAvaEditor::SetAutoActivate(bool bInAutoActivate)
```

AST · строки 377–380

```
379 Вызывает Provider->SetAutoActivateScene(GetSceneObject(EAvaEditorObjectQueryType::SkipSearch), bInAutoActivate)
```

<a id="sym-830882"></a>

## FAvaEditor::CanDeactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 382 · function

```
bool FAvaEditor::CanDeactivate() const
```

AST · строки 382–385

```
384 Возвращает IsActive() && !bActiveStateChanging
```

<a id="sym-830883"></a>

## FAvaEditor::SetToolkitHost

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 387 · function

```
void FAvaEditor::SetToolkitHost(TSharedRef<IToolkitHost> InToolkitHost)
```

Выполняет присваивание ToolkitHostWeak из InToolkitHost. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 387–390

```
389 Записывает в ToolkitHostWeak значение InToolkitHost
```

<a id="sym-830884"></a>

## FAvaEditor::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 392 · function

```
void FAvaEditor::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 392–398

```
394 Вызывает ForEachExtension([&InCommandList](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->BindCommands(InCommandList); })
```

<a id="sym-830885"></a>

## FAvaEditor::BindCommands::__anon641c45810502

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 395 · function

```
FAvaEditor::BindCommands::__anon641c45810502(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — [&InCommandList]
396 Вызывает InExtension->BindCommands(InCommandList)
```

<a id="sym-830886"></a>

## FAvaEditor::Save

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 400 · function

```
void FAvaEditor::Save()
```

AST · строки 400–406

```
402 Вызывает ForEachExtension([](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->Save(); })
```

<a id="sym-830887"></a>

## FAvaEditor::Save::__anon641c45810602

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 403 · function

```
FAvaEditor::Save::__anon641c45810602(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — []
404 Вызывает InExtension->Save()
```

<a id="sym-830888"></a>

## FAvaEditor::Load

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 408 · function

```
void FAvaEditor::Load()
```

AST · строки 408–414

```
410 Вызывает ForEachExtension([](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->Load(); })
```

<a id="sym-830889"></a>

## FAvaEditor::Load::__anon641c45810702

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 411 · function

```
FAvaEditor::Load::__anon641c45810702(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — []
412 Вызывает InExtension->Load()
```

<a id="sym-830890"></a>

## FAvaEditor::GetCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 416 · function

```
TSharedPtr<FUICommandList> FAvaEditor::GetCommandList() const
```

AST · строки 416–432

```
418 Если (const TSharedPtr<IToolkitHost> ToolkitHost = GetToolkitHost())
420   Объявляет — FEditorModeTools& ModeTools = ToolkitHost->GetEditorModeManager();
422   Если (UAvaEdMode* const AvaEdMode = Cast<UAvaEdMode>(ModeTools.GetActiveScriptableMode(UAvaEdMode::ModeID)))
424     Если (TSharedPtr<FUICommandList> ToolkitCommands = AvaEdMode->GetToolkitCommands())
426       Возвращает ToolkitCommands.ToSharedRef()
431 Возвращает nullptr
```

<a id="sym-830891"></a>

## FAvaEditor::GetTabManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 434 · function

```
TSharedPtr<FTabManager> FAvaEditor::GetTabManager() const
```

AST · строки 434–441

```
436 Если (TSharedPtr<IToolkitHost> ToolkitHost = GetToolkitHost())
438   Возвращает ToolkitHost->GetTabManager()
440 Возвращает nullptr
```

<a id="sym-830892"></a>

## FAvaEditor::GetEditorModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 443 · function

```
FEditorModeTools * FAvaEditor::GetEditorModeTools() const
```

AST · строки 443–450

```
445 Если (TSharedPtr<IToolkitHost> ToolkitHost = GetToolkitHost())
447   Возвращает &ToolkitHost->GetEditorModeManager()
449 Возвращает nullptr
```

<a id="sym-830893"></a>

## FAvaEditor::GetWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 452 · function

```
UWorld * FAvaEditor::GetWorld() const
```

AST · строки 452–459

```
454 Если (TSharedPtr<IToolkitHost> ToolkitHost = GetToolkitHost())
456   Возвращает ToolkitHost->GetWorld()
458 Возвращает nullptr
```

<a id="sym-830894"></a>

## FAvaEditor::OnSceneObjectChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 461 · function

```
void FAvaEditor::OnSceneObjectChanged()
```

AST · строки 461–474

```
463 Объявляет — UObject* OldSceneObject = GetSceneObject(EAvaEditorObjectQueryType::SkipSearch);
466 Вызывает SceneObjectWeak.Reset()
468 Объявляет — UObject* NewSceneObject = GetSceneObject(EAvaEditorObjectQueryType::SearchOnly);
470 Вызывает ForEachExtension([OldSceneObject, NewSceneObject](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->OnSceneObjectChanged(OldSceneObject, NewSceneObject); })
```

<a id="sym-830895"></a>

## FAvaEditor::OnSceneObjectChanged::__anon641c45810802

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 471 · function

```
FAvaEditor::OnSceneObjectChanged::__anon641c45810802(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [OldSceneObject, NewSceneObject]
472 Вызывает InExtension->OnSceneObjectChanged(OldSceneObject, NewSceneObject)
```

<a id="sym-830896"></a>

## FAvaEditor::GetSceneObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 476 · function

```
UObject * FAvaEditor::GetSceneObject(EAvaEditorObjectQueryType InQueryType) const
```

AST · строки 476–507

```
479 Если (InQueryType == EAvaEditorObjectQueryType::SkipSearch || SceneObjectWeak.IsValid())
481   Возвращает SceneObjectWeak.Get()
484 Объявляет — UObject* SceneObject = nullptr;
485 Объявляет — bool bWasCreated = false;
487 Если (UWorld* SceneWorld = GetWorld())
490   Вызывает check(InQueryType == EAvaEditorObjectQueryType::SearchOnly || InQueryType == EAvaEditorObjectQueryType::CreateIfNotFound)
492   Записывает в SceneObject значение Provider->GetSceneObject(SceneWorld, EAvaEditorObjectQueryType::SearchOnly)
494   Если (!SceneObject && InQueryType == EAvaEditorObjectQueryType::CreateIfNotFound)
496     Записывает в SceneObject значение Provider->GetSceneObject(SceneWorld, EAvaEditorObjectQueryType::CreateIfNotFound)
497     Записывает в bWasCreated значение true
501 Записывает в const_cast<FAvaEditor*>(this)->SceneObjectWeak значение SceneObject
502 Если (bWasCreated)
504   Вызывает NotifySceneObjectCreated(SceneObject)
506 Возвращает SceneObject
```

<a id="sym-830897"></a>

## FAvaEditor::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 509 · function

```
void FAvaEditor::RegisterTabSpawners()
```

AST · строки 509–554

```
511 Объявляет — TSharedPtr<FTabManager> TabManager = GetTabManager();
512 Если (!TabManager.IsValid())
514   Завершает вызов без значения
517 Если (!RootCategory.IsValid())
519   Объявляет — const TSharedRef<FWorkspaceItem> LevelEditorCategory = WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory();
521   Записывает в RootCategory значение LevelEditorCategory->AddGroup(TEXT("MotionDesignGroup") , LOCTEXT("RootCategoryLabel", "Motion Design") , FSlateIcon(FAvaEditorCoreStyle::Get().GetStyleSetName(), "Icons.MotionDesign") , /*bSortChildren*/false)
526   Записывает в OutlinerCategory значение RootCategory->AddGroup(TEXT("MotionDesignOutlinerGroup") , LOCTEXT("OutlinerCategoryLabel", "Motion Design Outliner") , FSlateIcon() , /*bSortChildren*/true)
531   Записывает в ToolsCategory значение RootCategory->AddGroup(TEXT("MotionDesignToolsGroup") , LOCTEXT("ToolsCategoryLabel", "Motion Design Tools") , FSlateIcon() , /*bSortChildren*/true)
537 Объявляет — TSharedRef<IAvaEditor> This = SharedThis(this);
540 Вызывает ForEachExtension([This](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->RegisterTabSpawners(This); })
545 Объявляет — TSharedRef<FTabManager> TabManagerRef = TabManager.ToSharedRef();
547 Перебор — for (const TPair<FName, TSharedRef<IAvaTabSpawner>>& Pair : TabSpawners)
549   Если (!TabManager->HasTabSpawner(Pair.Key))
551     Вызывает Pair.Value->RegisterTabSpawner(TabManagerRef, ToolsCategory)
```

<a id="sym-830898"></a>

## FAvaEditor::RegisterTabSpawners::__anon641c45810902

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 541 · function

```
FAvaEditor::RegisterTabSpawners::__anon641c45810902(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 541–543

```
540 Захват лямбды — [This]
542 Вызывает InExtension->RegisterTabSpawners(This)
```

<a id="sym-830899"></a>

## FAvaEditor::UnregisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 556 · function

```
void FAvaEditor::UnregisterTabSpawners()
```

AST · строки 556–577

```
558 Объявляет — TSharedPtr<FTabManager> TabManager = GetTabManager();
559 Если (!TabManager.IsValid())
561   Завершает вызов без значения
564 Перебор — for (const TPair<FName, TSharedRef<IAvaTabSpawner>>& Pair : TabSpawners)
566   Вызывает TabManager->UnregisterTabSpawner(Pair.Key)
569 Вызывает TabSpawners.Empty()
571 Если (RootCategory.IsValid() && FModuleManager::Get().IsModuleLoaded("WorkspaceMenuStructure"))
573   Объявляет — const TSharedRef<FWorkspaceItem> LevelEditorCategory = WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory();
574   Вызывает LevelEditorCategory->RemoveItem(RootCategory.ToSharedRef())
575   Вызывает RootCategory.Reset()
```

<a id="sym-830900"></a>

## FAvaEditor::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 579 · function

```
void FAvaEditor::ExtendToolbarMenu(UToolMenu * InMenu)
```

AST · строки 579–586

```
581 Вызывает check(InMenu)
582 Вызывает ForEachExtension([InMenu](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->ExtendToolbarMenu(*InMenu); })
```

<a id="sym-830901"></a>

## FAvaEditor::ExtendToolbarMenu::__anon641c45810a02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 583 · function

```
FAvaEditor::ExtendToolbarMenu::__anon641c45810a02(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 583–585

```
582 Захват лямбды — [InMenu]
584 Вызывает InExtension->ExtendToolbarMenu(*InMenu)
```

<a id="sym-830902"></a>

## FAvaEditor::ExtendCreateSceneOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 588 · function

```
void FAvaEditor::ExtendCreateSceneOptions(UToolMenu * InMenu)
```

AST · строки 588–597

```
590 Вызывает check(InMenu)
592 Вызывает ForEachExtension( [InMenu](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->ExtendCreateSceneOptions(InMenu); })
```

<a id="sym-830903"></a>

## FAvaEditor::ExtendCreateSceneOptions::__anon641c45810b02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 594 · function

```
FAvaEditor::ExtendCreateSceneOptions::__anon641c45810b02(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 594–596

```
593 Захват лямбды — [InMenu]
595 Вызывает InExtension->ExtendCreateSceneOptions(InMenu)
```

<a id="sym-830904"></a>

## FAvaEditor::CloseTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 599 · function

```
void FAvaEditor::CloseTabs()
```

AST · строки 599–614

```
601 Объявляет — TSharedPtr<FTabManager> TabManager = GetTabManager();
602 Если (!TabManager.IsValid())
604   Завершает вызов без значения
607 Перебор — for (const TPair<FName, TSharedRef<IAvaTabSpawner>>& Pair : TabSpawners)
609   Если (TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(Pair.Key))
611     Вызывает Tab->RequestCloseTab()
```

<a id="sym-830905"></a>

## FAvaEditor::DockInLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 616 · function

```
FReply FAvaEditor::DockInLayout(FName InTabId)
```

AST · строки 616–636

```
618 Объявляет — TSharedPtr<FTabManager> TabManager = GetTabManager();
620 Если (!TabManager.IsValid())
622   Возвращает FReply::Unhandled()
625 Если (GEditor)
627   Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->ForceDismissDrawer()
630 Если (TSharedPtr<SDockTab> ExistingTab = TabManager->TryInvokeTab(InTabId))
632   Вызывает ExistingTab->ActivateInParent(ETabActivationCause::SetDirectly)
635 Возвращает FReply::Handled()
```

<a id="sym-830906"></a>

## FAvaEditor::GetExtensions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 638 · function

```
TArray<TSharedRef<IAvaEditorExtension>> FAvaEditor::GetExtensions() const
```

AST · строки 638–643

```
640 Объявляет — TArray<TSharedRef<IAvaEditorExtension>> OutExtensions;
641 Вызывает EditorExtensions.GenerateValueArray(OutExtensions)
642 Возвращает OutExtensions
```

<a id="sym-830907"></a>

## FAvaEditor::FindExtensionImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 645 · function

```
TSharedPtr<IAvaEditorExtension> FAvaEditor::FindExtensionImpl(FAvaTypeId InExtensionId) const
```

AST · строки 645–652

```
647 Если (const TSharedRef<IAvaEditorExtension>* const FoundExtension = EditorExtensions.Find(InExtensionId))
649   Возвращает *FoundExtension
651 Возвращает nullptr
```

<a id="sym-830908"></a>

## FAvaEditor::AddTabSpawnerImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 654 · function

```
void FAvaEditor::AddTabSpawnerImpl(TSharedRef<IAvaTabSpawner> InTabSpawner)
```

AST · строки 654–661

```
656 Объявляет — const FName Id = InTabSpawner->GetId();
657 Если (!TabSpawners.Contains(Id))
659   Вызывает TabSpawners.Add(Id, InTabSpawner)
```

<a id="sym-830909"></a>

## FAvaEditor::EditCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 663 · function

```
bool FAvaEditor::EditCut()
```

AST · строки 663–682

```
665 Объявляет — FString CopyData;
666 Если (CopyToString(CopyData))
668   Вызывает FEditorDelegates::OnEditCutActorsBegin.Broadcast()
670   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyData)
672   Объявляет — FScopedTransaction Transaction(LOCTEXT("CutActors", "Cut Actors"));
673   Если (!EditDelete())
675     Вызывает Transaction.Cancel()
678   Вызывает FEditorDelegates::OnEditCutActorsEnd.Broadcast()
679   Возвращает true
681 Возвращает false
```

<a id="sym-830910"></a>

## FAvaEditor::EditCopy

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 684 · function

```
bool FAvaEditor::EditCopy()
```

AST · строки 684–697

```
686 Объявляет — FString CopyData;
687 Если (CopyToString(CopyData))
689   Вызывает FEditorDelegates::OnEditCopyActorsBegin.Broadcast()
691   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyData)
693   Вызывает FEditorDelegates::OnEditCopyActorsEnd.Broadcast()
694   Возвращает true
696 Возвращает false
```

<a id="sym-830911"></a>

## FAvaEditor::EditPaste

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 699 · function

```
bool FAvaEditor::EditPaste()
```

AST · строки 699–713

```
701 Объявляет — FString PastedData;
702 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedData)
704 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteActors", "Paste Actors"));
706 Если (!PasteFromString(PastedData))
708   Вызывает Transaction.Cancel()
709   Возвращает false
712 Возвращает true
```

<a id="sym-830912"></a>

## FAvaEditor::EditDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 715 · function

```
bool FAvaEditor::EditDuplicate()
```

AST · строки 715–734

```
717 Объявляет — TGuardValue<bool> Guard(bDuplicating, true);
719 Объявляет — FString CopyData;
720 Если (!CopyToString(CopyData))
722   Возвращает false
725 Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateActors", "Duplicate Actors"));
727 Если (!PasteFromString(CopyData))
729   Вызывает Transaction.Cancel()
730   Возвращает false
733 Возвращает true
```

<a id="sym-830913"></a>

## FAvaEditor::EditDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 736 · function

```
bool FAvaEditor::EditDelete()
```

AST · строки 736–842

```
738 Объявляет — UE::AvaEditorCore::Private::FAvaActorEditActionScope ActionScope(*this);
740 Если (!ActionScope.IsValid() || ActionScope.HasSelectedComponents())
742   Возвращает false
745 Объявляет — TArray<AActor*> ActorsToDelete;
746 Вызывает ActionScope.ActorSelection->GetSelectedObjects(ActorsToDelete)
748 Вызывает ActorsToDelete.RemoveAll([](const AActor* InActor) { return !IsValid(InActor); })
750 Если (ActorsToDelete.IsEmpty())
752   Возвращает false
755 Объявляет — TSet<AActor*> UnselectedAttachedActors;
759 Объявляет — TSet<AActor*> ProcessedActors(ActorsToDelete);
761 Вызывает Algo::ForEach(ActorsToDelete, [ActorsToIgnore = TSet<AActor*>(ActorsToDelete), &UnselectedAttachedActors](const AActor* InActor) { if (!IsValid(InActor)) { return; } TArray<AActor*> AttachedActors; InActor->GetAttachedActors(AttachedActors, /*bResetArray*/false, /*bRecursivelyIncludeAttachedActors*/true); for (AActor* const AttachedActor : AttachedActors) { if (!ActorsToIgnore.Contains(AttachedActor)) { UnselectedAttachedActors.Add(AttachedActor); } } })
782 Объявляет — bool bDeleteUnselectedChildren = false;
785 Если (!UnselectedAttachedActors.IsEmpty())
787   Объявляет — const FText MessageBoxTitle = LOCTEXT("DeleteChildrenTitle", "Children in Selection");
789   Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNoCancel , LOCTEXT("DeleteChildrenMessage", "Would you like to delete the children of the selected object(s)?") , MessageBoxTitle);
793   Выбор ветви — switch (Response)
795     Ветка EAppReturnType::Yes
796       Записывает в bDeleteUnselectedChildren значение true
797       Выходит из ближайшего цикла или switch — break;
800     Ветка EAppReturnType::Cancel
801       Возвращает true
805 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteActors", "Delete Actors"));
807 Если (bDeleteUnselectedChildren)
809   Вызывает ActorsToDelete.Append(UnselectedAttachedActors.Array())
811   Вызывает ActionScope.ActorSelection->Modify()
812   Вызывает ActionScope.ActorSelection->BeginBatchSelectOperation()
813   Перебор — for (AActor* const Actor : UnselectedAttachedActors)
815     Вызывает ActionScope.ActorSelection->Select(Actor)
817   Вызывает ActionScope.ActorSelection->EndBatchSelectOperation(/*bNotify*/false)
820 Объявляет — bool bDeletedActors = false;
825 Объявляет — UTypedElementSelectionSet* const SelectionSet = ActionScope.ActorSelection->GetElementSelectionSet();
827 Объявляет — TMap<FTypedHandleTypeId, TArray<FTypedElementHandle>> ElementsToDeleteByType;
828 Вызывает TypedElementUtil::BatchElementsByType(SelectionSet->GetElementList(), ElementsToDeleteByType)
830 Объявляет — UTypedElementRegistry* const Registry = UTypedElementRegistry::GetInstance();
831 Объявляет — UTypedElementRegistry::FDisableElementDestructionOnGC GCGuard(Registry);
833 Объявляет — const FTypedElementDeletionOptions DeletionOptions;
835 Перебор — for (const TPair<FTypedHandleTypeId, TArray<FTypedElementHandle>>& Pair : ElementsToDeleteByType)
837   Объявляет — ITypedElementWorldInterface* const WorldInterface = Registry->GetElementInterface<ITypedElementWorldInterface>(Pair.Key);
838   Обновляет bDeletedActors операцией |= с WorldInterface && WorldInterface->DeleteElements(Pair.Value, ActionScope.World, SelectionSet, DeletionOptions)
841 Возвращает bDeletedActors
```

<a id="sym-830914"></a>

## FAvaEditor::EditDelete::__anon641c45810c02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 748 · function

```
FAvaEditor::EditDelete::__anon641c45810c02(const AActor* InActor)
```

Лямбда AST · строки 748–748

```
748 Захват лямбды — []
748 Возвращает !IsValid(InActor)
```

<a id="sym-830915"></a>

## FAvaEditor::EditDelete::__anon641c45810d02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 763 · function

```
FAvaEditor::EditDelete::__anon641c45810d02(const AActor* InActor)
```

Лямбда AST · строки 763–779

```
762 Захват лямбды — [ActorsToIgnore = TSet<AActor*>(ActorsToDelete), &UnselectedAttachedActors]
764 Если (!IsValid(InActor))
766   Завершает вызов без значения
769 Объявляет — TArray<AActor*> AttachedActors;
770 Вызывает InActor->GetAttachedActors(AttachedActors, /*bResetArray*/false, /*bRecursivelyIncludeAttachedActors*/true)
772 Перебор — for (AActor* const AttachedActor : AttachedActors)
774   Если (!ActorsToIgnore.Contains(AttachedActor))
776     Вызывает UnselectedAttachedActors.Add(AttachedActor)
```

<a id="sym-830916"></a>

## FAvaEditor::GetRootCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 844 · function

```
const TSharedPtr<FWorkspaceItem> & FAvaEditor::GetRootCategory() const
```

Границы Ctags · строки 844–847

```
846 Возвращает RootCategory
```

<a id="sym-830917"></a>

## FAvaEditor::GetOutlinerCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 849 · function

```
const TSharedPtr<FWorkspaceItem> & FAvaEditor::GetOutlinerCategory() const
```

Границы Ctags · строки 849–852

```
851 Возвращает OutlinerCategory
```

<a id="sym-830918"></a>

## FAvaEditor::GetToolsCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 854 · function

```
const TSharedPtr<FWorkspaceItem> & FAvaEditor::GetToolsCategory() const
```

Границы Ctags · строки 854–857

```
856 Возвращает ToolsCategory
```

<a id="sym-830919"></a>

## FAvaEditor::DeactivateExtensions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 859 · function

```
void FAvaEditor::DeactivateExtensions()
```

AST · строки 859–870

```
863 Объявляет — TGuardValue<bool> EditorActive(bIsActive, false);
866 Вызывает ForEachExtension([](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->Deactivate(); })
```

<a id="sym-830920"></a>

## FAvaEditor::DeactivateExtensions::__anon641c45810e02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 867 · function

```
FAvaEditor::DeactivateExtensions::__anon641c45810e02(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 867–869

```
866 Захват лямбды — []
868 Вызывает InExtension->Deactivate()
```

<a id="sym-830921"></a>

## FAvaEditor::NotifySceneObjectCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 872 · function

```
void FAvaEditor::NotifySceneObjectCreated(UObject * InSceneObject) const
```

AST · строки 872–879

```
874 Вызывает ForEachExtension( [InSceneObject](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->OnSceneObjectCreated(InSceneObject); })
```

<a id="sym-830922"></a>

## FAvaEditor::NotifySceneObjectCreated::__anon641c45810f02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 876 · function

```
FAvaEditor::NotifySceneObjectCreated::__anon641c45810f02(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 876–878

```
875 Захват лямбды — [InSceneObject]
877 Вызывает InExtension->OnSceneObjectCreated(InSceneObject)
```

<a id="sym-830923"></a>

## FAvaEditor::CopyToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 881 · function

```
bool FAvaEditor::CopyToString(FString & OutCopyData) const
```

AST · строки 881–939

```
883 Объявляет — UE::AvaEditorCore::Private::FAvaActorEditActionScope ActionScope(*this);
885 Если (!ActionScope.IsValid() || ActionScope.HasSelectedComponents())
887   Возвращает false
890 Объявляет — UE::AvaEditorCore::Private::FAvaActorEditSelectionScope SelectionScope(*ActionScope.ActorSelection);
892 Объявляет — TArray<AActor*> ActorsToCopy(SelectionScope.GetSelectedActors());
893 Вызывает Provider->GetActorsToEdit(ActorsToCopy)
895 Если (ActorsToCopy.IsEmpty())
897   Возвращает false
900 Вызывает SelectionScope.SetActorSelection(ActorsToCopy)
903 Объявляет — FString CopyData;
905 Объявляет — UE::AvaEditorCore::Private::FAvaActorEditTagScope TagScope(ActorsToCopy);
907 Если (TypedElementCommonActionsUtils::IsElementCopyAndPasteEnabled())
909   Объявляет — UTypedElementSelectionSet* const SelectionSet = ActionScope.ActorSelection->GetElementSelectionSet();
910   Если (!ActionScope.CommonActions->CopySelectedElementsToString(SelectionSet, CopyData))
912     Возвращает false
915 Иначе
917   Вызывает GUnrealEd->CopyActors(ActorsToCopy, ActionScope.World, &CopyData)
918   Если (CopyData.IsEmpty())
920     Возвращает false
924 Вызывает ForEachExtension([&CopyData, &ActorsToCopy](const TSharedRef<IAvaEditorExtension>& InExtension) { FString ExtensionCopyData; InExtension->OnCopyActors(ExtensionCopyData, ActorsToCopy); CopyData.Append(MoveTemp(ExtensionCopyData)); })
935 Обновляет CopyData операцией += с UE::AvaEditorCore::Private::AvalancheCopyToken
937 Записывает в OutCopyData значение MoveTemp(CopyData)
938 Возвращает true
```

<a id="sym-830924"></a>

## FAvaEditor::CopyToString::__anon641c45811002

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 925 · function

```
FAvaEditor::CopyToString::__anon641c45811002(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 925–929

```
924 Захват лямбды — [&CopyData, &ActorsToCopy]
926 Объявляет — FString ExtensionCopyData;
927 Вызывает InExtension->OnCopyActors(ExtensionCopyData, ActorsToCopy)
928 Вызывает CopyData.Append(MoveTemp(ExtensionCopyData))
```

<a id="sym-830925"></a>

## FAvaEditor::PasteFromString

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 941 · function

```
bool FAvaEditor::PasteFromString(FString & InPastedData) const
```

AST · строки 941–1049

```
945 Если (InPastedData.IsEmpty() || !InPastedData.RemoveFromEnd(UE::AvaEditorCore::Private::AvalancheCopyToken))
947   Возвращает false
950 Объявляет — UE::AvaEditorCore::Private::FAvaActorEditActionScope ActionScope(*this);
951 Если (!ActionScope.IsValid())
953   Возвращает false
957 Вызывает ForEachExtension([](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->PrePasteActors(); })
962 Объявляет — TArray<FAvaEditorPastedActor> PastedActors;
964 Объявляет — auto ProcessPastedActor = [&PastedActors](AActor* InPastedActor) { if (IsValid(InPastedActor) && ensureAlways(!InPastedActor->Tags.IsEmpty())) { // Pop the Temporary Tag added on Copy, which would be the Actor Path of Source Actor const FName CopiedTag = InPastedActor->Tags.Pop(); TSoftObjectPtr<AActor> SourceActor = TSoftObjectPtr<AActor>(FSoftObjectPath(CopiedTag.ToString())); PastedActors.Emplace(InPastedActor, MoveTemp(SourceActor)); } };
977 Если (TypedElementCommonActionsUtils::IsElementCopyAndPasteEnabled())
979   Объявляет — UTypedElementSelectionSet* const SelectionSet = ActionScope.ActorSelection->GetElementSelectionSet();
981   Объявляет — FTypedElementPasteOptions PasteOptions;
982   Записывает в PasteOptions.SelectionSetToModify значение SelectionSet
983   Записывает в PasteOptions.bPasteAtLocation значение false
985   Объявляет — const TArray<FTypedElementHandle> PastedHandles = ActionScope.CommonActions->PasteElements(SelectionSet , ActionScope.World, PasteOptions, &InPastedData);
988   Объявляет — UTypedElementRegistry* const Registry = UTypedElementRegistry::GetInstance();
989   Вызывает check(Registry)
992   Вызывает PastedActors.Reserve(PastedHandles.Num())
994   Перебор — for (const FTypedElementHandle& PastedHandle : PastedHandles)
996     Если (TTypedElement<ITypedElementObjectInterface> PastedElement = Registry->GetElement<ITypedElementObjectInterface>(PastedHandle))
998       Если (AActor* const Actor = PastedElement.GetObjectAs<AActor>())
1000         Вызывает ProcessPastedActor(Actor)
1005 Иначе
1007   Объявляет — TArray<AActor*> PastedActorsRaw;
1008   Вызывает GUnrealEd->PasteActors(PastedActorsRaw, ActionScope.World, FVector::ZeroVector, bDuplicating, /*bWarnIfHidden*/false, &InPastedData)
1011   Вызывает PastedActors.Reserve(PastedActorsRaw.Num())
1013   Вызывает Algo::ForEach(PastedActorsRaw, ProcessPastedActor)
1016 Если (PastedActors.IsEmpty())
1019   Вызывает ForEachExtension([](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->PostPasteActors(/*bPasteSucceeded*/false); })
1023   Возвращает false
1026 Вызывает ForEachExtension([&InPastedData, &PastedActors](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->OnPasteActors(InPastedData, PastedActors); })
1031 Вызывает ActionScope.ActorSelection->BeginBatchSelectOperation()
1032 Вызывает ActionScope.ActorSelection->DeselectAll()
1033 Перебор — for (const FAvaEditorPastedActor& PastedActor : PastedActors)
1035   Если (AActor* const Actor = PastedActor.GetActor())
1037     Вызывает ActionScope.ActorSelection->Select(Actor)
1040 Вызывает ActionScope.ActorSelection->EndBatchSelectOperation(/*bNotify*/true)
1043 Вызывает ForEachExtension([](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->PostPasteActors(/*bPasteSucceeded*/true); })
1048 Возвращает true
```

<a id="sym-830926"></a>

## FAvaEditor::PasteFromString::__anon641c45811102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 958 · function

```
FAvaEditor::PasteFromString::__anon641c45811102(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 958–960

```
957 Захват лямбды — []
959 Вызывает InExtension->PrePasteActors()
```

<a id="sym-830927"></a>

## FAvaEditor::PasteFromString::__anon641c45811202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 965 · function

```
FAvaEditor::PasteFromString::__anon641c45811202(AActor* InPastedActor)
```

Лямбда AST · строки 965–975

```
964 Захват лямбды — [&PastedActors]
966 Если (IsValid(InPastedActor) && ensureAlways(!InPastedActor->Tags.IsEmpty()))
969   Объявляет — const FName CopiedTag = InPastedActor->Tags.Pop();
971   Объявляет — TSoftObjectPtr<AActor> SourceActor = TSoftObjectPtr<AActor>(FSoftObjectPath(CopiedTag.ToString()));
973   Вызывает PastedActors.Emplace(InPastedActor, MoveTemp(SourceActor))
```

<a id="sym-830928"></a>

## FAvaEditor::PasteFromString::__anon641c45811302

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 1020 · function

```
FAvaEditor::PasteFromString::__anon641c45811302(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 1020–1022

```
1019 Захват лямбды — []
1021 Вызывает InExtension->PostPasteActors(/*bPasteSucceeded*/false)
```

<a id="sym-830929"></a>

## FAvaEditor::PasteFromString::__anon641c45811402

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 1027 · function

```
FAvaEditor::PasteFromString::__anon641c45811402(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 1027–1029

```
1026 Захват лямбды — [&InPastedData, &PastedActors]
1028 Вызывает InExtension->OnPasteActors(InPastedData, PastedActors)
```

<a id="sym-830930"></a>

## FAvaEditor::PasteFromString::__anon641c45811502

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 1044 · function

```
FAvaEditor::PasteFromString::__anon641c45811502(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 1044–1046

```
1043 Захват лямбды — []
1045 Вызывает InExtension->PostPasteActors(/*bPasteSucceeded*/true)
```

<a id="sym-830931"></a>

## FAvaEditor::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 1051 · function

```
void FAvaEditor::BindDelegates()
```

AST · строки 1051–1056

```
1053 Вызывает UnbindDelegates()
1054 Записывает в OnSelectionChangedHandle значение USelection::SelectionChangedEvent.AddSP(this, &FAvaEditor::OnSelectionChanged)
1055 Записывает в OnEnginePreExitHandle значение FCoreDelegates::OnEnginePreExit.AddSP(this, &FAvaEditor::OnEnginePreExit)
```

<a id="sym-830932"></a>

## FAvaEditor::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 1058 · function

```
void FAvaEditor::UnbindDelegates()
```

AST · строки 1058–1065

```
1060 Вызывает USelection::SelectionChangedEvent.Remove(OnSelectionChangedHandle)
1061 Вызывает OnSelectionChangedHandle.Reset()
1063 Вызывает FCoreDelegates::OnEnginePreExit.Remove(OnEnginePreExitHandle)
1064 Вызывает OnEnginePreExitHandle.Reset()
```

<a id="sym-830933"></a>

## FAvaEditor::OnEnginePreExit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 1067 · function

```
void FAvaEditor::OnEnginePreExit()
```

Передаёт управление Deactivate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1067–1070

```
1069 Вызывает Deactivate()
```

<a id="sym-830934"></a>

## FAvaEditor::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 1072 · function

```
void FAvaEditor::OnSelectionChanged(UObject * InSelection)
```

AST · строки 1072–1091

```
1074 Объявляет — FEditorModeTools* const ModeTools = GetEditorModeTools();
1075 Если (!ModeTools)
1077   Завершает вызов без значения
1080 Объявляет — const FAvaEditorSelection Selection(*ModeTools, InSelection);
1082 Если (!Selection.IsValid())
1084   Завершает вызов без значения
1087 Вызывает ForEachExtension([&Selection](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->NotifyOnSelectionChanged(Selection); })
```

<a id="sym-830935"></a>

## FAvaEditor::OnSelectionChanged::__anon641c45811602

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.cpp, строка 1088 · function

```
FAvaEditor::OnSelectionChanged::__anon641c45811602(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 1088–1090

```
1087 Захват лямбды — [&Selection]
1089 Вызывает InExtension->NotifyOnSelectionChanged(Selection)
```

<a id="sym-830936"></a>

## FAvaEditor::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 25 · prototype

```
FAvaEditor::UE_AVA_INHERITS(FAvaEditor,IAvaEditor)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-830937"></a>

## FAvaEditor::FAvaEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 27 · prototype

```
FAvaEditor::FAvaEditor(FAvaEditorBuilder & Initializer)
```

[Разбор связанной реализации](symbols-0831.md#sym-830863)

<a id="sym-830938"></a>

## FAvaEditor::ExtendLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 32 · function

```
void FAvaEditor::ExtendLayout(FLayoutExtender & InExtender)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-830939"></a>

## FAvaEditor::InvokeTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 34 · prototype

```
void FAvaEditor::InvokeTabs()
```

[Разбор связанной реализации](symbols-0831.md#sym-830865)

<a id="sym-830940"></a>

## FAvaEditor::ForEachExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 36 · prototype

```
void FAvaEditor::ForEachExtension(TFunctionRef<void (const TSharedRef<IAvaEditorExtension> &)> InFunc) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830869)

<a id="sym-830941"></a>

## FAvaEditor::NotifySceneActivationEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 38 · prototype

```
void FAvaEditor::NotifySceneActivationEvent()
```

[Разбор связанной реализации](symbols-0831.md#sym-830870)

<a id="sym-830942"></a>

## FAvaEditor::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 41 · prototype

```
void FAvaEditor::Construct()
```

[Разбор связанной реализации](symbols-0831.md#sym-830871)

Комментарий исходника

```
~ Begin IAvaEditor
```

<a id="sym-830943"></a>

## FAvaEditor::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 42 · prototype

```
void FAvaEditor::Activate(TSharedPtr<IToolkitHost> InOverrideToolkitHost=nullptr)
```

[Разбор связанной реализации](symbols-0831.md#sym-830873)

<a id="sym-830944"></a>

## FAvaEditor::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 43 · prototype

```
void FAvaEditor::Deactivate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830876)

<a id="sym-830945"></a>

## FAvaEditor::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 44 · prototype

```
void FAvaEditor::Cleanup()
```

[Разбор связанной реализации](symbols-0831.md#sym-830877)

<a id="sym-830946"></a>

## FAvaEditor::IsActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 45 · function

```
bool FAvaEditor::IsActive() const
```

AST · строки 45–45

```
45 Возвращает bIsActive
```

<a id="sym-830947"></a>

## FAvaEditor::CanActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 46 · prototype

```
bool FAvaEditor::CanActivate() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830879)

<a id="sym-830948"></a>

## FAvaEditor::ShouldAutoActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 47 · prototype

```
bool FAvaEditor::ShouldAutoActivate() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830880)

<a id="sym-830949"></a>

## FAvaEditor::SetAutoActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 48 · prototype

```
void FAvaEditor::SetAutoActivate(bool bInAutoActivate)
```

[Разбор связанной реализации](symbols-0831.md#sym-830881)

<a id="sym-830950"></a>

## FAvaEditor::CanDeactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 49 · prototype

```
bool FAvaEditor::CanDeactivate() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830882)

<a id="sym-830951"></a>

## FAvaEditor::SetToolkitHost

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 50 · prototype

```
void FAvaEditor::SetToolkitHost(TSharedRef<IToolkitHost> InToolkitHost)
```

[Разбор связанной реализации](symbols-0831.md#sym-830883)

<a id="sym-830952"></a>

## FAvaEditor::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 51 · prototype

```
void FAvaEditor::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0831.md#sym-830884)

<a id="sym-830953"></a>

## FAvaEditor::Save

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 52 · prototype

```
void FAvaEditor::Save()
```

[Разбор связанной реализации](symbols-0831.md#sym-830886)

<a id="sym-830954"></a>

## FAvaEditor::Load

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 53 · prototype

```
void FAvaEditor::Load()
```

[Разбор связанной реализации](symbols-0831.md#sym-830888)

<a id="sym-830955"></a>

## FAvaEditor::GetCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 54 · prototype

```
TSharedPtr<FUICommandList> FAvaEditor::GetCommandList() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830890)

<a id="sym-830956"></a>

## FAvaEditor::GetToolkitHost

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 55 · function

```
TSharedPtr<IToolkitHost> FAvaEditor::GetToolkitHost() const
```

Возвращает результат ToolkitHostWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает ToolkitHostWeak.Pin()
```

<a id="sym-830957"></a>

## FAvaEditor::GetTabManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 56 · prototype

```
TSharedPtr<FTabManager> FAvaEditor::GetTabManager() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830891)

<a id="sym-830958"></a>

## FAvaEditor::GetEditorModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 57 · prototype

```
FEditorModeTools * FAvaEditor::GetEditorModeTools() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830892)

<a id="sym-830959"></a>

## FAvaEditor::GetWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 58 · prototype

```
UWorld * FAvaEditor::GetWorld() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830893)

<a id="sym-830960"></a>

## FAvaEditor::OnSceneObjectChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 59 · prototype

```
void FAvaEditor::OnSceneObjectChanged()
```

[Разбор связанной реализации](symbols-0831.md#sym-830894)

<a id="sym-830961"></a>

## FAvaEditor::GetSceneObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 60 · prototype

```
UObject * FAvaEditor::GetSceneObject(EAvaEditorObjectQueryType InQueryType) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830896)

<a id="sym-830962"></a>

## FAvaEditor::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 61 · prototype

```
void FAvaEditor::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0831.md#sym-830897)

<a id="sym-830963"></a>

## FAvaEditor::UnregisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 62 · prototype

```
void FAvaEditor::UnregisterTabSpawners()
```

[Разбор связанной реализации](symbols-0831.md#sym-830899)

<a id="sym-830964"></a>

## FAvaEditor::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 63 · prototype

```
void FAvaEditor::ExtendToolbarMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830900)

<a id="sym-830965"></a>

## FAvaEditor::ExtendCreateSceneOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 64 · prototype

```
void FAvaEditor::ExtendCreateSceneOptions(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0831.md#sym-830902)

<a id="sym-830966"></a>

## FAvaEditor::CloseTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 65 · prototype

```
void FAvaEditor::CloseTabs()
```

[Разбор связанной реализации](symbols-0831.md#sym-830904)

<a id="sym-830967"></a>

## FAvaEditor::DockInLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 66 · prototype

```
FReply FAvaEditor::DockInLayout(FName InTabId)
```

[Разбор связанной реализации](symbols-0831.md#sym-830905)

<a id="sym-830968"></a>

## FAvaEditor::GetExtensions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 67 · prototype

```
TArray<TSharedRef<IAvaEditorExtension>> FAvaEditor::GetExtensions() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830906)

<a id="sym-830969"></a>

## FAvaEditor::FindExtensionImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 68 · prototype

```
TSharedPtr<IAvaEditorExtension> FAvaEditor::FindExtensionImpl(FAvaTypeId InExtensionId) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830907)

<a id="sym-830970"></a>

## FAvaEditor::AddTabSpawnerImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 69 · prototype

```
void FAvaEditor::AddTabSpawnerImpl(TSharedRef<IAvaTabSpawner> InTabSpawner)
```

[Разбор связанной реализации](symbols-0831.md#sym-830908)

<a id="sym-830971"></a>

## FAvaEditor::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 70 · prototype

```
void FAvaEditor::OnSelectionChanged(UObject * InSelection)
```

[Разбор связанной реализации](symbols-0831.md#sym-830934)

<a id="sym-830972"></a>

## FAvaEditor::EditCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 71 · prototype

```
bool FAvaEditor::EditCut()
```

[Разбор связанной реализации](symbols-0831.md#sym-830909)

<a id="sym-830973"></a>

## FAvaEditor::EditCopy

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 72 · prototype

```
bool FAvaEditor::EditCopy()
```

[Разбор связанной реализации](symbols-0831.md#sym-830910)

<a id="sym-830974"></a>

## FAvaEditor::EditPaste

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 73 · prototype

```
bool FAvaEditor::EditPaste()
```

[Разбор связанной реализации](symbols-0831.md#sym-830911)

<a id="sym-830975"></a>

## FAvaEditor::EditDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 74 · prototype

```
bool FAvaEditor::EditDuplicate()
```

[Разбор связанной реализации](symbols-0831.md#sym-830912)

<a id="sym-830976"></a>

## FAvaEditor::EditDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 75 · prototype

```
bool FAvaEditor::EditDelete()
```

[Разбор связанной реализации](symbols-0831.md#sym-830913)

<a id="sym-830977"></a>

## FAvaEditor::GetRootCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 76 · prototype

```
const TSharedPtr<FWorkspaceItem> & FAvaEditor::GetRootCategory() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830916)

<a id="sym-830978"></a>

## FAvaEditor::GetOutlinerCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 77 · prototype

```
const TSharedPtr<FWorkspaceItem> & FAvaEditor::GetOutlinerCategory() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830917)

<a id="sym-830979"></a>

## FAvaEditor::GetToolsCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 78 · prototype

```
const TSharedPtr<FWorkspaceItem> & FAvaEditor::GetToolsCategory() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830918)

<a id="sym-830980"></a>

## FAvaEditor::DeactivateExtensions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 81 · prototype

```
void FAvaEditor::DeactivateExtensions()
```

[Разбор связанной реализации](symbols-0831.md#sym-830919)

<a id="sym-830981"></a>

## FAvaEditor::NotifySceneObjectCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 85 · prototype

```
void FAvaEditor::NotifySceneObjectCreated(UObject * InSceneObject) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830921)

Комментарий исходника

```
Called when the scene object has been created for the first time
```

<a id="sym-830982"></a>

## FAvaEditor::CopyToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 87 · prototype

```
bool FAvaEditor::CopyToString(FString & OutCopyData) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830923)

<a id="sym-830983"></a>

## FAvaEditor::PasteFromString

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 89 · prototype

```
bool FAvaEditor::PasteFromString(FString & InPastedData) const
```

[Разбор связанной реализации](symbols-0831.md#sym-830925)

<a id="sym-830984"></a>

## FAvaEditor::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 91 · prototype

```
void FAvaEditor::BindDelegates()
```

[Разбор связанной реализации](symbols-0831.md#sym-830931)

<a id="sym-830985"></a>

## FAvaEditor::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 93 · prototype

```
void FAvaEditor::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0831.md#sym-830932)

<a id="sym-830986"></a>

## FAvaEditor::OnEnginePreExit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditor.h, строка 95 · prototype

```
void FAvaEditor::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-0831.md#sym-830933)

<a id="sym-830987"></a>

## FAvaEditorBuilder::~FAvaEditorBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorBuilder.cpp, строка 8 · function

```
FAvaEditorBuilder::~FAvaEditorBuilder()
```

AST · строки 8–11

```
10 Вызывает ensureAlwaysMsgf(bFinalized, TEXT("FAvaEditorBuilder being destroyed without having ever finalized!"))
```

<a id="sym-830988"></a>

## FAvaEditorBuilder::GetIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorBuilder.cpp, строка 13 · function

```
FName FAvaEditorBuilder::GetIdentifier() const
```

AST · строки 13–16

```
15 Возвращает Identifier
```

<a id="sym-830989"></a>

## FAvaEditorBuilder::SetIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorBuilder.cpp, строка 18 · function

```
FAvaEditorBuilder & FAvaEditorBuilder::SetIdentifier(FName InIdentifier)
```

Границы Ctags · строки 18–22

```
20 Записывает в Identifier значение InIdentifier
21 Возвращает *this
```

<a id="sym-830990"></a>

## FAvaEditorBuilder::Build

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorBuilder.cpp, строка 24 · function

```
TSharedRef<IAvaEditor> FAvaEditorBuilder::Build()
```

AST · строки 24–38

```
26 Вызывает checkf(!bFinalized, TEXT("Calling Build again on the same FAvaEditorBuilder is not allowed"))
28 Записывает в bFinalized значение true
30 Вызывает OnEditorBuild.Broadcast(*this)
32 Вызывает checkf(Provider.IsValid(), TEXT("Editor Provider invalid! Calling FAvaEditorBuilder::SetProvider prior to building the editor is compulsory"))
33 Вызывает Provider->Construct()
35 Объявляет — TSharedRef<IAvaEditor> Editor = CreateEditor();
36 Вызывает Editor->Construct()
37 Возвращает Editor
```

<a id="sym-830991"></a>

## FAvaEditorBuilder::CreateEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorBuilder.cpp, строка 40 · function

```
TSharedRef<IAvaEditor> FAvaEditorBuilder::CreateEditor()
```

AST · строки 40–43

```
42 Возвращает MakeShared<FAvaEditor>(*this)
```

<a id="sym-830992"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorCoreModule.cpp, строка 7 · function

```
IMPLEMENT_MODULE(FAvaEditorCoreModule,AvalancheEditorCore)
```

Передаёт управление FAvaLevelEditorCommands::Register без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 7–12

```
11 Вызывает FAvaLevelEditorCommands::Register()
```

<a id="sym-830993"></a>

## FAvaEditorCoreModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorCoreModule.cpp, строка 14 · function

```
void FAvaEditorCoreModule::ShutdownModule()
```

AST · строки 14–18

```
16 Вызывает FAvaLevelEditorCommands::Unregister()
17 Вызывает FAvaEditorExtensionTypeRegistry::Get().Shutdown()
```

<a id="sym-830994"></a>

## FAvaEditorCoreModule::GetOnExtendEditorToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorCoreModule.cpp, строка 20 · function

```
IAvaEditorCoreModule::FOnExtendEditorToolbar & FAvaEditorCoreModule::GetOnExtendEditorToolbar()
```

Границы Ctags · строки 20–23

```
22 Возвращает OnExtendEditorToolbar
```

<a id="sym-830995"></a>

## FAvaEditorCoreModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorCoreModule.h, строка 11 · prototype

```
void FAvaEditorCoreModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-830996"></a>

## FAvaEditorCoreModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorCoreModule.h, строка 12 · prototype

```
void FAvaEditorCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0831.md#sym-830993)

<a id="sym-830997"></a>

## FAvaEditorCoreModule::GetOnExtendEditorToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorCoreModule.h, строка 16 · prototype

```
FOnExtendEditorToolbar & FAvaEditorCoreModule::GetOnExtendEditorToolbar()
```

[Разбор связанной реализации](symbols-0831.md#sym-830994)

Комментарий исходника

```
~ Begin IAvaEditorCoreModule
```

<a id="sym-830998"></a>

## FAvaEditorCoreStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorCoreStyle.cpp, строка 8 · function

```
FAvaEditorCoreStyle & FAvaEditorCoreStyle::Get()
```

Границы Ctags · строки 8–12

```
10 Объявляет — static FAvaEditorCoreStyle Instance;
11 Возвращает Instance
```

<a id="sym-830999"></a>

## FAvaEditorCoreStyle::FAvaEditorCoreStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorCoreStyle.cpp, строка 14 · function

```
FAvaEditorCoreStyle::FAvaEditorCoreStyle()
```

AST · строки 14–28

```
15 Инициализирует — : FSlateStyleSet(TEXT("AvaEditorCore"))
17 Объявляет — const FVector2f Icon16(16.f);
19 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
20 Вызывает check(Plugin.IsValid())
22 Вызывает FSlateStyleSet::SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
23 Вызывает FSlateStyleSet::SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
25 Вызывает Set("Icons.MotionDesign", new IMAGE_BRUSH_SVG("Icons/MotionDesign_16", Icon16))
27 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-831000"></a>

## FAvaEditorCoreStyle::~FAvaEditorCoreStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorCoreStyle.cpp, строка 30 · function

```
FAvaEditorCoreStyle::~FAvaEditorCoreStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

