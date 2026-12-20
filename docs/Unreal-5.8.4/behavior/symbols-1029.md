# Записи 1028001–1029000

[По модулям](README.md) · [Предыдущий том](symbols-1028.md) · [Следующий том](symbols-1030.md)

<a id="sym-1028001"></a>

## FMaterialProxySettingsCustomizations::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.cpp, строка 40 · function

```
void FMaterialProxySettingsCustomizations::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 40–51

```
42 Операция — HeaderRow. NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ StructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1028002"></a>

## FMaterialProxySettingsCustomizations::UseNativeProxyLODTool

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.cpp, строка 53 · function

```
bool FMaterialProxySettingsCustomizations::UseNativeProxyLODTool() const
```

AST · строки 53–57

```
55 Объявляет — IMeshMerging* MergeModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface").GetMeshMergingInterface();
56 Возвращает MergeModule && MergeModule->GetName().Equals("ProxyLODMeshMerging")
```

<a id="sym-1028003"></a>

## FMaterialProxySettingsCustomizations::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.cpp, строка 59 · function

```
void FMaterialProxySettingsCustomizations::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 59–150

```
62 Объявляет — uint32 NumChildren;
63 Вызывает StructPropertyHandle->GetNumChildren( NumChildren )
64 Объявляет — TMap<FName, TSharedPtr< IPropertyHandle > > PropertyHandles;
65 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
67   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle( ChildIndex ).ToSharedRef();
68   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
70   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
75 Объявляет — static bool bUseNativeTool = UseNativeProxyLODTool();
79 Записывает в TextureSizingTypeHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, TextureSizingType))
80 Записывает в TextureSizeHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, TextureSize))
81 Записывает в MeshMinDrawDistanceHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, MeshMinDrawDistance))
82 Вызывает PropertyTextureSizeHandles.Add(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, DiffuseTextureSize)))
83 Вызывает PropertyTextureSizeHandles.Add(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, NormalTextureSize)))
84 Вызывает PropertyTextureSizeHandles.Add(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, MetallicTextureSize)))
85 Вызывает PropertyTextureSizeHandles.Add(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, RoughnessTextureSize)))
86 Вызывает PropertyTextureSizeHandles.Add(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, SpecularTextureSize)))
87 Вызывает PropertyTextureSizeHandles.Add(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, EmissiveTextureSize)))
88 Вызывает PropertyTextureSizeHandles.Add(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, OpacityTextureSize)))
89 Вызывает PropertyTextureSizeHandles.Add(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, OpacityMaskTextureSize)))
90 Вызывает PropertyTextureSizeHandles.Add(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, AmbientOcclusionTextureSize)))
91 Вызывает PropertyTextureSizeHandles.Add(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, TangentTextureSize)))
92 Вызывает PropertyTextureSizeHandles.Add(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, AnisotropyTextureSize)))
94 Если (PropertyHandles.Contains(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, MaterialMergeType)))
96   Записывает в MergeTypeHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, MaterialMergeType))
99 Записывает в GutterSpaceHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, GutterSpace))
101 Объявляет — auto Parent = StructPropertyHandle->GetParentHandle();
103 Цикл — for( auto Iter(PropertyHandles.CreateIterator()); Iter; ++Iter )
106   Если (PropertyTextureSizeHandles.Contains(Iter.Value()))
108     Объявляет — IDetailPropertyRow& SizeRow = ChildBuilder.AddProperty(Iter.Value().ToSharedRef());
109     Вызывает SizeRow.Visibility(TAttribute<EVisibility>(this, &FMaterialProxySettingsCustomizations::AreManualOverrideTextureSizesEnabled))
110     Вызывает AddTextureSizeClamping(Iter.Value())
112   Иначе
112     Если (Iter.Value() == TextureSizeHandle)
114       Объявляет — IDetailPropertyRow& SettingsRow = ChildBuilder.AddProperty(Iter.Value().ToSharedRef());
115       Вызывает SettingsRow.Visibility(TAttribute<EVisibility>(this, &FMaterialProxySettingsCustomizations::IsTextureSizeEnabled))
116       Вызывает AddTextureSizeClamping(Iter.Value())
118     Иначе
118       Если (Iter.Value() == GutterSpaceHandle)
120         Объявляет — IDetailPropertyRow& SettingsRow = ChildBuilder.AddProperty(Iter.Value().ToSharedRef());
121         Вызывает SettingsRow.Visibility(TAttribute<EVisibility>(this, &FMaterialProxySettingsCustomizations::IsSimplygonMaterialMergingVisible))
123       Иначе
123         Если (Iter.Value() == TextureSizingTypeHandle)
126           Если (bUseNativeTool)
128             Объявляет — TSharedPtr<FPropertyRestriction> EnumRestriction = MakeShareable(new FPropertyRestriction(LOCTEXT("NoSupport", "Unable to support this option in Merge Actor")));
129             Объявляет — const UEnum* const TextureSizingTypeEnum = StaticEnum<ETextureSizingType>();
130             Вызывает EnumRestriction->AddHiddenValue(TextureSizingTypeEnum->GetNameStringByValue((uint8)ETextureSizingType::TextureSizingType_UseSimplygonAutomaticSizing))
131             Вызывает TextureSizingTypeHandle->AddRestriction(EnumRestriction.ToSharedRef())
134           Вызывает ChildBuilder.AddProperty(Iter.Value().ToSharedRef())
136         Иначе
136           Если (Iter.Value() == MeshMinDrawDistanceHandle)
138             Объявляет — IDetailPropertyRow& SettingsRow = ChildBuilder.AddProperty(Iter.Value().ToSharedRef());
139             Вызывает SettingsRow.Visibility(TAttribute<EVisibility>(this, &FMaterialProxySettingsCustomizations::IsMeshMinDrawDistanceVisible))
141           Иначе
141             Если (Iter.Value() == MergeTypeHandle)
145             Иначе
147               Вызывает ChildBuilder.AddProperty(Iter.Value().ToSharedRef())
```

<a id="sym-1028004"></a>

## FMaterialProxySettingsCustomizations::AddTextureSizeClamping

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.cpp, строка 152 · function

```
void FMaterialProxySettingsCustomizations::AddTextureSizeClamping(TSharedPtr<IPropertyHandle> TextureSizeProperty)
```

AST · строки 152–176

```
154 Объявляет — TSharedPtr<IPropertyHandle> PropertyX = TextureSizeProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIntPoint, X));
155 Объявляет — TSharedPtr<IPropertyHandle> PropertyY = TextureSizeProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIntPoint, Y));
160 Объявляет — const int32 TmpMaxSize = FMath::FloorToInt(FMath::Sqrt(static_cast<float>(MAX_int32) / 16));
161 Объявляет — const int32 MaxProxyTextureResolution = FMath::Min(TmpMaxSize, (int32)GetMax2DTextureDimension());
163 Объявляет — const FString MaxTextureResolutionString = FString::FromInt(MaxProxyTextureResolution);
164 Вызывает TextureSizeProperty->GetProperty()->SetMetaData(TEXT("ClampMax"), *MaxTextureResolutionString)
165 Вызывает TextureSizeProperty->GetProperty()->SetMetaData(TEXT("UIMax"), *MaxTextureResolutionString)
166 Вызывает PropertyX->SetInstanceMetaData(TEXT("ClampMax"), *MaxTextureResolutionString)
167 Вызывает PropertyX->SetInstanceMetaData(TEXT("UIMax"), *MaxTextureResolutionString)
168 Вызывает PropertyY->SetInstanceMetaData(TEXT("ClampMax"), *MaxTextureResolutionString)
169 Вызывает PropertyY->SetInstanceMetaData(TEXT("UIMax"), *MaxTextureResolutionString)
171 Объявляет — const FString MinTextureResolutionString("1");
172 Вызывает PropertyX->SetInstanceMetaData(TEXT("ClampMin"), *MinTextureResolutionString)
173 Вызывает PropertyX->SetInstanceMetaData(TEXT("UIMin"), *MinTextureResolutionString)
174 Вызывает PropertyY->SetInstanceMetaData(TEXT("ClampMin"), *MinTextureResolutionString)
175 Вызывает PropertyY->SetInstanceMetaData(TEXT("UIMin"), *MinTextureResolutionString)
```

<a id="sym-1028005"></a>

## FMaterialProxySettingsCustomizations::AreManualOverrideTextureSizesEnabled

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.cpp, строка 178 · function

```
EVisibility FMaterialProxySettingsCustomizations::AreManualOverrideTextureSizesEnabled() const
```

AST · строки 178–189

```
180 Объявляет — uint8 TypeValue;
181 Вызывает TextureSizingTypeHandle->GetValue(TypeValue)
183 Если (TypeValue == TextureSizingType_UseManualOverrideTextureSize)
185   Возвращает EVisibility::Visible
188 Возвращает EVisibility::Hidden
```

<a id="sym-1028006"></a>

## FMaterialProxySettingsCustomizations::IsTextureSizeEnabled

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.cpp, строка 191 · function

```
EVisibility FMaterialProxySettingsCustomizations::IsTextureSizeEnabled() const
```

AST · строки 191–202

```
193 Объявляет — uint8 TypeValue;
194 Вызывает TextureSizingTypeHandle->GetValue(TypeValue)
196 Если (TypeValue == TextureSizingType_UseSingleTextureSize || TypeValue == TextureSizingType_UseAutomaticBiasedSizes)
198   Возвращает EVisibility::Visible
201 Возвращает EVisibility::Hidden
```

<a id="sym-1028007"></a>

## FMaterialProxySettingsCustomizations::IsSimplygonMaterialMergingVisible

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.cpp, строка 204 · function

```
EVisibility FMaterialProxySettingsCustomizations::IsSimplygonMaterialMergingVisible() const
```

AST · строки 204–213

```
206 Объявляет — uint8 MergeType = EMaterialMergeType::MaterialMergeType_Default;
207 Если (MergeTypeHandle.IsValid())
209   Вызывает MergeTypeHandle->GetValue(MergeType)
212 Возвращает ( MergeType == EMaterialMergeType::MaterialMergeType_Simplygon ) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1028008"></a>

## FMaterialProxySettingsCustomizations::IsMeshMinDrawDistanceVisible

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.cpp, строка 215 · function

```
EVisibility FMaterialProxySettingsCustomizations::IsMeshMinDrawDistanceVisible() const
```

AST · строки 215–229

```
217 Объявляет — uint8 TypeValue;
218 Вызывает TextureSizingTypeHandle->GetValue(TypeValue)
219 Если (TypeValue != TextureSizingType_AutomaticFromMeshDrawDistance)
221   Возвращает EVisibility::Hidden
224 Объявляет — TArray<UObject*> OutersList;
225 Вызывает MeshMinDrawDistanceHandle->GetOuterObjects(OutersList)
226 Объявляет — const bool bEditingHLODLayer = Algo::AnyOf(OutersList, [](UObject* Outer) { return Outer->IsInA(UHLODLayer::StaticClass()); });
228 Возвращает bEditingHLODLayer ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1028009"></a>

## FMaterialProxySettingsCustomizations::IsMeshMinDrawDistanceVisible::__anonf2d0a4520102

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.cpp, строка 226 · function

```
FMaterialProxySettingsCustomizations::IsMeshMinDrawDistanceVisible::__anonf2d0a4520102(UObject* Outer)
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — []
226 Возвращает Outer->IsInA(UHLODLayer::StaticClass())
```

<a id="sym-1028010"></a>

## FMaterialProxySettingsCustomizations::MakeInstance

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMaterialProxySettingsCustomizations::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1028000)

<a id="sym-1028011"></a>

## FMaterialProxySettingsCustomizations::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.h, строка 19 · prototype

```
void FMaterialProxySettingsCustomizations::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028001)

Комментарий исходника

```
IPropertyTypeCustomization instance
```

<a id="sym-1028012"></a>

## FMaterialProxySettingsCustomizations::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.h, строка 20 · prototype

```
void FMaterialProxySettingsCustomizations::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028003)

<a id="sym-1028013"></a>

## FMaterialProxySettingsCustomizations::AddTextureSizeClamping

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.h, строка 22 · prototype

```
void FMaterialProxySettingsCustomizations::AddTextureSizeClamping(TSharedPtr<IPropertyHandle> TextureSizeProperty)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028004)

<a id="sym-1028014"></a>

## FMaterialProxySettingsCustomizations::UseNativeProxyLODTool

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.h, строка 23 · prototype

```
bool FMaterialProxySettingsCustomizations::UseNativeProxyLODTool() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028002)

<a id="sym-1028015"></a>

## FMaterialProxySettingsCustomizations::AreManualOverrideTextureSizesEnabled

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.h, строка 26 · prototype

```
EVisibility FMaterialProxySettingsCustomizations::AreManualOverrideTextureSizesEnabled() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028005)

<a id="sym-1028016"></a>

## FMaterialProxySettingsCustomizations::IsTextureSizeEnabled

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.h, строка 27 · prototype

```
EVisibility FMaterialProxySettingsCustomizations::IsTextureSizeEnabled() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028006)

<a id="sym-1028017"></a>

## FMaterialProxySettingsCustomizations::IsSimplygonMaterialMergingVisible

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.h, строка 29 · prototype

```
EVisibility FMaterialProxySettingsCustomizations::IsSimplygonMaterialMergingVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028007)

<a id="sym-1028018"></a>

## FMaterialProxySettingsCustomizations::IsMeshMinDrawDistanceVisible

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.h, строка 31 · prototype

```
EVisibility FMaterialProxySettingsCustomizations::IsMeshMinDrawDistanceVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028008)

<a id="sym-1028019"></a>

## FMaterialShadingModelCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MaterialShadingModelCustomization.cpp, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FMaterialShadingModelCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FMaterialShadingModelCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable( new FMaterialShadingModelCustomization )
```

<a id="sym-1028020"></a>

## FMaterialShadingModelCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MaterialShadingModelCustomization.cpp, строка 25 · function

```
void FMaterialShadingModelCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 25–64

```
28 Объявляет — bool bShouldHideFromMaterialExpression = true;
31 Если (PropertyHandle->GetNumOuterObjects() == 1)
33   Объявляет — TArray<UObject*> OuterObjects;
34   Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
37   Если (OuterObjects[0]->IsA<UMaterial>() || OuterObjects[0]->IsA<UMaterialEditorInstanceConstant>())
39     Записывает в bShouldHideFromMaterialExpression значение false
44 Если (bShouldHideFromMaterialExpression)
46   Объявляет — TSharedPtr<FPropertyRestriction> EnumRestriction = MakeShareable(new FPropertyRestriction(NSLOCTEXT("MaterialShadingModel", "FromMaterialExpression", "FromMaterialExpression is only available on UMaterial")));
47   Объявляет — const UEnum* const MaterialShadingModelEnum = StaticEnum<EMaterialShadingModel>();
48   Вызывает EnumRestriction->AddHiddenValue(MaterialShadingModelEnum->GetNameStringByValue((int64)EMaterialShadingModel::MSM_FromMaterialExpression))
49   Вызывает PropertyHandle->AddRestriction(EnumRestriction.ToSharedRef())
53 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(150.0f) // To fit the longer names .MaxDesiredWidth(0.0f) // Don't care [ PropertyCustomizationHelpers::MakePropertyComboBox(PropertyHandle) ]
```

<a id="sym-1028021"></a>

## FMaterialShadingModelCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MaterialShadingModelCustomization.h, строка 13 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMaterialShadingModelCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028019)

<a id="sym-1028022"></a>

## FMaterialShadingModelCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MaterialShadingModelCustomization.h, строка 16 · prototype

```
void FMaterialShadingModelCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028020)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-1028023"></a>

## FMaterialShadingModelCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MaterialShadingModelCustomization.h, строка 17 · function

```
void FMaterialShadingModelCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1028024"></a>

## FMathStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 49 · function

```
TSharedRef<IPropertyTypeCustomization> FMathStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMathStructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает MakeShareable(new FMathStructCustomization)
```

<a id="sym-1028025"></a>

## FMathStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 55 · function

```
void FMathStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 55–60

```
57 Вызывает SortedChildHandles.Empty()
58 Вызывает GetSortedChildren(StructPropertyHandle, SortedChildHandles)
59 Вызывает MakeHeaderRow(StructPropertyHandle, HeaderRow)
```

<a id="sym-1028026"></a>

## FMathStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 63 · function

```
void FMathStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 63–78

```
66 Если (SortedChildHandles.Num() == 0)
68   Вызывает GetSortedChildren(StructPropertyHandle, SortedChildHandles)
71 Цикл — for (int32 ChildIndex = 0; ChildIndex < SortedChildHandles.Num(); ++ChildIndex)
73   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = SortedChildHandles[ChildIndex];
76   Вызывает StructBuilder.AddProperty(ChildHandle)
```

<a id="sym-1028027"></a>

## MathStructCustomization::ScaleStructComponent

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 82 · function

```
double MathStructCustomization::ScaleStructComponent(double Val,double Scale)
```

AST · строки 82–85

```
84 Возвращает Val * Scale
```

<a id="sym-1028028"></a>

## MathStructCustomization::NormalizePropertyVector

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 88 · function

```
void MathStructCustomization::NormalizePropertyVector(TWeakPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 88–121

```
90 Объявляет — double SquareSum = 0;
91 Объявляет — TSharedPtr<IPropertyHandle> Property = PropertyHandle.Pin();
93 Объявляет — uint32 NumChildren;
94 Вызывает Property->GetNumChildren(NumChildren)
97 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
99   Объявляет — TSharedPtr<IPropertyHandle> Child = Property->GetChildHandle(ChildIndex);
100   Объявляет — FProperty* ChildProperty = Child->GetProperty();
101   Объявляет — NumericType Val;
102   Вызывает Child->GetValue(Val)
103   Обновляет SquareSum операцией += с Val * Val
105 Если (SquareSum > UE_SMALL_NUMBER * UE_SMALL_NUMBER)
108   Объявляет — double Scale = FMath::InvSqrt(SquareSum);
111   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
113     Объявляет — TSharedPtr<IPropertyHandle> Child = Property->GetChildHandle(ChildIndex);
114     Объявляет — FProperty* ChildProperty = Child->GetProperty();
115     Объявляет — NumericType Val;
116     Вызывает Child->GetValue(Val)
117     Объявляет — NumericType Result = (NumericType)ScaleStructComponent(Val, Scale);
118     Вызывает Child->SetValue(Result)
```

<a id="sym-1028029"></a>

## MathStructCustomization::IsFloatVector

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 123 · function

```
bool MathStructCustomization::IsFloatVector(TSharedRef<class IPropertyHandle> & PropertyHandle)
```

AST · строки 123–134

```
126 Объявляет — TSharedPtr<IPropertyHandle> Child = PropertyHandle->GetChildHandle(0);
127 Если (Child)
129   Объявляет — FNumericProperty* ChildProperty = CastField<FNumericProperty>(Child->GetProperty());
131   Возвращает ChildProperty && ChildProperty->IsFloatingPoint()
133 Возвращает false
```

<a id="sym-1028030"></a>

## FMathStructCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 137 · function

```
void FMathStructCustomization::MakeHeaderRow(TSharedRef<class IPropertyHandle> & StructPropertyHandle,FDetailWidgetRow & Row)
```

AST · строки 137–241

```
139 Объявляет — TWeakPtr<IPropertyHandle> StructWeakHandlePtr = StructPropertyHandle;
141 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
143 Операция — Row.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() // Make enough space for each child handle .MinDesiredWidth(125.0f * static_cast<float>(SortedChildHandles.Num())) .MaxDesiredWidth(125.0f * static_cast<float>(SortedChildHandles.Num())) [ SAssignNew(HorizontalBox, SHorizontalBox) .IsEnabled(this, &FMathStructCustomization::IsValueEnabled, StructWeakHandlePtr) ]
156 Цикл — for (int32 ChildIndex = 0; ChildIndex < SortedChildHandles.Num(); ++ChildIndex)
158   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = SortedChildHandles[ChildIndex];
161   Вызывает ChildHandle->SetInstanceMetaData(TEXT("UIMin"), StructPropertyHandle->GetMetaData(TEXT("UIMin")))
162   Вызывает ChildHandle->SetInstanceMetaData(TEXT("UIMax"), StructPropertyHandle->GetMetaData(TEXT("UIMax")))
163   Вызывает ChildHandle->SetInstanceMetaData(TEXT("SliderExponent"), StructPropertyHandle->GetMetaData(TEXT("SliderExponent")))
164   Вызывает ChildHandle->SetInstanceMetaData(TEXT("Delta"), StructPropertyHandle->GetMetaData(TEXT("Delta")))
165   Вызывает ChildHandle->SetInstanceMetaData(TEXT("LinearDeltaSensitivity"), StructPropertyHandle->GetMetaData(TEXT("LinearDeltaSensitivity")))
166   Вызывает ChildHandle->SetInstanceMetaData(TEXT("ShiftMultiplier"), StructPropertyHandle->GetMetaData(TEXT("ShiftMultiplier")))
167   Вызывает ChildHandle->SetInstanceMetaData(TEXT("CtrlMultiplier"), StructPropertyHandle->GetMetaData(TEXT("CtrlMultiplier")))
168   Вызывает ChildHandle->SetInstanceMetaData(TEXT("SupportDynamicSliderMaxValue"), StructPropertyHandle->GetMetaData(TEXT("SupportDynamicSliderMaxValue")))
169   Вызывает ChildHandle->SetInstanceMetaData(TEXT("SupportDynamicSliderMinValue"), StructPropertyHandle->GetMetaData(TEXT("SupportDynamicSliderMinValue")))
170   Вызывает ChildHandle->SetInstanceMetaData(TEXT("ClampMin"), StructPropertyHandle->GetMetaData(TEXT("ClampMin")))
171   Вызывает ChildHandle->SetInstanceMetaData(TEXT("ClampMax"), StructPropertyHandle->GetMetaData(TEXT("ClampMax")))
174   Если (FStructProperty* StructProp = CastField<FStructProperty>(StructPropertyHandle->GetProperty()))
176     Если (StructProp->Struct == TBaseStructure<FRotator>::Get())
178       Объявляет — const static int32 EUnitNamespaceSize = FCString::Strlen(TEXT("EUnit::"));
179       Вызывает ChildHandle->SetInstanceMetaData(TEXT("Units"), UEnum::GetValueAsString(EUnit::Degrees).RightChop(EUnitNamespaceSize))
183   Объявляет — const bool bLastChild = SortedChildHandles.Num()-1 == ChildIndex;
186   Объявляет — TSharedRef<SWidget> NumericEntryBox = MakeChildWidget(StructPropertyHandle, ChildHandle);
187   Вызывает NumericEntryBoxWidgetList.Add(NumericEntryBox)
189   Операция — HorizontalBox->AddSlot() .Padding(FMargin(0.0f, 2.0f, bLastChild ? 0.0f : 3.0f, 2.0f)) [ NumericEntryBox ]
196 Если (StructPropertyHandle->HasMetaData("AllowPreserveRatio"))
198   Если (!GConfig->GetBool(TEXT("SelectionDetails"), *(StructPropertyHandle->GetProperty()->GetName() + TEXT("_PreserveScaleRatio")), bPreserveScaleRatio, GEditorPerProjectIni))
200     Записывает в bPreserveScaleRatio значение true
203   Операция — HorizontalBox->AddSlot() .AutoWidth() .MaxWidth(18.0f) .VAlign(VAlign_Center) [ // Add a checkbox to toggle between preserving the ratio of x,y,z components of scale when a value is entered SNew(SCheckBox) .IsChecked(this, &FMathStructCustomization::IsPreserveScaleRatioChecked) .OnCheckStateChanged(this, &FMathStructCustomization::OnPreserveScaleRatioToggled, StructWeakHandlePtr) .Style(FAppStyle::Get(), "TransparentCheckBox") .ToolTipText(LOCTEXT("PreserveScaleToolTip", "When locked, all axis values scale together so the object maintains its proportions in all directions.")) [ SNew(SImage) .Image(this, &FMathStructCustomization::GetPreserveScaleRatioImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
222 Если (StructPropertyHandle->HasMetaData("ShowNormalize") && MathStructCustomization::IsFloatVector(StructPropertyHandle))
224   Операция — HorizontalBox->AddSlot() .AutoWidth() .MaxWidth(18.0f) .VAlign(VAlign_Center) [ // Add a button to scale the vector uniformly to achieve a unit vector SNew(SButton) .OnClicked(this, &FMathStructCustomization::OnNormalizeClicked, StructWeakHandlePtr) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ToolTipText(LOCTEXT("NormalizeToolTip", "When clicked, if the vector is large enough, it scales the vector uniformly to achieve a unit vector (vector with a length of 1)")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("Icons.Normalize"))) ] ]
```

<a id="sym-1028031"></a>

## FMathStructCustomization::GetPreserveScaleRatioImage

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 243 · function

```
const FSlateBrush * FMathStructCustomization::GetPreserveScaleRatioImage() const
```

AST · строки 243–246

```
245 Возвращает bPreserveScaleRatio ? FAppStyle::GetBrush(TEXT("Icons.Lock")) : FAppStyle::GetBrush(TEXT("Icons.Unlock"))
```

<a id="sym-1028032"></a>

## FMathStructCustomization::IsPreserveScaleRatioChecked

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 248 · function

```
ECheckBoxState FMathStructCustomization::IsPreserveScaleRatioChecked() const
```

Выбирает возвращаемое выражение по условию bPreserveScaleRatio. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 248–251

```
250 Возвращает bPreserveScaleRatio ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1028033"></a>

## FMathStructCustomization::OnPreserveScaleRatioToggled

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 253 · function

```
void FMathStructCustomization::OnPreserveScaleRatioToggled(ECheckBoxState NewState,TWeakPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 253–262

```
255 Записывает в bPreserveScaleRatio значение (NewState == ECheckBoxState::Checked) ? true : false
257 Если (PropertyHandle.IsValid() && PropertyHandle.Pin()->GetProperty())
259   Объявляет — FString SettingKey = (PropertyHandle.Pin()->GetProperty()->GetName() + TEXT("_PreserveScaleRatio"));
260   Вызывает GConfig->SetBool(TEXT("SelectionDetails"), *SettingKey, bPreserveScaleRatio, GEditorPerProjectIni)
```

<a id="sym-1028034"></a>

## FMathStructCustomization::OnNormalizeClicked

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 264 · function

```
FReply FMathStructCustomization::OnNormalizeClicked(TWeakPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 264–281

```
266 Если (PropertyHandle.IsValid())
268   Объявляет — TSharedPtr<IPropertyHandle> Property = PropertyHandle.Pin();
269   Объявляет — TSharedRef<IPropertyHandle> PropertyRef = Property.ToSharedRef();
271   Если (MathStructCustomization::IsFloatVector(PropertyRef))
273     Вызывает MathStructCustomization::NormalizePropertyVector<double>(Property)
275   Иначе
277     Вызывает ensureMsgf(false, TEXT("Unsupported type to Normalize"))
280 Возвращает FReply::Handled()
```

<a id="sym-1028035"></a>

## FMathStructCustomization::GetSortedChildren

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 283 · function

```
void FMathStructCustomization::GetSortedChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,TArray<TSharedRef<IPropertyHandle>> & OutChildren)
```

AST · строки 283–292

```
285 Объявляет — uint32 NumChildren;
286 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
288 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
290   Вызывает OutChildren.Add(StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef())
```

<a id="sym-1028036"></a>

## FMathStructCustomization::ExtractNumericMetadata

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 296 · function

```
void FMathStructCustomization::ExtractNumericMetadata(TSharedRef<IPropertyHandle> & PropertyHandle,TOptional<NumericType> & MinValue,TOptional<NumericType> & MaxValue,TOptional<NumericType> & SliderMinValue,TOptional<NumericType> & SliderMaxValue,NumericType & SliderExponent,NumericType & Delta,int32 & ShiftMouseMovePixelPerDelta,bool & bSupportDynamicSliderMaxValue,bool & bSupportDynamicSliderMinValue)
```

AST · строки 296–312

```
301 Объявляет — FNumericMetadata<NumericType> Metadata;
302 Вызывает ExtractNumericMetadata(PropertyHandle, Metadata)
304 Записывает в MinValue значение Metadata.MinValue
305 Записывает в MaxValue значение Metadata.MaxValue
306 Записывает в SliderMinValue значение Metadata.SliderMinValue
307 Записывает в SliderMaxValue значение Metadata.SliderMaxValue
308 Записывает в SliderExponent значение Metadata.SliderExponent
309 Записывает в Delta значение Metadata.Delta
310 Записывает в bSupportDynamicSliderMaxValue значение Metadata.bSupportDynamicSliderMaxValue
311 Записывает в bSupportDynamicSliderMinValue значение Metadata.bSupportDynamicSliderMinValue
```

<a id="sym-1028037"></a>

## FMathStructCustomization::ExtractNumericMetadata

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 316 · prototype

```
void FMathStructCustomization::ExtractNumericMetadata(TSharedRef<IPropertyHandle> & PropertyHandle,TOptional<float> & MinValue,TOptional<float> & MaxValue,TOptional<float> & SliderMinValue,TOptional<float> & SliderMaxValue,float & SliderExponent,float & Delta,int32 & ShiftMouseMovePixelPerDelta,bool & bSupportDynamicSliderMaxValue,bool & bSupportDynamicSliderMinValue)
```

Употребления имени в той же области · [строка 456](symbols-1027.md#sym-1026484) · [строка 693](symbols-1027.md#sym-1026495) · [строка 451](symbols-1029.md#sym-1028042)

Комментарий исходника

```
Explicitly instantiate the deprecated overload for the four types that we had implicit instantiations
for at time of deprecation (float, double, int32, uint8), since we no longer implicitly instantiate
it in this file due to using the other overload.
```

<a id="sym-1028038"></a>

## FMathStructCustomization::ExtractNumericMetadata

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 320 · prototype

```
void FMathStructCustomization::ExtractNumericMetadata(TSharedRef<IPropertyHandle> & PropertyHandle,TOptional<double> & MinValue,TOptional<double> & MaxValue,TOptional<double> & SliderMinValue,TOptional<double> & SliderMaxValue,double & SliderExponent,double & Delta,int32 & ShiftMouseMovePixelPerDelta,bool & bSupportDynamicSliderMaxValue,bool & bSupportDynamicSliderMinValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 456](symbols-1027.md#sym-1026484) · [строка 693](symbols-1027.md#sym-1026495) · [строка 451](symbols-1029.md#sym-1028042)

<a id="sym-1028039"></a>

## FMathStructCustomization::ExtractNumericMetadata

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 324 · prototype

```
void FMathStructCustomization::ExtractNumericMetadata(TSharedRef<IPropertyHandle> & PropertyHandle,TOptional<int32> & MinValue,TOptional<int32> & MaxValue,TOptional<int32> & SliderMinValue,TOptional<int32> & SliderMaxValue,int32 & SliderExponent,int32 & Delta,int32 & ShiftMouseMovePixelPerDelta,bool & bSupportDynamicSliderMaxValue,bool & bSupportDynamicSliderMinValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 456](symbols-1027.md#sym-1026484) · [строка 693](symbols-1027.md#sym-1026495) · [строка 451](symbols-1029.md#sym-1028042)

<a id="sym-1028040"></a>

## FMathStructCustomization::ExtractNumericMetadata

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 328 · prototype

```
void FMathStructCustomization::ExtractNumericMetadata(TSharedRef<IPropertyHandle> & PropertyHandle,TOptional<uint8> & MinValue,TOptional<uint8> & MaxValue,TOptional<uint8> & SliderMinValue,TOptional<uint8> & SliderMaxValue,uint8 & SliderExponent,uint8 & Delta,int32 & ShiftMouseMovePixelPerDelta,bool & bSupportDynamicSliderMaxValue,bool & bSupportDynamicSliderMinValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 456](symbols-1027.md#sym-1026484) · [строка 693](symbols-1027.md#sym-1026495) · [строка 451](symbols-1029.md#sym-1028042)

<a id="sym-1028041"></a>

## FMathStructCustomization::ExtractNumericMetadata

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 335 · function

```
void FMathStructCustomization::ExtractNumericMetadata(TSharedRef<IPropertyHandle> & PropertyHandle,FNumericMetadata<NumericType> & MetadataOut)
```

AST · строки 335–442

```
337 Объявляет — const FString& MetaUIMinString = PropertyHandle->GetMetaData(TEXT("UIMin"));
338 Объявляет — const FString& MetaUIMaxString = PropertyHandle->GetMetaData(TEXT("UIMax"));
339 Объявляет — const FString& SliderExponentString = PropertyHandle->GetMetaData(TEXT("SliderExponent"));
340 Объявляет — const FString& DeltaString = PropertyHandle->GetMetaData(TEXT("Delta"));
341 Объявляет — const FString& LinearDeltaSensitivityString = PropertyHandle->GetMetaData(TEXT("LinearDeltaSensitivity"));
342 Объявляет — const FString& ShiftMultiplierString = PropertyHandle->GetMetaData(TEXT("ShiftMultiplier"));
343 Объявляет — const FString& CtrlMultiplierString = PropertyHandle->GetMetaData(TEXT("CtrlMultiplier"));
344 Объявляет — const FString& SupportDynamicSliderMaxValueString = PropertyHandle->GetMetaData(TEXT("SupportDynamicSliderMaxValue"));
345 Объявляет — const FString& SupportDynamicSliderMinValueString = PropertyHandle->GetMetaData(TEXT("SupportDynamicSliderMinValue"));
346 Объявляет — const FString& ClampMinString = PropertyHandle->GetMetaData(TEXT("ClampMin"));
347 Объявляет — const FString& ClampMaxString = PropertyHandle->GetMetaData(TEXT("ClampMax"));
350 Объявляет — const FString& UIMinString = MetaUIMinString.Len() ? MetaUIMinString : ClampMinString;
351 Объявляет — const FString& UIMaxString = MetaUIMaxString.Len() ? MetaUIMaxString : ClampMaxString;
352 Объявляет — bool bAllowSpin = !PropertyHandle->GetBoolMetaData(TEXT("NoSpinBox"));
354 Объявляет — NumericType ClampMin = TNumericLimits<NumericType>::Lowest();
355 Объявляет — NumericType ClampMax = TNumericLimits<NumericType>::Max();
357 Если (!ClampMinString.IsEmpty())
359   Вызывает TTypeFromString<NumericType>::FromString(ClampMin, *ClampMinString)
362 Если (!ClampMaxString.IsEmpty())
364   Вызывает TTypeFromString<NumericType>::FromString(ClampMax, *ClampMaxString)
367 Объявляет — NumericType UIMin = TNumericLimits<NumericType>::Lowest();
368 Объявляет — NumericType UIMax = TNumericLimits<NumericType>::Max();
369 Вызывает TTypeFromString<NumericType>::FromString(UIMin, *UIMinString)
370 Вызывает TTypeFromString<NumericType>::FromString(UIMax, *UIMaxString)
372 Записывает в MetadataOut.SliderExponent значение NumericType(1)
374 Если (SliderExponentString.Len())
376   Вызывает TTypeFromString<NumericType>::FromString(MetadataOut.SliderExponent, *SliderExponentString)
379 Записывает в MetadataOut.Delta значение NumericType(0)
381 Если (DeltaString.Len())
383   Вызывает TTypeFromString<NumericType>::FromString(MetadataOut.Delta, *DeltaString)
386 Записывает в MetadataOut.LinearDeltaSensitivity значение 0
387 Если (LinearDeltaSensitivityString.Len())
389   Вызывает TTypeFromString<int32>::FromString(MetadataOut.LinearDeltaSensitivity, *LinearDeltaSensitivityString)
392 Записывает в MetadataOut.Delta значение (MetadataOut.LinearDeltaSensitivity != 0 && MetadataOut.Delta == NumericType(0)) ? NumericType(1) : MetadataOut.Delta
394 Записывает в MetadataOut.ShiftMultiplier значение 10.f
395 Если (ShiftMultiplierString.Len())
397   Вызывает TTypeFromString<float>::FromString(MetadataOut.ShiftMultiplier, *ShiftMultiplierString)
400 Записывает в MetadataOut.CtrlMultiplier значение 0.1f
401 Если (CtrlMultiplierString.Len())
403   Вызывает TTypeFromString<float>::FromString(MetadataOut.CtrlMultiplier, *CtrlMultiplierString)
406 Если (ClampMin >= ClampMax && (ClampMinString.Len() || ClampMaxString.Len()))
411 Объявляет — const NumericType ActualUIMin = FMath::Max(UIMin, ClampMin);
412 Объявляет — const NumericType ActualUIMax = FMath::Min(UIMax, ClampMax);
414 Записывает в MetadataOut.MinValue значение ClampMinString.Len() ? ClampMin : TOptional<NumericType>()
415 Записывает в MetadataOut.MaxValue значение ClampMaxString.Len() ? ClampMax : TOptional<NumericType>()
416 Записывает в MetadataOut.SliderMinValue значение (UIMinString.Len()) ? ActualUIMin : TOptional<NumericType>()
417 Записывает в MetadataOut.SliderMaxValue значение (UIMaxString.Len()) ? ActualUIMax : TOptional<NumericType>()
419 Если (ActualUIMin >= ActualUIMax && (MetaUIMinString.Len() || MetaUIMaxString.Len()))
424 Записывает в MetadataOut.bSupportDynamicSliderMaxValue значение SupportDynamicSliderMaxValueString.Len() > 0 && SupportDynamicSliderMaxValueString.ToBool()
425 Записывает в MetadataOut.bSupportDynamicSliderMinValue значение SupportDynamicSliderMinValueString.Len() > 0 && SupportDynamicSliderMinValueString.ToBool()
426 Записывает в MetadataOut.bAllowSpinBox значение bAllowSpin
429 Записывает в MetadataOut.TypeInterface значение nullptr
431 Если (FStructProperty* StructProp = CastField<FStructProperty>(PropertyHandle->GetProperty()))
433   Если (StructProp->Struct == TBaseStructure<FRotator>::Get())
436     Если (TIsFloatingPoint<NumericType>::Value && std::is_same<FRotator::FReal, NumericType>::value)
438       Записывает в MetadataOut.TypeInterface значение MakeShared<TNumericUnitTypeInterface<FRotator::FReal>>(EUnit::Degrees)
```

<a id="sym-1028042"></a>

## FMathStructCustomization::MakeNumericWidget

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 446 · function

```
TSharedRef<SWidget> FMathStructCustomization::MakeNumericWidget(TSharedRef<IPropertyHandle> & StructurePropertyHandle,TSharedRef<IPropertyHandle> & PropertyHandle)
```

AST · строки 446–484

```
450 Объявляет — FNumericMetadata<NumericType> Metadata;
451 Вызывает ExtractNumericMetadata(StructurePropertyHandle, Metadata)
453 Объявляет — TWeakPtr<IPropertyHandle> WeakHandlePtr = PropertyHandle;
455 Возвращает SNew(SNumericEntryBox<NumericType>) .IsEnabled(this, &FMathStructCustomization::IsValueEnabled, WeakHandlePtr) .EditableTextBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .Value(this, &FMathStructCustomization::OnGetValue, WeakHandlePtr) .Font(IDetailLayoutBuilder::GetDetailFont()) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .OnValueCommitted(this, &FMathStructCustomization::OnValueCommitted<NumericType>, WeakHandlePtr) .OnValueChanged(this, &FMathStructCustomization::OnValueChanged<NumericType>, WeakHandlePtr) .OnBeginSliderMovement(this, &FMathStructCustomization::OnBeginSliderMovement) .OnEndSliderMovement(this, &FMathStructCustomization::OnEndSliderMovement<NumericType>) // Only allow spin on handles with one object. Otherwise it is not clear what value to spin .AllowSpin(PropertyHandle->GetNumOuterObjects() < 2 && Metadata.bAllowSpinBox) .ShiftMultiplier(Metadata.ShiftMultiplier) .CtrlMultiplier(Metadata.CtrlMultiplier) .SupportDynamicSliderMaxValue(Metadata.bSupportDynamicSliderMaxValue) .SupportDynamicSliderMinValue(Metadata.bSupportDynamicSliderMinValue) .OnDynamicSliderMaxValueChanged(this, &FMathStructCustomization::OnDynamicSliderMaxValueChanged<NumericType>) .OnDynamicSliderMinValueChanged(this, &FMathStructCustomization::OnDynamicSliderMinValueChanged<NumericType>) .MinValue(Metadata.MinValue) .MaxValue(Metadata.MaxValue) .MinSliderValue(Metadata.SliderMinValue) .MaxSliderValue(Metadata.SliderMaxValue) .SliderExponent(Metadata.SliderExponent) .Delta(Metadata.Delta) // LinearDeltaSensitivity must be left unset if not provided, rather than being set to some default .LinearDeltaSensitivity(Metadata.LinearDeltaSensitivity != 0 ? Metadata.LinearDeltaSensitivity : TAttribute<int32>()) .ToolTipTextFormat(this, &FMathStructCustomization::OnGetValueToolTipTextFormat, WeakHandlePtr) .TypeInterface(Metadata.TypeInterface)
```

<a id="sym-1028043"></a>

## FMathStructCustomization::OnDynamicSliderMaxValueChanged

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 487 · function

```
void FMathStructCustomization::OnDynamicSliderMaxValueChanged(NumericType NewMaxSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfHigher)
```

AST · строки 487–516

```
489 Перебор — for (TWeakPtr<SWidget>& Widget : NumericEntryBoxWidgetList)
491   Объявляет — TSharedPtr<SNumericEntryBox<NumericType>> NumericBox = StaticCastSharedPtr<SNumericEntryBox<NumericType>>(Widget.Pin());
493   Если (NumericBox.IsValid())
495     Объявляет — TSharedPtr<SSpinBox<NumericType>> SpinBox = StaticCastSharedPtr<SSpinBox<NumericType>>(NumericBox->GetSpinBox());
497     Если (SpinBox.IsValid())
499       Если (SpinBox != InValueChangedSourceWidget)
501         Если ((NewMaxSliderValue > SpinBox->GetMaxSliderValue() && UpdateOnlyIfHigher) || !UpdateOnlyIfHigher)
504           Вызывает verifySlow(!SpinBox->IsMaxSliderValueBound())
505           Вызывает SpinBox->SetMaxSliderValue(NewMaxSliderValue)
512 Если (IsOriginator)
514   Вызывает OnNumericEntryBoxDynamicSliderMaxValueChanged.Broadcast((float)NewMaxSliderValue, InValueChangedSourceWidget, false, UpdateOnlyIfHigher)
```

<a id="sym-1028044"></a>

## FMathStructCustomization::OnDynamicSliderMinValueChanged

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 519 · function

```
void FMathStructCustomization::OnDynamicSliderMinValueChanged(NumericType NewMinSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfLower)
```

AST · строки 519–548

```
521 Перебор — for (TWeakPtr<SWidget>& Widget : NumericEntryBoxWidgetList)
523   Объявляет — TSharedPtr<SNumericEntryBox<NumericType>> NumericBox = StaticCastSharedPtr<SNumericEntryBox<NumericType>>(Widget.Pin());
525   Если (NumericBox.IsValid())
527     Объявляет — TSharedPtr<SSpinBox<NumericType>> SpinBox = StaticCastSharedPtr<SSpinBox<NumericType>>(NumericBox->GetSpinBox());
529     Если (SpinBox.IsValid())
531       Если (SpinBox != InValueChangedSourceWidget)
533         Если ((NewMinSliderValue < SpinBox->GetMinSliderValue() && UpdateOnlyIfLower) || !UpdateOnlyIfLower)
536           Вызывает verifySlow(!SpinBox->IsMinSliderValueBound())
537           Вызывает SpinBox->SetMinSliderValue(NewMinSliderValue)
544 Если (IsOriginator)
546   Вызывает OnNumericEntryBoxDynamicSliderMinValueChanged.Broadcast((float)NewMinSliderValue, InValueChangedSourceWidget, false, UpdateOnlyIfLower)
```

<a id="sym-1028045"></a>

## FMathStructCustomization::MakeChildWidget

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 550 · function

```
TSharedRef<SWidget> FMathStructCustomization::MakeChildWidget(TSharedRef<IPropertyHandle> & StructurePropertyHandle,TSharedRef<IPropertyHandle> & PropertyHandle)
```

AST · строки 550–608

```
554 Объявляет — const FFieldClass* PropertyClass = PropertyHandle->GetPropertyClass();
556 Если (PropertyClass == FFloatProperty::StaticClass())
558   Возвращает MakeNumericWidget<float>(StructurePropertyHandle, PropertyHandle)
561 Если (PropertyClass == FDoubleProperty::StaticClass())
563   Возвращает MakeNumericWidget<double>(StructurePropertyHandle, PropertyHandle)
566 Если (PropertyClass == FIntProperty::StaticClass())
568   Возвращает MakeNumericWidget<int32>(StructurePropertyHandle, PropertyHandle)
571 Если (PropertyClass == FInt64Property::StaticClass())
573   Возвращает MakeNumericWidget<int64>(StructurePropertyHandle, PropertyHandle)
576 Если (PropertyClass == FUInt32Property::StaticClass())
578   Возвращает MakeNumericWidget<uint32>(StructurePropertyHandle, PropertyHandle)
581 Если (PropertyClass == FUInt64Property::StaticClass())
583   Возвращает MakeNumericWidget<uint64>(StructurePropertyHandle, PropertyHandle)
586 Если (PropertyClass == FByteProperty::StaticClass())
588   Возвращает MakeNumericWidget<uint8>(StructurePropertyHandle, PropertyHandle)
591 Если (PropertyClass == FEnumProperty::StaticClass())
593   Объявляет — const FEnumProperty* EnumPropertyClass = static_cast<const FEnumProperty*>(PropertyHandle->GetProperty());
594   Объявляет — const FProperty* Enum = EnumPropertyClass->GetUnderlyingProperty();
595   Объявляет — const FFieldClass* EnumClass = Enum->GetClass();
596   Если (EnumClass == FByteProperty::StaticClass())
598     Возвращает MakeNumericWidget<uint8>(StructurePropertyHandle, PropertyHandle)
600   Иначе
600     Если (EnumClass == FIntProperty::StaticClass())
602       Возвращает MakeNumericWidget<int32>(StructurePropertyHandle, PropertyHandle)
606 Вызывает check(0)
607 Возвращает SNullWidget::NullWidget
```

<a id="sym-1028046"></a>

## FMathStructCustomization::OnGetValue

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 612 · function

```
TOptional<NumericType> FMathStructCustomization::OnGetValue(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

AST · строки 612–622

```
614 Объявляет — NumericType NumericVal = 0;
615 Если (WeakHandlePtr.Pin()->GetValue(NumericVal) == FPropertyAccess::Success)
617   Возвращает TOptional<NumericType>(NumericVal)
621 Возвращает TOptional<NumericType>()
```

<a id="sym-1028047"></a>

## FMathStructCustomization::OnValueCommitted

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 626 · function

```
void FMathStructCustomization::OnValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,TWeakPtr<IPropertyHandle> WeakHandlePtr)
```

AST · строки 626–630

```
628 Объявляет — EPropertyValueSetFlags::Type Flags = EPropertyValueSetFlags::DefaultFlags;
629 Вызывает SetValue(NewValue, Flags, WeakHandlePtr)
```

<a id="sym-1028048"></a>

## FMathStructCustomization::OnValueChanged

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 634 · function

```
void FMathStructCustomization::OnValueChanged(NumericType NewValue,TWeakPtr<IPropertyHandle> WeakHandlePtr)
```

AST · строки 634–641

```
636 Если (bIsUsingSlider)
638   Объявляет — EPropertyValueSetFlags::Type Flags = EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable;
639   Вызывает SetValue(NewValue, Flags, WeakHandlePtr)
```

<a id="sym-1028049"></a>

## FMathStructCustomization::SetValue

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 645 · function

```
void FMathStructCustomization::SetValue(NumericType NewValue,EPropertyValueSetFlags::Type Flags,TWeakPtr<IPropertyHandle> WeakHandlePtr)
```

AST · строки 645–705

```
647 Если (bPreserveScaleRatio)
650   Объявляет — TArray<FString> OldValues;
651   Если (WeakHandlePtr.Pin()->GetPerObjectValues(OldValues) == FPropertyAccess::Success)
654     Цикл — for (int32 OutputIndex = 0; OutputIndex < OldValues.Num(); ++OutputIndex)
656       Объявляет — NumericType OldValue;
657       Вызывает TTypeFromString<NumericType>::FromString(OldValue, *OldValues[OutputIndex])
662       Объявляет — const double Ratio = (OldValue == NumericType(0)) ? static_cast<double>(NewValue) : static_cast<double>(NewValue) / static_cast<double>(OldValue);
667       Цикл — for (int32 ChildIndex = 0; ChildIndex < SortedChildHandles.Num(); ++ChildIndex)
670         Объявляет — TSharedRef<IPropertyHandle> ChildHandle = SortedChildHandles[ChildIndex];
671         Если (ChildHandle != WeakHandlePtr.Pin())
674           Объявляет — TArray<FString> ObjectChildValues;
675           Если (ChildHandle->GetPerObjectValues(ObjectChildValues) == FPropertyAccess::Success)
678             Цикл — for (int32 ChildOutputIndex = 0; ChildOutputIndex < ObjectChildValues.Num(); ++ChildOutputIndex)
680               Объявляет — NumericType ChildOldValue;
681               Вызывает TTypeFromString<NumericType>::FromString(ChildOldValue, *ObjectChildValues[ChildOutputIndex])
684               Объявляет — NumericType ChildNewValue;
685               Если (TIsIntegral<NumericType>::Value)
687                 Записывает в ChildNewValue значение static_cast<NumericType>(FMath::RoundToInt64(static_cast<double>(ChildOldValue) * Ratio))
689               Иначе
691                 Записывает в ChildNewValue значение static_cast<NumericType>(static_cast<double>(ChildOldValue) * Ratio)
693               Записывает в ObjectChildValues[ChildOutputIndex] значение TTypeToString<NumericType>::ToSanitizedString(ChildNewValue)
696             Вызывает ChildHandle->SetPerObjectValues(ObjectChildValues, Flags)
704 Вызывает WeakHandlePtr.Pin()->SetValue(NewValue, Flags)
```

<a id="sym-1028050"></a>

## FMathStructCustomization::OnGetValueToolTip

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 708 · function

```
FText FMathStructCustomization::OnGetValueToolTip(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–711

```
710 Возвращает FText::GetEmpty()
```

<a id="sym-1028051"></a>

## FMathStructCustomization::OnGetValueToolTipTextFormat

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 713 · function

```
TOptional<FTextFormat> FMathStructCustomization::OnGetValueToolTipTextFormat(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

AST · строки 713–730

```
715 Если (TSharedPtr<IPropertyHandle> PropertyHandle = WeakHandlePtr.Pin())
717   Объявляет — TStringBuilder<32> ToolTipTextFormatString;
718   Объявляет — FText TooltipText = PropertyHandle->GetToolTipText();
719   Если (TooltipText.IsEmpty())
721     Записывает в TooltipText значение PropertyHandle->GetPropertyDisplayName()
723   Вызывает ToolTipTextFormatString.Append(TooltipText.ToString())
724   Вызывает ToolTipTextFormatString.Append(TEXT(": {0}"))
726   Возвращает TOptional<FTextFormat>(FText::FromString(ToolTipTextFormatString.ToString()))
729 Возвращает TOptional<FTextFormat>()
```

<a id="sym-1028052"></a>

## FMathStructCustomization::IsValueEnabled

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 732 · function

```
bool FMathStructCustomization::IsValueEnabled(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

AST · строки 732–740

```
734 Если (WeakHandlePtr.IsValid())
736   Возвращает !WeakHandlePtr.Pin()->IsEditConst()
739 Возвращает false
```

<a id="sym-1028053"></a>

## FMathStructCustomization::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 743 · function

```
void FMathStructCustomization::OnBeginSliderMovement()
```

AST · строки 743–748

```
745 Записывает в bIsUsingSlider значение true
747 Вызывает GEditor->BeginTransaction(LOCTEXT("SetVectorProperty", "Set Vector Property"))
```

<a id="sym-1028054"></a>

## FMathStructCustomization::OnEndSliderMovement

Source/Editor/DetailCustomizations/Private/MathStructCustomizations.cpp, строка 752 · function

```
void FMathStructCustomization::OnEndSliderMovement(NumericType NewValue)
```

AST · строки 752–757

```
754 Записывает в bIsUsingSlider значение false
756 Вызывает GEditor->EndTransaction()
```

<a id="sym-1028055"></a>

## FMathStructProxyCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 43 · function

```
void FMathStructProxyCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 43–46

```
45 Записывает в PropertyUtilities значение StructCustomizationUtils.GetPropertyUtilities()
```

<a id="sym-1028056"></a>

## FMathStructProxyCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 48 · function

```
void FMathStructProxyCustomization::MakeHeaderRow(TSharedRef<class IPropertyHandle> & StructPropertyHandle,FDetailWidgetRow & Row)
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-1028057"></a>

## FMathStructProxyCustomization::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 53 · function

```
void FMathStructProxyCustomization::OnBeginSliderMovement()
```

Выполняет присваивание bIsUsingSlider из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в bIsUsingSlider значение true
```

<a id="sym-1028058"></a>

## FMathStructProxyCustomization::OnGetValueToolTip

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 59 · function

```
FText FMathStructProxyCustomization::OnGetValueToolTip(TWeakPtr<IPropertyHandle> WeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue,FText Label) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает FText::GetEmpty()
```

<a id="sym-1028059"></a>

## FMathStructProxyCustomization::OnGetValueToolTipTextFormat

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 64 · function

```
TOptional<FTextFormat> FMathStructProxyCustomization::OnGetValueToolTipTextFormat(FText Label) const
```

AST · строки 64–74

```
66 Если (!Label.IsEmptyOrWhitespace())
68   Объявляет — TStringBuilder<32> ToolTipTextFormatString;
69   Вызывает ToolTipTextFormatString.Append(Label.ToString())
70   Вызывает ToolTipTextFormatString.Append(TEXT(": {0}"))
71   Возвращает TOptional<FTextFormat>(FText::FromString(ToolTipTextFormatString.ToString()))
73 Возвращает TOptional<FTextFormat>()
```

<a id="sym-1028060"></a>

## FMatrixStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 77 · function

```
TSharedRef<IPropertyTypeCustomization> FMatrixStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FMatrixStructCustomization<T> . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает MakeShareable( new FMatrixStructCustomization<T> )
```

<a id="sym-1028061"></a>

## FMatrixStructCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 83 · function

```
void FMatrixStructCustomization::MakeHeaderRow(TSharedRef<class IPropertyHandle> & StructPropertyHandle,FDetailWidgetRow & Row)
```

AST · строки 83–96

```
85 Операция — Row .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(0.0f) .MaxDesiredWidth(0.0f) [ SNullWidget::NullWidget ]
```

<a id="sym-1028062"></a>

## FMatrixStructCustomization::CustomizeLocation

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 99 · function

```
void FMatrixStructCustomization::CustomizeLocation(TSharedRef<class IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & Row)
```

AST · строки 99–161

```
101 Объявляет — TWeakPtr<IPropertyHandle> WeakHandlePtr = StructPropertyHandle;
103 Если (Row.IsPasteFromTextBound())
105   Вызывает Row.OnPasteFromTextDelegate.Pin()->AddSP(this, &FMatrixStructCustomization<T>::OnPasteFromText, FTransformField::Location, WeakHandlePtr)
108 Объявляет — constexpr int32 NumComponents = 3;
109 Объявляет — TStaticArray<TFunction<TSharedRef<SWidget>()>, NumComponents> ComponentConstructors = { [this, &StructPropertyHandle]()->TSharedRef<SWidget> { return MakeNumericProxyWidget<UE::Math::TVector<T>, T>(StructPropertyHandle, CachedTranslationX, AxisDisplayInfo::GetAxisToolTip(EAxisList::Forward), false, AxisDisplayInfo::GetAxisColor(EAxisList::Forward)); }, [this, &StructPropertyHandle]()->TSharedRef<SWidget> { return MakeNumericProxyWidget<UE::Math::TVector<T>, T>(StructPropertyHandle, CachedTranslationY, AxisDisplayInfo::GetAxisToolTip(EAxisList::Left), false, AxisDisplayInfo::GetAxisColor(EAxisList::Left)); }, [this, &StructPropertyHandle]()->TSharedRef<SWidget> { return MakeNumericProxyWidget<UE::Math::TVector<T>, T>(StructPropertyHandle, CachedTranslationZ, AxisDisplayInfo::GetAxisToolTip(EAxisList::Up), false, AxisDisplayInfo::GetAxisColor(EAxisList::Up)); } };
123 Объявляет — const TStaticArray<FMargin, NumComponents> Paddings = { FMargin(0.0f, 2.0f, 3.0f, 2.0f), FMargin(0.0f, 2.0f, 3.0f, 2.0f), FMargin(0.0f, 2.0f, 0.0f, 2.0f) };
130 Объявляет — TSharedRef<SHorizontalBox> HBox = MakeShared<SHorizontalBox>();
131 Объявляет — FIntVector4 Swizzle = GetSwizzle();
132 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumComponents; ComponentIndex++)
134   Объявляет — TSharedRef<SWidget> Widget = SNullWidget::NullWidget;
135   Если (ensure(Swizzle[ComponentIndex] < NumComponents))
137     Объявляет — const int32 SwizzledComponentIndex = Swizzle[ComponentIndex];
138     Записывает в Widget значение ComponentConstructors[SwizzledComponentIndex]()
141   Операция — HBox->AddSlot() .Padding(Paddings[ComponentIndex]) [ Widget ]
148 Операция — Row .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FMatrixStructCustomization<T>::OnCopy, FTransformField::Location, WeakHandlePtr))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FMatrixStructCustomization<T>::OnPaste, FTransformField::Location, WeakHandlePtr))) .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget(LOCTEXT("LocationLabel", "Location")) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ HBox ]
```

<a id="sym-1028063"></a>

## FMatrixStructCustomization::CustomizeLocation::__anon9e795ee10102

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 111 · function

```
TSharedRef<SWidget> FMatrixStructCustomization::CustomizeLocation::__anon9e795ee10102()
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [this, &StructPropertyHandle]
112 Возвращает MakeNumericProxyWidget<UE::Math::TVector<T>, T>(StructPropertyHandle, CachedTranslationX, AxisDisplayInfo::GetAxisToolTip(EAxisList::Forward), false, AxisDisplayInfo::GetAxisColor(EAxisList::Forward))
```

<a id="sym-1028064"></a>

## FMatrixStructCustomization::CustomizeLocation::__anon9e795ee10202

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 115 · function

```
TSharedRef<SWidget> FMatrixStructCustomization::CustomizeLocation::__anon9e795ee10202()
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this, &StructPropertyHandle]
116 Возвращает MakeNumericProxyWidget<UE::Math::TVector<T>, T>(StructPropertyHandle, CachedTranslationY, AxisDisplayInfo::GetAxisToolTip(EAxisList::Left), false, AxisDisplayInfo::GetAxisColor(EAxisList::Left))
```

<a id="sym-1028065"></a>

## FMatrixStructCustomization::CustomizeLocation::__anon9e795ee10302

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 119 · function

```
TSharedRef<SWidget> FMatrixStructCustomization::CustomizeLocation::__anon9e795ee10302()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [this, &StructPropertyHandle]
120 Возвращает MakeNumericProxyWidget<UE::Math::TVector<T>, T>(StructPropertyHandle, CachedTranslationZ, AxisDisplayInfo::GetAxisToolTip(EAxisList::Up), false, AxisDisplayInfo::GetAxisColor(EAxisList::Up))
```

<a id="sym-1028066"></a>

## FMatrixStructCustomization::CustomizeRotation

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 164 · function

```
void FMatrixStructCustomization::CustomizeRotation(TSharedRef<class IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & Row,TOptional<FText> OverrideName)
```

AST · строки 164–226

```
166 Объявляет — TWeakPtr<IPropertyHandle> WeakHandlePtr = StructPropertyHandle;
168 Если (Row.IsPasteFromTextBound())
170   Вызывает Row.OnPasteFromTextDelegate.Pin()->AddSP(this, &FMatrixStructCustomization<T>::OnPasteFromText, FTransformField::Rotation, WeakHandlePtr)
173 Объявляет — constexpr int32 NumComponents = 3;
174 Объявляет — TStaticArray<TFunction<TSharedRef<SWidget>()>, NumComponents> ComponentConstructors = { [this, &StructPropertyHandle]()->TSharedRef<SWidget> { return MakeNumericProxyWidget<UE::Math::TRotator<T>, T>(StructPropertyHandle, CachedRotationRoll, AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Forward), true, AxisDisplayInfo::GetAxisColor(EAxisList::Forward)); }, [this, &StructPropertyHandle]()->TSharedRef<SWidget> { return MakeNumericProxyWidget<UE::Math::TRotator<T>, T>(StructPropertyHandle, CachedRotationPitch, AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Left), true, AxisDisplayInfo::GetAxisColor(EAxisList::Left)); }, [this, &StructPropertyHandle]()->TSharedRef<SWidget> { return MakeNumericProxyWidget<UE::Math::TRotator<T>, T>(StructPropertyHandle, CachedRotationYaw, AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Up), true, AxisDisplayInfo::GetAxisColor(EAxisList::Up)); } };
188 Объявляет — const TStaticArray<FMargin, NumComponents> Paddings = { FMargin(0.0f, 2.0f, 3.0f, 2.0f), FMargin(0.0f, 2.0f, 3.0f, 2.0f), FMargin(0.0f, 2.0f, 0.0f, 2.0f) };
195 Объявляет — TSharedRef<SHorizontalBox> HBox = MakeShared<SHorizontalBox>();
196 Объявляет — FIntVector4 Swizzle = GetSwizzle();
197 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumComponents; ComponentIndex++)
199   Объявляет — TSharedRef<SWidget> Widget = SNullWidget::NullWidget;
200   Если (ensure(Swizzle[ComponentIndex] < NumComponents))
202     Объявляет — const int32 SwizzledComponentIndex = Swizzle[ComponentIndex];
203     Записывает в Widget значение ComponentConstructors[SwizzledComponentIndex]()
206   Операция — HBox->AddSlot() .Padding(Paddings[ComponentIndex]) [ Widget ]
213 Операция — Row .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FMatrixStructCustomization<T>::OnCopy, FTransformField::Rotation, WeakHandlePtr))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FMatrixStructCustomization<T>::OnPaste, FTransformField::Rotation, WeakHandlePtr))) .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget(OverrideName.IsSet() ? OverrideName.GetValue() : LOCTEXT("RotationLabel", "Rotation")) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ HBox ]
```

<a id="sym-1028067"></a>

## FMatrixStructCustomization::CustomizeRotation::__anon9e795ee10402

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 176 · function

```
TSharedRef<SWidget> FMatrixStructCustomization::CustomizeRotation::__anon9e795ee10402()
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [this, &StructPropertyHandle]
177 Возвращает MakeNumericProxyWidget<UE::Math::TRotator<T>, T>(StructPropertyHandle, CachedRotationRoll, AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Forward), true, AxisDisplayInfo::GetAxisColor(EAxisList::Forward))
```

<a id="sym-1028068"></a>

## FMatrixStructCustomization::CustomizeRotation::__anon9e795ee10502

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 180 · function

```
TSharedRef<SWidget> FMatrixStructCustomization::CustomizeRotation::__anon9e795ee10502()
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [this, &StructPropertyHandle]
181 Возвращает MakeNumericProxyWidget<UE::Math::TRotator<T>, T>(StructPropertyHandle, CachedRotationPitch, AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Left), true, AxisDisplayInfo::GetAxisColor(EAxisList::Left))
```

<a id="sym-1028069"></a>

## FMatrixStructCustomization::CustomizeRotation::__anon9e795ee10602

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 184 · function

```
TSharedRef<SWidget> FMatrixStructCustomization::CustomizeRotation::__anon9e795ee10602()
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [this, &StructPropertyHandle]
185 Возвращает MakeNumericProxyWidget<UE::Math::TRotator<T>, T>(StructPropertyHandle, CachedRotationYaw, AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Up), true, AxisDisplayInfo::GetAxisColor(EAxisList::Up))
```

<a id="sym-1028070"></a>

## FMatrixStructCustomization::CustomizeScale

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 229 · function

```
void FMatrixStructCustomization::CustomizeScale(TSharedRef<class IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & Row)
```

AST · строки 229–291

```
231 Объявляет — TWeakPtr<IPropertyHandle> WeakHandlePtr = StructPropertyHandle;
233 Если (Row.IsPasteFromTextBound())
235   Вызывает Row.OnPasteFromTextDelegate.Pin()->AddSP(this, &FMatrixStructCustomization<T>::OnPasteFromText, FTransformField::Scale, WeakHandlePtr)
238 Объявляет — constexpr int32 NumComponents = 3;
239 Объявляет — TStaticArray<TFunction<TSharedRef<SWidget>()>, NumComponents> ComponentConstructors = { [this, &StructPropertyHandle]()->TSharedRef<SWidget> { return MakeNumericProxyWidget<UE::Math::TVector<T>, T>(StructPropertyHandle, CachedScaleX, AxisDisplayInfo::GetAxisToolTip(EAxisList::Forward), false, AxisDisplayInfo::GetAxisColor(EAxisList::Forward)); }, [this, &StructPropertyHandle]()->TSharedRef<SWidget> { return MakeNumericProxyWidget<UE::Math::TVector<T>, T>(StructPropertyHandle, CachedScaleY, AxisDisplayInfo::GetAxisToolTip(EAxisList::Left), false, AxisDisplayInfo::GetAxisColor(EAxisList::Left)); }, [this, &StructPropertyHandle]()->TSharedRef<SWidget> { return MakeNumericProxyWidget<UE::Math::TVector<T>, T>(StructPropertyHandle, CachedScaleZ, AxisDisplayInfo::GetAxisToolTip(EAxisList::Up), false, AxisDisplayInfo::GetAxisColor(EAxisList::Up)); } };
253 Объявляет — const TStaticArray<FMargin, NumComponents> Paddings = { FMargin(0.0f, 2.0f, 3.0f, 2.0f), FMargin(0.0f, 2.0f, 3.0f, 2.0f), FMargin(0.0f, 2.0f, 0.0f, 2.0f) };
260 Объявляет — TSharedRef<SHorizontalBox> HBox = MakeShared<SHorizontalBox>();
261 Объявляет — FIntVector4 Swizzle = GetSwizzle();
262 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumComponents; ComponentIndex++)
264   Объявляет — TSharedRef<SWidget> Widget = SNullWidget::NullWidget;
265   Если (ensure(Swizzle[ComponentIndex] < NumComponents))
267     Объявляет — const int32 SwizzledComponentIndex = Swizzle[ComponentIndex];
268     Записывает в Widget значение ComponentConstructors[SwizzledComponentIndex]()
271   Операция — HBox->AddSlot() .Padding(Paddings[ComponentIndex]) [ Widget ]
278 Операция — Row .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FMatrixStructCustomization<T>::OnCopy, FTransformField::Scale, WeakHandlePtr))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FMatrixStructCustomization<T>::OnPaste, FTransformField::Scale, WeakHandlePtr))) .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget(LOCTEXT("ScaleLabel", "Scale")) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ HBox ]
```

<a id="sym-1028071"></a>

## FMatrixStructCustomization::CustomizeScale::__anon9e795ee10702

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 241 · function

```
TSharedRef<SWidget> FMatrixStructCustomization::CustomizeScale::__anon9e795ee10702()
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [this, &StructPropertyHandle]
242 Возвращает MakeNumericProxyWidget<UE::Math::TVector<T>, T>(StructPropertyHandle, CachedScaleX, AxisDisplayInfo::GetAxisToolTip(EAxisList::Forward), false, AxisDisplayInfo::GetAxisColor(EAxisList::Forward))
```

<a id="sym-1028072"></a>

## FMatrixStructCustomization::CustomizeScale::__anon9e795ee10802

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 245 · function

```
TSharedRef<SWidget> FMatrixStructCustomization::CustomizeScale::__anon9e795ee10802()
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — [this, &StructPropertyHandle]
246 Возвращает MakeNumericProxyWidget<UE::Math::TVector<T>, T>(StructPropertyHandle, CachedScaleY, AxisDisplayInfo::GetAxisToolTip(EAxisList::Left), false, AxisDisplayInfo::GetAxisColor(EAxisList::Left))
```

<a id="sym-1028073"></a>

## FMatrixStructCustomization::CustomizeScale::__anon9e795ee10902

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 249 · function

```
TSharedRef<SWidget> FMatrixStructCustomization::CustomizeScale::__anon9e795ee10902()
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — [this, &StructPropertyHandle]
250 Возвращает MakeNumericProxyWidget<UE::Math::TVector<T>, T>(StructPropertyHandle, CachedScaleZ, AxisDisplayInfo::GetAxisToolTip(EAxisList::Up), false, AxisDisplayInfo::GetAxisColor(EAxisList::Up))
```

<a id="sym-1028074"></a>

## FMatrixStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 294 · function

```
void FMatrixStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 294–307

```
296 Вызывает FMathStructProxyCustomization::CustomizeChildren(StructPropertyHandle, StructBuilder, StructCustomizationUtils)
298 Объявляет — TWeakPtr<IPropertyHandle> WeakHandlePtr = StructPropertyHandle;
300 Записывает в bUseLeftUpForwardAxisDisplayCoordinateSystem значение AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward && !StructPropertyHandle->GetProperty()->HasAnyPropertyFlags(CPF_BlueprintVisible | CPF_BlueprintReadOnly)
304 Вызывает CustomizeLocation(StructPropertyHandle, StructBuilder.AddCustomRow(LOCTEXT("LocationLabel", "Location")))
305 Вызывает CustomizeRotation(StructPropertyHandle, StructBuilder.AddCustomRow(LOCTEXT("RotationLabel", "Rotation")))
306 Вызывает CustomizeScale(StructPropertyHandle, StructBuilder.AddCustomRow(LOCTEXT("ScaleLabel", "Scale")))
```

<a id="sym-1028075"></a>

## FMatrixStructCustomization::OnCopy

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 310 · function

```
void FMatrixStructCustomization::OnCopy(FTransformField::Type Type,TWeakPtr<IPropertyHandle> PropertyHandlePtr)
```

AST · строки 310–350

```
312 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin();
314 Если (!PropertyHandle.IsValid())
316   Завершает вызов без значения
319 Объявляет — FString CopyStr;
320 Вызывает CacheValues(PropertyHandle)
322 Выбор ветви — switch (Type)
324   Ветка FTransformField::Location
326     Объявляет — UE::Math::TVector<T> Location = CachedTranslation->Get();
327     Записывает в CopyStr значение FString::Printf(TEXT("(X=%f,Y=%f,Z=%f)"), Location.X, Location.Y, Location.Z)
328     Выходит из ближайшего цикла или switch — break;
331   Ветка FTransformField::Rotation
333     Объявляет — UE::Math::TRotator<T> Rotation = CachedRotation->Get();
334     Записывает в CopyStr значение FString::Printf(TEXT("(Pitch=%f,Yaw=%f,Roll=%f)"), Rotation.Pitch, Rotation.Yaw, Rotation.Roll)
335     Выходит из ближайшего цикла или switch — break;
338   Ветка FTransformField::Scale
340     Объявляет — UE::Math::TVector<T> Scale = CachedScale->Get();
341     Записывает в CopyStr значение FString::Printf(TEXT("(X=%f,Y=%f,Z=%f)"), Scale.X, Scale.Y, Scale.Z)
342     Выходит из ближайшего цикла или switch — break;
346 Если (!CopyStr.IsEmpty())
348   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1028076"></a>

## FMatrixStructCustomization::OnPaste

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 353 · function

```
void FMatrixStructCustomization::OnPaste(FTransformField::Type Type,TWeakPtr<IPropertyHandle> PropertyHandlePtr)
```

AST · строки 353–359

```
355 Объявляет — FString PastedText;
356 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
358 Вызывает PasteFromText(TEXT(""), PastedText, Type, PropertyHandlePtr)
```

<a id="sym-1028077"></a>

## FMatrixStructCustomization::OnPasteFromText

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 362 · function

```
void FMatrixStructCustomization::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,FTransformField::Type Type,TWeakPtr<IPropertyHandle> PropertyHandlePtr)
```

Передаёт управление PasteFromText с аргументами InTag, InText, Type, PropertyHandlePtr. Сам вызов записан как отдельная инструкция.

AST · строки 362–370

```
369 Вызывает PasteFromText(InTag, InText, Type, PropertyHandlePtr)
```

<a id="sym-1028078"></a>

## FMatrixStructCustomization::PasteFromText

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 373 · function

```
void FMatrixStructCustomization::PasteFromText(const FString & InTag,const FString & InText,FTransformField::Type Type,TWeakPtr<IPropertyHandle> PropertyHandlePtr)
```

AST · строки 373–434

```
379 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin();
380 Если (!PropertyHandle.IsValid())
382   Завершает вызов без значения
385 Объявляет — FString PastedText = InText;
387 Выбор ветви — switch (Type)
389   Ветка FTransformField::Location
391     Объявляет — UE::Math::TVector<T> Location;
392     Если (Location.InitFromString(PastedText))
394       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteLocation", "Paste Location"));
395       Вызывает CachedTranslationX->Set(Location.X)
396       Вызывает CachedTranslationY->Set(Location.Y)
397       Вызывает CachedTranslationZ->Set(Location.Z)
398       Вызывает FlushValues(PropertyHandle)
400     Выходит из ближайшего цикла или switch — break;
403   Ветка FTransformField::Rotation
405     Объявляет — UE::Math::TRotator<T> Rotation;
406     Вызывает PastedText.ReplaceInline(TEXT("Pitch="), TEXT("P="))
407     Вызывает PastedText.ReplaceInline(TEXT("Yaw="), TEXT("Y="))
408     Вызывает PastedText.ReplaceInline(TEXT("Roll="), TEXT("R="))
409     Если (Rotation.InitFromString(PastedText))
411       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteRotation", "Paste Rotation"));
412       Вызывает CachedRotationPitch->Set(Rotation.Pitch)
413       Вызывает CachedRotationYaw->Set(Rotation.Yaw)
414       Вызывает CachedRotationRoll->Set(Rotation.Roll)
415       Вызывает FlushValues(PropertyHandle)
417     Выходит из ближайшего цикла или switch — break;
420   Ветка FTransformField::Scale
422     Объявляет — UE::Math::TVector<T> Scale;
423     Если (Scale.InitFromString(PastedText))
425       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteScale", "Paste Scale"));
426       Вызывает CachedScaleX->Set(Scale.X)
427       Вызывает CachedScaleY->Set(Scale.Y)
428       Вызывает CachedScaleZ->Set(Scale.Z)
429       Вызывает FlushValues(PropertyHandle)
431     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1028079"></a>

## FMatrixStructCustomization::CacheValues

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 437 · function

```
bool FMatrixStructCustomization::CacheValues(TWeakPtr<IPropertyHandle> PropertyHandlePtr) const
```

AST · строки 437–484

```
439 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin();
441 Если (!PropertyHandle.IsValid())
443   Возвращает false
446 Объявляет — TArray<void*> RawData;
447 Вызывает PropertyHandle->AccessRawData(RawData)
449 Объявляет — const UE::Math::TMatrix<T>* FirstMatrixValue = nullptr;
450 Перебор — for(void* RawDataPtr : RawData)
452   Объявляет — UE::Math::TMatrix<T>* MatrixValue = reinterpret_cast<UE::Math::TMatrix<T>*>(RawDataPtr);
453   Если (MatrixValue == nullptr)
455     Возвращает false
458   Если (FirstMatrixValue)
460     Если (!FirstMatrixValue->Equals(*MatrixValue, 0.0001f))
462       Возвращает false
465   Иначе
467     Записывает в FirstMatrixValue значение MatrixValue
471 Если (FirstMatrixValue)
473   Вызывает CachedTranslation->Set(FirstMatrixValue->GetOrigin())
474   Если (bUseLeftUpForwardAxisDisplayCoordinateSystem)
476     Вызывает CachedTranslationY->Set(-CachedTranslationY->Get())
478   Вызывает CachedRotation->Set(FirstMatrixValue->Rotator())
479   Вызывает CachedScale->Set(FirstMatrixValue->GetScaleVector())
480   Возвращает true
483 Возвращает false
```

<a id="sym-1028080"></a>

## FMatrixStructCustomization::FlushValues

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 487 · function

```
bool FMatrixStructCustomization::FlushValues(TWeakPtr<IPropertyHandle> PropertyHandlePtr) const
```

AST · строки 487–594

```
489 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin();
490 Если (!PropertyHandle.IsValid())
492   Возвращает false
495 Объявляет — TArray<void*> RawData;
496 Вызывает PropertyHandle->AccessRawData(RawData)
498 Объявляет — TArray<UObject*> OuterObjects;
499 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
502 Вызывает check(!OuterObjects.Num() || OuterObjects.Num() == RawData.Num())
505 Объявляет — static bool bIsInteractiveChangeInProgress = false;
507 Объявляет — bool bNotifiedPreChange = false;
508 Цикл — for (int32 ValueIndex = 0; ValueIndex < RawData.Num(); ValueIndex++)
510   Объявляет — UE::Math::TMatrix<T>* MatrixValue = reinterpret_cast<UE::Math::TMatrix<T>*>(RawData[ValueIndex]);
511   Если (MatrixValue != NULL)
513     Объявляет — const UE::Math::TMatrix<T> PreviousValue = *MatrixValue;
514     Объявляет — const UE::Math::TRotator<T> CurrentRotation = MatrixValue->Rotator();
515     Объявляет — const UE::Math::TVector<T> CurrentTranslation = MatrixValue->GetOrigin();
516     Объявляет — const UE::Math::TVector<T> CurrentScale = MatrixValue->GetScaleVector();
518     Объявляет — UE::Math::TRotator<T> Rotation( CachedRotationPitch->IsSet() ? CachedRotationPitch->Get() : CurrentRotation.Pitch, CachedRotationYaw->IsSet() ? CachedRotationYaw->Get() : CurrentRotation.Yaw, CachedRotationRoll->IsSet() ? CachedRotationRoll->Get() : CurrentRotation.Roll );
523     Объявляет — UE::Math::TVector<T> Translation( CachedTranslationX->IsSet() ? CachedTranslationX->Get() : CurrentTranslation.X, CachedTranslationY->IsSet() ? (bUseLeftUpForwardAxisDisplayCoordinateSystem ? -CachedTranslationY->Get() : CachedTranslationY->Get()) : CurrentTranslation.Y, CachedTranslationZ->IsSet() ? CachedTranslationZ->Get() : CurrentTranslation.Z );
530     Объявляет — UE::Math::TVector<T> Scale( CachedScaleX->IsSet() ? CachedScaleX->Get() : CurrentScale.X, CachedScaleY->IsSet() ? CachedScaleY->Get() : CurrentScale.Y, CachedScaleZ->IsSet() ? CachedScaleZ->Get() : CurrentScale.Z );
536     Объявляет — const UE::Math::TMatrix<T> NewValue = UE::Math::TScaleRotationTranslationMatrix<T>(Scale, Rotation, Translation);
538     Если (!bNotifiedPreChange && (!MatrixValue->Equals(NewValue, 0.0f) || (!bIsUsingSlider && bIsInteractiveChangeInProgress)))
540       Если (!bIsInteractiveChangeInProgress)
542         Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("SetPropertyValue", "Set {0}"), PropertyHandle->GetPropertyDisplayName()))
545       Вызывает PropertyHandle->NotifyPreChange()
546       Записывает в bNotifiedPreChange значение true
548       Записывает в bIsInteractiveChangeInProgress значение bIsUsingSlider
552     Записывает в *MatrixValue значение NewValue
557     Если (ValueIndex < OuterObjects.Num() && OuterObjects[ValueIndex]->IsTemplate())
559       Объявляет — TArray<UObject*> ArchetypeInstances;
560       Вызывает OuterObjects[ValueIndex]->GetArchetypeInstances(ArchetypeInstances)
561       Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
563         Если (!FOverridableManager::Get().IsEnabled(ArchetypeInstance))
565           Объявляет — UE::Math::TMatrix<T>* CurrentValue = reinterpret_cast<UE::Math::TMatrix<T>*>(PropertyHandle->GetValueBaseAddress(reinterpret_cast<uint8*>(ArchetypeInstance)));
566           Если (CurrentValue && CurrentValue->Equals(PreviousValue))
568             Записывает в *CurrentValue значение NewValue
576 Если (bNotifiedPreChange)
578   Вызывает PropertyHandle->NotifyPostChange(bIsUsingSlider ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet)
580   Если (!bIsUsingSlider)
582     Вызывает GEditor->EndTransaction()
583     Записывает в bIsInteractiveChangeInProgress значение false
587 Если (PropertyUtilities.IsValid() && !bIsInteractiveChangeInProgress)
589   Объявляет — FPropertyChangedEvent ChangeEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet, OuterObjects);
590   Вызывает PropertyUtilities->NotifyFinishedChangingProperties(ChangeEvent)
593 Возвращает true
```

<a id="sym-1028081"></a>

## FMatrixStructCustomization::GetSwizzle

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 597 · function

```
FIntVector4 FMatrixStructCustomization::GetSwizzle() const
```

AST · строки 597–600

```
599 Возвращает {0, 1, 2, 3}
```

<a id="sym-1028082"></a>

## FTransformStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 603 · function

```
TSharedRef<IPropertyTypeCustomization> FTransformStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FTransformStructCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–606

```
605 Возвращает MakeShareable( new FTransformStructCustomization )
```

<a id="sym-1028083"></a>

## FTransformStructCustomization::CacheValues

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 609 · function

```
bool FTransformStructCustomization::CacheValues(TWeakPtr<IPropertyHandle> PropertyHandlePtr) const
```

AST · строки 609–656

```
611 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin();
613 Если (!PropertyHandle.IsValid())
615   Возвращает false
618 Объявляет — TArray<void*> RawData;
619 Вызывает PropertyHandle->AccessRawData(RawData)
621 Объявляет — const UE::Math::TTransform<T>* FirstTransformValue = nullptr;
622 Перебор — for(void* RawDataPtr : RawData)
624   Объявляет — UE::Math::TTransform<T>* TransformValue = reinterpret_cast<UE::Math::TTransform<T>*>(RawDataPtr);
625   Если (TransformValue == nullptr)
627     Возвращает false
630   Если (FirstTransformValue)
632     Если (!FirstTransformValue->Equals(*TransformValue, 0.0001f))
634       Возвращает false
637   Иначе
639     Записывает в FirstTransformValue значение TransformValue
643 Если (FirstTransformValue)
645   Вызывает this->CachedTranslation->Set(FirstTransformValue->GetTranslation())
646   Если (this->bUseLeftUpForwardAxisDisplayCoordinateSystem)
648     Вызывает this->CachedTranslationY->Set(-this->CachedTranslationY->Get())
650   Вызывает this->CachedRotation->Set(FirstTransformValue->GetRotation().Rotator())
651   Вызывает this->CachedScale->Set(FirstTransformValue->GetScale3D())
652   Возвращает true
655 Возвращает false
```

<a id="sym-1028084"></a>

## FTransformStructCustomization::FlushValues

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 659 · function

```
bool FTransformStructCustomization::FlushValues(TWeakPtr<IPropertyHandle> PropertyHandlePtr) const
```

AST · строки 659–767

```
661 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin();
663 Если (!PropertyHandle.IsValid())
665   Возвращает false
668 Объявляет — TArray<void*> RawData;
669 Вызывает PropertyHandle->AccessRawData(RawData)
671 Объявляет — TArray<UObject*> OuterObjects;
672 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
675 Вызывает check(!OuterObjects.Num() || OuterObjects.Num() == RawData.Num())
678 Объявляет — static bool bIsInteractiveChangeInProgress = false;
680 Объявляет — bool bNotifiedPreChange = false;
681 Цикл — for (int32 ValueIndex = 0; ValueIndex < RawData.Num(); ValueIndex++)
683   Объявляет — UE::Math::TTransform<T>* TransformValue = reinterpret_cast<UE::Math::TTransform<T>*>(RawData[ValueIndex]);
684   Если (TransformValue != NULL)
686     Объявляет — const UE::Math::TTransform<T> PreviousValue = *TransformValue;
687     Объявляет — const UE::Math::TRotator<T> CurrentRotation = TransformValue->GetRotation().Rotator();
688     Объявляет — const UE::Math::TVector<T> CurrentTranslation = TransformValue->GetTranslation();
689     Объявляет — const UE::Math::TVector<T> CurrentScale = TransformValue->GetScale3D();
691     Объявляет — UE::Math::TRotator<T> Rotation( this->CachedRotationPitch->IsSet() ? this->CachedRotationPitch->Get() : CurrentRotation.Pitch, this->CachedRotationYaw->IsSet() ? this->CachedRotationYaw->Get() : CurrentRotation.Yaw, this->CachedRotationRoll->IsSet() ? this->CachedRotationRoll->Get() : CurrentRotation.Roll );
696     Объявляет — UE::Math::TVector<T> Translation( this->CachedTranslationX->IsSet() ? this->CachedTranslationX->Get() : CurrentTranslation.X, this->CachedTranslationY->IsSet() ? (this->bUseLeftUpForwardAxisDisplayCoordinateSystem ? -this->CachedTranslationY->Get() : this->CachedTranslationY->Get()) : CurrentTranslation.Y, this->CachedTranslationZ->IsSet() ? this->CachedTranslationZ->Get() : CurrentTranslation.Z );
703     Объявляет — UE::Math::TVector<T> Scale( this->CachedScaleX->IsSet() ? this->CachedScaleX->Get() : CurrentScale.X, this->CachedScaleY->IsSet() ? this->CachedScaleY->Get() : CurrentScale.Y, this->CachedScaleZ->IsSet() ? this->CachedScaleZ->Get() : CurrentScale.Z );
709     Объявляет — const UE::Math::TTransform<T> NewValue = UE::Math::TTransform<T>(Rotation, Translation, Scale);
711     Если (!bNotifiedPreChange && (!TransformValue->Equals(NewValue, 0.0f) || (!this->bIsUsingSlider && bIsInteractiveChangeInProgress)))
713       Если (!bIsInteractiveChangeInProgress)
715         Вызывает GEditor->BeginTransaction(FText::Format(NSLOCTEXT("FTransformStructCustomization", "SetPropertyValue", "Set {0}"), PropertyHandle->GetPropertyDisplayName()))
718       Вызывает PropertyHandle->NotifyPreChange()
719       Записывает в bNotifiedPreChange значение true
721       Записывает в bIsInteractiveChangeInProgress значение this->bIsUsingSlider
725     Записывает в *TransformValue значение NewValue
730     Если (ValueIndex < OuterObjects.Num() && OuterObjects[ValueIndex]->IsTemplate())
732       Объявляет — TArray<UObject*> ArchetypeInstances;
733       Вызывает OuterObjects[ValueIndex]->GetArchetypeInstances(ArchetypeInstances)
734       Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
736         Если (!FOverridableManager::Get().IsEnabled(ArchetypeInstance))
738           Объявляет — UE::Math::TTransform<T>* CurrentValue = reinterpret_cast<UE::Math::TTransform<T>*>(PropertyHandle->GetValueBaseAddress(reinterpret_cast<uint8*>(ArchetypeInstance)));
739           Если (CurrentValue && CurrentValue->Equals(PreviousValue))
741             Записывает в *CurrentValue значение NewValue
749 Если (bNotifiedPreChange)
751   Вызывает PropertyHandle->NotifyPostChange(this->bIsUsingSlider ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet)
753   Если (!this->bIsUsingSlider)
755     Вызывает GEditor->EndTransaction()
756     Записывает в bIsInteractiveChangeInProgress значение false
760 Если (this->PropertyUtilities.IsValid() && !bIsInteractiveChangeInProgress)
762   Объявляет — FPropertyChangedEvent ChangeEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet, OuterObjects);
763   Вызывает this->PropertyUtilities->NotifyFinishedChangingProperties(ChangeEvent)
766 Возвращает true
```

<a id="sym-1028085"></a>

## FTransformStructCustomization::GetSwizzle

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 770 · function

```
FIntVector4 FTransformStructCustomization::GetSwizzle() const
```

Возвращает результат AxisDisplayInfo::GetTransformAxisSwizzle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 770–773

```
772 Возвращает AxisDisplayInfo::GetTransformAxisSwizzle()
```

<a id="sym-1028086"></a>

## FQuatStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 776 · function

```
TSharedRef<IPropertyTypeCustomization> FQuatStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FQuatStructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 776–779

```
778 Возвращает MakeShareable(new FQuatStructCustomization)
```

<a id="sym-1028087"></a>

## FQuatStructCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 783 · function

```
void FQuatStructCustomization::MakeHeaderRow(TSharedRef<class IPropertyHandle> & InStructPropertyHandle,FDetailWidgetRow & Row)
```

AST · строки 783–786

```
785 Вызывает this->CustomizeRotation(InStructPropertyHandle, Row, InStructPropertyHandle->GetPropertyDisplayName())
```

<a id="sym-1028088"></a>

## FQuatStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 789 · function

```
void FQuatStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Передаёт управление FMathStructProxyCustomization::CustomizeChildren с аргументами StructPropertyHandle, StructBuilder, StructCustomizationUtils. Сам вызов записан как отдельная инструкция.

AST · строки 789–792

```
791 Вызывает FMathStructProxyCustomization::CustomizeChildren(StructPropertyHandle, StructBuilder, StructCustomizationUtils)
```

<a id="sym-1028089"></a>

## FQuatStructCustomization::CacheValues

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 795 · function

```
bool FQuatStructCustomization::CacheValues(TWeakPtr<IPropertyHandle> PropertyHandlePtr) const
```

AST · строки 795–818

```
797 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin();
799 Если (!PropertyHandle.IsValid())
801   Возвращает false
804 Объявляет — TArray<void*> RawData;
805 Вызывает PropertyHandle->AccessRawData(RawData)
807 Если (RawData.Num() == 1)
809   Объявляет — UE::Math::TQuat<T>* QuatValue = reinterpret_cast<UE::Math::TQuat<T>*>(RawData[0]);
810   Если (QuatValue != NULL)
812     Вызывает this->CachedRotation->Set(QuatValue->Rotator())
813     Возвращает true
817 Возвращает false
```

<a id="sym-1028090"></a>

## FQuatStructCustomization::FlushValues

Source/Editor/DetailCustomizations/Private/MathStructProxyCustomizations.cpp, строка 821 · function

```
bool FQuatStructCustomization::FlushValues(TWeakPtr<IPropertyHandle> PropertyHandlePtr) const
```

AST · строки 821–919

```
823 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin();
825 Если (!PropertyHandle.IsValid())
827   Возвращает false
830 Объявляет — TArray<void*> RawData;
831 Вызывает PropertyHandle->AccessRawData(RawData)
833 Объявляет — TArray<UObject*> OuterObjects;
834 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
837 Вызывает check(!OuterObjects.Num() || OuterObjects.Num() == RawData.Num())
840 Объявляет — static bool bIsInteractiveChangeInProgress = false;
842 Объявляет — bool bNotifiedPreChange = false;
843 Цикл — for (int32 ValueIndex = 0; ValueIndex < RawData.Num(); ValueIndex++)
845   Объявляет — UE::Math::TQuat<T>* QuatValue = reinterpret_cast<UE::Math::TQuat<T>*>(RawData[0]);
846   Если (QuatValue != NULL)
848     Объявляет — const UE::Math::TQuat<T> PreviousValue = *QuatValue;
849     Объявляет — const UE::Math::TRotator<T> CurrentRotation = QuatValue->Rotator();
851     Объявляет — UE::Math::TRotator<T> Rotation( this->CachedRotationPitch->IsSet() ? this->CachedRotationPitch->Get() : CurrentRotation.Pitch, this->CachedRotationYaw->IsSet() ? this->CachedRotationYaw->Get() : CurrentRotation.Yaw, this->CachedRotationRoll->IsSet() ? this->CachedRotationRoll->Get() : CurrentRotation.Roll );
857     Объявляет — const UE::Math::TQuat<T> NewValue = Rotation.Quaternion();
861     Объявляет — const UE::Math::TQuat<T> AlignedQuatValue = *QuatValue;
863     Если (!bNotifiedPreChange && (!AlignedQuatValue.Equals(NewValue, 0.0f) || (!this->bIsUsingSlider && bIsInteractiveChangeInProgress)))
865       Если (!bIsInteractiveChangeInProgress)
867         Вызывает GEditor->BeginTransaction(FText::Format(NSLOCTEXT("FQuatStructCustomization", "SetPropertyValue", "Set {0}"), PropertyHandle->GetPropertyDisplayName()))
870       Вызывает PropertyHandle->NotifyPreChange()
871       Записывает в bNotifiedPreChange значение true
873       Записывает в bIsInteractiveChangeInProgress значение this->bIsUsingSlider
877     Записывает в *QuatValue значение NewValue
882     Если (ValueIndex < OuterObjects.Num() && OuterObjects[ValueIndex]->IsTemplate())
884       Объявляет — TArray<UObject*> ArchetypeInstances;
885       Вызывает OuterObjects[ValueIndex]->GetArchetypeInstances(ArchetypeInstances)
886       Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
888         Если (!FOverridableManager::Get().IsEnabled(ArchetypeInstance))
890           Объявляет — UE::Math::TQuat<T>* CurrentValue = reinterpret_cast<UE::Math::TQuat<T>*>(PropertyHandle->GetValueBaseAddress(reinterpret_cast<uint8*>(ArchetypeInstance)));
891           Если (CurrentValue && CurrentValue->Equals(PreviousValue))
893             Записывает в *CurrentValue значение NewValue
901 Если (bNotifiedPreChange)
903   Вызывает PropertyHandle->NotifyPostChange(this->bIsUsingSlider ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet)
905   Если (!this->bIsUsingSlider)
907     Вызывает GEditor->EndTransaction()
908     Записывает в bIsInteractiveChangeInProgress значение false
912 Если (this->PropertyUtilities.IsValid() && !bIsInteractiveChangeInProgress)
914   Объявляет — FPropertyChangedEvent ChangeEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet, OuterObjects);
915   Вызывает this->PropertyUtilities->NotifyFinishedChangingProperties(ChangeEvent)
918 Возвращает true
```

<a id="sym-1028091"></a>

## FMeshComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MeshComponentDetails.cpp, строка 13 · function

```
TSharedRef<IDetailCustomization> FMeshComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FMeshComponentDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable( new FMeshComponentDetails )
```

<a id="sym-1028092"></a>

## FMeshComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MeshComponentDetails.cpp, строка 18 · function

```
void FMeshComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 18–32

```
20 Записывает в RenderingCategory значение &DetailLayout.EditCategory("Rendering")
21 Объявляет — TSharedRef<IPropertyHandle> MaterialProperty = DetailLayout.GetProperty( GET_MEMBER_NAME_CHECKED(UMeshComponent, OverrideMaterials) );
23 Если ( MaterialProperty->IsValidHandle() )
26   Объявляет — TSharedPtr<IDetailsView> DetailsView = DetailLayout.GetDetailsViewSharedPtr();
27   Объявляет — bool bIsAdvanced = DetailsView && DetailsView->GetSelectedActorInfo().NumSelected > 0;
29   Вызывает RenderingCategory->AddProperty( MaterialProperty, bIsAdvanced ? EPropertyLocation::Advanced : EPropertyLocation::Default )
```

<a id="sym-1028093"></a>

## FMeshComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MeshComponentDetails.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FMeshComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028091)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028094"></a>

## FMeshComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MeshComponentDetails.h, строка 18 · prototype

```
void FMeshComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028092)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028095"></a>

## __anonad1efcb10111::GetFilterClassFromProperty

Source/Editor/DetailCustomizations/Private/MeshDeformerCustomizations.cpp, строка 15 · function

```
UClass * __anonad1efcb10111::GetFilterClassFromProperty(TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 15–44

```
17 Объявляет — TArray<UObject*> OwningObjects;
18 Вызывает InPropertyHandle->GetOuterObjects(OwningObjects)
19 Если (OwningObjects.Num() == 0)
21   Возвращает nullptr
25 Объявляет — UClass* FilterClass = OwningObjects[0]->GetClass();
28 Объявляет — FProperty* DeformerProperty = InPropertyHandle->GetProperty();
29 Объявляет — static const FName FilterName(TEXT("Filter"));
30 Объявляет — const FString& FilterClassPath = DeformerProperty->GetMetaData(FilterName);
31 Если (!FilterClassPath.IsEmpty())
33   Объявляет — FSoftClassPath FilterSoftClassPath(FilterClassPath);
34   Записывает в FilterClass значение FilterSoftClassPath.ResolveClass()
38 Если (FilterClass != nullptr && !FilterClass->IsChildOf(UActorComponent::StaticClass()))
40   Записывает в FilterClass значение nullptr
43 Возвращает FilterClass
```

<a id="sym-1028096"></a>

## __anonad1efcb10111::GetPrimaryBindingClassFromAssetData

Source/Editor/DetailCustomizations/Private/MeshDeformerCustomizations.cpp, строка 47 · function

```
UClass * __anonad1efcb10111::GetPrimaryBindingClassFromAssetData(FAssetData const & AssetData)
```

AST · строки 47–57

```
49 Объявляет — UClass* BindingClass = nullptr;
50 Объявляет — FString BindingClassPath;
51 Если (AssetData.GetTagValue<FString>("PrimaryBindingClass", BindingClassPath))
53   Объявляет — FSoftClassPath BindingSoftClassPath(BindingClassPath);
54   Записывает в BindingClass значение BindingSoftClassPath.ResolveClass()
56 Возвращает BindingClass
```

<a id="sym-1028097"></a>

## FMeshDeformerCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MeshDeformerCustomizations.cpp, строка 61 · function

```
TSharedRef<IPropertyTypeCustomization> FMeshDeformerCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMeshDeformerCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает MakeShareable(new FMeshDeformerCustomization)
```

<a id="sym-1028098"></a>

## FMeshDeformerCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MeshDeformerCustomizations.cpp, строка 66 · function

```
void FMeshDeformerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 66–103

```
71 Объявляет — UClass* FilterClass = GetFilterClassFromProperty(InPropertyHandle);
73 Операция — InHeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(InPropertyHandle) .AllowedClass(UMeshDeformer::StaticClass()) .OnShouldFilterAsset_Lambda([FilterClass](FAssetData const& AssetData) { // Filter depending on whether the PrimaryBindingClass matches our owning object. // First try to load the class type from the asset registry. UClass* BindingClass = GetPrimaryBindingClassFromAssetData(AssetData); // If we can't find the tag in the registry then load the full object to get the class type (slow). if (BindingClass == nullptr) { if (UObject* Object = AssetData.GetAsset()) { FAssetData AssetDataWithObjectRegistryTags; Object->GetAssetRegistryTags(AssetDataWithObjectRegistryTags); BindingClass = GetPrimaryBindingClassFromAssetData(AssetDataWithObjectRegistryTags); } } const bool bHideEntry = FilterClass != nullptr && BindingClass != nullptr && !FilterClass->IsChildOf(BindingClass); return bHideEntry; }) ]
```

<a id="sym-1028099"></a>

## FMeshDeformerCustomization::CustomizeHeader::__anonad1efcb10202

Source/Editor/DetailCustomizations/Private/MeshDeformerCustomizations.cpp, строка 83 · function

```
FMeshDeformerCustomization::CustomizeHeader::__anonad1efcb10202(FAssetData const& AssetData)
```

Лямбда AST · строки 83–101

```
82 Захват лямбды — [FilterClass]
86 Объявляет — UClass* BindingClass = GetPrimaryBindingClassFromAssetData(AssetData);
89 Если (BindingClass == nullptr)
91   Если (UObject* Object = AssetData.GetAsset())
93     Объявляет — FAssetData AssetDataWithObjectRegistryTags;
94     Вызывает Object->GetAssetRegistryTags(AssetDataWithObjectRegistryTags)
95     Записывает в BindingClass значение GetPrimaryBindingClassFromAssetData(AssetDataWithObjectRegistryTags)
99 Объявляет — const bool bHideEntry = FilterClass != nullptr && BindingClass != nullptr && !FilterClass->IsChildOf(BindingClass);
100 Возвращает bHideEntry
```

<a id="sym-1028100"></a>

## FMeshDeformerCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MeshDeformerCustomizations.h, строка 10 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMeshDeformerCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028097)

<a id="sym-1028101"></a>

## FMeshDeformerCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MeshDeformerCustomizations.h, строка 13 · prototype

```
void FMeshDeformerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028098)

Комментарий исходника

```
IPropertyTypeCustomization overrides
```

<a id="sym-1028102"></a>

## FMeshDeformerCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MeshDeformerCustomizations.h, строка 18 · function

```
void FMeshDeformerCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 18–21

```
21 Пустое тело функции.
```

<a id="sym-1028103"></a>

## FMeshMergingSettingsObjectCustomization::~FMeshMergingSettingsObjectCustomization

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.cpp, строка 24 · function

```
FMeshMergingSettingsObjectCustomization::~FMeshMergingSettingsObjectCustomization()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1028104"></a>

## FMeshMergingSettingsObjectCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.cpp, строка 28 · function

```
void FMeshMergingSettingsObjectCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 28–82

```
30 Объявляет — TSharedRef<IPropertyHandle> SettingsHandle = LayoutBuilder.GetProperty(FName("UMeshMergingSettingsObject.Settings"));
32 Объявляет — FName MeshCategory("MeshSettings");
33 Объявляет — IDetailCategoryBuilder& MeshCategoryBuilder = LayoutBuilder.EditCategory(MeshCategory);
35 Объявляет — TArray<TSharedRef<IPropertyHandle>> SimpleDefaultProperties;
36 Вызывает MeshCategoryBuilder.GetDefaultProperties(SimpleDefaultProperties, true, true)
37 Вызывает MeshCategoryBuilder.AddProperty(SettingsHandle)
39 Объявляет — FName CategoryMetaData("Category");
40 Перебор — for (TSharedRef<IPropertyHandle> Property: SimpleDefaultProperties)
42   Объявляет — const FString& CategoryName = Property->GetMetaData(CategoryMetaData);
44   Объявляет — IDetailCategoryBuilder& CategoryBuilder = LayoutBuilder.EditCategory(*CategoryName);
45   Объявляет — IDetailPropertyRow& PropertyRow = CategoryBuilder.AddProperty(Property);
47   Если (Property->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FMeshMergingSettings, SpecificLOD))
49     Объявляет — static const FName EditConditionName = "EnumCondition";
50     Объявляет — int32 EnumCondition = Property->GetIntMetaData(EditConditionName);
51     Вызывает PropertyRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FMeshMergingSettingsObjectCustomization::ArePropertiesVisible, EnumCondition)))
53   Иначе
53     Если (Property->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FMeshMergingSettings, LODSelectionType))
55       Записывает в EnumProperty значение Property
57       Объявляет — TSharedPtr<FPropertyRestriction> EnumRestriction = MakeShareable(new FPropertyRestriction(LOCTEXT("NoSupport","Unable to support this option in Merge Actor")));
58       Объявляет — const UEnum* const MeshLODSelectionTypeEnum = StaticEnum<EMeshLODSelectionType>();
59       Вызывает EnumRestriction->AddDisabledValue(MeshLODSelectionTypeEnum->GetNameStringByValue((uint8)EMeshLODSelectionType::CalculateLOD))
60       Вызывает EnumProperty->AddRestriction(EnumRestriction.ToSharedRef())
64 Объявляет — FName MaterialCategory("MaterialSettings");
65 Объявляет — IDetailCategoryBuilder& MaterialCategoryBuilder = LayoutBuilder.EditCategory(MaterialCategory);
66 Вызывает SimpleDefaultProperties.Empty()
67 Вызывает MaterialCategoryBuilder.GetDefaultProperties(SimpleDefaultProperties, true, true)
69 Перебор — for (TSharedRef<IPropertyHandle> Property : SimpleDefaultProperties)
71   Объявляет — const FString& CategoryName = Property->GetMetaData(CategoryMetaData);
73   Объявляет — IDetailCategoryBuilder& CategoryBuilder = LayoutBuilder.EditCategory(*CategoryName);
74   Объявляет — IDetailPropertyRow& PropertyRow = CategoryBuilder.AddProperty(Property);
77   Если (CategoryName.Compare("MaterialSettings") == 0)
79     Вызывает PropertyRow.IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FMeshMergingSettingsObjectCustomization::AreMaterialPropertiesEnabled)))
```

<a id="sym-1028105"></a>

## FMeshMergingSettingsObjectCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.cpp, строка 84 · function

```
TSharedRef<IDetailCustomization> FMeshMergingSettingsObjectCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMeshMergingSettingsObjectCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает MakeShareable(new FMeshMergingSettingsObjectCustomization)
```

<a id="sym-1028106"></a>

## FMeshMergingSettingsObjectCustomization::ArePropertiesVisible

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.cpp, строка 89 · function

```
EVisibility FMeshMergingSettingsObjectCustomization::ArePropertiesVisible(const int32 VisibleType) const
```

AST · строки 89–94

```
91 Объявляет — uint8 CurrentEnumValue = 0;
92 Вызывает EnumProperty->GetValue(CurrentEnumValue)
93 Возвращает (CurrentEnumValue == VisibleType) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1028107"></a>

## FMeshMergingSettingsObjectCustomization::AreMaterialPropertiesEnabled

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.cpp, строка 96 · function

```
bool FMeshMergingSettingsObjectCustomization::AreMaterialPropertiesEnabled() const
```

AST · строки 96–102

```
98 Объявляет — uint8 CurrentEnumValue = 0;
99 Вызывает EnumProperty->GetValue(CurrentEnumValue)
101 Возвращает !(CurrentEnumValue == (uint8)EMeshLODSelectionType::AllLODs)
```

<a id="sym-1028108"></a>

## FMeshMergingSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.cpp, строка 104 · function

```
TSharedRef<IPropertyTypeCustomization> FMeshMergingSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMeshMergingSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает MakeShareable(new FMeshMergingSettingsCustomization)
```

<a id="sym-1028109"></a>

## FMeshMergingSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.cpp, строка 109 · function

```
void FMeshMergingSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 109–120

```
111 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget(StructPropertyHandle->GetPropertyDisplayName()) ] .ValueContent() [ StructPropertyHandle->CreatePropertyValueWidget(false) ]
```

<a id="sym-1028110"></a>

## FMeshMergingSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.cpp, строка 122 · function

```
void FMeshMergingSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 122–135

```
124 Объявляет — uint32 NumChildren = 0;
126 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
128 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
130   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
131   Объявляет — IDetailPropertyRow& NewRow = ChildBuilder.AddProperty(ChildHandle);
133   Вызывает AddResetToDefaultOverrides(NewRow)
```

<a id="sym-1028111"></a>

## FMeshMergingSettingsObjectCustomization::~FMeshMergingSettingsObjectCustomization

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.h, строка 20 · prototype

```
FMeshMergingSettingsObjectCustomization::~FMeshMergingSettingsObjectCustomization()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028103)

<a id="sym-1028112"></a>

## FMeshMergingSettingsObjectCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.h, строка 23 · prototype

```
void FMeshMergingSettingsObjectCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028104)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-1028113"></a>

## FMeshMergingSettingsObjectCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.h, строка 27 · prototype

```
TSharedRef<IDetailCustomization> FMeshMergingSettingsObjectCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028105)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028114"></a>

## FMeshMergingSettingsObjectCustomization::ArePropertiesVisible

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.h, строка 29 · prototype

```
EVisibility FMeshMergingSettingsObjectCustomization::ArePropertiesVisible(const int32 VisibleType) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028106)

<a id="sym-1028115"></a>

## FMeshMergingSettingsObjectCustomization::AreMaterialPropertiesEnabled

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.h, строка 30 · prototype

```
bool FMeshMergingSettingsObjectCustomization::AreMaterialPropertiesEnabled() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028107)

<a id="sym-1028116"></a>

## FMeshMergingSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.h, строка 39 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMeshMergingSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028108)

<a id="sym-1028117"></a>

## FMeshMergingSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.h, строка 42 · prototype

```
void FMeshMergingSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028109)

Комментарий исходника

```
IPropertyTypeCustomization instance
```

<a id="sym-1028118"></a>

## FMeshMergingSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MeshMergingSettingsCustomization.h, строка 43 · prototype

```
void FMeshMergingSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028110)

<a id="sym-1028119"></a>

## FMeshProxySettingsCustomizations::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 27 · function

```
void FMeshProxySettingsCustomizations::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1028120"></a>

## FMeshProxySettingsCustomizations::MakeInstance

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 32 · function

```
TSharedRef<IPropertyTypeCustomization> FMeshProxySettingsCustomizations::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMeshProxySettingsCustomizations. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает MakeShareable(new FMeshProxySettingsCustomizations)
```

<a id="sym-1028121"></a>

## FMeshProxySettingsCustomizations::UseNativeProxyLODTool

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 38 · function

```
bool FMeshProxySettingsCustomizations::UseNativeProxyLODTool() const
```

AST · строки 38–42

```
40 Объявляет — IMeshMerging* MergeModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface").GetMeshMergingInterface();
41 Возвращает MergeModule && MergeModule->GetName().Equals("ProxyLODMeshMerging")
```

<a id="sym-1028122"></a>

## FMeshProxySettingsCustomizations::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 44 · function

```
void FMeshProxySettingsCustomizations::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 44–182

```
47 Объявляет — uint32 NumChildren;
48 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
49 Объявляет — TMap<FName, TSharedPtr< IPropertyHandle > > PropertyHandles;
50 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
52   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
53   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
55   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
58 Объявляет — TArray<UObject*> OutersList;
59 Вызывает StructPropertyHandle->GetOuterObjects(OutersList)
60 Записывает в bIsEditingHLODLayer значение Algo::AnyOf(OutersList, [](UObject* Outer) { return Outer->IsInA(UHLODLayer::StaticClass()); })
64 Объявляет — IMeshReductionManagerModule& ModuleManager = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface");
65 Объявляет — IMeshMerging* MergeModule = ModuleManager.GetMeshMergingInterface();
68 Объявляет — static const FName ShowOnlyInners("ShowOnlyInnerProperties");
69 Объявляет — bool bCreateSettingsGroup = !StructPropertyHandle->HasMetaData(ShowOnlyInners);
70 Объявляет — IDetailGroup* MeshSettingsGroup = nullptr;
72 Если (bCreateSettingsGroup)
74   Записывает в MeshSettingsGroup значение &ChildBuilder.AddGroup(NAME_None, FText::FromString("Proxy Settings"))
77 Объявляет — auto AddPropertyToGroup = [bCreateSettingsGroup, &ChildBuilder, &MeshSettingsGroup](const TSharedRef<IPropertyHandle>& prop) -> IDetailPropertyRow& { if (bCreateSettingsGroup) { return MeshSettingsGroup->AddPropertyRow(prop); } else { return ChildBuilder.AddProperty(prop); } };
89 Объявляет — TSharedPtr< IPropertyHandle > HardAngleThresholdPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMeshProxySettings, HardAngleThreshold));
90 Объявляет — TSharedPtr< IPropertyHandle > NormalCalcMethodPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMeshProxySettings, NormalCalculationMethod));
91 Объявляет — TSharedPtr< IPropertyHandle > MaxRayCastDistdPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMeshProxySettings, MaxRayCastDist));
92 Объявляет — TSharedPtr< IPropertyHandle > RecalculateNormalsPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMeshProxySettings, bRecalculateNormals));
93 Объявляет — TSharedPtr< IPropertyHandle > UseLandscapeCullingPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMeshProxySettings, bUseLandscapeCulling));
94 Объявляет — TSharedPtr< IPropertyHandle > LandscapeCullingPrecisionPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMeshProxySettings, LandscapeCullingPrecision));
95 Объявляет — TSharedPtr< IPropertyHandle > MergeDistanceHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMeshProxySettings, MergeDistance));
96 Объявляет — TSharedPtr< IPropertyHandle > UnresolvedGeometryColorHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMeshProxySettings, UnresolvedGeometryColor));
97 Объявляет — TSharedPtr< IPropertyHandle > VoxelSizeHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMeshProxySettings, VoxelSize));
98 Объявляет — TSharedPtr< IPropertyHandle > ScreenSizeHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FMeshProxySettings, ScreenSize));
100 Цикл — for (auto Iter(PropertyHandles.CreateConstIterator()); Iter; ++Iter)
103   Если (Iter.Value() == HardAngleThresholdPropertyHandle)
105     Объявляет — IDetailPropertyRow& MeshProxySettingsRow = AddPropertyToGroup(Iter.Value().ToSharedRef());
106     Вызывает AddResetToDefaultOverrides(MeshProxySettingsRow)
108     Вызывает MeshProxySettingsRow.ToolTip(FText::FromString(FString("Angle at which a hard edge is introduced between faces.  Note: Increases vertex count and may introduce additional UV seams.  It is only recommended if not using normals maps")))
109     Вызывает MeshProxySettingsRow.Visibility(TAttribute<EVisibility>(this, &FMeshProxySettingsCustomizations::IsHardAngleThresholdVisible))
111   Иначе
111     Если (Iter.Value() == NormalCalcMethodPropertyHandle)
113       Объявляет — IDetailPropertyRow& MeshProxySettingsRow = AddPropertyToGroup(Iter.Value().ToSharedRef());
114       Вызывает AddResetToDefaultOverrides(MeshProxySettingsRow)
116       Вызывает MeshProxySettingsRow.Visibility(TAttribute<EVisibility>(this, &FMeshProxySettingsCustomizations::IsNormalCalcMethodVisible))
118     Иначе
118       Если (Iter.Value() == MaxRayCastDistdPropertyHandle)
120         Объявляет — IDetailPropertyRow& MeshProxySettingsRow = AddPropertyToGroup(Iter.Value().ToSharedRef());
121         Вызывает AddResetToDefaultOverrides(MeshProxySettingsRow)
123         Вызывает MeshProxySettingsRow.Visibility(TAttribute<EVisibility>(this, &FMeshProxySettingsCustomizations::IsSearchDistanceVisible))
125       Иначе
125         Если (Iter.Value() == RecalculateNormalsPropertyHandle)
127           Объявляет — IDetailPropertyRow& MeshProxySettingsRow = AddPropertyToGroup(Iter.Value().ToSharedRef());
128           Вызывает AddResetToDefaultOverrides(MeshProxySettingsRow)
130           Вызывает MeshProxySettingsRow.Visibility(TAttribute<EVisibility>(this, &FMeshProxySettingsCustomizations::IsRecalculateNormalsVisible))
132         Иначе
132           Если (Iter.Value() == UseLandscapeCullingPropertyHandle)
134             Объявляет — IDetailPropertyRow& MeshProxySettingsRow = AddPropertyToGroup(Iter.Value().ToSharedRef());
135             Вызывает AddResetToDefaultOverrides(MeshProxySettingsRow)
137             Вызывает MeshProxySettingsRow.DisplayName(FText::FromString(FString("Enable Volume Culling")))
138             Вызывает MeshProxySettingsRow.ToolTip(FText::FromString(FString("Allow culling volumes to exclude geometry.")))
139             Вызывает MeshProxySettingsRow.Visibility(TAttribute<EVisibility>(this, &FMeshProxySettingsCustomizations::IsUseLandscapeCullingVisible))
141           Иначе
141             Если (Iter.Value() == LandscapeCullingPrecisionPropertyHandle)
143               Объявляет — IDetailPropertyRow& MeshProxySettingsRow = AddPropertyToGroup(Iter.Value().ToSharedRef());
144               Вызывает AddResetToDefaultOverrides(MeshProxySettingsRow)
146               Вызывает MeshProxySettingsRow.Visibility(TAttribute<EVisibility>(this, &FMeshProxySettingsCustomizations::IsUseLandscapeCullingPrecisionVisible))
148             Иначе
148               Если (Iter.Value() == MergeDistanceHandle)
150                 Объявляет — IDetailPropertyRow& MeshProxySettingsRow = AddPropertyToGroup(Iter.Value().ToSharedRef());
151                 Вызывает AddResetToDefaultOverrides(MeshProxySettingsRow)
153                 Вызывает MeshProxySettingsRow.Visibility(TAttribute<EVisibility>(this, &FMeshProxySettingsCustomizations::IsMergeDistanceVisible))
155               Иначе
155                 Если (Iter.Value() == UnresolvedGeometryColorHandle)
157                   Объявляет — IDetailPropertyRow& MeshProxySettingsRow = AddPropertyToGroup(Iter.Value().ToSharedRef());
158                   Вызывает AddResetToDefaultOverrides(MeshProxySettingsRow)
160                   Вызывает MeshProxySettingsRow.Visibility(TAttribute<EVisibility>(this, &FMeshProxySettingsCustomizations::IsUnresolvedGeometryColorVisible))
162                 Иначе
162                   Если (Iter.Value() == VoxelSizeHandle)
164                     Объявляет — IDetailPropertyRow& MeshProxySettingsRow = AddPropertyToGroup(Iter.Value().ToSharedRef());
165                     Вызывает AddResetToDefaultOverrides(MeshProxySettingsRow)
167                     Вызывает MeshProxySettingsRow.Visibility(TAttribute<EVisibility>(this, &FMeshProxySettingsCustomizations::IsVoxelSizeVisible))
169                   Иначе
169                     Если (Iter.Value() == ScreenSizeHandle)
171                       Объявляет — IDetailPropertyRow& MeshProxySettingsRow = AddPropertyToGroup(Iter.Value().ToSharedRef());
172                       Вызывает AddResetToDefaultOverrides(MeshProxySettingsRow)
174                       Вызывает MeshProxySettingsRow.Visibility(TAttribute<EVisibility>(this, &FMeshProxySettingsCustomizations::IsScreenSizeVisible))
176                     Иначе
178                       Объявляет — IDetailPropertyRow& SettingsRow = AddPropertyToGroup(Iter.Value().ToSharedRef());
179                       Вызывает AddResetToDefaultOverrides(SettingsRow)
```

<a id="sym-1028123"></a>

## FMeshProxySettingsCustomizations::CustomizeChildren::__anon40e855b00102

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 60 · function

```
FMeshProxySettingsCustomizations::CustomizeChildren::__anon40e855b00102(UObject* Outer)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — []
60 Возвращает Outer->IsInA(UHLODLayer::StaticClass())
```

<a id="sym-1028124"></a>

## FMeshProxySettingsCustomizations::CustomizeChildren::__anon40e855b00202

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 77 · function

```
IDetailPropertyRow & FMeshProxySettingsCustomizations::CustomizeChildren::__anon40e855b00202(const TSharedRef<IPropertyHandle>& prop)
```

Лямбда AST · строки 77–86

```
77 Захват лямбды — [bCreateSettingsGroup, &ChildBuilder, &MeshSettingsGroup]
78 Если (bCreateSettingsGroup)
80   Возвращает MeshSettingsGroup->AddPropertyRow(prop)
82 Иначе
84   Возвращает ChildBuilder.AddProperty(prop)
```

<a id="sym-1028125"></a>

## FMeshProxySettingsCustomizations::IsThirdPartySpecificVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 184 · function

```
EVisibility FMeshProxySettingsCustomizations::IsThirdPartySpecificVisible() const
```

AST · строки 184–195

```
187 Объявляет — static bool bUseNativeTool = UseNativeProxyLODTool();
189 Если (bUseNativeTool)
191   Возвращает EVisibility::Hidden
194 Возвращает EVisibility::Visible
```

<a id="sym-1028126"></a>

## FMeshProxySettingsCustomizations::IsProxyLODSpecificVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 197 · function

```
EVisibility FMeshProxySettingsCustomizations::IsProxyLODSpecificVisible() const
```

AST · строки 197–208

```
200 Объявляет — static bool bUseNativeTool = UseNativeProxyLODTool();
202 Если (bUseNativeTool)
204   Возвращает EVisibility::Visible
207 Возвращает EVisibility::Hidden
```

<a id="sym-1028127"></a>

## FMeshProxySettingsCustomizations::IsHardAngleThresholdVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 210 · function

```
EVisibility FMeshProxySettingsCustomizations::IsHardAngleThresholdVisible() const
```

Возвращает результат IsProxyLODSpecificVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–215

```
214 Возвращает IsProxyLODSpecificVisible()
```

<a id="sym-1028128"></a>

## FMeshProxySettingsCustomizations::IsNormalCalcMethodVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 217 · function

```
EVisibility FMeshProxySettingsCustomizations::IsNormalCalcMethodVisible() const
```

Возвращает результат IsProxyLODSpecificVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–221

```
220 Возвращает IsProxyLODSpecificVisible()
```

<a id="sym-1028129"></a>

## FMeshProxySettingsCustomizations::IsRecalculateNormalsVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 223 · function

```
EVisibility FMeshProxySettingsCustomizations::IsRecalculateNormalsVisible() const
```

Возвращает результат IsThirdPartySpecificVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает IsThirdPartySpecificVisible()
```

<a id="sym-1028130"></a>

## FMeshProxySettingsCustomizations::IsUseLandscapeCullingVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 228 · function

```
EVisibility FMeshProxySettingsCustomizations::IsUseLandscapeCullingVisible() const
```

AST · строки 228–231

```
230 Возвращает EVisibility::Visible
```

<a id="sym-1028131"></a>

## FMeshProxySettingsCustomizations::IsUseLandscapeCullingPrecisionVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 233 · function

```
EVisibility FMeshProxySettingsCustomizations::IsUseLandscapeCullingPrecisionVisible() const
```

Возвращает результат IsThirdPartySpecificVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает IsThirdPartySpecificVisible()
```

<a id="sym-1028132"></a>

## FMeshProxySettingsCustomizations::IsMergeDistanceVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 238 · function

```
EVisibility FMeshProxySettingsCustomizations::IsMergeDistanceVisible() const
```

AST · строки 238–241

```
240 Возвращает EVisibility::Visible
```

<a id="sym-1028133"></a>

## FMeshProxySettingsCustomizations::IsUnresolvedGeometryColorVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 242 · function

```
EVisibility FMeshProxySettingsCustomizations::IsUnresolvedGeometryColorVisible() const
```

Возвращает результат IsProxyLODSpecificVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает IsProxyLODSpecificVisible()
```

<a id="sym-1028134"></a>

## FMeshProxySettingsCustomizations::IsSearchDistanceVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 246 · function

```
EVisibility FMeshProxySettingsCustomizations::IsSearchDistanceVisible() const
```

Возвращает результат IsProxyLODSpecificVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает IsProxyLODSpecificVisible()
```

<a id="sym-1028135"></a>

## FMeshProxySettingsCustomizations::IsVoxelSizeVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 250 · function

```
EVisibility FMeshProxySettingsCustomizations::IsVoxelSizeVisible() const
```

Возвращает результат IsProxyLODSpecificVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает IsProxyLODSpecificVisible()
```

<a id="sym-1028136"></a>

## FMeshProxySettingsCustomizations::IsScreenSizeVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.cpp, строка 254 · function

```
EVisibility FMeshProxySettingsCustomizations::IsScreenSizeVisible() const
```

AST · строки 254–257

```
256 Возвращает bIsEditingHLODLayer ? EVisibility::Hidden : IsProxyLODSpecificVisible()
```

<a id="sym-1028137"></a>

## FMeshProxySettingsCustomizations::MakeInstance

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMeshProxySettingsCustomizations::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028120)

<a id="sym-1028138"></a>

## FMeshProxySettingsCustomizations::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 21 · prototype

```
void FMeshProxySettingsCustomizations::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028119)

Комментарий исходника

```
IPropertyTypeCustomization instance
```

<a id="sym-1028139"></a>

## FMeshProxySettingsCustomizations::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 22 · prototype

```
void FMeshProxySettingsCustomizations::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028122)

<a id="sym-1028140"></a>

## FMeshProxySettingsCustomizations::IsHardAngleThresholdVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 25 · prototype

```
EVisibility FMeshProxySettingsCustomizations::IsHardAngleThresholdVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028127)

<a id="sym-1028141"></a>

## FMeshProxySettingsCustomizations::IsRecalculateNormalsVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 26 · prototype

```
EVisibility FMeshProxySettingsCustomizations::IsRecalculateNormalsVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028129)

<a id="sym-1028142"></a>

## FMeshProxySettingsCustomizations::IsUseLandscapeCullingVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 27 · prototype

```
EVisibility FMeshProxySettingsCustomizations::IsUseLandscapeCullingVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028130)

<a id="sym-1028143"></a>

## FMeshProxySettingsCustomizations::IsUseLandscapeCullingPrecisionVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 28 · prototype

```
EVisibility FMeshProxySettingsCustomizations::IsUseLandscapeCullingPrecisionVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028131)

<a id="sym-1028144"></a>

## FMeshProxySettingsCustomizations::IsMergeDistanceVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 29 · prototype

```
EVisibility FMeshProxySettingsCustomizations::IsMergeDistanceVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028132)

<a id="sym-1028145"></a>

## FMeshProxySettingsCustomizations::IsUnresolvedGeometryColorVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 30 · prototype

```
EVisibility FMeshProxySettingsCustomizations::IsUnresolvedGeometryColorVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028133)

<a id="sym-1028146"></a>

## FMeshProxySettingsCustomizations::IsVoxelSizeVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 31 · prototype

```
EVisibility FMeshProxySettingsCustomizations::IsVoxelSizeVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028135)

<a id="sym-1028147"></a>

## FMeshProxySettingsCustomizations::IsScreenSizeVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 32 · prototype

```
EVisibility FMeshProxySettingsCustomizations::IsScreenSizeVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028136)

<a id="sym-1028148"></a>

## FMeshProxySettingsCustomizations::IsNormalCalcMethodVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 33 · prototype

```
EVisibility FMeshProxySettingsCustomizations::IsNormalCalcMethodVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028128)

<a id="sym-1028149"></a>

## FMeshProxySettingsCustomizations::IsSearchDistanceVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 34 · prototype

```
EVisibility FMeshProxySettingsCustomizations::IsSearchDistanceVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028134)

<a id="sym-1028150"></a>

## FMeshProxySettingsCustomizations::IsThirdPartySpecificVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 36 · prototype

```
EVisibility FMeshProxySettingsCustomizations::IsThirdPartySpecificVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028125)

<a id="sym-1028151"></a>

## FMeshProxySettingsCustomizations::IsProxyLODSpecificVisible

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 37 · prototype

```
EVisibility FMeshProxySettingsCustomizations::IsProxyLODSpecificVisible() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028126)

<a id="sym-1028152"></a>

## FMeshProxySettingsCustomizations::UseNativeProxyLODTool

Source/Editor/DetailCustomizations/Private/MeshProxySettingsCustomizations.h, строка 38 · prototype

```
bool FMeshProxySettingsCustomizations::UseNativeProxyLODTool() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028121)

<a id="sym-1028153"></a>

## FMobilityCustomization::FMobilityCustomization

Source/Editor/DetailCustomizations/Private/MobilityCustomization.cpp, строка 34 · function

```
FMobilityCustomization::FMobilityCustomization(TSharedPtr<IPropertyHandle> InMobilityHandle,uint8 InRestrictedMobilityBits,bool InForLight)
```

AST · строки 34–40

```
36 Записывает в MobilityHandle значение InMobilityHandle
37 Вызывает MobilityHandle->MarkHiddenByCustomization()
38 Записывает в RestrictedMobilityBits значение InRestrictedMobilityBits
39 Записывает в bForLight значение InForLight
```

<a id="sym-1028154"></a>

## FMobilityCustomization::GetName

Source/Editor/DetailCustomizations/Private/MobilityCustomization.cpp, строка 42 · function

```
FName FMobilityCustomization::GetName() const
```

AST · строки 42–50

```
44 Объявляет — const FProperty* Property = MobilityHandle->GetProperty();
45 Если (Property != nullptr)
47   Возвращает Property->GetFName()
49 Возвращает NAME_None
```

<a id="sym-1028155"></a>

## FMobilityCustomization::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/MobilityCustomization.cpp, строка 52 · function

```
void FMobilityCustomization::GenerateHeaderRowContent(FDetailWidgetRow & WidgetRow)
```

AST · строки 52–138

```
54 Объявляет — TSharedRef<SSegmentedControl<EComponentMobility::Type>> ButtonOptionsPanel = SNew(SSegmentedControl<EComponentMobility::Type>) .Value(this, &FMobilityCustomization::GetActiveMobility) .OnValueChanged(this, &FMobilityCustomization::OnMobilityChanged);
59 Вызывает WidgetRow .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("Mobility", "Mobility")) .ToolTipText(this, &FMobilityCustomization::GetMobilityToolTip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(0) [ ButtonOptionsPanel ] .FilterString(LOCTEXT("Mobility", "Mobility"))
74 Объявляет — bool bShowStatic = !( RestrictedMobilityBits & StaticMobilityBitMask );
75 Объявляет — bool bShowStationary = !( RestrictedMobilityBits & StationaryMobilityBitMask );
77 Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
79 Если (bForLight && CVarHideLightStaticMobilityWhenStaticLightingDisabled.GetValueOnGameThread())
81   Обновляет bShowStatic операцией &= с bAllowStaticLighting
84 Объявляет — int32 ColumnIndex = 0;
86 Если ( bShowStatic )
88   Объявляет — FText StaticTooltip = bForLight ? LOCTEXT("Mobility_Static_Light_Tooltip", "A static light can't be changed in game.\n* Fully Baked Lighting\n* Fastest Rendering") : LOCTEXT("Mobility_Static_Tooltip", "A static object can't be changed in game.\n* Allows Baked Lighting\n* Fastest Rendering");
93   Вызывает ButtonOptionsPanel->AddSlot(EComponentMobility::Static) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.MobilityFont")) .Text(LOCTEXT("Static", "Static")) ] .ToolTip(StaticTooltip)
105 Если ( bShowStationary )
107   Объявляет — FText StationaryTooltip = bForLight ? LOCTEXT("Mobility_Stationary_Tooltip", "A stationary light will only have its shadowing and bounced lighting from static geometry baked by Lightmass, all other lighting will be dynamic.  It can change color and intensity in game.\n* Can't Move\n* Allows Partially Baked Lighting\n* Dynamic Shadows from Movable objects") : LOCTEXT("Mobility_Stationary_Object_Tooltip", "A stationary object can be changed in game but not moved, and enables cached lighting methods. \n* Cached Dynamic Shadows.");
111   Вызывает ButtonOptionsPanel->AddSlot(EComponentMobility::Stationary) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.MobilityFont")) .Text(LOCTEXT("Stationary", "Stationary")) ] .ToolTip(StationaryTooltip)
122 Объявляет — FText MovableTooltip = bForLight ? LOCTEXT("Mobility_Movable_Light_Tooltip", "Movable lights can be moved and changed in game.\n* Totally Dynamic\n* Whole Scene Dynamic Shadows\n* Slowest Rendering") : LOCTEXT("Mobility_Movable_Tooltip", "Movable objects can be moved and changed in game.\n* Totally Dynamic\n* Casts a Dynamic Shadow \n* Slowest Rendering");
127 Вызывает ButtonOptionsPanel->AddSlot(EComponentMobility::Movable) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.MobilityFont")) .Text(LOCTEXT("Movable", "Movable")) ] .ToolTip(MovableTooltip)
137 Вызывает ButtonOptionsPanel->RebuildChildren()
```

<a id="sym-1028156"></a>

## FMobilityCustomization::GetActiveMobility

Source/Editor/DetailCustomizations/Private/MobilityCustomization.cpp, строка 140 · function

```
EComponentMobility::Type FMobilityCustomization::GetActiveMobility() const
```

AST · строки 140–151

```
142 Если (MobilityHandle.IsValid())
144   Объявляет — uint8 MobilityByte;
145   Вызывает MobilityHandle->GetValue(MobilityByte)
147   Возвращает (EComponentMobility::Type)MobilityByte
150 Возвращает EComponentMobility::Static
```

<a id="sym-1028157"></a>

## FMobilityCustomization::GetMobilityTextColor

Source/Editor/DetailCustomizations/Private/MobilityCustomization.cpp, строка 153 · function

```
FSlateColor FMobilityCustomization::GetMobilityTextColor(EComponentMobility::Type InMobility) const
```

AST · строки 153–164

```
155 Если (MobilityHandle.IsValid())
157   Объявляет — uint8 MobilityByte;
158   Вызывает MobilityHandle->GetValue(MobilityByte)
160   Возвращает MobilityByte == InMobility ? FSlateColor(FLinearColor(0, 0, 0)) : FSlateColor(FLinearColor(0.72f, 0.72f, 0.72f, 1.f))
163 Возвращает FSlateColor(FLinearColor(0.72f, 0.72f, 0.72f, 1.f))
```

<a id="sym-1028158"></a>

## FMobilityCustomization::OnMobilityChanged

Source/Editor/DetailCustomizations/Private/MobilityCustomization.cpp, строка 166 · function

```
void FMobilityCustomization::OnMobilityChanged(EComponentMobility::Type InMobility)
```

AST · строки 166–172

```
168 Если (MobilityHandle.IsValid())
170   Вызывает MobilityHandle->SetValue((uint8)InMobility)
```

<a id="sym-1028159"></a>

## FMobilityCustomization::GetMobilityToolTip

Source/Editor/DetailCustomizations/Private/MobilityCustomization.cpp, строка 174 · function

```
FText FMobilityCustomization::GetMobilityToolTip() const
```

AST · строки 174–182

```
176 Если (MobilityHandle.IsValid())
178   Возвращает MobilityHandle->GetToolTipText()
181 Возвращает FText::GetEmpty()
```

<a id="sym-1028160"></a>

## FMotionControllerDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MotionControllerDetails.cpp, строка 13 · function

```
TSharedRef<IDetailCustomization> FMotionControllerDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMotionControllerDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable(new FMotionControllerDetails)
```

<a id="sym-1028161"></a>

## FMotionControllerDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MotionControllerDetails.cpp, строка 18 · function

```
void FMotionControllerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 18–35

```
20 Записывает в MotionSourceProperty значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMotionControllerComponent, MotionSource))
21 Вызывает MotionSourceProperty->MarkHiddenByCustomization()
23 Объявляет — IDetailCategoryBuilder& MotionSourcePropertyGroup = DetailLayout.EditCategory(*MotionSourceProperty->GetMetaData(TEXT("Category")));
24 Операция — MotionSourcePropertyGroup.AddCustomRow(LOCTEXT("MotionSourceLabel", "Motion Source")) .NameContent() [ MotionSourceProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SMotionSourceWidget) .OnGetMotionSourceText(this, &FMotionControllerDetails::GetMotionSourceValueText) .OnMotionSourceChanged(this, &FMotionControllerDetails::OnMotionSourceChanged) ]
```

<a id="sym-1028162"></a>

## FMotionControllerDetails::OnMotionSourceChanged

Source/Editor/DetailCustomizations/Private/MotionControllerDetails.cpp, строка 37 · function

```
void FMotionControllerDetails::OnMotionSourceChanged(FName NewMotionSource)
```

Передаёт управление MotionSourceProperty->SetValue с аргументами NewMotionSource. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает MotionSourceProperty->SetValue(NewMotionSource)
```

<a id="sym-1028163"></a>

## FMotionControllerDetails::GetMotionSourceValueText

Source/Editor/DetailCustomizations/Private/MotionControllerDetails.cpp, строка 42 · function

```
FText FMotionControllerDetails::GetMotionSourceValueText() const
```

AST · строки 42–47

```
44 Объявляет — FName MotionSource;
45 Вызывает MotionSourceProperty->GetValue(MotionSource)
46 Возвращает FText::FromName(MotionSource)
```

<a id="sym-1028164"></a>

## FMotionControllerDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MotionControllerDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FMotionControllerDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028160)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028165"></a>

## FMotionControllerDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MotionControllerDetails.h, строка 19 · prototype

```
void FMotionControllerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028161)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028166"></a>

## FMotionControllerDetails::OnMotionSourceChanged

Source/Editor/DetailCustomizations/Private/MotionControllerDetails.h, строка 26 · prototype

```
void FMotionControllerDetails::OnMotionSourceChanged(FName NewMotionSource)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028162)

Комментарий исходника

```
Delegate handler for when UI changes motion source
```

<a id="sym-1028167"></a>

## FMotionControllerDetails::GetMotionSourceValueText

Source/Editor/DetailCustomizations/Private/MotionControllerDetails.h, строка 29 · prototype

```
FText FMotionControllerDetails::GetMotionSourceValueText() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028163)

Комментарий исходника

```
Return text for motion source combo box
```

<a id="sym-1028168"></a>

## SMotionControllerSourceGraphPin::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/MotionControllerPinFactory.cpp, строка 26 · function

```
SMotionControllerSourceGraphPin::SLATE_BEGIN_ARGS(SMotionControllerSourceGraphPin)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1028169"></a>

## SMotionControllerSourceGraphPin::SLATE_END_ARGS

Source/Editor/DetailCustomizations/Private/MotionControllerPinFactory.cpp, строка 27 · function

```
SMotionControllerSourceGraphPin::SLATE_END_ARGS()
```

Границы Ctags · строки 27–32

```
31 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1028170"></a>

## SMotionControllerSourceGraphPin::GetDefaultValueWidget

Source/Editor/DetailCustomizations/Private/MotionControllerPinFactory.cpp, строка 35 · function

```
TSharedRef<SWidget> SMotionControllerSourceGraphPin::GetDefaultValueWidget()
```

AST · строки 35–41

```
37 Возвращает SNew(SMotionSourceWidget) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .OnMotionSourceChanged(this, &SMotionControllerSourceGraphPin::OnMotionSourceChanged) .OnGetMotionSourceText(this, &SMotionControllerSourceGraphPin::GetMotionSourceValueText)
```

<a id="sym-1028171"></a>

## SMotionControllerSourceGraphPin::OnMotionSourceChanged

Source/Editor/DetailCustomizations/Private/MotionControllerPinFactory.cpp, строка 46 · function

```
void SMotionControllerSourceGraphPin::OnMotionSourceChanged(FName NewMotionSource)
```

AST · строки 46–57

```
48 Объявляет — FString NewMotionSourceString = NewMotionSource.ToString();
50 Если (!GraphPinObj->GetDefaultAsString().Equals(NewMotionSourceString))
52   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeMotionSourcePinValue", "Change Motion Source Pin Value"));
53   Вызывает GraphPinObj->Modify()
55   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, NewMotionSourceString)
```

<a id="sym-1028172"></a>

## SMotionControllerSourceGraphPin::GetMotionSourceValueText

Source/Editor/DetailCustomizations/Private/MotionControllerPinFactory.cpp, строка 59 · function

```
FText SMotionControllerSourceGraphPin::GetMotionSourceValueText() const
```

AST · строки 59–62

```
61 Возвращает FText::FromString(GraphPinObj->GetDefaultAsString())
```

<a id="sym-1028173"></a>

## FMotionControllerPinFactory::CreatePin

Source/Editor/DetailCustomizations/Private/MotionControllerPinFactory.cpp, строка 66 · function

```
TSharedPtr<class SGraphPin> FMotionControllerPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 66–80

```
68 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Name)
70   Если (UK2Node_VariableSet* Setter = Cast<UK2Node_VariableSet>(InPin->GetOuter()))
72     Если (Setter->GetVariableSourceClass() == UMotionControllerComponent::StaticClass() && Setter->GetVarName() == GET_MEMBER_NAME_CHECKED(UMotionControllerComponent, MotionSource))
74       Возвращает SNew(SMotionControllerSourceGraphPin, InPin)
79 Возвращает nullptr
```

<a id="sym-1028174"></a>

## FMotionControllerPinFactory::CreatePin

Source/Editor/DetailCustomizations/Private/MotionControllerPinFactory.h, строка 10 · prototype

```
TSharedPtr<class SGraphPin> FMotionControllerPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028173)

<a id="sym-1028175"></a>

## SMotionSourceWidget::Construct

Source/Editor/DetailCustomizations/Private/MotionControllerSourceCustomization.cpp, строка 23 · function

```
void SMotionSourceWidget::Construct(const FArguments & InArgs)
```

AST · строки 23–45

```
25 Вызывает check(InArgs._OnMotionSourceChanged.IsBound())
26 Вызывает check(InArgs._OnGetMotionSourceText.IsBound())
28 Записывает в OnMotionSourceChanged значение InArgs._OnMotionSourceChanged
29 Записывает в OnGetMotionSourceText значение InArgs._OnGetMotionSourceText
31 Операция — this->ChildSlot [ SNew(SComboButton) .ContentPadding(1.f) .OnGetMenuContent(this, &SMotionSourceWidget::BuildMotionSourceMenu) .ButtonContent() [ SNew(SEditableTextBox) .RevertTextOnEscape(true) .SelectAllTextWhenFocused(true) .Text(this, &SMotionSourceWidget::GetMotionSourceText) .OnTextCommitted(this, &SMotionSourceWidget::OnMotionSourceValueTextComitted) ] ]
```

<a id="sym-1028176"></a>

## SMotionSourceWidget::BuildMotionSourceMenu

Source/Editor/DetailCustomizations/Private/MotionControllerSourceCustomization.cpp, строка 47 · function

```
TSharedRef<SWidget> SMotionSourceWidget::BuildMotionSourceMenu()
```

AST · строки 47–89

```
49 Объявляет — TMap<FName, TArray<FName>> CategorizedMotionSources;
51 Объявляет — TArray<IMotionController*> MotionControllers = IModularFeatures::Get().GetModularFeatureImplementations<IMotionController>(IMotionController::GetModularFeatureName());
52 Перебор — for (IMotionController* MotionController : MotionControllers)
54   Если (MotionController)
56     Объявляет — TArray<FMotionControllerSource> MotionSources;
57     Вызывает MotionController->EnumerateSources(MotionSources)
59     Перебор — for (FMotionControllerSource& Source : MotionSources)
61       Вызывает CategorizedMotionSources.FindOrAdd(Source.EditorCategory).AddUnique(Source.SourceName)
66 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
68 Перебор — for (TPair<FName, TArray<FName>> Pair : CategorizedMotionSources)
70   Объявляет — const bool bWrapInSection = !Pair.Key.IsNone();
71   Если (bWrapInSection)
73     Вызывает MenuBuilder.BeginSection(Pair.Key, FText::FromName(Pair.Key))
76   Перебор — for (FName SourceName : Pair.Value)
78     Объявляет — FUIAction MenuAction(FExecuteAction::CreateSP(this, &SMotionSourceWidget::OnMotionSourceComboValueCommited, SourceName));
79     Вызывает MenuBuilder.AddMenuEntry(FText::FromName(SourceName), FText(), FSlateIcon(), MenuAction)
82   Если (bWrapInSection)
84     Вызывает MenuBuilder.EndSection()
88 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1028177"></a>

## SMotionSourceWidget::GetMotionSourceText

Source/Editor/DetailCustomizations/Private/MotionControllerSourceCustomization.cpp, строка 91 · function

```
FText SMotionSourceWidget::GetMotionSourceText() const
```

Возвращает результат OnGetMotionSourceText.Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает OnGetMotionSourceText.Execute()
```

<a id="sym-1028178"></a>

## SMotionSourceWidget::OnMotionSourceValueTextComitted

Source/Editor/DetailCustomizations/Private/MotionControllerSourceCustomization.cpp, строка 96 · function

```
void SMotionSourceWidget::OnMotionSourceValueTextComitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 96–100

```
98 Объявляет — FName NewMotionSource = *InNewText.ToString();
99 Вызывает OnMotionSourceChanged.Execute(NewMotionSource)
```

<a id="sym-1028179"></a>

## SMotionSourceWidget::OnMotionSourceComboValueCommited

Source/Editor/DetailCustomizations/Private/MotionControllerSourceCustomization.cpp, строка 102 · function

```
void SMotionSourceWidget::OnMotionSourceComboValueCommited(FName InMotionSource)
```

AST · строки 102–106

```
104 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Cleared)
105 Вызывает OnMotionSourceChanged.Execute(InMotionSource)
```

<a id="sym-1028180"></a>

## SMotionSourceWidget::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/MotionControllerSourceCustomization.h, строка 21 · function

```
SMotionSourceWidget::SLATE_BEGIN_ARGS(SMotionSourceWidget)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-1028181"></a>

## SMotionSourceWidget::Construct

Source/Editor/DetailCustomizations/Private/MotionControllerSourceCustomization.h, строка 29 · prototype

```
void SMotionSourceWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028175)

<a id="sym-1028182"></a>

## SMotionSourceWidget::BuildMotionSourceMenu

Source/Editor/DetailCustomizations/Private/MotionControllerSourceCustomization.h, строка 34 · prototype

```
TSharedRef<SWidget> SMotionSourceWidget::BuildMotionSourceMenu()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028176)

Комментарий исходника

```
Generate the motion source combo box popup menu
```

<a id="sym-1028183"></a>

## SMotionSourceWidget::GetMotionSourceText

Source/Editor/DetailCustomizations/Private/MotionControllerSourceCustomization.h, строка 37 · prototype

```
FText SMotionSourceWidget::GetMotionSourceText() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028177)

Комментарий исходника

```
Handler for setting combo box text
```

<a id="sym-1028184"></a>

## SMotionSourceWidget::OnMotionSourceValueTextComitted

Source/Editor/DetailCustomizations/Private/MotionControllerSourceCustomization.h, строка 40 · prototype

```
void SMotionSourceWidget::OnMotionSourceValueTextComitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028178)

Комментарий исходника

```
Handler new values from the motion source combo box
```

<a id="sym-1028185"></a>

## SMotionSourceWidget::OnMotionSourceComboValueCommited

Source/Editor/DetailCustomizations/Private/MotionControllerSourceCustomization.h, строка 41 · prototype

```
void SMotionSourceWidget::OnMotionSourceComboValueCommited(FName InMotionSource)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028179)

<a id="sym-1028186"></a>

## FMoviePlayerSettingsDetails::~FMoviePlayerSettingsDetails

Source/Editor/DetailCustomizations/Private/MoviePlayerSettingsDetails.cpp, строка 34 · function

```
FMoviePlayerSettingsDetails::~FMoviePlayerSettingsDetails()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1028187"></a>

## FMoviePlayerSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MoviePlayerSettingsDetails.cpp, строка 38 · function

```
TSharedRef<IDetailCustomization> FMoviePlayerSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMoviePlayerSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает MakeShareable(new FMoviePlayerSettingsDetails)
```

<a id="sym-1028188"></a>

## FMoviePlayerSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MoviePlayerSettingsDetails.cpp, строка 44 · function

```
void FMoviePlayerSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 44–58

```
46 Объявляет — IDetailCategoryBuilder& MoviesCategory = DetailLayout.EditCategory("Movies");
48 Записывает в StartupMoviesPropertyHandle значение DetailLayout.GetProperty("StartupMovies")
50 Объявляет — TSharedRef<FDetailArrayBuilder> StartupMoviesBuilder = MakeShareable( new FDetailArrayBuilder( StartupMoviesPropertyHandle.ToSharedRef() ) );
51 Вызывает StartupMoviesBuilder->OnGenerateArrayElementWidget( FOnGenerateArrayElementWidget::CreateSP(this, &FMoviePlayerSettingsDetails::GenerateArrayElementWidget) )
53 Вызывает MoviesCategory.AddProperty( "bWaitForMoviesToComplete" )
54 Вызывает MoviesCategory.AddProperty( "bMoviesAreSkippable" )
56 Объявляет — const bool bForAdvanced = false;
57 Вызывает MoviesCategory.AddCustomBuilder( StartupMoviesBuilder, bForAdvanced )
```

<a id="sym-1028189"></a>

## FMoviePlayerSettingsDetails::GenerateArrayElementWidget

Source/Editor/DetailCustomizations/Private/MoviePlayerSettingsDetails.cpp, строка 61 · function

```
void FMoviePlayerSettingsDetails::GenerateArrayElementWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 61–85

```
63 Объявляет — IDetailPropertyRow& FilePathRow = ChildrenBuilder.AddProperty( PropertyHandle );
65 Операция — FilePathRow.CustomWidget(false) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0.0f) .MinDesiredWidth(125.0f) [ SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("FileButtonToolTipText", "Choose a file from this computer")) .BrowseDirectory(FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN)) .BrowseTitle(LOCTEXT("PropertyEditorTitle", "File picker...")) .FilePath(this, &FMoviePlayerSettingsDetails::HandleFilePathPickerFilePath, PropertyHandle) .FileTypeFilter(TEXT("MPEG-4 Movie (*.mp4)|*.mp4|Web Movie (*.webm)|*.webm")) .OnPathPicked(this, &FMoviePlayerSettingsDetails::HandleFilePathPickerPathPicked, PropertyHandle) ]
```

<a id="sym-1028190"></a>

## FMoviePlayerSettingsDetails::HandleFilePathPickerPathPicked

Source/Editor/DetailCustomizations/Private/MoviePlayerSettingsDetails.cpp, строка 88 · function

```
void FMoviePlayerSettingsDetails::HandleFilePathPickerPathPicked(const FString & PickedPath,TSharedRef<IPropertyHandle> Property)
```

AST · строки 88–199

```
91 Объявляет — FString OldValue;
92 Если (Property->GetValueAsFormattedString(OldValue) == FPropertyAccess::Success)
94   Если (PickedPath == OldValue)
96     Завершает вызов без значения
100 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_OPEN, FPaths::GetPath(PickedPath))
103 Объявляет — const FString MoviesBaseDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir() + TEXT("Movies/"));
104 Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(PickedPath);
106 Если (FullPath.StartsWith(MoviesBaseDir))
109   Объявляет — FText FailReason;
111   Если (SourceControlHelpers::CheckoutOrMarkForAdd(PickedPath, LOCTEXT("MovieFileDescription", "movie"), FOnPostCheckOut(), FailReason))
114     Вызывает Property->SetValue(FPaths::GetBaseFilename(FullPath.RightChop(MoviesBaseDir.Len())))
116   Иначе
118     Объявляет — FNotificationInfo Info(FailReason);
119     Записывает в Info.ExpireDuration значение 3.0f
120     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
123 Иначе
123   Если (!PickedPath.IsEmpty())
126     Если (FPaths::GetPath(PickedPath).IsEmpty())
128       Объявляет — FString FullPickedPath = FPaths::Combine(MoviesBaseDir, PickedPath);
131       Объявляет — TArray<FString> ExistingMovieFiles;
132       Вызывает IFileManager::Get().FindFiles(ExistingMovieFiles, *MoviesBaseDir)
133       Объявляет — bool bHasValidMovie = ExistingMovieFiles.ContainsByPredicate( [&PickedPath](const FString& ExistingMovie) { return ExistingMovie.Contains(PickedPath); });
140       Если (bHasValidMovie)
143         Вызывает Property->SetValue(FPaths::GetBaseFilename(PickedPath))
145       Иначе
148         Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("ExternalMovieImportNotExistWarning", "This movie does not exist."), LOCTEXT("ExternalMovieImportNotExistTitle", "Does not exist"), TEXT("ImportMovieIntoProjectNotExist"));
152         Записывает в Info.ConfirmText значение LOCTEXT("ExternalMovieImportNotExist_Confirm", "OK")
153         Записывает в Info.CancelText значение LOCTEXT("ExternalMovieImportNotExist_Cancel", "Cancel")
155         Объявляет — FSuppressableWarningDialog ImportWarningDialog(Info);
156         Если (ImportWarningDialog.ShowModal() == FSuppressableWarningDialog::EResult::Cancel)
158           Вызывает Property->SetValue(FPaths::GetBaseFilename(PickedPath))
162     Иначе
165       Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("ExternalMovieImportWarning", "This movie needs to be copied into your project, would you like to copy the file now?"), LOCTEXT("ExternalMovieImportTitle", "Copy Movie"), TEXT("ImportMovieIntoProject"));
169       Записывает в Info.ConfirmText значение LOCTEXT("ExternalMovieImport_Confirm", "Copy")
170       Записывает в Info.CancelText значение LOCTEXT("ExternalMovieImport_Cancel", "Don't Copy")
172       Объявляет — FSuppressableWarningDialog ImportWarningDialog(Info);
174       Если (ImportWarningDialog.ShowModal() != FSuppressableWarningDialog::EResult::Cancel)
176         Объявляет — const FString FileName = FPaths::GetCleanFilename(PickedPath);
177         Объявляет — const FString DestPath = MoviesBaseDir / FileName;
179         Объявляет — FText FailReason;
181         Если (SourceControlHelpers::CopyFileUnderSourceControl(DestPath, PickedPath, LOCTEXT("MovieFileDescription", "movie"), FailReason))
184           Вызывает Property->SetValue(FPaths::GetBaseFilename(DestPath.RightChop(MoviesBaseDir.Len())))
186         Иначе
188           Объявляет — FNotificationInfo FailureInfo(FailReason);
189           Записывает в FailureInfo.ExpireDuration значение 3.0f
190           Вызывает FSlateNotificationManager::Get().AddNotification(FailureInfo)
195   Иначе
197     Вызывает Property->SetValue(PickedPath)
```

<a id="sym-1028191"></a>

## FMoviePlayerSettingsDetails::HandleFilePathPickerPathPicked::__anonafa7c3880102

Source/Editor/DetailCustomizations/Private/MoviePlayerSettingsDetails.cpp, строка 135 · function

```
FMoviePlayerSettingsDetails::HandleFilePathPickerPathPicked::__anonafa7c3880102(const FString& ExistingMovie)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [&PickedPath]
136 Возвращает ExistingMovie.Contains(PickedPath)
```

<a id="sym-1028192"></a>

## FMoviePlayerSettingsDetails::HandleFilePathPickerFilePath

Source/Editor/DetailCustomizations/Private/MoviePlayerSettingsDetails.cpp, строка 202 · function

```
FString FMoviePlayerSettingsDetails::HandleFilePathPickerFilePath(TSharedRef<IPropertyHandle> Property) const
```

AST · строки 202–208

```
204 Объявляет — FString FilePath;
205 Вызывает Property->GetValue(FilePath)
207 Возвращает FilePath
```

<a id="sym-1028193"></a>

## FMoviePlayerSettingsDetails::~FMoviePlayerSettingsDetails

Source/Editor/DetailCustomizations/Private/MoviePlayerSettingsDetails.h, строка 17 · prototype

```
FMoviePlayerSettingsDetails::~FMoviePlayerSettingsDetails()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028186)

<a id="sym-1028194"></a>

## FMoviePlayerSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MoviePlayerSettingsDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FMoviePlayerSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028187)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028195"></a>

## FMoviePlayerSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MoviePlayerSettingsDetails.h, строка 23 · prototype

```
void FMoviePlayerSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028188)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028196"></a>

## FMoviePlayerSettingsDetails::GenerateArrayElementWidget

Source/Editor/DetailCustomizations/Private/MoviePlayerSettingsDetails.h, строка 28 · prototype

```
void FMoviePlayerSettingsDetails::GenerateArrayElementWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028189)

Комментарий исходника

```
Generate a widget for a movie array element
```

<a id="sym-1028197"></a>

## FMoviePlayerSettingsDetails::HandleFilePathPickerFilePath

Source/Editor/DetailCustomizations/Private/MoviePlayerSettingsDetails.h, строка 31 · prototype

```
FString FMoviePlayerSettingsDetails::HandleFilePathPickerFilePath(TSharedRef<IPropertyHandle> Property) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028192)

Комментарий исходника

```
Callback for getting the selected path in the picker widget.
```

<a id="sym-1028198"></a>

## FMoviePlayerSettingsDetails::HandleFilePathPickerPathPicked

Source/Editor/DetailCustomizations/Private/MoviePlayerSettingsDetails.h, строка 34 · prototype

```
void FMoviePlayerSettingsDetails::HandleFilePathPickerPathPicked(const FString & InOutPath,TSharedRef<IPropertyHandle> Property)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028190)

Комментарий исходника

```
Delegate handler for when a new movie path is picked
```

<a id="sym-1028199"></a>

## FMovieSceneBindingOverrideDataCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MovieSceneBindingOverrideDataCustomization.cpp, строка 18 · function

```
void FMovieSceneBindingOverrideDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 18–35

```
20 Записывает в StructProperty значение PropertyHandle
22 Записывает в ObjectProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMovieSceneBindingOverrideData, Object))
24 Вызывает check(ObjectProperty.IsValid())
26 Операция — HeaderRow .NameContent() [ StructProperty->CreatePropertyNameWidget() ] .ValueContent() [ StructProperty->CreatePropertyValueWidget(false) ]
```

<a id="sym-1028200"></a>

## FMovieSceneBindingOverrideDataCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MovieSceneBindingOverrideDataCustomization.cpp, строка 37 · function

```
void FMovieSceneBindingOverrideDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 37–59

```
39 Объявляет — IMovieSceneBindingOwnerInterface* Interface = GetInterface();
40 Если (!Interface)
42   Завершает вызов без значения
45 Вызывает ChildBuilder.AddProperty(StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMovieSceneBindingOverrideData, ObjectBindingId)).ToSharedRef())
47 Записывает в ObjectPickerProxy значение Interface->GetObjectPickerProxy(ObjectProperty)
48 Если (ObjectPickerProxy.IsValid())
51   Перебор — for (TSharedPtr<IPropertyHandle> ChildHandle : StructProperty->AddChildStructure(ObjectPickerProxy.ToSharedRef()))
53     Вызывает ChildHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FMovieSceneBindingOverrideDataCustomization::OnGetObjectFromProxy))
54     Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef())
58 Вызывает ChildBuilder.AddProperty(StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMovieSceneBindingOverrideData, bOverridesDefault)).ToSharedRef())
```

<a id="sym-1028201"></a>

## FMovieSceneBindingOverrideDataCustomization::GetInterface

Source/Editor/DetailCustomizations/Private/MovieSceneBindingOverrideDataCustomization.cpp, строка 61 · function

```
IMovieSceneBindingOwnerInterface * FMovieSceneBindingOverrideDataCustomization::GetInterface() const
```

AST · строки 61–67

```
63 Объявляет — TArray<UObject*> OuterObjects;
64 Вызывает StructProperty->GetOuterObjects(OuterObjects)
66 Возвращает OuterObjects.Num() == 1 ? IMovieSceneBindingOwnerInterface::FindFromObject(OuterObjects[0]) : nullptr
```

<a id="sym-1028202"></a>

## FMovieSceneBindingOverrideDataCustomization::GetSequence

Source/Editor/DetailCustomizations/Private/MovieSceneBindingOverrideDataCustomization.cpp, строка 69 · function

```
UMovieSceneSequence * FMovieSceneBindingOverrideDataCustomization::GetSequence() const
```

AST · строки 69–73

```
71 Объявляет — IMovieSceneBindingOwnerInterface* OwnerInterface = GetInterface();
72 Возвращает OwnerInterface ? OwnerInterface->RetrieveOwnedSequence() : nullptr
```

<a id="sym-1028203"></a>

## FMovieSceneBindingOverrideDataCustomization::OnGetObjectFromProxy

Source/Editor/DetailCustomizations/Private/MovieSceneBindingOverrideDataCustomization.cpp, строка 75 · function

```
void FMovieSceneBindingOverrideDataCustomization::OnGetObjectFromProxy()
```

AST · строки 75–82

```
77 Объявляет — IMovieSceneBindingOwnerInterface* Interface = GetInterface();
78 Если (Interface)
80   Вызывает Interface->UpdateObjectFromProxy(*ObjectPickerProxy, *ObjectProperty)
```

<a id="sym-1028204"></a>

## FMovieSceneBindingOverrideDataCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MovieSceneBindingOverrideDataCustomization.h, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneBindingOverrideDataCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMovieSceneBindingOverrideDataCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает MakeShareable(new FMovieSceneBindingOverrideDataCustomization)
```

<a id="sym-1028205"></a>

## FMovieSceneBindingOverrideDataCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MovieSceneBindingOverrideDataCustomization.h, строка 20 · prototype

```
void FMovieSceneBindingOverrideDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028199)

<a id="sym-1028206"></a>

## FMovieSceneBindingOverrideDataCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MovieSceneBindingOverrideDataCustomization.h, строка 21 · prototype

```
void FMovieSceneBindingOverrideDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028200)

<a id="sym-1028207"></a>

## FMovieSceneBindingOverrideDataCustomization::OnGetObjectFromProxy

Source/Editor/DetailCustomizations/Private/MovieSceneBindingOverrideDataCustomization.h, строка 25 · prototype

```
void FMovieSceneBindingOverrideDataCustomization::OnGetObjectFromProxy()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028203)

<a id="sym-1028208"></a>

## FMovieSceneBindingOverrideDataCustomization::GetInterface

Source/Editor/DetailCustomizations/Private/MovieSceneBindingOverrideDataCustomization.h, строка 27 · prototype

```
IMovieSceneBindingOwnerInterface * FMovieSceneBindingOverrideDataCustomization::GetInterface() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028201)

<a id="sym-1028209"></a>

## FMovieSceneBindingOverrideDataCustomization::GetSequence

Source/Editor/DetailCustomizations/Private/MovieSceneBindingOverrideDataCustomization.h, строка 28 · prototype

```
UMovieSceneSequence * FMovieSceneBindingOverrideDataCustomization::GetSequence() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028202)

<a id="sym-1028210"></a>

## FMovieSceneCaptureCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FMovieSceneCaptureCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMovieSceneCaptureCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FMovieSceneCaptureCustomization)
```

<a id="sym-1028211"></a>

## FMovieSceneCaptureCustomization::FMovieSceneCaptureCustomization

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.cpp, строка 21 · function

```
FMovieSceneCaptureCustomization::FMovieSceneCaptureCustomization()
```

AST · строки 21–25

```
23 Записывает в ObjectsReplacedHandle значение FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FMovieSceneCaptureCustomization::OnObjectsReplaced)
24 Записывает в PropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FMovieSceneCaptureCustomization::OnObjectPostEditChange)
```

<a id="sym-1028212"></a>

## FMovieSceneCaptureCustomization::~FMovieSceneCaptureCustomization

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.cpp, строка 27 · function

```
FMovieSceneCaptureCustomization::~FMovieSceneCaptureCustomization()
```

AST · строки 27–31

```
29 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(PropertyChangedHandle)
30 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.Remove(ObjectsReplacedHandle)
```

<a id="sym-1028213"></a>

## FMovieSceneCaptureCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.cpp, строка 33 · function

```
void FMovieSceneCaptureCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 33–37

```
35 Записывает в PropertyUtilities значение DetailBuilder.GetPropertyUtilities()
36 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
```

<a id="sym-1028214"></a>

## FMovieSceneCaptureCustomization::OnObjectsReplaced

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.cpp, строка 39 · function

```
void FMovieSceneCaptureCustomization::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 39–52

```
41 Объявляет — static bool bQueuedRefresh = false;
43 Если (bQueuedRefresh)
45   Завершает вызов без значения
47 Записывает в bQueuedRefresh значение true
51 Вызывает PropertyUtilities->EnqueueDeferredAction(FSimpleDelegate::CreateLambda([LocalPropertyUtilities = PropertyUtilities] { bQueuedRefresh = false; LocalPropertyUtilities->ForceRefresh(); }))
```

<a id="sym-1028215"></a>

## FMovieSceneCaptureCustomization::OnObjectsReplaced::__anonc8baccff0102

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.cpp, строка 51 · function

```
FMovieSceneCaptureCustomization::OnObjectsReplaced::__anonc8baccff0102
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [LocalPropertyUtilities = PropertyUtilities]
51 Записывает в bQueuedRefresh значение false
51 Вызывает LocalPropertyUtilities->ForceRefresh()
```

<a id="sym-1028216"></a>

## FMovieSceneCaptureCustomization::OnObjectPostEditChange

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.cpp, строка 54 · function

```
void FMovieSceneCaptureCustomization::OnObjectPostEditChange(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 54–72

```
56 Если (ObjectsBeingCustomized.Contains(Object))
58   Объявляет — static FName ImageCaptureProtocolTypeName = GET_MEMBER_NAME_CHECKED(UMovieSceneCapture, ImageCaptureProtocolType);
59   Объявляет — static FName ImageCaptureProtocolName = GET_MEMBER_NAME_CHECKED(UMovieSceneCapture, ImageCaptureProtocol);
60   Объявляет — static FName AudioCaptureProtocolTypeName = GET_MEMBER_NAME_CHECKED(UMovieSceneCapture, AudioCaptureProtocolType);
61   Объявляет — static FName AudioCaptureProtocolName = GET_MEMBER_NAME_CHECKED(UMovieSceneCapture, AudioCaptureProtocol);
63   Объявляет — FName PropertyName = PropertyChangedEvent.GetPropertyName();
64   Если (PropertyName == ImageCaptureProtocolTypeName || ( PropertyName == ImageCaptureProtocolName && PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet ) || PropertyName == AudioCaptureProtocolTypeName || ( PropertyName == AudioCaptureProtocolName && PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet ))
69     Вызывает PropertyUtilities->EnqueueDeferredAction(FSimpleDelegate::CreateLambda([LocalPropertyUtilities = PropertyUtilities]{ LocalPropertyUtilities->ForceRefresh(); }))
```

<a id="sym-1028217"></a>

## FMovieSceneCaptureCustomization::OnObjectPostEditChange::__anonc8baccff0202

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.cpp, строка 69 · function

```
FMovieSceneCaptureCustomization::OnObjectPostEditChange::__anonc8baccff0202
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — [LocalPropertyUtilities = PropertyUtilities]
69 Вызывает LocalPropertyUtilities->ForceRefresh()
```

<a id="sym-1028218"></a>

## FMovieSceneCaptureCustomization::FMovieSceneCaptureCustomization

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.h, строка 20 · prototype

```
FMovieSceneCaptureCustomization::FMovieSceneCaptureCustomization()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028211)

<a id="sym-1028219"></a>

## FMovieSceneCaptureCustomization::~FMovieSceneCaptureCustomization

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.h, строка 21 · prototype

```
FMovieSceneCaptureCustomization::~FMovieSceneCaptureCustomization()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028212)

<a id="sym-1028220"></a>

## FMovieSceneCaptureCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> FMovieSceneCaptureCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028210)

<a id="sym-1028221"></a>

## FMovieSceneCaptureCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.h, строка 24 · prototype

```
void FMovieSceneCaptureCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028213)

<a id="sym-1028222"></a>

## FMovieSceneCaptureCustomization::OnObjectPostEditChange

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.h, строка 28 · prototype

```
void FMovieSceneCaptureCustomization::OnObjectPostEditChange(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028216)

<a id="sym-1028223"></a>

## FMovieSceneCaptureCustomization::OnObjectsReplaced

Source/Editor/DetailCustomizations/Private/MovieSceneCaptureCustomization.h, строка 29 · prototype

```
void FMovieSceneCaptureCustomization::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028214)

<a id="sym-1028224"></a>

## FMovieSceneSectionEvalOptionsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MovieSceneEvalOptionsCustomization.cpp, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneSectionEvalOptionsCustomization::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FMovieSceneSectionEvalOptionsCustomization>()
```

<a id="sym-1028225"></a>

## FMovieSceneSectionEvalOptionsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MovieSceneEvalOptionsCustomization.cpp, строка 17 · function

```
void FMovieSceneSectionEvalOptionsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1028226"></a>

## FMovieSceneSectionEvalOptionsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MovieSceneEvalOptionsCustomization.cpp, строка 21 · function

```
void FMovieSceneSectionEvalOptionsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 21–37

```
23 Объявляет — TArray<void*> RawData;
24 Вызывает PropertyHandle->AccessRawData(RawData)
26 Объявляет — bool bCanEditCompletionMode = !RawData.ContainsByPredicate( [](void* Ptr){ return !static_cast<FMovieSceneSectionEvalOptions*>(Ptr)->bCanEditCompletionMode; } );
32 Объявляет — TSharedPtr<IPropertyHandle> CompletionModeHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMovieSceneSectionEvalOptions, CompletionMode));
33 Если (bCanEditCompletionMode && CompletionModeHandle.IsValid())
35   Вызывает ChildBuilder.AddProperty(CompletionModeHandle.ToSharedRef())
```

<a id="sym-1028227"></a>

## FMovieSceneSectionEvalOptionsCustomization::CustomizeChildren::__anona4fc6bdf0102

Source/Editor/DetailCustomizations/Private/MovieSceneEvalOptionsCustomization.cpp, строка 27 · function

```
FMovieSceneSectionEvalOptionsCustomization::CustomizeChildren::__anona4fc6bdf0102(void* Ptr)
```

Лямбда AST · строки 27–29

```
27 Захват лямбды — []
28 Возвращает !static_cast<FMovieSceneSectionEvalOptions*>(Ptr)->bCanEditCompletionMode
```

<a id="sym-1028228"></a>

## FMovieSceneSectionEvalOptionsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MovieSceneEvalOptionsCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneSectionEvalOptionsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028224)

<a id="sym-1028229"></a>

## FMovieSceneSectionEvalOptionsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MovieSceneEvalOptionsCustomization.h, строка 17 · prototype

```
void FMovieSceneSectionEvalOptionsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028225)

<a id="sym-1028230"></a>

## FMovieSceneSectionEvalOptionsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MovieSceneEvalOptionsCustomization.h, строка 18 · prototype

```
void FMovieSceneSectionEvalOptionsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028226)

<a id="sym-1028231"></a>

## FMovieSceneEventParametersCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MovieSceneEventParametersCustomization.cpp, строка 40 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneEventParametersCustomization::MakeInstance()
```

AST · строки 40–43

```
42 Возвращает MakeShared<FMovieSceneEventParametersCustomization>()
```

<a id="sym-1028232"></a>

## FMovieSceneEventParametersCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MovieSceneEventParametersCustomization.cpp, строка 45 · function

```
void FMovieSceneEventParametersCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 45–48

```
47 Записывает в PropertyUtilities значение CustomizationUtils.GetPropertyUtilities()
```

<a id="sym-1028233"></a>

## FMovieSceneEventParametersCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MovieSceneEventParametersCustomization.cpp, строка 50 · function

```
void FMovieSceneEventParametersCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 50–106

```
52 Записывает в PropertyHandle значение InPropertyHandle
54 Объявляет — TArray<void*> RawData;
55 Вызывает PropertyHandle->AccessRawData(RawData)
56 Если (RawData.Num() != 1)
58   Завершает вызов без значения
61 Записывает в EditStructData значение MakeShared<FStructOnScope>(nullptr)
62 Вызывает static_cast<FMovieSceneEventParameters*>(RawData[0])->GetInstance(*EditStructData)
64 Операция — ChildBuilder.AddCustomRow(LOCTEXT("ParametersText", "Parameters")) .NameContent() [ SNew(STextBlock) .Font(CustomizationUtils.GetRegularFont()) .Text(LOCTEXT("ParameterStructType", "Parameter Struct")) ] .ValueContent() .VAlign(VAlign_Top) .MaxDesiredWidth(TOptional<float>()) [ SNew(SObjectPropertyEntryBox) .ObjectPath(EditStructData->GetStruct() ? EditStructData->GetStruct()->GetPathName() : FString()) .AllowedClass(UScriptStruct::StaticClass()) .OnObjectChanged(this, &FMovieSceneEventParametersCustomization::OnStructChanged) ]
81 Если (EditStructData->GetStructMemory())
83   Объявляет — FSimpleDelegate OnEditStructChildContentsChangedDelegate = FSimpleDelegate::CreateSP(this, &FMovieSceneEventParametersCustomization::OnEditStructChildContentsChanged);
85   Объявляет — TArray<TSharedPtr<IPropertyHandle>> ExternalHandles = ChildBuilder.AddAllExternalStructureProperties(EditStructData.ToSharedRef());
86   Перебор — for (TSharedPtr<IPropertyHandle> Handle : ExternalHandles)
88     Вызывает Handle->SetOnPropertyValueChanged(OnEditStructChildContentsChangedDelegate)
89     Вызывает Handle->SetOnChildPropertyValueChanged(OnEditStructChildContentsChangedDelegate)
93 Если (TSharedPtr<const SWidget> DetailsView = ChildBuilder.GetParentCategory().GetParentLayout().GetDetailsViewSharedPtr())
95   Вызывает PropertyUtilities->EnqueueDeferredAction(FSimpleDelegate::CreateLambda( [DetailsView] { FWidgetPath WidgetPath; bool bFound = FSlateApplication::Get().FindPathToWidget(DetailsView.ToSharedRef(), WidgetPath); if (bFound) { FSlateApplication::Get().SetAllUserFocus(WidgetPath, EFocusCause::SetDirectly); } }))
```

<a id="sym-1028234"></a>

## FMovieSceneEventParametersCustomization::CustomizeChildren::__anon01a96d010102

Source/Editor/DetailCustomizations/Private/MovieSceneEventParametersCustomization.cpp, строка 97 · function

```
FMovieSceneEventParametersCustomization::CustomizeChildren::__anon01a96d010102
```

Лямбда AST · строки 97–104

```
96 Захват лямбды — [DetailsView]
98 Объявляет — FWidgetPath WidgetPath;
99 Объявляет — bool bFound = FSlateApplication::Get().FindPathToWidget(DetailsView.ToSharedRef(), WidgetPath);
100 Если (bFound)
102   Вызывает FSlateApplication::Get().SetAllUserFocus(WidgetPath, EFocusCause::SetDirectly)
```

<a id="sym-1028235"></a>

## FMovieSceneEventParametersCustomization::OnStructChanged

Source/Editor/DetailCustomizations/Private/MovieSceneEventParametersCustomization.cpp, строка 108 · function

```
void FMovieSceneEventParametersCustomization::OnStructChanged(const FAssetData & AssetData)
```

AST · строки 108–163

```
110 Объявляет — UScriptStruct* NewStruct = nullptr;
112 Если (AssetData.IsValid())
114   Записывает в NewStruct значение Cast<UScriptStruct>(AssetData.GetAsset())
115   Если (!NewStruct)
118     Завершает вызов без значения
123 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetParameterStructText", "Set Parameter Structure"));
125 Объявляет — FEditPropertyChain PropertyChain;
126 Вызывает PropertyChain.AddHead(PropertyHandle->GetProperty())
129 Объявляет — FNotifyHook* Hook = PropertyUtilities->GetNotifyHook();
130 Если (Hook)
132   Вызывает Hook->NotifyPreChange(&PropertyChain)
136 Объявляет — TArray<UObject*> Outers;
137 Вызывает PropertyHandle->GetOuterObjects(Outers)
138 Перебор — for (UObject* Object : Outers)
140   Вызывает Object->Modify()
144 Объявляет — TArray<void*> RawData;
145 Вызывает PropertyHandle->AccessRawData(RawData)
146 Перебор — for (void* Value : RawData)
148   Вызывает static_cast<FMovieSceneEventParameters*>(Value)->Reassign(NewStruct)
151 Объявляет — FPropertyChangedEvent BubbleChangeEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet);
154 Если (Hook)
156   Вызывает Hook->NotifyPostChange(BubbleChangeEvent, &PropertyChain)
160 Вызывает PropertyUtilities->NotifyFinishedChangingProperties(BubbleChangeEvent)
162 Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-1028236"></a>

## FMovieSceneEventParametersCustomization::OnEditStructChildContentsChanged

Source/Editor/DetailCustomizations/Private/MovieSceneEventParametersCustomization.cpp, строка 165 · function

```
void FMovieSceneEventParametersCustomization::OnEditStructChildContentsChanged()
```

AST · строки 165–184

```
168 Объявляет — UScriptStruct* Struct = Cast<UScriptStruct>((UStruct*)EditStructData->GetStruct());
169 Если (!Struct)
171   Завершает вызов без значения
174 Объявляет — TArray<void*> RawData;
175 Вызывает PropertyHandle->AccessRawData(RawData)
177 Перебор — for (void* Value : RawData)
179   Вызывает static_cast<FMovieSceneEventParameters*>(Value)->OverwriteWith(EditStructData->GetStructMemory())
182 Объявляет — FPropertyChangedEvent BubbleChangeEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet);
183 Вызывает PropertyUtilities->NotifyFinishedChangingProperties(BubbleChangeEvent)
```

<a id="sym-1028237"></a>

## FMovieSceneEventParametersCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MovieSceneEventParametersCustomization.h, строка 19 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneEventParametersCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028231)

<a id="sym-1028238"></a>

## FMovieSceneEventParametersCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MovieSceneEventParametersCustomization.h, строка 21 · prototype

```
void FMovieSceneEventParametersCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028232)

<a id="sym-1028239"></a>

## FMovieSceneEventParametersCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MovieSceneEventParametersCustomization.h, строка 22 · prototype

```
void FMovieSceneEventParametersCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028233)

<a id="sym-1028240"></a>

## FMovieSceneEventParametersCustomization::OnStructChanged

Source/Editor/DetailCustomizations/Private/MovieSceneEventParametersCustomization.h, строка 25 · prototype

```
void FMovieSceneEventParametersCustomization::OnStructChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028235)

<a id="sym-1028241"></a>

## FMovieSceneEventParametersCustomization::OnEditStructChildContentsChanged

Source/Editor/DetailCustomizations/Private/MovieSceneEventParametersCustomization.h, строка 26 · prototype

```
void FMovieSceneEventParametersCustomization::OnEditStructChildContentsChanged()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028236)

<a id="sym-1028242"></a>

## FMovieSceneSequenceLoopCountCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.cpp, строка 37 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneSequenceLoopCountCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMovieSceneSequenceLoopCountCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает MakeShareable(new FMovieSceneSequenceLoopCountCustomization)
```

<a id="sym-1028243"></a>

## FMovieSceneSequenceLoopCountCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.cpp, строка 43 · function

```
void FMovieSceneSequenceLoopCountCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 43–142

```
45 Записывает в LoopCountProperty значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMovieSceneSequenceLoopCount, Value))
49 Вызывает LoopModes.Add(MakeShareable( new FLoopMode{ LOCTEXT("DontLoop", "Don't Loop"), 0 } ))
50 Вызывает LoopModes.Add(MakeShareable( new FLoopMode{ LOCTEXT("Indefinitely", "Loop Indefinitely"), -1 }) )
51 Вызывает LoopModes.Add(MakeShareable( new FLoopMode{ LOCTEXT("Exactly", "Loop Exactly..."), 1 }) )
53 Объявляет — int32 CurrentValue = -1;
54 Вызывает LoopCountProperty->GetValue(CurrentValue)
56 Объявляет — TSharedPtr<FLoopMode>* FoundMode = LoopModes.FindByPredicate([&](const TSharedPtr<FLoopMode>& In){ return In->Value == CurrentValue; });
57 Если (FoundMode)
59   Записывает в CurrentMode значение *FoundMode
61 Иначе
63   Записывает в CurrentMode значение LoopModes.Last()
67 Операция — HeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) .MaxDesiredWidth(200) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SComboBox<TSharedPtr<FLoopMode>>) .OptionsSource(&LoopModes) .OnSelectionChanged_Lambda([&](TSharedPtr<FLoopMode> Mode, ESelectInfo::Type){ CurrentMode = Mode; UpdateProperty(); }) .OnGenerateWidget_Lambda([&](TSharedPtr<FLoopMode> InMode){ return SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(InMode->DisplayName); }) .InitiallySelectedItem(CurrentMode) [ SAssignNew(CurrentText, STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(CurrentMode->DisplayName) ] ] + SHorizontalBox::Slot() .Padding(FMargin(4.f,0)) .VAlign(VAlign_Center) [ SAssignNew(LoopEntry, SHorizontalBox) .Visibility(CurrentMode == LoopModes.Last() ? EVisibility::Visible : EVisibility::Collapsed) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 4.f, 0)) [ LoopCountProperty->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Raw(this, &FMovieSceneSequenceLoopCountCustomization::GetCustomSuffix) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .OnClicked(this, &FMovieSceneSequenceLoopCountCustomization::OnLoopResetClicked) .Visibility(this, &FMovieSceneSequenceLoopCountCustomization::GetLoopResetVisibility) .ContentPadding(FMargin(5.f, 0.f)) .ToolTipText(LOCTEXT("ResetToDefaultToolTip", "Reset to Default")) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .Content() [ SNew(SImage) .Image( FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault") ) ] ] ]
```

<a id="sym-1028244"></a>

## FMovieSceneSequenceLoopCountCustomization::CustomizeHeader::__anon7b573d470102

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.cpp, строка 56 · function

```
FMovieSceneSequenceLoopCountCustomization::CustomizeHeader::__anon7b573d470102(const TSharedPtr<FLoopMode>& In)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [&]
56 Возвращает In->Value == CurrentValue
```

<a id="sym-1028245"></a>

## FMovieSceneSequenceLoopCountCustomization::CustomizeHeader::__anon7b573d470202

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.cpp, строка 84 · function

```
FMovieSceneSequenceLoopCountCustomization::CustomizeHeader::__anon7b573d470202(TSharedPtr<FLoopMode> Mode, ESelectInfo::Type)
```

Лямбда AST · строки 84–87

```
84 Захват лямбды — [&]
85 Записывает в CurrentMode значение Mode
86 Вызывает UpdateProperty()
```

<a id="sym-1028246"></a>

## FMovieSceneSequenceLoopCountCustomization::CustomizeHeader::__anon7b573d470302

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.cpp, строка 88 · function

```
FMovieSceneSequenceLoopCountCustomization::CustomizeHeader::__anon7b573d470302(TSharedPtr<FLoopMode> InMode)
```

Лямбда AST · строки 88–92

```
88 Захват лямбды — [&]
89 Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(InMode->DisplayName)
```

<a id="sym-1028247"></a>

## FMovieSceneSequenceLoopCountCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.cpp, строка 145 · function

```
void FMovieSceneSequenceLoopCountCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 145–146

```
146 Пустое тело функции.
```

<a id="sym-1028248"></a>

## FMovieSceneSequenceLoopCountCustomization::GetCustomSuffix

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.cpp, строка 149 · function

```
FText FMovieSceneSequenceLoopCountCustomization::GetCustomSuffix() const
```

AST · строки 149–155

```
151 Объявляет — int32 NumLoops = 0;
152 Вызывает LoopCountProperty->GetValue(NumLoops)
154 Возвращает FText::Format(LOCTEXT("TimeFormat", "{0}|plural(one=time, other=times)"), NumLoops)
```

<a id="sym-1028249"></a>

## FMovieSceneSequenceLoopCountCustomization::GetLoopResetVisibility

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.cpp, строка 157 · function

```
EVisibility FMovieSceneSequenceLoopCountCustomization::GetLoopResetVisibility() const
```

AST · строки 157–160

```
159 Возвращает CurrentMode == LoopModes[0] ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1028250"></a>

## FMovieSceneSequenceLoopCountCustomization::OnLoopResetClicked

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.cpp, строка 162 · function

```
FReply FMovieSceneSequenceLoopCountCustomization::OnLoopResetClicked()
```

AST · строки 162–169

```
164 Записывает в CurrentMode значение LoopModes[0]
166 Вызывает UpdateProperty()
168 Возвращает FReply::Handled()
```

<a id="sym-1028251"></a>

## FMovieSceneSequenceLoopCountCustomization::UpdateProperty

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.cpp, строка 171 · function

```
void FMovieSceneSequenceLoopCountCustomization::UpdateProperty()
```

AST · строки 171–186

```
173 Если (CurrentMode == LoopModes.Last())
176   Вызывает LoopEntry->SetVisibility(EVisibility::Visible)
178 Иначе
181   Вызывает LoopEntry->SetVisibility(EVisibility::Collapsed)
184 Вызывает LoopCountProperty->SetValue(CurrentMode->Value)
185 Вызывает CurrentText->SetText(CurrentMode->DisplayName)
```

<a id="sym-1028252"></a>

## FMovieSceneSequenceLoopCountCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.h, строка 29 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneSequenceLoopCountCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028242)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-1028253"></a>

## FMovieSceneSequenceLoopCountCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.h, строка 35 · prototype

```
void FMovieSceneSequenceLoopCountCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028243)

<a id="sym-1028254"></a>

## FMovieSceneSequenceLoopCountCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.h, строка 36 · prototype

```
void FMovieSceneSequenceLoopCountCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028247)

<a id="sym-1028255"></a>

## FMovieSceneSequenceLoopCountCustomization::UpdateProperty

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.h, строка 41 · prototype

```
void FMovieSceneSequenceLoopCountCustomization::UpdateProperty()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028251)

Комментарий исходника

```
Respond to a selection change event from the combo box.
```

<a id="sym-1028256"></a>

## FMovieSceneSequenceLoopCountCustomization::GetCustomSuffix

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.h, строка 46 · prototype

```
FText FMovieSceneSequenceLoopCountCustomization::GetCustomSuffix() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028248)

Комментарий исходника

```
Get the suffix to display after the custom entry box.
```

<a id="sym-1028257"></a>

## FMovieSceneSequenceLoopCountCustomization::GetLoopResetVisibility

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.h, строка 49 · prototype

```
EVisibility FMovieSceneSequenceLoopCountCustomization::GetLoopResetVisibility() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028249)

Комментарий исходника

```
Get whether the loop reset button should be visible.
```

<a id="sym-1028258"></a>

## FMovieSceneSequenceLoopCountCustomization::OnLoopResetClicked

Source/Editor/DetailCustomizations/Private/MovieSceneSequenceLoopCountCustomization.h, строка 52 · prototype

```
FReply FMovieSceneSequenceLoopCountCustomization::OnLoopResetClicked()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028250)

Комментарий исходника

```
Called when the "Reset to Default" button for the loop mode has been clicked.
```

<a id="sym-1028259"></a>

## NavAgentSelectorCustoPrivate::GetNavSysCDO

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.cpp, строка 33 · function

```
const UNavigationSystemV1 * NavAgentSelectorCustoPrivate::GetNavSysCDO()
```

AST · строки 33–38

```
35 Возвращает (*GEngine->NavigationSystemClass != nullptr && GEngine->NavigationSystemClass->IsChildOf(UNavigationSystemV1::StaticClass())) ? GetDefault<UNavigationSystemV1>(GEngine->NavigationSystemClass) : GetDefault<UNavigationSystemV1>()
```

<a id="sym-1028260"></a>

## FNavAgentSelectorCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.cpp, строка 43 · function

```
TSharedRef<IPropertyTypeCustomization> FNavAgentSelectorCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FNavAgentSelectorCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает MakeShareable(new FNavAgentSelectorCustomization)
```

<a id="sym-1028261"></a>

## FNavAgentSelectorCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.cpp, строка 48 · function

```
void FNavAgentSelectorCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 48–83

```
50 Записывает в StructHandle значение StructPropertyHandle
51 Вызывает OnAgentStateChanged()
53 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(400.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .OnCheckStateChanged(this, &FNavAgentSelectorCustomization::OnHeaderCheckStateChanged) .IsChecked(this, &FNavAgentSelectorCustomization::IsHeaderChecked) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillContentWidth(/*grow*/0.f, /*shrink*/1.f) .Padding(FMargin(3, 0, 0, 0)) [ SNew(STextBlock) .Text(this, &FNavAgentSelectorCustomization::GetSupportedDesc) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Font(StructCustomizationUtils.GetRegularFont()) ] ]
```

<a id="sym-1028262"></a>

## FNavAgentSelectorCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.cpp, строка 85 · function

```
void FNavAgentSelectorCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 85–129

```
87 Объявляет — uint32 NumChildren = 0;
88 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
90 Объявляет — const UNavigationSystemV1* NavSysCDO = NavAgentSelectorCustoPrivate::GetNavSysCDO();
91 Если (NavSysCDO == nullptr)
93   Завершает вызов без значения
96 Объявляет — const int32 NumAgents = FMath::Min(NavSysCDO->GetSupportedAgents().Num(), FNavAgentSelector::AgentsMaxCount);
98 Цикл — for (uint32 Idx = 0; Idx < NumChildren; Idx++)
100   Объявляет — TSharedPtr<IPropertyHandle> PropHandle = StructPropertyHandle->GetChildHandle(Idx);
101   Если (PropHandle->GetProperty() && PropHandle->GetProperty()->GetName().StartsWith(NavAgentSelectorCustoPrivate::AgentPrefix))
103     Вызывает PropHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FNavAgentSelectorCustomization::OnAgentStateChanged))
105     Объявляет — int32 AgentIdx = -1;
106     Вызывает TTypeFromString<int32>::FromString(AgentIdx, *(PropHandle->GetProperty()->GetName().Mid(NavAgentSelectorCustoPrivate::AgentPrefix.Len()) ))
108     Если (AgentIdx >= 0 && AgentIdx < NumAgents)
110       Объявляет — FText PropName = FText::FromName(NavSysCDO->GetSupportedAgents()[AgentIdx].Name);
111       Операция — StructBuilder.AddCustomRow(PropName) .NameContent() [ SNew(STextBlock) .Text(PropName) .Font(StructCustomizationUtils.GetRegularFont()) ] .ValueContent() [ PropHandle->CreatePropertyValueWidget() ]
124     Переходит к следующей итерации — continue;
127   Вызывает StructBuilder.AddProperty(PropHandle.ToSharedRef())
```

<a id="sym-1028263"></a>

## FNavAgentSelectorCustomization::OnAgentStateChanged

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.cpp, строка 131 · function

```
void FNavAgentSelectorCustomization::OnAgentStateChanged()
```

AST · строки 131–160

```
133 Объявляет — const UNavigationSystemV1* NavSysCDO = NavAgentSelectorCustoPrivate::GetNavSysCDO();
134 Если (NavSysCDO == nullptr)
136   Завершает вызов без значения
138 Объявляет — int32 NumAgents, NumSupported, FirstSupportedIdx;
139 Если (!ComputeSupportedAgentCount(NavSysCDO, NumAgents, NumSupported, FirstSupportedIdx))
141   Завершает вызов без значения
144 Если (NumSupported == NumAgents)
146   Записывает в SupportedDesc значение LOCTEXT("AllAgents", "All")
148 Иначе
148   Если (NumSupported == 0)
150     Записывает в SupportedDesc значение LOCTEXT("NoAgents", "None")
152   Иначе
152     Если (NumSupported == 1)
154       Записывает в SupportedDesc значение FText::FromName(NavSysCDO->GetSupportedAgents()[FirstSupportedIdx].Name)
156     Иначе
158       Записывает в SupportedDesc значение FText::Format(FText::FromString("{0}, ..."), FText::FromName(NavSysCDO->GetSupportedAgents()[FirstSupportedIdx].Name))
```

<a id="sym-1028264"></a>

## FNavAgentSelectorCustomization::GetSupportedDesc

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.cpp, строка 162 · function

```
FText FNavAgentSelectorCustomization::GetSupportedDesc() const
```

AST · строки 162–165

```
164 Возвращает SupportedDesc
```

<a id="sym-1028265"></a>

## FNavAgentSelectorCustomization::OnHeaderCheckStateChanged

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.cpp, строка 167 · function

```
void FNavAgentSelectorCustomization::OnHeaderCheckStateChanged(ECheckBoxState InNewState)
```

AST · строки 167–202

```
169 Объявляет — bool bNewValue = false;
170 Выбор ветви — switch (InNewState)
172   Ветка ECheckBoxState::Checked
173     Записывает в bNewValue значение true
174     Выходит из ближайшего цикла или switch — break;
175   Ветка ECheckBoxState::Unchecked
176     Записывает в bNewValue значение false
177     Выходит из ближайшего цикла или switch — break;
178   Ветка ECheckBoxState::Undetermined
179   Ветка default
180     Завершает вызов без значения
183 Объявляет — const UNavigationSystemV1* NavSysCDO = NavAgentSelectorCustoPrivate::GetNavSysCDO();
184 Если (!NavSysCDO)
186   Завершает вызов без значения
189 Объявляет — uint32 NumChildren = 0;
190 Вызывает StructHandle->GetNumChildren(NumChildren)
192 Цикл — for (uint32 Idx = 0; Idx < NumChildren; Idx++)
194   Объявляет — TSharedPtr<IPropertyHandle> PropHandle = StructHandle->GetChildHandle(Idx);
195   Если (PropHandle->GetProperty() && PropHandle->GetProperty()->GetName().StartsWith(NavAgentSelectorCustoPrivate::AgentPrefix))
197     Вызывает PropHandle->SetValue(bNewValue)
201 Вызывает OnAgentStateChanged()
```

<a id="sym-1028266"></a>

## FNavAgentSelectorCustomization::IsHeaderChecked

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.cpp, строка 204 · function

```
ECheckBoxState FNavAgentSelectorCustomization::IsHeaderChecked() const
```

AST · строки 204–225

```
206 Объявляет — const UNavigationSystemV1* NavSysCDO = NavAgentSelectorCustoPrivate::GetNavSysCDO();
207 Объявляет — int32 NumAgents, NumSupported, FirstSupportedIdx;
208 Если (!ComputeSupportedAgentCount(NavSysCDO, NumAgents, NumSupported, FirstSupportedIdx))
210   Возвращает ECheckBoxState::Unchecked
213 Если (NumSupported == NumAgents)
215   Возвращает ECheckBoxState::Checked
217 Иначе
217   Если (NumSupported == 0)
219     Возвращает ECheckBoxState::Unchecked
221   Иначе
223     Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1028267"></a>

## FNavAgentSelectorCustomization::ComputeSupportedAgentCount

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.cpp, строка 227 · function

```
bool FNavAgentSelectorCustomization::ComputeSupportedAgentCount(const UNavigationSystemV1 * NavSysCDO,int32 & OutNumAgents,int32 & OutNumSupported,int32 & OutFirstSupportedIdx) const
```

AST · строки 227–270

```
229 Если (NavSysCDO == nullptr)
231   Возвращает false
234 Объявляет — const int32 NumAgents = FMath::Min(NavSysCDO->GetSupportedAgents().Num(), FNavAgentSelector::AgentsMaxCount);
236 Объявляет — uint32 NumChildren = 0;
237 Вызывает StructHandle->GetNumChildren(NumChildren)
239 Объявляет — int32 NumSupported = 0;
240 Объявляет — int32 FirstSupportedIdx = INDEX_NONE;
242 Цикл — for (uint32 Idx = 0; Idx < NumChildren; Idx++)
244   Объявляет — TSharedPtr<IPropertyHandle> PropHandle = StructHandle->GetChildHandle(Idx);
245   Если (PropHandle->GetProperty() && PropHandle->GetProperty()->GetName().StartsWith(NavAgentSelectorCustoPrivate::AgentPrefix))
247     Объявляет — bool bSupportsAgent = false;
248     Объявляет — FPropertyAccess::Result Result = PropHandle->GetValue(bSupportsAgent);
249     Если (Result == FPropertyAccess::Success && bSupportsAgent)
251       Объявляет — int32 AgentIdx = -1;
252       Вызывает TTypeFromString<int32>::FromString(AgentIdx, *(PropHandle->GetProperty()->GetName().Mid(NavAgentSelectorCustoPrivate::AgentPrefix.Len())))
254       Если (AgentIdx >= 0 && AgentIdx < NumAgents)
256         Операция — NumSupported++
257         Если (FirstSupportedIdx == INDEX_NONE)
259           Записывает в FirstSupportedIdx значение AgentIdx
266 Записывает в OutNumAgents значение NumAgents
267 Записывает в OutNumSupported значение NumSupported
268 Записывает в OutFirstSupportedIdx значение FirstSupportedIdx
269 Возвращает true
```

<a id="sym-1028268"></a>

## FNavAgentSelectorCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.h, строка 19 · prototype

```
void FNavAgentSelectorCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028261)

<a id="sym-1028269"></a>

## FNavAgentSelectorCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.h, строка 20 · prototype

```
void FNavAgentSelectorCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028262)

<a id="sym-1028270"></a>

## FNavAgentSelectorCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.h, строка 27 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNavAgentSelectorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028260)

Комментарий исходника

```
Creates a new instance.

@return A new struct customization for Keys.
```

<a id="sym-1028271"></a>

## FNavAgentSelectorCustomization::OnAgentStateChanged

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.h, строка 30 · prototype

```
void FNavAgentSelectorCustomization::OnAgentStateChanged()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028263)

<a id="sym-1028272"></a>

## FNavAgentSelectorCustomization::GetSupportedDesc

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.h, строка 31 · prototype

```
FText FNavAgentSelectorCustomization::GetSupportedDesc() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028264)

<a id="sym-1028273"></a>

## FNavAgentSelectorCustomization::OnHeaderCheckStateChanged

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.h, строка 32 · prototype

```
void FNavAgentSelectorCustomization::OnHeaderCheckStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028265)

<a id="sym-1028274"></a>

## FNavAgentSelectorCustomization::IsHeaderChecked

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.h, строка 33 · prototype

```
ECheckBoxState FNavAgentSelectorCustomization::IsHeaderChecked() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028266)

<a id="sym-1028275"></a>

## FNavAgentSelectorCustomization::ComputeSupportedAgentCount

Source/Editor/DetailCustomizations/Private/NavAgentSelectorCustomization.h, строка 34 · prototype

```
bool FNavAgentSelectorCustomization::ComputeSupportedAgentCount(const UNavigationSystemV1 * NavSysCDO,int32 & OutNumAgents,int32 & OutNumSupported,int32 & OutFirstSupportedIdx) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028267)

<a id="sym-1028276"></a>

## FNavLinkStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/NavLinkStructCustomization.cpp, строка 19 · function

```
TSharedRef<IPropertyTypeCustomization> FNavLinkStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FNavLinkStructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает MakeShareable(new FNavLinkStructCustomization)
```

<a id="sym-1028277"></a>

## FNavLinkStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/NavLinkStructCustomization.cpp, строка 24 · function

```
void FNavLinkStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 24–45

```
26 Объявляет — TSharedPtr<IPropertyHandle> CommentHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNavigationLinkBase,Description));
27 Объявляет — FString Desc;
29 Если (CommentHandle.IsValid())
31   Вызывает CommentHandle->GetValue(Desc)
34 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(400.0f) [ SNew(STextBlock) .Text(FText::FromString(Desc)) .Font(StructCustomizationUtils.GetRegularFont()) ]
```

<a id="sym-1028278"></a>

## FNavLinkStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/NavLinkStructCustomization.cpp, строка 47 · function

```
void FNavLinkStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 47–57

```
49 Объявляет — uint32 NumChildProps = 0;
50 Вызывает StructPropertyHandle->GetNumChildren(NumChildProps)
52 Цикл — for (uint32 Idx = 0; Idx < NumChildProps; Idx++)
54   Объявляет — TSharedPtr<IPropertyHandle> PropHandle = StructPropertyHandle->GetChildHandle(Idx);
55   Вызывает StructBuilder.AddProperty(PropHandle.ToSharedRef())
```

<a id="sym-1028279"></a>

## FNavLinkStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/NavLinkStructCustomization.h, строка 16 · prototype

```
void FNavLinkStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028277)

<a id="sym-1028280"></a>

## FNavLinkStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/NavLinkStructCustomization.h, строка 17 · prototype

```
void FNavLinkStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028278)

<a id="sym-1028281"></a>

## FNavLinkStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/NavLinkStructCustomization.h, строка 26 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNavLinkStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028276)

Комментарий исходника

```
Creates a new instance.

@return A new struct customization for Keys.
```

<a id="sym-1028282"></a>

## FObjectDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ObjectDetails.cpp, строка 45 · function

```
TSharedRef<IDetailCustomization> FObjectDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FObjectDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает MakeShareable(new FObjectDetails)
```

<a id="sym-1028283"></a>

## FObjectDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ObjectDetails.cpp, строка 50 · function

```
void FObjectDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 50–54

```
52 Вызывает AddExperimentalWarningCategory(DetailBuilder)
53 Вызывает AddCallInEditorMethods(DetailBuilder)
```

<a id="sym-1028284"></a>

## FObjectDetails::AddExperimentalWarningCategory

Source/Editor/DetailCustomizations/Private/ObjectDetails.cpp, строка 56 · function

```
void FObjectDetails::AddExperimentalWarningCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 56–91

```
58 Объявляет — bool bBaseClassIsExperimental = false;
59 Объявляет — bool bBaseClassIsEarlyAccess = false;
60 Объявляет — FString MostDerivedDevelopmentClassName;
61 Вызывает FObjectEditorUtils::GetClassDevelopmentStatus(DetailBuilder.GetBaseClass(), bBaseClassIsExperimental, bBaseClassIsEarlyAccess, MostDerivedDevelopmentClassName)
63 Объявляет — FDetailCustomizationsModule& DetailCustomizationsModule = FModuleManager::Get().GetModuleChecked<FDetailCustomizationsModule>(TEXT("DetailCustomizations"));
64 Если (DetailCustomizationsModule.IsDevelopmentStatusWarningSuppressed(DetailBuilder.GetBaseClass()))
66   Завершает вызов без значения
69 Если (bBaseClassIsExperimental || bBaseClassIsEarlyAccess)
71   Объявляет — const FName CategoryName(TEXT("Warning"));
72   Объявляет — const FText CategoryDisplayName = LOCTEXT("WarningCategoryDisplayName", "Warning");
73   Объявляет — const FText WarningText = bBaseClassIsExperimental ? FText::Format( LOCTEXT("ExperimentalClassWarning", "Uses experimental class: {0}") , FText::FromString(MostDerivedDevelopmentClassName) ) : FText::Format( LOCTEXT("EarlyAccessClassWarning", "Uses beta class {0}"), FText::FromString(MostDerivedDevelopmentClassName) );
75   Объявляет — const FText SearchString = WarningText;
77   Объявляет — IDetailCategoryBuilder& WarningCategory = DetailBuilder.EditCategory(CategoryName, CategoryDisplayName, ECategoryPriority::Transform);
79   Объявляет — FDetailWidgetRow& WarningRow = WarningCategory.AddCustomRow(SearchString) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.f, 4.f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(WarningText) ] ];
```

<a id="sym-1028285"></a>

## FObjectDetails::AddCallInEditorMethods

Source/Editor/DetailCustomizations/Private/ObjectDetails.cpp, строка 93 · function

```
void FObjectDetails::AddCallInEditorMethods(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 93–115

```
95 Вызывает DetailBuilder.GetObjectsBeingCustomized(/*out*/ SelectedObjectsList)
96 Вызывает SelectedObjectsList.RemoveAllSwap([](TWeakObjectPtr<UObject> ObjPtr) { UObject* Obj = ObjPtr.Get(); return (Obj == nullptr) || Obj->HasAnyFlags(RF_ArchetypeObject); })
99 Если (SelectedObjectsList.IsEmpty())
101   Завершает вызов без значения
104 Объявляет — TArray<UFunction*> CallInEditorFunctions;
105 Вызывает PropertyCustomizationHelpers::GetCallInEditorFunctionsForClass( DetailBuilder.GetBaseClass(), CallInEditorFunctions)
109 Вызывает PropertyCustomizationHelpers::AddFunctionCallWidgets( DetailBuilder, CallInEditorFunctions, FPropertyFunctionCallDelegates( FPropertyFunctionCallDelegates::FOnGetExecutionContext::CreateSP(this, &FObjectDetails::GetFunctionCallExecutionContext) ))
```

<a id="sym-1028286"></a>

## FObjectDetails::AddCallInEditorMethods::__anonde307fc10102

Source/Editor/DetailCustomizations/Private/ObjectDetails.cpp, строка 96 · function

```
FObjectDetails::AddCallInEditorMethods::__anonde307fc10102(TWeakObjectPtr<UObject> ObjPtr)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — []
96 Объявляет — UObject* Obj = ObjPtr.Get();
96 Возвращает (Obj == nullptr) || Obj->HasAnyFlags(RF_ArchetypeObject)
```

<a id="sym-1028287"></a>

## FObjectDetails::GetFunctionCallExecutionContext

Source/Editor/DetailCustomizations/Private/ObjectDetails.cpp, строка 117 · function

```
TArray<TWeakObjectPtr<UObject>> FObjectDetails::GetFunctionCallExecutionContext(TWeakObjectPtr<UFunction> InWeakFunction) const
```

AST · строки 117–120

```
119 Возвращает SelectedObjectsList
```

<a id="sym-1028288"></a>

## FObjectDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ObjectDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FObjectDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028282)

Комментарий исходника

```
Creates an instance of FObjectDetails
```

<a id="sym-1028289"></a>

## FObjectDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ObjectDetails.h, строка 23 · prototype

```
void FObjectDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028283)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028290"></a>

## FObjectDetails::AddExperimentalWarningCategory

Source/Editor/DetailCustomizations/Private/ObjectDetails.h, строка 28 · prototype

```
void FObjectDetails::AddExperimentalWarningCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028284)

Комментарий исходника

```
Adds a warning banner if the class is marked as Experimental or EarlyAccessPreview
```

<a id="sym-1028291"></a>

## FObjectDetails::AddCallInEditorMethods

Source/Editor/DetailCustomizations/Private/ObjectDetails.h, строка 31 · prototype

```
void FObjectDetails::AddCallInEditorMethods(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028285)

Комментарий исходника

```
Creates a button strip in each category that contains reflected functions marked as CallInEditor
```

<a id="sym-1028292"></a>

## FObjectDetails::GetFunctionCallExecutionContext

Source/Editor/DetailCustomizations/Private/ObjectDetails.h, строка 33 · prototype

```
TArray<TWeakObjectPtr<UObject>> FObjectDetails::GetFunctionCallExecutionContext(TWeakObjectPtr<UFunction> InWeakFunction) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028287)

<a id="sym-1028293"></a>

## TOverrideResetToDefaultWithStaticUStruct::IsResetToDefaultVisible

Source/Editor/DetailCustomizations/Private/OverrideResetToDefault.h, строка 25 · prototype

```
bool TOverrideResetToDefaultWithStaticUStruct::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028298)

Комментарий исходника

```
Called by the UI to show/hide the reset widgets
```

<a id="sym-1028294"></a>

## TOverrideResetToDefaultWithStaticUStruct::OnResetToDefault

Source/Editor/DetailCustomizations/Private/OverrideResetToDefault.h, строка 28 · prototype

```
void TOverrideResetToDefaultWithStaticUStruct::OnResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028299)

Комментарий исходника

```
Reset to default triggered in UI
```

<a id="sym-1028295"></a>

## TOverrideResetToDefaultWithStaticUStruct::AddResetToDefaultOverrides

Source/Editor/DetailCustomizations/Private/OverrideResetToDefault.h, строка 32 · prototype

```
void TOverrideResetToDefaultWithStaticUStruct::AddResetToDefaultOverrides(IDetailPropertyRow & InDetailPropertyRow)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028300)

Комментарий исходника

```
Adds callbacks used by the UI to determine if a property can be reset and reset it.
```

<a id="sym-1028296"></a>

## TOverrideResetToDefaultWithStaticUStruct::ResolveDefaultValuePtr

Source/Editor/DetailCustomizations/Private/OverrideResetToDefault.h, строка 39 · prototype

```
const void * TOverrideResetToDefaultWithStaticUStruct::ResolveDefaultValuePtr(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028297)

Комментарий исходника

```
Resolves the correct default value pointer for a property that may be nested within UStructType.
Walks the property handle parent chain to figure out the correct offset from DefaultObject.
```

<a id="sym-1028297"></a>

## TOverrideResetToDefaultWithStaticUStruct::ResolveDefaultValuePtr

Source/Editor/DetailCustomizations/Private/OverrideResetToDefault.h, строка 48 · function

```
const void * TOverrideResetToDefaultWithStaticUStruct::ResolveDefaultValuePtr(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 48–76

```
50 Объявляет — FProperty* Property = InPropertyHandle->GetProperty();
51 Если (!Property)
53   Возвращает nullptr
57 Если (Property->GetOwnerStruct() == UStructType::StaticStruct())
59   Возвращает Property->ContainerPtrToValuePtr<void>(&DefaultObject)
63 Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = InPropertyHandle->GetParentHandle();
64 Если (!ParentHandle.IsValid())
66   Возвращает nullptr
69 Объявляет — const void* ParentDefaultValue = ResolveDefaultValuePtr(ParentHandle);
70 Если (!ParentDefaultValue)
72   Возвращает nullptr
75 Возвращает Property->ContainerPtrToValuePtr<void>(ParentDefaultValue)
```

<a id="sym-1028298"></a>

## TOverrideResetToDefaultWithStaticUStruct::IsResetToDefaultVisible

Source/Editor/DetailCustomizations/Private/OverrideResetToDefault.h, строка 79 · function

```
bool TOverrideResetToDefaultWithStaticUStruct::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 79–96

```
81 Объявляет — FProperty* Property = InPropertyHandle->GetProperty();
82 Объявляет — const void* DefaultValuePtr = nullptr;
83 Объявляет — void* ValuePtr = nullptr;
85 Вызывает check(Property != nullptr)
87 Записывает в DefaultValuePtr значение ResolveDefaultValuePtr(InPropertyHandle)
88 Вызывает InPropertyHandle->GetValueData(ValuePtr)
90 Если ((DefaultValuePtr != nullptr) && (ValuePtr != nullptr))
92   Возвращает !Property->Identical(DefaultValuePtr, ValuePtr)
95 Возвращает false
```

<a id="sym-1028299"></a>

## TOverrideResetToDefaultWithStaticUStruct::OnResetToDefault

Source/Editor/DetailCustomizations/Private/OverrideResetToDefault.h, строка 99 · function

```
void TOverrideResetToDefaultWithStaticUStruct::OnResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 99–114

```
101 Объявляет — FProperty* Property = InPropertyHandle->GetProperty();
102 Объявляет — const void* DefaultValuePtr = nullptr;
103 Объявляет — void* ValuePtr = nullptr;
105 Вызывает check(Property != nullptr)
107 Записывает в DefaultValuePtr значение ResolveDefaultValuePtr(InPropertyHandle)
108 Вызывает InPropertyHandle->GetValueData(ValuePtr)
110 Если ((DefaultValuePtr != nullptr) && (ValuePtr != nullptr))
112   Вызывает Property->CopySingleValue(ValuePtr, DefaultValuePtr)
```

<a id="sym-1028300"></a>

## TOverrideResetToDefaultWithStaticUStruct::AddResetToDefaultOverrides

Source/Editor/DetailCustomizations/Private/OverrideResetToDefault.h, строка 117 · function

```
void TOverrideResetToDefaultWithStaticUStruct::AddResetToDefaultOverrides(IDetailPropertyRow & InDetailPropertyRow)
```

AST · строки 117–122

```
119 Вызывает InDetailPropertyRow.OverrideResetToDefault(FResetToDefaultOverride::Create(FIsResetToDefaultVisible::CreateStatic(&TOverrideResetToDefaultWithStaticUStruct<UStructType>::IsResetToDefaultVisible), FResetToDefaultHandler::CreateStatic(&TOverrideResetToDefaultWithStaticUStruct<UStructType>::OnResetToDefault), true))
```

<a id="sym-1028301"></a>

## DECLARE_LOG_CATEGORY_CLASS

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogParticleModuleDetails,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-1028302"></a>

## GetNotAllowedOnGPUEmitterText

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 27 · function

```
const FText & GetNotAllowedOnGPUEmitterText()
```

Границы Ctags · строки 27–31

```
29 Объявляет — static FText RetText = NSLOCTEXT("ParticleModuleDetails", "NotAllowedOnGPU", "Not allowed on a GPU emitter.");
30 Возвращает RetText
```

<a id="sym-1028303"></a>

## FParticleModuleDetailsBase::GetDistributionsForGPURestriction

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 33 · function

```
TSharedRef<const FPropertyRestriction> FParticleModuleDetailsBase::GetDistributionsForGPURestriction()
```

AST · строки 33–49

```
35 Объявляет — static TSharedPtr<FPropertyRestriction> Restriction;
36 Объявляет — static TArray<FString> RestrictedDistributions;
37 Если ( !Restriction.IsValid() )
39   Записывает в Restriction значение MakeShareable(new FPropertyRestriction(GetNotAllowedOnGPUEmitterText()))
40   Вызывает UParticleModule::GetDistributionsRestrictedOnGPU(RestrictedDistributions)
42   Цикл — for( int32 ValueIdx=0; ValueIdx < RestrictedDistributions.Num() ; ++ValueIdx )
44     Вызывает Restriction->AddDisabledValue(RestrictedDistributions[ValueIdx])
48 Возвращает Restriction.ToSharedRef()
```

<a id="sym-1028304"></a>

## FParticleModuleDetailsBase::RestrictPropertiesOnGPUEmitter

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 53 · function

```
void FParticleModuleDetailsBase::RestrictPropertiesOnGPUEmitter(IDetailLayoutBuilder & DetailBuilder,TArray<FString> & PropertyNames,TRestrictionList & Restrictions)
```

AST · строки 53–82

```
55 Вызывает check(PropertyNames.Num() > 0)
56 Вызывает check(Restrictions.Num() > 0)
58 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
59 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
61 Цикл — for( int32 i = 0 ; i < Objects.Num() ; ++i )
63   Если (Objects[i].IsValid())
65     Объявляет — UParticleModule* Module = Cast<UParticleModule>(Objects[i].Get());
66     Если ( Module && Module->IsUsedInGPUEmitter() )
68       Цикл — for( int32 PropertyIdx = 0; PropertyIdx < PropertyNames.Num() ; ++PropertyIdx )
70         Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(FName(*PropertyNames[PropertyIdx]));
71         Если ( PropertyHandle->IsValidHandle() )
73           Цикл — for( int32 RestrictionIdx = 0; RestrictionIdx < Restrictions.Num() ; ++RestrictionIdx )
75             Вызывает PropertyHandle->AddRestriction(Restrictions[RestrictionIdx])
```

<a id="sym-1028305"></a>

## FParticleModuleRequiredDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 86 · function

```
TSharedRef<IDetailCustomization> FParticleModuleRequiredDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FParticleModuleRequiredDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает MakeShareable( new FParticleModuleRequiredDetails )
```

<a id="sym-1028306"></a>

## FParticleModuleRequiredDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 91 · function

```
void FParticleModuleRequiredDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 91–108

```
93 Объявляет — TArray<FString> PropertiesToRestrict;
94 Вызывает PropertiesToRestrict.Add(TEXT("InterpolationMethod"))
96 Объявляет — static TSharedPtr<FPropertyRestriction> RandomRandomBlendRestriction;
97 Если ( !RandomRandomBlendRestriction.IsValid() )
99   Записывает в RandomRandomBlendRestriction значение MakeShareable( new FPropertyRestriction(GetNotAllowedOnGPUEmitterText()) )
100   Объявляет — const UEnum* const ParticleSubUVInterpMethodEnum = StaticEnum<EParticleSubUVInterpMethod>();
101   Вызывает RandomRandomBlendRestriction->AddDisabledValue(ParticleSubUVInterpMethodEnum->GetNameStringByValue((uint8)EParticleSubUVInterpMethod::PSUVIM_Random))
102   Вызывает RandomRandomBlendRestriction->AddDisabledValue(ParticleSubUVInterpMethodEnum->GetNameStringByValue((uint8)EParticleSubUVInterpMethod::PSUVIM_Random_Blend))
105 Объявляет — TRestrictionList RestrictionList;
106 Вызывает RestrictionList.Add(RandomRandomBlendRestriction.ToSharedRef())
107 Вызывает RestrictPropertiesOnGPUEmitter( DetailBuilder, PropertiesToRestrict, RestrictionList )
```

<a id="sym-1028307"></a>

## FParticleModuleSubUVDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 112 · function

```
TSharedRef<IDetailCustomization> FParticleModuleSubUVDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FParticleModuleSubUVDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает MakeShareable( new FParticleModuleSubUVDetails )
```

<a id="sym-1028308"></a>

## FParticleModuleSubUVDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 117 · function

```
void FParticleModuleSubUVDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 117–125

```
119 Объявляет — TArray<FString> DistributionsToRestrict;
120 Вызывает DistributionsToRestrict.Add(TEXT("SubImageIndex.Distribution"))
122 Объявляет — TRestrictionList RestrictionList;
123 Вызывает RestrictionList.Add( GetDistributionsForGPURestriction() )
124 Вызывает RestrictPropertiesOnGPUEmitter( DetailBuilder, DistributionsToRestrict, RestrictionList )
```

<a id="sym-1028309"></a>

## FParticleModuleAccelerationDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 129 · function

```
TSharedRef<IDetailCustomization> FParticleModuleAccelerationDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FParticleModuleAccelerationDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает MakeShareable( new FParticleModuleAccelerationDetails )
```

<a id="sym-1028310"></a>

## FParticleModuleAccelerationDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 134 · function

```
void FParticleModuleAccelerationDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 134–142

```
136 Объявляет — TArray<FString> DistributionsToRestrict;
137 Вызывает DistributionsToRestrict.Add(TEXT("Acceleration.Distribution"))
139 Объявляет — TRestrictionList RestrictionList;
140 Вызывает RestrictionList.Add( GetDistributionsForGPURestriction() )
141 Вызывает RestrictPropertiesOnGPUEmitter( DetailBuilder, DistributionsToRestrict, RestrictionList )
```

<a id="sym-1028311"></a>

## FParticleModuleAccelerationDragDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 146 · function

```
TSharedRef<IDetailCustomization> FParticleModuleAccelerationDragDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FParticleModuleAccelerationDragDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает MakeShareable( new FParticleModuleAccelerationDragDetails )
```

<a id="sym-1028312"></a>

## FParticleModuleAccelerationDragDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 151 · function

```
void FParticleModuleAccelerationDragDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 151–159

```
153 Объявляет — TArray<FString> DistributionsToRestrict;
154 Вызывает DistributionsToRestrict.Add(TEXT("DragCoefficient"))
156 Объявляет — TRestrictionList RestrictionList;
157 Вызывает RestrictionList.Add( GetDistributionsForGPURestriction() )
158 Вызывает RestrictPropertiesOnGPUEmitter( DetailBuilder, DistributionsToRestrict, RestrictionList )
```

<a id="sym-1028313"></a>

## FParticleModuleAccelerationDragScaleOverLifeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 163 · function

```
TSharedRef<IDetailCustomization> FParticleModuleAccelerationDragScaleOverLifeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FParticleModuleAccelerationDragScaleOverLifeDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает MakeShareable( new FParticleModuleAccelerationDragScaleOverLifeDetails )
```

<a id="sym-1028314"></a>

## FParticleModuleAccelerationDragScaleOverLifeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 168 · function

```
void FParticleModuleAccelerationDragScaleOverLifeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 168–176

```
170 Объявляет — TArray<FString> DistributionsToRestrict;
171 Вызывает DistributionsToRestrict.Add(TEXT("DragScale"))
173 Объявляет — TRestrictionList RestrictionList;
174 Вызывает RestrictionList.Add( GetDistributionsForGPURestriction() )
175 Вызывает RestrictPropertiesOnGPUEmitter( DetailBuilder, DistributionsToRestrict, RestrictionList )
```

<a id="sym-1028315"></a>

## FParticleModuleCollisionGPUDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 180 · function

```
TSharedRef<IDetailCustomization> FParticleModuleCollisionGPUDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FParticleModuleCollisionGPUDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает MakeShareable( new FParticleModuleCollisionGPUDetails )
```

<a id="sym-1028316"></a>

## FParticleModuleCollisionGPUDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 185 · function

```
void FParticleModuleCollisionGPUDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 185–193

```
187 Объявляет — TArray<FString> DistributionsToRestrict;
188 Вызывает DistributionsToRestrict.Add(TEXT("ResilienceScaleOverLife.Distribution"))
190 Объявляет — TRestrictionList RestrictionList;
191 Вызывает RestrictionList.Add( GetDistributionsForGPURestriction() )
192 Вызывает RestrictPropertiesOnGPUEmitter( DetailBuilder, DistributionsToRestrict, RestrictionList )
```

<a id="sym-1028317"></a>

## FParticleModuleOrbitDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 197 · function

```
TSharedRef<IDetailCustomization> FParticleModuleOrbitDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FParticleModuleOrbitDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает MakeShareable( new FParticleModuleOrbitDetails )
```

<a id="sym-1028318"></a>

## FParticleModuleOrbitDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 202 · function

```
void FParticleModuleOrbitDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 202–212

```
204 Объявляет — TArray<FString> DistributionsToRestrict;
205 Вызывает DistributionsToRestrict.Add(TEXT("OffsetAmount.Distribution"))
206 Вызывает DistributionsToRestrict.Add(TEXT("RotationAmount.Distribution"))
207 Вызывает DistributionsToRestrict.Add(TEXT("RotationRateAmount.Distribution"))
209 Объявляет — TRestrictionList RestrictionList;
210 Вызывает RestrictionList.Add( GetDistributionsForGPURestriction() )
211 Вызывает RestrictPropertiesOnGPUEmitter( DetailBuilder, DistributionsToRestrict, RestrictionList )
```

<a id="sym-1028319"></a>

## FParticleModuleSizeMultiplyLifeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 216 · function

```
TSharedRef<IDetailCustomization> FParticleModuleSizeMultiplyLifeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FParticleModuleSizeMultiplyLifeDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает MakeShareable( new FParticleModuleSizeMultiplyLifeDetails )
```

<a id="sym-1028320"></a>

## FParticleModuleSizeMultiplyLifeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 221 · function

```
void FParticleModuleSizeMultiplyLifeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 221–229

```
223 Объявляет — TArray<FString> DistributionsToRestrict;
224 Вызывает DistributionsToRestrict.Add(TEXT("LifeMultiplier.Distribution"))
226 Объявляет — TRestrictionList RestrictionList;
227 Вызывает RestrictionList.Add( GetDistributionsForGPURestriction() )
228 Вызывает RestrictPropertiesOnGPUEmitter( DetailBuilder, DistributionsToRestrict, RestrictionList )
```

<a id="sym-1028321"></a>

## FParticleModuleSizeScaleDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 233 · function

```
TSharedRef<IDetailCustomization> FParticleModuleSizeScaleDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FParticleModuleSizeScaleDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает MakeShareable( new FParticleModuleSizeScaleDetails )
```

<a id="sym-1028322"></a>

## FParticleModuleSizeScaleDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 238 · function

```
void FParticleModuleSizeScaleDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 238–246

```
240 Объявляет — TArray<FString> DistributionsToRestrict;
241 Вызывает DistributionsToRestrict.Add(TEXT("SizeScale.Distribution"))
243 Объявляет — TRestrictionList RestrictionList;
244 Вызывает RestrictionList.Add( GetDistributionsForGPURestriction() )
245 Вызывает RestrictPropertiesOnGPUEmitter( DetailBuilder, DistributionsToRestrict, RestrictionList )
```

<a id="sym-1028323"></a>

## FParticleModuleVectorFieldScaleDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 250 · function

```
TSharedRef<IDetailCustomization> FParticleModuleVectorFieldScaleDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FParticleModuleVectorFieldScaleDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает MakeShareable( new FParticleModuleVectorFieldScaleDetails )
```

<a id="sym-1028324"></a>

## FParticleModuleVectorFieldScaleDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 255 · function

```
void FParticleModuleVectorFieldScaleDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 255–263

```
257 Объявляет — TArray<FString> DistributionsToRestrict;
258 Вызывает DistributionsToRestrict.Add(TEXT("VectorFieldScale"))
260 Объявляет — TRestrictionList RestrictionList;
261 Вызывает RestrictionList.Add( GetDistributionsForGPURestriction() )
262 Вызывает RestrictPropertiesOnGPUEmitter( DetailBuilder, DistributionsToRestrict, RestrictionList )
```

<a id="sym-1028325"></a>

## FParticleModuleVectorFieldScaleOverLifeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 267 · function

```
TSharedRef<IDetailCustomization> FParticleModuleVectorFieldScaleOverLifeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FParticleModuleVectorFieldScaleOverLifeDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает MakeShareable( new FParticleModuleVectorFieldScaleOverLifeDetails )
```

<a id="sym-1028326"></a>

## FParticleModuleVectorFieldScaleOverLifeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.cpp, строка 272 · function

```
void FParticleModuleVectorFieldScaleOverLifeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 272–280

```
274 Объявляет — TArray<FString> DistributionsToRestrict;
275 Вызывает DistributionsToRestrict.Add(TEXT("VectorFieldScaleOverLife"))
277 Объявляет — TRestrictionList RestrictionList;
278 Вызывает RestrictionList.Add( GetDistributionsForGPURestriction() )
279 Вызывает RestrictPropertiesOnGPUEmitter( DetailBuilder, DistributionsToRestrict, RestrictionList )
```

<a id="sym-1028327"></a>

## FParticleModuleDetailsBase::RestrictPropertiesOnGPUEmitter

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 19 · prototype

```
void FParticleModuleDetailsBase::RestrictPropertiesOnGPUEmitter(IDetailLayoutBuilder & DetailBuilder,TArray<FString> & PropertyNames,TRestrictionList & Restrictions)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028304)

<a id="sym-1028328"></a>

## FParticleModuleDetailsBase::GetDistributionsForGPURestriction

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 21 · prototype

```
TSharedRef<const FPropertyRestriction> FParticleModuleDetailsBase::GetDistributionsForGPURestriction()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028303)

<a id="sym-1028329"></a>

## FParticleModuleRequiredDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 28 · prototype

```
TSharedRef<IDetailCustomization> FParticleModuleRequiredDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028305)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028330"></a>

## FParticleModuleRequiredDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 31 · prototype

```
void FParticleModuleRequiredDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028306)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028331"></a>

## FParticleModuleSubUVDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 38 · prototype

```
TSharedRef<IDetailCustomization> FParticleModuleSubUVDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028307)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028332"></a>

## FParticleModuleSubUVDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 41 · prototype

```
void FParticleModuleSubUVDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028308)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028333"></a>

## FParticleModuleAccelerationDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 48 · prototype

```
TSharedRef<IDetailCustomization> FParticleModuleAccelerationDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028309)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028334"></a>

## FParticleModuleAccelerationDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 51 · prototype

```
void FParticleModuleAccelerationDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028310)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028335"></a>

## FParticleModuleAccelerationDragDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 58 · prototype

```
TSharedRef<IDetailCustomization> FParticleModuleAccelerationDragDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028311)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028336"></a>

## FParticleModuleAccelerationDragDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 61 · prototype

```
void FParticleModuleAccelerationDragDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028312)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028337"></a>

## FParticleModuleAccelerationDragScaleOverLifeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 68 · prototype

```
TSharedRef<IDetailCustomization> FParticleModuleAccelerationDragScaleOverLifeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028313)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028338"></a>

## FParticleModuleAccelerationDragScaleOverLifeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 71 · prototype

```
void FParticleModuleAccelerationDragScaleOverLifeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028314)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028339"></a>

## FParticleModuleCollisionGPUDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 78 · prototype

```
TSharedRef<IDetailCustomization> FParticleModuleCollisionGPUDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028315)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028340"></a>

## FParticleModuleCollisionGPUDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 81 · prototype

```
void FParticleModuleCollisionGPUDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028316)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028341"></a>

## FParticleModuleOrbitDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 88 · prototype

```
TSharedRef<IDetailCustomization> FParticleModuleOrbitDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028317)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028342"></a>

## FParticleModuleOrbitDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 91 · prototype

```
void FParticleModuleOrbitDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028318)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028343"></a>

## FParticleModuleSizeMultiplyLifeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 98 · prototype

```
TSharedRef<IDetailCustomization> FParticleModuleSizeMultiplyLifeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028319)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028344"></a>

## FParticleModuleSizeMultiplyLifeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 101 · prototype

```
void FParticleModuleSizeMultiplyLifeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028320)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028345"></a>

## FParticleModuleSizeScaleDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 108 · prototype

```
TSharedRef<IDetailCustomization> FParticleModuleSizeScaleDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028321)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028346"></a>

## FParticleModuleSizeScaleDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 111 · prototype

```
void FParticleModuleSizeScaleDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028322)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028347"></a>

## FParticleModuleVectorFieldScaleDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 118 · prototype

```
TSharedRef<IDetailCustomization> FParticleModuleVectorFieldScaleDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028323)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028348"></a>

## FParticleModuleVectorFieldScaleDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 121 · prototype

```
void FParticleModuleVectorFieldScaleDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028324)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028349"></a>

## FParticleModuleVectorFieldScaleOverLifeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 128 · prototype

```
TSharedRef<IDetailCustomization> FParticleModuleVectorFieldScaleOverLifeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028325)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028350"></a>

## FParticleModuleVectorFieldScaleOverLifeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleModuleDetails.h, строка 131 · prototype

```
void FParticleModuleVectorFieldScaleOverLifeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028326)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028351"></a>

## FParticleSysParamStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 36 · function

```
TSharedRef<IPropertyTypeCustomization> FParticleSysParamStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FParticleSysParamStructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает MakeShareable(new FParticleSysParamStructCustomization)
```

<a id="sym-1028352"></a>

## FParticleSysParamStructCustomization::FParticleSysParamStructCustomization

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 42 · function

```
FParticleSysParamStructCustomization::FParticleSysParamStructCustomization()
```

Выполняет присваивание ParameterType из PSPT_None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в ParameterType значение PSPT_None
```

<a id="sym-1028353"></a>

## FParticleSysParamStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 48 · function

```
void FParticleSysParamStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 48–55

```
50 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-1028354"></a>

## FParticleSysParamStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 58 · function

```
void FParticleSysParamStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 58–135

```
61 Записывает в PropertyHandle значение StructPropertyHandle
64 Объявляет — TSharedPtr<IPropertyHandle> NameHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FParticleSysParam, Name));
65 Вызывает StructBuilder.AddProperty(NameHandle.ToSharedRef())
68 Объявляет — TSharedPtr<IPropertyHandle> ParamTypeHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FParticleSysParam, ParamType));
70 Объявляет — uint8 Type;
71 Объявляет — FPropertyAccess::Result Result = ParamTypeHandle->GetValue(Type);
72 Вызывает check(Result != FPropertyAccess::Fail)
74 Если (Result == FPropertyAccess::Success)
76   Записывает в ParameterType значение Type
78 Иначе
81   Записывает в ParameterType значение INDEX_NONE
84 Объявляет — TArray<bool> RestrictedList;
85 Вызывает ParamTypeHandle->GeneratePossibleValues(ParameterTypeNames, ParameterTypeToolTips, RestrictedList)
87 Операция — StructBuilder.AddCustomRow(LOCTEXT("ParamType", "Param Type")) .NameContent() [ ParamTypeHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&ParameterTypeNames) .OnGenerateWidget(this, &FParticleSysParamStructCustomization::OnGenerateComboWidget) .OnSelectionChanged(this, &FParticleSysParamStructCustomization::OnComboSelectionChanged) .InitiallySelectedItem(ParameterTypeNames[(ParameterType == INDEX_NONE) ? 0 : ParameterType]) [ SNew(STextBlock) .Text(this, &FParticleSysParamStructCustomization::GetParameterTypeName) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) ] ]
108 Объявляет — TSharedPtr<IPropertyHandle> ScalarHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FParticleSysParam, Scalar));
109 Вызывает StructBuilder.AddProperty(ScalarHandle.ToSharedRef()) .Visibility(TAttribute<EVisibility>(this, &FParticleSysParamStructCustomization::GetScalarVisibility))
112 Объявляет — TSharedPtr<IPropertyHandle> ScalarLowHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FParticleSysParam, Scalar_Low));
113 Вызывает StructBuilder.AddProperty(ScalarLowHandle.ToSharedRef()) .Visibility(TAttribute<EVisibility>(this, &FParticleSysParamStructCustomization::GetScalarLowVisibility))
116 Объявляет — TSharedPtr<IPropertyHandle> VectorHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FParticleSysParam, Vector));
117 Вызывает StructBuilder.AddProperty(VectorHandle.ToSharedRef()) .Visibility(TAttribute<EVisibility>(this, &FParticleSysParamStructCustomization::GetVectorVisibility))
120 Объявляет — TSharedPtr<IPropertyHandle> VectorLowHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FParticleSysParam, Vector_Low));
121 Вызывает StructBuilder.AddProperty(VectorLowHandle.ToSharedRef()) .Visibility(TAttribute<EVisibility>(this, &FParticleSysParamStructCustomization::GetVectorLowVisibility))
124 Объявляет — TSharedPtr<IPropertyHandle> ColorHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FParticleSysParam, Color));
125 Вызывает StructBuilder.AddProperty(ColorHandle.ToSharedRef()) .Visibility(TAttribute<EVisibility>(this, &FParticleSysParamStructCustomization::GetColorVisibility))
128 Объявляет — TSharedPtr<IPropertyHandle> ActorHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FParticleSysParam, Actor));
129 Вызывает StructBuilder.AddProperty(ActorHandle.ToSharedRef()) .Visibility(TAttribute<EVisibility>(this, &FParticleSysParamStructCustomization::GetActorVisibility))
132 Объявляет — TSharedPtr<IPropertyHandle> MaterialHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FParticleSysParam, Material));
133 Вызывает StructBuilder.AddProperty(MaterialHandle.ToSharedRef()) .Visibility(TAttribute<EVisibility>(this, &FParticleSysParamStructCustomization::GetMaterialVisibility))
```

<a id="sym-1028355"></a>

## FParticleSysParamStructCustomization::GetScalarVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 138 · function

```
EVisibility FParticleSysParamStructCustomization::GetScalarVisibility() const
```

AST · строки 138–141

```
140 Возвращает (ParameterType == PSPT_Scalar || ParameterType == PSPT_ScalarRand) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1028356"></a>

## FParticleSysParamStructCustomization::GetScalarLowVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 143 · function

```
EVisibility FParticleSysParamStructCustomization::GetScalarLowVisibility() const
```

AST · строки 143–146

```
145 Возвращает (ParameterType == PSPT_ScalarRand) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1028357"></a>

## FParticleSysParamStructCustomization::GetVectorVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 148 · function

```
EVisibility FParticleSysParamStructCustomization::GetVectorVisibility() const
```

AST · строки 148–151

```
150 Возвращает (ParameterType == PSPT_Vector || ParameterType == PSPT_VectorRand || ParameterType == PSPT_VectorUnitRand) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1028358"></a>

## FParticleSysParamStructCustomization::GetVectorLowVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 153 · function

```
EVisibility FParticleSysParamStructCustomization::GetVectorLowVisibility() const
```

AST · строки 153–156

```
155 Возвращает (ParameterType == PSPT_VectorRand || ParameterType == PSPT_VectorUnitRand) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1028359"></a>

## FParticleSysParamStructCustomization::GetColorVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 158 · function

```
EVisibility FParticleSysParamStructCustomization::GetColorVisibility() const
```

AST · строки 158–161

```
160 Возвращает (ParameterType == PSPT_Vector || ParameterType == PSPT_VectorRand || ParameterType == PSPT_Color || ParameterType == PSPT_VectorUnitRand) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1028360"></a>

## FParticleSysParamStructCustomization::GetActorVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 163 · function

```
EVisibility FParticleSysParamStructCustomization::GetActorVisibility() const
```

AST · строки 163–166

```
165 Возвращает (ParameterType == PSPT_Actor) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1028361"></a>

## FParticleSysParamStructCustomization::GetMaterialVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 168 · function

```
EVisibility FParticleSysParamStructCustomization::GetMaterialVisibility() const
```

AST · строки 168–171

```
170 Возвращает (ParameterType == PSPT_Material) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1028362"></a>

## FParticleSysParamStructCustomization::OnGenerateComboWidget

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 174 · function

```
TSharedRef<SWidget> FParticleSysParamStructCustomization::OnGenerateComboWidget(TSharedPtr<FString> InComboString)
```

AST · строки 174–196

```
177 Объявляет — FText ToolTip;
178 Вызывает check(ParameterTypeNames.Num() == ParameterTypeToolTips.Num())
179 Если (ParameterTypeToolTips.Num() > 0)
181   Объявляет — int32 Index = ParameterTypeNames.IndexOfByKey(InComboString);
182   Если (ensure(Index >= 0))
184     Записывает в ToolTip значение ParameterTypeToolTips[Index]
188 Возвращает SNew(SBox) [ SNew(STextBlock) .Text(FText::FromString(*InComboString)) .ToolTipText(ToolTip) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) ]
```

<a id="sym-1028363"></a>

## FParticleSysParamStructCustomization::OnComboSelectionChanged

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 199 · function

```
void FParticleSysParamStructCustomization::OnComboSelectionChanged(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 199–210

```
201 Объявляет — TSharedPtr<IPropertyHandle> ParamTypeHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FParticleSysParam, ParamType));
202 Если (ParamTypeHandle.IsValid())
204   Записывает в ParameterType значение static_cast<EParticleSysParamType>(ParameterTypeNames.IndexOfByKey(InSelectedItem))
205   Если (ensure(ParameterType >= 0))
207     Вызывает ensure(ParamTypeHandle->SetValue(static_cast<uint8>(ParameterType)) == FPropertyAccess::Success)
```

<a id="sym-1028364"></a>

## FParticleSysParamStructCustomization::GetParameterTypeName

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.cpp, строка 213 · function

```
FText FParticleSysParamStructCustomization::GetParameterTypeName() const
```

AST · строки 213–221

```
215 Если (ParameterType == INDEX_NONE)
217   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
220 Возвращает FText::FromString(*ParameterTypeNames[ParameterType])
```

<a id="sym-1028365"></a>

## FParticleSysParamStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 26 · prototype

```
TSharedRef<IPropertyTypeCustomization> FParticleSysParamStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028351)

<a id="sym-1028366"></a>

## FParticleSysParamStructCustomization::FParticleSysParamStructCustomization

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 28 · prototype

```
FParticleSysParamStructCustomization::FParticleSysParamStructCustomization()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028352)

<a id="sym-1028367"></a>

## FParticleSysParamStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 31 · prototype

```
void FParticleSysParamStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028353)

Комментарий исходника

```
IPropertyTypeCustomization instance
```

<a id="sym-1028368"></a>

## FParticleSysParamStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 32 · prototype

```
void FParticleSysParamStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028354)

<a id="sym-1028369"></a>

## FParticleSysParamStructCustomization::OnGenerateComboWidget

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 37 · prototype

```
TSharedRef<SWidget> FParticleSysParamStructCustomization::OnGenerateComboWidget(TSharedPtr<FString> InComboString)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028362)

Комментарий исходника

```
Called by the combo box to generate each row of the widget
```

<a id="sym-1028370"></a>

## FParticleSysParamStructCustomization::OnComboSelectionChanged

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 40 · prototype

```
void FParticleSysParamStructCustomization::OnComboSelectionChanged(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028363)

Комментарий исходника

```
Called when the combo box selection changes, when a new parameter type is selected
```

<a id="sym-1028371"></a>

## FParticleSysParamStructCustomization::GetParameterTypeName

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 43 · prototype

```
FText FParticleSysParamStructCustomization::GetParameterTypeName() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028364)

Комментарий исходника

```
Called to obtain an FText representing the current combo box selection
```

<a id="sym-1028372"></a>

## FParticleSysParamStructCustomization::GetScalarVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 60 · prototype

```
EVisibility FParticleSysParamStructCustomization::GetScalarVisibility() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028355)

Комментарий исходника

```
Delegates called by each property widget to determine their visibility
```

<a id="sym-1028373"></a>

## FParticleSysParamStructCustomization::GetScalarLowVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 61 · prototype

```
EVisibility FParticleSysParamStructCustomization::GetScalarLowVisibility() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028356)

<a id="sym-1028374"></a>

## FParticleSysParamStructCustomization::GetVectorVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 62 · prototype

```
EVisibility FParticleSysParamStructCustomization::GetVectorVisibility() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028357)

<a id="sym-1028375"></a>

## FParticleSysParamStructCustomization::GetVectorLowVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 63 · prototype

```
EVisibility FParticleSysParamStructCustomization::GetVectorLowVisibility() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028358)

<a id="sym-1028376"></a>

## FParticleSysParamStructCustomization::GetColorVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 64 · prototype

```
EVisibility FParticleSysParamStructCustomization::GetColorVisibility() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028359)

<a id="sym-1028377"></a>

## FParticleSysParamStructCustomization::GetActorVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 65 · prototype

```
EVisibility FParticleSysParamStructCustomization::GetActorVisibility() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028360)

<a id="sym-1028378"></a>

## FParticleSysParamStructCustomization::GetMaterialVisibility

Source/Editor/DetailCustomizations/Private/ParticleSysParamStructCustomization.h, строка 66 · prototype

```
EVisibility FParticleSysParamStructCustomization::GetMaterialVisibility() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028361)

<a id="sym-1028379"></a>

## FParticleSystemComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleSystemComponentDetails.cpp, строка 34 · function

```
TSharedRef<IDetailCustomization> FParticleSystemComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FParticleSystemComponentDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает MakeShareable(new FParticleSystemComponentDetails)
```

<a id="sym-1028380"></a>

## FParticleSystemComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleSystemComponentDetails.cpp, строка 39 · function

```
void FParticleSystemComponentDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 39–80

```
41 Записывает в this->DetailLayout значение &InDetailLayout
43 Вызывает InDetailLayout.EditCategory("Particles", FText::GetEmpty(), ECategoryPriority::Important)
45 Объявляет — IDetailCategoryBuilder& CustomCategory = InDetailLayout.EditCategory("EmitterActions", NSLOCTEXT("ParticleSystemComponentDetails", "EmitterActionCategoryName", "Emitter Actions"), ECategoryPriority::Important);
47 Операция — CustomCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() .HAlign(HAlign_Left) [ SNew( SBox ) .MaxDesiredWidth(300.f) [ SNew(SUniformGridPanel) .SlotPadding(2.0f) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .OnClicked(this, &FParticleSystemComponentDetails::OnAutoPopulateClicked) .ToolTipText(NSLOCTEXT("ParticleSystemComponentDetails", "AutoPopulateButtonTooltip", "Copies properties from the source particle system into the instanced parameters of this system")) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(NSLOCTEXT("ParticleSystemComponentDetails", "AutoPopulateButton", "Expose Parameter")) ] ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .OnClicked(this, &FParticleSystemComponentDetails::OnResetEmitter) .ToolTipText(NSLOCTEXT("ParticleSystemComponentDetails", "ResetEmitterButtonTooltip", "Resets the selected particle system.")) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(NSLOCTEXT("ParticleSystemComponentDetails", "ResetEmitterButton", "Reset Emitter")) ] ] ] ]
```

<a id="sym-1028381"></a>

## FParticleSystemComponentDetails::OnAutoPopulateClicked

Source/Editor/DetailCustomizations/Private/ParticleSystemComponentDetails.cpp, строка 82 · function

```
FReply FParticleSystemComponentDetails::OnAutoPopulateClicked()
```

AST · строки 82–102

```
84 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailLayout->GetSelectedObjects();
86 Цикл — for (int32 Idx = 0; Idx < SelectedObjects.Num(); ++Idx)
88   Если (SelectedObjects[Idx].IsValid())
90     Если (UParticleSystemComponent* PSC = Cast<UParticleSystemComponent>(SelectedObjects[Idx].Get()))
92       Вызывает PSC->AutoPopulateInstanceProperties()
94     Иначе
94       Если (AEmitter* Emitter = Cast<AEmitter>(SelectedObjects[Idx].Get()))
96         Вызывает Emitter->AutoPopulateInstanceProperties()
101 Возвращает FReply::Handled()
```

<a id="sym-1028382"></a>

## FParticleSystemComponentDetails::OnResetEmitter

Source/Editor/DetailCustomizations/Private/ParticleSystemComponentDetails.cpp, строка 104 · function

```
FReply FParticleSystemComponentDetails::OnResetEmitter()
```

AST · строки 104–147

```
106 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailLayout->GetSelectedObjects();
108 Цикл — for (int32 Idx = 0; Idx < SelectedObjects.Num(); ++Idx)
110   Если (SelectedObjects[Idx].IsValid())
112     Объявляет — UParticleSystemComponent* PSC = Cast<UParticleSystemComponent>(SelectedObjects[Idx].Get());
113     Если (!PSC)
115       Если (AEmitter* Emitter = Cast<AEmitter>(SelectedObjects[Idx].Get()))
117         Записывает в PSC значение Emitter->GetParticleSystemComponent()
123     Если (PSC && PSC->IsTemplate())
125       Объявляет — TArray<UObject*> Instances;
126       Вызывает PSC->GetArchetypeInstances(Instances)
127       Объявляет — UObject** ElementPtr = Instances.FindByPredicate([](const UObject* Element) { const AActor* Owner = Cast<AActor>(Element->GetOuter()); return Owner != nullptr && FActorEditorUtils::IsAPreviewOrInactiveActor(Owner); });
133       Если (ElementPtr)
135         Записывает в PSC значение Cast<UParticleSystemComponent>(*ElementPtr)
139     Если (PSC)
141       Вызывает PSC->ResetParticles()
142       Вызывает PSC->ActivateSystem()
146 Возвращает FReply::Handled()
```

<a id="sym-1028383"></a>

## FParticleSystemComponentDetails::OnResetEmitter::__anonf12e8dd60102

Source/Editor/DetailCustomizations/Private/ParticleSystemComponentDetails.cpp, строка 128 · function

```
FParticleSystemComponentDetails::OnResetEmitter::__anonf12e8dd60102(const UObject* Element)
```

Лямбда AST · строки 128–131

```
127 Захват лямбды — []
129 Объявляет — const AActor* Owner = Cast<AActor>(Element->GetOuter());
130 Возвращает Owner != nullptr && FActorEditorUtils::IsAPreviewOrInactiveActor(Owner)
```

<a id="sym-1028384"></a>

## FParticleSystemComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ParticleSystemComponentDetails.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FParticleSystemComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028379)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028385"></a>

## FParticleSystemComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ParticleSystemComponentDetails.h, строка 18 · prototype

```
void FParticleSystemComponentDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028380)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028386"></a>

## FParticleSystemComponentDetails::OnAutoPopulateClicked

Source/Editor/DetailCustomizations/Private/ParticleSystemComponentDetails.h, строка 21 · prototype

```
FReply FParticleSystemComponentDetails::OnAutoPopulateClicked()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028381)

Комментарий исходника

```
Handles the Auto-Populate button's on click event
```

<a id="sym-1028387"></a>

## FParticleSystemComponentDetails::OnResetEmitter

Source/Editor/DetailCustomizations/Private/ParticleSystemComponentDetails.h, строка 24 · prototype

```
FReply FParticleSystemComponentDetails::OnResetEmitter()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028382)

Комментарий исходника

```
Handles the Emitter Reset button's on click event
```

<a id="sym-1028388"></a>

## FPerPlatformPropertyCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 45 · function

```
void FPerPlatformPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 45–70

```
47 Записывает в PropertyUtilities значение StructCustomizationUtils.GetPropertyUtilities()
49 Объявляет — TAttribute<TArray<FName>> PlatformOverrideNames = TAttribute<TArray<FName>>::Create(TAttribute<TArray<FName>>::FGetter::CreateSP(this, &FPerPlatformPropertyCustomization<PerPlatformType>::GetPlatformOverrideNames, StructPropertyHandle));
51 Объявляет — FPerPlatformPropertyCustomNodeBuilderArgs Args;
52 Записывает в Args.FilterText значение StructPropertyHandle->GetPropertyDisplayName()
53 Записывает в Args.OnGenerateNameWidget значение FOnGetContent::CreateLambda([StructPropertyHandle]() { return StructPropertyHandle->CreatePropertyNameWidget(); })
57 Записывает в Args.PlatformOverrideNames значение PlatformOverrideNames
58 Записывает в Args.OnAddPlatformOverride значение FOnPlatformOverrideAction::CreateSP(this, &FPerPlatformPropertyCustomization<PerPlatformType>::AddPlatformOverride, StructPropertyHandle)
59 Записывает в Args.OnRemovePlatformOverride значение FOnPlatformOverrideAction::CreateSP(this, &FPerPlatformPropertyCustomization<PerPlatformType>::RemovePlatformOverride, StructPropertyHandle)
60 Записывает в Args.OnGenerateWidgetForPlatformRow значение FOnGenerateWidget::CreateLambda([this, StructPropertyHandle, &StructBuilder](FName PlatformGroupName) { return GetWidget(PlatformGroupName, StructPropertyHandle, StructBuilder); })
64 Записывает в Args.IsEnabled значение TAttribute<bool>::CreateLambda([StructPropertyHandle]() { return StructPropertyHandle->IsEditable(); })
69 Вызывает StructBuilder.AddCustomBuilder(MakeShared<FPerPlatformPropertyCustomNodeBuilder>(MoveTemp(Args)))
```

<a id="sym-1028389"></a>

## FPerPlatformPropertyCustomization::CustomizeChildren::__anon718e836e0102

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 54 · function

```
FPerPlatformPropertyCustomization::CustomizeChildren::__anon718e836e0102()
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [StructPropertyHandle]
55 Возвращает StructPropertyHandle->CreatePropertyNameWidget()
```

<a id="sym-1028390"></a>

## FPerPlatformPropertyCustomization::CustomizeChildren::__anon718e836e0202

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 61 · function

```
FPerPlatformPropertyCustomization::CustomizeChildren::__anon718e836e0202(FName PlatformGroupName)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [this, StructPropertyHandle, &StructBuilder]
62 Возвращает GetWidget(PlatformGroupName, StructPropertyHandle, StructBuilder)
```

<a id="sym-1028391"></a>

## FPerPlatformPropertyCustomization::CustomizeChildren::__anon718e836e0302

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 65 · function

```
FPerPlatformPropertyCustomization::CustomizeChildren::__anon718e836e0302()
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [StructPropertyHandle]
66 Возвращает StructPropertyHandle->IsEditable()
```

<a id="sym-1028392"></a>

## FPerPlatformPropertyCustomization::GetWidget

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 74 · function

```
TSharedRef<SWidget> FPerPlatformPropertyCustomization::GetWidget(FName PlatformGroupName,TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder) const
```

AST · строки 74–141

```
76 Объявляет — TSharedPtr<IPropertyHandle> EditProperty;
78 Если (PlatformGroupName == NAME_None)
80   Записывает в EditProperty значение StructPropertyHandle->GetChildHandle(FName("Default"))
82 Иначе
84   Объявляет — TSharedPtr<IPropertyHandle> MapProperty = StructPropertyHandle->GetChildHandle(FName("PerPlatform"));
85   Если (MapProperty.IsValid())
87     Объявляет — uint32 NumChildren = 0;
88     Вызывает MapProperty->GetNumChildren(NumChildren)
89     Цикл — for (uint32 ChildIdx = 0; ChildIdx < NumChildren; ChildIdx++)
91       Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = MapProperty->GetChildHandle(ChildIdx);
92       Если (ChildProperty.IsValid())
94         Объявляет — TSharedPtr<IPropertyHandle> KeyProperty = ChildProperty->GetKeyHandle();
95         Если (KeyProperty.IsValid())
97           Объявляет — FName KeyName;
98           Если (KeyProperty->GetValue(KeyName) == FPropertyAccess::Success && KeyName == PlatformGroupName)
100             Записывает в EditProperty значение ChildProperty
101             Выходит из ближайшего цикла или switch — break;
111 Если (EditProperty.IsValid())
114   Если (const TMap<FName, FString>* SourceMap = StructPropertyHandle->GetMetaDataProperty()->GetMetaDataMap())
117     Перебор — for (const auto& It : *SourceMap)
119       Вызывает EditProperty->SetInstanceMetaData(*It.Key.ToString(), *It.Value)
124   Если (const TMap<FName, FString>* InstanceSourceMap = StructPropertyHandle->GetInstanceMetaDataMap())
126     Перебор — for (const auto& It : *InstanceSourceMap)
128       Вызывает EditProperty->SetInstanceMetaData(*It.Key.ToString(), *It.Value)
132   Если (EditProperty->GetProperty()->IsA<FStructProperty>())
134     Возвращает StructBuilder.GenerateStructValueWidget(EditProperty->AsShared())
137   Возвращает EditProperty->CreatePropertyValueWidget(false)
140 Возвращает SNullWidget::NullWidget
```

<a id="sym-1028393"></a>

## FPerPlatformPropertyCustomization::AddPlatformOverride

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 145 · function

```
bool FPerPlatformPropertyCustomization::AddPlatformOverride(FName PlatformGroupName,TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 145–186

```
147 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddPlatformOverride", "Add Platform Override"));
149 Объявляет — TSharedPtr<IPropertyHandle> PerPlatformProperty = StructPropertyHandle->GetChildHandle(FName("PerPlatform"));
150 Объявляет — TSharedPtr<IPropertyHandle> DefaultProperty = StructPropertyHandle->GetChildHandle(FName("Default"));
151 Если (PerPlatformProperty.IsValid() && DefaultProperty.IsValid())
153   Объявляет — TSharedPtr<IPropertyHandleMap> MapProperty = PerPlatformProperty->AsMap();
154   Если (MapProperty.IsValid())
156     Вызывает MapProperty->AddItem()
157     Объявляет — uint32 NumChildren = 0;
158     Вызывает PerPlatformProperty->GetNumChildren(NumChildren)
159     Цикл — for (uint32 ChildIdx = 0; ChildIdx < NumChildren; ChildIdx++)
161       Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = PerPlatformProperty->GetChildHandle(ChildIdx);
162       Если (ChildProperty.IsValid())
164         Объявляет — TSharedPtr<IPropertyHandle> KeyProperty = ChildProperty->GetKeyHandle();
165         Если (KeyProperty.IsValid())
167           Объявляет — FName KeyName;
168           Если (KeyProperty->GetValue(KeyName) == FPropertyAccess::Success && KeyName == NAME_None)
171             Вызывает KeyProperty->SetValue(PlatformGroupName)
174             Объявляет — FString PropertyValueString;
175             Вызывает DefaultProperty->GetValueAsFormattedString(PropertyValueString)
176             Вызывает ChildProperty->SetValueFromFormattedString(PropertyValueString)
178             Возвращает true
185 Возвращает false
```

<a id="sym-1028394"></a>

## FPerPlatformPropertyCustomization::RemovePlatformOverride

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 189 · function

```
bool FPerPlatformPropertyCustomization::RemovePlatformOverride(FName PlatformGroupName,TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 189–217

```
191 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemovePlatformOverride", "Remove Platform Override"));
193 Объявляет — TSharedPtr<IPropertyHandle> MapProperty = StructPropertyHandle->GetChildHandle(FName("PerPlatform"));
194 Если (MapProperty.IsValid())
196   Объявляет — TArray<const void*> RawData;
197   Вызывает MapProperty->AccessRawData(RawData)
198   Перебор — for (const void* Data : RawData)
200     Объявляет — TMap<FName, typename PerPlatformType::ValueType>* PerPlatformMap = (TMap<FName, typename PerPlatformType::ValueType>*)(Data);
201     Вызывает check(PerPlatformMap)
202     Объявляет — TArray<FName> KeyArray;
203     Вызывает PerPlatformMap->GenerateKeyArray(KeyArray)
204     Перебор — for (FName PlatformName : KeyArray)
206       Если (PlatformName == PlatformGroupName)
208         Вызывает PerPlatformMap->Remove(PlatformName)
210         Возвращает true
215 Возвращает false
```

<a id="sym-1028395"></a>

## FPerPlatformPropertyCustomization::GetPlatformOverrideNames

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 220 · function

```
TArray<FName> FPerPlatformPropertyCustomization::GetPlatformOverrideNames(TSharedRef<IPropertyHandle> StructPropertyHandle) const
```

AST · строки 220–243

```
222 Объявляет — TArray<FName> PlatformOverrideNames;
224 Объявляет — TSharedPtr<IPropertyHandle> MapProperty = StructPropertyHandle->GetChildHandle(FName("PerPlatform"));
225 Если (MapProperty.IsValid())
227   Объявляет — TArray<const void*> RawData;
228   Вызывает MapProperty->AccessRawData(RawData)
229   Перебор — for (const void* Data : RawData)
231     Объявляет — const TMap<FName, typename PerPlatformType::ValueType>* PerPlatformMap = (const TMap<FName, typename PerPlatformType::ValueType>*)(Data);
232     Вызывает check(PerPlatformMap)
233     Объявляет — TArray<FName> KeyArray;
234     Вызывает PerPlatformMap->GenerateKeyArray(KeyArray)
235     Перебор — for (FName PlatformName : KeyArray)
237       Вызывает PlatformOverrideNames.AddUnique(PlatformName)
242 Возвращает PlatformOverrideNames
```

<a id="sym-1028396"></a>

## FPerPlatformPropertyCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 246 · function

```
TSharedRef<IPropertyTypeCustomization> FPerPlatformPropertyCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPerPlatformPropertyCustomization<PerPlatformType>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает MakeShareable(new FPerPlatformPropertyCustomization<PerPlatformType>)
```

<a id="sym-1028397"></a>

## FPerPlatformPropertyCustomNodeBuilder::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 261 · function

```
void FPerPlatformPropertyCustomNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–264

```
263 Записывает в OnRebuildChildren значение InOnRegenerateChildren
```

<a id="sym-1028398"></a>

## FPerPlatformPropertyCustomNodeBuilder::SetOnToggleExpansion

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 266 · function

```
void FPerPlatformPropertyCustomNodeBuilder::SetOnToggleExpansion(FOnToggleNodeExpansion InOnToggleExpansion)
```

Выполняет присваивание OnToggleExpansion из InOnToggleExpansion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 266–269

```
268 Записывает в OnToggleExpansion значение InOnToggleExpansion
```

<a id="sym-1028399"></a>

## FPerPlatformPropertyCustomNodeBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 271 · function

```
void FPerPlatformPropertyCustomNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & HeaderRow)
```

AST · строки 271–370

```
274 Объявляет — FMenuBuilder AddPlatformMenuBuilder(true, nullptr, nullptr, true);
276 Объявляет — const TArray<const FDataDrivenPlatformInfo*>& SortedPlatforms = FDataDrivenPlatformInfoRegistry::GetSortedPlatformInfos(EPlatformInfoType::TruePlatformsOnly);
281 Объявляет — TArray<FName> BasePlatformNameArray;
283 Объявляет — TMultiMap<FName, FName> GroupToPlatform;
285 Объявляет — TArray<FName> PlatformOverrides = Args.PlatformOverrideNames.Get();
286 Объявляет — TArray<FName> PlatformGroupNameArray;
289 Перебор — for (const FDataDrivenPlatformInfo* DDPI : SortedPlatforms)
292   Если (!PlatformOverrides.Contains(DDPI->IniPlatformName))
294     Вызывает BasePlatformNameArray.AddUnique(DDPI->IniPlatformName)
295     Вызывает GroupToPlatform.AddUnique(DDPI->PlatformGroupName, DDPI->IniPlatformName)
296     Вызывает PlatformGroupNameArray.AddUnique(DDPI->PlatformGroupName)
301 Объявляет — const FName PlatformGroupSection(TEXT("PlatformGroupSection"));
302 Вызывает AddPlatformMenuBuilder.BeginSection(PlatformGroupSection, FText::FromString(TEXT("Platform Groups")))
303 Перебор — for (const FName& GroupName : PlatformGroupNameArray)
305   Если (!PlatformOverrides.Contains(GroupName))
307     Объявляет — const FTextFormat Format = NSLOCTEXT("SPerPlatformPropertiesWidget", "AddOverrideGroupFor", "Add Override for Platforms part of the {0} Platform Group");
308     Вызывает AddPlatformToMenu(GroupName, Format, AddPlatformMenuBuilder)
311 Вызывает AddPlatformMenuBuilder.EndSection()
313 Перебор — for (const FName& GroupName : PlatformGroupNameArray)
316   Вызывает AddPlatformMenuBuilder.BeginSection(GroupName, FText::FromName(GroupName))
318   Объявляет — TArray<FName> PlatformNames;
319   Вызывает GroupToPlatform.MultiFind(GroupName, PlatformNames)
321   Вызывает Algo::Reverse(PlatformNames)
323   Объявляет — const FTextFormat Format = NSLOCTEXT("SPerPlatformPropertiesWidget", "AddOverrideFor", "Add Override specifically for {0}");
324   Перебор — for (const FName& PlatformName : PlatformNames)
326     Вызывает AddPlatformToMenu(PlatformName, Format, AddPlatformMenuBuilder)
329   Вызывает AddPlatformMenuBuilder.EndSection()
332 Операция — HeaderRow .FilterString(Args.FilterText) .IsEnabled(Args.IsEnabled) .NameContent() [ Args.OnGenerateNameWidget.Execute() ] .ValueContent() .MinDesiredWidth(125+28.0f) [ SNew(SHorizontalBox) .ToolTipText(NSLOCTEXT("SPerPlatformPropertiesWidget", "DefaultPlatformDesc", "This property can have per-platform or platform group overrides.\nThis is the default value used when no override has been set for a platform or platform group.")) +SHorizontalBox::Slot() [ SNew(SPerPlatformPropertiesRow, NAME_None) .OnGenerateWidget(Args.OnGenerateWidgetForPlatformRow) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .HasDownArrow(false) .ToolTipText(NSLOCTEXT("SPerPlatformPropertiesWidget", "AddOverrideToolTip", "Add an override for a specific platform or platform group")) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] .MenuContent() [ AddPlatformMenuBuilder.MakeWidget() ] ] ]
```

<a id="sym-1028400"></a>

## FPerPlatformPropertyCustomNodeBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 372 · function

```
void FPerPlatformPropertyCustomNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 372–395

```
374 Объявляет — TArray<FName> PlatformOverrides = Args.PlatformOverrideNames.Get();
375 Перебор — for (FName PlatformName : PlatformOverrides)
377   Объявляет — FText PlatformDisplayName = FText::AsCultureInvariant(PlatformName.ToString());
378   Объявляет — FDetailWidgetRow& Row = ChildrenBuilder.AddCustomRow(PlatformDisplayName);
379   Вызывает Row.IsEnabled(Args.IsEnabled)
381   Операция — Row.NameContent() [ SNew(STextBlock) .Text(PlatformDisplayName) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
388   Операция — Row.ValueContent() [ SNew(SPerPlatformPropertiesRow, PlatformName) .OnGenerateWidget(Args.OnGenerateWidgetForPlatformRow) .OnRemovePlatform(this, &FPerPlatformPropertyCustomNodeBuilder::OnRemovePlatformOverride) ]
```

<a id="sym-1028401"></a>

## FPerPlatformPropertyCustomNodeBuilder::GetName

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 397 · function

```
FName FPerPlatformPropertyCustomNodeBuilder::GetName() const
```

AST · строки 397–400

```
399 Возвращает Args.Name
```

<a id="sym-1028402"></a>

## FPerPlatformPropertyCustomNodeBuilder::OnAddPlatformOverride

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 402 · function

```
void FPerPlatformPropertyCustomNodeBuilder::OnAddPlatformOverride(const FName PlatformName)
```

AST · строки 402–409

```
404 Если (Args.OnAddPlatformOverride.IsBound() && Args.OnAddPlatformOverride.Execute(PlatformName))
406   Вызывает OnRebuildChildren.ExecuteIfBound()
407   Вызывает OnToggleExpansion.ExecuteIfBound(true)
```

<a id="sym-1028403"></a>

## FPerPlatformPropertyCustomNodeBuilder::OnRemovePlatformOverride

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 411 · function

```
bool FPerPlatformPropertyCustomNodeBuilder::OnRemovePlatformOverride(const FName PlatformName)
```

AST · строки 411–419

```
413 Если (Args.OnRemovePlatformOverride.IsBound() && Args.OnRemovePlatformOverride.Execute(PlatformName))
415   Вызывает OnRebuildChildren.ExecuteIfBound()
418 Возвращает true
```

<a id="sym-1028404"></a>

## FPerPlatformPropertyCustomNodeBuilder::AddPlatformToMenu

Source/Editor/DetailCustomizations/Private/PerPlatformPropertyCustomization.cpp, строка 420 · function

```
void FPerPlatformPropertyCustomNodeBuilder::AddPlatformToMenu(const FName PlatformName,const FTextFormat Format,FMenuBuilder & AddPlatformMenuBuilder)
```

AST · строки 420–430

```
422 Объявляет — const FText MenuText = FText::Format(FText::FromString(TEXT("{0}")), FText::AsCultureInvariant(PlatformName.ToString()));
423 Объявляет — const FText MenuTooltipText = FText::Format(Format, FText::AsCultureInvariant(PlatformName.ToString()));
424 Вызывает AddPlatformMenuBuilder.AddMenuEntry( MenuText, MenuTooltipText, FSlateIcon(FAppStyle::GetAppStyleSetName(), "PerPlatformWidget.AddPlatform"), FUIAction(FExecuteAction::CreateSP(this, &FPerPlatformPropertyCustomNodeBuilder::OnAddPlatformOverride, PlatformName)) )
```

<a id="sym-1028405"></a>

## FPerQualityLevelPropertyCustomization::GetWidget

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.cpp, строка 33 · function

```
TSharedRef<SWidget> FPerQualityLevelPropertyCustomization::GetWidget(FName InQualityLevelName,TSharedRef<IPropertyHandle> StructPropertyHandle) const
```

AST · строки 33–98

```
35 Объявляет — TSharedPtr<IPropertyHandle> EditProperty;
37 Если (InQualityLevelName == NAME_None)
39   Записывает в EditProperty значение StructPropertyHandle->GetChildHandle(FName("Default"))
41 Иначе
43   Объявляет — TSharedPtr<IPropertyHandle> MapProperty = StructPropertyHandle->GetChildHandle(FName("PerQuality"));
44   Если (MapProperty.IsValid())
46     Объявляет — uint32 NumChildren = 0;
47     Вызывает MapProperty->GetNumChildren(NumChildren)
48     Цикл — for (uint32 ChildIdx = 0; ChildIdx < NumChildren; ChildIdx++)
50       Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = MapProperty->GetChildHandle(ChildIdx);
51       Если (ChildProperty.IsValid())
53         Объявляет — TSharedPtr<IPropertyHandle> KeyProperty = ChildProperty->GetKeyHandle();
54         Если (KeyProperty.IsValid())
56           Объявляет — int32 InQualityLevelNameToInt = INDEX_NONE;
57           Если (KeyProperty->GetValue(InQualityLevelNameToInt) == FPropertyAccess::Success && InQualityLevelNameToInt == QualityLevelProperty::FNameToQualityLevel(InQualityLevelName))
59             Записывает в EditProperty значение ChildProperty
60             Выходит из ближайшего цикла или switch — break;
72 Объявляет — const TMap<FName, FString>* SourceMap = StructPropertyHandle->GetMetaDataProperty()->GetMetaDataMap();
74 Перебор — for (const auto& It : *SourceMap)
76   Вызывает EditProperty->SetInstanceMetaData(*It.Key.ToString(), *It.Value)
80 Объявляет — const TMap<FName, FString>* InstanceSourceMap = StructPropertyHandle->GetInstanceMetaDataMap();
81 Перебор — for (const auto& It : *InstanceSourceMap)
83   Вызывает EditProperty->SetInstanceMetaData(*It.Key.ToString(), *It.Value)
87 Если (EditProperty.IsValid())
89   Возвращает EditProperty->CreatePropertyValueWidget(false)
91 Иначе
93   Возвращает SNew(STextBlock) .Text(NSLOCTEXT("FPerQualityLevelPropertyCustomization", "GetWidget", "Could not find valid property")) .ColorAndOpacity(FLinearColor::Red)
```

<a id="sym-1028406"></a>

## FPerQualityLevelPropertyCustomization::CalcDesiredWidth

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.cpp, строка 101 · function

```
float FPerQualityLevelPropertyCustomization::CalcDesiredWidth(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 101–116

```
103 Объявляет — int32 NumOverrides = 0;
104 Объявляет — TSharedPtr<IPropertyHandle> MapProperty = StructPropertyHandle->GetChildHandle(FName("PerQuality"));
105 Если (MapProperty.IsValid())
107   Объявляет — TArray<const void*> RawData;
108   Вызывает MapProperty->AccessRawData(RawData)
109   Перебор — for (const void* Data : RawData)
111     Объявляет — const TMap<int32, typename OverrideType::ValueType>* PerQualityLevelMap = (const TMap<int32, typename OverrideType::ValueType>*)(Data);
112     Записывает в NumOverrides значение FMath::Max<int32>(PerQualityLevelMap->Num(), NumOverrides)
115 Возвращает (float)(1 + NumOverrides) * 125.f
```

<a id="sym-1028407"></a>

## FPerQualityLevelPropertyCustomization::AddOverride

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.cpp, строка 119 · function

```
bool FPerQualityLevelPropertyCustomization::AddOverride(FName InQualityLevelName,TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 119–158

```
121 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddOverride", "Add Quality Level Override"));
123 Объявляет — bool bSucces = false;
125 Объявляет — TSharedPtr<IPropertyHandle> PerQualityLevelProperty = StructPropertyHandle->GetChildHandle(FName("PerQuality"));
126 Объявляет — TSharedPtr<IPropertyHandle> DefaultProperty = StructPropertyHandle->GetChildHandle(FName("Default"));
127 Если (PerQualityLevelProperty.IsValid() && DefaultProperty.IsValid())
129   Объявляет — TSharedPtr<IPropertyHandleMap> MapProperty = PerQualityLevelProperty->AsMap();
130   Если (MapProperty.IsValid())
133     Объявляет — TArray<const void*> RawData;
134     Вызывает PerQualityLevelProperty->AccessRawData(RawData)
136     Если (!RawData.IsEmpty())
138       Объявляет — TMap<int32, typename OverrideType::ValueType>* PerQualityLevelMap = (TMap<int32, typename OverrideType::ValueType>*)(RawData[0]);
139       Вызывает check(PerQualityLevelMap)
141       Объявляет — int32 InQualityLevelNameToInt = QualityLevelProperty::FNameToQualityLevel(InQualityLevelName);
142       Если (PerQualityLevelMap->Find(InQualityLevelNameToInt) == nullptr)
144         Объявляет — typename OverrideType::ValueType DefaultValue;
145         Вызывает DefaultProperty->GetValue(DefaultValue)
147         Вызывает PerQualityLevelMap->Add(InQualityLevelNameToInt, DefaultValue)
148         Если (PropertyUtilities.IsValid())
150           Вызывает PropertyUtilities.Pin()->ForceRefresh()
152         Записывает в bSucces значение true
157 Возвращает bSucces
```

<a id="sym-1028408"></a>

## FPerQualityLevelPropertyCustomization::RemoveOverride

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.cpp, строка 161 · function

```
bool FPerQualityLevelPropertyCustomization::RemoveOverride(FName InQualityLevelName,TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 161–194

```
164 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveQualityLevelOverride", "Remove Quality Level Override"));
166 Объявляет — TSharedPtr<IPropertyHandle> MapProperty = StructPropertyHandle->GetChildHandle(FName("PerQuality"));
167 Если (MapProperty.IsValid())
169   Объявляет — TArray<const void*> RawData;
170   Вызывает MapProperty->AccessRawData(RawData)
171   Перебор — for (const void* Data : RawData)
173     Объявляет — TMap<int32, typename OverrideType::ValueType>* PerQualityLevelMap = (TMap<int32, typename OverrideType::ValueType>*)(Data);
174     Вызывает check(PerQualityLevelMap)
175     Объявляет — TArray<int32> KeyArray;
176     Вызывает PerQualityLevelMap->GenerateKeyArray(KeyArray)
177     Объявляет — int32 InQualityLevelNameToInt = QualityLevelProperty::FNameToQualityLevel(InQualityLevelName);
178     Перебор — for (int32 QL : KeyArray)
180       Если (QL == InQualityLevelNameToInt)
182         Вызывает PerQualityLevelMap->Remove(InQualityLevelNameToInt)
183         Если (PropertyUtilities.IsValid())
185           Вызывает PropertyUtilities.Pin()->ForceRefresh()
187         Возвращает true
192 Возвращает false
```

<a id="sym-1028409"></a>

## FPerQualityLevelPropertyCustomization::GetOverrideNames

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.cpp, строка 197 · function

```
TArray<FName> FPerQualityLevelPropertyCustomization::GetOverrideNames(TSharedRef<IPropertyHandle> StructPropertyHandle) const
```

AST · строки 197–220

```
199 Объявляет — TArray<FName> QualityLevelOverrideNames;
201 Объявляет — TSharedPtr<IPropertyHandle> MapProperty = StructPropertyHandle->GetChildHandle(FName("PerQuality"));
202 Если (MapProperty.IsValid())
204   Объявляет — TArray<const void*> RawData;
205   Вызывает MapProperty->AccessRawData(RawData)
206   Перебор — for (const void* Data : RawData)
208     Объявляет — const TMap<int32, typename OverrideType::ValueType>* PerQualityLevelMap = (const TMap<int32, typename OverrideType::ValueType>*)(Data);
209     Вызывает check(PerQualityLevelMap)
210     Объявляет — TArray<int32> KeyArray;
211     Вызывает PerQualityLevelMap->GenerateKeyArray(KeyArray)
212     Перебор — for (int32 QL : KeyArray)
214       Вызывает QualityLevelOverrideNames.AddUnique(QualityLevelProperty::QualityLevelToFName(QL))
219 Возвращает QualityLevelOverrideNames
```

<a id="sym-1028410"></a>

## FPerQualityLevelPropertyCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.cpp, строка 223 · function

```
void FPerQualityLevelPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 223–241

```
225 Записывает в FPerQualityLevelPropertyCustomization<OverrideType>::PropertyUtilities значение StructCustomizationUtils.GetPropertyUtilities()
227 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(FPerQualityLevelPropertyCustomization<OverrideType>::CalcDesiredWidth(StructPropertyHandle)) .MaxDesiredWidth((float)(static_cast<int32>(EPerQualityLevels::Num) + 1) * 125.0f) [ SNew(SPerQualityLevelPropertiesWidget) .OnGenerateWidget(this, &FPerQualityLevelPropertyCustomization<OverrideType>::GetWidget, StructPropertyHandle) .OnAddEntry(this, &FPerQualityLevelPropertyCustomization<OverrideType>::AddOverride, StructPropertyHandle) .OnRemoveEntry(this, &FPerQualityLevelPropertyCustomization<OverrideType>::RemoveOverride, StructPropertyHandle) .EntryNames(this, &FPerQualityLevelPropertyCustomization<OverrideType>::GetOverrideNames, StructPropertyHandle) ]
```

<a id="sym-1028411"></a>

## FPerQualityLevelPropertyCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.cpp, строка 244 · function

```
TSharedRef<IPropertyTypeCustomization> FPerQualityLevelPropertyCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPerQualityLevelPropertyCustomization<OverrideType>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает MakeShareable(new FPerQualityLevelPropertyCustomization<OverrideType>)
```

<a id="sym-1028412"></a>

## FPerQualityLevelPropertyCustomization::FPerQualityLevelPropertyCustomization

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.h, строка 22 · function

```
FPerQualityLevelPropertyCustomization::FPerQualityLevelPropertyCustomization()
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-1028413"></a>

## FPerQualityLevelPropertyCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.h, строка 26 · prototype

```
void FPerQualityLevelPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028410)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1028414"></a>

## FPerQualityLevelPropertyCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.h, строка 27 · function

```
void FPerQualityLevelPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1028415"></a>

## FPerQualityLevelPropertyCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.h, строка 34 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPerQualityLevelPropertyCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028411)

Комментарий исходника

```
Creates a new instance.

@return A new customization for FPerQualityLevel structs.
```

<a id="sym-1028416"></a>

## FPerQualityLevelPropertyCustomization::GetWidget

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.h, строка 37 · prototype

```
TSharedRef<SWidget> FPerQualityLevelPropertyCustomization::GetWidget(FName InQualityLevelName,TSharedRef<IPropertyHandle> StructPropertyHandle) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028405)

<a id="sym-1028417"></a>

## FPerQualityLevelPropertyCustomization::GetOverrideNames

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.h, строка 38 · prototype

```
TArray<FName> FPerQualityLevelPropertyCustomization::GetOverrideNames(TSharedRef<IPropertyHandle> StructPropertyHandle) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028409)

<a id="sym-1028418"></a>

## FPerQualityLevelPropertyCustomization::AddOverride

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.h, строка 39 · prototype

```
bool FPerQualityLevelPropertyCustomization::AddOverride(FName InQualityLevelName,TSharedRef<IPropertyHandle> StructPropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028407)

<a id="sym-1028419"></a>

## FPerQualityLevelPropertyCustomization::RemoveOverride

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.h, строка 40 · prototype

```
bool FPerQualityLevelPropertyCustomization::RemoveOverride(FName InQualityLevelName,TSharedRef<IPropertyHandle> StructPropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028408)

<a id="sym-1028420"></a>

## FPerQualityLevelPropertyCustomization::CalcDesiredWidth

Source/Editor/DetailCustomizations/Private/PerQualityLevelPropertyCustomization.h, строка 41 · prototype

```
float FPerQualityLevelPropertyCustomization::CalcDesiredWidth(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028406)

<a id="sym-1028421"></a>

## IsNearlyEqual

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 74 · function

```
bool IsNearlyEqual(const FVector A,const FVector B,float ErrorTolerance)
```

AST · строки 74–77

```
76 Возвращает FMath::IsNearlyEqual(A.X, B.X, ErrorTolerance) && FMath::IsNearlyEqual(A.Y, B.Y, ErrorTolerance) && FMath::IsNearlyEqual(A.Z, B.Z, ErrorTolerance)
```

<a id="sym-1028422"></a>

## IsChildPropertyNearlyEqual

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 79 · function

```
bool IsChildPropertyNearlyEqual(TSharedPtr<IPropertyHandle> ParentPropertyHandle,const FName & LhsPropertyName,const TPropertyValueType & RhsValue)
```

AST · строки 79–95

```
81 Если (ParentPropertyHandle.IsValid())
83   Объявляет — TSharedPtr<IPropertyHandle> LhsPropertyHandle = ParentPropertyHandle->GetChildHandle(LhsPropertyName);
85   Если (LhsPropertyHandle.IsValid())
87     Объявляет — TPropertyValueType LhsValue;
88     Вызывает LhsPropertyHandle->GetValue(LhsValue)
90     Возвращает IsNearlyEqual(LhsValue, RhsValue, SMALL_NUMBER)
94 Возвращает false
```

<a id="sym-1028423"></a>

## FConstraintTransformCustomization::FConstraintTransformCustomization

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 98 · function

```
FConstraintTransformCustomization::FConstraintTransformCustomization()
```

AST · строки 98–111

```
99 Инициализирует — : CachedRotation(MakeShareable(new TProxyValue<FRotator>(FRotator::ZeroRotator))) , CachedRotationYaw(MakeShareable(new TProxyProperty<FRotator, FRotator::FReal>(CachedRotation, CachedRotation->Get().Yaw))) , CachedRotationPitch(MakeShareable(new TProxyProperty<FRotator, FRotator::FReal>(CachedRotation, CachedRotation->Get().Pitch))) , CachedRotationRoll(MakeShareable(new TProxyProperty<FRotator, FRotator::FReal>(CachedRotation, CachedRotation->Get().Roll))) , CachedPosition(MakeShareable(new TProxyValue<FVector>(FVector::ZeroVector))) , CachedPositionX(MakeShareable(new TProxyProperty<FVector, FRotator::FReal>(CachedPosition, CachedPosition->Get().X))) , CachedPositionY(MakeShareable(new TProxyProperty<FVector, FRotator::FReal>(CachedPosition, CachedPosition->Get().Y))) , CachedPositionZ(MakeShareable(new TProxyProperty<FVector, FRotator::FReal>(CachedPosition, CachedPosition->Get().Z))) , DefaultTransform(FTransform::Identity) , InverseDefaultTransform(FTransform::Identity) , bPositionDisplayRelativeToDefault(false) , bRotationDisplayRelativeToDefault(false)
111 Пустое тело функции.
```

<a id="sym-1028424"></a>

## FConstraintTransformCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 113 · function

```
TSharedRef<IPropertyTypeCustomization> FConstraintTransformCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FConstraintTransformCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает MakeShareable(new FConstraintTransformCustomization)
```

<a id="sym-1028425"></a>

## FConstraintTransformCustomization::MakeRotationRow

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 118 · function

```
void FConstraintTransformCustomization::MakeRotationRow(TSharedRef<class IPropertyHandle> & InPriAxisPropertyHandle,TSharedRef<class IPropertyHandle> & InSecAxisPropertyHandle,FDetailWidgetRow & Row,TSharedRef<SWidget> EditSpaceToggleButtonWidget)
```

AST · строки 118–173

```
120 Объявляет — TWeakPtr<IPropertyHandle> WeakPriAxisHandlePtr = InPriAxisPropertyHandle;
121 Объявляет — TWeakPtr<IPropertyHandle> WeakSecAxisHandlePtr = InSecAxisPropertyHandle;
123 Объявляет — const FText ComponentToolTipFormatText = LOCTEXT("ConstraintTransformRotationToolTip", "{0} component of the constraint rotation relative to the {1} bone (in degrees).");
125 Если (Row.IsPasteFromTextBound())
127   Вызывает Row.OnPasteFromTextDelegate.Pin()->AddSP(this, &FConstraintTransformCustomization::OnPasteRotationFromText, WeakPriAxisHandlePtr, WeakSecAxisHandlePtr)
130 Операция — Row .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FConstraintTransformCustomization::OnCopyRotation, WeakPriAxisHandlePtr, WeakSecAxisHandlePtr))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FConstraintTransformCustomization::OnPasteRotation, WeakPriAxisHandlePtr, WeakSecAxisHandlePtr))) .NameContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ InPriAxisPropertyHandle->CreatePropertyNameWidget(LOCTEXT("RotationLabel", "Rotation"), FText::Format(LOCTEXT("RotationToolTip", "Constraint rotation relative to the {0} bone (in degrees)."), FrameLabelText)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) [ EditSpaceToggleButtonWidget ] ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeNumericProxyWidget<FRotator, FRotator::FReal>(InPriAxisPropertyHandle, InSecAxisPropertyHandle, CachedRotationRoll, FText::Format(ComponentToolTipFormatText, LOCTEXT("RotationRoll", "Roll"), FrameLabelText), true, AxisDisplayInfo::GetAxisColor(EAxisList::X)) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeNumericProxyWidget<FRotator, FRotator::FReal>(InPriAxisPropertyHandle, InSecAxisPropertyHandle, CachedRotationPitch, FText::Format(ComponentToolTipFormatText, LOCTEXT("RotationPitch", "Pitch"), FrameLabelText), true, AxisDisplayInfo::GetAxisColor(EAxisList::Y)) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 0.0f, 2.0f)) [ MakeNumericProxyWidget<FRotator, FRotator::FReal>(InPriAxisPropertyHandle, InSecAxisPropertyHandle, CachedRotationYaw, FText::Format(ComponentToolTipFormatText, LOCTEXT("RotationYaw", "Yaw"), FrameLabelText), true, AxisDisplayInfo::GetAxisColor(EAxisList::Z)) ] ]
```

<a id="sym-1028426"></a>

## FConstraintTransformCustomization::MakePositionRow

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 175 · function

```
void FConstraintTransformCustomization::MakePositionRow(TSharedRef<class IPropertyHandle> & InPositionPropertyHandle,FDetailWidgetRow & Row,TSharedRef<SWidget> EditSpaceToggleButtonWidget)
```

AST · строки 175–229

```
177 Объявляет — TWeakPtr<IPropertyHandle> WeakPositionHandlePtr = InPositionPropertyHandle;
179 Объявляет — const FText ComponentToolTipFormatText = LOCTEXT("ConstraintTransformPositionToolTip", "{0} component of the constraint position relative to the {1} bone.");
181 Если (Row.IsPasteFromTextBound())
183   Вызывает Row.OnPasteFromTextDelegate.Pin()->AddSP(this, &FConstraintTransformCustomization::OnPastePositionFromText, WeakPositionHandlePtr)
186 Операция — Row .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FConstraintTransformCustomization::OnCopyPosition, WeakPositionHandlePtr))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FConstraintTransformCustomization::OnPastePosition, WeakPositionHandlePtr))) .NameContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ InPositionPropertyHandle->CreatePropertyNameWidget(LOCTEXT("PositionLabel", "Position"), FText::Format(LOCTEXT("PositionToolTip", "Constraint position relative to the {0} bone."), FrameLabelText)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) [ EditSpaceToggleButtonWidget ] ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeNumericProxyWidget<FVector, FVector::FReal>(InPositionPropertyHandle, CachedPositionX, FText::Format(ComponentToolTipFormatText, AxisDisplayInfo::GetAxisDisplayName(EAxisList::X), FrameLabelText), AxisDisplayInfo::GetAxisColor(EAxisList::X)) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeNumericProxyWidget<FVector, FVector::FReal>(InPositionPropertyHandle, CachedPositionY, FText::Format(ComponentToolTipFormatText, AxisDisplayInfo::GetAxisDisplayName(EAxisList::Y), FrameLabelText), AxisDisplayInfo::GetAxisColor(EAxisList::Y)) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 0.0f, 2.0f)) [ MakeNumericProxyWidget<FVector, FVector::FReal>(InPositionPropertyHandle, CachedPositionZ, FText::Format(ComponentToolTipFormatText, AxisDisplayInfo::GetAxisDisplayName(EAxisList::Z), FrameLabelText), AxisDisplayInfo::GetAxisColor(EAxisList::Z)) ] ]
```

<a id="sym-1028427"></a>

## FConstraintTransformCustomization::OrthonormalVectorPairToDisplayedRotator

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 231 · function

```
void FConstraintTransformCustomization::OrthonormalVectorPairToDisplayedRotator(const FVector & PriAxis,const FVector & SecAxis,FRotator & OutRotator) const
```

AST · строки 231–242

```
233 Объявляет — FMatrix Rotation = FRotationMatrix::MakeFromXY(PriAxis, SecAxis);
236 Если (bRotationDisplayRelativeToDefault)
238   Записывает в Rotation значение Rotation * InverseDefaultTransform.ToMatrixNoScale()
241 Записывает в OutRotator значение Rotation.Rotator()
```

<a id="sym-1028428"></a>

## FConstraintTransformCustomization::DisplayedRotatorToOrthonormalVectorPair

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 244 · function

```
void FConstraintTransformCustomization::DisplayedRotatorToOrthonormalVectorPair(const FRotator & InRotator,FVector & OutPriAxis,FVector & OutSecAxis) const
```

AST · строки 244–256

```
246 Объявляет — FMatrix Rotation = FRotationMatrix::Make(InRotator);
249 Если (bRotationDisplayRelativeToDefault)
251   Записывает в Rotation значение Rotation * DefaultTransform.ToMatrixNoScale()
254 Записывает в OutPriAxis значение Rotation.GetUnitAxis(EAxis::X)
255 Записывает в OutSecAxis значение Rotation.GetUnitAxis(EAxis::Y)
```

<a id="sym-1028429"></a>

## FConstraintTransformCustomization::CacheValues

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 258 · function

```
bool FConstraintTransformCustomization::CacheValues(TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr) const
```

AST · строки 258–285

```
260 Объявляет — TSharedPtr<IPropertyHandle> PositionPropertyHandle = PositionPropertyHandlePtr.Pin();
262 Если (!PositionPropertyHandle.IsValid())
264   Возвращает false
267 Объявляет — FVector Position;
269 Если (PositionPropertyHandle->GetValue(Position) == FPropertyAccess::Success)
271   Если (bPositionDisplayRelativeToDefault)
273     Записывает в Position значение InverseDefaultTransform.TransformPosition(Position)
276   Вызывает CachedPosition->Set(Position)
277   Вызывает CachedPositionX->Set(Position.X)
278   Вызывает CachedPositionY->Set(Position.Y)
279   Вызывает CachedPositionZ->Set(Position.Z)
281   Возвращает true
284 Возвращает false
```

<a id="sym-1028430"></a>

## FConstraintTransformCustomization::CacheValues

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 287 · function

```
bool FConstraintTransformCustomization::CacheValues(TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr) const
```

AST · строки 287–314

```
289 Объявляет — TSharedPtr<IPropertyHandle> PriAxisPropertyHandle = PriAxisPropertyHandlePtr.Pin();
290 Объявляет — TSharedPtr<IPropertyHandle> SecAxisPropertyHandle = SecAxisPropertyHandlePtr.Pin();
292 Если (!PriAxisPropertyHandle.IsValid() || !SecAxisPropertyHandle.IsValid())
294   Возвращает false
297 Объявляет — FVector PriAxis;
298 Объявляет — FVector SecAxis;
300 Если ((PriAxisPropertyHandle->GetValue(PriAxis) == FPropertyAccess::Success) && (SecAxisPropertyHandle->GetValue(SecAxis) == FPropertyAccess::Success))
302   Объявляет — FRotator CurrentRotation;
303   Вызывает OrthonormalVectorPairToDisplayedRotator(PriAxis, SecAxis, CurrentRotation)
305   Вызывает CachedRotation->Set(CurrentRotation)
306   Вызывает CachedRotationPitch->Set(CurrentRotation.Pitch)
307   Вызывает CachedRotationYaw->Set(CurrentRotation.Yaw)
308   Вызывает CachedRotationRoll->Set(CurrentRotation.Roll)
310   Возвращает true
313 Возвращает false
```

<a id="sym-1028431"></a>

## FConstraintTransformCustomization::FlushValues

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 316 · function

```
bool FConstraintTransformCustomization::FlushValues(TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr) const
```

AST · строки 316–346

```
320 Объявляет — TSharedPtr<IPropertyHandle> PositionPropertyHandle = PositionPropertyHandlePtr.Pin();
322 Если (!PositionPropertyHandle.IsValid())
324   Возвращает false
328 Объявляет — FVector Position;
329 Вызывает PositionPropertyHandle->GetValue(Position)
332 Объявляет — FVector ModifiedPosition( CachedPositionX->IsSet() ? CachedPositionX->Get() : Position.X, CachedPositionY->IsSet() ? CachedPositionY->Get() : Position.Y, CachedPositionZ->IsSet() ? CachedPositionZ->Get() : Position.Z );
339 Если (bPositionDisplayRelativeToDefault)
341   Записывает в ModifiedPosition значение DefaultTransform.TransformPosition(ModifiedPosition)
345 Возвращает PositionPropertyHandle->SetValue(ModifiedPosition) == FPropertyAccess::Success
```

<a id="sym-1028432"></a>

## FConstraintTransformCustomization::FlushValues

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 348 · function

```
bool FConstraintTransformCustomization::FlushValues(TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr) const
```

AST · строки 348–381

```
352 Объявляет — TSharedPtr<IPropertyHandle> PriAxisPropertyHandle = PriAxisPropertyHandlePtr.Pin();
353 Объявляет — TSharedPtr<IPropertyHandle> SecAxisPropertyHandle = SecAxisPropertyHandlePtr.Pin();
355 Если (!PriAxisPropertyHandle.IsValid() || !SecAxisPropertyHandle.IsValid())
357   Возвращает false
360 Объявляет — FVector PriAxis;
361 Объявляет — FVector SecAxis;
362 Вызывает PriAxisPropertyHandle->GetValue(PriAxis)
363 Вызывает SecAxisPropertyHandle->GetValue(SecAxis)
365 Объявляет — FRotator CurrentRotation;
366 Вызывает OrthonormalVectorPairToDisplayedRotator(PriAxis, SecAxis, CurrentRotation)
368 Объявляет — FRotator Rotation( CachedRotationPitch->IsSet() ? CachedRotationPitch->Get() : CurrentRotation.Pitch, CachedRotationYaw->IsSet() ? CachedRotationYaw->Get() : CurrentRotation.Yaw, CachedRotationRoll->IsSet() ? CachedRotationRoll->Get() : CurrentRotation.Roll );
374 Вызывает DisplayedRotatorToOrthonormalVectorPair(Rotation, PriAxis, SecAxis)
376 Объявляет — bool Success = true;
377 Обновляет Success операцией &= с (PriAxisPropertyHandle->SetValue(PriAxis) == FPropertyAccess::Result::Success)
378 Обновляет Success операцией &= с (SecAxisPropertyHandle->SetValue(SecAxis) == FPropertyAccess::Result::Success)
380 Возвращает Success
```

<a id="sym-1028433"></a>

## FConstraintTransformCustomization::SetDefaultTransform

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 383 · function

```
void FConstraintTransformCustomization::SetDefaultTransform(const FTransform & InTransform,TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

AST · строки 383–390

```
385 Записывает в DefaultTransform значение InTransform
386 Записывает в InverseDefaultTransform значение InTransform.Inverse()
388 Вызывает CacheValues(PositionPropertyHandlePtr)
389 Вызывает CacheValues(PriAxisPropertyHandlePtr, SecAxisPropertyHandlePtr)
```

<a id="sym-1028434"></a>

## FConstraintTransformCustomization::GetPositionAsFormattedString

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 392 · function

```
void FConstraintTransformCustomization::GetPositionAsFormattedString(FString & OutString)
```

AST · строки 392–396

```
394 Объявляет — FVector Position = CachedPosition->Get();
395 Записывает в OutString значение FString::Printf(TEXT("(X=%f,Y=%f,Z=%f)"), Position.X, Position.Y, Position.Z)
```

<a id="sym-1028435"></a>

## FConstraintTransformCustomization::GetRotationAsFormattedString

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 398 · function

```
void FConstraintTransformCustomization::GetRotationAsFormattedString(FString & OutString)
```

AST · строки 398–402

```
400 Объявляет — FRotator Rotation = CachedRotation->Get();
401 Записывает в OutString значение FString::Printf(TEXT("(Pitch=%f,Yaw=%f,Roll=%f)"), Rotation.Pitch, Rotation.Yaw, Rotation.Roll)
```

<a id="sym-1028436"></a>

## FConstraintTransformCustomization::GetValueAsFormattedString

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 404 · function

```
void FConstraintTransformCustomization::GetValueAsFormattedString(FString & OutString)
```

AST · строки 404–412

```
406 Объявляет — FString Buffer;
407 Вызывает GetPositionAsFormattedString(Buffer)
408 Обновляет OutString операцией += с ConstraintCopyPasteStringTokens::Position + Buffer
409 Вызывает Buffer.Reset()
410 Вызывает GetRotationAsFormattedString(Buffer)
411 Обновляет OutString операцией += с ConstraintCopyPasteStringTokens::Rotation + Buffer
```

<a id="sym-1028437"></a>

## FConstraintTransformCustomization::SetPositionFromFormattedString

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 414 · function

```
bool FConstraintTransformCustomization::SetPositionFromFormattedString(const FString & InString)
```

AST · строки 414–429

```
416 Объявляет — FVector Position;
418 Если (Position.InitFromString(InString))
420   Вызывает CachedPosition->Set(Position)
421   Вызывает CachedPositionX->Set(Position.X)
422   Вызывает CachedPositionY->Set(Position.Y)
423   Вызывает CachedPositionZ->Set(Position.Z)
425   Возвращает true
428 Возвращает false
```

<a id="sym-1028438"></a>

## FConstraintTransformCustomization::SetRotationFromFormattedString

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 431 · function

```
bool FConstraintTransformCustomization::SetRotationFromFormattedString(const FString & InString)
```

AST · строки 431–451

```
433 Объявляет — FString MutableString = InString;
435 Объявляет — FRotator Rotation;
436 Вызывает MutableString.ReplaceInline(TEXT("Pitch="), TEXT("P="))
437 Вызывает MutableString.ReplaceInline(TEXT("Yaw="), TEXT("Y="))
438 Вызывает MutableString.ReplaceInline(TEXT("Roll="), TEXT("R="))
440 Если (Rotation.InitFromString(MutableString))
442   Вызывает CachedRotation->Set(Rotation)
443   Вызывает CachedRotationPitch->Set(Rotation.Pitch)
444   Вызывает CachedRotationYaw->Set(Rotation.Yaw)
445   Вызывает CachedRotationRoll->Set(Rotation.Roll)
447   Возвращает true
450 Возвращает false
```

<a id="sym-1028439"></a>

## FConstraintTransformCustomization::SetValueFromFormattedString

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 453 · function

```
bool FConstraintTransformCustomization::SetValueFromFormattedString(const FString & InString)
```

AST · строки 453–467

```
455 Объявляет — bool Success = true;
457 Объявляет — FString FormattedString = InString;
458 Объявляет — FString SubString;
460 Вызывает FormattedString.Split(ConstraintCopyPasteStringTokens::Rotation, &FormattedString, &SubString)
461 Обновляет Success операцией &= с SetRotationFromFormattedString(SubString)
463 Вызывает FormattedString.Split(ConstraintCopyPasteStringTokens::Position, &FormattedString, &SubString)
464 Обновляет Success операцией &= с SetPositionFromFormattedString(SubString)
466 Возвращает Success
```

<a id="sym-1028440"></a>

## FConstraintTransformCustomization::OnCopy

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 469 · function

```
void FConstraintTransformCustomization::OnCopy(TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

AST · строки 469–490

```
471 Объявляет — TSharedPtr<IPropertyHandle> PositionPropertyHandle = PositionPropertyHandlePtr.Pin();
472 Объявляет — TSharedPtr<IPropertyHandle> PriAxisPropertyHandle = PriAxisPropertyHandlePtr.Pin();
473 Объявляет — TSharedPtr<IPropertyHandle> SecAxisPropertyHandle = SecAxisPropertyHandlePtr.Pin();
475 Если (!PositionPropertyHandle.IsValid() || !PriAxisPropertyHandle.IsValid() || !SecAxisPropertyHandle.IsValid())
477   Завершает вызов без значения
480 Вызывает CacheValues(PositionPropertyHandle)
481 Вызывает CacheValues(PriAxisPropertyHandle, SecAxisPropertyHandle)
483 Объявляет — FString CopyStr;
484 Вызывает GetValueAsFormattedString(CopyStr)
486 Если (!CopyStr.IsEmpty())
488   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1028441"></a>

## FConstraintTransformCustomization::OnPaste

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 492 · function

```
void FConstraintTransformCustomization::OnPaste(TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

AST · строки 492–498

```
494 Объявляет — FString PastedText;
495 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
497 Вызывает OnPasteFromText(TEXT(""), PastedText, {}, PositionPropertyHandlePtr, PriAxisPropertyHandlePtr, SecAxisPropertyHandlePtr)
```

<a id="sym-1028442"></a>

## FConstraintTransformCustomization::OnPasteFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 500 · function

```
void FConstraintTransformCustomization::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

AST · строки 500–523

```
508 Объявляет — TSharedPtr<IPropertyHandle> PositionPropertyHandle = PositionPropertyHandlePtr.Pin();
509 Объявляет — TSharedPtr<IPropertyHandle> PriAxisPropertyHandle = PriAxisPropertyHandlePtr.Pin();
510 Объявляет — TSharedPtr<IPropertyHandle> SecAxisPropertyHandle = SecAxisPropertyHandlePtr.Pin();
512 Если (!PositionPropertyHandle.IsValid() || !PriAxisPropertyHandle.IsValid() || !SecAxisPropertyHandle.IsValid())
514   Завершает вызов без значения
518 Объявляет — FScopedTransaction Transaction(LOCTEXT("PastePosition", "Paste Position"));
519 Вызывает SetValueFromFormattedString(InText)
520 Вызывает FlushValues(PriAxisPropertyHandle, SecAxisPropertyHandle)
521 Вызывает FlushValues(PositionPropertyHandle)
```

<a id="sym-1028443"></a>

## FConstraintTransformCustomization::OnCopyPosition

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 525 · function

```
void FConstraintTransformCustomization::OnCopyPosition(TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr)
```

AST · строки 525–543

```
527 Объявляет — TSharedPtr<IPropertyHandle> PositionPropertyHandle = PositionPropertyHandlePtr.Pin();
529 Если (!PositionPropertyHandle.IsValid())
531   Завершает вызов без значения
534 Вызывает CacheValues(PositionPropertyHandle)
536 Объявляет — FString CopyStr;
537 Вызывает GetPositionAsFormattedString(CopyStr)
539 Если (!CopyStr.IsEmpty())
541   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1028444"></a>

## FConstraintTransformCustomization::OnCopyRotation

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 545 · function

```
void FConstraintTransformCustomization::OnCopyRotation(TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

AST · строки 545–564

```
547 Объявляет — TSharedPtr<IPropertyHandle> PriAxisPropertyHandle = PriAxisPropertyHandlePtr.Pin();
548 Объявляет — TSharedPtr<IPropertyHandle> SecAxisPropertyHandle = SecAxisPropertyHandlePtr.Pin();
550 Если (!PriAxisPropertyHandle.IsValid() || !SecAxisPropertyHandle.IsValid())
552   Завершает вызов без значения
555 Вызывает CacheValues(PriAxisPropertyHandle, SecAxisPropertyHandle)
557 Объявляет — FString CopyStr;
558 Вызывает GetRotationAsFormattedString(CopyStr)
560 Если (!CopyStr.IsEmpty())
562   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1028445"></a>

## FConstraintTransformCustomization::OnPastePosition

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 566 · function

```
void FConstraintTransformCustomization::OnPastePosition(TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr)
```

AST · строки 566–572

```
568 Объявляет — FString PastedText;
569 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
571 Вызывает PastePositionFromText(TEXT(""), PastedText, PositionPropertyHandlePtr)
```

<a id="sym-1028446"></a>

## FConstraintTransformCustomization::OnPastePositionFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 574 · function

```
void FConstraintTransformCustomization::OnPastePositionFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr)
```

Передаёт управление PastePositionFromText с аргументами InTag, InText, PositionPropertyHandlePtr. Сам вызов записан как отдельная инструкция.

AST · строки 574–581

```
580 Вызывает PastePositionFromText(InTag, InText, PositionPropertyHandlePtr)
```

<a id="sym-1028447"></a>

## FConstraintTransformCustomization::PastePositionFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 583 · function

```
void FConstraintTransformCustomization::PastePositionFromText(const FString & InTag,const FString & InText,TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr)
```

AST · строки 583–600

```
588 Объявляет — TSharedPtr<IPropertyHandle> PositionPropertyHandle = PositionPropertyHandlePtr.Pin();
590 Если (!PositionPropertyHandle.IsValid())
592   Завершает вызов без значения
596 Объявляет — FScopedTransaction Transaction(LOCTEXT("PastePosition", "Paste Position"));
597 Вызывает SetPositionFromFormattedString(InText)
598 Вызывает FlushValues(PositionPropertyHandle)
```

<a id="sym-1028448"></a>

## FConstraintTransformCustomization::OnPasteRotation

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 602 · function

```
void FConstraintTransformCustomization::OnPasteRotation(TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

AST · строки 602–608

```
604 Объявляет — FString PastedText;
605 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
607 Вызывает PasteRotationFromText(TEXT(""), PastedText, PriAxisPropertyHandlePtr, SecAxisPropertyHandlePtr)
```

<a id="sym-1028449"></a>

## FConstraintTransformCustomization::OnPasteRotationFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 610 · function

```
void FConstraintTransformCustomization::OnPasteRotationFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

Передаёт управление PasteRotationFromText с аргументами InTag, InText, PriAxisPropertyHandlePtr, SecAxisPropertyHandlePtr. Сам вызов записан как отдельная инструкция.

AST · строки 610–618

```
617 Вызывает PasteRotationFromText(InTag, InText, PriAxisPropertyHandlePtr, SecAxisPropertyHandlePtr)
```

<a id="sym-1028450"></a>

## FConstraintTransformCustomization::PasteRotationFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 620 · function

```
void FConstraintTransformCustomization::PasteRotationFromText(const FString & InTag,const FString & InText,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

AST · строки 620–639

```
626 Объявляет — TSharedPtr<IPropertyHandle> PriAxisPropertyHandle = PriAxisPropertyHandlePtr.Pin();
627 Объявляет — TSharedPtr<IPropertyHandle> SecAxisPropertyHandle = SecAxisPropertyHandlePtr.Pin();
629 Если (!PriAxisPropertyHandle.IsValid() || !SecAxisPropertyHandle.IsValid())
631   Завершает вызов без значения
635 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteRotation", "Paste Rotation"));
636 Вызывает SetRotationFromFormattedString(InText)
637 Вызывает FlushValues(PriAxisPropertyHandle, SecAxisPropertyHandle)
```

<a id="sym-1028451"></a>

## FConstraintTransformCustomization::MakeNumericProxyWidget

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 641 · function

```
TSharedRef<SWidget> FConstraintTransformCustomization::MakeNumericProxyWidget(TSharedRef<IPropertyHandle> & PriAxisPropertyHandle,TSharedRef<IPropertyHandle> & SecAxisPropertyHandle,TSharedRef<TProxyProperty<ProxyType,NumericType>> & ProxyValue,const FText & ToolTipText,bool bRotationInDegrees,const FLinearColor & LabelBackgroundColor)
```

AST · строки 641–666

```
643 Объявляет — TWeakPtr<IPropertyHandle> WeakPriAxisHandlePtr = PriAxisPropertyHandle;
644 Объявляет — TWeakPtr<IPropertyHandle> WeakSecAxisHandlePtr = SecAxisPropertyHandle;
646 Возвращает SNew(SNumericEntryBox<NumericType>) .IsEnabled(this, &FConstraintTransformCustomization::IsRotationValueEnabled, WeakPriAxisHandlePtr, WeakSecAxisHandlePtr) .Value(this, &FConstraintTransformCustomization::OnGetRotationValue<ProxyType, NumericType>, WeakPriAxisHandlePtr, WeakSecAxisHandlePtr, ProxyValue) .Font(IDetailLayoutBuilder::GetDetailFont()) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .OnValueCommitted(this, &FConstraintTransformCustomization::OnRotationValueCommitted<ProxyType, NumericType>, WeakPriAxisHandlePtr, WeakSecAxisHandlePtr, ProxyValue) .OnValueChanged(this, &FConstraintTransformCustomization::OnRotationValueChanged<ProxyType, NumericType>, WeakPriAxisHandlePtr, WeakSecAxisHandlePtr, ProxyValue) .AllowSpin(false) .MinValue(TOptional<NumericType>()) .MaxValue(TOptional<NumericType>()) .MaxSliderValue(bRotationInDegrees ? 360.0f : TOptional<NumericType>()) .MinSliderValue(bRotationInDegrees ? 0.0f : TOptional<NumericType>()) .LabelPadding(FMargin(3)) .ToolTipText(ToolTipText) .LabelLocation(SNumericEntryBox<NumericType>::ELabelLocation::Inside) .Label() [ SNumericEntryBox<NumericType>::BuildNarrowColorLabel(LabelBackgroundColor) ]
```

<a id="sym-1028452"></a>

## FConstraintTransformCustomization::MakeNumericProxyWidget

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 668 · function

```
TSharedRef<SWidget> FConstraintTransformCustomization::MakeNumericProxyWidget(TSharedRef<IPropertyHandle> & PositionPropertyHandle,TSharedRef<TProxyProperty<ProxyType,NumericType>> & ProxyValue,const FText & ToolTipText,const FLinearColor & LabelBackgroundColor)
```

AST · строки 668–688

```
670 Объявляет — TWeakPtr<IPropertyHandle> WeakPositionHandlePtr = PositionPropertyHandle;
672 Возвращает SNew(SNumericEntryBox<NumericType>) .IsEnabled(this, &FConstraintTransformCustomization::IsPositionValueEnabled, WeakPositionHandlePtr) .Value(this, &FConstraintTransformCustomization::OnGetPositionValue<ProxyType, NumericType>, WeakPositionHandlePtr, ProxyValue) .Font(IDetailLayoutBuilder::GetDetailFont()) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .OnValueCommitted(this, &FConstraintTransformCustomization::OnPositionValueCommitted<ProxyType, NumericType>, WeakPositionHandlePtr, ProxyValue) .OnValueChanged(this, &FConstraintTransformCustomization::OnPositionValueChanged<ProxyType, NumericType>, WeakPositionHandlePtr, ProxyValue) .AllowSpin(false) .LabelPadding(FMargin(3)) .ToolTipText(ToolTipText) .LabelLocation(SNumericEntryBox<NumericType>::ELabelLocation::Inside) .Label() [ SNumericEntryBox<NumericType>::BuildNarrowColorLabel(LabelBackgroundColor) ]
```

<a id="sym-1028453"></a>

## FConstraintTransformCustomization::IsRotationValueEnabled

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 691 · function

```
bool FConstraintTransformCustomization::IsRotationValueEnabled(TWeakPtr<IPropertyHandle> PriAxisWeakHandlePtr,TWeakPtr<IPropertyHandle> SecAxisWeakHandlePtr) const
```

AST · строки 691–694

```
693 Возвращает (PriAxisWeakHandlePtr.IsValid() && !PriAxisWeakHandlePtr.Pin()->IsEditConst()) && (SecAxisWeakHandlePtr.IsValid() && !SecAxisWeakHandlePtr.Pin()->IsEditConst())
```

<a id="sym-1028454"></a>

## FConstraintTransformCustomization::OnGetRotationValue

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 697 · function

```
TOptional<NumericType> FConstraintTransformCustomization::OnGetRotationValue(TWeakPtr<IPropertyHandle> PriAxisWeakHandlePtr,TWeakPtr<IPropertyHandle> SecAxisWeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue) const
```

AST · строки 697–704

```
699 Если (CacheValues(PriAxisWeakHandlePtr, SecAxisWeakHandlePtr))
701   Возвращает ProxyValue->Get()
703 Возвращает TOptional<NumericType>()
```

<a id="sym-1028455"></a>

## FConstraintTransformCustomization::OnRotationValueCommitted

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 707 · function

```
void FConstraintTransformCustomization::OnRotationValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,TWeakPtr<IPropertyHandle> PriAxisWeakHandlePtr,TWeakPtr<IPropertyHandle> SecAxisWeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

AST · строки 707–714

```
709 Если (!bIsUsingSlider && !GIsTransacting)
711   Вызывает ProxyValue->Set(NewValue)
712   Вызывает FlushValues(PriAxisWeakHandlePtr, SecAxisWeakHandlePtr)
```

<a id="sym-1028456"></a>

## FConstraintTransformCustomization::OnRotationValueChanged

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 717 · function

```
void FConstraintTransformCustomization::OnRotationValueChanged(NumericType NewValue,TWeakPtr<IPropertyHandle> PriAxisWeakHandlePtr,TWeakPtr<IPropertyHandle> SecAxisWeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

AST · строки 717–724

```
719 Если (bIsUsingSlider)
721   Вызывает ProxyValue->Set(NewValue)
722   Вызывает FlushValues(PriAxisWeakHandlePtr, SecAxisWeakHandlePtr)
```

<a id="sym-1028457"></a>

## FConstraintTransformCustomization::IsPositionValueEnabled

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 726 · function

```
bool FConstraintTransformCustomization::IsPositionValueEnabled(TWeakPtr<IPropertyHandle> PositionWeakHandlePtr) const
```

AST · строки 726–729

```
728 Возвращает (PositionWeakHandlePtr.IsValid() && !PositionWeakHandlePtr.Pin()->IsEditConst())
```

<a id="sym-1028458"></a>

## FConstraintTransformCustomization::OnGetPositionValue

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 731 · function

```
TOptional<NumericType> FConstraintTransformCustomization::OnGetPositionValue(TWeakPtr<IPropertyHandle> PositionWeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue) const
```

AST · строки 731–738

```
733 Если (CacheValues(PositionWeakHandlePtr))
735   Возвращает ProxyValue->Get()
737 Возвращает TOptional<NumericType>()
```

<a id="sym-1028459"></a>

## FConstraintTransformCustomization::OnPositionValueCommitted

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 741 · function

```
void FConstraintTransformCustomization::OnPositionValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,TWeakPtr<IPropertyHandle> PositionWeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

AST · строки 741–748

```
743 Если (!GIsTransacting)
745   Вызывает ProxyValue->Set(NewValue)
746   Вызывает FlushValues(PositionWeakHandlePtr)
```

<a id="sym-1028460"></a>

## FConstraintTransformCustomization::OnPositionValueChanged

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 751 · function

```
void FConstraintTransformCustomization::OnPositionValueChanged(NumericType NewValue,TWeakPtr<IPropertyHandle> PositionWeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

AST · строки 751–755

```
753 Вызывает ProxyValue->Set(NewValue)
754 Вызывает FlushValues(PositionWeakHandlePtr)
```

<a id="sym-1028461"></a>

## FConstraintTransformCustomization::SetFrameLabelText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 757 · function

```
void FConstraintTransformCustomization::SetFrameLabelText(const FText InText)
```

Выполняет присваивание FrameLabelText из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 757–760

```
759 Записывает в FrameLabelText значение InText
```

<a id="sym-1028462"></a>

## FConstraintTransformCustomization::GetFrameLabelText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 762 · function

```
FText & FConstraintTransformCustomization::GetFrameLabelText()
```

Границы Ctags · строки 762–765

```
764 Возвращает FrameLabelText
```

<a id="sym-1028463"></a>

## ConstraintDetails::GetBoolProperty

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 769 · function

```
bool ConstraintDetails::GetBoolProperty(TSharedPtr<IPropertyHandle> Prop)
```

AST · строки 769–778

```
771 Объявляет — bool bIsEnabled = false;
773 Если (Prop->GetValue(bIsEnabled) == FPropertyAccess::Result::Success)
775   Возвращает bIsEnabled
777 Возвращает false
```

<a id="sym-1028464"></a>

## ConstraintDetails::JoinPropertyWidgets

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 780 · function

```
TSharedRef<SWidget> ConstraintDetails::JoinPropertyWidgets(TSharedPtr<IPropertyHandle> TargetProperty,FName TargetChildName,TSharedPtr<IPropertyHandle> ParentProperty,FName CheckPropertyName,TSharedPtr<IPropertyHandle> & StoreCheckProperty)
```

AST · строки 780–807

```
782 Записывает в StoreCheckProperty значение ParentProperty->GetChildHandle(CheckPropertyName)
783 Вызывает StoreCheckProperty->MarkHiddenByCustomization()
784 Объявляет — TSharedRef<SWidget> TargetWidget = TargetProperty->GetChildHandle(TargetChildName)->CreatePropertyValueWidget();
785 Вызывает TargetWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([StoreCheckProperty]() { bool bSet; if (StoreCheckProperty->GetValue(bSet) == FPropertyAccess::Result::Success) { return bSet; } return false; })))
796 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 5, 0) [ StoreCheckProperty->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() [ TargetWidget ]
```

<a id="sym-1028465"></a>

## ConstraintDetails::JoinPropertyWidgets::__anond3fb7fc50102

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 786 · function

```
ConstraintDetails::JoinPropertyWidgets::__anond3fb7fc50102()
```

Лямбда AST · строки 786–794

```
785 Захват лямбды — [StoreCheckProperty]
787 Объявляет — bool bSet;
788 Если (StoreCheckProperty->GetValue(bSet) == FPropertyAccess::Result::Success)
790   Возвращает bSet
793 Возвращает false
```

<a id="sym-1028466"></a>

## ConstraintDetails::CreateTriFloatWidget

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 809 · function

```
TSharedRef<SWidget> ConstraintDetails::CreateTriFloatWidget(TSharedPtr<IPropertyHandle> Prop1,TSharedPtr<IPropertyHandle> Prop2,TSharedPtr<IPropertyHandle> Prop3,const FText & TransactionName)
```

AST · строки 809–877

```
811 Объявляет — auto GetMultipleFloats = [Prop1, Prop2, Prop3]() { // RerunConstructionScripts gets run when the new value is set (if the component // is part of a blueprint). This causes the Objects being edited to be cleared, // and will cause GetValue to fail. Skip checking the values in that case. if (Prop1->GetNumPerObjectValues()) { float Val1, Val2, Val3; ensure(Prop1->GetValue(Val1) != FPropertyAccess::Fail); ensure(Prop2->GetValue(Val2) != FPropertyAccess::Fail); ensure(Prop3->GetValue(Val3) != FPropertyAccess::Fail); if (Val1 == Val2 && Val2 == Val3) { return TOptional<float>(Val1); } } return TOptional<float>(); };
833 Объявляет — auto SetMultipleFloatsCommitted = [Prop1, TransactionName, GetMultipleFloats](float NewValue, ETextCommit::Type) { TOptional<float> CommonFloat = GetMultipleFloats(); if(!CommonFloat.IsSet() || CommonFloat.GetValue() != NewValue) //don't bother doing it twice { // Only set the first property. Others should be handled in PostEditChangeChainProperty. // This prevents an issue where multiple sets fail when using BlueprintComponents // due to RerunConstructionScripts destroying the edit list. FScopedTransaction Transaction(TransactionName); ensure(Prop1->SetValue(NewValue) == FPropertyAccess::Result::Success); } };
846 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SNumericEntryBox<float>) .OnValueCommitted_Lambda(SetMultipleFloatsCommitted) .Value_Lambda(GetMultipleFloats) .MinValue(0.f) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .OnClicked_Lambda([Prop1, Prop2, Prop3, TransactionName]() { FScopedTransaction Transaction(TransactionName); Prop1->ResetToDefault(); Prop2->ResetToDefault(); Prop3->ResetToDefault(); return FReply::Handled(); } ) .Visibility_Lambda([Prop1]() { return Prop1->DiffersFromDefault() ? EVisibility::Visible : EVisibility::Collapsed; }) .ContentPadding(FMargin(5.f, 0.f)) .ToolTipText(Prop1->GetResetToDefaultLabel()) .ButtonStyle(FAppStyle::Get(), "NoBorder") .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) ] ]
```

<a id="sym-1028467"></a>

## ConstraintDetails::CreateTriFloatWidget::__anond3fb7fc50202

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 812 · function

```
ConstraintDetails::CreateTriFloatWidget::__anond3fb7fc50202()
```

Лямбда AST · строки 812–831

```
811 Захват лямбды — [Prop1, Prop2, Prop3]
816 Если (Prop1->GetNumPerObjectValues())
818   Объявляет — float Val1, Val2, Val3;
820   Вызывает ensure(Prop1->GetValue(Val1) != FPropertyAccess::Fail)
821   Вызывает ensure(Prop2->GetValue(Val2) != FPropertyAccess::Fail)
822   Вызывает ensure(Prop3->GetValue(Val3) != FPropertyAccess::Fail)
824   Если (Val1 == Val2 && Val2 == Val3)
826     Возвращает TOptional<float>(Val1)
830 Возвращает TOptional<float>()
```

<a id="sym-1028468"></a>

## ConstraintDetails::CreateTriFloatWidget::__anond3fb7fc50302

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 834 · function

```
ConstraintDetails::CreateTriFloatWidget::__anond3fb7fc50302(float NewValue, ETextCommit::Type)
```

Лямбда AST · строки 834–844

```
833 Захват лямбды — [Prop1, TransactionName, GetMultipleFloats]
835 Объявляет — TOptional<float> CommonFloat = GetMultipleFloats();
836 Если (!CommonFloat.IsSet() || CommonFloat.GetValue() != NewValue)
841   Объявляет — FScopedTransaction Transaction(TransactionName);
842   Вызывает ensure(Prop1->SetValue(NewValue) == FPropertyAccess::Result::Success)
```

<a id="sym-1028469"></a>

## ConstraintDetails::CreateTriFloatWidget::__anond3fb7fc50402

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 860 · function

```
ConstraintDetails::CreateTriFloatWidget::__anond3fb7fc50402()
```

Лямбда AST · строки 860–866

```
859 Захват лямбды — [Prop1, Prop2, Prop3, TransactionName]
861 Объявляет — FScopedTransaction Transaction(TransactionName);
862 Вызывает Prop1->ResetToDefault()
863 Вызывает Prop2->ResetToDefault()
864 Вызывает Prop3->ResetToDefault()
865 Возвращает FReply::Handled()
```

<a id="sym-1028470"></a>

## ConstraintDetails::CreateTriFloatWidget::__anond3fb7fc50502

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 867 · function

```
ConstraintDetails::CreateTriFloatWidget::__anond3fb7fc50502()
```

Лямбда AST · строки 867–867

```
867 Захват лямбды — [Prop1]
867 Возвращает Prop1->DiffersFromDefault() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1028471"></a>

## ConstraintDetails::IsAngularPropertyEqual

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 880 · function

```
bool ConstraintDetails::IsAngularPropertyEqual(TSharedPtr<IPropertyHandle> Prop,EAngularConstraintMotion CheckMotion)
```

AST · строки 880–888

```
882 Объявляет — uint8 Val;
883 Если (Prop->GetValue(Val) == FPropertyAccess::Result::Success)
885   Возвращает Val == CheckMotion
887 Возвращает false
```

<a id="sym-1028472"></a>

## FPhysicsConstraintComponentDetails::FPhysicsConstraintComponentDetails

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 892 · function

```
FPhysicsConstraintComponentDetails::FPhysicsConstraintComponentDetails()
```

AST · строки 892–895

```
893 Инициализирует — : ChildTransformProxy(StaticCastSharedRef<FConstraintTransformCustomization>(FConstraintTransformCustomization::MakeInstance())) , ParentTransformProxy(StaticCastSharedRef<FConstraintTransformCustomization>(FConstraintTransformCustomization::MakeInstance()))
895 Пустое тело функции.
```

<a id="sym-1028473"></a>

## FPhysicsConstraintComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 897 · function

```
TSharedRef<IDetailCustomization> FPhysicsConstraintComponentDetails::MakeInstance()
```

AST · строки 897–900

```
899 Возвращает MakeShareable(new FPhysicsConstraintComponentDetails())
```

<a id="sym-1028474"></a>

## FPhysicsConstraintComponentDetails::AddConstraintProperties

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 902 · function

```
void FPhysicsConstraintComponentDetails::AddConstraintProperties(IDetailLayoutBuilder & DetailBuilder,TSharedPtr<IPropertyHandle> ConstraintInstance,TArray<TWeakObjectPtr<UObject>> & Objects)
```

AST · строки 902–976

```
904 Записывает в ChildPositionPropertyHandle значение ConstraintInstance->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintInstance, Pos1))
905 Записывает в ChildPriAxisPropertyHandle значение ConstraintInstance->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintInstance, PriAxis1))
906 Записывает в ChildSecAxisPropertyHandle значение ConstraintInstance->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintInstance, SecAxis1))
908 Записывает в ParentPositionPropertyHandle значение ConstraintInstance->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintInstance, Pos2))
909 Записывает в ParentPriAxisPropertyHandle значение ConstraintInstance->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintInstance, PriAxis2))
910 Записывает в ParentSecAxisPropertyHandle значение ConstraintInstance->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintInstance, SecAxis2))
912 Объявляет — IDetailCategoryBuilder& ConstraintCategory = DetailBuilder.EditCategory("Constraint");
914 Если (bInPhat)
917   Вызывает ConstraintCategory.HeaderContent( SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Text_Lambda([Objects]() { if (Objects.Num() > 0) { if (UPhysicsConstraintTemplate* Constraint = Cast<UPhysicsConstraintTemplate>(Objects[0].Get())) { FName CurrentProfileName = Constraint->GetCurrentConstraintProfileName(); if (CurrentProfileName != NAME_None) { if (Constraint->ContainsConstraintProfile(CurrentProfileName)) { return FText::Format(LOCTEXT("ProfileFormatAssigned", "Assigned to Profile: <RichTextBlock.Bold>{0}</>"), FText::FromName(CurrentProfileName)); } else { return FText::Format(LOCTEXT("ProfileFormatNotAssigned", "Not Assigned to Profile: <RichTextBlock.Bold>{0}</>"), FText::FromName(CurrentProfileName)); } } else { return LOCTEXT("ProfileFormatNone", "Current Profile: <RichTextBlock.Bold>None</>"); } } } return FText(); }) ])
956   Вызывает ConstraintCategory.AddProperty(ConstraintInstance->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintInstance, ConstraintBone1))).DisplayName(LOCTEXT("ConstraintChildBoneName", "Child Bone Name"))
957   Вызывает ConstraintCategory.AddProperty(ConstraintInstance->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintInstance, ConstraintBone2))).DisplayName(LOCTEXT("ConstraintParentBoneName", "Parent Bone Name"))
959   Объявляет — IDetailCategoryBuilder& ConstraintTransformsCat = DetailBuilder.EditCategory("ConstraintTransforms");
961   Вызывает AddConstraintFrameTransform(EConstraintFrame::Frame1, ConstraintTransformsCat, ConstraintInstance)
962   Вызывает AddConstraintFrameTransform(EConstraintFrame::Frame2, ConstraintTransformsCat, ConstraintInstance)
964   Вызывает UpdateTransformProxyDisplayRelativeToDefault(ConstraintInstance)
967   Вызывает ChildPositionPropertyHandle->MarkHiddenByCustomization()
968   Вызывает ParentPositionPropertyHandle->MarkHiddenByCustomization()
972 Вызывает ChildPriAxisPropertyHandle->MarkHiddenByCustomization()
973 Вызывает ChildSecAxisPropertyHandle->MarkHiddenByCustomization()
974 Вызывает ParentPriAxisPropertyHandle->MarkHiddenByCustomization()
975 Вызывает ParentSecAxisPropertyHandle->MarkHiddenByCustomization()
```

<a id="sym-1028475"></a>

## FPhysicsConstraintComponentDetails::AddConstraintProperties::__anond3fb7fc50602

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 927 · function

```
FPhysicsConstraintComponentDetails::AddConstraintProperties::__anond3fb7fc50602()
```

Лямбда AST · строки 927–952

```
926 Захват лямбды — [Objects]
928 Если (Objects.Num() > 0)
930   Если (UPhysicsConstraintTemplate* Constraint = Cast<UPhysicsConstraintTemplate>(Objects[0].Get()))
932     Объявляет — FName CurrentProfileName = Constraint->GetCurrentConstraintProfileName();
933     Если (CurrentProfileName != NAME_None)
935       Если (Constraint->ContainsConstraintProfile(CurrentProfileName))
937         Возвращает FText::Format(LOCTEXT("ProfileFormatAssigned", "Assigned to Profile: <RichTextBlock.Bold>{0}</>"), FText::FromName(CurrentProfileName))
939       Иначе
941         Возвращает FText::Format(LOCTEXT("ProfileFormatNotAssigned", "Not Assigned to Profile: <RichTextBlock.Bold>{0}</>"), FText::FromName(CurrentProfileName))
944     Иначе
946       Возвращает LOCTEXT("ProfileFormatNone", "Current Profile: <RichTextBlock.Bold>None</>")
951 Возвращает FText()
```

<a id="sym-1028476"></a>

## FPhysicsConstraintComponentDetails::MakeEditSpaceToggleButtonWidget

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 978 · function

```
TSharedRef<SWidget> FPhysicsConstraintComponentDetails::MakeEditSpaceToggleButtonWidget(TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle,const EConstraintTransformComponentFlags ComponentFlags)
```

AST · строки 978–1007

```
980 Объявляет — auto ToolTipTextLambda = [this, ComponentFlags]() { const FText FrameText = EnumHasAnyFlags(ComponentFlags, EConstraintTransformComponentFlags::AllChild) ? LOCTEXT("Child", "Child") : LOCTEXT("Parent", "Parent"); const FText ComponentText = EnumHasAnyFlags(ComponentFlags, EConstraintTransformComponentFlags::AllPosition) ? LOCTEXT("Position", "Position") : LOCTEXT("Rotation", "Rotation"); const FText LocalFrameText = FText::Format(LOCTEXT("LocalFrameDescription", "in the frame of the {0} bone"), FrameText); const FText SnapFrameText = LOCTEXT("SnapFrameDescription", "relative to the default (snapped) transforms"); const bool IsDisplayingRelativeToDefault = this->IsDisplayingConstraintTransformComponentRelativeToDefault(ComponentFlags); const FText CurrentFrameText = IsDisplayingRelativeToDefault ? SnapFrameText : LocalFrameText; const FText AlternativeFrameText = IsDisplayingRelativeToDefault ? LocalFrameText : SnapFrameText; return FText::Format(LOCTEXT("ToggleDisplayConstraintTransformComponentRelativeToDefault", "{0} transform {1} component displayed {2}. Click here to switch to displaying {3}. Hold Shift to change all."), FrameText, ComponentText, CurrentFrameText, AlternativeFrameText); };
994 Возвращает SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this, ConstraintInstancePropertyHandle, ComponentFlags]() { this->ToggleDisplayConstraintTransformComponentRelativeToDefault(ConstraintInstancePropertyHandle, ComponentFlags); return FReply::Handled(); }) .ButtonColorAndOpacity(FSlateColor::UseForeground()) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([this, ComponentFlags]() { return (IsDisplayingConstraintTransformComponentRelativeToDefault(ComponentFlags)) ? FAppStyle::GetBrush("Icons.Snap") : FAppStyle::GetBrush("Icons.Transform"); }) .ToolTipText_Lambda(ToolTipTextLambda) ]
```

<a id="sym-1028477"></a>

## FPhysicsConstraintComponentDetails::MakeEditSpaceToggleButtonWidget::__anond3fb7fc50702

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 981 · function

```
FPhysicsConstraintComponentDetails::MakeEditSpaceToggleButtonWidget::__anond3fb7fc50702()
```

Лямбда AST · строки 981–992

```
980 Захват лямбды — [this, ComponentFlags]
982 Объявляет — const FText FrameText = EnumHasAnyFlags(ComponentFlags, EConstraintTransformComponentFlags::AllChild) ? LOCTEXT("Child", "Child") : LOCTEXT("Parent", "Parent");
983 Объявляет — const FText ComponentText = EnumHasAnyFlags(ComponentFlags, EConstraintTransformComponentFlags::AllPosition) ? LOCTEXT("Position", "Position") : LOCTEXT("Rotation", "Rotation");
984 Объявляет — const FText LocalFrameText = FText::Format(LOCTEXT("LocalFrameDescription", "in the frame of the {0} bone"), FrameText);
985 Объявляет — const FText SnapFrameText = LOCTEXT("SnapFrameDescription", "relative to the default (snapped) transforms");
987 Объявляет — const bool IsDisplayingRelativeToDefault = this->IsDisplayingConstraintTransformComponentRelativeToDefault(ComponentFlags);
988 Объявляет — const FText CurrentFrameText = IsDisplayingRelativeToDefault ? SnapFrameText : LocalFrameText;
989 Объявляет — const FText AlternativeFrameText = IsDisplayingRelativeToDefault ? LocalFrameText : SnapFrameText;
991 Возвращает FText::Format(LOCTEXT("ToggleDisplayConstraintTransformComponentRelativeToDefault", "{0} transform {1} component displayed {2}. Click here to switch to displaying {3}. Hold Shift to change all."), FrameText, ComponentText, CurrentFrameText, AlternativeFrameText)
```

<a id="sym-1028478"></a>

## FPhysicsConstraintComponentDetails::MakeEditSpaceToggleButtonWidget::__anond3fb7fc50802

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 998 · function

```
FPhysicsConstraintComponentDetails::MakeEditSpaceToggleButtonWidget::__anond3fb7fc50802()
```

Лямбда AST · строки 998–998

```
998 Захват лямбды — [this, ConstraintInstancePropertyHandle, ComponentFlags]
998 Вызывает this->ToggleDisplayConstraintTransformComponentRelativeToDefault(ConstraintInstancePropertyHandle, ComponentFlags)
998 Возвращает FReply::Handled()
```

<a id="sym-1028479"></a>

## FPhysicsConstraintComponentDetails::MakeEditSpaceToggleButtonWidget::__anond3fb7fc50902

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1004 · function

```
FPhysicsConstraintComponentDetails::MakeEditSpaceToggleButtonWidget::__anond3fb7fc50902()
```

Лямбда AST · строки 1004–1004

```
1004 Захват лямбды — [this, ComponentFlags]
1004 Возвращает (IsDisplayingConstraintTransformComponentRelativeToDefault(ComponentFlags)) ? FAppStyle::GetBrush("Icons.Snap") : FAppStyle::GetBrush("Icons.Transform")
```

<a id="sym-1028480"></a>

## FPhysicsConstraintComponentDetails::AddConstraintFrameTransform

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1009 · function

```
void FPhysicsConstraintComponentDetails::AddConstraintFrameTransform(const EConstraintFrame::Type ConstraintFrameType,IDetailCategoryBuilder & ConstraintCat,TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle)
```

AST · строки 1009–1146

```
1011 Объявляет — TSharedPtr<FConstraintTransformCustomization> TransformProxy;
1012 Объявляет — TSharedPtr<IPropertyHandle> PositionPropertyHandle;
1013 Объявляет — TSharedPtr<IPropertyHandle> PriAxisPropertyHandle;
1014 Объявляет — TSharedPtr<IPropertyHandle> SecAxisPropertyHandle;
1015 Объявляет — EConstraintTransformComponentFlags PositionSnapFlag = EConstraintTransformComponentFlags::None;
1016 Объявляет — EConstraintTransformComponentFlags RotationSnapFlag = EConstraintTransformComponentFlags::None;
1017 Объявляет — FText KeyboardShortcutText;
1019 Если (ConstraintFrameType == EConstraintFrame::Frame1)
1021   Записывает в TransformProxy значение ChildTransformProxy
1022   Вызывает TransformProxy->SetFrameLabelText(LOCTEXT("Child", "Child"))
1023   Записывает в KeyboardShortcutText значение LOCTEXT("ShiftAlt", "[Shift + Alt]")
1024   Записывает в PositionPropertyHandle значение ChildPositionPropertyHandle
1025   Записывает в PriAxisPropertyHandle значение ChildPriAxisPropertyHandle
1026   Записывает в SecAxisPropertyHandle значение ChildSecAxisPropertyHandle
1027   Записывает в PositionSnapFlag значение EConstraintTransformComponentFlags::ChildPosition
1028   Записывает в RotationSnapFlag значение EConstraintTransformComponentFlags::ChildRotation
1031 Если (ConstraintFrameType == EConstraintFrame::Frame2)
1033   Записывает в TransformProxy значение ParentTransformProxy
1034   Вызывает TransformProxy->SetFrameLabelText(LOCTEXT("Parent", "Parent"))
1035   Записывает в KeyboardShortcutText значение LOCTEXT("Alt", "[Alt]")
1036   Записывает в PositionPropertyHandle значение ParentPositionPropertyHandle
1037   Записывает в PriAxisPropertyHandle значение ParentPriAxisPropertyHandle
1038   Записывает в SecAxisPropertyHandle значение ParentSecAxisPropertyHandle
1039   Записывает в PositionSnapFlag значение EConstraintTransformComponentFlags::ParentPosition
1040   Записывает в RotationSnapFlag значение EConstraintTransformComponentFlags::ParentRotation
1043 Объявляет — const EConstraintTransformComponentFlags SnapFlag = PositionSnapFlag | RotationSnapFlag;
1045 Если (TransformProxy && PositionPropertyHandle && PriAxisPropertyHandle && SecAxisPropertyHandle)
1048   Объявляет — TArray<TSharedPtr<IPropertyHandle>> TransformProxyPropertyHandleList;
1049   Вызывает TransformProxyPropertyHandleList.Add(ConstraintInstancePropertyHandle)
1051   Объявляет — FDetailWidgetRow& HeaderRow = ConstraintCat.AddCustomRow(TransformProxy->GetFrameLabelText());
1053   Операция — HeaderRow .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text(TransformProxy->GetFrameLabelText()) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .ColorAndOpacity(this, &FPhysicsConstraintComponentDetails::GetConstraintTransformColorAndOpacity, SnapFlag) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text(KeyboardShortcutText) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .ColorAndOpacity(this, &FPhysicsConstraintComponentDetails::GetConstraintTransformColorAndOpacity, SnapFlag) ] ]
1080   Вызывает HeaderRow.PropertyHandleList(TransformProxyPropertyHandleList)
1082   Вызывает HeaderRow.CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FPhysicsConstraintComponentDetails::OnCopyConstraintTransform, PositionPropertyHandle, PriAxisPropertyHandle, SecAxisPropertyHandle, TransformProxy)))
1083   Вызывает HeaderRow.PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FPhysicsConstraintComponentDetails::OnPasteConstraintTransform, PositionPropertyHandle, PriAxisPropertyHandle, SecAxisPropertyHandle, TransformProxy)))
1085   Если (HeaderRow.IsPasteFromTextBound())
1087     Вызывает HeaderRow.OnPasteFromTextDelegate.Pin()->AddSP(this, &FPhysicsConstraintComponentDetails::OnPasteConstraintTransformFromText, PositionPropertyHandle, PriAxisPropertyHandle, SecAxisPropertyHandle, TransformProxy)
1090   Вызывает HeaderRow.OverrideResetToDefault( FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FPhysicsConstraintComponentDetails::IsSnapConstraintTransformComponentVisible, SnapFlag), FResetToDefaultHandler::CreateSP(this, &FPhysicsConstraintComponentDetails::SnapConstraintTransformComponentsToDefault, SnapFlag) ))
1096   Вызывает PositionPropertyHandle->MarkHiddenByCustomization()
1097   Вызывает PriAxisPropertyHandle->MarkHiddenByCustomization()
1098   Вызывает SecAxisPropertyHandle->MarkHiddenByCustomization()
1100   Объявляет — TSharedRef<IPropertyHandle> PositionPropertyHandleRef = PositionPropertyHandle.ToSharedRef();
1101   Объявляет — TSharedRef<IPropertyHandle> PriAxisPropertyHandleRef = PriAxisPropertyHandle.ToSharedRef();
1102   Объявляет — TSharedRef<IPropertyHandle> SecAxisPropertyHandleRef = SecAxisPropertyHandle.ToSharedRef();
1107   Объявляет — FDetailWidgetRow& ProxyRow = ConstraintCat.AddCustomRow(LOCTEXT("ConstraintPositionProxy", "ConstraintPositionProxy"));
1110   Вызывает ProxyRow.PropertyHandleList(TransformProxyPropertyHandleList)
1113   Вызывает TransformProxy->MakePositionRow(PositionPropertyHandleRef, ProxyRow, MakeEditSpaceToggleButtonWidget(ConstraintInstancePropertyHandle, PositionSnapFlag))
1116   Вызывает ProxyRow.OverrideResetToDefault( FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FPhysicsConstraintComponentDetails::IsSnapConstraintTransformComponentVisible, PositionSnapFlag), FResetToDefaultHandler::CreateSP(this, &FPhysicsConstraintComponentDetails::SnapConstraintTransformComponentsToDefault, PositionSnapFlag) ))
1122   Вызывает ProxyRow.IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsConstraintTransformComponentEnabled, SnapFlag)))
1128   Объявляет — FDetailWidgetRow& ProxyRow = ConstraintCat.AddCustomRow(LOCTEXT("ConstraintTransformProxy", "ConstraintTransformProxy"));
1131   Вызывает ProxyRow.PropertyHandleList(TransformProxyPropertyHandleList)
1134   Вызывает TransformProxy->MakeRotationRow(PriAxisPropertyHandleRef, SecAxisPropertyHandleRef, ProxyRow, MakeEditSpaceToggleButtonWidget(ConstraintInstancePropertyHandle, RotationSnapFlag))
1137   Вызывает ProxyRow.OverrideResetToDefault( FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FPhysicsConstraintComponentDetails::IsSnapConstraintTransformComponentVisible, RotationSnapFlag), FResetToDefaultHandler::CreateSP(this, &FPhysicsConstraintComponentDetails::SnapConstraintTransformComponentsToDefault, RotationSnapFlag) ))
1143   Вызывает ProxyRow.IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsConstraintTransformComponentEnabled, SnapFlag)))
```

<a id="sym-1028481"></a>

## FPhysicsConstraintComponentDetails::SnapConstraintTransformComponentsToDefault

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1148 · function

```
void FPhysicsConstraintComponentDetails::SnapConstraintTransformComponentsToDefault(TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle,const EConstraintTransformComponentFlags SnapFlags)
```

AST · строки 1148–1157

```
1150 Если (ParentPhysicsAsset)
1152   Если (FConstraintInstance* const ConstraintInstance = GetConstraintInstance())
1154     Вызывает ConstraintInstance->SnapTransformsToDefault(SnapFlags, ParentPhysicsAsset)
```

<a id="sym-1028482"></a>

## FPhysicsConstraintComponentDetails::IsSnapConstraintTransformComponentVisible

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1159 · function

```
bool FPhysicsConstraintComponentDetails::IsSnapConstraintTransformComponentVisible(TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle,const EConstraintTransformComponentFlags SnapFlags)
```

AST · строки 1159–1187

```
1161 Объявляет — bool Result = false;
1163 Объявляет — const FTransform ParentTransform = ParentTransformProxy->GetDefaultTransform();
1164 Объявляет — const FTransform ChildTransform = ChildTransformProxy->GetDefaultTransform();
1166 Если (EnumHasAnyFlags(SnapFlags, EConstraintTransformComponentFlags::ChildPosition))
1168   Обновляет Result операцией |= с !IsChildPropertyNearlyEqual< FVector >(ConstraintInstancePropertyHandle, GET_MEMBER_NAME_CHECKED(FConstraintInstance, Pos1), ChildTransform.GetLocation())
1171 Если (EnumHasAnyFlags(SnapFlags, EConstraintTransformComponentFlags::ChildRotation))
1173   Обновляет Result операцией |= с !(IsChildPropertyNearlyEqual< FVector >(ConstraintInstancePropertyHandle, GET_MEMBER_NAME_CHECKED(FConstraintInstance, PriAxis1), ChildTransform.GetUnitAxis(EAxis::X)) && IsChildPropertyNearlyEqual< FVector >(ConstraintInstancePropertyHandle, GET_MEMBER_NAME_CHECKED(FConstraintInstance, SecAxis1), ChildTransform.GetUnitAxis(EAxis::Y)))
1176 Если (EnumHasAnyFlags(SnapFlags, EConstraintTransformComponentFlags::ParentPosition))
1178   Обновляет Result операцией |= с !IsChildPropertyNearlyEqual< FVector >(ConstraintInstancePropertyHandle, GET_MEMBER_NAME_CHECKED(FConstraintInstance, Pos2), ParentTransform.GetLocation())
1181 Если (EnumHasAnyFlags(SnapFlags, EConstraintTransformComponentFlags::ParentRotation))
1183   Обновляет Result операцией |= с !(IsChildPropertyNearlyEqual< FVector >(ConstraintInstancePropertyHandle, GET_MEMBER_NAME_CHECKED(FConstraintInstance, PriAxis2), ParentTransform.GetUnitAxis(EAxis::X)) && IsChildPropertyNearlyEqual< FVector >(ConstraintInstancePropertyHandle, GET_MEMBER_NAME_CHECKED(FConstraintInstance, SecAxis2), ParentTransform.GetUnitAxis(EAxis::Y)))
1186 Возвращает Result
```

<a id="sym-1028483"></a>

## FPhysicsConstraintComponentDetails::ToggleDisplayConstraintTransformComponentRelativeToDefault

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1189 · function

```
void FPhysicsConstraintComponentDetails::ToggleDisplayConstraintTransformComponentRelativeToDefault(TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle,const EConstraintTransformComponentFlags ComponentFlags)
```

AST · строки 1189–1199

```
1191 Если (ParentPhysicsAsset)
1193   Объявляет — IPhysicsAssetRenderInterface& PhysicsAssetRenderInterface = IModularFeatures::Get().GetModularFeature<IPhysicsAssetRenderInterface>(IPhysicsAssetRenderInterface::GetModularFeatureName());
1194   Объявляет — const bool bCurrentState = IsDisplayingConstraintTransformComponentRelativeToDefault(ComponentFlags);
1195   Объявляет — const EConstraintTransformComponentFlags ComponentFlagsToModify = (FSlateApplication::Get().GetModifierKeys().IsShiftDown()) ? EConstraintTransformComponentFlags::All : ComponentFlags;
1196   Вызывает PhysicsAssetRenderInterface.SetDisplayConstraintTransformComponentRelativeToDefault(ParentPhysicsAsset, ComponentFlagsToModify, !bCurrentState)
1197   Вызывает UpdateTransformProxyDisplayRelativeToDefault(ConstraintInstancePropertyHandle)
```

<a id="sym-1028484"></a>

## FPhysicsConstraintComponentDetails::IsConstraintTransformComponentEnabled

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1201 · function

```
bool FPhysicsConstraintComponentDetails::IsConstraintTransformComponentEnabled(const EConstraintTransformComponentFlags ComponentFlags) const
```

AST · строки 1201–1212

```
1203 Если (ParentPhysicsAsset)
1205   Объявляет — IPhysicsAssetRenderInterface& PhysicsAssetRenderInterface = IModularFeatures::Get().GetModularFeature<IPhysicsAssetRenderInterface>(IPhysicsAssetRenderInterface::GetModularFeatureName());
1206   Объявляет — const EConstraintTransformComponentFlags ComponentManipulationFlags = PhysicsAssetRenderInterface.GetConstraintViewportManipulationFlags(ParentPhysicsAsset);
1208   Возвращает EnumHasAllFlags(ComponentManipulationFlags, ComponentFlags)
1211 Возвращает true
```

<a id="sym-1028485"></a>

## FPhysicsConstraintComponentDetails::GetConstraintTransformColorAndOpacity

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1214 · function

```
FSlateColor FPhysicsConstraintComponentDetails::GetConstraintTransformColorAndOpacity(const EConstraintTransformComponentFlags ComponentFlags) const
```

AST · строки 1214–1217

```
1216 Возвращает IsConstraintTransformComponentEnabled(ComponentFlags) ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()
```

<a id="sym-1028486"></a>

## FPhysicsConstraintComponentDetails::UpdateTransformProxyDisplayRelativeToDefault

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1219 · function

```
void FPhysicsConstraintComponentDetails::UpdateTransformProxyDisplayRelativeToDefault(TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle)
```

AST · строки 1219–1236

```
1221 Если (ParentPhysicsAsset)
1223   Объявляет — IPhysicsAssetRenderInterface& PhysicsAssetRenderInterface = IModularFeatures::Get().GetModularFeature<IPhysicsAssetRenderInterface>(IPhysicsAssetRenderInterface::GetModularFeatureName());
1225   Вызывает ChildTransformProxy->SetPositionDisplayRelativeToDefault(PhysicsAssetRenderInterface.IsDisplayingConstraintTransformComponentRelativeToDefault(ParentPhysicsAsset, EConstraintTransformComponentFlags::ChildPosition))
1226   Вызывает ChildTransformProxy->SetRotationDisplayRelativeToDefault(PhysicsAssetRenderInterface.IsDisplayingConstraintTransformComponentRelativeToDefault(ParentPhysicsAsset, EConstraintTransformComponentFlags::ChildRotation))
1227   Вызывает ParentTransformProxy->SetPositionDisplayRelativeToDefault(PhysicsAssetRenderInterface.IsDisplayingConstraintTransformComponentRelativeToDefault(ParentPhysicsAsset, EConstraintTransformComponentFlags::ParentPosition))
1228   Вызывает ParentTransformProxy->SetRotationDisplayRelativeToDefault(PhysicsAssetRenderInterface.IsDisplayingConstraintTransformComponentRelativeToDefault(ParentPhysicsAsset, EConstraintTransformComponentFlags::ParentRotation))
1230   Если (FConstraintInstance* const ConstraintInstance = GetConstraintInstance())
1232     Вызывает ChildTransformProxy->SetDefaultTransform(ConstraintInstance->CalculateDefaultChildTransform(), ChildPositionPropertyHandle, ChildPriAxisPropertyHandle, ChildSecAxisPropertyHandle)
1233     Вызывает ParentTransformProxy->SetDefaultTransform(ConstraintInstance->CalculateDefaultParentTransform(ParentPhysicsAsset), ParentPositionPropertyHandle, ParentPriAxisPropertyHandle, ParentSecAxisPropertyHandle)
```

<a id="sym-1028487"></a>

## FPhysicsConstraintComponentDetails::IsDisplayingConstraintTransformComponentRelativeToDefault

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1238 · function

```
bool FPhysicsConstraintComponentDetails::IsDisplayingConstraintTransformComponentRelativeToDefault(const EConstraintTransformComponentFlags ComponentFlags)
```

AST · строки 1238–1246

```
1240 Если (ParentPhysicsAsset)
1242   Возвращает IModularFeatures::Get().GetModularFeature<IPhysicsAssetRenderInterface>(IPhysicsAssetRenderInterface::GetModularFeatureName()).IsDisplayingConstraintTransformComponentRelativeToDefault(ParentPhysicsAsset, ComponentFlags)
1245 Возвращает false
```

<a id="sym-1028488"></a>

## FPhysicsConstraintComponentDetails::OnCopyConstraintTransform

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1248 · function

```
void FPhysicsConstraintComponentDetails::OnCopyConstraintTransform(TSharedPtr<IPropertyHandle> PositionPropertyHandle,TSharedPtr<IPropertyHandle> PriAxisPropertyHandle,TSharedPtr<IPropertyHandle> SecAxisPropertyHandle,TSharedPtr<FConstraintTransformCustomization> TransformProxy)
```

AST · строки 1248–1254

```
1250 Если (TransformProxy.IsValid())
1252   Вызывает TransformProxy->OnCopy(PositionPropertyHandle, PriAxisPropertyHandle, SecAxisPropertyHandle)
```

<a id="sym-1028489"></a>

## FPhysicsConstraintComponentDetails::OnPasteConstraintTransform

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1256 · function

```
void FPhysicsConstraintComponentDetails::OnPasteConstraintTransform(TSharedPtr<IPropertyHandle> PositionPropertyHandle,TSharedPtr<IPropertyHandle> PriAxisPropertyHandle,TSharedPtr<IPropertyHandle> SecAxisPropertyHandle,TSharedPtr<FConstraintTransformCustomization> TransformProxy)
```

AST · строки 1256–1262

```
1258 Объявляет — FString PastedText;
1259 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
1261 Вызывает PasteConstraintTransformFromText(TEXT(""), PastedText, PositionPropertyHandle, PriAxisPropertyHandle, SecAxisPropertyHandle, TransformProxy)
```

<a id="sym-1028490"></a>

## FPhysicsConstraintComponentDetails::OnPasteConstraintTransformFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1264 · function

```
void FPhysicsConstraintComponentDetails::OnPasteConstraintTransformFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,TSharedPtr<IPropertyHandle> PositionPropertyHandle,TSharedPtr<IPropertyHandle> PriAxisPropertyHandle,TSharedPtr<IPropertyHandle> SecAxisPropertyHandle,TSharedPtr<FConstraintTransformCustomization> TransformProxy)
```

AST · строки 1264–1277

```
1273 Если (TransformProxy.IsValid())
1275   Вызывает TransformProxy->OnPasteFromText(InTag, InText, InOperationId, PositionPropertyHandle, PriAxisPropertyHandle, SecAxisPropertyHandle)
```

<a id="sym-1028491"></a>

## FPhysicsConstraintComponentDetails::PasteConstraintTransformFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1279 · function

```
void FPhysicsConstraintComponentDetails::PasteConstraintTransformFromText(const FString & InTag,const FString & InText,TSharedPtr<IPropertyHandle> PositionPropertyHandle,TSharedPtr<IPropertyHandle> PriAxisPropertyHandle,TSharedPtr<IPropertyHandle> SecAxisPropertyHandle,TSharedPtr<FConstraintTransformCustomization> TransformProxy)
```

Передаёт управление OnPasteConstraintTransformFromText с аргументами InTag, InText, {}, PositionPropertyHandle, PriAxisPropertyHandle, SecAxisPropertyHandle, TransformProxy. Сам вызов записан как отдельная инструкция.

AST · строки 1279–1288

```
1287 Вызывает OnPasteConstraintTransformFromText(InTag, InText, {}, PositionPropertyHandle, PriAxisPropertyHandle, SecAxisPropertyHandle, TransformProxy)
```

<a id="sym-1028492"></a>

## FPhysicsConstraintComponentDetails::AddConstraintBehaviorProperties

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1290 · function

```
void FPhysicsConstraintComponentDetails::AddConstraintBehaviorProperties(IDetailLayoutBuilder & DetailBuilder,TSharedPtr<IPropertyHandle> ConstraintInstance,TSharedPtr<IPropertyHandle> ProfilePropertiesProperty)
```

AST · строки 1290–1329

```
1292 Объявляет — IDetailCategoryBuilder& ConstraintCat = DetailBuilder.EditCategory("Constraint Behavior");
1295 Вызывает ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, LinearLimit))->MarkHiddenByCustomization()
1296 Вызывает ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, ConeLimit))->MarkHiddenByCustomization()
1297 Вызывает ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, TwistLimit))->MarkHiddenByCustomization()
1298 Вызывает ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, LinearDrive))->MarkHiddenByCustomization()
1299 Вызывает ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, AngularDrive))->MarkHiddenByCustomization()
1300 Вызывает ProfilePropertiesProperty->MarkHiddenByCustomization()
1303 Вызывает ConstraintCat.AddProperty(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, bDisableCollision)))
1304 Вызывает ConstraintCat.AddProperty(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, bParentDominates)))
1306 Объявляет — IDetailGroup& ProjectionGroup = ConstraintCat.AddGroup("Projection", LOCTEXT("Projection", "Projection"), false, true);
1307 Вызывает ProjectionGroup.AddPropertyRow(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, bEnableProjection)).ToSharedRef())
1308 Вызывает ProjectionGroup.AddPropertyRow(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, ProjectionLinearTolerance)).ToSharedRef())
1309 Вызывает ProjectionGroup.AddPropertyRow(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, ProjectionAngularTolerance)).ToSharedRef())
1310 Вызывает ProjectionGroup.AddPropertyRow(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, ProjectionLinearAlpha)).ToSharedRef())
1311 Вызывает ProjectionGroup.AddPropertyRow(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, ProjectionAngularAlpha)).ToSharedRef())
1313 Объявляет — IDetailGroup& ShockPropGroup = ConstraintCat.AddGroup("ShockPropagation", LOCTEXT("ShockPropagation", "Shock Propagation"), false, false);
1314 Вызывает ShockPropGroup.AddPropertyRow(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, bEnableShockPropagation)).ToSharedRef())
1315 Вызывает ShockPropGroup.AddPropertyRow(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, ShockPropagationAlpha)).ToSharedRef())
1318 Объявляет — uint32 NumProfileProperties = 0;
1319 Вызывает ProfilePropertiesProperty->GetNumChildren(NumProfileProperties)
1321 Цикл — for (uint32 ProfileChildIdx = 0; ProfileChildIdx < NumProfileProperties; ++ProfileChildIdx)
1323   Объявляет — TSharedPtr<IPropertyHandle> ProfileChildProp = ProfilePropertiesProperty->GetChildHandle(ProfileChildIdx);
1324   Если (!ProfileChildProp->IsCustomized())
1326     Вызывает ConstraintCat.AddProperty(ProfileChildProp)
```

<a id="sym-1028493"></a>

## FPhysicsConstraintComponentDetails::AddLinearLimits

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1331 · function

```
void FPhysicsConstraintComponentDetails::AddLinearLimits(IDetailLayoutBuilder & DetailBuilder,TSharedPtr<IPropertyHandle> ConstraintInstance,TSharedPtr<IPropertyHandle> ProfilePropertiesProperty)
```

AST · строки 1331–1458

```
1333 Объявляет — IDetailCategoryBuilder& LinearLimitCat = DetailBuilder.EditCategory("Linear Limits");
1334 Объявляет — TSharedPtr<IPropertyHandle> LinearConstraintProperty = ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, LinearLimit));
1336 Объявляет — TSharedPtr<IPropertyHandle> LinearXMotionProperty = LinearConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearConstraint, XMotion));
1337 Объявляет — TSharedPtr<IPropertyHandle> LinearYMotionProperty = LinearConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearConstraint, YMotion));
1338 Объявляет — TSharedPtr<IPropertyHandle> LinearZMotionProperty = LinearConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearConstraint, ZMotion));
1340 Объявляет — TArray<TSharedPtr<FString>> LinearLimitOptionNames;
1341 Объявляет — TArray<FText> LinearLimitOptionTooltips;
1342 Объявляет — TArray<bool> LinearLimitOptionRestrictItems;
1344 Объявляет — const int32 ExpectedLinearLimitOptionCount = 3;
1345 Вызывает LinearXMotionProperty->GeneratePossibleValues(LinearLimitOptionNames, LinearLimitOptionTooltips, LinearLimitOptionRestrictItems)
1346 Вызывает checkf(LinearLimitOptionNames.Num() == ExpectedLinearLimitOptionCount && LinearLimitOptionTooltips.Num() == ExpectedLinearLimitOptionCount && LinearLimitOptionRestrictItems.Num() == ExpectedLinearLimitOptionCount, TEXT("It seems the number of enum entries in ELinearConstraintMotion has changed. This must be handled here as well. "))
1352 Объявляет — uint8 LinearLimitEnum[LCM_MAX] = { LCM_Free, LCM_Limited, LCM_Locked };
1353 Объявляет — TSharedPtr<IPropertyHandle> LinearLimitProperties[] = { LinearXMotionProperty, LinearYMotionProperty, LinearZMotionProperty };
1356 Цикл — for (int32 PropertyIdx = 0; PropertyIdx < 3; ++PropertyIdx)
1358   Объявляет — TSharedPtr<IPropertyHandle> CurProperty = LinearLimitProperties[PropertyIdx];
1360   Операция — LinearLimitCat.AddProperty(CurProperty).CustomWidget() .NameContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(CurProperty->GetPropertyDisplayName()) .ToolTipText(CurProperty->GetToolTipText()) ] .ValueContent() .MinDesiredWidth(125.0f * 3.0f) .MaxDesiredWidth(125.0f * 3.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked(this, &FPhysicsConstraintComponentDetails::IsLimitRadioChecked, CurProperty, LinearLimitEnum[0]) .OnCheckStateChanged(this, &FPhysicsConstraintComponentDetails::OnLimitRadioChanged, CurProperty, LinearLimitEnum[0]) .ToolTipText(LinearLimitOptionTooltips[0]) [ SNew(STextBlock) .Text(FText::FromString(*LinearLimitOptionNames[0].Get())) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(5, 0, 0, 0) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked(this, &FPhysicsConstraintComponentDetails::IsLimitRadioChecked, CurProperty, LinearLimitEnum[1]) .OnCheckStateChanged(this, &FPhysicsConstraintComponentDetails::OnLimitRadioChanged, CurProperty, LinearLimitEnum[1]) .ToolTipText(LinearLimitOptionTooltips[1]) [ SNew(STextBlock) .Text(FText::FromString(*LinearLimitOptionNames[1].Get())) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(5, 0, 0, 0) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked(this, &FPhysicsConstraintComponentDetails::IsLimitRadioChecked, CurProperty, LinearLimitEnum[2]) .OnCheckStateChanged(this, &FPhysicsConstraintComponentDetails::OnLimitRadioChanged, CurProperty, LinearLimitEnum[2]) .ToolTipText(LinearLimitOptionTooltips[2]) [ SNew(STextBlock) .Text(FText::FromString(*LinearLimitOptionNames[2].Get())) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
1423 Объявляет — auto IsLinearMotionLimited = [LinearXMotionProperty, LinearYMotionProperty, LinearZMotionProperty]() { uint8 XMotion, YMotion, ZMotion; if (LinearXMotionProperty->GetValue(XMotion) == FPropertyAccess::Result::Success && LinearYMotionProperty->GetValue(YMotion) == FPropertyAccess::Result::Success && LinearZMotionProperty->GetValue(ZMotion) == FPropertyAccess::Result::Success) { return XMotion == LCM_Limited || YMotion == LCM_Limited || ZMotion == LCM_Limited; } return false; };
1436 Объявляет — TSharedPtr<IPropertyHandle> SoftProperty = LinearConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearConstraint, bSoftConstraint));
1438 Объявляет — auto IsRestitutionEnabled = [IsLinearMotionLimited, SoftProperty]() { return !ConstraintDetails::GetBoolProperty(SoftProperty) && IsLinearMotionLimited(); };
1443 Вызывает LinearLimitCat.AddProperty(LinearConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearConstraint, Limit))).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(IsLinearMotionLimited)))
1444 Вызывает LinearLimitCat.AddProperty(ConstraintInstance->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintInstance, bScaleLinearLimits))).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(IsLinearMotionLimited)))
1445 Вызывает LinearLimitCat.AddProperty(LinearConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearConstraint, bSoftConstraint))).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(IsLinearMotionLimited)))
1446 Вызывает LinearLimitCat.AddProperty(LinearConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearConstraint, Stiffness))).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(IsLinearMotionLimited)))
1447 Вызывает LinearLimitCat.AddProperty(LinearConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearConstraint, Damping))).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(IsLinearMotionLimited)))
1448 Вызывает LinearLimitCat.AddProperty(LinearConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearConstraint, Restitution))).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(IsRestitutionEnabled)))
1449 Вызывает LinearLimitCat.AddProperty(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, bLinearBreakable)))
1450 Вызывает LinearLimitCat.AddProperty(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, LinearBreakThreshold)))
1452 Вызывает LinearLimitCat.AddProperty(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, bLinearPlasticity)).ToSharedRef())
1453 Вызывает LinearLimitCat.AddProperty(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, LinearPlasticityType)).ToSharedRef())
1454 Вызывает LinearLimitCat.AddProperty(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, LinearPlasticityThreshold)).ToSharedRef())
1457 Вызывает LinearLimitCat.AddProperty(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, ContactTransferScale)).ToSharedRef())
```

<a id="sym-1028494"></a>

## FPhysicsConstraintComponentDetails::AddLinearLimits::__anond3fb7fc50a02

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1424 · function

```
FPhysicsConstraintComponentDetails::AddLinearLimits::__anond3fb7fc50a02()
```

Лямбда AST · строки 1424–1434

```
1423 Захват лямбды — [LinearXMotionProperty, LinearYMotionProperty, LinearZMotionProperty]
1425 Объявляет — uint8 XMotion, YMotion, ZMotion;
1426 Если (LinearXMotionProperty->GetValue(XMotion) == FPropertyAccess::Result::Success && LinearYMotionProperty->GetValue(YMotion) == FPropertyAccess::Result::Success && LinearZMotionProperty->GetValue(ZMotion) == FPropertyAccess::Result::Success)
1430   Возвращает XMotion == LCM_Limited || YMotion == LCM_Limited || ZMotion == LCM_Limited
1433 Возвращает false
```

<a id="sym-1028495"></a>

## FPhysicsConstraintComponentDetails::AddLinearLimits::__anond3fb7fc50b02

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1439 · function

```
FPhysicsConstraintComponentDetails::AddLinearLimits::__anond3fb7fc50b02()
```

Лямбда AST · строки 1439–1441

```
1438 Захват лямбды — [IsLinearMotionLimited, SoftProperty]
1440 Возвращает !ConstraintDetails::GetBoolProperty(SoftProperty) && IsLinearMotionLimited()
```

<a id="sym-1028496"></a>

## FPhysicsConstraintComponentDetails::AddAngularLimits

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1462 · function

```
void FPhysicsConstraintComponentDetails::AddAngularLimits(IDetailLayoutBuilder & DetailBuilder,TSharedPtr<IPropertyHandle> ConstraintInstance,TSharedPtr<IPropertyHandle> ProfilePropertiesProperty)
```

AST · строки 1462–1607

```
1464 Объявляет — IDetailCategoryBuilder& AngularLimitCat = DetailBuilder.EditCategory("Angular Limits");
1466 Объявляет — TSharedPtr<IPropertyHandle> ConeConstraintProperty = ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, ConeLimit));
1467 Объявляет — TSharedPtr<IPropertyHandle> TwistConstraintProperty = ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, TwistLimit));
1469 Записывает в AngularSwing1MotionProperty значение ConeConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConeConstraint, Swing1Motion))
1470 Записывает в AngularSwing2MotionProperty значение ConeConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConeConstraint, Swing2Motion))
1471 Записывает в AngularTwistMotionProperty значение TwistConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTwistConstraint, TwistMotion))
1473 Объявляет — TArray<TSharedPtr<FString>> AngularLimitOptionNames;
1474 Объявляет — TArray<FText> AngularLimitOptionTooltips;
1475 Объявляет — TArray<bool> AngularLimitOptionRestrictItems;
1477 Объявляет — const int32 ExpectedAngularLimitOptionCount = 3;
1478 Вызывает AngularSwing1MotionProperty->GeneratePossibleValues(AngularLimitOptionNames, AngularLimitOptionTooltips, AngularLimitOptionRestrictItems)
1479 Вызывает checkf(AngularLimitOptionNames.Num() == ExpectedAngularLimitOptionCount && AngularLimitOptionTooltips.Num() == ExpectedAngularLimitOptionCount && AngularLimitOptionRestrictItems.Num() == ExpectedAngularLimitOptionCount, TEXT("It seems the number of enum entries in EAngularConstraintMotion has changed. This must be handled here as well. "))
1485 Объявляет — uint8 AngularLimitEnum[LCM_MAX] = { ACM_Free, LCM_Limited, LCM_Locked };
1486 Объявляет — TSharedPtr<IPropertyHandle> AngularLimitProperties[] = { AngularSwing1MotionProperty, AngularSwing2MotionProperty, AngularTwistMotionProperty };
1488 Объявляет — const FName AxisStyleNames[3] = { "PhysicsAssetEditor.RadioButtons.Red", "PhysicsAssetEditor.RadioButtons.Red", "PhysicsAssetEditor.RadioButtons.Green" };
1495 Цикл — for (int32 PropertyIdx = 0; PropertyIdx < 3; ++PropertyIdx)
1497   Объявляет — TSharedPtr<IPropertyHandle> CurProperty = AngularLimitProperties[PropertyIdx];
1499   Операция — AngularLimitCat.AddProperty(CurProperty).CustomWidget() .NameContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(CurProperty->GetPropertyDisplayName()) .ToolTipText(CurProperty->GetToolTipText()) ] .ValueContent() .MinDesiredWidth(125.0f * 3.0f) .MaxDesiredWidth(125.0f * 3.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SCheckBox) .Style(FAppStyle::Get(), AxisStyleNames[PropertyIdx]) .IsChecked(this, &FPhysicsConstraintComponentDetails::IsLimitRadioChecked, CurProperty, AngularLimitEnum[0]) .OnCheckStateChanged(this, &FPhysicsConstraintComponentDetails::OnLimitRadioChanged, CurProperty, AngularLimitEnum[0]) .ToolTipText(AngularLimitOptionTooltips[0]) [ SNew(STextBlock) .Text(FText::FromString(*AngularLimitOptionNames[0].Get())) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(5, 0, 0, 0) [ SNew(SCheckBox) .Style(FAppStyle::Get(), AxisStyleNames[PropertyIdx]) .IsChecked(this, &FPhysicsConstraintComponentDetails::IsLimitRadioChecked, CurProperty, AngularLimitEnum[1]) .OnCheckStateChanged(this, &FPhysicsConstraintComponentDetails::OnLimitRadioChanged, CurProperty, AngularLimitEnum[1]) .ToolTipText(AngularLimitOptionTooltips[1]) [ SNew(STextBlock) .Text(FText::FromString(*AngularLimitOptionNames[1].Get())) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(5, 0, 0, 0) [ SNew(SCheckBox) .Style(FAppStyle::Get(), AxisStyleNames[PropertyIdx]) .IsChecked(this, &FPhysicsConstraintComponentDetails::IsLimitRadioChecked, CurProperty, AngularLimitEnum[2]) .OnCheckStateChanged(this, &FPhysicsConstraintComponentDetails::OnLimitRadioChanged, CurProperty, AngularLimitEnum[2]) .ToolTipText(AngularLimitOptionTooltips[2]) [ SNew(STextBlock) .Text(FText::FromString(*AngularLimitOptionNames[2].Get())) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
1562 Вызывает AngularLimitCat.AddProperty(ConeConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConeConstraint, Swing1LimitDegrees)).ToSharedRef()).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsPropertyEnabled, EPropertyType::AngularSwing1Limit)))
1563 Вызывает AngularLimitCat.AddProperty(ConeConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConeConstraint, Swing2LimitDegrees)).ToSharedRef()).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsPropertyEnabled, EPropertyType::AngularSwing2Limit)))
1564 Вызывает AngularLimitCat.AddProperty(TwistConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTwistConstraint, TwistLimitDegrees)).ToSharedRef()).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsPropertyEnabled, EPropertyType::AngularTwistLimit)))
1566 Объявляет — TSharedPtr<IPropertyHandle> SoftSwingProperty = ConeConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConeConstraint, bSoftConstraint));
1567 Объявляет — auto SwingRestitutionEnabled = [this, SoftSwingProperty]() { return !ConstraintDetails::GetBoolProperty(SoftSwingProperty) && (IsPropertyEnabled(EPropertyType::AngularSwing1Limit) || IsPropertyEnabled(EPropertyType::AngularSwing2Limit)); };
1572 Объявляет — IDetailGroup& SwingGroup = AngularLimitCat.AddGroup("Swing Limits", LOCTEXT("SwingLimits", "Swing Limits"), true, true);
1574 Вызывает SwingGroup.AddPropertyRow(SoftSwingProperty.ToSharedRef()).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsPropertyEnabled, EPropertyType::AngularSwingLimit)))
1575 Вызывает SwingGroup.AddPropertyRow(ConeConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConeConstraint, Stiffness)).ToSharedRef()).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsPropertyEnabled, EPropertyType::AngularSwingLimit)))
1576 Вызывает SwingGroup.AddPropertyRow(ConeConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConeConstraint, Damping)).ToSharedRef()).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsPropertyEnabled, EPropertyType::AngularSwingLimit)))
1577 Вызывает SwingGroup.AddPropertyRow(ConeConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConeConstraint, Restitution)).ToSharedRef()).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(SwingRestitutionEnabled)))
1579 Объявляет — TSharedPtr<IPropertyHandle> SoftTwistProperty = TwistConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTwistConstraint, bSoftConstraint));
1580 Объявляет — auto TwistRestitutionEnabled = [this, SoftTwistProperty]() { return !ConstraintDetails::GetBoolProperty(SoftTwistProperty) && IsPropertyEnabled(EPropertyType::AngularTwistLimit); };
1585 Объявляет — IDetailGroup& TwistGroup = AngularLimitCat.AddGroup("Twist Limits", LOCTEXT("TwistLimits", "Twist Limits"), true, true);
1587 Вызывает TwistGroup.AddPropertyRow(SoftTwistProperty.ToSharedRef()).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsPropertyEnabled, EPropertyType::AngularTwistLimit)))
1588 Вызывает TwistGroup.AddPropertyRow(TwistConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTwistConstraint, Stiffness)).ToSharedRef()).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsPropertyEnabled, EPropertyType::AngularTwistLimit)))
1589 Вызывает TwistGroup.AddPropertyRow(TwistConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTwistConstraint, Damping)).ToSharedRef()).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsPropertyEnabled, EPropertyType::AngularTwistLimit)))
1590 Вызывает TwistGroup.AddPropertyRow(TwistConstraintProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTwistConstraint, Restitution)).ToSharedRef()).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(TwistRestitutionEnabled)))
1592 Если (bInPhat == false)
1594   Вызывает AngularLimitCat.AddProperty(ConstraintInstance->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintInstance, AngularRotationOffset)).ToSharedRef())
1596 Иначе
1598   Вызывает AngularLimitCat.AddProperty(ConstraintInstance->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintInstance, AngularRotationOffset)).ToSharedRef()) .Visibility(EVisibility::Collapsed)
1602 Вызывает AngularLimitCat.AddProperty(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, bAngularBreakable)).ToSharedRef())
1603 Вызывает AngularLimitCat.AddProperty(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, AngularBreakThreshold)).ToSharedRef())
1604 Вызывает AngularLimitCat.AddProperty(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, bAngularPlasticity)).ToSharedRef())
1605 Вызывает AngularLimitCat.AddProperty(ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, AngularPlasticityThreshold)).ToSharedRef())
```

<a id="sym-1028497"></a>

## FPhysicsConstraintComponentDetails::AddAngularLimits::__anond3fb7fc50c02

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1568 · function

```
FPhysicsConstraintComponentDetails::AddAngularLimits::__anond3fb7fc50c02()
```

Лямбда AST · строки 1568–1570

```
1567 Захват лямбды — [this, SoftSwingProperty]
1569 Возвращает !ConstraintDetails::GetBoolProperty(SoftSwingProperty) && (IsPropertyEnabled(EPropertyType::AngularSwing1Limit) || IsPropertyEnabled(EPropertyType::AngularSwing2Limit))
```

<a id="sym-1028498"></a>

## FPhysicsConstraintComponentDetails::AddAngularLimits::__anond3fb7fc50d02

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1581 · function

```
FPhysicsConstraintComponentDetails::AddAngularLimits::__anond3fb7fc50d02()
```

Лямбда AST · строки 1581–1583

```
1580 Захват лямбды — [this, SoftTwistProperty]
1582 Возвращает !ConstraintDetails::GetBoolProperty(SoftTwistProperty) && IsPropertyEnabled(EPropertyType::AngularTwistLimit)
```

<a id="sym-1028499"></a>

## FPhysicsConstraintComponentDetails::AddLinearDrive

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1609 · function

```
void FPhysicsConstraintComponentDetails::AddLinearDrive(IDetailLayoutBuilder & DetailBuilder,TSharedPtr<IPropertyHandle> ConstraintInstance,TSharedPtr<IPropertyHandle> ProfilePropertiesProperty)
```

AST · строки 1609–1750

```
1611 Объявляет — IDetailCategoryBuilder& LinearMotorCat = DetailBuilder.EditCategory("LinearMotor");
1613 Объявляет — TSharedPtr<IPropertyHandle> LinearDriveProperty = ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, LinearDrive));
1615 Объявляет — TSharedPtr<IPropertyHandle> AccelerationModeProperty = ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearDriveConstraint, bAccelerationMode));
1616 Вызывает LinearMotorCat.AddProperty(AccelerationModeProperty)
1618 Объявляет — IDetailGroup& PositionGroup = LinearMotorCat.AddGroup("Linear Position Drive", LOCTEXT("LinearPositionDrive", "Linear Position Drive"), false, true);
1620 Объявляет — TSharedRef<IPropertyHandle> LinearPositionTargetProperty = LinearDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearDriveConstraint, PositionTarget)).ToSharedRef();
1622 Объявляет — TSharedPtr<IPropertyHandle> XDriveProperty = LinearDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearDriveConstraint, XDrive));
1623 Объявляет — TSharedPtr<IPropertyHandle> YDriveProperty = LinearDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearDriveConstraint, YDrive));
1624 Объявляет — TSharedPtr<IPropertyHandle> ZDriveProperty = LinearDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearDriveConstraint, ZDrive));
1626 Записывает в LinearXPositionDriveProperty значение XDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnablePositionDrive))
1627 Записывает в LinearYPositionDriveProperty значение YDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnablePositionDrive))
1628 Записывает в LinearZPositionDriveProperty значение ZDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnablePositionDrive))
1630 Объявляет — TSharedRef<SWidget> LinearPositionXWidget = ConstraintDetails::JoinPropertyWidgets(LinearPositionTargetProperty, FName("X"), XDriveProperty, GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnablePositionDrive), LinearXPositionDriveProperty);
1631 Объявляет — TSharedRef<SWidget> LinearPositionYWidget = ConstraintDetails::JoinPropertyWidgets(LinearPositionTargetProperty, FName("Y"), YDriveProperty, GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnablePositionDrive), LinearYPositionDriveProperty);
1632 Объявляет — TSharedRef<SWidget> LinearPositionZWidget = ConstraintDetails::JoinPropertyWidgets(LinearPositionTargetProperty, FName("Z"), ZDriveProperty, GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnablePositionDrive), LinearZPositionDriveProperty);
1635 Объявляет — FDetailWidgetRow& LinearPositionTargetWidget = PositionGroup.HeaderProperty(LinearPositionTargetProperty).CustomWidget() .NameContent() [ LinearPositionTargetProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125 * 3 + 18 * 3) .MaxDesiredWidth(125 * 3 + 18 * 3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ LinearPositionXWidget ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) [ LinearPositionYWidget ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) [ LinearPositionZWidget ] ];
1662 Объявляет — TSharedPtr<IPropertyHandle> StiffnessXProperty = XDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, Stiffness));
1663 Объявляет — TSharedRef<SWidget> StiffnessWidget = ConstraintDetails::CreateTriFloatWidget(StiffnessXProperty, YDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, Stiffness)), ZDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, Stiffness)), LOCTEXT("EditStrength", "Edit Strength"));
1664 Вызывает StiffnessWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsPropertyEnabled, EPropertyType::LinearPositionDrive)))
1666 Операция — PositionGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("Strength", "Strength")) .Font(IDetailLayoutBuilder::GetDetailFont()).ToolTipText(StiffnessXProperty->GetToolTipText()) ] .ValueContent() [ StiffnessWidget ]
1680 Объявляет — IDetailGroup& VelocityGroup = LinearMotorCat.AddGroup("Linear Velocity Drive", LOCTEXT("LinearVelocityDrive", "Linear Velocity Drive"), false, true);
1682 Объявляет — TSharedRef<IPropertyHandle> LinearVelocityTargetProperty = LinearDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLinearDriveConstraint, VelocityTarget)).ToSharedRef();
1684 Записывает в LinearXVelocityDriveProperty значение XDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnableVelocityDrive))
1685 Записывает в LinearYVelocityDriveProperty значение YDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnableVelocityDrive))
1686 Записывает в LinearZVelocityDriveProperty значение ZDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnableVelocityDrive))
1688 Объявляет — TSharedRef<SWidget> LinearVelocityXWidget = ConstraintDetails::JoinPropertyWidgets(LinearVelocityTargetProperty, FName("X"), XDriveProperty, GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnableVelocityDrive), LinearXVelocityDriveProperty);
1689 Объявляет — TSharedRef<SWidget> LinearVelocityYWidget = ConstraintDetails::JoinPropertyWidgets(LinearVelocityTargetProperty, FName("Y"), YDriveProperty, GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnableVelocityDrive), LinearYVelocityDriveProperty);
1690 Объявляет — TSharedRef<SWidget> LinearVelocityZWidget = ConstraintDetails::JoinPropertyWidgets(LinearVelocityTargetProperty, FName("Z"), ZDriveProperty, GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnableVelocityDrive), LinearZVelocityDriveProperty);
1692 Объявляет — FDetailWidgetRow& LinearVelocityTargetWidget = VelocityGroup.HeaderProperty(LinearVelocityTargetProperty).CustomWidget(true);
1693 Операция — LinearVelocityTargetWidget.NameContent() [ LinearVelocityTargetProperty->CreatePropertyNameWidget() ]
1698 Операция — LinearVelocityTargetWidget.ValueContent() .MinDesiredWidth(125 * 3 + 18 * 3) .MaxDesiredWidth(125 * 3 + 18 * 3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ LinearVelocityXWidget ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) [ LinearVelocityYWidget ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) [ LinearVelocityZWidget ] ]
1720 Объявляет — TSharedPtr<IPropertyHandle> XDampingProperty = XDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, Damping));
1721 Объявляет — TSharedRef<SWidget> DampingWidget = ConstraintDetails::CreateTriFloatWidget(XDampingProperty, YDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, Damping)), ZDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, Damping)), LOCTEXT("EditStrength", "Edit Strength"));
1722 Вызывает DampingWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsPropertyEnabled, EPropertyType::LinearVelocityDrive)))
1724 Операция — VelocityGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("Damping", "Damping")) .Font(IDetailLayoutBuilder::GetDetailFont()).ToolTipText(XDampingProperty->GetToolTipText()) ] .ValueContent() [ DampingWidget ]
1737 Объявляет — TSharedPtr<IPropertyHandle> MaxForceProperty = XDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, MaxForce));
1738 Объявляет — TSharedRef<SWidget> MaxForceWidget = ConstraintDetails::CreateTriFloatWidget(MaxForceProperty, YDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, MaxForce)), ZDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, MaxForce)), LOCTEXT("EditMaxForce", "Edit Max Force"));
1739 Вызывает MaxForceWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPhysicsConstraintComponentDetails::IsPropertyEnabled, EPropertyType::LinearDrive)))
1741 Операция — LinearMotorCat.AddCustomRow(LOCTEXT("MaxForce", "Max Force"), true) .NameContent() [ MaxForceProperty->CreatePropertyNameWidget() ] .ValueContent() [ MaxForceWidget ]
```

<a id="sym-1028500"></a>

## FPhysicsConstraintComponentDetails::AddAngularDrive

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1752 · function

```
void FPhysicsConstraintComponentDetails::AddAngularDrive(IDetailLayoutBuilder & DetailBuilder,TSharedPtr<IPropertyHandle> ConstraintInstance,TSharedPtr<IPropertyHandle> ProfilePropertiesProperty)
```

AST · строки 1752–1995

```
1754 Объявляет — IDetailCategoryBuilder& AngularMotorCat = DetailBuilder.EditCategory("AngularMotor");
1756 Объявляет — TSharedPtr<IPropertyHandle> AngularDriveProperty = ProfilePropertiesProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintProfileProperties, AngularDrive));
1757 Объявляет — TSharedPtr<IPropertyHandle> AngularDriveModeProperty = AngularDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAngularDriveConstraint, AngularDriveMode));
1759 Объявляет — TSharedPtr<IPropertyHandle> AccelerationModeProperty = AngularDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAngularDriveConstraint, bAccelerationMode));
1760 Объявляет — TSharedPtr<IPropertyHandle> LimitViolationResponseProperty = AngularDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAngularDriveConstraint, LimitViolationResponse));
1761 Объявляет — TSharedPtr<IPropertyHandle> SlerpDriveProperty = AngularDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAngularDriveConstraint, SlerpDrive));
1762 Объявляет — TSharedPtr<IPropertyHandle> SwingDriveProperty = AngularDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAngularDriveConstraint, SwingDrive));
1763 Объявляет — TSharedPtr<IPropertyHandle> TwistDriveProperty = AngularDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAngularDriveConstraint, TwistDrive));
1765 Объявляет — TSharedPtr<IPropertyHandle> SlerpPositionDriveProperty = SlerpDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnablePositionDrive));
1766 Объявляет — TSharedPtr<IPropertyHandle> SlerpVelocityDriveProperty = SlerpDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnableVelocityDrive));
1767 Объявляет — TSharedPtr<IPropertyHandle> SwingPositionDriveProperty = SwingDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnablePositionDrive));
1768 Объявляет — TSharedPtr<IPropertyHandle> SwingVelocityDriveProperty = SwingDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnableVelocityDrive));
1769 Объявляет — TSharedPtr<IPropertyHandle> TwistPositionDriveProperty = TwistDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnablePositionDrive));
1770 Объявляет — TSharedPtr<IPropertyHandle> TwistVelocityDriveProperty = TwistDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, bEnableVelocityDrive));
1772 Объявляет — auto IsAngularMode = [AngularDriveModeProperty](EAngularDriveMode::Type CheckMode) { uint8 DriveMode; if (AngularDriveModeProperty->GetValue(DriveMode) == FPropertyAccess::Result::Success) { return DriveMode == CheckMode; } return false; };
1782 Объявляет — auto EligibleForSLERP = [this, IsAngularMode]() { return IsAngularMode(EAngularDriveMode::SLERP) && !ConstraintDetails::IsAngularPropertyEqual(AngularSwing1MotionProperty, ACM_Locked) && !ConstraintDetails::IsAngularPropertyEqual(AngularSwing2MotionProperty, ACM_Locked) && !ConstraintDetails::IsAngularPropertyEqual(AngularTwistMotionProperty, ACM_Locked); };
1787 Объявляет — auto EligibleForTwistAndSwing = [IsAngularMode]() { return IsAngularMode(EAngularDriveMode::TwistAndSwing); };
1792 Объявляет — auto OrientationEnabled = [EligibleForSLERP, EligibleForTwistAndSwing, TwistPositionDriveProperty, SwingPositionDriveProperty, SlerpPositionDriveProperty]() { if(EligibleForSLERP()) { return ConstraintDetails::GetBoolProperty(SlerpPositionDriveProperty); } else if(EligibleForTwistAndSwing()) { return ConstraintDetails::GetBoolProperty(TwistPositionDriveProperty) || ConstraintDetails::GetBoolProperty(SwingPositionDriveProperty); } return false; };
1805 Объявляет — auto VelocityEnabled = [EligibleForSLERP, EligibleForTwistAndSwing, TwistVelocityDriveProperty, SwingVelocityDriveProperty, SlerpVelocityDriveProperty]() { if (EligibleForSLERP()) { return ConstraintDetails::GetBoolProperty(SlerpVelocityDriveProperty); } else if (EligibleForTwistAndSwing()) { return ConstraintDetails::GetBoolProperty(TwistVelocityDriveProperty) || ConstraintDetails::GetBoolProperty(SwingVelocityDriveProperty); } return false; };
1819 Объявляет — auto VelocityOrOrientationEnabled = [VelocityEnabled, OrientationEnabled]() { return VelocityEnabled() || OrientationEnabled(); };
1824 Вызывает AngularMotorCat.AddProperty(AngularDriveModeProperty)
1825 Вызывает AngularMotorCat.AddProperty(AccelerationModeProperty)
1826 Вызывает AngularMotorCat.AddProperty(LimitViolationResponseProperty)
1828 Объявляет — IDetailGroup& OrientationGroup = AngularMotorCat.AddGroup("Orientation Drive", LOCTEXT("OrientrationDrive", "Orientation Drive"), false, true);
1829 Вызывает OrientationGroup.HeaderProperty(AngularDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAngularDriveConstraint, OrientationTarget)).ToSharedRef()).DisplayName(LOCTEXT("TargetOrientation", "Target Orientation")).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(OrientationEnabled)))
1832 Объявляет — TSharedRef<SWidget> SlerpPositionWidget = SlerpPositionDriveProperty->CreatePropertyValueWidget();
1833 Объявляет — TSharedRef<SWidget> SlerpVelocityWidget = SlerpVelocityDriveProperty->CreatePropertyValueWidget();
1834 Вызывает SlerpPositionWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(EligibleForSLERP)))
1835 Вызывает SlerpVelocityWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(EligibleForSLERP)))
1837 Объявляет — TSharedRef<SWidget> TwistPositionWidget = TwistPositionDriveProperty->CreatePropertyValueWidget();
1838 Объявляет — TSharedRef<SWidget> TwistVelocityWidget = TwistVelocityDriveProperty->CreatePropertyValueWidget();
1839 Вызывает TwistPositionWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(EligibleForTwistAndSwing)))
1840 Вызывает TwistVelocityWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(EligibleForTwistAndSwing)))
1842 Объявляет — TSharedRef<SWidget> SwingPositionWidget = SwingPositionDriveProperty->CreatePropertyValueWidget();
1843 Объявляет — TSharedRef<SWidget> SwingVelocityWidget = SwingVelocityDriveProperty->CreatePropertyValueWidget();
1844 Вызывает SwingPositionWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(EligibleForTwistAndSwing)))
1845 Вызывает SwingVelocityWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(EligibleForTwistAndSwing)))
1847 Операция — OrientationGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("TwistSwingSlerpDrive", "Drives")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125 * 3 + 18 * 3) .MaxDesiredWidth(125 * 3 + 18 * 3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SlerpDriveProperty->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() [ SlerpPositionWidget ] ] + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ TwistDriveProperty->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() [ TwistPositionWidget ] ] + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SwingDriveProperty->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() [ SwingPositionWidget ] ] ]
1897 Объявляет — TSharedPtr<IPropertyHandle> StiffnessSlerpProperty = SlerpDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, Stiffness));
1898 Объявляет — TSharedRef<SWidget> OrientationStrengthWidget = ConstraintDetails::CreateTriFloatWidget(StiffnessSlerpProperty, TwistDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, Stiffness)), SwingDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, Stiffness)), LOCTEXT("EditStrength", "Edit Strength"));
1899 Вызывает OrientationStrengthWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(OrientationEnabled)))
1901 Операция — OrientationGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("Strength", "Strength")) .Font(IDetailLayoutBuilder::GetDetailFont()).ToolTipText(StiffnessSlerpProperty->GetToolTipText()) ] .ValueContent() [ OrientationStrengthWidget ]
1913 Объявляет — IDetailGroup& AngularVelocityGroup = AngularMotorCat.AddGroup("Velocity Drive", LOCTEXT("VelocityDrive", "Velocity Drive"), false, true);
1914 Вызывает AngularVelocityGroup.HeaderProperty(AngularDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAngularDriveConstraint, AngularVelocityTarget)).ToSharedRef()).DisplayName(LOCTEXT("TargetVelocity", "Target Velocity")).IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(VelocityEnabled)))
1916 Операция — AngularVelocityGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("TwistSwingSlerpDrive", "Drives")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125 * 3 + 18 * 3) .MaxDesiredWidth(125 * 3 + 18 * 3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SlerpDriveProperty->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() [ SlerpVelocityWidget ] ] + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ TwistDriveProperty->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() [ TwistVelocityWidget ] ] + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SwingDriveProperty->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() [ SwingVelocityWidget ] ] ]
1966 Объявляет — TSharedPtr<IPropertyHandle> DampingSlerpProperty = SlerpDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, Damping));
1967 Объявляет — TSharedRef<SWidget> DampingSlerpWidget = ConstraintDetails::CreateTriFloatWidget(DampingSlerpProperty, TwistDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, Damping)), SwingDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, Damping)), LOCTEXT("EditStrength", "Edit Strength"));
1968 Вызывает DampingSlerpWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(VelocityEnabled)))
1969 Операция — AngularVelocityGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("Damping", "Damping")) .Font(IDetailLayoutBuilder::GetDetailFont()).ToolTipText(DampingSlerpProperty->GetToolTipText()) ] .ValueContent() [ DampingSlerpWidget ]
1982 Объявляет — TSharedPtr<IPropertyHandle> MaxForcePropertySlerp = SlerpDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, MaxForce));
1983 Объявляет — TSharedRef<SWidget> MaxForceWidget = ConstraintDetails::CreateTriFloatWidget(MaxForcePropertySlerp, TwistDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, MaxForce)), SwingDriveProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintDrive, MaxForce)), LOCTEXT("EditMaxForce", "Edit Max Force"));
1984 Вызывает MaxForceWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(VelocityOrOrientationEnabled)))
1986 Операция — AngularMotorCat.AddCustomRow(LOCTEXT("MaxForce", "Max Force"), true) .NameContent() [ MaxForcePropertySlerp->CreatePropertyNameWidget() ] .ValueContent() [ MaxForceWidget ]
```

<a id="sym-1028501"></a>

## FPhysicsConstraintComponentDetails::AddAngularDrive::__anond3fb7fc50e02

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1773 · function

```
FPhysicsConstraintComponentDetails::AddAngularDrive::__anond3fb7fc50e02(EAngularDriveMode::Type CheckMode)
```

Лямбда AST · строки 1773–1780

```
1772 Захват лямбды — [AngularDriveModeProperty]
1774 Объявляет — uint8 DriveMode;
1775 Если (AngularDriveModeProperty->GetValue(DriveMode) == FPropertyAccess::Result::Success)
1777   Возвращает DriveMode == CheckMode
1779 Возвращает false
```

<a id="sym-1028502"></a>

## FPhysicsConstraintComponentDetails::AddAngularDrive::__anond3fb7fc50f02

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1783 · function

```
FPhysicsConstraintComponentDetails::AddAngularDrive::__anond3fb7fc50f02()
```

Лямбда AST · строки 1783–1785

```
1782 Захват лямбды — [this, IsAngularMode]
1784 Возвращает IsAngularMode(EAngularDriveMode::SLERP) && !ConstraintDetails::IsAngularPropertyEqual(AngularSwing1MotionProperty, ACM_Locked) && !ConstraintDetails::IsAngularPropertyEqual(AngularSwing2MotionProperty, ACM_Locked) && !ConstraintDetails::IsAngularPropertyEqual(AngularTwistMotionProperty, ACM_Locked)
```

<a id="sym-1028503"></a>

## FPhysicsConstraintComponentDetails::AddAngularDrive::__anond3fb7fc51002

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1788 · function

```
FPhysicsConstraintComponentDetails::AddAngularDrive::__anond3fb7fc51002()
```

Лямбда AST · строки 1788–1790

```
1787 Захват лямбды — [IsAngularMode]
1789 Возвращает IsAngularMode(EAngularDriveMode::TwistAndSwing)
```

<a id="sym-1028504"></a>

## FPhysicsConstraintComponentDetails::AddAngularDrive::__anond3fb7fc51102

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1793 · function

```
FPhysicsConstraintComponentDetails::AddAngularDrive::__anond3fb7fc51102()
```

Лямбда AST · строки 1793–1803

```
1792 Захват лямбды — [EligibleForSLERP, EligibleForTwistAndSwing, TwistPositionDriveProperty, SwingPositionDriveProperty, SlerpPositionDriveProperty]
1794 Если (EligibleForSLERP())
1796   Возвращает ConstraintDetails::GetBoolProperty(SlerpPositionDriveProperty)
1797 Иначе
1797   Если (EligibleForTwistAndSwing())
1799     Возвращает ConstraintDetails::GetBoolProperty(TwistPositionDriveProperty) || ConstraintDetails::GetBoolProperty(SwingPositionDriveProperty)
1802 Возвращает false
```

<a id="sym-1028505"></a>

## FPhysicsConstraintComponentDetails::AddAngularDrive::__anond3fb7fc51202

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1806 · function

```
FPhysicsConstraintComponentDetails::AddAngularDrive::__anond3fb7fc51202()
```

Лямбда AST · строки 1806–1817

```
1805 Захват лямбды — [EligibleForSLERP, EligibleForTwistAndSwing, TwistVelocityDriveProperty, SwingVelocityDriveProperty, SlerpVelocityDriveProperty]
1807 Если (EligibleForSLERP())
1809   Возвращает ConstraintDetails::GetBoolProperty(SlerpVelocityDriveProperty)
1811 Иначе
1811   Если (EligibleForTwistAndSwing())
1813     Возвращает ConstraintDetails::GetBoolProperty(TwistVelocityDriveProperty) || ConstraintDetails::GetBoolProperty(SwingVelocityDriveProperty)
1816 Возвращает false
```

<a id="sym-1028506"></a>

## FPhysicsConstraintComponentDetails::AddAngularDrive::__anond3fb7fc51302

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1820 · function

```
FPhysicsConstraintComponentDetails::AddAngularDrive::__anond3fb7fc51302()
```

Лямбда AST · строки 1820–1822

```
1819 Захват лямбды — [VelocityEnabled, OrientationEnabled]
1821 Возвращает VelocityEnabled() || OrientationEnabled()
```

<a id="sym-1028507"></a>

## FPhysicsConstraintComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 1997 · function

```
void FPhysicsConstraintComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 1997–2040

```
1999 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
2000 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
2002 Объявляет — TSharedPtr<IPropertyHandle> ConstraintInstanceProperty;
2003 Объявляет — APhysicsConstraintActor* OwningConstraintActor = NULL;
2004 Записывает в ParentPhysicsAsset значение NULL
2006 Записывает в bInPhat значение false
2008 Цикл — for (int32 i=0; i < Objects.Num(); ++i)
2010   Если (!Objects[i].IsValid())
2010     Переходит к следующей итерации — continue;
2012   Если (Objects[i]->IsA(UPhysicsConstraintTemplate::StaticClass()))
2014     Записывает в ConstraintInstanceProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPhysicsConstraintTemplate, DefaultInstance))
2015     Записывает в ConstraintTemplate значение Cast<UPhysicsConstraintTemplate>(Objects[i].Get())
2016     Записывает в ParentPhysicsAsset значение Cast<UPhysicsAsset>(Objects[i]->GetOuter())
2017     Записывает в bInPhat значение true
2018     Выходит из ближайшего цикла или switch — break;
2020   Иначе
2020     Если (Objects[i]->IsA(UPhysicsConstraintComponent::StaticClass()))
2022       Записывает в ConstraintInstanceProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPhysicsConstraintComponent, ConstraintInstance))
2023       Записывает в ConstraintComp значение (UPhysicsConstraintComponent*)Objects[i].Get()
2024       Записывает в OwningConstraintActor значение Cast<APhysicsConstraintActor>(ConstraintComp->GetOwner())
2025       Выходит из ближайшего цикла или switch — break;
2029 Вызывает AddConstraintProperties(DetailBuilder, ConstraintInstanceProperty, Objects)
2031 Вызывает DetailBuilder.EditCategory("Constraint Behavior")
2033 Объявляет — TSharedPtr<IPropertyHandle> ProfileInstance = ConstraintInstanceProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FConstraintInstance, ProfileInstance));
2034 Вызывает AddLinearLimits(DetailBuilder, ConstraintInstanceProperty, ProfileInstance)
2035 Вызывает AddAngularLimits(DetailBuilder, ConstraintInstanceProperty, ProfileInstance)
2036 Вызывает AddLinearDrive(DetailBuilder, ConstraintInstanceProperty, ProfileInstance)
2037 Вызывает AddAngularDrive(DetailBuilder, ConstraintInstanceProperty, ProfileInstance)
2039 Вызывает AddConstraintBehaviorProperties(DetailBuilder, ConstraintInstanceProperty, ProfileInstance)
```

<a id="sym-1028508"></a>

## FPhysicsConstraintComponentDetails::IsPropertyEnabled

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 2043 · function

```
bool FPhysicsConstraintComponentDetails::IsPropertyEnabled(EPropertyType::Type Type) const
```

AST · строки 2043–2067

```
2045 Объявляет — bool bIsVisible = false;
2046 Выбор ветви — switch (Type)
2048   Ветка EPropertyType::LinearXPositionDrive
2048     Возвращает ConstraintDetails::GetBoolProperty(LinearXPositionDriveProperty)
2049   Ветка EPropertyType::LinearYPositionDrive
2049     Возвращает ConstraintDetails::GetBoolProperty(LinearYPositionDriveProperty)
2050   Ветка EPropertyType::LinearZPositionDrive
2050     Возвращает ConstraintDetails::GetBoolProperty(LinearZPositionDriveProperty)
2052   Ветка EPropertyType::LinearXVelocityDrive
2052     Возвращает ConstraintDetails::GetBoolProperty(LinearXVelocityDriveProperty)
2053   Ветка EPropertyType::LinearYVelocityDrive
2053     Возвращает ConstraintDetails::GetBoolProperty(LinearYVelocityDriveProperty)
2054   Ветка EPropertyType::LinearZVelocityDrive
2054     Возвращает ConstraintDetails::GetBoolProperty(LinearZVelocityDriveProperty)
2055   Ветка EPropertyType::LinearPositionDrive
2055     Возвращает ConstraintDetails::GetBoolProperty(LinearXPositionDriveProperty) || ConstraintDetails::GetBoolProperty(LinearYPositionDriveProperty) || ConstraintDetails::GetBoolProperty(LinearZPositionDriveProperty)
2056   Ветка EPropertyType::LinearVelocityDrive
2056     Возвращает ConstraintDetails::GetBoolProperty(LinearXVelocityDriveProperty) || ConstraintDetails::GetBoolProperty(LinearYVelocityDriveProperty) || ConstraintDetails::GetBoolProperty(LinearZVelocityDriveProperty)
2057   Ветка EPropertyType::LinearDrive
2057     Возвращает ConstraintDetails::GetBoolProperty(LinearXPositionDriveProperty) || ConstraintDetails::GetBoolProperty(LinearYPositionDriveProperty) || ConstraintDetails::GetBoolProperty(LinearZPositionDriveProperty) || ConstraintDetails::GetBoolProperty(LinearXVelocityDriveProperty) || ConstraintDetails::GetBoolProperty(LinearYVelocityDriveProperty) || ConstraintDetails::GetBoolProperty(LinearZVelocityDriveProperty)
2059   Ветка EPropertyType::AngularSwing1Limit
2059     Возвращает ConstraintDetails::IsAngularPropertyEqual(AngularSwing1MotionProperty, ACM_Limited)
2060   Ветка EPropertyType::AngularSwing2Limit
2060     Возвращает ConstraintDetails::IsAngularPropertyEqual(AngularSwing2MotionProperty, ACM_Limited)
2061   Ветка EPropertyType::AngularSwingLimit
2061     Возвращает ConstraintDetails::IsAngularPropertyEqual(AngularSwing1MotionProperty, ACM_Limited) || ConstraintDetails::IsAngularPropertyEqual(AngularSwing2MotionProperty, ACM_Limited)
2062   Ветка EPropertyType::AngularTwistLimit
2062     Возвращает ConstraintDetails::IsAngularPropertyEqual(AngularTwistMotionProperty, ACM_Limited)
2063   Ветка EPropertyType::AngularAnyLimit
2063     Возвращает ConstraintDetails::IsAngularPropertyEqual(AngularSwing1MotionProperty, ACM_Limited) || ConstraintDetails::IsAngularPropertyEqual(AngularSwing2MotionProperty, ACM_Limited) || ConstraintDetails::IsAngularPropertyEqual(AngularTwistMotionProperty, ACM_Limited)
2066 Возвращает bIsVisible
```

<a id="sym-1028509"></a>

## FPhysicsConstraintComponentDetails::IsLimitRadioChecked

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 2069 · function

```
ECheckBoxState FPhysicsConstraintComponentDetails::IsLimitRadioChecked(TSharedPtr<IPropertyHandle> Property,uint8 Value) const
```

AST · строки 2069–2077

```
2071 Объявляет — uint8 PropertyEnumValue = 0;
2072 Если (Property.IsValid() && Property->GetValue(PropertyEnumValue) == FPropertyAccess::Result::Success)
2074   Возвращает PropertyEnumValue == Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2076 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1028510"></a>

## FPhysicsConstraintComponentDetails::OnLimitRadioChanged

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 2079 · function

```
void FPhysicsConstraintComponentDetails::OnLimitRadioChanged(ECheckBoxState CheckType,TSharedPtr<IPropertyHandle> Property,uint8 Value)
```

AST · строки 2079–2085

```
2081 Если (Property.IsValid() && CheckType == ECheckBoxState::Checked)
2083   Вызывает Property->SetValue(Value)
```

<a id="sym-1028511"></a>

## FPhysicsConstraintComponentDetails::GetConstraintInstance

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.cpp, строка 2087 · function

```
FConstraintInstance * FPhysicsConstraintComponentDetails::GetConstraintInstance()
```

AST · строки 2087–2101

```
2089 Объявляет — FConstraintInstance* ConstraintInstance = nullptr;
2091 Если (ConstraintTemplate)
2093   Записывает в ConstraintInstance значение &ConstraintTemplate->DefaultInstance
2095 Иначе
2095   Если (ConstraintComp)
2097     Записывает в ConstraintInstance значение &ConstraintComp->ConstraintInstance
2100 Возвращает ConstraintInstance
```

<a id="sym-1028512"></a>

## FConstraintTransformCustomization::FConstraintTransformCustomization

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 50 · prototype

```
FConstraintTransformCustomization::FConstraintTransformCustomization()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028423)

<a id="sym-1028513"></a>

## FConstraintTransformCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 52 · prototype

```
TSharedRef<IPropertyTypeCustomization> FConstraintTransformCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028424)

<a id="sym-1028514"></a>

## FConstraintTransformCustomization::MakeRotationRow

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 54 · prototype

```
void FConstraintTransformCustomization::MakeRotationRow(TSharedRef<IPropertyHandle> & InPriAxisPropertyHandle,TSharedRef<IPropertyHandle> & InSecAxisPropertyHandle,FDetailWidgetRow & Row,TSharedRef<SWidget> EditSpaceToggleButtonWidget)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028425)

<a id="sym-1028515"></a>

## FConstraintTransformCustomization::MakePositionRow

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 55 · prototype

```
void FConstraintTransformCustomization::MakePositionRow(TSharedRef<IPropertyHandle> & InPositionPropertyHandle,FDetailWidgetRow & Row,TSharedRef<SWidget> EditSpaceToggleButtonWidget)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028426)

<a id="sym-1028516"></a>

## FConstraintTransformCustomization::MakeNumericProxyWidget

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 57 · prototype

```
TSharedRef<SWidget> FConstraintTransformCustomization::MakeNumericProxyWidget(TSharedRef<IPropertyHandle> & PriAxisPropertyHandle,TSharedRef<IPropertyHandle> & SecAxisPropertyHandle,TSharedRef<TProxyProperty<ProxyType,NumericType>> & ProxyValue,const FText & Label,bool bRotationInDegrees,const FLinearColor & LabelBackgroundColor)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028451)

<a id="sym-1028517"></a>

## FConstraintTransformCustomization::MakeNumericProxyWidget

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 58 · prototype

```
TSharedRef<SWidget> FConstraintTransformCustomization::MakeNumericProxyWidget(TSharedRef<IPropertyHandle> & PositionPropertyHandle,TSharedRef<TProxyProperty<ProxyType,NumericType>> & ProxyValue,const FText & Label,const FLinearColor & LabelBackgroundColor)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028452)

<a id="sym-1028518"></a>

## FConstraintTransformCustomization::OnCopy

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 60 · prototype

```
void FConstraintTransformCustomization::OnCopy(TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028440)

<a id="sym-1028519"></a>

## FConstraintTransformCustomization::OnCopyPosition

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 61 · prototype

```
void FConstraintTransformCustomization::OnCopyPosition(TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028443)

<a id="sym-1028520"></a>

## FConstraintTransformCustomization::OnCopyRotation

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 62 · prototype

```
void FConstraintTransformCustomization::OnCopyRotation(TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028444)

<a id="sym-1028521"></a>

## FConstraintTransformCustomization::OnPaste

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 63 · prototype

```
void FConstraintTransformCustomization::OnPaste(TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028441)

<a id="sym-1028522"></a>

## FConstraintTransformCustomization::OnPastePosition

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 64 · prototype

```
void FConstraintTransformCustomization::OnPastePosition(TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028445)

<a id="sym-1028523"></a>

## FConstraintTransformCustomization::OnPasteRotation

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 65 · prototype

```
void FConstraintTransformCustomization::OnPasteRotation(TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028448)

<a id="sym-1028524"></a>

## FConstraintTransformCustomization::OnPasteFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 67 · prototype

```
void FConstraintTransformCustomization::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028442)

<a id="sym-1028525"></a>

## FConstraintTransformCustomization::IsRotationValueEnabled

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 70 · prototype

```
bool FConstraintTransformCustomization::IsRotationValueEnabled(TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028453)

<a id="sym-1028526"></a>

## FConstraintTransformCustomization::OnGetRotationValue

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 71 · prototype

```
TOptional<NumericType> FConstraintTransformCustomization::OnGetRotationValue(TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028454)

<a id="sym-1028527"></a>

## FConstraintTransformCustomization::OnRotationValueCommitted

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 72 · prototype

```
void FConstraintTransformCustomization::OnRotationValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028455)

<a id="sym-1028528"></a>

## FConstraintTransformCustomization::OnRotationValueChanged

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 73 · prototype

```
void FConstraintTransformCustomization::OnRotationValueChanged(NumericType NewValue,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028456)

<a id="sym-1028529"></a>

## FConstraintTransformCustomization::IsPositionValueEnabled

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 75 · prototype

```
bool FConstraintTransformCustomization::IsPositionValueEnabled(TWeakPtr<IPropertyHandle> PositionWeakHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028457)

<a id="sym-1028530"></a>

## FConstraintTransformCustomization::OnGetPositionValue

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 76 · prototype

```
TOptional<NumericType> FConstraintTransformCustomization::OnGetPositionValue(TWeakPtr<IPropertyHandle> PositionWeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028458)

<a id="sym-1028531"></a>

## FConstraintTransformCustomization::OnPositionValueCommitted

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 77 · prototype

```
void FConstraintTransformCustomization::OnPositionValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,TWeakPtr<IPropertyHandle> PositionWeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028459)

<a id="sym-1028532"></a>

## FConstraintTransformCustomization::OnPositionValueChanged

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 78 · prototype

```
void FConstraintTransformCustomization::OnPositionValueChanged(NumericType NewValue,TWeakPtr<IPropertyHandle> PositionWeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028460)

<a id="sym-1028533"></a>

## FConstraintTransformCustomization::SetFrameLabelText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 80 · prototype

```
void FConstraintTransformCustomization::SetFrameLabelText(const FText InText)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028461)

<a id="sym-1028534"></a>

## FConstraintTransformCustomization::GetFrameLabelText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 81 · prototype

```
FText & FConstraintTransformCustomization::GetFrameLabelText()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028462)

<a id="sym-1028535"></a>

## FConstraintTransformCustomization::GetPositionAsFormattedString

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 83 · prototype

```
void FConstraintTransformCustomization::GetPositionAsFormattedString(FString & OutString)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028434)

<a id="sym-1028536"></a>

## FConstraintTransformCustomization::GetRotationAsFormattedString

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 84 · prototype

```
void FConstraintTransformCustomization::GetRotationAsFormattedString(FString & OutString)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028435)

<a id="sym-1028537"></a>

## FConstraintTransformCustomization::GetValueAsFormattedString

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 85 · prototype

```
void FConstraintTransformCustomization::GetValueAsFormattedString(FString & OutString)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028436)

<a id="sym-1028538"></a>

## FConstraintTransformCustomization::SetPositionFromFormattedString

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 86 · prototype

```
bool FConstraintTransformCustomization::SetPositionFromFormattedString(const FString & InString)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028437)

<a id="sym-1028539"></a>

## FConstraintTransformCustomization::SetRotationFromFormattedString

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 87 · prototype

```
bool FConstraintTransformCustomization::SetRotationFromFormattedString(const FString & InString)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028438)

<a id="sym-1028540"></a>

## FConstraintTransformCustomization::SetValueFromFormattedString

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 88 · prototype

```
bool FConstraintTransformCustomization::SetValueFromFormattedString(const FString & InString)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028439)

<a id="sym-1028541"></a>

## FConstraintTransformCustomization::CacheValues

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 90 · prototype

```
bool FConstraintTransformCustomization::CacheValues(TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028429)

<a id="sym-1028542"></a>

## FConstraintTransformCustomization::CacheValues

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 91 · prototype

```
bool FConstraintTransformCustomization::CacheValues(TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028430)

<a id="sym-1028543"></a>

## FConstraintTransformCustomization::FlushValues

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 92 · prototype

```
bool FConstraintTransformCustomization::FlushValues(TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028431)

<a id="sym-1028544"></a>

## FConstraintTransformCustomization::FlushValues

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 93 · prototype

```
bool FConstraintTransformCustomization::FlushValues(TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028432)

<a id="sym-1028545"></a>

## FConstraintTransformCustomization::GetDefaultTransform

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 95 · function

```
const FTransform & FConstraintTransformCustomization::GetDefaultTransform() const
```

Границы Ctags · строки 95–95

```
95 Возвращает DefaultTransform
```

<a id="sym-1028546"></a>

## FConstraintTransformCustomization::SetDefaultTransform

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 97 · prototype

```
void FConstraintTransformCustomization::SetDefaultTransform(const FTransform & InTransform,TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028433)

<a id="sym-1028547"></a>

## FConstraintTransformCustomization::SetPositionDisplayRelativeToDefault

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 98 · function

```
void FConstraintTransformCustomization::SetPositionDisplayRelativeToDefault(const bool bValue)
```

Выполняет присваивание bPositionDisplayRelativeToDefault из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в bPositionDisplayRelativeToDefault значение bValue
```

<a id="sym-1028548"></a>

## FConstraintTransformCustomization::SetRotationDisplayRelativeToDefault

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 99 · function

```
void FConstraintTransformCustomization::SetRotationDisplayRelativeToDefault(const bool bValue)
```

Выполняет присваивание bRotationDisplayRelativeToDefault из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в bRotationDisplayRelativeToDefault значение bValue
```

<a id="sym-1028549"></a>

## FConstraintTransformCustomization::OrthonormalVectorPairToDisplayedRotator

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 102 · prototype

```
void FConstraintTransformCustomization::OrthonormalVectorPairToDisplayedRotator(const FVector & PriAxis,const FVector & SecAxis,FRotator & OutRotator) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028427)

<a id="sym-1028550"></a>

## FConstraintTransformCustomization::DisplayedRotatorToOrthonormalVectorPair

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 103 · prototype

```
void FConstraintTransformCustomization::DisplayedRotatorToOrthonormalVectorPair(const FRotator & InRotator,FVector & OutPriAxis,FVector & OutSecAxis) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028428)

<a id="sym-1028551"></a>

## FConstraintTransformCustomization::OnPastePositionFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 105 · prototype

```
void FConstraintTransformCustomization::OnPastePositionFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028446)

<a id="sym-1028552"></a>

## FConstraintTransformCustomization::PastePositionFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 106 · prototype

```
void FConstraintTransformCustomization::PastePositionFromText(const FString & InTag,const FString & InText,TWeakPtr<IPropertyHandle> PositionPropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028447)

<a id="sym-1028553"></a>

## FConstraintTransformCustomization::OnPasteRotationFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 108 · prototype

```
void FConstraintTransformCustomization::OnPasteRotationFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028449)

<a id="sym-1028554"></a>

## FConstraintTransformCustomization::PasteRotationFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 109 · prototype

```
void FConstraintTransformCustomization::PasteRotationFromText(const FString & InTag,const FString & InText,TWeakPtr<IPropertyHandle> PriAxisPropertyHandlePtr,TWeakPtr<IPropertyHandle> SecAxisPropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028450)

<a id="sym-1028555"></a>

## FPhysicsConstraintComponentDetails::FPhysicsConstraintComponentDetails

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 138 · prototype

```
FPhysicsConstraintComponentDetails::FPhysicsConstraintComponentDetails()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028472)

<a id="sym-1028556"></a>

## FPhysicsConstraintComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 141 · prototype

```
TSharedRef<IDetailCustomization> FPhysicsConstraintComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028473)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028557"></a>

## FPhysicsConstraintComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 144 · prototype

```
void FPhysicsConstraintComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028507)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028558"></a>

## FPhysicsConstraintComponentDetails::IsPropertyEnabled

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 169 · prototype

```
bool FPhysicsConstraintComponentDetails::IsPropertyEnabled(EPropertyType::Type Type) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028508)

<a id="sym-1028559"></a>

## FPhysicsConstraintComponentDetails::IsLimitRadioChecked

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 171 · prototype

```
ECheckBoxState FPhysicsConstraintComponentDetails::IsLimitRadioChecked(TSharedPtr<IPropertyHandle> Property,uint8 Value) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028509)

<a id="sym-1028560"></a>

## FPhysicsConstraintComponentDetails::OnLimitRadioChanged

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 172 · prototype

```
void FPhysicsConstraintComponentDetails::OnLimitRadioChanged(ECheckBoxState CheckType,TSharedPtr<IPropertyHandle> Property,uint8 Value)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028510)

<a id="sym-1028561"></a>

## FPhysicsConstraintComponentDetails::AddConstraintProperties

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 174 · prototype

```
void FPhysicsConstraintComponentDetails::AddConstraintProperties(IDetailLayoutBuilder & DetailBuilder,TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle,TArray<TWeakObjectPtr<UObject>> & Objects)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028474)

<a id="sym-1028562"></a>

## FPhysicsConstraintComponentDetails::AddConstraintFrameTransform

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 175 · prototype

```
void FPhysicsConstraintComponentDetails::AddConstraintFrameTransform(const EConstraintFrame::Type ConstraintFrameType,IDetailCategoryBuilder & ConstraintCat,TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028480)

<a id="sym-1028563"></a>

## FPhysicsConstraintComponentDetails::AddConstraintBehaviorProperties

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 176 · prototype

```
void FPhysicsConstraintComponentDetails::AddConstraintBehaviorProperties(IDetailLayoutBuilder & DetailBuilder,TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle,TSharedPtr<IPropertyHandle> ProfileInstance)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028492)

<a id="sym-1028564"></a>

## FPhysicsConstraintComponentDetails::AddLinearLimits

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 177 · prototype

```
void FPhysicsConstraintComponentDetails::AddLinearLimits(IDetailLayoutBuilder & DetailBuilder,TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle,TSharedPtr<IPropertyHandle> ProfileInstance)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028493)

<a id="sym-1028565"></a>

## FPhysicsConstraintComponentDetails::AddAngularLimits

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 178 · prototype

```
void FPhysicsConstraintComponentDetails::AddAngularLimits(IDetailLayoutBuilder & DetailBuilder,TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle,TSharedPtr<IPropertyHandle> ProfileInstance)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028496)

<a id="sym-1028566"></a>

## FPhysicsConstraintComponentDetails::AddLinearDrive

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 179 · prototype

```
void FPhysicsConstraintComponentDetails::AddLinearDrive(IDetailLayoutBuilder & DetailBuilder,TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle,TSharedPtr<IPropertyHandle> ProfileInstance)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028499)

<a id="sym-1028567"></a>

## FPhysicsConstraintComponentDetails::AddAngularDrive

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 180 · prototype

```
void FPhysicsConstraintComponentDetails::AddAngularDrive(IDetailLayoutBuilder & DetailBuilder,TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle,TSharedPtr<IPropertyHandle> ProfileInstance)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028500)

<a id="sym-1028568"></a>

## FPhysicsConstraintComponentDetails::OnCopyConstraintTransform

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 182 · prototype

```
void FPhysicsConstraintComponentDetails::OnCopyConstraintTransform(TSharedPtr<IPropertyHandle> PositionPropertyHandle,TSharedPtr<IPropertyHandle> PriAxisPropertyHandle,TSharedPtr<IPropertyHandle> SecAxisPropertyHandle,TSharedPtr<FConstraintTransformCustomization> RotationProxy)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028488)

<a id="sym-1028569"></a>

## FPhysicsConstraintComponentDetails::OnPasteConstraintTransform

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 183 · prototype

```
void FPhysicsConstraintComponentDetails::OnPasteConstraintTransform(TSharedPtr<IPropertyHandle> PositionPropertyHandle,TSharedPtr<IPropertyHandle> PriAxisPropertyHandle,TSharedPtr<IPropertyHandle> SecAxisPropertyHandle,TSharedPtr<FConstraintTransformCustomization> RotationProxy)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028489)

<a id="sym-1028570"></a>

## FPhysicsConstraintComponentDetails::IsSnapConstraintTransformComponentVisible

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 185 · prototype

```
bool FPhysicsConstraintComponentDetails::IsSnapConstraintTransformComponentVisible(TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle,const EConstraintTransformComponentFlags SnapFlags)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028482)

<a id="sym-1028571"></a>

## FPhysicsConstraintComponentDetails::ToggleDisplayConstraintTransformComponentRelativeToDefault

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 186 · prototype

```
void FPhysicsConstraintComponentDetails::ToggleDisplayConstraintTransformComponentRelativeToDefault(TSharedPtr<IPropertyHandle> ConstraintInstance,const EConstraintTransformComponentFlags ComponentFlags)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028483)

<a id="sym-1028572"></a>

## FPhysicsConstraintComponentDetails::IsDisplayingConstraintTransformComponentRelativeToDefault

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 187 · prototype

```
bool FPhysicsConstraintComponentDetails::IsDisplayingConstraintTransformComponentRelativeToDefault(const EConstraintTransformComponentFlags ComponentFlags)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028487)

<a id="sym-1028573"></a>

## FPhysicsConstraintComponentDetails::IsConstraintTransformComponentEnabled

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 188 · prototype

```
bool FPhysicsConstraintComponentDetails::IsConstraintTransformComponentEnabled(const EConstraintTransformComponentFlags ComponentFlags) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028484)

<a id="sym-1028574"></a>

## FPhysicsConstraintComponentDetails::GetConstraintTransformColorAndOpacity

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 189 · prototype

```
FSlateColor FPhysicsConstraintComponentDetails::GetConstraintTransformColorAndOpacity(const EConstraintTransformComponentFlags ComponentFlags) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028485)

<a id="sym-1028575"></a>

## FPhysicsConstraintComponentDetails::OnPasteConstraintTransformFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 192 · prototype

```
void FPhysicsConstraintComponentDetails::OnPasteConstraintTransformFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,TSharedPtr<IPropertyHandle> PositionPropertyHandle,TSharedPtr<IPropertyHandle> PriAxisPropertyHandle,TSharedPtr<IPropertyHandle> SecAxisPropertyHandle,TSharedPtr<FConstraintTransformCustomization> TransformProxy)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028490)

<a id="sym-1028576"></a>

## FPhysicsConstraintComponentDetails::PasteConstraintTransformFromText

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 201 · prototype

```
void FPhysicsConstraintComponentDetails::PasteConstraintTransformFromText(const FString & InTag,const FString & InText,TSharedPtr<IPropertyHandle> PositionPropertyHandle,TSharedPtr<IPropertyHandle> PriAxisPropertyHandle,TSharedPtr<IPropertyHandle> SecAxisPropertyHandle,TSharedPtr<FConstraintTransformCustomization> TransformProxy)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028491)

<a id="sym-1028577"></a>

## FPhysicsConstraintComponentDetails::MakeEditSpaceToggleButtonWidget

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 209 · prototype

```
TSharedRef<SWidget> FPhysicsConstraintComponentDetails::MakeEditSpaceToggleButtonWidget(TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle,const EConstraintTransformComponentFlags ComponentFlags)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028476)

<a id="sym-1028578"></a>

## FPhysicsConstraintComponentDetails::SnapConstraintTransformComponentsToDefault

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 210 · prototype

```
void FPhysicsConstraintComponentDetails::SnapConstraintTransformComponentsToDefault(TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle,const EConstraintTransformComponentFlags SnapFlags)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028481)

<a id="sym-1028579"></a>

## FPhysicsConstraintComponentDetails::UpdateTransformProxyDisplayRelativeToDefault

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 211 · prototype

```
void FPhysicsConstraintComponentDetails::UpdateTransformProxyDisplayRelativeToDefault(TSharedPtr<IPropertyHandle> ConstraintInstancePropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028486)

<a id="sym-1028580"></a>

## FPhysicsConstraintComponentDetails::GetConstraintInstance

Source/Editor/DetailCustomizations/Private/PhysicsConstraintComponentDetails.h, строка 212 · prototype

```
FConstraintInstance * FPhysicsConstraintComponentDetails::GetConstraintInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028511)

<a id="sym-1028581"></a>

## SPhysicalSurfaceEditBox::Construct

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 36 · function

```
void SPhysicalSurfaceEditBox::Construct(const FArguments & InArgs)
```

AST · строки 36–53

```
38 Записывает в PhysicalSurface значение InArgs._PhysicalSurface
39 Записывает в PhysicalSurfaceEnum значение InArgs._PhysicalSurfaceEnum
40 Записывает в OnCommitChange значение InArgs._OnCommitChange
41 Вызывает check(PhysicalSurface.IsValid() && PhysicalSurfaceEnum)
43 Операция — ChildSlot [ SAssignNew(NameEditBox, SEditableTextBox) .Text(this, &SPhysicalSurfaceEditBox::GetName) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnTextCommitted(this, &SPhysicalSurfaceEditBox::NewNameEntered) .OnTextChanged(this, &SPhysicalSurfaceEditBox::OnTextChanged) .IsReadOnly(PhysicalSurface->Type == SurfaceType_Default) .SelectAllTextWhenFocused(true) ]
```

<a id="sym-1028582"></a>

## SPhysicalSurfaceEditBox::OnTextChanged

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 57 · function

```
void SPhysicalSurfaceEditBox::OnTextChanged(const FText & NewText)
```

AST · строки 57–70

```
59 Объявляет — FString NewName = NewText.ToString();
61 Если (NewName.Find(TEXT(" "))!=INDEX_NONE)
64   Вызывает NameEditBox->SetError(TEXT("No white space is allowed"))
66 Иначе
68   Вызывает NameEditBox->SetError(TEXT(""))
```

<a id="sym-1028583"></a>

## SPhysicalSurfaceEditBox::NewNameEntered

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 72 · function

```
void SPhysicalSurfaceEditBox::NewNameEntered(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 72–100

```
75 Если ((CommitInfo == ETextCommit::OnEnter) || (CommitInfo == ETextCommit::OnUserMovedFocus))
77   Объявляет — FString NewName = NewText.ToString();
78   Если (NewName.Find(TEXT(" "))==INDEX_NONE)
80     Объявляет — FName NewSurfaceName(*NewName);
81     Если (PhysicalSurface->Name!=NAME_None && NewSurfaceName == NAME_None)
83       Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("SPhysicalSurfaceListItem_DeleteConfirm", "Would you like to delete the name? If this type is used, it will invalidate the usage.")) == EAppReturnType::No)
85         Завершает вызов без значения
88     Если (NewSurfaceName != PhysicalSurface->Name)
90       Записывает в PhysicalSurface->Name значение NewSurfaceName
91       Вызывает OnCommitChange.ExecuteIfBound()
94   Иначе
97     Вызывает NameEditBox->SetError(TEXT(""))
```

<a id="sym-1028584"></a>

## SPhysicalSurfaceEditBox::GetName

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 102 · function

```
FText SPhysicalSurfaceEditBox::GetName() const
```

Возвращает результат FText::FromName с аргументами PhysicalSurface->Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FText::FromName(PhysicalSurface->Name)
```

<a id="sym-1028585"></a>

## FPhysicalSurfaceList::FPhysicalSurfaceList

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 110 · function

```
FPhysicalSurfaceList::FPhysicalSurfaceList(UPhysicsSettings * InPhysicsSettings,UEnum * InPhysicalSurfaceEnum,TSharedPtr<IPropertyHandle> & InPhysicalSurfacesProperty)
```

AST · строки 110–116

```
111 Инициализирует — : PhysicsSettings(InPhysicsSettings) , PhysicalSurfaceEnum(InPhysicalSurfaceEnum) , PhysicalSurfacesProperty(InPhysicalSurfacesProperty)
115 Вызывает PhysicalSurfacesProperty->MarkHiddenByCustomization()
```

<a id="sym-1028586"></a>

## FPhysicalSurfaceList::RefreshPhysicalSurfaceList

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 118 · function

```
void FPhysicalSurfaceList::RefreshPhysicalSurfaceList()
```

AST с фрагментами · строки 118–187

```
122 Цикл — for(auto Iter = PhysicsSettings->PhysicalSurfaces.CreateIterator(); Iter; ++Iter)
124   Цикл — for(auto InnerIter = Iter+1; InnerIter; ++InnerIter)
127     Если (Iter->Type == InnerIter->Type)
130       Вызывает PhysicsSettings->PhysicalSurfaces.RemoveAt(Iter.GetIndex())
131       Операция — --Iter
132       Выходит из ближайшего цикла или switch — break;
137 Объявляет — bool bCreatedItem[SurfaceType_Max];
138 Вызывает FGenericPlatformMemory::Memzero(bCreatedItem, sizeof(bCreatedItem))
140 Вызывает PhysicalSurfaceList.Empty()
150 Записывает в bCreatedItem[0] значение true
151 Вызывает PhysicalSurfaceList.Add(MakeShareable(new FPhysicalSurfaceListItem(MakeShareable(new FPhysicalSurfaceName(SurfaceType_Default, TEXT("Default"))))))
155 Цикл — for(auto Iter = PhysicsSettings->PhysicalSurfaces.CreateIterator(); Iter; ++Iter)
157   Записывает в bCreatedItem[Iter->Type] значение true
158   Вызывает PhysicalSurfaceList.Add(MakeShareable(new FPhysicalSurfaceListItem(MakeShareable(new FPhysicalSurfaceName(*Iter)))))
161 Цикл — for(int32 Index = (int32)SurfaceType1; Index < SurfaceType_Max; ++Index)
163   Если (bCreatedItem[Index] == false)
165     Объявляет — FPhysicalSurfaceName NeweElement((EPhysicalSurface)Index, TEXT(""));
166     Вызывает PhysicalSurfaceList.Add(MakeShareable(new FPhysicalSurfaceListItem(MakeShareable(new FPhysicalSurfaceName(NeweElement)))))
172 Операция — struct FComparePhysicalSurface { FORCEINLINE bool operator()(const TSharedPtr<FPhysicalSurfaceListItem> A, const TSharedPtr<FPhysicalSurfaceListItem> B) const { check(A.IsValid()); check(B.IsValid()); return A->PhysicalSurface->Type < B->PhysicalSurface->Type; } }
182 Вызывает PhysicalSurfaceList.Sort(FComparePhysicalSurface())
184 Вызывает PhysicsSettings->LoadSurfaceType()
186 Вызывает RegenerateChildren.ExecuteIfBound()
```

<a id="sym-1028587"></a>

## FPhysicalSurfaceList::RefreshPhysicalSurfaceList::FComparePhysicalSurface::operator ()

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 174 · function

```
bool FPhysicalSurfaceList::RefreshPhysicalSurfaceList::FComparePhysicalSurface::operator ()(const TSharedPtr<FPhysicalSurfaceListItem> A,const TSharedPtr<FPhysicalSurfaceListItem> B) const
```

AST · строки 174–179

```
176 Вызывает check(A.IsValid())
177 Вызывает check(B.IsValid())
178 Возвращает A->PhysicalSurface->Type < B->PhysicalSurface->Type
```

<a id="sym-1028588"></a>

## FPhysicalSurfaceList::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 189 · function

```
void FPhysicalSurfaceList::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание RegenerateChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в RegenerateChildren значение InOnRegenerateChildren
```

<a id="sym-1028589"></a>

## FPhysicalSurfaceList::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 194 · function

```
void FPhysicalSurfaceList::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 194–197

```
195 Пустое тело функции.
```

<a id="sym-1028590"></a>

## FPhysicalSurfaceList::GenerateChildContent

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 199 · function

```
void FPhysicalSurfaceList::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 199–224

```
201 Объявляет — FText SearchString = LOCTEXT("FPhysicsSettingsDetails_PhysicalSurface", "Physical Surface");
203 Перебор — for(TSharedPtr<FPhysicalSurfaceListItem>& Item : PhysicalSurfaceList)
205   Объявляет — FDetailWidgetRow& Row = ChildrenBuilder.AddCustomRow(SearchString);
207   Объявляет — FString TypeString = PhysicalSurfaceEnum->GetNameStringByValue((int64)Item->PhysicalSurface->Type);
209   Операция — Row.NameContent() [ SNew(STextBlock) .Text(FText::FromString(TypeString)) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
216   Операция — Row.ValueContent() [ SNew(SPhysicalSurfaceEditBox) .PhysicalSurface(Item->PhysicalSurface) .PhysicalSurfaceEnum(PhysicalSurfaceEnum) .OnCommitChange(this, &FPhysicalSurfaceList::OnCommitChange) ]
```

<a id="sym-1028591"></a>

## FPhysicalSurfaceList::Tick

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 226 · function

```
void FPhysicalSurfaceList::Tick(float DeltaTime)
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1028592"></a>

## FPhysicalSurfaceList::RequiresTick

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 227 · function

```
bool FPhysicalSurfaceList::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 227–227

```
227 Возвращает false
```

<a id="sym-1028593"></a>

## FPhysicalSurfaceList::InitiallyCollapsed

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 228 · function

```
bool FPhysicalSurfaceList::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 228–228

```
228 Возвращает false
```

<a id="sym-1028594"></a>

## FPhysicalSurfaceList::GetName

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 229 · function

```
FName FPhysicalSurfaceList::GetName() const
```

AST · строки 229–233

```
231 Объявляет — static const FName Name(TEXT("PhysicalSurfaceList"));
232 Возвращает Name
```

<a id="sym-1028595"></a>

## FPhysicalSurfaceList::OnCommitChange

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 236 · function

```
void FPhysicalSurfaceList::OnCommitChange()
```

AST · строки 236–280

```
238 Объявляет — bool bDoCommit=true;
241 Цикл — for(auto Iter = PhysicalSurfaceList.CreateConstIterator()+1; Iter; ++Iter)
243   Объявляет — TSharedPtr<FPhysicalSurfaceListItem> ListItem = *Iter;
244   Если (ListItem->PhysicalSurface->Name != NAME_None)
247     Цикл — for(auto InnerIter= Iter+1; InnerIter; ++InnerIter)
249       Объявляет — TSharedPtr<FPhysicalSurfaceListItem> InnerItem = *InnerIter;
250       Если (ListItem->PhysicalSurface->Name == InnerItem->PhysicalSurface->Name)
253         Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("FPhysicsSettingsDetails_InvalidName", "Duplicate name found."))
254         Записывает в bDoCommit значение false
255         Выходит из ближайшего цикла или switch — break;
261 Если (bDoCommit)
263   Вызывает PhysicalSurfacesProperty->NotifyPreChange()
265   Вызывает PhysicsSettings->PhysicalSurfaces.Empty()
266   Цикл — for(auto Iter = PhysicalSurfaceList.CreateConstIterator()+1; Iter; ++Iter)
268     Объявляет — TSharedPtr<FPhysicalSurfaceListItem> ListItem = *Iter;
269     Если (ListItem->PhysicalSurface->Name != NAME_None)
271       Вызывает PhysicsSettings->PhysicalSurfaces.Add(FPhysicalSurfaceName(ListItem->PhysicalSurface->Type, ListItem->PhysicalSurface->Name))
275   Вызывает PhysicsSettings->TryUpdateDefaultConfigFile()
276   Вызывает PhysicsSettings->LoadSurfaceType()
278   Вызывает PhysicalSurfacesProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1028596"></a>

## FPhysicsSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 293 · function

```
TSharedRef<IDetailCustomization> FPhysicsSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FPhysicsSettingsDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает MakeShareable( new FPhysicsSettingsDetails )
```

<a id="sym-1028597"></a>

## FPhysicsSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.cpp, строка 298 · function

```
void FPhysicsSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 298–329

```
300 Объявляет — IDetailCategoryBuilder& PhysicalSurfaceCategory = DetailBuilder.EditCategory("Physical Surface", FText::GetEmpty(), ECategoryPriority::Uncommon);
302 Записывает в PhysicsSettings значение UPhysicsSettings::Get()
303 Вызывает check(PhysicsSettings)
305 Записывает в PhysicalSurfaceEnum значение StaticEnum<EPhysicalSurface>()
306 Вызывает check(PhysicalSurfaceEnum)
308 Объявляет — TSharedPtr<IPropertyHandle> PhysicalSurfacesProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPhysicsSettings, PhysicalSurfaces));
310 Объявляет — TSharedRef<FPhysicalSurfaceList> PhysicalSurfaceListCustomization = MakeShareable(new FPhysicalSurfaceList(PhysicsSettings, PhysicalSurfaceEnum, PhysicalSurfacesProperty) );
311 Вызывает PhysicalSurfaceListCustomization->RefreshPhysicalSurfaceList()
313 Объявляет — const FString PhysicalSurfaceDocLink = TEXT("Shared/Physics");
314 Объявляет — TSharedPtr<SToolTip> PhysicalSurfaceTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("PhysicalSurface", "Edit physical surface."), NULL, PhysicalSurfaceDocLink, TEXT("PhysicalSurface"));
318 Операция — PhysicalSurfaceCategory.AddCustomRow(LOCTEXT("FPhysicsSettingsDetails_PhysicalSurface", "Physical Surface")) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTip(PhysicalSurfaceTooltip) .AutoWrapText(true) .Text(LOCTEXT("PhysicalSurface_Menu_Description", " You can have up to 62 custom surface types for your project. \nOnce you name each type, they will show up as surface type in the physical material.")) ]
328 Вызывает PhysicalSurfaceCategory.AddCustomBuilder(PhysicalSurfaceListCustomization)
```

<a id="sym-1028598"></a>

## FPhysicalSurfaceListItem::FPhysicalSurfaceListItem

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.h, строка 34 · function

```
FPhysicalSurfaceListItem::FPhysicalSurfaceListItem(TSharedPtr<FPhysicalSurfaceName> InPhysicalSurface)
```

AST · строки 34–36

```
35 Инициализирует — : PhysicalSurface(InPhysicalSurface)
36 Пустое тело функции.
```

<a id="sym-1028599"></a>

## SPhysicalSurfaceEditBox::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.h, строка 48 · function

```
SPhysicalSurfaceEditBox::SLATE_BEGIN_ARGS(SPhysicalSurfaceEditBox)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1028600"></a>

## SPhysicalSurfaceEditBox::Construct

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.h, строка 61 · prototype

```
void SPhysicalSurfaceEditBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028581)

Комментарий исходника

```
Constructs the application.

@param InArgs - The Slate argument list.
```

<a id="sym-1028601"></a>

## SPhysicalSurfaceEditBox::GetTypeString

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.h, строка 63 · prototype

```
FString SPhysicalSurfaceEditBox::GetTypeString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1028602"></a>

## SPhysicalSurfaceEditBox::GetName

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.h, строка 65 · prototype

```
FText SPhysicalSurfaceEditBox::GetName() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028584)

<a id="sym-1028603"></a>

## SPhysicalSurfaceEditBox::NewNameEntered

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.h, строка 66 · prototype

```
void SPhysicalSurfaceEditBox::NewNameEntered(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028583)

<a id="sym-1028604"></a>

## SPhysicalSurfaceEditBox::OnTextChanged

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.h, строка 67 · prototype

```
void SPhysicalSurfaceEditBox::OnTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028582)

<a id="sym-1028605"></a>

## FPhysicsSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.h, строка 82 · prototype

```
TSharedRef<IDetailCustomization> FPhysicsSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028596)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028606"></a>

## FPhysicsSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.h, строка 85 · prototype

```
void FPhysicsSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028597)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028607"></a>

## FPhysicsSettingsDetails::HandleGenerateListWidget

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.h, строка 95 · prototype

```
TSharedRef<ITableRow> FPhysicsSettingsDetails::HandleGenerateListWidget(TSharedPtr<FPhysicalSurfaceListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Комментарий исходника

```
Generates a widget for a channel item.
@param InItem - the ChannelListItem
@param OwnerTable - the owning table
@return The table row widget
```

<a id="sym-1028608"></a>

## FPhysicsSettingsDetails::OnCommitChange

Source/Editor/DetailCustomizations/Private/PhysicsSettingsDetails.h, строка 104 · prototype

```
void FPhysicsSettingsDetails::OnCommitChange()
```

Комментарий исходника

```
functions
```

<a id="sym-1028609"></a>

## FPoseAssetDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 50 · function

```
TSharedRef<IDetailCustomization> FPoseAssetDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPoseAssetDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает MakeShareable(new FPoseAssetDetails)
```

<a id="sym-1028610"></a>

## FPoseAssetDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 55 · function

```
void FPoseAssetDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST с фрагментами · строки 55–321

```
57 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjectsList = DetailBuilder.GetSelectedObjects();
58 Объявляет — TArray< TWeakObjectPtr<UPoseAsset> > SelectedPoseAssets;
60 Цикл — for (auto SelectionIt = SelectedObjectsList.CreateConstIterator(); SelectionIt; ++SelectionIt)
62   Если (UPoseAsset* TestPoseAsset = Cast<UPoseAsset>(SelectionIt->Get()))
64     Вызывает SelectedPoseAssets.Add(TestPoseAsset)
69 Если (SelectedPoseAssets.Num() > 1)
71   Завершает вызов без значения
74 Записывает в PoseAsset значение SelectedPoseAssets[0]
81 Объявляет — IDetailCategoryBuilder& AnimationCategory = DetailBuilder.EditCategory("Animation");
82 Записывает в RetargetSourceNameHandler значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPoseAsset, RetargetSource))
83 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RetargetSourceAssetHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimSequence, RetargetSourceAsset));
85 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // first create profile combo list RetargetSourceComboList.Empty();
90 Вызывает RetargetSourceComboList.Add( MakeShareable( new FString (DEFAULT_RETARGET_SOURCE_NAME) ))
93 Объявляет — TSharedPtr<IPropertyHandle> SkeletonHanlder = DetailBuilder.GetProperty(TEXT("Skeleton"));
94 Объявляет — FName CurrentPoseName;
95 Вызывает ensure (RetargetSourceNameHandler->GetValue(CurrentPoseName) != FPropertyAccess::Fail)
98 Записывает в TargetSkeleton значение PoseAsset->GetSkeleton()
101 Объявляет — TSharedPtr<FString> InitialSelected;
102 Если (TargetSkeleton.IsValid())
104   Вызывает RegisterRetargetSourceChanged()
106   Цикл — for (auto Iter = TargetSkeleton->AnimRetargetSources.CreateConstIterator(); Iter; ++Iter)
108     Вызывает RetargetSourceComboList.Add( MakeShareable( new FString ( Iter.Key().ToString() )))
110     Если (Iter.Key() == CurrentPoseName)
112       Записывает в InitialSelected значение RetargetSourceComboList.Last()
118 Операция — AnimationCategory.AddCustomRow(RetargetSourceNameHandler->GetPropertyDisplayName()) .NameContent() [ RetargetSourceNameHandler->CreatePropertyNameWidget() ] .ValueContent() [ SAssignNew(RetargetSourceComboBox, SSearchableComboBox) .OptionsSource(&RetargetSourceComboList) .OnGenerateWidget(this, &FPoseAssetDetails::MakeRetargetSourceComboWidget) .OnSelectionChanged(this, &FPoseAssetDetails::OnRetargetSourceChanged) .OnComboBoxOpening(this, &FPoseAssetDetails::OnRetargetSourceComboOpening) .InitiallySelectedItem(InitialSelected) .IsEnabled( FSlateApplication::Get().GetNormalExecutionAttribute() ) .ContentPadding(0.f) .Content() [ SNew( STextBlock ) .Text(this, &FPoseAssetDetails::GetRetargetSourceComboBoxContent) .Font( IDetailLayoutBuilder::GetDetailFont() ) .ToolTipText(this, &FPoseAssetDetails::GetRetargetSourceComboBoxToolTip) ] ]
142 Операция — AnimationCategory.AddCustomRow(RetargetSourceAssetHandle->GetPropertyDisplayName()) .NameContent() [ RetargetSourceAssetHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) [ RetargetSourceAssetHandle->CreatePropertyValueWidget() ] +SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(SButton) .Text(LOCTEXT("UpdateRetargetSourceAssetDataButton", "Update")) .ToolTipText(LOCTEXT("UpdateRetargetSourceAssetDataButtonToolTip", "Updates retargeting data for RetargetSourceAsset. This is updated automatically at save, but you can click here to update without saving.")) .Visibility(this, &FPoseAssetDetails::UpdateRetargetSourceAssetDataVisibility) .OnClicked(this, &FPoseAssetDetails::UpdateRetargetSourceAssetData) ] ]
169 Вызывает DetailBuilder.HideProperty(RetargetSourceNameHandler)
170 Вызывает DetailBuilder.HideProperty(RetargetSourceAssetHandle)
176 Вызывает CachePoseAssetData()
179 Вызывает BasePoseComboList.Empty()
181 Вызывает BasePoseComboList.Add(MakeShareable(new FString(REFERENCE_BASE_POSE_NAME)))
183 Объявляет — TArray<FName> PoseNames = PoseAsset->GetPoseFNames();
184 Объявляет — FName BasePoseName;
186 Если (PoseNames.IsValidIndex(CachedBasePoseIndex))
188   Записывает в BasePoseName значение PoseNames[CachedBasePoseIndex]
191 Объявляет — TSharedPtr<FString> InitialSelectedPose;
192 Если (PoseNames.Num() > 0)
194   Вызывает RegisterBasePoseChanged()
197   Перебор — for (const auto& PoseName : PoseNames)
199     Вызывает BasePoseComboList.Add(MakeShareable(new FString(PoseName.ToString())))
201     Если (PoseName == BasePoseName)
203       Записывает в InitialSelectedPose значение BasePoseComboList.Last()
207 Иначе
209   Записывает в InitialSelectedPose значение BasePoseComboList.Last()
212 Объявляет — IDetailCategoryBuilder& AdditiveCategory = DetailBuilder.EditCategory("Additive");
214 Объявляет — TSharedPtr<IPropertyHandle> AdditivePropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPoseAsset, bAdditivePose));
215 Объявляет — IDetailPropertyRow& AdditivePropertyRow = AdditiveCategory.AddProperty(AdditivePropertyHandle);
216 Операция — AdditivePropertyRow.CustomWidget() .NameContent() [ SNew(SCheckBox) .OnCheckStateChanged(this, &FPoseAssetDetails::OnAdditiveToggled) .IsChecked(this, &FPoseAssetDetails::IsAdditiveChecked) [ SNew(STextBlock) .Text(LOCTEXT("AdditiveLabel", "Additive")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .ValueContent() .MinDesiredWidth(200.f) [ SNew(SHorizontalBox) // if additive, show base pose + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(4.0f,5.0f)) [ SNew(STextBlock) .Text(LOCTEXT("AdditiveBasePoseLabel", "Base Pose")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] // if additive, let them choose base pose + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f,5.0f)) [ SAssignNew(BasePoseComboBox, SSearchableComboBox) .OptionsSource(&BasePoseComboList) .OnGenerateWidget(this, &FPoseAssetDetails::MakeBasePoseComboWidget) .OnSelectionChanged(this, &FPoseAssetDetails::OnBasePoseChanged) .OnComboBoxOpening(this, &FPoseAssetDetails::OnBasePoseComboOpening) .InitiallySelectedItem(InitialSelectedPose) .IsEnabled(this, &FPoseAssetDetails::CanSelectBasePose) .Content() [ SNew(STextBlock) .Text(this, &FPoseAssetDetails::GetBasePoseComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(this, &FPoseAssetDetails::GetBasePoseComboBoxToolTip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f,5.0f)) [ // apply button SNew(SButton) .Text(this, &FPoseAssetDetails::GetButtonText) .ToolTipText(LOCTEXT("ApplySettingButton_Tooltip", "Apply Additive Setting changes")) .OnClicked(this, &FPoseAssetDetails::OnApplyAdditiveSettings) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &FPoseAssetDetails::CanApplySettings) ] ]
284 Объявляет — IDetailCategoryBuilder& SourceCategory = DetailBuilder.EditCategory("Source");
285 Записывает в SourceAnimationPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPoseAsset, SourceAnimation))
287 Вызывает DetailBuilder.HideProperty(SourceAnimationPropertyHandle)
289 Объявляет — TSharedPtr<IPropertyHandle> SourceAnimationProperty = DetailBuilder.GetProperty(TEXT("SourceAnimation"));
290 Объявляет — IDetailPropertyRow& SourceAnimationRow = SourceCategory.AddProperty(SourceAnimationProperty);
291 Операция — SourceAnimationRow.CustomWidget() .NameContent() [ SourceAnimationPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .AutoHeight() [ SNew(SObjectPropertyEntryBox) .AllowedClass(UAnimSequence::StaticClass()) .OnShouldFilterAsset(this, &FPoseAssetDetails::ShouldFilterAsset) .PropertyHandle(SourceAnimationPropertyHandle) ] + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .AutoHeight() [ SNew(SButton) .Text(this, &FPoseAssetDetails::GetAnimationUpdateButtonText) .ToolTipText(LOCTEXT("UpdateSource_Tooltip", "Update Poses From Source Animation")) .OnClicked(this, &FPoseAssetDetails::OnUpdatePoseSourceAnimation) .IsEnabled(this, &FPoseAssetDetails::IsUpdateSourceEnabled) .HAlign(HAlign_Center) ] ]
```

<a id="sym-1028611"></a>

## FPoseAssetDetails::OnSourceAnimationChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 323 · function

```
void FPoseAssetDetails::OnSourceAnimationChanged(const FAssetData & AssetData)
```

AST · строки 323–326

```
325 Вызывает ensureAlways(SourceAnimationPropertyHandle->SetValue(AssetData) == FPropertyAccess::Result::Success)
325 Операция — ;
```

<a id="sym-1028612"></a>

## FPoseAssetDetails::ShouldFilterAsset

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 328 · function

```
bool FPoseAssetDetails::ShouldFilterAsset(const FAssetData & AssetData)
```

AST · строки 328–336

```
330 Если (TargetSkeleton.IsValid())
332   Возвращает !TargetSkeleton->IsCompatibleForEditor(AssetData)
335 Возвращает true
```

<a id="sym-1028613"></a>

## FPoseAssetDetails::GetButtonText

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 338 · function

```
FText FPoseAssetDetails::GetButtonText() const
```

AST · строки 338–363

```
340 Если (PoseAsset.IsValid())
342   Объявляет — bool bIsAdditiveAsset = PoseAsset->IsValidAdditive();
343   Если (bCachedAdditive != bIsAdditiveAsset)
345     Если (bCachedAdditive)
347       Возвращает LOCTEXT("ApplyPose_ConvertToAdditive_Label", "Convert To Additive Pose")
349     Иначе
351       Возвращает LOCTEXT("ApplyPose_ConvertToFull_Label", "Convert To Full Pose")
355   Если (bIsAdditiveAsset && CachedBasePoseIndex != PoseAsset->GetBasePoseIndex())
357     Возвращает LOCTEXT("ApplyPose_RecalculateAdditive_Label", "Apply New Base Pose")
362 Возвращает LOCTEXT("ApplyPose_Apply_Label", "Apply")
```

<a id="sym-1028614"></a>

## FPoseAssetDetails::CanSelectBasePose

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 365 · function

```
bool FPoseAssetDetails::CanSelectBasePose() const
```

AST · строки 365–368

```
367 Возвращает (bCachedAdditive)
```

<a id="sym-1028615"></a>

## FPoseAssetDetails::MakeBasePoseComboWidget

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 370 · function

```
TSharedRef<SWidget> FPoseAssetDetails::MakeBasePoseComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 370–373

```
372 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem)).Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1028616"></a>

## FPoseAssetDetails::RefreshBasePoseChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 375 · function

```
void FPoseAssetDetails::RefreshBasePoseChanged()
```

AST · строки 375–407

```
377 Если (PoseAsset.IsValid())
379   Вызывает BasePoseComboList.Reset()
381   Объявляет — TSharedPtr<FString> SelectedItem = BasePoseComboBox->GetSelectedItem();
382   Если (SelectedItem.IsValid())
384     Объявляет — FString SelectedString = *SelectedItem;
385     Записывает в CachedBasePoseIndex значение PoseAsset->GetPoseIndexByName(FName(*SelectedString))
387   Иначе
389     Записывает в CachedBasePoseIndex значение -1
392   Объявляет — TArray<FName> PoseNames = PoseAsset->GetPoseFNames();
394   Вызывает BasePoseComboList.Add(MakeShareable(new FString(REFERENCE_BASE_POSE_NAME)))
396   Если (PoseNames.Num() > 0)
399     Перебор — for (const auto& PoseName : PoseNames)
401       Вызывает BasePoseComboList.Add(MakeShareable(new FString(PoseName.ToString())))
405   Вызывает BasePoseComboBox->RefreshOptions()
```

<a id="sym-1028617"></a>

## FPoseAssetDetails::RegisterBasePoseChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 409 · function

```
void FPoseAssetDetails::RegisterBasePoseChanged()
```

AST · строки 409–416

```
411 Если (PoseAsset.IsValid() && !OnDelegatePoseListChanged.IsBound())
413   Записывает в OnDelegatePoseListChanged значение UPoseAsset::FOnPoseListChanged::CreateSP(this, &FPoseAssetDetails::RefreshBasePoseChanged)
414   Записывает в OnDelegatePoseListChangedDelegateHandle значение PoseAsset->RegisterOnPoseListChanged(OnDelegatePoseListChanged)
```

<a id="sym-1028618"></a>

## FPoseAssetDetails::OnBasePoseComboOpening

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 418 · function

```
void FPoseAssetDetails::OnBasePoseComboOpening()
```

AST · строки 418–425

```
420 Объявляет — TSharedPtr<FString> ComboStringPtr = GetBasePoseString(CachedBasePoseIndex);
421 Если (ComboStringPtr.IsValid())
423   Вызывает BasePoseComboBox->SetSelectedItem(ComboStringPtr)
```

<a id="sym-1028619"></a>

## FPoseAssetDetails::OnBasePoseChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 427 · function

```
void FPoseAssetDetails::OnBasePoseChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 427–443

```
430 Если (SelectInfo != ESelectInfo::Direct)
432   Объявляет — FString NewValue = *NewSelection.Get();
434   Если (NewValue == REFERENCE_BASE_POSE_NAME)
436     Записывает в CachedBasePoseIndex значение -1
438   Иначе
440     Записывает в CachedBasePoseIndex значение PoseAsset->GetPoseIndexByName(FName(*NewValue))
```

<a id="sym-1028620"></a>

## FPoseAssetDetails::GetBasePoseComboBoxContent

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 445 · function

```
FText FPoseAssetDetails::GetBasePoseComboBoxContent() const
```

AST · строки 445–448

```
447 Возвращает FText::FromString(*GetBasePoseString(CachedBasePoseIndex).Get())
```

<a id="sym-1028621"></a>

## FPoseAssetDetails::GetBasePoseComboBoxToolTip

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 450 · function

```
FText FPoseAssetDetails::GetBasePoseComboBoxToolTip() const
```

Возвращает результат LOCTEXT с аргументами "BasePoseComboToolTip", "Select Base Pose for the ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает LOCTEXT("BasePoseComboToolTip", "Select Base Pose for the ")
```

<a id="sym-1028622"></a>

## FPoseAssetDetails::GetBasePoseString

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 455 · function

```
TSharedPtr<FString> FPoseAssetDetails::GetBasePoseString(int32 InBasePoseIndex) const
```

AST · строки 455–476

```
457 Если (PoseAsset.IsValid())
459   Объявляет — FName BasePoseName = PoseAsset->GetPoseNameByIndex(InBasePoseIndex);
460   Если (BasePoseName != NAME_None)
462     Объявляет — FString BasePoseNameString = BasePoseName.ToString();
464     Цикл — for (int32 Index = 1; Index < BasePoseComboList.Num(); ++Index)
466       Если (BasePoseNameString == *BasePoseComboList[Index])
468         Возвращает BasePoseComboList[Index]
475 Возвращает BasePoseComboList[0]
```

<a id="sym-1028623"></a>

## FPoseAssetDetails::CachePoseAssetData

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 477 · function

```
void FPoseAssetDetails::CachePoseAssetData()
```

AST · строки 477–481

```
479 Записывает в bCachedAdditive значение PoseAsset->IsValidAdditive()
480 Записывает в CachedBasePoseIndex значение PoseAsset->GetBasePoseIndex()
```

<a id="sym-1028624"></a>

## FPoseAssetDetails::MakeRetargetSourceComboWidget

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 483 · function

```
TSharedRef<SWidget> FPoseAssetDetails::MakeRetargetSourceComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 483–486

```
485 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem)).Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1028625"></a>

## FPoseAssetDetails::DelegateRetargetSourceChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 488 · function

```
void FPoseAssetDetails::DelegateRetargetSourceChanged()
```

AST · строки 488–505

```
490 Если (TargetSkeleton.IsValid())
493   Вызывает RetargetSourceComboList.Empty()
495   Вызывает RetargetSourceComboList.Add(MakeShareable(new FString(DEFAULT_RETARGET_SOURCE_NAME)))
498   Цикл — for (auto Iter = TargetSkeleton->AnimRetargetSources.CreateConstIterator(); Iter; ++Iter)
500     Вызывает RetargetSourceComboList.Add(MakeShareable(new FString(Iter.Key().ToString())))
503   Вызывает RetargetSourceComboBox->RefreshOptions()
```

<a id="sym-1028626"></a>

## FPoseAssetDetails::RegisterRetargetSourceChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 507 · function

```
void FPoseAssetDetails::RegisterRetargetSourceChanged()
```

AST · строки 507–514

```
509 Если (TargetSkeleton.IsValid() && !OnDelegateRetargetSourceChanged.IsBound())
511   Записывает в OnDelegateRetargetSourceChanged значение USkeleton::FOnRetargetSourceChanged::CreateSP(this, &FPoseAssetDetails::DelegateRetargetSourceChanged)
512   Записывает в OnDelegateRetargetSourceChangedDelegateHandle значение TargetSkeleton->RegisterOnRetargetSourceChanged(OnDelegateRetargetSourceChanged)
```

<a id="sym-1028627"></a>

## FPoseAssetDetails::OnRetargetSourceComboOpening

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 516 · function

```
void FPoseAssetDetails::OnRetargetSourceComboOpening()
```

AST · строки 516–527

```
518 Объявляет — FName RetargetSourceName;
519 Если (RetargetSourceNameHandler->GetValue(RetargetSourceName) != FPropertyAccess::Result::MultipleValues)
521   Объявляет — TSharedPtr<FString> ComboStringPtr = GetRetargetSourceString(RetargetSourceName);
522   Если (ComboStringPtr.IsValid())
524     Вызывает RetargetSourceComboBox->SetSelectedItem(ComboStringPtr)
```

<a id="sym-1028628"></a>

## FPoseAssetDetails::OnRetargetSourceChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 529 · function

```
void FPoseAssetDetails::OnRetargetSourceChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 529–543

```
532 Если (SelectInfo != ESelectInfo::Direct)
534   Объявляет — FString NewValue = *NewSelection.Get();
536   Если (NewValue == DEFAULT_RETARGET_SOURCE_NAME)
538     Записывает в NewValue значение TEXT("")
541   Вызывает ensure(RetargetSourceNameHandler->SetValue(NewValue) == FPropertyAccess::Result::Success)
```

<a id="sym-1028629"></a>

## FPoseAssetDetails::GetRetargetSourceComboBoxContent

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 545 · function

```
FText FPoseAssetDetails::GetRetargetSourceComboBoxContent() const
```

AST · строки 545–554

```
547 Объявляет — FName RetargetSourceName;
548 Если (RetargetSourceNameHandler->GetValue(RetargetSourceName) == FPropertyAccess::Result::MultipleValues)
550   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
553 Возвращает FText::FromString(*GetRetargetSourceString(RetargetSourceName).Get())
```

<a id="sym-1028630"></a>

## FPoseAssetDetails::GetRetargetSourceComboBoxToolTip

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 556 · function

```
FText FPoseAssetDetails::GetRetargetSourceComboBoxToolTip() const
```

Возвращает результат LOCTEXT с аргументами "RetargetSourceComboToolTip", "When retargeting, this pose will be used as a base of animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает LOCTEXT("RetargetSourceComboToolTip", "When retargeting, this pose will be used as a base of animation")
```

<a id="sym-1028631"></a>

## FPoseAssetDetails::GetRetargetSourceString

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 561 · function

```
TSharedPtr<FString> FPoseAssetDetails::GetRetargetSourceString(FName RetargetSourceName) const
```

AST · строки 561–575

```
563 Объявляет — FString RetargetSourceString = RetargetSourceName.ToString();
566 Цикл — for (int32 Index = 1; Index < RetargetSourceComboList.Num(); ++Index)
568   Если (RetargetSourceString == *RetargetSourceComboList[Index])
570     Возвращает RetargetSourceComboList[Index]
574 Возвращает RetargetSourceComboList[0]
```

<a id="sym-1028632"></a>

## FPoseAssetDetails::UpdateRetargetSourceAssetDataVisibility

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 577 · function

```
EVisibility FPoseAssetDetails::UpdateRetargetSourceAssetDataVisibility() const
```

AST с фрагментами · строки 577–590

```
579 Если (UPoseAsset* Pose = PoseAsset.Get())
581   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!Pose->RetargetSourceAsset.IsNull())
584   Возвращает EVisibility::Visible
586   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
589 Возвращает EVisibility::Collapsed
```

<a id="sym-1028633"></a>

## FPoseAssetDetails::UpdateRetargetSourceAssetData

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 592 · function

```
FReply FPoseAssetDetails::UpdateRetargetSourceAssetData()
```

AST · строки 592–596

```
594 Вызывает RetargetSourceAssetHandle->NotifyPostChange(EPropertyChangeType::Unspecified)
595 Возвращает FReply::Handled()
```

<a id="sym-1028634"></a>

## FPoseAssetDetails::CanApplySettings

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 598 · function

```
EVisibility FPoseAssetDetails::CanApplySettings() const
```

AST · строки 598–607

```
600 Если (PoseAsset.IsValid())
602   Объявляет — bool bIsAdditiveAsset = PoseAsset->IsValidAdditive();
603   Возвращает (bCachedAdditive != bIsAdditiveAsset || (bIsAdditiveAsset && CachedBasePoseIndex != PoseAsset->GetBasePoseIndex())) ? EVisibility::Visible : EVisibility::Collapsed
606 Возвращает EVisibility::Collapsed
```

<a id="sym-1028635"></a>

## FPoseAssetDetails::OnApplyAdditiveSettings

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 609 · function

```
FReply FPoseAssetDetails::OnApplyAdditiveSettings()
```

AST · строки 609–620

```
611 Если (PoseAsset.IsValid())
613   Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyAdditiveSetting_Transaction", "Apply Additive Setting"));
614   Вызывает PoseAsset->Modify()
616   Вызывает PoseAsset->ConvertSpace(bCachedAdditive, CachedBasePoseIndex)
619 Возвращает FReply::Handled()
```

<a id="sym-1028636"></a>

## FPoseAssetDetails::~FPoseAssetDetails

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 622 · function

```
FPoseAssetDetails::~FPoseAssetDetails()
```

AST · строки 622–633

```
624 Если (TargetSkeleton.IsValid() && OnDelegateRetargetSourceChanged.IsBound())
626   Вызывает TargetSkeleton->UnregisterOnRetargetSourceChanged(OnDelegateRetargetSourceChangedDelegateHandle)
629 Если (PoseAsset.IsValid() && OnDelegatePoseListChanged.IsBound())
631   Вызывает PoseAsset->UnregisterOnPoseListChanged(OnDelegatePoseListChangedDelegateHandle)
```

<a id="sym-1028637"></a>

## FPoseAssetDetails::OnAdditiveToggled

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 635 · function

```
void FPoseAssetDetails::OnAdditiveToggled(ECheckBoxState NewCheckedState)
```

AST · строки 635–638

```
637 Записывает в bCachedAdditive значение NewCheckedState == ECheckBoxState::Checked
```

<a id="sym-1028638"></a>

## FPoseAssetDetails::IsAdditiveChecked

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 640 · function

```
ECheckBoxState FPoseAssetDetails::IsAdditiveChecked() const
```

AST · строки 640–643

```
642 Возвращает (bCachedAdditive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
```

<a id="sym-1028639"></a>

## FPoseAssetDetails::OnUpdatePoseSourceAnimation

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 646 · function

```
FReply FPoseAssetDetails::OnUpdatePoseSourceAnimation()
```

AST · строки 646–696

```
648 Если (PoseAsset.IsValid())
650   Объявляет — UObject* ObjectSet;
651   Вызывает SourceAnimationPropertyHandle->GetValue(ObjectSet)
653   Объявляет — UAnimSequence* AnimSequenceSelected = Cast<UAnimSequence>(ObjectSet);
654   Если (AnimSequenceSelected && PoseAsset->GetSkeleton()->IsCompatibleForEditor(AnimSequenceSelected->GetSkeleton()))
656     Объявляет — FScopedTransaction Transaction(LOCTEXT("UpdatePoseSourceAnimation_Transaction", "Update Pose"));
657     Вызывает PoseAsset->Modify()
658     Вызывает PoseAsset->UpdatePoseFromAnimation(AnimSequenceSelected)
660     Объявляет — FFormatNamedArguments Args;
661     Вызывает Args.Add(TEXT("AssetName"), FText::FromString(PoseAsset->GetName()))
662     Вызывает Args.Add(TEXT("SourceAsset"), FText::FromString(AnimSequenceSelected->GetName()))
663     Объявляет — FText ResultText = FText::Format(LOCTEXT("PoseAssetSourceHasBeenUpdated", "PoseAsset {AssetName} has been updated from {SourceAsset}"), Args);
665     Объявляет — FNotificationInfo Info(ResultText);
666     Записывает в Info.bFireAndForget значение true
667     Записывает в Info.bUseLargeFont значение false
669     Объявляет — TSharedPtr<SNotificationItem> Item = FSlateNotificationManager::Get().AddNotification(Info);
670     Если (Item.IsValid())
672       Вызывает Item->SetCompletionState(SNotificationItem::CS_Success)
675   Иначе
678     Объявляет — FFormatNamedArguments Args;
679     Вызывает Args.Add(TEXT("AssetName"), FText::FromString(PoseAsset->GetName()))
680     Вызывает Args.Add(TEXT("SourceAsset"), FText::FromString(GetNameSafe(AnimSequenceSelected)))
681     Вызывает Args.Add(TEXT("SkeletonName"), FText::FromString(GetNameSafe(PoseAsset->GetSkeleton())))
682     Объявляет — FText ResultText = FText::Format(LOCTEXT("UpdatePoseWithInvalidSkeleton", "Source Asset {SourceAsset} is invalid or does not have a compatible skeleton {SkeletonName} with {AssetName}"), Args);
684     Объявляет — FNotificationInfo Info(ResultText);
685     Записывает в Info.bFireAndForget значение true
686     Записывает в Info.bUseLargeFont значение true
688     Объявляет — TSharedPtr<SNotificationItem> Item = FSlateNotificationManager::Get().AddNotification(Info);
689     Если (Item.IsValid())
691       Вызывает Item->SetCompletionState(SNotificationItem::CS_Fail)
695 Возвращает FReply::Handled()
```

<a id="sym-1028640"></a>

## FPoseAssetDetails::IsUpdateSourceEnabled

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 698 · function

```
bool FPoseAssetDetails::IsUpdateSourceEnabled() const
```

AST · строки 698–710

```
700 Объявляет — const UObject* ObjectSet;
701 Вызывает SourceAnimationPropertyHandle->GetValue(ObjectSet)
703 Объявляет — const UAnimSequence* AnimSequenceSelected = Cast<UAnimSequence>(ObjectSet);
704 Если (AnimSequenceSelected && PoseAsset.IsValid())
706   Возвращает (PoseAsset->SourceAnimation && PoseAsset->GetSourceAnimationGuid() != PoseAsset->SourceAnimationRawDataGUID)
709 Возвращает false
```

<a id="sym-1028641"></a>

## FPoseAssetDetails::GetAnimationUpdateButtonText

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.cpp, строка 712 · function

```
FText FPoseAssetDetails::GetAnimationUpdateButtonText() const
```

AST · строки 712–720

```
714 Если (PoseAsset.IsValid() && !PoseAsset->SourceAnimationRawDataGUID.IsValid())
716   Возвращает LOCTEXT("RestoreSource_Label", "Restore Source")
719 Возвращает LOCTEXT("UpdateSource_Label", "Update Source")
```

<a id="sym-1028642"></a>

## FPoseAssetDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 32 · prototype

```
TSharedRef<IDetailCustomization> FPoseAssetDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028609)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028643"></a>

## FPoseAssetDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 35 · prototype

```
void FPoseAssetDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028610)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028644"></a>

## FPoseAssetDetails::~FPoseAssetDetails

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 37 · prototype

```
FPoseAssetDetails::~FPoseAssetDetails()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028636)

<a id="sym-1028645"></a>

## FPoseAssetDetails::MakeRetargetSourceComboWidget

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 51 · prototype

```
TSharedRef<SWidget> FPoseAssetDetails::MakeRetargetSourceComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028624)

<a id="sym-1028646"></a>

## FPoseAssetDetails::OnRetargetSourceChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 52 · prototype

```
void FPoseAssetDetails::OnRetargetSourceChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028628)

<a id="sym-1028647"></a>

## FPoseAssetDetails::GetRetargetSourceComboBoxContent

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 53 · prototype

```
FText FPoseAssetDetails::GetRetargetSourceComboBoxContent() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028629)

<a id="sym-1028648"></a>

## FPoseAssetDetails::GetRetargetSourceComboBoxToolTip

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 54 · prototype

```
FText FPoseAssetDetails::GetRetargetSourceComboBoxToolTip() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028630)

<a id="sym-1028649"></a>

## FPoseAssetDetails::OnRetargetSourceComboOpening

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 55 · prototype

```
void FPoseAssetDetails::OnRetargetSourceComboOpening()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028627)

<a id="sym-1028650"></a>

## FPoseAssetDetails::GetRetargetSourceString

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 56 · prototype

```
TSharedPtr<FString> FPoseAssetDetails::GetRetargetSourceString(FName RetargetSourceName) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028631)

<a id="sym-1028651"></a>

## FPoseAssetDetails::UpdateRetargetSourceAssetDataVisibility

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 57 · prototype

```
EVisibility FPoseAssetDetails::UpdateRetargetSourceAssetDataVisibility() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028632)

<a id="sym-1028652"></a>

## FPoseAssetDetails::UpdateRetargetSourceAssetData

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 58 · prototype

```
FReply FPoseAssetDetails::UpdateRetargetSourceAssetData()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028633)

<a id="sym-1028653"></a>

## FPoseAssetDetails::RegisterRetargetSourceChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 62 · prototype

```
void FPoseAssetDetails::RegisterRetargetSourceChanged()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028626)

<a id="sym-1028654"></a>

## FPoseAssetDetails::DelegateRetargetSourceChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 63 · prototype

```
void FPoseAssetDetails::DelegateRetargetSourceChanged()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028625)

<a id="sym-1028655"></a>

## FPoseAssetDetails::OnAdditiveToggled

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 66 · prototype

```
void FPoseAssetDetails::OnAdditiveToggled(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028637)

Комментарий исходника

```
additive setting
```

<a id="sym-1028656"></a>

## FPoseAssetDetails::IsAdditiveChecked

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 67 · prototype

```
ECheckBoxState FPoseAssetDetails::IsAdditiveChecked() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028638)

<a id="sym-1028657"></a>

## FPoseAssetDetails::MakeBasePoseComboWidget

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 73 · prototype

```
TSharedRef<SWidget> FPoseAssetDetails::MakeBasePoseComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028615)

<a id="sym-1028658"></a>

## FPoseAssetDetails::OnBasePoseChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 74 · prototype

```
void FPoseAssetDetails::OnBasePoseChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028619)

<a id="sym-1028659"></a>

## FPoseAssetDetails::GetBasePoseComboBoxContent

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 75 · prototype

```
FText FPoseAssetDetails::GetBasePoseComboBoxContent() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028620)

<a id="sym-1028660"></a>

## FPoseAssetDetails::GetBasePoseComboBoxToolTip

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 76 · prototype

```
FText FPoseAssetDetails::GetBasePoseComboBoxToolTip() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028621)

<a id="sym-1028661"></a>

## FPoseAssetDetails::OnBasePoseComboOpening

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 77 · prototype

```
void FPoseAssetDetails::OnBasePoseComboOpening()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028618)

<a id="sym-1028662"></a>

## FPoseAssetDetails::GetBasePoseString

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 78 · prototype

```
TSharedPtr<FString> FPoseAssetDetails::GetBasePoseString(int32 InBasePoseIndex) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028622)

<a id="sym-1028663"></a>

## FPoseAssetDetails::CanSelectBasePose

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 79 · prototype

```
bool FPoseAssetDetails::CanSelectBasePose() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028614)

<a id="sym-1028664"></a>

## FPoseAssetDetails::RegisterBasePoseChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 82 · prototype

```
void FPoseAssetDetails::RegisterBasePoseChanged()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028617)

<a id="sym-1028665"></a>

## FPoseAssetDetails::RefreshBasePoseChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 83 · prototype

```
void FPoseAssetDetails::RefreshBasePoseChanged()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028616)

<a id="sym-1028666"></a>

## FPoseAssetDetails::CachePoseAssetData

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 87 · prototype

```
void FPoseAssetDetails::CachePoseAssetData()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028623)

<a id="sym-1028667"></a>

## FPoseAssetDetails::CanApplySettings

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 89 · prototype

```
EVisibility FPoseAssetDetails::CanApplySettings() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028634)

<a id="sym-1028668"></a>

## FPoseAssetDetails::OnApplyAdditiveSettings

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 90 · prototype

```
FReply FPoseAssetDetails::OnApplyAdditiveSettings()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028635)

<a id="sym-1028669"></a>

## FPoseAssetDetails::OnSourceAnimationChanged

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 94 · prototype

```
void FPoseAssetDetails::OnSourceAnimationChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028611)

Комментарий исходника

```
replacing source animation
```

<a id="sym-1028670"></a>

## FPoseAssetDetails::ShouldFilterAsset

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 95 · prototype

```
bool FPoseAssetDetails::ShouldFilterAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028612)

<a id="sym-1028671"></a>

## FPoseAssetDetails::OnUpdatePoseSourceAnimation

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 96 · prototype

```
FReply FPoseAssetDetails::OnUpdatePoseSourceAnimation()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028639)

<a id="sym-1028672"></a>

## FPoseAssetDetails::IsUpdateSourceEnabled

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 97 · prototype

```
bool FPoseAssetDetails::IsUpdateSourceEnabled() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028640)

<a id="sym-1028673"></a>

## FPoseAssetDetails::GetAnimationUpdateButtonText

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 98 · prototype

```
FText FPoseAssetDetails::GetAnimationUpdateButtonText() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028641)

<a id="sym-1028674"></a>

## FPoseAssetDetails::GetButtonText

Source/Editor/DetailCustomizations/Private/PoseAssetDetails.h, строка 100 · prototype

```
FText FPoseAssetDetails::GetButtonText() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028613)

<a id="sym-1028675"></a>

## FCategoryOrGroup::FCategoryOrGroup

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 82 · function

```
FCategoryOrGroup::FCategoryOrGroup(IDetailCategoryBuilder & NewCategory)
```

AST · строки 82–85

```
83 Инициализирует — : Category(&NewCategory) , Group(nullptr)
85 Пустое тело функции.
```

<a id="sym-1028676"></a>

## FCategoryOrGroup::FCategoryOrGroup

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 87 · function

```
FCategoryOrGroup::FCategoryOrGroup(IDetailGroup & NewGroup)
```

AST · строки 87–90

```
88 Инициализирует — : Category(nullptr) , Group(&NewGroup)
90 Пустое тело функции.
```

<a id="sym-1028677"></a>

## FCategoryOrGroup::FCategoryOrGroup

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 92 · function

```
FCategoryOrGroup::FCategoryOrGroup()
```

AST · строки 92–95

```
93 Инициализирует — : Category(nullptr) , Group(nullptr)
95 Пустое тело функции.
```

<a id="sym-1028678"></a>

## FCategoryOrGroup::AddProperty

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 97 · function

```
IDetailPropertyRow & FCategoryOrGroup::AddProperty(TSharedRef<IPropertyHandle> PropertyHandle)
```

Границы Ctags · строки 97–107

```
99 Если (Category)
101   Возвращает Category->AddProperty(PropertyHandle)
103 Иначе
105   Возвращает Group->AddPropertyRow(PropertyHandle)
```

<a id="sym-1028679"></a>

## FCategoryOrGroup::AddGroup

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 109 · function

```
IDetailGroup & FCategoryOrGroup::AddGroup(FName GroupName,const FText & DisplayName)
```

Границы Ctags · строки 109–119

```
111 Если (Category)
113   Возвращает Category->AddGroup(GroupName, DisplayName)
115 Иначе
117   Возвращает Group->AddGroup(GroupName, DisplayName)
```

<a id="sym-1028680"></a>

## FCategoryOrGroup::IsValid

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 121 · function

```
bool FCategoryOrGroup::IsValid() const
```

AST · строки 121–124

```
123 Возвращает Group || Category
```

<a id="sym-1028681"></a>

## FPostProcessGroup::IsValid

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 151 · function

```
bool FPostProcessGroup::IsValid() const
```

AST · строки 151–154

```
153 Возвращает !RawGroupName.IsEmpty() && !DisplayName.IsEmpty() && RootCategory.IsValid()
```

<a id="sym-1028682"></a>

## FPostProcessGroup::FPostProcessGroup

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 156 · function

```
FPostProcessGroup::FPostProcessGroup()
```

AST · строки 156–159

```
157 Инициализирует — : RootCategory() , Detail()
159 Пустое тело функции.
```

<a id="sym-1028683"></a>

## FPostProcessRayTracingDisabledWarning::DisplayRayTracingDisabledWarning

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 167 · function

```
void FPostProcessRayTracingDisabledWarning::DisplayRayTracingDisabledWarning()
```

AST · строки 167–220

```
169 Объявляет — bool bSuppressNotification = false;
170 Вызывает GConfig->GetBool(TEXT("PostProcess"), TEXT("SuppressEnableRayTracingNotification"), bSuppressNotification, GEditorPerProjectIni)
172 Если (bSuppressNotification)
174   Завершает вызов без значения
177 Объявляет — static IConsoleVariable* RayTracingCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing"));
178 Объявляет — static const auto LumenUseHardwareRayTracingCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Lumen.HardwareRayTracing"));
179 Объявляет — const bool bRayTracingEnabled = RayTracingCVar->GetInt() != 0;
180 Объявляет — const bool bLumenRayTracingEnabled = LumenUseHardwareRayTracingCVar->GetValueOnAnyThread() != 0;
182 Если (bRayTracingEnabled && bLumenRayTracingEnabled)
184   Завершает вызов без значения
187 Если (NotificationPtr.IsValid())
189   Завершает вызов без значения
192 Объявляет — const FText WarningText =LOCTEXT("RayTracedTranslucencyWarning", "The following Project Settings must be enabled for Ray Traced Translucency:\n" "- Hardware Ray Tracing: Support HWRT\n" "- Lumen: Use HWRT When Available");
197 Объявляет — FNotificationInfo Warning(WarningText);
198 Записывает в Warning.bFireAndForget значение false
199 Записывает в Warning.bUseLargeFont значение false
200 Записывает в Warning.bUseThrobber значение false
201 Записывает в Warning.bUseSuccessFailIcons значение false
202 Записывает в Warning.WidthOverride значение 400.0f
204 Вызывает Warning.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("RawTracedTranslucencyWarning_Enable", "Enable"), LOCTEXT("RawTracedTranslucencyWarning_EnableToolTip", "Enable Support Hardware Ray Tracing and Use Hardware Ray Tracing When Available in your project settings"), FSimpleDelegate::CreateStatic(&EnableRayTracingSettings)))
209 Вызывает Warning.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("RawTracedTranslucencyWarning_NotNow", "Not Now"), LOCTEXT("RawTracedTranslucencyWarning_NotNowToolTip", "Don't enable Support Hardware Ray Tracing and Use Hardware Ray Tracing When Available"), FSimpleDelegate::CreateStatic(&CloseNotification)))
214 Записывает в Warning.CheckBoxState значение TAttribute<ECheckBoxState>::Create(&GetSuppressNotificationCheckboxState)
215 Записывает в Warning.CheckBoxStateChanged значение FOnCheckStateChanged::CreateStatic(&SetSuppressNotification)
216 Записывает в Warning.CheckBoxText значение LOCTEXT("RayTracedTranslucencyWarning_SuppressCheckBox", "Don't show this again")
218 Записывает в NotificationPtr значение FSlateNotificationManager::Get().AddNotification(Warning)
219 Вызывает NotificationPtr.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-1028684"></a>

## FPostProcessRayTracingDisabledWarning::GetSuppressNotificationCheckboxState

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 223 · function

```
ECheckBoxState FPostProcessRayTracingDisabledWarning::GetSuppressNotificationCheckboxState()
```

AST · строки 223–228

```
225 Объявляет — bool bSuppressNotification = false;
226 Вызывает GConfig->GetBool(TEXT("PostProcess"), TEXT("SuppressEnableRayTracingNotification"), bSuppressNotification, GEditorPerProjectIni)
227 Возвращает bSuppressNotification ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1028685"></a>

## FPostProcessRayTracingDisabledWarning::SetSuppressNotification

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 230 · function

```
void FPostProcessRayTracingDisabledWarning::SetSuppressNotification(ECheckBoxState NewState)
```

AST · строки 230–235

```
233 Объявляет — const bool bSuppressNotification = (NewState == ECheckBoxState::Checked);
234 Вызывает GConfig->SetBool(TEXT("PostProcess"), TEXT("SuppressEnableRayTracingNotification"), bSuppressNotification, GEditorPerProjectIni)
```

<a id="sym-1028686"></a>

## FPostProcessRayTracingDisabledWarning::EnableRayTracingSettings

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 237 · function

```
void FPostProcessRayTracingDisabledWarning::EnableRayTracingSettings()
```

AST · строки 237–264

```
239 Объявляет — static IConsoleVariable* RayTracingCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing"));
240 Вызывает RayTracingCVar->Set(true)
242 Объявляет — static IConsoleVariable* LumenUseHardwareRayTracingCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Lumen.HardwareRayTracing"));
243 Вызывает LumenUseHardwareRayTracingCVar->Set(true)
245 Объявляет — URendererSettings* const RendererSettings = GetMutableDefault<URendererSettings>();
246 Записывает в RendererSettings->bEnableRayTracing значение true
247 Записывает в RendererSettings->bUseHardwareRayTracingForLumen значение true
249 Объявляет — auto UpdatePropertyValue = [RendererSettings](const FName& PropertyName) { FProperty* Property = RendererSettings->GetClass()->FindPropertyByName(PropertyName); FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet, {RendererSettings}); RendererSettings->PostEditChangeProperty(PropertyChangedEvent); RendererSettings->UpdateSinglePropertyInConfigFile(Property, RendererSettings->GetDefaultConfigFilename()); };
258 Вызывает UpdatePropertyValue(GET_MEMBER_NAME_CHECKED(URendererSettings, bEnableRayTracing))
259 Вызывает UpdatePropertyValue(GET_MEMBER_NAME_CHECKED(URendererSettings, bUseHardwareRayTracingForLumen))
261 Вызывает FModuleManager::GetModuleChecked<ISettingsEditorModule>("SettingsEditor").OnApplicationRestartRequired()
263 Вызывает CloseNotification()
```

<a id="sym-1028687"></a>

## FPostProcessRayTracingDisabledWarning::EnableRayTracingSettings::__anon528743530102

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 250 · function

```
FPostProcessRayTracingDisabledWarning::EnableRayTracingSettings::__anon528743530102(const FName& PropertyName)
```

Лямбда AST · строки 250–256

```
249 Захват лямбды — [RendererSettings]
251 Объявляет — FProperty* Property = RendererSettings->GetClass()->FindPropertyByName(PropertyName);
253 Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet, {RendererSettings});
254 Вызывает RendererSettings->PostEditChangeProperty(PropertyChangedEvent)
255 Вызывает RendererSettings->UpdateSinglePropertyInConfigFile(Property, RendererSettings->GetDefaultConfigFilename())
```

<a id="sym-1028688"></a>

## FPostProcessRayTracingDisabledWarning::CloseNotification

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 266 · function

```
void FPostProcessRayTracingDisabledWarning::CloseNotification()
```

AST · строки 266–275

```
268 Если (NotificationPtr.IsValid())
270   Вызывает NotificationPtr.Pin()->SetCompletionState(SNotificationItem::CS_Success)
271   Вызывает NotificationPtr.Pin()->ExpireAndFadeout()
274 Вызывает NotificationPtr.Reset()
```

<a id="sym-1028689"></a>

## MakeNameWidget

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 279 · function

```
TSharedRef<SWidget> MakeNameWidget(FText LocalizedDisplayName,TOptional<FText> LocalizedToolTip)
```

AST · строки 279–301

```
281 Объявляет — TSharedRef<STextBlock> TextBlock = SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LocalizedDisplayName);
286 Если (LocalizedToolTip.IsSet() && !LocalizedToolTip->IsEmpty())
288   Вызывает TextBlock->SetToolTipText(LocalizedToolTip.GetValue())
291 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(FMargin(0, 2, 0, 2)) //.OnClicked(this, &FDetailGroup::OnNameClicked) .ForegroundColor(FSlateColor::UseForeground()) .Content() [ TextBlock ]
```

<a id="sym-1028690"></a>

## GetRenderFeedbackForActiveViewport

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 303 · function

```
bool GetRenderFeedbackForActiveViewport(FRenderViewportFeedback & OutValue)
```

AST · строки 303–334

```
305 Объявляет — static FLevelEditorModule* LevelEditorModule = nullptr;
306 Если (!LevelEditorModule && FModuleManager::Get().IsModuleLoaded("LevelEditor"))
308   Записывает в LevelEditorModule значение &FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor")
311 Если (!LevelEditorModule)
313   Возвращает false
316 Объявляет — const TSharedPtr<SLevelViewport> ActiveLevelViewport = LevelEditorModule->GetFirstActiveLevelViewport();
317 Если (!ActiveLevelViewport)
319   Возвращает false
322 Объявляет — FLevelEditorViewportClient& ViewportClient = ActiveLevelViewport->GetLevelViewportClient();
323 Если (ViewportClient.RenderViewportFeedback)
325   Записывает в OutValue значение ViewportClient.RenderViewportFeedback->Data()
326   Возвращает true
328 Иначе
331   Записывает в ViewportClient.RenderViewportFeedback значение MakeShared<UE::RenderViewportFeedback::FReceiver>()
332   Возвращает false
```

<a id="sym-1028691"></a>

## CustomizeGroup

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 336 · prototype

```
void CustomizeGroup(FPostProcessGroup & Owner,TSharedRef<IPropertyHandle> & StructPropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028694)

<a id="sym-1028692"></a>

## MakeDetail

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 338 · function

```
void MakeDetail(FPostProcessGroup & Elem,TMap<FString,FPostProcessGroup> & NameToGroupMap,TSharedRef<IPropertyHandle> & StructPropertyHandle)
```

AST · строки 338–358

```
340 Если (Elem.Detail.IsValid())
342   Завершает вызов без значения
345 Объявляет — FCategoryOrGroup* ParentDetail;
346 Объявляет — int _;
347 Объявляет — bool bIsRoot = !Elem.ParentPath.FindChar('|', _);
348 Если (bIsRoot)
350   Записывает в ParentDetail значение &Elem.RootCategory
352 Иначе
354   Записывает в ParentDetail значение &NameToGroupMap.Find(Elem.ParentPath)->Detail
356 Записывает в Elem.Detail значение ParentDetail->AddGroup(*Elem.RawGroupName, FText::FromString(Elem.DisplayName))
357 Вызывает CustomizeGroup(Elem, StructPropertyHandle)
```

<a id="sym-1028693"></a>

## FindOrCreateGroup

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 360 · function

```
FPostProcessGroup * FindOrCreateGroup(TMap<FString,FPostProcessGroup> & NameToGroupMap,FCategoryOrGroup * Root,FStringView GroupPath,TSharedRef<IPropertyHandle> & StructPropertyHandle)
```

AST · строки 360–406

```
362 Объявляет — FPostProcessGroup* PPGroup = NameToGroupMap.Find(FString(GroupPath));
364 Если (!PPGroup)
366   Объявляет — int32 LastSeperator;
367   Объявляет — bool bIsRoot = !GroupPath.FindLastChar('|', LastSeperator);
368   Если (bIsRoot)
370     Возвращает nullptr
372   Иначе
374     Записывает в PPGroup значение &NameToGroupMap.Add(FString(GroupPath))
379 Если (!PPGroup->IsValid())
381   Записывает в PPGroup->RootCategory значение *Root
382   Записывает в PPGroup->RawGroupName значение GroupPath
384   Объявляет — int32 LastSeparatorIndex;
385   Если (GroupPath.FindLastChar('|', LastSeparatorIndex))
387     Записывает в PPGroup->ParentPath значение GroupPath.Left(LastSeparatorIndex)
388     Объявляет — FPostProcessGroup* Parent = FindOrCreateGroup(NameToGroupMap, Root, PPGroup->ParentPath, StructPropertyHandle);
391     Если (Parent)
393       Вызывает MakeDetail(*Parent, NameToGroupMap, StructPropertyHandle)
396     Записывает в PPGroup->DisplayName значение GroupPath.RightChop(LastSeparatorIndex+1)
398   Иначе
401     Вызывает checkNoEntry()
405 Возвращает PPGroup
```

<a id="sym-1028694"></a>

## CustomizeGroup

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 408 · function

```
void CustomizeGroup(FPostProcessGroup & Group,TSharedRef<IPropertyHandle> & StructPropertyHandle)
```

AST · строки 408–462

```
410 Если (Group.RawGroupName == TEXT("Lens|Bloom|Gaussian"))
412   Записывает в Group.Alert значение FAlert { .Type = FAlert::EType::Warning, .Text = LOCTEXT("PostProcessBloomGaussianWarning", "Primary viewport currently shows convolution bloom"), .Visibility = MakeAttributeLambda([=, CurVisibility = EVisibility::Collapsed]() mutable { // Show if Gaussian bloom is selected, but not currently used in the viewport. // Visibility is updated only if we can access all the required data. FRenderViewportFeedback RenderViewportFeedback; if (GetRenderFeedbackForActiveViewport(RenderViewportFeedback)) { FPostProcessSettings* PostProcessSettings; if (StructPropertyHandle->GetValueData((void*&)PostProcessSettings) == FPropertyAccess::Success) { bool bBloomFFTSelected = PostProcessSettings->bOverride_BloomMethod && PostProcessSettings->BloomMethod == EBloomMethod::BM_FFT; CurVisibility = bBloomFFTSelected && RenderViewportFeedback.BloomMethod == EBloomMethod::BM_SOG ? EVisibility::Visible : EVisibility::Collapsed; } } return CurVisibility; }) }
436 Иначе
436   Если (Group.RawGroupName == TEXT("Lens|Bloom|Convolution"))
438     Записывает в Group.Alert значение FAlert { .Type = FAlert::EType::Warning, .Text = LOCTEXT("PostProcessBloomConvolutionWarning", "Primary viewport currently shows Gaussian bloom"), .Visibility = MakeAttributeLambda([=, CurVisibility = EVisibility::Collapsed]() mutable { // Show if convolution bloom is selected, but not currently used in the viewport. // Visibility is updated only if we can access all the required data. FRenderViewportFeedback RenderViewportFeedback; if (GetRenderFeedbackForActiveViewport(RenderViewportFeedback)) { FPostProcessSettings* PostProcessSettings; if (StructPropertyHandle->GetValueData((void*&)PostProcessSettings) == FPropertyAccess::Success) { bool bBloomSOGSelected = PostProcessSettings->bOverride_BloomMethod && PostProcessSettings->BloomMethod == EBloomMethod::BM_SOG; CurVisibility = bBloomSOGSelected && RenderViewportFeedback.BloomMethod == EBloomMethod::BM_FFT ? EVisibility::Visible : EVisibility::Collapsed; } } return CurVisibility; }) }
```

<a id="sym-1028695"></a>

## CustomizeGroup::__anon528743530202

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 416 · function

```
CustomizeGroup::__anon528743530202()
```

Лямбда AST · строки 416–433

```
415 Захват лямбды — [=, CurVisibility = EVisibility::Collapsed]
419 Объявляет — FRenderViewportFeedback RenderViewportFeedback;
420 Если (GetRenderFeedbackForActiveViewport(RenderViewportFeedback))
422   Объявляет — FPostProcessSettings* PostProcessSettings;
423   Если (StructPropertyHandle->GetValueData((void*&)PostProcessSettings) == FPropertyAccess::Success)
425     Объявляет — bool bBloomFFTSelected = PostProcessSettings->bOverride_BloomMethod && PostProcessSettings->BloomMethod == EBloomMethod::BM_FFT;
426     Записывает в CurVisibility значение bBloomFFTSelected && RenderViewportFeedback.BloomMethod == EBloomMethod::BM_SOG ? EVisibility::Visible : EVisibility::Collapsed
432 Возвращает CurVisibility
```

<a id="sym-1028696"></a>

## CustomizeGroup::__anon528743530302

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 442 · function

```
CustomizeGroup::__anon528743530302()
```

Лямбда AST · строки 442–459

```
441 Захват лямбды — [=, CurVisibility = EVisibility::Collapsed]
445 Объявляет — FRenderViewportFeedback RenderViewportFeedback;
446 Если (GetRenderFeedbackForActiveViewport(RenderViewportFeedback))
448   Объявляет — FPostProcessSettings* PostProcessSettings;
449   Если (StructPropertyHandle->GetValueData((void*&)PostProcessSettings) == FPropertyAccess::Success)
451     Объявляет — bool bBloomSOGSelected = PostProcessSettings->bOverride_BloomMethod && PostProcessSettings->BloomMethod == EBloomMethod::BM_SOG;
452     Записывает в CurVisibility значение bBloomSOGSelected && RenderViewportFeedback.BloomMethod == EBloomMethod::BM_FFT ? EVisibility::Visible : EVisibility::Collapsed
458 Возвращает CurVisibility
```

<a id="sym-1028697"></a>

## CustomizeProperty

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 465 · function

```
bool CustomizeProperty(TSharedPtr<IPropertyHandle> & PropertyHandle,FProperty * Property,const FName & CategoryFName,TSharedRef<IPropertyHandle> & StructHandle,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 465–536

```
467 Объявляет — static const FName ExposureCategory("Lens|Exposure");
468 Объявляет — static const FName TranslucencyCategory("Rendering Features|Translucency");
470 Если (CategoryFName == ExposureCategory)
472   Объявляет — static const auto VarDefaultAutoExposureExtendDefaultLuminanceRange = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultFeature.AutoExposure.ExtendDefaultLuminanceRange"));
473   Объявляет — const bool bExtendedLuminanceRange = VarDefaultAutoExposureExtendDefaultLuminanceRange->GetValueOnGameThread() == 1;
475   Если (bExtendedLuminanceRange)
477     Если (Property->GetName() == GET_MEMBER_NAME_CHECKED(FPostProcessSettings, AutoExposureMinBrightness))
479       Вызывает Property->SetMetaData(TEXT("DisplayName"), TEXT("Min EV100"))
481     Иначе
481       Если (Property->GetName() == GET_MEMBER_NAME_CHECKED(FPostProcessSettings, AutoExposureMaxBrightness))
483         Вызывает Property->SetMetaData(TEXT("DisplayName"), TEXT("Max EV100"))
485       Иначе
485         Если (Property->GetName() == GET_MEMBER_NAME_CHECKED(FPostProcessSettings, HistogramLogMin))
487           Вызывает Property->SetMetaData(TEXT("DisplayName"), TEXT("Histogram Min EV100"))
489         Иначе
489           Если (Property->GetName() == GET_MEMBER_NAME_CHECKED(FPostProcessSettings, HistogramLogMax))
491             Вызывает Property->SetMetaData(TEXT("DisplayName"), TEXT("Histogram Max EV100"))
496 Иначе
496   Если (CategoryFName == TranslucencyCategory)
498     Объявляет — TSharedPtr<IPropertyHandle> TranslucencyTypeHandle = StructHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPostProcessSettings, TranslucencyType));
499     Если (PropertyHandle->GetProperty()->GetFName() != TranslucencyTypeHandle->GetProperty()->GetName())
502       Объявляет — uint8 TranslucencyType = 0;
503       Вызывает TranslucencyTypeHandle->GetValue(TranslucencyType)
505       Объявляет — const FString& TranslucencyTypeMetaData = PropertyHandle->GetMetaData(TEXT("TranslucencyType"));
506       Объявляет — const FString& TranslucencyTypeName = StaticEnum<ETranslucencyType>()->GetNameStringByValue(TranslucencyType);
507       Если (!TranslucencyTypeMetaData.Equals(TranslucencyTypeName, ESearchCase::IgnoreCase))
509         Вызывает PropertyHandle->MarkHiddenByCustomization()
510         Возвращает false
513     Иначе
518       Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([StructHandle, &StructCustomizationUtils]() { TSharedPtr<IPropertyHandle> TranslucencyTypeHandle = StructHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPostProcessSettings, TranslucencyType)); uint8 TranslucencyType = 0; TranslucencyTypeHandle->GetValue(TranslucencyType); if (static_cast<ETranslucencyType>(TranslucencyType) == ETranslucencyType::RayTraced) { FPostProcessRayTracingDisabledWarning::DisplayRayTracingDisabledWarning(); } StructCustomizationUtils.GetPropertyUtilities()->ForceRefresh(); }))
535 Возвращает true
```

<a id="sym-1028698"></a>

## CustomizeProperty::__anon528743530402

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 519 · function

```
CustomizeProperty::__anon528743530402()
```

Лямбда AST · строки 519–531

```
518 Захват лямбды — [StructHandle, &StructCustomizationUtils]
520 Объявляет — TSharedPtr<IPropertyHandle> TranslucencyTypeHandle = StructHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPostProcessSettings, TranslucencyType));
522 Объявляет — uint8 TranslucencyType = 0;
523 Вызывает TranslucencyTypeHandle->GetValue(TranslucencyType)
525 Если (static_cast<ETranslucencyType>(TranslucencyType) == ETranslucencyType::RayTraced)
527   Вызывает FPostProcessRayTracingDisabledWarning::DisplayRayTracingDisabledWarning()
530 Вызывает StructCustomizationUtils.GetPropertyUtilities()->ForceRefresh()
```

<a id="sym-1028699"></a>

## FPostProcessSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 538 · function

```
void FPostProcessSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 538–677

```
540 Объявляет — uint32 NumChildren = 0;
541 Объявляет — FPropertyAccess::Result Result = StructPropertyHandle->GetNumChildren(NumChildren);
544 Объявляет — IDetailLayoutBuilder& LayoutBuilder = StructBuilder.GetParentCategory().GetParentLayout();
546 Объявляет — TMap<FString, FCategoryOrGroup> NameToCategoryBuilderMap;
547 Объявляет — TMap<FString, FPostProcessGroup> NameToGroupMap;
549 Объявляет — TArray<FString> CategoryAndGroups;
551 Объявляет — bool bShowPostProcessCategories = StructPropertyHandle->HasMetaData(ShowPostProcessCategoriesName);
553 Если (Result == FPropertyAccess::Success && NumChildren > 0)
555   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
557     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex);
559     Если (ChildHandle.IsValid() && ChildHandle->GetProperty())
561       Объявляет — FProperty* Property = ChildHandle->GetProperty();
563       Объявляет — FName CategoryFName = FObjectEditorUtils::GetCategoryFName(Property);
564       Объявляет — FString RawCategoryName = CategoryFName.ToString();
566       Вызывает CategoryAndGroups.Reset()
567       Вызывает RawCategoryName.ParseIntoArray(CategoryAndGroups, TEXT("|"), 1)
569       Объявляет — FString RootCategoryName = CategoryAndGroups.Num() > 0 ? CategoryAndGroups[0] : RawCategoryName;
571       Объявляет — FCategoryOrGroup* Category = NameToCategoryBuilderMap.Find(RootCategoryName);
572       Если (!Category)
574         Если (bShowPostProcessCategories)
576           Объявляет — IDetailCategoryBuilder& NewCategory = LayoutBuilder.EditCategory(*RootCategoryName, FText::GetEmpty(), ECategoryPriority::TypeSpecific);
577           Записывает в Category значение &NameToCategoryBuilderMap.Emplace(RootCategoryName, NewCategory)
579         Иначе
581           Объявляет — IDetailGroup& NewGroup = StructBuilder.AddGroup(*RootCategoryName, FText::FromString(RootCategoryName));
582           Записывает в Category значение &NameToCategoryBuilderMap.Emplace(RootCategoryName, NewGroup)
586       Объявляет — bool bVisible = CustomizeProperty(ChildHandle, Property, CategoryFName, StructPropertyHandle, StructCustomizationUtils);
587       Если (!bVisible)
589         Переходит к следующей итерации — continue;
592       Если (CategoryAndGroups.Num() > 1)
594         Объявляет — FPostProcessGroup* PPGroup = FindOrCreateGroup(NameToGroupMap, Category, RawCategoryName, StructPropertyHandle);
595         Вызывает check(PPGroup)
597         Объявляет — bool bIsSimple = !ChildHandle->GetProperty()->HasAnyPropertyFlags(CPF_AdvancedDisplay);
598         Если (bIsSimple)
600           Вызывает PPGroup->SimplePropertyHandles.Add(ChildHandle)
602         Иначе
604           Вызывает PPGroup->AdvancedPropertyHandles.Add(ChildHandle)
607       Иначе
609         Вызывает Category->AddProperty(ChildHandle.ToSharedRef())
614   Перебор — for (auto& NameAndGroup : NameToGroupMap)
616     Объявляет — FPostProcessGroup& PPGroup = NameAndGroup.Value;
618     Если (PPGroup.SimplePropertyHandles.Num() > 0 || PPGroup.AdvancedPropertyHandles.Num() > 0)
620       Вызывает MakeDetail(PPGroup, NameToGroupMap, StructPropertyHandle)
621       Объявляет — IDetailGroup& SimpleGroup = *PPGroup.Detail.Group;
623       Если (PPGroup.Alert.IsSet())
625         Объявляет — FDetailWidgetRow Header = SimpleGroup.HeaderRow() .NameContent() [ MakeNameWidget(FText::FromString(PPGroup.DisplayName), {}) ] .ExtensionContent() [ SNew(SBorder) .Visibility(PPGroup.Alert->Visibility) .ToolTip( SNew(SToolTip) .Text(PPGroup.Alert->Text) ) .Padding(3, 3, 3, 3) .BorderBackgroundColor(FColor::Transparent) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16,16)) .Image_Lambda([Type=PPGroup.Alert->Type]() { return (Type == FAlert::EType::Warning) ? FAppStyle::Get().GetBrush("Icons.WarningWithColor") : FAppStyle::Get().GetBrush("Icons.ErrorWithColor"); }) .ColorAndOpacity(FSlateColor::UseForeground()) ] ];
652       Объявляет — static const FString ColorGradingName = TEXT("Color Grading");
655       Если (PPGroup.RawGroupName.Contains(ColorGradingName))
657         Вызывает SimpleGroup.EnableReset(true)
660       Перебор — for (auto& SimpleProperty : PPGroup.SimplePropertyHandles)
662         Вызывает SimpleGroup.AddPropertyRow(SimpleProperty.ToSharedRef())
665       Если (PPGroup.AdvancedPropertyHandles.Num() > 0)
667         Объявляет — IDetailGroup& AdvancedGroup = SimpleGroup.AddGroup(*(PPGroup.RawGroupName+TEXT("Advanced")), LOCTEXT("PostProcessAdvancedGroup", "Advanced"));
669         Перебор — for (auto& AdvancedProperty : PPGroup.AdvancedPropertyHandles)
671           Вызывает AdvancedGroup.AddPropertyRow(AdvancedProperty.ToSharedRef())
```

<a id="sym-1028700"></a>

## FPostProcessSettingsCustomization::CustomizeChildren::__anon528743530502

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 644 · function

```
FPostProcessSettingsCustomization::CustomizeChildren::__anon528743530502()
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — [Type=PPGroup.Alert->Type]
645 Возвращает (Type == FAlert::EType::Warning) ? FAppStyle::Get().GetBrush("Icons.WarningWithColor") : FAppStyle::Get().GetBrush("Icons.ErrorWithColor")
```

<a id="sym-1028701"></a>

## FPostProcessSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 679 · function

```
void FPostProcessSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 679–694

```
681 Объявляет — bool bShowHeader = !StructPropertyHandle->HasMetaData(ShowPostProcessCategoriesName) && !StructPropertyHandle->HasMetaData(ShowOnlyInnerPropertiesName);
682 Если (bShowHeader)
684   Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
689   Операция — HeaderRow.ValueContent() [ StructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1028702"></a>

## FWeightedBlendableCustomization::AddDirectAsset

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 696 · function

```
void FWeightedBlendableCustomization::AddDirectAsset(TSharedRef<IPropertyHandle> StructPropertyHandle,TSharedPtr<IPropertyHandle> Weight,TSharedPtr<IPropertyHandle> Value,UClass * Class)
```

AST · строки 696–719

```
698 Вызывает Weight->SetValue(1.0f)
701 Объявляет — TArray<UObject*> Objects;
702 Вызывает StructPropertyHandle->GetOuterObjects(Objects)
704 Объявляет — TArray<FString> Values;
706 Цикл — for (TArray<UObject*>::TConstIterator It = Objects.CreateConstIterator(); It; It++)
708   Объявляет — UObject* Obj = *It;
710   Объявляет — const UObject* NewObj = NewObject<UObject>(Obj, Class);
712   Объявляет — FString Str = NewObj->GetPathName();
714   Вызывает Values.Add(Str)
717 Вызывает Value->SetPerObjectValues(Values)
```

<a id="sym-1028703"></a>

## FWeightedBlendableCustomization::AddIndirectAsset

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 721 · function

```
void FWeightedBlendableCustomization::AddIndirectAsset(TSharedPtr<IPropertyHandle> Weight)
```

Передаёт управление Weight->SetValue с аргументами 1.0f. Сам вызов записан как отдельная инструкция.

AST · строки 721–724

```
723 Вызывает Weight->SetValue(1.0f)
```

<a id="sym-1028704"></a>

## FWeightedBlendableCustomization::IsWeightVisible

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 726 · function

```
EVisibility FWeightedBlendableCustomization::IsWeightVisible(TSharedPtr<IPropertyHandle> Weight) const
```

AST · строки 726–733

```
728 Объявляет — float WeightValue = 1.0f;
730 Вызывает Weight->GetValue(WeightValue)
732 Возвращает (WeightValue >= 0) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1028705"></a>

## FWeightedBlendableCustomization::GetDirectAssetName

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 735 · function

```
FText FWeightedBlendableCustomization::GetDirectAssetName(TSharedPtr<IPropertyHandle> Value) const
```

AST · строки 735–744

```
737 Объявляет — UObject* RefObject = 0;
739 Вызывает Value->GetValue(RefObject)
741 Вызывает check(RefObject)
743 Возвращает FText::FromString(RefObject->GetFullName())
```

<a id="sym-1028706"></a>

## FWeightedBlendableCustomization::JumpToDirectAsset

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 746 · function

```
FReply FWeightedBlendableCustomization::JumpToDirectAsset(TSharedPtr<IPropertyHandle> Value)
```

AST · строки 746–755

```
748 Объявляет — UObject* RefObject = 0;
750 Вызывает Value->GetValue(RefObject)
752 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(RefObject)
754 Возвращает FReply::Handled()
```

<a id="sym-1028707"></a>

## FWeightedBlendableCustomization::GenerateContentWidget

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 757 · function

```
TSharedRef<SWidget> FWeightedBlendableCustomization::GenerateContentWidget(TSharedRef<IPropertyHandle> StructPropertyHandle,UPackage * Package,TSharedPtr<IPropertyHandle> Weight,TSharedPtr<IPropertyHandle> Value)
```

AST · строки 757–842

```
759 Объявляет — bool bSeparatorIsNeeded = false;
761 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
763 Цикл — for (TObjectIterator<UClass> It; It; ++It)
765   Если (It->IsChildOf(UFactory::StaticClass()))
767     Объявляет — UFactory* Factory = It->GetDefaultObject<UFactory>();
769     Вызывает check(Factory)
771     Объявляет — UClass* SupportedClass = Factory->GetSupportedClass();
773     Если (SupportedClass)
775       Если (SupportedClass->ImplementsInterface(UBlendableInterface::StaticClass()))
779         Если (!( SupportedClass == UMaterial::StaticClass() || SupportedClass == UMaterialInstanceConstant::StaticClass() ))
784           Объявляет — FUIAction Direct2(FExecuteAction::CreateSP(this, &FWeightedBlendableCustomization::AddDirectAsset, StructPropertyHandle, Weight, Value, SupportedClass));
786           Объявляет — FName ClassName = SupportedClass->GetFName();
788           Вызывает MenuBuilder.AddMenuEntry(FText::FromString(ClassName.GetPlainNameString()), LOCTEXT("Blendable_DirectAsset2h", "Creates an asset that is owned by the containing object"), FSlateIcon(), Direct2)
791           Записывает в bSeparatorIsNeeded значение true
798 Если (bSeparatorIsNeeded)
800   Вызывает MenuBuilder.AddMenuSeparator()
803 Объявляет — FUIAction Indirect(FExecuteAction::CreateSP(this, &FWeightedBlendableCustomization::AddIndirectAsset, Weight));
804 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("Blendable_IndirectAsset", "Asset reference"), LOCTEXT("Blendable_IndirectAsseth", "reference a Blendable asset (owned by a content package), e.g. material with Post Process domain"), FSlateIcon(), Indirect)
809 Объявляет — TSharedRef<SWidgetSwitcher> Switcher = SNew(SWidgetSwitcher) .WidgetIndex(this, &FWeightedBlendableCustomization::ComputeSwitcherIndex, StructPropertyHandle, Package, Weight, Value);
812 Операция — Switcher->AddSlot() [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("Blendable_ChooseElement", "Choose")) ] .ContentPadding(FMargin(6.0, 2.0)) .MenuContent() [ MenuBuilder.MakeWidget() ] ]
827 Операция — Switcher->AddSlot() [ SNew(SButton) .ContentPadding(FMargin(0,0)) .Text(this, &FWeightedBlendableCustomization::GetDirectAssetName, Value) .OnClicked(this, &FWeightedBlendableCustomization::JumpToDirectAsset, Value) ]
835 Операция — Switcher->AddSlot() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(Value) ]
841 Возвращает Switcher
```

<a id="sym-1028708"></a>

## FWeightedBlendableCustomization::ComputeSwitcherIndex

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 845 · function

```
int32 FWeightedBlendableCustomization::ComputeSwitcherIndex(TSharedRef<IPropertyHandle> StructPropertyHandle,UPackage * Package,TSharedPtr<IPropertyHandle> Weight,TSharedPtr<IPropertyHandle> Value) const
```

AST · строки 845–863

```
847 Объявляет — float WeightValue = 1.0f;
848 Объявляет — UObject* RefObject = 0;
850 Вызывает Weight->GetValue(WeightValue)
851 Вызывает Value->GetValue(RefObject)
853 Если (RefObject)
855   Объявляет — UPackage* PropPackage = RefObject->GetOutermost();
857   Возвращает (PropPackage == Package) ? 1 : 2
859 Иначе
861   Возвращает (WeightValue < 0.0f) ? 0 : 2
```

<a id="sym-1028709"></a>

## FWeightedBlendableCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 865 · function

```
void FWeightedBlendableCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 865–868

```
866 Пустое тело функции.
```

<a id="sym-1028710"></a>

## FWeightedBlendableCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.cpp, строка 870 · function

```
void FWeightedBlendableCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 870–950

```
872 Объявляет — TSharedPtr<IPropertyHandle> SharedWeightProp;
874 Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(FName(TEXT("Weight")));
875 Если (ChildHandle.IsValid() && ChildHandle->GetProperty())
877   Записывает в SharedWeightProp значение ChildHandle
881 Объявляет — TSharedPtr<IPropertyHandle> SharedValueProp;
883 Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(FName(TEXT("Object")));
884 Если (ChildHandle.IsValid() && ChildHandle->GetProperty())
886   Записывает в SharedValueProp значение ChildHandle
890 Объявляет — float WeightValue = 1.0f;
891 Объявляет — UObject* RefObject = 0;
893 Вызывает SharedWeightProp->GetValue(WeightValue)
894 Вызывает SharedValueProp->GetValue(RefObject)
896 Объявляет — UPackage* StructPackage = 0;
898 Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = StructPropertyHandle->GetParentHandle();
899 Объявляет — TArray<UObject*> Objects;
900 Вызывает StructPropertyHandle->GetOuterObjects(Objects)
902 Цикл — for (TArray<UObject*>::TConstIterator It = Objects.CreateConstIterator(); It; It++)
904   Объявляет — UObject* ref = *It;
906   Если (StructPackage)
913     Если (StructPackage != ref->GetOutermost())
915       Записывает в StructPackage значение NULL
916       Выходит из ближайшего цикла или switch — break;
919   Иначе
921     Записывает в StructPackage значение ref->GetOutermost()
926 Операция — HeaderRow.NameContent() [ SNew(SHorizontalBox) .Visibility(this, &FWeightedBlendableCustomization::IsWeightVisible, SharedWeightProp) +SHorizontalBox::Slot() [ SNew(SBox) .MinDesiredWidth(60.0f) .MaxDesiredWidth(60.0f) [ SharedWeightProp->CreatePropertyValueWidget() ] ] ]
941 Операция — HeaderRow.ValueContent() .MaxDesiredWidth(0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ GenerateContentWidget(StructPropertyHandle, StructPackage, SharedWeightProp, SharedValueProp) ] ]
```

<a id="sym-1028711"></a>

## FPostProcessSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.h, строка 30 · function

```
TSharedRef<IPropertyTypeCustomization> FPostProcessSettingsCustomization::MakeInstance()
```

AST · строки 30–33

```
32 Возвращает MakeShareable(new FPostProcessSettingsCustomization())
```

<a id="sym-1028712"></a>

## FPostProcessSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.h, строка 39 · prototype

```
void FPostProcessSettingsCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028699)

<a id="sym-1028713"></a>

## FPostProcessSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.h, строка 40 · prototype

```
void FPostProcessSettingsCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028701)

<a id="sym-1028714"></a>

## FWeightedBlendableCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.h, строка 57 · function

```
TSharedRef<IPropertyTypeCustomization> FWeightedBlendableCustomization::MakeInstance()
```

AST · строки 57–60

```
59 Возвращает MakeShareable(new FWeightedBlendableCustomization())
```

<a id="sym-1028715"></a>

## FWeightedBlendableCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.h, строка 66 · prototype

```
void FWeightedBlendableCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028709)

<a id="sym-1028716"></a>

## FWeightedBlendableCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.h, строка 67 · prototype

```
void FWeightedBlendableCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028710)

<a id="sym-1028717"></a>

## FWeightedBlendableCustomization::GenerateContentWidget

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.h, строка 69 · prototype

```
TSharedRef<SWidget> FWeightedBlendableCustomization::GenerateContentWidget(TSharedRef<IPropertyHandle> StructPropertyHandle,UPackage * Package,TSharedPtr<IPropertyHandle> Weight,TSharedPtr<IPropertyHandle> Value)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028707)

<a id="sym-1028718"></a>

## FWeightedBlendableCustomization::AddDirectAsset

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.h, строка 72 · prototype

```
void FWeightedBlendableCustomization::AddDirectAsset(TSharedRef<IPropertyHandle> StructPropertyHandle,TSharedPtr<IPropertyHandle> Weight,TSharedPtr<IPropertyHandle> Value,UClass * Class)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028702)

Комментарий исходника

```
"Outer" is the object that has the blendables container
```

<a id="sym-1028719"></a>

## FWeightedBlendableCustomization::AddIndirectAsset

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.h, строка 74 · prototype

```
void FWeightedBlendableCustomization::AddIndirectAsset(TSharedPtr<IPropertyHandle> Weight)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028703)

Комментарий исходника

```
"Outer" is a package
```

<a id="sym-1028720"></a>

## FWeightedBlendableCustomization::JumpToDirectAsset

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.h, строка 77 · prototype

```
FReply FWeightedBlendableCustomization::JumpToDirectAsset(TSharedPtr<IPropertyHandle> Value)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028706)

Комментарий исходника

```
open the details panel for this object
```

<a id="sym-1028721"></a>

## FWeightedBlendableCustomization::GetDirectAssetName

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.h, строка 80 · prototype

```
FText FWeightedBlendableCustomization::GetDirectAssetName(TSharedPtr<IPropertyHandle> Value) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028705)

Комментарий исходника

```
to get the blendable type as string
```

<a id="sym-1028722"></a>

## FWeightedBlendableCustomization::ComputeSwitcherIndex

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.h, строка 83 · prototype

```
int32 FWeightedBlendableCustomization::ComputeSwitcherIndex(TSharedRef<IPropertyHandle> StructPropertyHandle,UPackage * Package,TSharedPtr<IPropertyHandle> Weight,TSharedPtr<IPropertyHandle> Value) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028708)

Комментарий исходника

```
@return 0:choose 1:direct, 2:indirect
```

<a id="sym-1028723"></a>

## FWeightedBlendableCustomization::IsWeightVisible

Source/Editor/DetailCustomizations/Private/PostProcessSettingsCustomization.h, строка 86 · prototype

```
EVisibility FWeightedBlendableCustomization::IsWeightVisible(TSharedPtr<IPropertyHandle> Weight) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028704)

Комментарий исходника

```
the weight is only visible if the user choose the type (or the reference)
```

<a id="sym-1028724"></a>

## FPrimitiveComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.cpp, строка 31 · function

```
TSharedRef<IDetailCustomization> FPrimitiveComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FPrimitiveComponentDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает MakeShareable( new FPrimitiveComponentDetails )
```

<a id="sym-1028725"></a>

## FPrimitiveComponentDetails::AddPhysicsCategory

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.cpp, строка 36 · function

```
void FPrimitiveComponentDetails::AddPhysicsCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 36–40

```
38 Записывает в BodyInstanceCustomizationHelper значение MakeShareable(new FBodyInstanceCustomizationHelper(ObjectsCustomized))
39 Вызывает BodyInstanceCustomizationHelper->CustomizeDetails(DetailBuilder, DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, BodyInstance)))
```

<a id="sym-1028726"></a>

## FPrimitiveComponentDetails::AddCollisionCategory

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.cpp, строка 42 · function

```
void FPrimitiveComponentDetails::AddCollisionCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 42–66

```
44 Если (DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, BodyInstance))->IsValidHandle())
47   Объявляет — TSharedPtr<IPropertyHandle> BodyInstanceHandler = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, BodyInstance));
48   Объявляет — uint32 NumChildren = 0;
49   Вызывает BodyInstanceHandler->GetNumChildren(NumChildren)
51   Объявляет — IDetailCategoryBuilder& CollisionCategory = DetailBuilder.EditCategory("Collision");
54   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
56     Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = BodyInstanceHandler->GetChildHandle(ChildIndex);
57     Объявляет — static const FName CollisionCategoryName(TEXT("Collision"));
59     Объявляет — FName CategoryName = FObjectEditorUtils::GetCategoryFName(ChildProperty->GetProperty());
60     Если (CategoryName == CollisionCategoryName)
62       Вызывает CollisionCategory.AddProperty(ChildProperty)
```

<a id="sym-1028727"></a>

## FPrimitiveComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.cpp, строка 68 · function

```
void FPrimitiveComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 68–100

```
71 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
74 Объявляет — TArray<FString> HideCategories;
75 Вызывает FEditorCategoryUtils::GetClassHideCategories(DetailBuilder.GetBaseClass(), HideCategories)
77 Если (!HideCategories.Contains("Materials"))
79   Вызывает AddMaterialCategory(DetailBuilder)
82 Объявляет — TSharedRef<IPropertyHandle> MobilityHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, Mobility), USceneComponent::StaticClass());
83 Вызывает MobilityHandle->SetToolTipText(LOCTEXT("PrimitiveMobilityTooltip", "Mobility for primitive components controls how they can be modified in game and therefore how they interact with lighting and physics.\n* A movable primitive component can be changed in game, but requires dynamic lighting and shadowing from lights which have a large performance cost.\n* A static primitive component can't be changed in game, but can have its lighting baked, which allows rendering to be very efficient."))
86 Если (!HideCategories.Contains("Physics"))
88   Вызывает AddPhysicsCategory(DetailBuilder)
91 Если (!HideCategories.Contains("Collision"))
93   Вызывает AddCollisionCategory(DetailBuilder)
96 Если (!HideCategories.Contains("Lighting"))
98   Вызывает AddLightingCategory(DetailBuilder)
```

<a id="sym-1028728"></a>

## FPrimitiveComponentDetails::AddMaterialCategory

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.cpp, строка 102 · function

```
void FPrimitiveComponentDetails::AddMaterialCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 102–117

```
104 Объявляет — TArray<TWeakObjectPtr<USceneComponent> > Components;
106 Перебор — for( TWeakObjectPtr<UObject> Object : ObjectsCustomized )
108   Объявляет — USceneComponent* Component = Cast<USceneComponent>(Object.Get());
109   Если ( Component )
111     Вызывает Components.Add( Component )
115 Записывает в MaterialCategory значение MakeShareable(new FComponentMaterialCategory(Components))
116 Вызывает MaterialCategory->Create(DetailBuilder)
```

<a id="sym-1028729"></a>

## FPrimitiveComponentDetails::AddLightingCategory

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.cpp, строка 119 · function

```
void FPrimitiveComponentDetails::AddLightingCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 119–122

```
121 Объявляет — IDetailCategoryBuilder& LightingCategory = DetailBuilder.EditCategory("Lighting");
```

<a id="sym-1028730"></a>

## FPrimitiveComponentDetails::AddAdvancedSubCategory

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.cpp, строка 124 · function

```
void FPrimitiveComponentDetails::AddAdvancedSubCategory(IDetailLayoutBuilder & DetailBuilder,FName MainCategoryName,FName SubCategoryName)
```

AST · строки 124–152

```
126 Объявляет — TArray<TSharedRef<IPropertyHandle> > SubCategoryProperties;
127 Объявляет — IDetailCategoryBuilder& SubCategory = DetailBuilder.EditCategory(SubCategoryName);
129 Объявляет — const bool bSimpleProperties = false;
130 Объявляет — const bool bAdvancedProperties = true;
131 Вызывает SubCategory.GetDefaultProperties( SubCategoryProperties, bSimpleProperties, bAdvancedProperties )
133 Если ( SubCategoryProperties.Num() > 0 )
135   Объявляет — IDetailCategoryBuilder& MainCategory = DetailBuilder.EditCategory(MainCategoryName);
137   Объявляет — const bool bForAdvanced = true;
138   Объявляет — IDetailGroup& Group = MainCategory.AddGroup( SubCategoryName, SubCategory.GetDisplayName(), bForAdvanced );
140   Цикл — for( int32 PropertyIndex = 0; PropertyIndex < SubCategoryProperties.Num(); ++PropertyIndex )
142     Объявляет — TSharedRef<IPropertyHandle>& PropertyHandle = SubCategoryProperties[PropertyIndex];
145     Если ( !PropertyHandle->IsCustomized() )
147       Вызывает Group.AddPropertyRow( SubCategoryProperties[PropertyIndex] )
```

<a id="sym-1028731"></a>

## FPrimitiveComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> FPrimitiveComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028724)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028732"></a>

## FPrimitiveComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 28 · prototype

```
void FPrimitiveComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028727)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028733"></a>

## FPrimitiveComponentDetails::AddMaterialCategory

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 31 · prototype

```
void FPrimitiveComponentDetails::AddMaterialCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028728)

<a id="sym-1028734"></a>

## FPrimitiveComponentDetails::AddLightingCategory

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 32 · prototype

```
void FPrimitiveComponentDetails::AddLightingCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028729)

<a id="sym-1028735"></a>

## FPrimitiveComponentDetails::AddPhysicsCategory

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 33 · prototype

```
void FPrimitiveComponentDetails::AddPhysicsCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028725)

<a id="sym-1028736"></a>

## FPrimitiveComponentDetails::AddCollisionCategory

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 34 · prototype

```
void FPrimitiveComponentDetails::AddCollisionCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028726)

<a id="sym-1028737"></a>

## FPrimitiveComponentDetails::AddAdvancedSubCategory

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 36 · prototype

```
void FPrimitiveComponentDetails::AddAdvancedSubCategory(IDetailLayoutBuilder & DetailBuilder,FName MainCategory,FName SubCategory)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028730)

<a id="sym-1028738"></a>

## FPrimitiveComponentDetails::OnMobilityResetClicked

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 38 · prototype

```
FReply FPrimitiveComponentDetails::OnMobilityResetClicked(TSharedRef<IPropertyHandle> MobilityHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1028739"></a>

## FPrimitiveComponentDetails::GetMobilityResetVisibility

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 40 · prototype

```
EVisibility FPrimitiveComponentDetails::GetMobilityResetVisibility(TSharedRef<IPropertyHandle> MobilityHandle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1028740"></a>

## FPrimitiveComponentDetails::IsSimulatePhysicsEditable

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 43 · prototype

```
bool FPrimitiveComponentDetails::IsSimulatePhysicsEditable() const
```

Комментарий исходника

```
Returns whether to enable editing the 'Simulate Physics' checkbox based on the selected objects physics geometry
```

<a id="sym-1028741"></a>

## FPrimitiveComponentDetails::IsUseAsyncEditable

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 45 · prototype

```
bool FPrimitiveComponentDetails::IsUseAsyncEditable() const
```

Комментарий исходника

```
Returns whether to enable editing the 'Use Async Scene' checkbox based on the selected objects' mobility and if the project uses an AsyncScene
```

<a id="sym-1028742"></a>

## FPrimitiveComponentDetails::OnGetBodyMass

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 47 · prototype

```
TOptional<float> FPrimitiveComponentDetails::OnGetBodyMass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1028743"></a>

## FPrimitiveComponentDetails::IsBodyMassReadOnly

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 48 · prototype

```
bool FPrimitiveComponentDetails::IsBodyMassReadOnly() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1028744"></a>

## FPrimitiveComponentDetails::IsBodyMassEnabled

Source/Editor/DetailCustomizations/Private/PrimitiveComponentDetails.h, строка 49 · function

```
bool FPrimitiveComponentDetails::IsBodyMassEnabled() const
```

AST · строки 49–49

```
49 Возвращает !IsBodyMassReadOnly()
```

<a id="sym-1028745"></a>

## __anonb30ea5af0111::FGetMetaDataHelper::GetMetaData

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 55 · function

```
float __anonb30ea5af0111::FGetMetaDataHelper::GetMetaData(const TSharedRef<IPropertyHandle> & Property,const TCHAR * Key)
```

Возвращает результат Property->GetFloatMetaData с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Property->GetFloatMetaData(Key)
```

<a id="sym-1028746"></a>

## __anonb30ea5af0111::FGetMetaDataHelper::GetMetaData

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 64 · function

```
double __anonb30ea5af0111::FGetMetaDataHelper::GetMetaData(const TSharedRef<IPropertyHandle> & Property,const TCHAR * Key)
```

Возвращает результат Property->GetDoubleMetaData с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Property->GetDoubleMetaData(Key)
```

<a id="sym-1028747"></a>

## __anonb30ea5af0111::FGetMetaDataHelper::GetMetaData

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 73 · function

```
int32 __anonb30ea5af0111::FGetMetaDataHelper::GetMetaData(const TSharedRef<IPropertyHandle> & Property,const TCHAR * Key)
```

Возвращает результат Property->GetIntMetaData с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает Property->GetIntMetaData(Key)
```

<a id="sym-1028748"></a>

## FRangeStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 85 · function

```
TSharedRef<IPropertyTypeCustomization> FRangeStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FRangeStructCustomization<NumericType>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает MakeShareable(new FRangeStructCustomization<NumericType>)
```

<a id="sym-1028749"></a>

## FRangeStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 95 · function

```
void FRangeStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 95–255

```
98 Записывает в LowerBoundStructHandle значение StructPropertyHandle->GetChildHandle(TEXT("LowerBound"))
99 Записывает в UpperBoundStructHandle значение StructPropertyHandle->GetChildHandle(TEXT("UpperBound"))
100 Вызывает check(LowerBoundStructHandle.IsValid())
101 Вызывает check(UpperBoundStructHandle.IsValid())
103 Записывает в LowerBoundValueHandle значение LowerBoundStructHandle->GetChildHandle(TEXT("Value"))
104 Записывает в UpperBoundValueHandle значение UpperBoundStructHandle->GetChildHandle(TEXT("Value"))
105 Записывает в LowerBoundTypeHandle значение LowerBoundStructHandle->GetChildHandle(TEXT("Type"))
106 Записывает в UpperBoundTypeHandle значение UpperBoundStructHandle->GetChildHandle(TEXT("Type"))
107 Вызывает check(LowerBoundValueHandle.IsValid())
108 Вызывает check(UpperBoundValueHandle.IsValid())
109 Вызывает check(LowerBoundTypeHandle.IsValid())
110 Вызывает check(UpperBoundTypeHandle.IsValid())
113 Если (StructPropertyHandle->HasMetaData(TEXT("UIMin")))
115   Записывает в MinAllowedValue значение TOptional<NumericType>(FGetMetaDataHelper<NumericType>::GetMetaData(StructPropertyHandle, TEXT("UIMin")))
118 Если (StructPropertyHandle->HasMetaData(TEXT("UIMax")))
120   Записывает в MaxAllowedValue значение TOptional<NumericType>(FGetMetaDataHelper<NumericType>::GetMetaData(StructPropertyHandle, TEXT("UIMax")))
124 Объявляет — TWeakPtr<IPropertyHandle> LowerBoundValueWeakPtr = LowerBoundValueHandle;
125 Объявляет — TWeakPtr<IPropertyHandle> UpperBoundValueWeakPtr = UpperBoundValueHandle;
126 Объявляет — TWeakPtr<IPropertyHandle> LowerBoundTypeWeakPtr = LowerBoundTypeHandle;
127 Объявляет — TWeakPtr<IPropertyHandle> UpperBoundTypeWeakPtr = UpperBoundTypeHandle;
130 Объявляет — TArray<bool> RestrictedList;
131 Вызывает LowerBoundTypeHandle->GeneratePossibleValues(ComboBoxList, ComboBoxToolTips, RestrictedList)
134 Объявляет — uint8 LowerBoundType;
135 Объявляет — TSharedPtr<FString> LowerBoundTypeSelectedItem;
136 Если (ensure(LowerBoundTypeHandle->GetValue(LowerBoundType) == FPropertyAccess::Success))
138   Вызывает check(LowerBoundType < ComboBoxList.Num())
139   Записывает в LowerBoundTypeSelectedItem значение ComboBoxList[LowerBoundType]
142 Объявляет — uint8 UpperBoundType;
143 Объявляет — TSharedPtr<FString> UpperBoundTypeSelectedItem;
144 Если (ensure(UpperBoundTypeHandle->GetValue(UpperBoundType) == FPropertyAccess::Success))
146   Вызывает check(UpperBoundType < ComboBoxList.Num())
147   Записывает в UpperBoundTypeSelectedItem значение ComboBoxList[UpperBoundType]
151 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) .MaxDesiredWidth(200.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(0.0f, 3.0f, 0.0f, 2.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 6.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MinimumBoundLabel", "Min")) ] +SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 3.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<NumericType>) .Value(this, &FRangeStructCustomization<NumericType>::OnGetValue, LowerBoundValueWeakPtr, LowerBoundTypeWeakPtr) .MinValue(MinAllowedValue) .MinSliderValue(MinAllowedValue) .MaxValue(this, &FRangeStructCustomization<NumericType>::OnGetValue, UpperBoundValueWeakPtr, UpperBoundTypeWeakPtr) .MaxSliderValue(this, &FRangeStructCustomization<NumericType>::OnGetValue, UpperBoundValueWeakPtr, UpperBoundTypeWeakPtr) .OnValueCommitted(this, &FRangeStructCustomization<NumericType>::OnValueCommitted, LowerBoundValueWeakPtr) .OnValueChanged(this, &FRangeStructCustomization<NumericType>::OnValueChanged, LowerBoundValueWeakPtr) .OnBeginSliderMovement(this, &FRangeStructCustomization<NumericType>::OnBeginSliderMovement) .OnEndSliderMovement(this, &FRangeStructCustomization<NumericType>::OnEndSliderMovement) .IsEnabled(this, &FRangeStructCustomization<NumericType>::OnQueryIfEnabled, LowerBoundTypeWeakPtr) .Font(IDetailLayoutBuilder::GetDetailFont()) .AllowSpin(true) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&ComboBoxList) .OnGenerateWidget(this, &FRangeStructCustomization<NumericType>::OnGenerateComboWidget) .OnSelectionChanged(this, &FRangeStructCustomization<NumericType>::OnComboSelectionChanged, LowerBoundTypeWeakPtr) .InitiallySelectedItem(LowerBoundTypeSelectedItem) [ // combo box button intentionally blank to avoid displaying excessive details SNew(SSpacer) ] ] ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 0.0f, 3.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 3.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MaximumBoundLabel", "Max")) ] +SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 3.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<NumericType>) .Value(this, &FRangeStructCustomization<NumericType>::OnGetValue, UpperBoundValueWeakPtr, UpperBoundTypeWeakPtr) .MinValue(this, &FRangeStructCustomization<NumericType>::OnGetValue, LowerBoundValueWeakPtr, LowerBoundTypeWeakPtr) .MinSliderValue(this, &FRangeStructCustomization<NumericType>::OnGetValue, LowerBoundValueWeakPtr, LowerBoundTypeWeakPtr) .MaxValue(MaxAllowedValue) .MaxSliderValue(MaxAllowedValue) .OnValueCommitted(this, &FRangeStructCustomization<NumericType>::OnValueCommitted, UpperBoundValueWeakPtr) .OnValueChanged(this, &FRangeStructCustomization<NumericType>::OnValueChanged, UpperBoundValueWeakPtr) .OnBeginSliderMovement(this, &FRangeStructCustomization<NumericType>::OnBeginSliderMovement) .OnEndSliderMovement(this, &FRangeStructCustomization<NumericType>::OnEndSliderMovement) .IsEnabled(this, &FRangeStructCustomization<NumericType>::OnQueryIfEnabled, UpperBoundTypeWeakPtr) .Font(IDetailLayoutBuilder::GetDetailFont()) .AllowSpin(true) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SComboBox< TSharedPtr<FString> >) .OptionsSource(&ComboBoxList) .OnGenerateWidget(this, &FRangeStructCustomization<NumericType>::OnGenerateComboWidget) .OnSelectionChanged(this, &FRangeStructCustomization<NumericType>::OnComboSelectionChanged, UpperBoundTypeWeakPtr) .InitiallySelectedItem(UpperBoundTypeSelectedItem) [ // combo box button intentionally blank to avoid displaying excessive details SNew(SSpacer) ] ] ] ]
```

<a id="sym-1028750"></a>

## FRangeStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 259 · function

```
void FRangeStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 259–262

```
260 Пустое тело функции.
```

<a id="sym-1028751"></a>

## FRangeStructCustomization::OnGetValue

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 269 · function

```
TOptional<NumericType> FRangeStructCustomization::OnGetValue(TWeakPtr<IPropertyHandle> ValueWeakPtr,TWeakPtr<IPropertyHandle> TypeWeakPtr) const
```

AST · строки 269–292

```
271 Объявляет — auto ValueSharedPtr = ValueWeakPtr.Pin();
272 Объявляет — auto TypeSharedPtr = TypeWeakPtr.Pin();
274 Если (TypeSharedPtr.IsValid())
276   Объявляет — uint8 Type;
277   Если (ensure(TypeSharedPtr->GetValue(Type) == FPropertyAccess::Success))
279     Если (Type != ERangeBoundTypes::Open && ValueSharedPtr.IsValid())
281       Объявляет — NumericType Value;
282       Если (ensure(ValueSharedPtr->GetValue(Value) == FPropertyAccess::Success))
284         Возвращает TOptional<NumericType>(Value)
291 Возвращает TOptional<NumericType>()
```

<a id="sym-1028752"></a>

## FRangeStructCustomization::OnValueCommitted

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 296 · function

```
void FRangeStructCustomization::OnValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,TWeakPtr<IPropertyHandle> HandleWeakPtr)
```

AST · строки 296–303

```
298 Объявляет — auto HandleSharedPtr = HandleWeakPtr.Pin();
299 Если (HandleSharedPtr.IsValid() && (!bIsUsingSlider || (bIsUsingSlider && ShouldAllowSpin())))
301   Вызывает ensure(HandleSharedPtr->SetValue(NewValue) == FPropertyAccess::Success)
```

<a id="sym-1028753"></a>

## FRangeStructCustomization::OnValueChanged

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 307 · function

```
void FRangeStructCustomization::OnValueChanged(NumericType NewValue,TWeakPtr<IPropertyHandle> HandleWeakPtr)
```

AST · строки 307–317

```
309 Если (bIsUsingSlider && ShouldAllowSpin())
311   Объявляет — auto HandleSharedPtr = HandleWeakPtr.Pin();
312   Если (HandleSharedPtr.IsValid())
314     Вызывает ensure(HandleSharedPtr->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange) == FPropertyAccess::Success)
```

<a id="sym-1028754"></a>

## FRangeStructCustomization::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 321 · function

```
void FRangeStructCustomization::OnBeginSliderMovement()
```

AST · строки 321–329

```
323 Записывает в bIsUsingSlider значение true
325 Если (ShouldAllowSpin())
327   Вызывает GEditor->BeginTransaction(LOCTEXT("SetRangeProperty", "Set Range Property"))
```

<a id="sym-1028755"></a>

## FRangeStructCustomization::OnEndSliderMovement

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 333 · function

```
void FRangeStructCustomization::OnEndSliderMovement(NumericType)
```

AST · строки 333–341

```
335 Записывает в bIsUsingSlider значение false
337 Если (ShouldAllowSpin())
339   Вызывает GEditor->EndTransaction()
```

<a id="sym-1028756"></a>

## FRangeStructCustomization::OnQueryIfEnabled

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 345 · function

```
bool FRangeStructCustomization::OnQueryIfEnabled(TWeakPtr<IPropertyHandle> HandleWeakPtr) const
```

AST · строки 345–358

```
347 Объявляет — auto PropertyHandle = HandleWeakPtr.Pin();
348 Если (PropertyHandle.IsValid())
350   Объявляет — uint8 BoundType;
351   Если (ensure(PropertyHandle->GetValue(BoundType) == FPropertyAccess::Success))
353     Возвращает (BoundType != ERangeBoundTypes::Open)
357 Возвращает false
```

<a id="sym-1028757"></a>

## FRangeStructCustomization::ShouldAllowSpin

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 362 · function

```
bool FRangeStructCustomization::ShouldAllowSpin() const
```

AST · строки 362–373

```
364 Объявляет — uint8 LowerBoundType;
365 Объявляет — uint8 UpperBoundType;
366 Если (ensure(LowerBoundTypeHandle->GetValue(LowerBoundType) == FPropertyAccess::Success) && ensure(UpperBoundTypeHandle->GetValue(UpperBoundType) == FPropertyAccess::Success))
369   Возвращает (LowerBoundType != ERangeBoundTypes::Open && UpperBoundType != ERangeBoundTypes::Open)
372 Возвращает false
```

<a id="sym-1028758"></a>

## FRangeStructCustomization::OnGenerateComboWidget

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 377 · function

```
TSharedRef<SWidget> FRangeStructCustomization::OnGenerateComboWidget(TSharedPtr<FString> InComboString)
```

AST · строки 377–403

```
379 Объявляет — FText ToolTip;
382 Вызывает check(ComboBoxList.Num() == ComboBoxToolTips.Num())
384 Если (ComboBoxToolTips.Num() > 0)
386   Объявляет — int32 Index = ComboBoxList.IndexOfByKey(InComboString);
387   Если (ensure(Index >= 0))
389     Записывает в ToolTip значение ComboBoxToolTips[Index]
393 Возвращает SNew(SBox) .WidthOverride(150.0f) [ SNew(STextBlock) .Text(FText::FromString(*InComboString)) .ToolTipText(ToolTip) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(true) ]
```

<a id="sym-1028759"></a>

## FRangeStructCustomization::OnComboSelectionChanged

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.cpp, строка 407 · function

```
void FRangeStructCustomization::OnComboSelectionChanged(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo,TWeakPtr<IPropertyHandle> HandleWeakPtr)
```

AST · строки 407–418

```
409 Объявляет — auto PropertyHandle = HandleWeakPtr.Pin();
410 Если (PropertyHandle.IsValid())
412   Объявляет — int32 Index = ComboBoxList.IndexOfByKey(InSelectedItem);
413   Если (ensure(Index >= 0))
415     Вызывает ensure(PropertyHandle->SetValue(static_cast<uint8>(Index)) == FPropertyAccess::Success)
```

<a id="sym-1028760"></a>

## FRangeStructCustomization::FRangeStructCustomization

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.h, строка 27 · function

```
FRangeStructCustomization::FRangeStructCustomization()
```

AST · строки 27–28

```
28 Инициализирует — : bIsUsingSlider(false)
28 Пустое тело функции.
```

<a id="sym-1028761"></a>

## FRangeStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.h, строка 34 · prototype

```
void FRangeStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028749)

<a id="sym-1028762"></a>

## FRangeStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.h, строка 35 · prototype

```
void FRangeStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028750)

<a id="sym-1028763"></a>

## FRangeStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.h, строка 44 · prototype

```
TSharedRef<IPropertyTypeCustomization> FRangeStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028748)

Комментарий исходника

```
Creates a new instance.

@return A new struct customization for Guids.
```

<a id="sym-1028764"></a>

## FRangeStructCustomization::OnGetValue

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.h, строка 55 · prototype

```
TOptional<NumericType> FRangeStructCustomization::OnGetValue(TWeakPtr<IPropertyHandle> ValueWeakPtr,TWeakPtr<IPropertyHandle> TypeWeakPtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028751)

Комментарий исходника

```
Gets the value for the provided property handle

@param	ValueWeakPtr	Handle to the property to get the value from
@param	TypeWeakPtr		Handle to the property to get the type from
@return	The value or unset if it could not be accessed
```

<a id="sym-1028765"></a>

## FRangeStructCustomization::OnValueCommitted

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.h, строка 64 · prototype

```
void FRangeStructCustomization::OnValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,TWeakPtr<IPropertyHandle> HandleWeakPtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028752)

Комментарий исходника

```
Called when the value is committed from the property editor

@param	NewValue		The new value of the property
@param	CommitType		How the value was committed (unused)
@param	HandleWeakPtr	Handle to the property that the new value is for
```

<a id="sym-1028766"></a>

## FRangeStructCustomization::OnValueChanged

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.h, строка 72 · prototype

```
void FRangeStructCustomization::OnValueChanged(NumericType NewValue,TWeakPtr<IPropertyHandle> HandleWeakPtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028753)

Комментарий исходника

```
Called when the value is changed in the property editor

@param	NewValue		The new value of the property
@param	HandleWeakPtr	Handle to the property that the new value is for
```

<a id="sym-1028767"></a>

## FRangeStructCustomization::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.h, строка 77 · prototype

```
void FRangeStructCustomization::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028754)

Комментарий исходника

```
Called when a value starts to be changed by a slider
```

<a id="sym-1028768"></a>

## FRangeStructCustomization::OnEndSliderMovement

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.h, строка 84 · prototype

```
void FRangeStructCustomization::OnEndSliderMovement(NumericType NewValue)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028755)

Комментарий исходника

```
Called when a value stops being changed by a slider

@param	NewValue		The new value of the property
```

<a id="sym-1028769"></a>

## FRangeStructCustomization::OnQueryIfEnabled

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.h, строка 92 · prototype

```
bool FRangeStructCustomization::OnQueryIfEnabled(TWeakPtr<IPropertyHandle> HandleWeakPtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028756)

Комментарий исходника

```
Determines if the value is valid from the handle of the range type passed in

@param	HandleWeakPtr	Handle to the property to get the type from
@return	Whether the value is valid or not.
```

<a id="sym-1028770"></a>

## FRangeStructCustomization::ShouldAllowSpin

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.h, строка 99 · prototype

```
bool FRangeStructCustomization::ShouldAllowSpin() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028757)

Комментарий исходника

```
Determines if the spin box is enabled on a numeric value widget

@return Whether the spin box should be enabled.
```

<a id="sym-1028771"></a>

## FRangeStructCustomization::OnGenerateComboWidget

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.h, строка 107 · prototype

```
TSharedRef<SWidget> FRangeStructCustomization::OnGenerateComboWidget(TSharedPtr<FString> InComboString)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028758)

Комментарий исходника

```
Generates a row of the combo widget

@param	InComboString	Item string to be displayed in the combo item
@return	An SWidget representing the combo row.
```

<a id="sym-1028772"></a>

## FRangeStructCustomization::OnComboSelectionChanged

Source/Editor/DetailCustomizations/Private/RangeStructCustomization.h, строка 116 · prototype

```
void FRangeStructCustomization::OnComboSelectionChanged(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo,TWeakPtr<IPropertyHandle> HandleWeakPtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028759)

Комментарий исходника

```
Called when an item is selected in the combo box

@param	InSelectedItem	String of the item selected
@param	SelectInfo		Type of selection
@param	HandleWeakPtr	Handle to the type property which will be changed by the combo selection
```

<a id="sym-1028773"></a>

## FReplaceVectorWithLinearColorBuilder::FReplaceVectorWithLinearColorBuilder

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 59 · prototype

```
FReplaceVectorWithLinearColorBuilder::FReplaceVectorWithLinearColorBuilder(TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028801)

Комментарий исходника

```
Constructor

@param The property handle representing this item
```

<a id="sym-1028774"></a>

## FReplaceVectorWithLinearColorBuilder::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 66 · function

```
void FReplaceVectorWithLinearColorBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1028775"></a>

## FReplaceVectorWithLinearColorBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 75 · prototype

```
void FReplaceVectorWithLinearColorBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028802)

Комментарий исходника

```
Called to generate content in the header of this node ( the actual node content ).
Only called if HasHeaderRow is true

@param NodeRow The row to put content in
```

<a id="sym-1028776"></a>

## FReplaceVectorWithLinearColorBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 82 · prototype

```
void FReplaceVectorWithLinearColorBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028803)

Комментарий исходника

```
Called to generate child content of this node

@param OutChildRows An array of rows to add children to
```

<a id="sym-1028777"></a>

## FReplaceVectorWithLinearColorBuilder::Tick

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 87 · function

```
void FReplaceVectorWithLinearColorBuilder::Tick(float DeltaTime)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1028778"></a>

## FReplaceVectorWithLinearColorBuilder::RequiresTick

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 92 · function

```
bool FReplaceVectorWithLinearColorBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-1028779"></a>

## FReplaceVectorWithLinearColorBuilder::InitiallyCollapsed

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 97 · function

```
bool FReplaceVectorWithLinearColorBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-1028780"></a>

## FReplaceVectorWithLinearColorBuilder::GetName

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 102 · prototype

```
FName FReplaceVectorWithLinearColorBuilder::GetName() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028804)

Комментарий исходника

```
@return The name of this custom builder.  This is used as an identifier to save expansion state if needed
```

<a id="sym-1028781"></a>

## FReplaceVectorWithLinearColorBuilder::CreateColorWidget

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 110 · prototype

```
TSharedRef<SWidget> FReplaceVectorWithLinearColorBuilder::CreateColorWidget(const TSharedPtr<IPropertyHandle> & StructHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028805)

Комментарий исходника

```
Creates a widget representing the FVector being pointed to as a FLinearColor
```

<a id="sym-1028782"></a>

## FReplaceVectorWithLinearColorBuilder::AddColorChildProperty

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 120 · prototype

```
void FReplaceVectorWithLinearColorBuilder::AddColorChildProperty(const TSharedPtr<IPropertyHandle> & StructHandle,const FText & Text,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028806)

Комментарий исходника

```
Adds a child widget representing a component of an FLinearColor

@param	StructHandle	Handle of the FVector being represented as a FLinearColor
@param	Text			Label text
@param	ElementIndex	Element of the FVector it represents (0-2)
@param	ChildrenBuilder	The builder object
```

<a id="sym-1028783"></a>

## FReplaceVectorWithLinearColorBuilder::GeneratePropertyContent

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 128 · prototype

```
void FReplaceVectorWithLinearColorBuilder::GeneratePropertyContent(const TSharedRef<IPropertyHandle> & Handle,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028807)

Комментарий исходника

```
Generates a child property, handling nested arrays and structs by creating a child property builder.

@param	Handle			Property handle of the property being generated
@param	ChildrenBuilder	The current builder object
```

<a id="sym-1028784"></a>

## FReplaceVectorWithLinearColorBuilder::OnGenerateArrayElementWidget

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 137 · prototype

```
void FReplaceVectorWithLinearColorBuilder::OnGenerateArrayElementWidget(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028808)

Комментарий исходника

```
Called by the array builder when it needs to generate a new child widget

@param	ElementProperty	Property handle of the array element
@param	ElementIndex	Index of the element in the array
@param	ChildrenBuilder	The current builder object
```

<a id="sym-1028785"></a>

## FReplaceVectorWithLinearColorBuilder::OnGetColorElementValue

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 145 · prototype

```
TOptional<float> FReplaceVectorWithLinearColorBuilder::OnGetColorElementValue(TSharedPtr<IPropertyHandle> StructHandle,int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028809)

Комментарий исходника

```
Called by the color element widgets to determine the current color element value

@param	StructHandle	Property handle of the FVector representing the color
@param	ElementIndex	Element of the FVector it represents (0-2)
```

<a id="sym-1028786"></a>

## FReplaceVectorWithLinearColorBuilder::OnColorElementValueCommitted

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 155 · prototype

```
void FReplaceVectorWithLinearColorBuilder::OnColorElementValueCommitted(float NewValue,ETextCommit::Type CommitType,TSharedPtr<IPropertyHandle> StructHandle,int32 ElementIndex)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028810)

Комментарий исходника

```
Called when a numeric component is set.

@param	NewValue		New element value
@param	CommitType		Specifies how the result was entered
@param	StructHandle	Property handle of the FVector representing the color
@param	ElementIndex	Element of the FVector it represents (0-2)
```

<a id="sym-1028787"></a>

## FReplaceVectorWithLinearColorBuilder::OnColorElementValueChanged

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 164 · prototype

```
void FReplaceVectorWithLinearColorBuilder::OnColorElementValueChanged(float NewValue,TSharedPtr<IPropertyHandle> StructHandle,int32 ElementIndex)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028811)

Комментарий исходника

```
Called when a numeric component is changed.

@param	NewValue		New element value
@param	StructHandle	Property handle of the FVector representing the color
@param	ElementIndex	Element of the FVector it represents (0-2)
```

<a id="sym-1028788"></a>

## FReplaceVectorWithLinearColorBuilder::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 167 · prototype

```
void FReplaceVectorWithLinearColorBuilder::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028813)

Комментарий исходника

```
Called when the slider is moved on a numeric entry box
```

<a id="sym-1028789"></a>

## FReplaceVectorWithLinearColorBuilder::OnEndSliderMovement

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 170 · prototype

```
void FReplaceVectorWithLinearColorBuilder::OnEndSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028814)

Комментарий исходника

```
Called when the slider is released on a numeric entry box
```

<a id="sym-1028790"></a>

## FReplaceVectorWithLinearColorBuilder::OnGetColorForColorBlock

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 173 · prototype

```
FLinearColor FReplaceVectorWithLinearColorBuilder::OnGetColorForColorBlock(TSharedPtr<IPropertyHandle> StructHandle) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028812)

Комментарий исходника

```
Returns the FLinearColor represented by the FVector pointed to by the property handle
```

<a id="sym-1028791"></a>

## FReplaceVectorWithLinearColorBuilder::OnMouseButtonDownColorBlock

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 178 · prototype

```
FReply FReplaceVectorWithLinearColorBuilder::OnMouseButtonDownColorBlock(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TSharedPtr<IPropertyHandle> StructHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028815)

Комментарий исходника

```
Called when mouse is clicked on the color widget
```

<a id="sym-1028792"></a>

## FReplaceVectorWithLinearColorBuilder::CreateColorPicker

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 181 · prototype

```
void FReplaceVectorWithLinearColorBuilder::CreateColorPicker(const TSharedPtr<IPropertyHandle> & StructHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028816)

Комментарий исходника

```
Creates a color picker window
```

<a id="sym-1028793"></a>

## FReplaceVectorWithLinearColorBuilder::OnSetColorFromColorPicker

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 189 · prototype

```
void FReplaceVectorWithLinearColorBuilder::OnSetColorFromColorPicker(FLinearColor NewColor,TSharedPtr<IPropertyHandle> StructHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028817)

Комментарий исходника

```
Called when a color is chosen from the color picker

@param	NewColor		Color that was chosen
@param	StructHandle	Property handle of the FVector representing the color
```

<a id="sym-1028794"></a>

## FReplaceVectorWithLinearColorBuilder::OnColorPickerCancelled

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 197 · prototype

```
void FReplaceVectorWithLinearColorBuilder::OnColorPickerCancelled(FLinearColor OriginalColor,TSharedPtr<IPropertyHandle> StructHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028818)

Комментарий исходника

```
Called when the color picker is cancelled

@param	OriginalColor	Original value of the property
@param	StructHandle	Property handle of the FVector representing the color
```

<a id="sym-1028795"></a>

## FReplaceVectorWithLinearColorBuilder::OnColorPickerInteractiveBegin

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 200 · prototype

```
void FReplaceVectorWithLinearColorBuilder::OnColorPickerInteractiveBegin()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028819)

Комментарий исходника

```
Called when a drag starts in the color picker
```

<a id="sym-1028796"></a>

## FReplaceVectorWithLinearColorBuilder::OnColorPickerInteractiveEnd

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 203 · prototype

```
void FReplaceVectorWithLinearColorBuilder::OnColorPickerInteractiveEnd()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028820)

Комментарий исходника

```
Called when a drag ends in the color picker
```

<a id="sym-1028797"></a>

## __anoncec101ff0111::GetColorElementValue

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 227 · function

```
float __anoncec101ff0111::GetColorElementValue(const TSharedPtr<IPropertyHandle> & StructHandle,int32 ElementIndex)
```

AST · строки 227–232

```
229 Объявляет — FVector Result;
230 Вызывает ensure(StructHandle->GetValue(Result) == FPropertyAccess::Success)
231 Возвращает static_cast<float>(Result[ElementIndex])
```

<a id="sym-1028798"></a>

## __anoncec101ff0111::SetColorElementValue

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 234 · function

```
void __anoncec101ff0111::SetColorElementValue(const TSharedPtr<IPropertyHandle> & StructHandle,int32 ElementIndex,float Value)
```

AST · строки 234–240

```
236 Объявляет — FVector Result;
237 Вызывает ensure(StructHandle->GetValue(Result) == FPropertyAccess::Success)
238 Записывает в Result[ElementIndex] значение Value
239 Вызывает ensure(StructHandle->SetValue(Result) == FPropertyAccess::Success)
```

<a id="sym-1028799"></a>

## __anoncec101ff0111::GetColorValue

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 242 · function

```
FLinearColor __anoncec101ff0111::GetColorValue(const TSharedPtr<IPropertyHandle> & StructHandle)
```

AST · строки 242–247

```
244 Объявляет — FVector Result;
245 Вызывает ensure(StructHandle->GetValue(Result) == FPropertyAccess::Success)
246 Возвращает FLinearColor(static_cast<float>(Result.X), static_cast<float>(Result.Y), static_cast<float>(Result.Z), 1.0f)
```

<a id="sym-1028800"></a>

## __anoncec101ff0111::SetColorValue

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 249 · function

```
void __anoncec101ff0111::SetColorValue(const TSharedPtr<IPropertyHandle> & StructHandle,FLinearColor Value)
```

AST · строки 249–253

```
251 Объявляет — FVector ValueAsVector(Value.R, Value.G, Value.B);
252 Вызывает ensure(StructHandle->SetValue(ValueAsVector) == FPropertyAccess::Success)
```

<a id="sym-1028801"></a>

## FReplaceVectorWithLinearColorBuilder::FReplaceVectorWithLinearColorBuilder

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 257 · function

```
FReplaceVectorWithLinearColorBuilder::FReplaceVectorWithLinearColorBuilder(TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 257–270

```
258 Инициализирует — : PropertyHandle(InPropertyHandle) , bIsVectorProperty(false) , bIsUsingSlider(false)
263 Объявляет — FProperty* Property = InPropertyHandle->GetProperty();
265 Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
267   Объявляет — FName StructType = StructProperty->Struct->GetFName();
268   Записывает в bIsVectorProperty значение (StructType == NAME_Vector)
```

<a id="sym-1028802"></a>

## FReplaceVectorWithLinearColorBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 273 · function

```
void FReplaceVectorWithLinearColorBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 273–305

```
277 Если (PropertyHandle->GetProperty() != nullptr)
279   Операция — NodeRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
284   Если (bIsVectorProperty)
287     Операция — NodeRow.ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(250.0f) [ CreateColorWidget(PropertyHandle) ]
294   Иначе
297     Операция — NodeRow.ValueContent() .MinDesiredWidth(1) .MaxDesiredWidth(4096) [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1028803"></a>

## FReplaceVectorWithLinearColorBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 308 · function

```
void FReplaceVectorWithLinearColorBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 308–330

```
310 Если (bIsVectorProperty)
313   Вызывает AddColorChildProperty(PropertyHandle, LOCTEXT("RedComponent", "R"), 0, ChildrenBuilder)
314   Вызывает AddColorChildProperty(PropertyHandle, LOCTEXT("GreenComponent", "G"), 1, ChildrenBuilder)
315   Вызывает AddColorChildProperty(PropertyHandle, LOCTEXT("BlueComponent", "B"), 2, ChildrenBuilder)
317 Иначе
320   Объявляет — uint32 NumChildren;
321   Вызывает ensure(PropertyHandle->GetNumChildren(NumChildren) == FPropertyAccess::Success)
323   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
325     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIndex);
326     Вызывает check(ChildHandle.IsValid())
327     Вызывает GeneratePropertyContent(ChildHandle.ToSharedRef(), ChildrenBuilder)
```

<a id="sym-1028804"></a>

## FReplaceVectorWithLinearColorBuilder::GetName

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 333 · function

```
FName FReplaceVectorWithLinearColorBuilder::GetName() const
```

AST · строки 333–341

```
335 Если (PropertyHandle->GetProperty() != nullptr)
337   Возвращает PropertyHandle->GetProperty()->GetFName()
340 Возвращает NAME_None
```

<a id="sym-1028805"></a>

## FReplaceVectorWithLinearColorBuilder::CreateColorWidget

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 345 · function

```
TSharedRef<SWidget> FReplaceVectorWithLinearColorBuilder::CreateColorWidget(const TSharedPtr<IPropertyHandle> & StructHandle)
```

AST · строки 345–359

```
347 Объявляет — FSlateFontInfo NormalText = IDetailLayoutBuilder::GetDetailFont();
349 Возвращает SNew(SBox) .VAlign(VAlign_Center) [ SAssignNew(ColorPickerParentWidget, SColorBlock) .Color(this, &FReplaceVectorWithLinearColorBuilder::OnGetColorForColorBlock, StructHandle) .ShowBackgroundForAlpha(false) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .OnMouseButtonDown(this, &FReplaceVectorWithLinearColorBuilder::OnMouseButtonDownColorBlock, StructHandle) .Size(FVector2D(70.0f, 12.0f)) ]
```

<a id="sym-1028806"></a>

## FReplaceVectorWithLinearColorBuilder::AddColorChildProperty

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 362 · function

```
void FReplaceVectorWithLinearColorBuilder::AddColorChildProperty(const TSharedPtr<IPropertyHandle> & StructHandle,const FText & Text,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 362–386

```
364 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("Color", "Color")) .NameContent() [ SNew(STextBlock) .Text(Text) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) ] .ValueContent() .MinDesiredWidth(100.0f) .MaxDesiredWidth(100.0f) [ SNew(SNumericEntryBox<float>) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Value(this, &FReplaceVectorWithLinearColorBuilder::OnGetColorElementValue, StructHandle, ElementIndex) .OnValueCommitted(this, &FReplaceVectorWithLinearColorBuilder::OnColorElementValueCommitted, StructHandle, ElementIndex) .OnValueChanged(this, &FReplaceVectorWithLinearColorBuilder::OnColorElementValueChanged, StructHandle, ElementIndex) .OnBeginSliderMovement(this, &FReplaceVectorWithLinearColorBuilder::OnBeginSliderMovement) .OnEndSliderMovement(this, &FReplaceVectorWithLinearColorBuilder::OnEndSliderMovement) .AllowSpin(true) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) ]
```

<a id="sym-1028807"></a>

## FReplaceVectorWithLinearColorBuilder::GeneratePropertyContent

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 389 · function

```
void FReplaceVectorWithLinearColorBuilder::GeneratePropertyContent(const TSharedRef<IPropertyHandle> & Handle,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 389–416

```
392 Объявляет — uint32 NumChildren = 0;
393 Вызывает ensure(Handle->GetNumChildren(NumChildren) == FPropertyAccess::Success)
394 Объявляет — bool bHasChildren = (NumChildren > 0);
395 Объявляет — bool bIsArray = Handle->AsArray().IsValid();
397 Если (bIsArray)
400   Объявляет — TSharedRef<FDetailArrayBuilder> ArrayBuilder = MakeShareable(new FDetailArrayBuilder(Handle));
401   Вызывает ArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FReplaceVectorWithLinearColorBuilder::OnGenerateArrayElementWidget))
402   Вызывает ChildrenBuilder.AddCustomBuilder(ArrayBuilder)
404 Иначе
404   Если (bHasChildren)
408     Объявляет — TSharedRef<FReplaceVectorWithLinearColorBuilder> StructBuilder = MakeShareable(new FReplaceVectorWithLinearColorBuilder(Handle));
409     Вызывает ChildrenBuilder.AddCustomBuilder(StructBuilder)
411   Иначе
414     Вызывает ChildrenBuilder.AddProperty(Handle)
```

<a id="sym-1028808"></a>

## FReplaceVectorWithLinearColorBuilder::OnGenerateArrayElementWidget

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 419 · function

```
void FReplaceVectorWithLinearColorBuilder::OnGenerateArrayElementWidget(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

Передаёт управление GeneratePropertyContent с аргументами ElementProperty, ChildrenBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 419–422

```
421 Вызывает GeneratePropertyContent(ElementProperty, ChildrenBuilder)
```

<a id="sym-1028809"></a>

## FReplaceVectorWithLinearColorBuilder::OnGetColorElementValue

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 425 · function

```
TOptional<float> FReplaceVectorWithLinearColorBuilder::OnGetColorElementValue(TSharedPtr<IPropertyHandle> StructHandle,int32 ElementIndex) const
```

Возвращает результат GetColorElementValue с аргументами StructHandle, ElementIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает GetColorElementValue(StructHandle, ElementIndex)
```

<a id="sym-1028810"></a>

## FReplaceVectorWithLinearColorBuilder::OnColorElementValueCommitted

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 431 · function

```
void FReplaceVectorWithLinearColorBuilder::OnColorElementValueCommitted(float NewValue,ETextCommit::Type CommitType,TSharedPtr<IPropertyHandle> StructHandle,int32 ElementIndex)
```

Передаёт управление SetColorElementValue с аргументами StructHandle, ElementIndex, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 431–434

```
433 Вызывает SetColorElementValue(StructHandle, ElementIndex, NewValue)
```

<a id="sym-1028811"></a>

## FReplaceVectorWithLinearColorBuilder::OnColorElementValueChanged

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 437 · function

```
void FReplaceVectorWithLinearColorBuilder::OnColorElementValueChanged(float NewValue,TSharedPtr<IPropertyHandle> StructHandle,int32 ElementIndex)
```

AST · строки 437–443

```
439 Если (bIsUsingSlider)
441   Вызывает SetColorElementValue(StructHandle, ElementIndex, NewValue)
```

<a id="sym-1028812"></a>

## FReplaceVectorWithLinearColorBuilder::OnGetColorForColorBlock

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 446 · function

```
FLinearColor FReplaceVectorWithLinearColorBuilder::OnGetColorForColorBlock(TSharedPtr<IPropertyHandle> StructHandle) const
```

Возвращает результат GetColorValue с аргументами StructHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает GetColorValue(StructHandle)
```

<a id="sym-1028813"></a>

## FReplaceVectorWithLinearColorBuilder::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 452 · function

```
void FReplaceVectorWithLinearColorBuilder::OnBeginSliderMovement()
```

AST · строки 452–456

```
454 Вызывает GEditor->BeginTransaction(LOCTEXT("SetColorProperty", "Set Color Property"))
455 Записывает в bIsUsingSlider значение true
```

<a id="sym-1028814"></a>

## FReplaceVectorWithLinearColorBuilder::OnEndSliderMovement

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 459 · function

```
void FReplaceVectorWithLinearColorBuilder::OnEndSliderMovement(float NewValue)
```

AST · строки 459–463

```
461 Записывает в bIsUsingSlider значение false
462 Вызывает GEditor->EndTransaction()
```

<a id="sym-1028815"></a>

## FReplaceVectorWithLinearColorBuilder::OnMouseButtonDownColorBlock

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 466 · function

```
FReply FReplaceVectorWithLinearColorBuilder::OnMouseButtonDownColorBlock(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TSharedPtr<IPropertyHandle> StructHandle)
```

AST · строки 466–475

```
468 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
470   Возвращает FReply::Unhandled()
473 Вызывает CreateColorPicker(StructHandle)
474 Возвращает FReply::Handled()
```

<a id="sym-1028816"></a>

## FReplaceVectorWithLinearColorBuilder::CreateColorPicker

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 478 · function

```
void FReplaceVectorWithLinearColorBuilder::CreateColorPicker(const TSharedPtr<IPropertyHandle> & StructHandle)
```

AST · строки 478–495

```
480 Записывает в OldColorValue значение GetColorValue(StructHandle)
482 Объявляет — FColorPickerArgs PickerArgs;
483 Записывает в PickerArgs.bUseAlpha значение false
484 Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение false
485 Записывает в PickerArgs.bOnlyRefreshOnOk значение false
486 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
487 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &FReplaceVectorWithLinearColorBuilder::OnSetColorFromColorPicker, StructHandle)
488 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &FReplaceVectorWithLinearColorBuilder::OnColorPickerCancelled, StructHandle)
489 Записывает в PickerArgs.OnInteractivePickBegin значение FSimpleDelegate::CreateSP(this, &FReplaceVectorWithLinearColorBuilder::OnColorPickerInteractiveBegin)
490 Записывает в PickerArgs.OnInteractivePickEnd значение FSimpleDelegate::CreateSP(this, &FReplaceVectorWithLinearColorBuilder::OnColorPickerInteractiveEnd)
491 Записывает в PickerArgs.InitialColor значение OldColorValue
492 Записывает в PickerArgs.ParentWidget значение ColorPickerParentWidget
494 Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-1028817"></a>

## FReplaceVectorWithLinearColorBuilder::OnSetColorFromColorPicker

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 498 · function

```
void FReplaceVectorWithLinearColorBuilder::OnSetColorFromColorPicker(FLinearColor NewColor,TSharedPtr<IPropertyHandle> StructHandle)
```

Передаёт управление SetColorValue с аргументами StructHandle, NewColor. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает SetColorValue(StructHandle, NewColor)
```

<a id="sym-1028818"></a>

## FReplaceVectorWithLinearColorBuilder::OnColorPickerCancelled

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 504 · function

```
void FReplaceVectorWithLinearColorBuilder::OnColorPickerCancelled(FLinearColor OriginalColor,TSharedPtr<IPropertyHandle> StructHandle)
```

Передаёт управление SetColorValue с аргументами StructHandle, OldColorValue. Сам вызов записан как отдельная инструкция.

AST · строки 504–507

```
506 Вызывает SetColorValue(StructHandle, OldColorValue)
```

<a id="sym-1028819"></a>

## FReplaceVectorWithLinearColorBuilder::OnColorPickerInteractiveBegin

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 510 · function

```
void FReplaceVectorWithLinearColorBuilder::OnColorPickerInteractiveBegin()
```

AST · строки 510–513

```
512 Вызывает GEditor->BeginTransaction(LOCTEXT("SetColorProperty", "Set Color Property"))
```

<a id="sym-1028820"></a>

## FReplaceVectorWithLinearColorBuilder::OnColorPickerInteractiveEnd

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 516 · function

```
void FReplaceVectorWithLinearColorBuilder::OnColorPickerInteractiveEnd()
```

Передаёт управление GEditor->EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает GEditor->EndTransaction()
```

<a id="sym-1028821"></a>

## FRawDistributionVectorStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 522 · function

```
TSharedRef<IPropertyTypeCustomization> FRawDistributionVectorStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FRawDistributionVectorStructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает MakeShareable(new FRawDistributionVectorStructCustomization)
```

<a id="sym-1028822"></a>

## FRawDistributionVectorStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 528 · function

```
void FRawDistributionVectorStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 528–541

```
530 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(1) .MaxDesiredWidth(4096) [ StructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1028823"></a>

## FRawDistributionVectorStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.cpp, строка 544 · function

```
void FRawDistributionVectorStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 544–568

```
547 Объявляет — bool bTreatAsColor = StructPropertyHandle->HasMetaData("TreatAsColor");
549 Объявляет — uint32 NumChildren;
550 Вызывает ensure(StructPropertyHandle->GetNumChildren(NumChildren) == FPropertyAccess::Success)
554 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
556   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex);
557   Вызывает check(ChildHandle.IsValid())
558   Если (bTreatAsColor)
560     Объявляет — TSharedRef<FReplaceVectorWithLinearColorBuilder> CustomBuilder = MakeShareable(new FReplaceVectorWithLinearColorBuilder(ChildHandle.ToSharedRef()));
561     Вызывает StructBuilder.AddCustomBuilder(CustomBuilder)
563   Иначе
565     Вызывает StructBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-1028824"></a>

## FRawDistributionVectorStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FRawDistributionVectorStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028821)

<a id="sym-1028825"></a>

## FRawDistributionVectorStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.h, строка 21 · prototype

```
void FRawDistributionVectorStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028822)

Комментарий исходника

```
IPropertyTypeCustomization instance
```

<a id="sym-1028826"></a>

## FRawDistributionVectorStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/RawDistributionVectorStructCustomization.h, строка 22 · prototype

```
void FRawDistributionVectorStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028823)

<a id="sym-1028827"></a>

## FReflectionCaptureDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ReflectionCaptureDetails.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FReflectionCaptureDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FReflectionCaptureDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает MakeShareable( new FReflectionCaptureDetails )
```

<a id="sym-1028828"></a>

## FReflectionCaptureDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ReflectionCaptureDetails.cpp, строка 23 · function

```
void FReflectionCaptureDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 23–132

```
25 Объявляет — TSharedPtr<IPropertyHandle> PostProcessMaterialHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UReflectionCaptureComponent, PostProcessMaterial));
26 Если (!PostProcessMaterialHandle->IsValidHandle())
28   Завершает вызов без значения
31 Объявляет — IDetailCategoryBuilder& RuntimeCaptureCategory = DetailLayout.EditCategory("RuntimeCapture");
36 Объявляет — TSharedPtr<IPropertyHandle> RuntimeCaptureHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UReflectionCaptureComponent, bRuntimeCapture));
37 Объявляет — IDetailPropertyRow& RuntimeCaptureRow = RuntimeCaptureCategory.AddProperty(RuntimeCaptureHandle.ToSharedRef());
39 Объявляет — auto IsRuntimeModeMismatched = [RuntimeCaptureHandle]() -> bool { bool bRuntime = false; if (RuntimeCaptureHandle->GetValue(bRuntime) != FPropertyAccess::Success) { return false; // multi-edit with mixed values, etc. } static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.ReflectionCapture.Runtime")); const bool bRuntimeMode = CVar && CVar->GetValueOnGameThread() != 0; return bRuntime != bRuntimeMode; };
51 Операция — RuntimeCaptureRow.CustomWidget() .NameContent() [ RuntimeCaptureHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ RuntimeCaptureHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ PropertyCustomizationHelpers::MakeCustomButton( FAppStyle::Get().GetBrush("Icons.WarningWithColor"), FSimpleDelegate(), LOCTEXT("RuntimeCaptureCVarMismatch", "This capture won't render in the current reflection capture mode.\nr.ReflectionCapture.Runtime selects baked (0) or runtime (1) captures.\nRuntimeCapture must match the CVar for this capture to be visible."), false, TAttribute<EVisibility>::CreateLambda([IsRuntimeModeMismatched]() { return IsRuntimeModeMismatched() ? EVisibility::Visible : EVisibility::Collapsed; })) ] ]
81 Объявляет — IDetailPropertyRow& PropertyRow = RuntimeCaptureCategory.AddProperty(PostProcessMaterialHandle.ToSharedRef());
83 Объявляет — TSharedRef<SObjectPropertyEntryBox> ObjectEntryBox = SNew(SObjectPropertyEntryBox) .PropertyHandle(PostProcessMaterialHandle) .AllowedClass(UMaterialInterface::StaticClass()) .ThumbnailPool(DetailLayout.GetThumbnailPool()) .CustomButtonSlot() [ PropertyCustomizationHelpers::MakeCustomButton( FAppStyle::Get().GetBrush("Icons.ErrorWithColor"), FSimpleDelegate(), LOCTEXT("InvalidPostProcessMaterial", "Invalid reflection capture post process material.\nConfirm that Blendable Location is Scene Color Before Bloom."), false, TAttribute<EVisibility>::CreateLambda([PostProcessMaterialHandle]() { UObject* MaterialObj = nullptr; PostProcessMaterialHandle->GetValue(MaterialObj); UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(MaterialObj); if (!MaterialInterface) { return EVisibility::Collapsed; } UMaterial* BaseMaterial = MaterialInterface->GetMaterial(); if (BaseMaterial && BaseMaterial->IsPostProcessMaterial() && MaterialInterface->GetUserSceneTextureOutput(BaseMaterial).IsNone() && MaterialInterface->GetBlendableLocation(BaseMaterial) == BL_SceneColorBeforeBloom) { return EVisibility::Collapsed; } return EVisibility::Visible; })) ];
118 Объявляет — float MinWidth, MaxWidth;
119 Вызывает ObjectEntryBox->GetDesiredWidth(MinWidth, MaxWidth)
121 Операция — PropertyRow.CustomWidget() .NameContent() [ PostProcessMaterialHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(MinWidth) .MaxDesiredWidth(MaxWidth) [ ObjectEntryBox ]
```

<a id="sym-1028829"></a>

## FReflectionCaptureDetails::CustomizeDetails::__anon847000e90102

Source/Editor/DetailCustomizations/Private/ReflectionCaptureDetails.cpp, строка 40 · function

```
bool FReflectionCaptureDetails::CustomizeDetails::__anon847000e90102()
```

Лямбда AST · строки 40–49

```
39 Захват лямбды — [RuntimeCaptureHandle]
41 Объявляет — bool bRuntime = false;
42 Если (RuntimeCaptureHandle->GetValue(bRuntime) != FPropertyAccess::Success)
44   Возвращает false
46 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.ReflectionCapture.Runtime"));
47 Объявляет — const bool bRuntimeMode = CVar && CVar->GetValueOnGameThread() != 0;
48 Возвращает bRuntime != bRuntimeMode
```

<a id="sym-1028830"></a>

## FReflectionCaptureDetails::CustomizeDetails::__anon847000e90202

Source/Editor/DetailCustomizations/Private/ReflectionCaptureDetails.cpp, строка 76 · function

```
FReflectionCaptureDetails::CustomizeDetails::__anon847000e90202()
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [IsRuntimeModeMismatched]
77 Возвращает IsRuntimeModeMismatched() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1028831"></a>

## FReflectionCaptureDetails::CustomizeDetails::__anon847000e90302

Source/Editor/DetailCustomizations/Private/ReflectionCaptureDetails.cpp, строка 96 · function

```
FReflectionCaptureDetails::CustomizeDetails::__anon847000e90302()
```

Лямбда AST · строки 96–115

```
95 Захват лямбды — [PostProcessMaterialHandle]
97 Объявляет — UObject* MaterialObj = nullptr;
98 Вызывает PostProcessMaterialHandle->GetValue(MaterialObj)
99 Объявляет — UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(MaterialObj);
100 Если (!MaterialInterface)
102   Возвращает EVisibility::Collapsed
105 Объявляет — UMaterial* BaseMaterial = MaterialInterface->GetMaterial();
106 Если (BaseMaterial && BaseMaterial->IsPostProcessMaterial() && MaterialInterface->GetUserSceneTextureOutput(BaseMaterial).IsNone() && MaterialInterface->GetBlendableLocation(BaseMaterial) == BL_SceneColorBeforeBloom)
111   Возвращает EVisibility::Collapsed
114 Возвращает EVisibility::Visible
```

<a id="sym-1028832"></a>

## FReflectionCaptureDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ReflectionCaptureDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FReflectionCaptureDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028827)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028833"></a>

## FReflectionCaptureDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ReflectionCaptureDetails.h, строка 17 · prototype

```
void FReflectionCaptureDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028828)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028834"></a>

## SRenderPassesCustomization::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.cpp, строка 55 · function

```
SRenderPassesCustomization::SLATE_BEGIN_ARGS(SRenderPassesCustomization)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1028835"></a>

## SRenderPassesCustomization::SLATE_ARGUMENT

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.cpp, строка 56 · function

```
SRenderPassesCustomization::SLATE_ARGUMENT(FCompositionGraphCapturePasses *,Property)
```

Границы Ctags · строки 56–95

```
61 Записывает в Property значение InArgs._Property
63 Объявляет — auto OnGenerateWidget = [](TSharedPtr<FRenderPassInfo> RenderPass){ return SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(RenderPass->Text); };
69 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ComboBox, SComboBox<TSharedPtr<FRenderPassInfo>>) .OptionsSource(&ComboEntries) .OnSelectionChanged(this, &SRenderPassesCustomization::OnAddElement) .OnGenerateWidget_Lambda(OnGenerateWidget) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ComboText", "Add Render Pass...")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(EnabledPassesContainer, SVerticalBox) ] ]
94 Вызывает Update()
```

<a id="sym-1028836"></a>

## SRenderPassesCustomization::SLATE_ARGUMENT::__anond8a293ec0102

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.cpp, строка 63 · function

```
SRenderPassesCustomization::SLATE_ARGUMENT::__anond8a293ec0102(TSharedPtr<FRenderPassInfo> RenderPass)
```

Лямбда AST · строки 63–67

```
63 Захват лямбды — []
64 Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(RenderPass->Text)
```

<a id="sym-1028837"></a>

## SRenderPassesCustomization::Update

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.cpp, строка 97 · function

```
void SRenderPassesCustomization::Update()
```

AST · строки 97–169

```
99 Объявляет — TMap<FString, FText> AllAvailablePasses;
101 Вызывает ComboEntries.Reset()
103 Вызывает EnabledPassesContainer->ClearChildren()
105 Объявляет — struct FIterator { TMap<FString, FText>& RenderPasses; FIterator(TMap<FString, FText>& InRenderPasses) : RenderPasses(InRenderPasses) {} void ProcessValue(const FString& InName, UMaterialInterface* Material, const FText& InText) { RenderPasses.Add(InName, InText); } } Iterator(AllAvailablePasses);
117 Вызывает GetBufferVisualizationData().IterateOverAvailableMaterials(Iterator)
119 Перебор — for (auto& Pair : AllAvailablePasses)
121   Объявляет — const int32 PropertyIndex = Property->Value.IndexOfByKey(Pair.Key);
122   Если (PropertyIndex == INDEX_NONE)
124     Вызывает ComboEntries.Add(MakeShareable( new FRenderPassInfo{ Pair.Key, Pair.Value } ))
126   Иначе
128     Объявляет — TSharedRef<SWidget> RemoveButton = PropertyCustomizationHelpers::MakeRemoveButton( FSimpleDelegate::CreateLambda([this, PropertyIndex] { if (PropertyIndex < Property->Value.Num()) { Property->Value.RemoveAt(PropertyIndex); Update(); } }));
138     Операция — EnabledPassesContainer->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(5.f, 0)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(Pair.Value) ] + SHorizontalBox::Slot() .Padding(FMargin(5.f, 0)) .VAlign(VAlign_Center) .AutoWidth() [ RemoveButton ] ]
163 Вызывает ComboEntries.Sort([](const TSharedPtr<FRenderPassInfo>& A, const TSharedPtr<FRenderPassInfo>& B){ return A->Text.CompareToCaseIgnored(B->Text) < 0; })
167 Вызывает ComboBox->ClearSelection()
168 Вызывает ComboBox->SetVisibility(ComboEntries.Num() == 0 ? EVisibility::Collapsed : EVisibility::Visible)
```

<a id="sym-1028838"></a>

## SRenderPassesCustomization::Update::FIterator::FIterator

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.cpp, строка 109 · function

```
SRenderPassesCustomization::Update::FIterator::FIterator(TMap<FString,FText> & InRenderPasses)
```

AST · строки 109–109

```
109 Инициализирует — : RenderPasses(InRenderPasses)
109 Пустое тело функции.
```

<a id="sym-1028839"></a>

## SRenderPassesCustomization::Update::FIterator::ProcessValue

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.cpp, строка 111 · function

```
void SRenderPassesCustomization::Update::FIterator::ProcessValue(const FString & InName,UMaterialInterface * Material,const FText & InText)
```

Передаёт управление RenderPasses.Add с аргументами InName, InText. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает RenderPasses.Add(InName, InText)
```

<a id="sym-1028840"></a>

## SRenderPassesCustomization::Update::__anond8a293ec0202

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.cpp, строка 130 · function

```
SRenderPassesCustomization::Update::__anond8a293ec0202
```

Лямбда AST · строки 130–136

```
129 Захват лямбды — [this, PropertyIndex]
131 Если (PropertyIndex < Property->Value.Num())
133   Вызывает Property->Value.RemoveAt(PropertyIndex)
134   Вызывает Update()
```

<a id="sym-1028841"></a>

## SRenderPassesCustomization::Update::__anond8a293ec0302

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.cpp, строка 163 · function

```
SRenderPassesCustomization::Update::__anond8a293ec0302(const TSharedPtr<FRenderPassInfo>& A, const TSharedPtr<FRenderPassInfo>& B)
```

Лямбда AST · строки 163–165

```
163 Захват лямбды — []
164 Возвращает A->Text.CompareToCaseIgnored(B->Text) < 0
```

<a id="sym-1028842"></a>

## SRenderPassesCustomization::OnAddElement

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.cpp, строка 173 · function

```
void SRenderPassesCustomization::OnAddElement(TSharedPtr<FRenderPassInfo> RenderPass,ESelectInfo::Type)
```

AST · строки 173–180

```
175 Если (RenderPass.IsValid())
177   Вызывает Property->Value.Add(RenderPass->Name)
178   Вызывает Update()
```

<a id="sym-1028843"></a>

## FRenderPassesCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.cpp, строка 191 · function

```
TSharedRef<IPropertyTypeCustomization> FRenderPassesCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FRenderPassesCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает MakeShareable( new FRenderPassesCustomization )
```

<a id="sym-1028844"></a>

## FRenderPassesCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.cpp, строка 196 · function

```
void FRenderPassesCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 196–226

```
198 Объявляет — FCompositionGraphCapturePasses* Settings = nullptr;
200 Если (InPropertyHandle->IsValidHandle())
202   Объявляет — TArray<void*> StructPtrs;
203   Вызывает InPropertyHandle->AccessRawData(StructPtrs)
204   Перебор — for (void* RawPtr : StructPtrs)
206     Если (RawPtr)
208       Записывает в Settings значение reinterpret_cast<FCompositionGraphCapturePasses*>(RawPtr)
209       Выходит из ближайшего цикла или switch — break;
214 Операция — HeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) .MinDesiredWidth(200.f) [ SNew(SRenderPassesCustomization) .Property(Settings) ]
```

<a id="sym-1028845"></a>

## FRenderPassesCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FRenderPassesCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028843)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028846"></a>

## FRenderPassesCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.h, строка 19 · prototype

```
void FRenderPassesCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028844)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028847"></a>

## FRenderPassesCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/RenderPassesCustomization.h, строка 20 · function

```
void FRenderPassesCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1028848"></a>

## FRotatorStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/RotatorStructCustomization.cpp, строка 26 · function

```
TSharedRef<IPropertyTypeCustomization> FRotatorStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FRotatorStructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает MakeShareable(new FRotatorStructCustomization)
```

<a id="sym-1028849"></a>

## FRotatorStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/RotatorStructCustomization.cpp, строка 31 · function

```
void FRotatorStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 31–37

```
33 Если (UE::Editor::DetailCustomizations::Private::ShowRotator3Children.GetValueOnGameThread())
35   Вызывает FMathStructCustomization::CustomizeChildren(StructPropertyHandle, StructBuilder, StructCustomizationUtils)
```

<a id="sym-1028850"></a>

## FRotatorStructCustomization::GetSortedChildren

Source/Editor/DetailCustomizations/Private/RotatorStructCustomization.cpp, строка 39 · function

```
void FRotatorStructCustomization::GetSortedChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,TArray<TSharedRef<IPropertyHandle>> & OutChildren)
```

AST · строки 39–94

```
41 Объявляет — static const FName Roll("Roll");
42 Объявляет — static const FName Pitch("Pitch");
43 Объявляет — static const FName Yaw("Yaw");
45 Объявляет — const bool bUseForwardRightUpDisplayNames = AxisDisplayInfo::UseForwardRightUpDisplayNames();
47 Объявляет — TSharedPtr< IPropertyHandle > RotatorChildren[3];
49 Объявляет — uint32 NumChildren;
50 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
52 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
54   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
55   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
57   Если (PropertyName == Roll)
59     Если (bUseForwardRightUpDisplayNames)
61       Вызывает ChildHandle->SetPropertyDisplayName(LOCTEXT("RollDisplayName", "Roll"))
62       Вызывает ChildHandle->SetToolTipText(LOCTEXT("RollToolTip", "Roll (degrees) around Forward (was X) axis"))
65     Записывает в RotatorChildren[0] значение ChildHandle
67   Иначе
67     Если (PropertyName == Pitch)
69       Если (bUseForwardRightUpDisplayNames)
71         Вызывает ChildHandle->SetPropertyDisplayName(LOCTEXT("PitchDisplayName", "Pitch"))
72         Вызывает ChildHandle->SetToolTipText(LOCTEXT("PitchToolTip", "Pitch (degrees) around Right (was Y) axis"))
75       Записывает в RotatorChildren[1] значение ChildHandle
77     Иначе
79       Вызывает check(PropertyName == Yaw)
81       Если (bUseForwardRightUpDisplayNames)
83         Вызывает ChildHandle->SetPropertyDisplayName(LOCTEXT("YawDisplayName", "Yaw"))
84         Вызывает ChildHandle->SetToolTipText(LOCTEXT("YawToolTip", "Yaw (degrees) around Up (was Z) axis"))
87       Записывает в RotatorChildren[2] значение ChildHandle
91 Вызывает OutChildren.Add(RotatorChildren[0].ToSharedRef())
92 Вызывает OutChildren.Add(RotatorChildren[1].ToSharedRef())
93 Вызывает OutChildren.Add(RotatorChildren[2].ToSharedRef())
```

<a id="sym-1028851"></a>

## FRotatorStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/RotatorStructCustomization.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FRotatorStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028848)

Комментарий исходника

```
@return A new instance of this class
```

<a id="sym-1028852"></a>

## FRotatorStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/RotatorStructCustomization.h, строка 26 · prototype

```
void FRotatorStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028849)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1028853"></a>

## FRotatorStructCustomization::GetSortedChildren

Source/Editor/DetailCustomizations/Private/RotatorStructCustomization.h, строка 29 · prototype

```
void FRotatorStructCustomization::GetSortedChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,TArray<TSharedRef<IPropertyHandle>> & OutChildren)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028850)

Комментарий исходника

```
FMathStructCustomization interface
```

<a id="sym-1028854"></a>

## SPerPlatformPropertiesRow::Construct

Source/Editor/DetailCustomizations/Private/SPerPlatformPropertiesWidget.cpp, строка 20 · function

```
void SPerPlatformPropertiesRow::Construct(const FArguments & InArgs,FName PlatformName)
```

AST · строки 20–30

```
22 Записывает в this->OnGenerateWidget значение InArgs._OnGenerateWidget
23 Записывает в this->OnRemovePlatform значение InArgs._OnRemovePlatform
25 Операция — ChildSlot [ MakePerPlatformWidget(PlatformName) ]
```

<a id="sym-1028855"></a>

## SPerPlatformPropertiesRow::RemovePlatform

Source/Editor/DetailCustomizations/Private/SPerPlatformPropertiesWidget.cpp, строка 33 · function

```
FReply SPerPlatformPropertiesRow::RemovePlatform(FName PlatformName)
```

AST · строки 33–41

```
35 Если (OnRemovePlatform.IsBound())
37   Вызывает OnRemovePlatform.Execute(PlatformName)
40 Возвращает FReply::Handled()
```

<a id="sym-1028856"></a>

## SPerPlatformPropertiesRow::MakePerPlatformWidget

Source/Editor/DetailCustomizations/Private/SPerPlatformPropertiesWidget.cpp, строка 43 · function

```
TSharedRef<SWidget> SPerPlatformPropertiesRow::MakePerPlatformWidget(FName InName)
```

AST · строки 43–86

```
45 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
47 Объявляет — TSharedRef<SWidget> Widget = SNew(SBox) .Padding(FMargin(0.0f, 2.0f, 4.0f, 2.0f)) .MinDesiredWidth(50.0f) [ SAssignNew(HorizontalBox, SHorizontalBox) .ToolTipText((InName != NAME_None) ? FText::Format(NSLOCTEXT("SPerPlatformPropertiesWidget", "PerPlatformDesc", "Override for {0}"), FText::AsCultureInvariant(InName.ToString())) : NSLOCTEXT("SPerPlatformPropertiesWidget", "DefaultDesc", "Default value for properties without an override")) +SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Center) [ OnGenerateWidget.Execute(InName) ] ];
64 Если (InName != NAME_None)
66   Операция — HorizontalBox->AddSlot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SPerPlatformPropertiesRow::RemovePlatform, InName) .ToolTipText(FText::Format(NSLOCTEXT("SPerPlatformPropertiesWidget", "RemoveOverrideFor", "Remove Override for {0}"), FText::AsCultureInvariant(InName.ToString()))) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
85 Возвращает Widget
```

<a id="sym-1028857"></a>

## SPerPlatformPropertiesRow::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/SPerPlatformPropertiesWidget.h, строка 28 · function

```
SPerPlatformPropertiesRow::SLATE_BEGIN_ARGS(SPerPlatformPropertiesRow)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-1028858"></a>

## SPerPlatformPropertiesRow::SLATE_EVENT

Source/Editor/DetailCustomizations/Private/SPerPlatformPropertiesWidget.h, строка 31 · prototype

```
SPerPlatformPropertiesRow::SLATE_EVENT(FOnGenerateWidget,OnGenerateWidget)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1028859"></a>

## SPerPlatformPropertiesRow::MakePerPlatformWidget

Source/Editor/DetailCustomizations/Private/SPerPlatformPropertiesWidget.h, строка 44 · prototype

```
TSharedRef<SWidget> SPerPlatformPropertiesRow::MakePerPlatformWidget(FName InName)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028856)

<a id="sym-1028860"></a>

## SPerPlatformPropertiesRow::RemovePlatform

Source/Editor/DetailCustomizations/Private/SPerPlatformPropertiesWidget.h, строка 46 · prototype

```
FReply SPerPlatformPropertiesRow::RemovePlatform(FName PlatformName)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028855)

<a id="sym-1028861"></a>

## SPerPlatformPropertiesRow::CheckPlatformCount

Source/Editor/DetailCustomizations/Private/SPerPlatformPropertiesWidget.h, строка 48 · prototype

```
EActiveTimerReturnType SPerPlatformPropertiesRow::CheckPlatformCount(double InCurrentTime,float InDeltaSeconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1028862"></a>

## SPerPlatformPropertiesRow::AddPlatformToMenu

Source/Editor/DetailCustomizations/Private/SPerPlatformPropertiesWidget.h, строка 50 · prototype

```
void SPerPlatformPropertiesRow::AddPlatformToMenu(const FName & PlatformName,const FTextFormat Format,FMenuBuilder & AddPlatformMenuBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1028863"></a>

## FSceneCaptureDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 45 · function

```
TSharedRef<IDetailCustomization> FSceneCaptureDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FSceneCaptureDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает MakeShareable( new FSceneCaptureDetails )
```

<a id="sym-1028864"></a>

## UE::DetailsCustomization::Private::SortAlphabeticallyByLocalizedText

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 57 · function

```
bool UE::DetailsCustomization::Private::SortAlphabeticallyByLocalizedText(const FString & ip1,const FString & ip2)
```

AST · строки 57–66

```
59 Объявляет — FText LocalizedText1;
60 Вызывает FEngineShowFlags::FindShowFlagDisplayName(ip1, LocalizedText1)
62 Объявляет — FText LocalizedText2;
63 Вызывает FEngineShowFlags::FindShowFlagDisplayName(ip2, LocalizedText2)
65 Возвращает LocalizedText1.ToString() < LocalizedText2.ToString()
```

<a id="sym-1028865"></a>

## UE::DetailsCustomization::Private::GetShowFlagState

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 69 · function

```
bool UE::DetailsCustomization::Private::GetShowFlagState(const USceneCaptureComponent * SceneCaptureComponent,FStringView ShowFlagName)
```

AST · строки 69–78

```
71 Если (!IsValid(SceneCaptureComponent))
73   Возвращает false
76 Объявляет — const int32 SettingIndex = SceneCaptureComponent->ShowFlags.FindIndexByName(ShowFlagName.GetData());
77 Возвращает SettingIndex != INDEX_NONE ? SceneCaptureComponent->ShowFlags.GetSingleFlag(SettingIndex) : false
```

<a id="sym-1028866"></a>

## UE::DetailsCustomization::Private::UpdateArchetypeChainShowFlagSettings

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 81 · function

```
void UE::DetailsCustomization::Private::UpdateArchetypeChainShowFlagSettings(USceneCaptureComponent * SceneCaptureComponent,FStringView ShowFlagName,bool bEnabledState)
```

AST · строки 81–112

```
83 Если (!IsValid(SceneCaptureComponent))
85   Завершает вызов без значения
88 Объявляет — FProperty* ShowFlagsSettingsPropertyVariable = FindFieldChecked<FProperty>(USceneCaptureComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USceneCaptureComponent, ShowFlagSettings));
89 Объявляет — FPropertyChangedEvent PropertyChangedEvent(ShowFlagsSettingsPropertyVariable);
93 Объявляет — TArray<UObject*> Instances;
94 Вызывает SceneCaptureComponent->GetArchetypeInstances(Instances)
95 Перебор — for (UObject* Instance : Instances)
97   Если (USceneCaptureComponent* InstanceComponent = Cast<USceneCaptureComponent>(Instance))
99     Объявляет — TArray<FEngineShowFlagsSetting> InstanceShowFlagSettings = InstanceComponent->GetShowFlagSettings();
100     Объявляет — const int32 RemovedElements = InstanceShowFlagSettings.RemoveAll([ShowFlagName, bEnabledState](const FEngineShowFlagsSetting& InSetting) { return ShowFlagName.Equals(InSetting.ShowFlagName) && (bEnabledState == InSetting.Enabled); });
104     Если (RemovedElements > 0)
106       Вызывает InstanceComponent->PreEditChange(ShowFlagsSettingsPropertyVariable)
107       Вызывает InstanceComponent->SetShowFlagSettings(InstanceShowFlagSettings)
108       Вызывает InstanceComponent->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1028867"></a>

## UE::DetailsCustomization::Private::UpdateArchetypeChainShowFlagSettings::__anon57bb2f8c0102

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 101 · function

```
UE::DetailsCustomization::Private::UpdateArchetypeChainShowFlagSettings::__anon57bb2f8c0102(const FEngineShowFlagsSetting& InSetting)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [ShowFlagName, bEnabledState]
102 Возвращает ShowFlagName.Equals(InSetting.ShowFlagName) && (bEnabledState == InSetting.Enabled)
```

<a id="sym-1028868"></a>

## FSceneCaptureDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 118 · function

```
void FSceneCaptureDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 118–356

```
120 Объявляет — IDetailCategoryBuilder& SceneCaptureCategoryBuilder = DetailLayout.EditCategory("SceneCapture");
122 Записывает в ShowFlagSettingsProperty значение DetailLayout.GetProperty("ShowFlagSettings", USceneCaptureComponent::StaticClass())
123 Вызывает check(ShowFlagSettingsProperty->IsValidHandle())
124 Вызывает ShowFlagSettingsProperty->MarkHiddenByCustomization()
128 Объявляет — TArray<TSharedRef<IPropertyHandle>> SceneCaptureCategoryDefaultProperties;
129 Вызывает SceneCaptureCategoryBuilder.GetDefaultProperties(SceneCaptureCategoryDefaultProperties)
130 Перебор — for (TSharedRef<IPropertyHandle> Handle : SceneCaptureCategoryDefaultProperties)
132   Если (Handle->GetProperty() != ShowFlagSettingsProperty->GetProperty())
134     Вызывает SceneCaptureCategoryBuilder.AddProperty(Handle)
139 Объявляет — TArray<FEngineShowFlags::EShowFlag> ShowFlagsToAllowForCaptures;
141 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_Atmosphere)
142 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_DeferredAtmospherePass)
143 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_Cloud)
144 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_BSP)
145 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_Decals)
146 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_Fog)
147 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_Landscape)
148 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_Particles)
149 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_SkeletalMeshes)
150 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_StaticMeshes)
151 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_Translucency)
152 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_Lighting)
153 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_DeferredLighting)
154 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_NaniteMeshes)
155 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_InstancedStaticMeshes)
156 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_InstancedFoliage)
157 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_InstancedGrass)
158 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_Paper2DSprites)
159 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_TextRender)
160 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_AmbientOcclusion)
161 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_DynamicShadows)
162 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_SkyLighting)
163 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_VolumetricFog)
164 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_AmbientCubemap)
165 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_DistanceFieldAO)
166 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_LightFunctions)
167 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_LightShafts)
168 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_PostProcessing)
169 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_ReflectionEnvironment)
170 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_ScreenSpaceReflections)
171 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_TexturedLightProfiles)
172 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_AntiAliasing)
173 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_TemporalAA)
174 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_MotionBlur)
175 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_Bloom)
176 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_LocalExposure)
177 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_EyeAdaptation)
178 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_Game)
179 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_ToneCurve)
180 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_PathTracing)
181 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_Tonemapper)
182 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_PostProcessMaterial)
183 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_AllowPrimitiveAlphaHoldout)
184 Вызывает ShowFlagsToAllowForCaptures.Add(FEngineShowFlags::EShowFlag::SF_LensDistortion)
187 Объявляет — TArray< TArray<FString> > ShowFlagsByGroup;
188 Цикл — for (int32 GroupIndex = 0; GroupIndex < SFG_Max; ++GroupIndex)
190   Вызывает ShowFlagsByGroup.Add(TArray<FString>())
194 Перебор — for (FEngineShowFlags::EShowFlag AllowedFlag : ShowFlagsToAllowForCaptures)
196   Объявляет — FString FlagName;
197   Записывает в FlagName значение FEngineShowFlags::FindNameByIndex(AllowedFlag)
198   Если (!FlagName.IsEmpty())
200     Объявляет — EShowFlagGroup Group = FEngineShowFlags::FindShowFlagGroup(*FlagName);
201     Вызывает ShowFlagsByGroup[Group].Add(FlagName)
206 Перебор — for (TArray<FString>& ShowFlagGroup : ShowFlagsByGroup)
208   Вызывает ShowFlagGroup.Sort(UE::DetailsCustomization::Private::SortAlphabeticallyByLocalizedText)
212 Цикл — for (int32 GroupIndex = 0; GroupIndex < SFG_Max; ++GroupIndex)
215   Если (ShowFlagsByGroup[GroupIndex].Num() >= 1)
217     Объявляет — FText GroupName;
218     Объявляет — FText GroupTooltip;
219     Выбор ветви — switch (GroupIndex)
221       Ветка SFG_Normal
222         Записывает в GroupName значение LOCTEXT("CommonShowFlagHeader", "General Show Flags")
223         Выходит из ближайшего цикла или switch — break;
224       Ветка SFG_Advanced
225         Записывает в GroupName значение LOCTEXT("AdvancedShowFlagsMenu", "Advanced Show Flags")
226         Выходит из ближайшего цикла или switch — break;
227       Ветка SFG_PostProcess
228         Записывает в GroupName значение LOCTEXT("PostProcessShowFlagsMenu", "Post Processing Show Flags")
229         Выходит из ближайшего цикла или switch — break;
230       Ветка SFG_Developer
231         Записывает в GroupName значение LOCTEXT("DeveloperShowFlagsMenu", "Developer Show Flags")
232         Выходит из ближайшего цикла или switch — break;
233       Ветка SFG_Visualize
234         Записывает в GroupName значение LOCTEXT("VisualizeShowFlagsMenu", "Visualize Show Flags")
235         Выходит из ближайшего цикла или switch — break;
236       Ветка SFG_LightTypes
237         Записывает в GroupName значение LOCTEXT("LightTypesShowFlagsMenu", "Light Types Show Flags")
238         Выходит из ближайшего цикла или switch — break;
239       Ветка SFG_LightingComponents
240         Записывает в GroupName значение LOCTEXT("LightingComponentsShowFlagsMenu", "Lighting Components Show Flags")
241         Выходит из ближайшего цикла или switch — break;
242       Ветка SFG_LightingFeatures
243         Записывает в GroupName значение LOCTEXT("LightingFeaturesShowFlagsMenu", "Lighting Features Show Flags")
244         Выходит из ближайшего цикла или switch — break;
245       Ветка SFG_Lumen
246         Записывает в GroupName значение LOCTEXT("LumenFeaturesShowFlagsMenu", "Lumen Show Flags")
247         Выходит из ближайшего цикла или switch — break;
248       Ветка SFG_MegaLights
249         Записывает в GroupName значение LOCTEXT("MegaLightsFeaturesShowFlagsMenu", "MegaLights Show Flags")
250         Выходит из ближайшего цикла или switch — break;
251       Ветка SFG_Nanite
252         Записывает в GroupName значение LOCTEXT("NaniteFeaturesShowFlagsMenu", "Nanite Show Flags")
253         Выходит из ближайшего цикла или switch — break;
254       Ветка SFG_CollisionModes
255         Записывает в GroupName значение LOCTEXT("CollisionModesShowFlagsMenu", "Collision Modes Show Flags")
256         Выходит из ближайшего цикла или switch — break;
257       Ветка SFG_Hidden
258       Ветка SFG_Transient
259         Записывает в GroupName значение LOCTEXT("HiddenShowFlagsMenu", "Hidden Show Flags")
260         Выходит из ближайшего цикла или switch — break;
261       Ветка default
263         Записывает в GroupName значение LOCTEXT("MiscFlagsMenu", "Misc Show Flags")
264         Выходит из ближайшего цикла или switch — break;
267     Объявляет — FName GroupFName = FName(*(GroupName.ToString()));
268     Объявляет — IDetailGroup& Group = SceneCaptureCategoryBuilder.AddGroup(GroupFName, GroupName, true);
271     Перебор — for (FString& FlagName : ShowFlagsByGroup[GroupIndex])
273       Объявляет — bool bFlagHidden = false;
274       Объявляет — FText LocalizedText;
275       Вызывает FEngineShowFlags::FindShowFlagDisplayName(FlagName, LocalizedText)
277       Вызывает Group.AddWidgetRow() .IsEnabled(true) .OverrideResetToDefault(FResetToDefaultOverride::Create(TAttribute<bool>::CreateSP(this, &FSceneCaptureDetails::GetShowFlagResetVisibility, FlagName), FSimpleDelegate::CreateSP(this, &FSceneCaptureDetails::OnResetShowFlag, FlagName))) .NameContent() [ SNew(STextBlock) .Text(LocalizedText) ] .ValueContent() [ SNew(SCheckBox) .OnCheckStateChanged(this, &FSceneCaptureDetails::OnShowFlagCheckStateChanged, FlagName) .IsChecked(this, &FSceneCaptureDetails::OnGetDisplayCheckState, FlagName) ] .FilterString(LocalizedText)
296 Если (IRenderCaptureProvider::IsAvailable())
298   Объявляет — IDetailCategoryBuilder& DebugCategoryBuilder = DetailLayout.EditCategory("Debug");
299   Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
300   Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
302   Объявляет — const FText RenderCaptureText = LOCTEXT("RenderCaptureText", "Render Capture");
303   Объявляет — const FText RenderCaptureTooltip = LOCTEXT("RenderCaptureTooltip", "Triggers a render capture and opens it in the enabled render capture software (e.g. Render Doc, if RenderDocPlugin is enabled)");
304   Операция — DebugCategoryBuilder.AddCustomRow(RenderCaptureText).WholeRowContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ToolTipText(RenderCaptureTooltip) .IsEnabled_Lambda([Objects]() -> bool { for (TWeakObjectPtr<UObject> Object : Objects) { if (Object.IsValid() && (Object->IsA<USceneCaptureComponent2D>() || Object->IsA<USceneCaptureComponentCube>())) { return true; } } return false; }) .OnClicked_Lambda([Objects]() -> FReply { for (TWeakObjectPtr<UObject> Object : Objects) { if (USceneCaptureComponent* SceneCaptureComponent = Cast<USceneCaptureComponent>(Object.Get())) { RenderCaptureInterface::FScopedCapture RenderCapture(/*bEnable = */true, *FString::Format(TEXT("Scene Capture : {0}"), { SceneCaptureComponent->GetOwner()->GetActorLabel() })); if (USceneCaptureComponent2D* SceneCaptureComponent2D = Cast<USceneCaptureComponent2D>(SceneCaptureComponent)) { SceneCaptureComponent2D->CaptureScene(); } else if (USceneCaptureComponentCube* SceneCaptureComponentCube = Cast<USceneCaptureComponentCube>(SceneCaptureComponent)) { SceneCaptureComponentCube->CaptureScene(); } } } return FReply::Handled(); }) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(RenderCaptureText) ] ] ]
```

<a id="sym-1028869"></a>

## FSceneCaptureDetails::CustomizeDetails::__anon57bb2f8c0202

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 316 · function

```
bool FSceneCaptureDetails::CustomizeDetails::__anon57bb2f8c0202()
```

Лямбда AST · строки 316–327

```
315 Захват лямбды — [Objects]
317 Перебор — for (TWeakObjectPtr<UObject> Object : Objects)
319   Если (Object.IsValid() && (Object->IsA<USceneCaptureComponent2D>() || Object->IsA<USceneCaptureComponentCube>()))
322     Возвращает true
326 Возвращает false
```

<a id="sym-1028870"></a>

## FSceneCaptureDetails::CustomizeDetails::__anon57bb2f8c0302

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 329 · function

```
FReply FSceneCaptureDetails::CustomizeDetails::__anon57bb2f8c0302()
```

Лямбда AST · строки 329–347

```
328 Захват лямбды — [Objects]
330 Перебор — for (TWeakObjectPtr<UObject> Object : Objects)
332   Если (USceneCaptureComponent* SceneCaptureComponent = Cast<USceneCaptureComponent>(Object.Get()))
334     Объявляет — RenderCaptureInterface::FScopedCapture RenderCapture(/*bEnable = */true, *FString::Format(TEXT("Scene Capture : {0}"), { SceneCaptureComponent->GetOwner()->GetActorLabel() }));
335     Если (USceneCaptureComponent2D* SceneCaptureComponent2D = Cast<USceneCaptureComponent2D>(SceneCaptureComponent))
337       Вызывает SceneCaptureComponent2D->CaptureScene()
339     Иначе
339       Если (USceneCaptureComponentCube* SceneCaptureComponentCube = Cast<USceneCaptureComponentCube>(SceneCaptureComponent))
341         Вызывает SceneCaptureComponentCube->CaptureScene()
346 Возвращает FReply::Handled()
```

<a id="sym-1028871"></a>

## FSceneCaptureDetails::OnGetDisplayCheckState

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 358 · function

```
ECheckBoxState FSceneCaptureDetails::OnGetDisplayCheckState(FString ShowFlagName) const
```

AST · строки 358–412

```
360 Объявляет — TArray<const void*> RawData;
361 Вызывает ShowFlagSettingsProperty->AccessRawData(RawData)
363 Объявляет — TArray<UObject*> OuterObjects;
364 Вызывает ShowFlagSettingsProperty->GetOuterObjects(OuterObjects)
366 Объявляет — ECheckBoxState ReturnState = ECheckBoxState::Unchecked;
367 Объявляет — bool bReturnStateSet = false;
368 Цикл — for (int32 ObjectIdx = 0; ObjectIdx < RawData.Num(); ++ObjectIdx)
370   Объявляет — const void* Data = RawData[ObjectIdx];
373   Если (!Data)
375     Возвращает ECheckBoxState::Unchecked
378   Объявляет — const TArray<FEngineShowFlagsSetting>& ShowFlagSettings = *reinterpret_cast<const TArray<FEngineShowFlagsSetting>*>(Data);
379   Объявляет — const FEngineShowFlagsSetting* Setting = ShowFlagSettings.FindByPredicate([&ShowFlagName](const FEngineShowFlagsSetting& S) { return S.ShowFlagName == ShowFlagName; });
380   Объявляет — ECheckBoxState ThisObjectState = ECheckBoxState::Unchecked;
381   Если (Setting)
383     Записывает в ThisObjectState значение Setting->Enabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
385   Иначе
387     Объявляет — const UObject* SceneComp = OuterObjects[ObjectIdx];
388     Объявляет — const USceneCaptureComponent* SceneCompArchetype = SceneComp ? Cast<USceneCaptureComponent>(SceneComp->GetArchetype()) : nullptr;
389     Объявляет — const int32 SettingIndex = SceneCompArchetype ? SceneCompArchetype->ShowFlags.FindIndexByName(*ShowFlagName) : INDEX_NONE;
390     Если (SettingIndex != INDEX_NONE)
392       Записывает в ThisObjectState значение SceneCompArchetype->ShowFlags.GetSingleFlag(SettingIndex) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
396   Если (bReturnStateSet)
398     Если (ThisObjectState != ReturnState)
400       Записывает в ReturnState значение ECheckBoxState::Undetermined
401       Выходит из ближайшего цикла или switch — break;
404   Иначе
406     Записывает в ReturnState значение ThisObjectState
407     Записывает в bReturnStateSet значение true
411 Возвращает ReturnState
```

<a id="sym-1028872"></a>

## FSceneCaptureDetails::OnGetDisplayCheckState::__anon57bb2f8c0402

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 379 · function

```
FSceneCaptureDetails::OnGetDisplayCheckState::__anon57bb2f8c0402(const FEngineShowFlagsSetting& S)
```

Лямбда AST · строки 379–379

```
379 Захват лямбды — [&ShowFlagName]
379 Возвращает S.ShowFlagName == ShowFlagName
```

<a id="sym-1028873"></a>

## FSceneCaptureDetails::OnShowFlagCheckStateChanged

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 414 · function

```
void FSceneCaptureDetails::OnShowFlagCheckStateChanged(ECheckBoxState InNewRadioState,FString FlagName)
```

AST · строки 414–470

```
416 Если (InNewRadioState == ECheckBoxState::Undetermined)
418   Завершает вызов без значения
421 Объявляет — FScopedTransaction Transaction(LOCTEXT("ShowFlagCheckStateChanged", "Show Flag Check State Changed"));
423 Вызывает ShowFlagSettingsProperty->NotifyPreChange()
425 Объявляет — TArray<void*> RawData;
426 Вызывает ShowFlagSettingsProperty->AccessRawData(RawData)
428 Объявляет — TArray<UObject*> OuterObjects;
429 Вызывает ShowFlagSettingsProperty->GetOuterObjects(OuterObjects)
431 Объявляет — const bool bNewEnabledState = (InNewRadioState == ECheckBoxState::Checked) ? true : false;
432 Цикл — for (int32 ObjectIdx = 0; ObjectIdx < RawData.Num(); ++ObjectIdx)
434   Объявляет — void* Data = RawData[ObjectIdx];
435   Вызывает check(Data)
437   Объявляет — USceneCaptureComponent* SceneComp = Cast<USceneCaptureComponent>(OuterObjects[ObjectIdx]);
438   Объявляет — const USceneCaptureComponent* SceneCompArchetype = SceneComp ? Cast<USceneCaptureComponent>(SceneComp->GetArchetype()) : nullptr;
439   Объявляет — const bool bDefaultValue = UE::DetailsCustomization::Private::GetShowFlagState(SceneCompArchetype, FlagName);
441   Объявляет — TArray<FEngineShowFlagsSetting>& ShowFlagSettings = *reinterpret_cast<TArray<FEngineShowFlagsSetting>*>(Data);
442   Если (bNewEnabledState == bDefaultValue)
445     Вызывает ShowFlagSettings.RemoveAll([&FlagName](const FEngineShowFlagsSetting& Setting) { return Setting.ShowFlagName == FlagName; })
447   Иначе
449     Объявляет — FEngineShowFlagsSetting* Setting = ShowFlagSettings.FindByPredicate([&FlagName](const FEngineShowFlagsSetting& S) { return S.ShowFlagName == FlagName; });
450     Если (Setting)
453       Записывает в Setting->Enabled значение bNewEnabledState
455     Иначе
458       Объявляет — FEngineShowFlagsSetting NewFlagSetting;
459       Записывает в NewFlagSetting.ShowFlagName значение FlagName
460       Записывает в NewFlagSetting.Enabled значение bNewEnabledState
461       Вызывает ShowFlagSettings.Add(NewFlagSetting)
465   Вызывает UE::DetailsCustomization::Private::UpdateArchetypeChainShowFlagSettings(SceneComp, FlagName, bNewEnabledState)
468 Вызывает ShowFlagSettingsProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
469 Вызывает ShowFlagSettingsProperty->NotifyFinishedChangingProperties()
```

<a id="sym-1028874"></a>

## FSceneCaptureDetails::OnShowFlagCheckStateChanged::__anon57bb2f8c0502

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 445 · function

```
FSceneCaptureDetails::OnShowFlagCheckStateChanged::__anon57bb2f8c0502(const FEngineShowFlagsSetting& Setting)
```

Лямбда AST · строки 445–445

```
445 Захват лямбды — [&FlagName]
445 Возвращает Setting.ShowFlagName == FlagName
```

<a id="sym-1028875"></a>

## FSceneCaptureDetails::OnShowFlagCheckStateChanged::__anon57bb2f8c0602

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 449 · function

```
FSceneCaptureDetails::OnShowFlagCheckStateChanged::__anon57bb2f8c0602(const FEngineShowFlagsSetting& S)
```

Лямбда AST · строки 449–449

```
449 Захват лямбды — [&FlagName]
449 Возвращает S.ShowFlagName == FlagName
```

<a id="sym-1028876"></a>

## FSceneCaptureDetails::GetShowFlagResetVisibility

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 472 · function

```
bool FSceneCaptureDetails::GetShowFlagResetVisibility(FString ShowFlagName) const
```

AST · строки 472–489

```
474 Объявляет — TArray<UObject*> OuterObjects;
475 Вызывает ShowFlagSettingsProperty->GetOuterObjects(OuterObjects)
477 Перебор — for (UObject* OuterObject : OuterObjects)
479   Если (const USceneCaptureComponent* SceneCaptureComponent = Cast<USceneCaptureComponent>(OuterObject))
481     Если (const USceneCaptureComponent* SceneCompArchetype = Cast<USceneCaptureComponent>(SceneCaptureComponent->GetArchetype()))
483       Возвращает UE::DetailsCustomization::Private::GetShowFlagState(SceneCaptureComponent, ShowFlagName) != UE::DetailsCustomization::Private::GetShowFlagState(SceneCompArchetype, ShowFlagName)
488 Возвращает false
```

<a id="sym-1028877"></a>

## FSceneCaptureDetails::OnResetShowFlag

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 491 · function

```
void FSceneCaptureDetails::OnResetShowFlag(FString ShowFlagName)
```

AST · строки 491–529

```
493 Объявляет — FScopedTransaction Transaction(LOCTEXT("OnResetShowFlag", "On Reset Show Flag"));
495 Объявляет — FProperty* ShowFlagsSettingsPropertyVariable = FindFieldChecked<FProperty>(USceneCaptureComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USceneCaptureComponent, ShowFlagSettings));
496 Объявляет — FPropertyChangedEvent PropertyChangedEvent(ShowFlagsSettingsPropertyVariable);
498 Вызывает ShowFlagSettingsProperty->NotifyPreChange()
500 Объявляет — TArray<void*> RawData;
501 Вызывает ShowFlagSettingsProperty->AccessRawData(RawData)
503 Объявляет — TArray<UObject*> OuterObjects;
504 Вызывает ShowFlagSettingsProperty->GetOuterObjects(OuterObjects)
506 Цикл — for (int32 ObjectIdx = 0; ObjectIdx < RawData.Num(); ++ObjectIdx)
508   Объявляет — void* Data = RawData[ObjectIdx];
509   Вызывает check(Data)
511   Если (USceneCaptureComponent* SceneCaptureComponent = Cast<USceneCaptureComponent>(OuterObjects[ObjectIdx]))
514     Объявляет — TArray<FEngineShowFlagsSetting>& ShowFlagSettings = *reinterpret_cast<TArray<FEngineShowFlagsSetting>*>(Data);
515     Вызывает ShowFlagSettings.RemoveAll([&ShowFlagName](const FEngineShowFlagsSetting& InSetting) { return InSetting.ShowFlagName.Equals(ShowFlagName); })
520     Объявляет — const USceneCaptureComponent* SceneCompArchetype = Cast<USceneCaptureComponent>(SceneCaptureComponent->GetArchetype());
521     Объявляет — const bool bDefaultValue = UE::DetailsCustomization::Private::GetShowFlagState(SceneCompArchetype, ShowFlagName);
523     Вызывает UE::DetailsCustomization::Private::UpdateArchetypeChainShowFlagSettings(SceneCaptureComponent, ShowFlagName, bDefaultValue)
527 Вызывает ShowFlagSettingsProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
528 Вызывает ShowFlagSettingsProperty->NotifyFinishedChangingProperties()
```

<a id="sym-1028878"></a>

## FSceneCaptureDetails::OnResetShowFlag::__anon57bb2f8c0702

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.cpp, строка 516 · function

```
FSceneCaptureDetails::OnResetShowFlag::__anon57bb2f8c0702(const FEngineShowFlagsSetting& InSetting)
```

Лямбда AST · строки 516–518

```
515 Захват лямбды — [&ShowFlagName]
517 Возвращает InSetting.ShowFlagName.Equals(ShowFlagName)
```

<a id="sym-1028879"></a>

## FSceneCaptureDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FSceneCaptureDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028863)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028880"></a>

## FSceneCaptureDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.h, строка 22 · prototype

```
void FSceneCaptureDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028868)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028881"></a>

## FSceneCaptureDetails::OnGetDisplayCheckState

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.h, строка 34 · prototype

```
ECheckBoxState FSceneCaptureDetails::OnGetDisplayCheckState(FString ShowFlagName) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028871)

Комментарий исходника

```
Gets the display state to send to a display filter check box

@param The type of checkbox.
@return The desired checkbox state.
```

<a id="sym-1028882"></a>

## FSceneCaptureDetails::OnShowFlagCheckStateChanged

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.h, строка 37 · prototype

```
void FSceneCaptureDetails::OnShowFlagCheckStateChanged(ECheckBoxState InNewRadioState,FString FlagName)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028873)

Комментарий исходника

```
Show flag settings changed, so update the scene capture
```

<a id="sym-1028883"></a>

## FSceneCaptureDetails::GetShowFlagResetVisibility

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.h, строка 40 · prototype

```
bool FSceneCaptureDetails::GetShowFlagResetVisibility(FString ShowFlagName) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028876)

Комментарий исходника

```
Gets the visibility of the reset to default property detail.
```

<a id="sym-1028884"></a>

## FSceneCaptureDetails::OnResetShowFlag

Source/Editor/DetailCustomizations/Private/SceneCaptureDetails.h, строка 43 · prototype

```
void FSceneCaptureDetails::OnResetShowFlag(FString ShowFlagName)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028877)

Комментарий исходника

```
Reset the specified show flag to its (archetype) default.
```

<a id="sym-1028885"></a>

## GetInheritedMobility

Source/Editor/DetailCustomizations/Private/SceneComponentDetails.cpp, строка 53 · function

```
EComponentMobility::Type GetInheritedMobility(USceneComponent const * const SceneComponent)
```

AST · строки 53–111

```
56 Объявляет — EComponentMobility::Type InheritedMobility = EComponentMobility::Static;
58 Объявляет — USCS_Node* ComponentNode = ComponentUtils::FindCorrespondingSCSNode(SceneComponent);
60 Если (ComponentNode == NULL)
62   Возвращает EComponentMobility::Static
65 Объявляет — USimpleConstructionScript const* const SceneSCS = ComponentNode->GetSCS();
66 Вызывает check(SceneSCS != NULL)
68 Тело цикла — do
70   Объявляет — bool const bIsParentInherited = !ComponentNode->ParentComponentOwnerClassName.IsNone();
72   Если (bIsParentInherited)
74     Объявляет — USCS_Node const* ParentNode = NULL;
76     Объявляет — UClass* ParentClass = SceneSCS->GetOwnerClass();
79     Цикл с условием — while((ParentClass != NULL) && (ParentClass->GetFName() != ComponentNode->ParentComponentOwnerClassName))
81       Записывает в ParentClass значение ParentClass->GetSuperClass()
84     Если (UBlueprintGeneratedClass* BlueprintClass = Cast<UBlueprintGeneratedClass>(ParentClass))
86       Перебор — for (USCS_Node const* Node : BlueprintClass->SimpleConstructionScript->GetAllNodes())
88         Вызывает check(Node)
89         Если (Node->GetVariableName() == ComponentNode->ParentComponentOrVariableName)
91           Записывает в ParentNode значение Node
92           Выходит из ближайшего цикла или switch — break;
97     Если (ParentNode != NULL)
99       Если (USceneComponent const* const ParentComponent = Cast<USceneComponent>(ParentNode->ComponentTemplate))
101         Записывает в InheritedMobility значение ParentComponent->Mobility
102         Выходит из ближайшего цикла или switch — break;
106   Записывает в ComponentNode значение SceneSCS->FindParentNode(ComponentNode)
68 Условие продолжения — (ComponentNode != NULL)
110 Возвращает InheritedMobility
```

<a id="sym-1028886"></a>

## IsMobilitySettingProhibited

Source/Editor/DetailCustomizations/Private/SceneComponentDetails.cpp, строка 122 · function

```
bool IsMobilitySettingProhibited(EComponentMobility::Type const MobilityValue,USceneComponent const * const SceneComponent,FText & ProhibitedReasonOut)
```

AST · строки 122–158

```
124 Объявляет — bool bIsProhibited = false;
126 Выбор ветви — switch (MobilityValue)
128   Ветка EComponentMobility::Movable
131     Записывает в bIsProhibited значение false
132     Выходит из ближайшего цикла или switch — break;
135   Ветка EComponentMobility::Stationary
137     Если (GetInheritedMobility(SceneComponent) == EComponentMobility::Movable)
139       Записывает в ProhibitedReasonOut значение LOCTEXT("ParentMoreMobileRestriction", "Selected objects cannot be less mobile than their inherited parents.")
141       Записывает в bIsProhibited значение true
143     Выходит из ближайшего цикла или switch — break;
146   Ветка EComponentMobility::Static
148     Если (GetInheritedMobility(SceneComponent) != EComponentMobility::Static)
150       Записывает в ProhibitedReasonOut значение LOCTEXT("ParentMoreMobileRestriction", "Selected objects cannot be less mobile than their inherited parents.")
152       Записывает в bIsProhibited значение true
155 Операция — ;
157 Возвращает bIsProhibited
```

<a id="sym-1028887"></a>

## FSceneComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SceneComponentDetails.cpp, строка 160 · function

```
TSharedRef<IDetailCustomization> FSceneComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FSceneComponentDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает MakeShareable( new FSceneComponentDetails )
```

<a id="sym-1028888"></a>

## FSceneComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SceneComponentDetails.cpp, строка 165 · function

```
void FSceneComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 165–256

```
167 Вызывает MakeTransformDetails( DetailBuilder )
170 Объявляет — IDetailCategoryBuilder& TransformCategory = DetailBuilder.EditCategory( "TransformCommon", LOCTEXT("TransformCommonCategory", "Transform"), ECategoryPriority::Transform );
171 Объявляет — TSharedRef<IPropertyHandle> MobilityHandle = DetailBuilder.GetProperty("Mobility");
173 Если (MobilityHandle->IsValidHandle())
175   Объявляет — uint8 RestrictedMobilityBits = 0u;
176   Объявляет — bool bAnySelectedIsLight = false;
178   Объявляет — TArray< TWeakObjectPtr<UObject> > SelectedSceneComponents;
181   Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedSceneComponents)
183   Цикл — for (TArray<TWeakObjectPtr<UObject>>::TConstIterator ObjectIt(SelectedSceneComponents); ObjectIt; ++ObjectIt)
185     Если (!ObjectIt->IsValid())
187       Переходит к следующей итерации — continue;
190     Объявляет — USceneComponent const* SceneComponent = Cast<USceneComponent>((*ObjectIt).Get());
191     Если (SceneComponent == NULL)
193       Переходит к следующей итерации — continue;
196     Если (SceneComponent->IsA(ULightComponentBase::StaticClass()))
198       Записывает в bAnySelectedIsLight значение true
202     Если (!(RestrictedMobilityBits & FMobilityCustomization::StaticMobilityBitMask))
204       Объявляет — FText RestrictReason;
205       Если (IsMobilitySettingProhibited(EComponentMobility::Static, SceneComponent, RestrictReason))
207         Объявляет — TSharedPtr<FPropertyRestriction> StaticRestriction = MakeShareable(new FPropertyRestriction(MoveTemp(RestrictReason)));
208         Объявляет — const UEnum* const ComponentMobilityEnum = StaticEnum<EComponentMobility::Type>();
209         Вызывает StaticRestriction->AddDisabledValue(ComponentMobilityEnum->GetNameStringByValue((uint8)EComponentMobility::Static))
210         Вызывает MobilityHandle->AddRestriction(StaticRestriction.ToSharedRef())
212         Обновляет RestrictedMobilityBits операцией |= с FMobilityCustomization::StaticMobilityBitMask
217     Если (!(RestrictedMobilityBits & FMobilityCustomization::StationaryMobilityBitMask))
219       Объявляет — FText RestrictReason;
220       Если (IsMobilitySettingProhibited(EComponentMobility::Stationary, SceneComponent, RestrictReason))
222         Объявляет — TSharedPtr<FPropertyRestriction> StationaryRestriction = MakeShareable(new FPropertyRestriction(MoveTemp(RestrictReason)));
223         Объявляет — const UEnum* const ComponentMobilityEnum = StaticEnum<EComponentMobility::Type>();
224         Вызывает StationaryRestriction->AddDisabledValue(ComponentMobilityEnum->GetNameStringByValue((uint8)EComponentMobility::Stationary))
225         Вызывает MobilityHandle->AddRestriction(StationaryRestriction.ToSharedRef())
227         Обновляет RestrictedMobilityBits операцией |= с FMobilityCustomization::StationaryMobilityBitMask
232     Если ((RestrictedMobilityBits & FMobilityCustomization::StaticMobilityBitMask) && (RestrictedMobilityBits & FMobilityCustomization::StationaryMobilityBitMask))
234       Выходит из ближайшего цикла или switch — break;
238   Вызывает TransformCategory.AddCustomBuilder(MakeShared<FMobilityCustomization>(MobilityHandle, RestrictedMobilityBits, bAnySelectedIsLight))
245 Если (DetailBuilder.GetBaseClass()->IsChildOf<AActor>())
247   Если (TSharedPtr<IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr())
249     Если (!DetailsView->HasClassDefaultObject())
251       Объявляет — TSharedPtr<IPropertyHandle> ComponentHiddenInGameProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USceneComponent, bHiddenInGame));
252       Вызывает ComponentHiddenInGameProperty->MarkHiddenByCustomization()
```

<a id="sym-1028889"></a>

## FSceneComponentDetails::MakeTransformDetails

Source/Editor/DetailCustomizations/Private/SceneComponentDetails.cpp, строка 258 · function

```
void FSceneComponentDetails::MakeTransformDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 258–374

```
260 Объявляет — int SelectedActorsNum = 0;
261 Объявляет — const FSelectedActorInfo* SelectedActorInfoPtr = nullptr;
263 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
264 Если (DetailsView)
266   Записывает в SelectedActorsNum значение DetailsView->GetSelectedActors().Num()
267   Записывает в SelectedActorInfoPtr значение &DetailsView->GetSelectedActorInfo()
271 Вызывает DetailBuilder.HideProperty(DetailBuilder.GetProperty(USceneComponent::GetAbsoluteLocationPropertyName()))
272 Вызывает DetailBuilder.HideProperty(DetailBuilder.GetProperty(USceneComponent::GetAbsoluteRotationPropertyName()))
273 Вызывает DetailBuilder.HideProperty(DetailBuilder.GetProperty(USceneComponent::GetAbsoluteScalePropertyName()))
274 Вызывает DetailBuilder.HideProperty(DetailBuilder.GetProperty(USceneComponent::GetRelativeLocationPropertyName()))
275 Вызывает DetailBuilder.HideProperty(DetailBuilder.GetProperty(USceneComponent::GetRelativeRotationPropertyName()))
276 Вызывает DetailBuilder.HideProperty(DetailBuilder.GetProperty(USceneComponent::GetRelativeScale3DPropertyName()))
279 Объявляет — bool bIsEditingBlueprintDefaults = false;
280 Объявляет — const TArray<TWeakObjectPtr<UObject> >& SelectedObjects = DetailBuilder.GetSelectedObjects();
281 Цикл — for(int32 ObjectIndex = 0; ObjectIndex < SelectedObjects.Num(); ++ObjectIndex)
283   Объявляет — UObject* SelectedObject = SelectedObjects[ObjectIndex].Get();
284   Если (SelectedObject && SelectedObject->HasAnyFlags(RF_ClassDefaultObject))
286     Записывает в bIsEditingBlueprintDefaults значение !!UBlueprint::GetBlueprintFromClass(SelectedObject->GetClass())
287     Если (!bIsEditingBlueprintDefaults)
289       Выходит из ближайшего цикла или switch — break;
295 Если (SelectedActorsNum == 0 || bIsEditingBlueprintDefaults)
297   Объявляет — TArray< TWeakObjectPtr<UObject> > SceneComponentObjects;
298   Вызывает DetailBuilder.GetObjectsBeingCustomized( SceneComponentObjects )
301   Объявляет — bool bShouldShowTransform = true;
302   Если (DetailsView)
304     Записывает в bShouldShowTransform значение !DetailsView->HasClassDefaultObject() || bIsEditingBlueprintDefaults
307   Цикл — for (int32 ComponentIndex = 0; bShouldShowTransform && ComponentIndex < SceneComponentObjects.Num(); ++ComponentIndex)
309     Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(SceneComponentObjects[ComponentIndex].Get());
310     Если (SceneComponent == nullptr)
312       Переходит к следующей итерации — continue;
315     Если (SceneComponent->GetAttachParent() == NULL && SceneComponent->GetOuter()->HasAnyFlags(RF_ClassDefaultObject))
317       Записывает в bShouldShowTransform значение false
319     Иначе
319       Если (const USimpleConstructionScript* SCS = ComponentUtils::GetSimpleConstructionScript(SceneComponent))
321         Объявляет — const TArray<USCS_Node*>& RootNodes = SCS->GetRootNodes();
322         Цикл — for(int32 RootNodeIndex = 0; bShouldShowTransform && RootNodeIndex < RootNodes.Num(); ++RootNodeIndex)
324           Объявляет — USCS_Node* RootNode = RootNodes[RootNodeIndex];
325           Вызывает check(RootNode)
327           Если (RootNode->ComponentTemplate == SceneComponent && RootNode->ParentComponentOrVariableName == NAME_None)
329             Записывает в bShouldShowTransform значение false
334     Если (bShouldShowTransform && SceneComponent->HasAnyFlags(RF_InheritableComponentTemplate))
336       Объявляет — UClass* OwnerClass = Cast<UClass>(SceneComponent->GetOuter());
337       Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(OwnerClass))
339         Если (UInheritableComponentHandler* InheritableComponentHandler = Blueprint->GetInheritableComponentHandler(false))
341           Объявляет — FComponentKey ComponentKey = InheritableComponentHandler->FindKey(SceneComponent);
342           Если (ComponentKey.IsValid())
344             Если (USCS_Node* SCSNode = ComponentKey.FindSCSNode())
346               Объявляет — const bool bProperRootNodeFound = SCSNode->IsRootNode() && (SCSNode->ParentComponentOrVariableName == NAME_None);
347               Если (bProperRootNodeFound)
349                 Записывает в bShouldShowTransform значение false
358   Объявляет — static const FSelectedActorInfo EmptyActorInfo;
360   Объявляет — const FSelectedActorInfo& SelectedActorInfo = SelectedActorInfoPtr ? *SelectedActorInfoPtr : EmptyActorInfo;
361   Объявляет — TSharedRef<FComponentTransformDetails> TransformDetails = MakeShareable( new FComponentTransformDetails( bIsEditingBlueprintDefaults ? SceneComponentObjects : DetailBuilder.GetSelectedObjects(), SelectedActorInfo, DetailBuilder ) );
363   Если (!bShouldShowTransform)
365     Вызывает TransformDetails->HideTransformField(ETransformField::Location)
366     Вызывает TransformDetails->HideTransformField(ETransformField::Rotation)
369   Объявляет — IDetailCategoryBuilder& TransformCategory = DetailBuilder.EditCategory( "TransformCommon", LOCTEXT("TransformCommonCategory", "Transform"), ECategoryPriority::Transform );
371   Вызывает TransformCategory.AddCustomBuilder( TransformDetails )
```

<a id="sym-1028890"></a>

## FSceneComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SceneComponentDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FSceneComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028887)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028891"></a>

## FSceneComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SceneComponentDetails.h, строка 17 · prototype

```
void FSceneComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028888)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028892"></a>

## FSceneComponentDetails::MakeTransformDetails

Source/Editor/DetailCustomizations/Private/SceneComponentDetails.h, строка 20 · prototype

```
void FSceneComponentDetails::MakeTransformDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028889)

<a id="sym-1028893"></a>

## FSkeletalControlNodeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkeletalControlNodeDetails.cpp, строка 49 · function

```
TSharedRef<IDetailCustomization> FSkeletalControlNodeDetails::MakeInstance()
```

AST · строки 49–52

```
51 Возвращает MakeShareable(new FSkeletalControlNodeDetails())
```

<a id="sym-1028894"></a>

## FSkeletalControlNodeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkeletalControlNodeDetails.cpp, строка 54 · function

```
void FSkeletalControlNodeDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 54–162

```
56 Записывает в DetailCategory значение &DetailBuilder.EditCategory("PinOptions")
57 Объявляет — TSharedRef<IPropertyHandle> AvailablePins = DetailBuilder.GetProperty("ShowPinForProperties");
58 Записывает в ArrayProperty значение AvailablePins->AsArray()
60 Объявляет — bool bShowAvailablePins = true;
61 Объявляет — bool bHideInputPins = false;
63 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailBuilder.GetSelectedObjects();
64 Если (SelectedObjects.Num() == 1)
66   Объявляет — UObject* CurObj = SelectedObjects[0].Get();
67   Записывает в HideUnconnectedPinsNode значение ((CurObj && (CurObj->IsA<UK2Node_BreakStruct>() || CurObj->IsA<UK2Node_MakeStruct>() || CurObj->IsA<UK2Node_GetClassDefaults>())) ? static_cast<UK2Node*>(CurObj) : nullptr)
68   Записывает в bHideInputPins значение (CurObj && CurObj->IsA<UK2Node_MakeStruct>())
70 Иначе
72   Объявляет — UStruct* CommonStruct = nullptr;
73   Перебор — for (const TWeakObjectPtr<UObject>& CurrentObject : SelectedObjects)
75     Объявляет — UObject* CurObj = CurrentObject.Get();
76     Если (UK2Node_StructOperation* StructOpNode = Cast<UK2Node_StructOperation>(CurObj))
78       Если (CommonStruct && CommonStruct != StructOpNode->StructType)
80         Записывает в bShowAvailablePins значение false
81         Выходит из ближайшего цикла или switch — break;
83       Записывает в CommonStruct значение StructOpNode->StructType
85     Иначе
85       Если (UK2Node_GetClassDefaults* CDONode = Cast<UK2Node_GetClassDefaults>(CurObj))
87         Если (CommonStruct && CommonStruct != CDONode->GetInputClass())
89           Записывает в bShowAvailablePins значение false
90           Выходит из ближайшего цикла или switch — break;
92         Записывает в CommonStruct значение CDONode->GetInputClass()
97 Если (bShowAvailablePins)
99   Объявляет — TSet<FName> UniqueCategoryNames;
101   Объявляет — int32 NumElements = 0;
103   Объявляет — uint32 UnNumElements = 0;
104   Если (ArrayProperty.IsValid() && (FPropertyAccess::Success == ArrayProperty->GetNumElements(UnNumElements)))
106     Записывает в NumElements значение static_cast<int32>(UnNumElements)
109   Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
111     Объявляет — TSharedRef<IPropertyHandle> StructPropHandle = ArrayProperty->GetElement(Index);
112     Объявляет — TSharedPtr<IPropertyHandle> CategoryPropHandle = StructPropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, CategoryName));
113     Вызывает check(CategoryPropHandle.IsValid())
114     Объявляет — FName CategoryNameValue;
115     Объявляет — const FPropertyAccess::Result Result = CategoryPropHandle->GetValue(CategoryNameValue);
116     Если (ensure(FPropertyAccess::Success == Result))
118       Вызывает UniqueCategoryNames.Add(CategoryNameValue)
124   Объявляет — const bool bGenerateHeader = true;
125   Объявляет — const bool bDisplayResetToDefault = false;
126   Объявляет — const bool bDisplayElementNum = false;
127   Объявляет — const bool bForAdvanced = false;
128   Перебор — for (const FName& CategoryName : UniqueCategoryNames)
133     Объявляет — TSharedRef<FDetailArrayBuilder> AvailablePinsBuilder = MakeShareable(new FDetailArrayBuilder(AvailablePins, bGenerateHeader, bDisplayResetToDefault, bDisplayElementNum));
134     Вызывает AvailablePinsBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FSkeletalControlNodeDetails::OnGenerateElementForPropertyPin, CategoryName))
135     Вызывает AvailablePinsBuilder->SetDisplayName((CategoryName == NAME_None) ? LOCTEXT("DefaultCategory", "Default Category") : FText::FromName(CategoryName))
136     Вызывает DetailCategory->AddCustomBuilder(AvailablePinsBuilder, bForAdvanced)
140   Если (HideUnconnectedPinsNode.IsValid())
142     Объявляет — FDetailWidgetRow& GroupActionsRow = DetailCategory->AddCustomRow(LOCTEXT("GroupActionsSearchText", "Split Sort")) .ValueContent() .HAlign(HAlign_Left) .MaxDesiredWidth(250.f) [ SNew(SButton) .OnClicked(this, &FSkeletalControlNodeDetails::HideAllUnconnectedPins, bHideInputPins) .ToolTipText(LOCTEXT("HideAllUnconnectedPinsTooltip", "All unconnected pins get hidden (removed from the graph node)")) [ SNew(STextBlock) .Text(LOCTEXT("HideAllUnconnectedPins", "Hide Unconnected Pins")) .Font(DetailBuilder.GetDetailFont()) ] ];
158 Иначе
160   Вызывает DetailBuilder.HideProperty(AvailablePins)
```

<a id="sym-1028895"></a>

## FSkeletalControlNodeDetails::GetShowPinValueForProperty

Source/Editor/DetailCustomizations/Private/SkeletalControlNodeDetails.cpp, строка 164 · function

```
ECheckBoxState FSkeletalControlNodeDetails::GetShowPinValueForProperty(TSharedRef<IPropertyHandle> InElementProperty) const
```

AST · строки 164–178

```
166 Объявляет — FString Value;
167 Вызывает InElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bShowPin))->GetValueAsFormattedString(Value)
169 Если (Value == TEXT("true"))
171   Возвращает ECheckBoxState::Checked
173 Иначе
173   Если (Value == TEXT("false"))
175     Возвращает ECheckBoxState::Unchecked
177 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1028896"></a>

## FSkeletalControlNodeDetails::OnShowPinChanged

Source/Editor/DetailCustomizations/Private/SkeletalControlNodeDetails.cpp, строка 180 · function

```
void FSkeletalControlNodeDetails::OnShowPinChanged(ECheckBoxState InNewState,TSharedRef<IPropertyHandle> InElementProperty)
```

AST · строки 180–183

```
182 Вызывает InElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bShowPin))->SetValueFromFormattedString(InNewState == ECheckBoxState::Checked ? TEXT("true") : TEXT("false"))
```

<a id="sym-1028897"></a>

## FSkeletalControlNodeDetails::OnGenerateElementForPropertyPin

Source/Editor/DetailCustomizations/Private/SkeletalControlNodeDetails.cpp, строка 185 · function

```
void FSkeletalControlNodeDetails::OnGenerateElementForPropertyPin(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder,FName CategoryName)
```

AST · строки 185–297

```
188 Объявляет — TSharedPtr<IPropertyHandle> CategoryPropHandle = ElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, CategoryName));
189 Вызывает check(CategoryPropHandle.IsValid())
190 Объявляет — FName CategoryNameValue;
191 Объявляет — const FPropertyAccess::Result Result = CategoryPropHandle->GetValue(CategoryNameValue);
192 Объявляет — const bool bProperCategory = ensure(FPropertyAccess::Success == Result) && (CategoryNameValue == CategoryName);
194 Если (!bProperCategory)
196   Завершает вызов без значения
200 Объявляет — FString FilterString = CategoryName.ToString();
202 Объявляет — FText PropertyFriendlyName(LOCTEXT("Invalid", "Invalid"));
204 Объявляет — TSharedPtr<IPropertyHandle> PropertyFriendlyNameHandle = ElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, PropertyFriendlyName));
205 Если (PropertyFriendlyNameHandle.IsValid())
207   Объявляет — FString DisplayFriendlyName;
208   Выбор ветви — switch (PropertyFriendlyNameHandle->GetValue(/*out*/ DisplayFriendlyName))
210     Ветка FPropertyAccess::Success
211       Обновляет FilterString операцией += с TEXT(" ") + DisplayFriendlyName
212       Записывает в PropertyFriendlyName значение FText::FromString(DisplayFriendlyName)
213       Выходит из ближайшего цикла или switch — break;
214     Ветка FPropertyAccess::MultipleValues
215       Операция — ChildrenBuilder.AddCustomRow(FText::GetEmpty()) [ SNew(STextBlock).Text(LOCTEXT("OnlyWorksInSingleSelectMode", "Multiple types selected")) ]
219       Завершает вызов без значения
220     Ветка FPropertyAccess::Fail
221     Ветка default
222       Вызывает check(false)
223       Выходит из ближайшего цикла или switch — break;
229 Объявляет — TSharedPtr<IPropertyHandle> PropertyNameHandle = ElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, PropertyName));
230 Если (PropertyNameHandle.IsValid())
232   Объявляет — FString RawName;
233   Если (PropertyNameHandle->GetValue(/*out*/ RawName) == FPropertyAccess::Success)
235     Обновляет FilterString операцией += с TEXT(" ") + RawName
240 Объявляет — FText PinTooltip;
242 Объявляет — TSharedPtr<IPropertyHandle> PropertyTooltipHandle = ElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, PropertyTooltip));
243 Если (PropertyTooltipHandle.IsValid())
245   Объявляет — FString PinTooltipString;
246   Если (PropertyTooltipHandle->GetValue(/*out*/ PinTooltip) == FPropertyAccess::Success)
248     Обновляет FilterString операцией += с TEXT(" ") + PinTooltip.ToString()
253 Объявляет — TSharedPtr<IPropertyHandle> HasOverrideValueHandle = ElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bHasOverridePin));
254 Объявляет — bool bHasOverrideValue;
255 Вызывает HasOverrideValueHandle->GetValue(/*out*/ bHasOverrideValue)
256 Объявляет — FText OverrideCheckBoxTooltip;
259 Если (bHasOverrideValue)
261   Записывает в OverrideCheckBoxTooltip значение LOCTEXT("HasOverridePin", "Enabling this pin will make it visible for setting on the node and automatically enable the value for override when using the struct. Any updates to the resulting struct will require the value be set again or the override will be automatically disabled.")
263 Иначе
265   Записывает в OverrideCheckBoxTooltip значение LOCTEXT("HasNoOverridePin", "Enabling this pin will make it visible for setting on the node.")
268 Операция — ChildrenBuilder.AddCustomRow( PropertyFriendlyName ) .FilterString(FText::AsCultureInvariant(FilterString)) .NameContent() [ ElementProperty->CreatePropertyNameWidget(PropertyFriendlyName, PinTooltip) ] .ValueContent() [ SNew(SHorizontalBox) .ToolTipText(OverrideCheckBoxTooltip) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &FSkeletalControlNodeDetails::GetShowPinValueForProperty, ElementProperty) .OnCheckStateChanged(this, &FSkeletalControlNodeDetails::OnShowPinChanged, ElementProperty) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AsPin", " (As pin)")) .Font(ChildrenBuilder.GetParentCategory().GetParentLayout().GetDetailFont()) ] ]
```

<a id="sym-1028898"></a>

## FSkeletalControlNodeDetails::HideAllUnconnectedPins

Source/Editor/DetailCustomizations/Private/SkeletalControlNodeDetails.cpp, строка 299 · function

```
FReply FSkeletalControlNodeDetails::HideAllUnconnectedPins(const bool bHideInputPins)
```

AST · строки 299–326

```
301 Если (ArrayProperty.IsValid() && HideUnconnectedPinsNode.IsValid())
303   Объявляет — uint32 NumChildren = 0;
304   Вызывает ArrayProperty->GetNumElements(NumChildren)
306   Объявляет — FScopedTransaction Transaction(LOCTEXT("HideUnconnectedPinsTransaction", "Hide Unconnected Pins"));
308   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
310     Объявляет — TSharedRef<IPropertyHandle> ElementHandle = ArrayProperty->GetElement(ChildIndex);
312     Объявляет — TSharedPtr<IPropertyHandle> PropertyNameHandle = ElementHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, PropertyName));
313     Объявляет — FName ActualPropertyName;
314     Если (PropertyNameHandle.IsValid() && PropertyNameHandle->GetValue(ActualPropertyName) == FPropertyAccess::Success)
316       Объявляет — const UEdGraphPin* Pin = HideUnconnectedPinsNode->FindPin(ActualPropertyName.ToString(), bHideInputPins ? EGPD_Input : EGPD_Output);
317       Если (Pin && Pin->LinkedTo.Num() <= 0)
319         Вызывает OnShowPinChanged(ECheckBoxState::Unchecked, ElementHandle)
325 Возвращает FReply::Handled()
```

<a id="sym-1028899"></a>

## FSkeletalControlNodeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkeletalControlNodeDetails.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> FSkeletalControlNodeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028893)

<a id="sym-1028900"></a>

## FSkeletalControlNodeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkeletalControlNodeDetails.h, строка 28 · prototype

```
void FSkeletalControlNodeDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028894)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028901"></a>

## FSkeletalControlNodeDetails::OnGenerateElementForPropertyPin

Source/Editor/DetailCustomizations/Private/SkeletalControlNodeDetails.h, строка 32 · prototype

```
void FSkeletalControlNodeDetails::OnGenerateElementForPropertyPin(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder,FName CategoryName)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028897)

<a id="sym-1028902"></a>

## FSkeletalControlNodeDetails::GetShowPinValueForProperty

Source/Editor/DetailCustomizations/Private/SkeletalControlNodeDetails.h, строка 35 · prototype

```
ECheckBoxState FSkeletalControlNodeDetails::GetShowPinValueForProperty(TSharedRef<IPropertyHandle> InElementProperty) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028895)

Комментарий исходника

```
Returns the current value of the checkbox being displayed for the bShowPin property
```

<a id="sym-1028903"></a>

## FSkeletalControlNodeDetails::OnShowPinChanged

Source/Editor/DetailCustomizations/Private/SkeletalControlNodeDetails.h, строка 38 · prototype

```
void FSkeletalControlNodeDetails::OnShowPinChanged(ECheckBoxState InNewState,TSharedRef<IPropertyHandle> InElementProperty)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028896)

Комментарий исходника

```
Helper function for changing the value of the bShowPin checkbox to update the property
```

<a id="sym-1028904"></a>

## FSkeletalControlNodeDetails::HideAllUnconnectedPins

Source/Editor/DetailCustomizations/Private/SkeletalControlNodeDetails.h, строка 41 · prototype

```
FReply FSkeletalControlNodeDetails::HideAllUnconnectedPins(const bool bHideInputPins)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028898)

Комментарий исходника

```
Handler to hide all unconnected pins on a BreakStruct node
```

<a id="sym-1028905"></a>

## FAnimBlueprintFilter::IsClassAllowed

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 64 · function

```
bool FAnimBlueprintFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 64–71

```
66 Если (InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed)
68   Возвращает true
70 Возвращает false
```

<a id="sym-1028906"></a>

## FAnimBlueprintFilter::IsUnloadedClassAllowed

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 73 · function

```
bool FAnimBlueprintFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const class IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 73–76

```
75 Возвращает InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-1028907"></a>

## FSkeletalMeshComponentDetails::FSkeletalMeshComponentDetails

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 82 · function

```
FSkeletalMeshComponentDetails::FSkeletalMeshComponentDetails()
```

AST · строки 82–88

```
83 Инициализирует — : CurrentDetailBuilder(NULL) , Skeleton(nullptr) , bAnimPickerEnabled(false)
86 Пустое тело функции.
```

<a id="sym-1028908"></a>

## FSkeletalMeshComponentDetails::~FSkeletalMeshComponentDetails

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 90 · function

```
FSkeletalMeshComponentDetails::~FSkeletalMeshComponentDetails()
```

Передаёт управление UnregisterAllMeshPropertyChangedCallers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает UnregisterAllMeshPropertyChangedCallers()
```

<a id="sym-1028909"></a>

## FSkeletalMeshComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 95 · function

```
TSharedRef<IDetailCustomization> FSkeletalMeshComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSkeletalMeshComponentDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает MakeShareable(new FSkeletalMeshComponentDetails)
```

<a id="sym-1028910"></a>

## FSkeletalMeshComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 100 · function

```
void FSkeletalMeshComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 100–117

```
102 Если (!CurrentDetailBuilder)
104   Записывает в CurrentDetailBuilder значение &DetailBuilder
106 Вызывает DetailBuilder.EditCategory("SkeletalMesh", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
107 Вызывает DetailBuilder.EditCategory("Materials", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
108 Вызывает DetailBuilder.EditCategory("Physics", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
109 Вызывает DetailBuilder.HideProperty("bCastStaticShadow", UPrimitiveComponent::StaticClass())
110 Вызывает DetailBuilder.HideProperty("LightmapType", UPrimitiveComponent::StaticClass())
111 Вызывает DetailBuilder.EditCategory("Animation", FText::GetEmpty(), ECategoryPriority::Important)
113 Вызывает PerformInitialRegistrationOfSkeletalMeshes(DetailBuilder)
115 Вызывает UpdateAnimationCategory(DetailBuilder)
116 Вызывает UpdatePhysicsCategory(DetailBuilder)
```

<a id="sym-1028911"></a>

## FSkeletalMeshComponentDetails::UpdateAnimationCategory

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 119 · function

```
void FSkeletalMeshComponentDetails::UpdateAnimationCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 119–226

```
122 Если (DetailBuilder.GetBaseClass() && FEditorCategoryUtils::IsCategoryHiddenFromClass(DetailBuilder.GetBaseClass(), "Animation"))
124   Завершает вызов без значения
127 Вызывает UpdateSkeletonNameAndPickerVisibility()
129 Объявляет — IDetailCategoryBuilder& AnimationCategory = DetailBuilder.EditCategory("Animation", FText::GetEmpty(), ECategoryPriority::Important);
132 Записывает в AnimationModeHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkeletalMeshComponent, AnimationMode))
133 Вызывает check (AnimationModeHandle->IsValidHandle())
135 Объявляет — const FName AnimationBlueprintName = GET_MEMBER_NAME_CHECKED(USkeletalMeshComponent, AnimClass);
136 Записывает в AnimationBlueprintHandle значение DetailBuilder.GetProperty(AnimationBlueprintName)
137 Вызывает check(AnimationBlueprintHandle->IsValidHandle())
139 Вызывает AnimationCategory.AddProperty(AnimationModeHandle) .Visibility({ this, &FSkeletalMeshComponentDetails::VisibilityForAnimModeProperty })
143 Объявляет — TAttribute<EVisibility> BlueprintVisibility( this, &FSkeletalMeshComponentDetails::VisibilityForBlueprintMode );
145 Операция — AnimationCategory.AddProperty(AnimationBlueprintHandle) .Visibility(BlueprintVisibility) .CustomWidget() .NameContent() [ AnimationBlueprintHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.f) .MaxDesiredWidth(250.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(ClassPickerComboButton, SComboButton) .OnGetMenuContent(this, &FSkeletalMeshComponentDetails::GetClassPickerMenuContent) .ContentPadding(0.f) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FSkeletalMeshComponentDetails::GetSelectedAnimBlueprintName) .MinDesiredWidth(200.f) ] ] ]
174 Объявляет — const FName AnimationDataFName(GET_MEMBER_NAME_CHECKED(USkeletalMeshComponent, AnimationData));
176 Объявляет — TSharedPtr<IPropertyHandle> AnimationDataHandle = DetailBuilder.GetProperty(AnimationDataFName);
177 Вызывает check(AnimationDataHandle->IsValidHandle())
178 Объявляет — TAttribute<EVisibility> SingleAnimVisibility(this, &FSkeletalMeshComponentDetails::VisibilityForSingleAnimMode);
179 Вызывает DetailBuilder.HideProperty(AnimationDataFName)
182 Объявляет — uint32 TotalChildren=0;
183 Вызывает AnimationDataHandle->GetNumChildren(TotalChildren)
184 Цикл — for (uint32 ChildIndex=0; ChildIndex < TotalChildren; ++ChildIndex)
186   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = AnimationDataHandle->GetChildHandle(ChildIndex);
188   Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FSingleAnimationPlayData, AnimToPlay))
191     Вызывает DetailBuilder.HideProperty(ChildHandle)
194     Объявляет — TSharedPtr<SWidget> NameWidget = ChildHandle->CreatePropertyNameWidget();
196     Объявляет — TSharedRef<SWidget> PropWidget = SNew(SObjectPropertyEntryBox) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) .PropertyHandle(ChildHandle) .AllowedClass(UAnimationAsset::StaticClass()) .AllowClear(true) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateSP(this, &FSkeletalMeshComponentDetails::OnShouldFilterAnimAsset));
203     Объявляет — TAttribute<bool> AnimPickerEnabledAttr(this, &FSkeletalMeshComponentDetails::AnimPickerIsEnabled);
205     Вызывает AnimationCategory.AddProperty(ChildHandle) .Visibility(SingleAnimVisibility) .CustomWidget() .IsEnabled(AnimPickerEnabledAttr) .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(600.f) .MaxDesiredWidth(600.f) [ PropWidget ] .PropertyHandleList({ ChildHandle })
221   Иначе
223     Вызывает AnimationCategory.AddProperty(ChildHandle).Visibility(SingleAnimVisibility)
```

<a id="sym-1028912"></a>

## FSkeletalMeshComponentDetails::VisibilityForAnimModeProperty

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 228 · function

```
EVisibility FSkeletalMeshComponentDetails::VisibilityForAnimModeProperty() const
```

AST · строки 228–231

```
230 Возвращает GetDefault<UAnimBlueprintSettings>()->bAllowAnimBlueprints ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1028913"></a>

## FSkeletalMeshComponentDetails::VisibilityForBlueprintMode

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 233 · function

```
EVisibility FSkeletalMeshComponentDetails::VisibilityForBlueprintMode() const
```

AST · строки 233–240

```
235 Если (!GetDefault<UAnimBlueprintSettings>()->bAllowAnimBlueprints)
237   Возвращает EVisibility::Hidden
239 Возвращает VisibilityForAnimationMode(EAnimationMode::AnimationBlueprint)
```

<a id="sym-1028914"></a>

## FSkeletalMeshComponentDetails::UpdatePhysicsCategory

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 242 · function

```
void FSkeletalMeshComponentDetails::UpdatePhysicsCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 242–247

```
245 Объявляет — const FName ClothTeleportModeFName(GET_MEMBER_NAME_CHECKED(USkeletalMeshComponent, ClothTeleportMode));
246 Вызывает DetailBuilder.HideProperty(ClothTeleportModeFName)
```

<a id="sym-1028915"></a>

## FSkeletalMeshComponentDetails::VisibilityForAnimationMode

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 249 · function

```
EVisibility FSkeletalMeshComponentDetails::VisibilityForAnimationMode(EAnimationMode::Type AnimationMode) const
```

AST · строки 249–259

```
251 Объявляет — uint8 AnimationModeValue=0;
252 Объявляет — FPropertyAccess::Result Ret = AnimationModeHandle.Get()->GetValue(AnimationModeValue);
253 Если (Ret == FPropertyAccess::Result::Success)
255   Возвращает (AnimationModeValue == AnimationMode) ? EVisibility::Visible : EVisibility::Hidden
258 Возвращает EVisibility::Hidden
```

<a id="sym-1028916"></a>

## FSkeletalMeshComponentDetails::OnShouldFilterAnimAsset

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 261 · function

```
bool FSkeletalMeshComponentDetails::OnShouldFilterAnimAsset(const FAssetData & AssetData)
```

AST · строки 261–270

```
264 Если (Skeleton && Skeleton->IsCompatibleForEditor(AssetData))
266   Возвращает false
269 Возвращает true
```

<a id="sym-1028917"></a>

## FSkeletalMeshComponentDetails::SkeletalMeshPropertyChanged

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 272 · function

```
void FSkeletalMeshComponentDetails::SkeletalMeshPropertyChanged()
```

Передаёт управление UpdateSkeletonNameAndPickerVisibility без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает UpdateSkeletonNameAndPickerVisibility()
```

<a id="sym-1028918"></a>

## FSkeletalMeshComponentDetails::UpdateSkeletonNameAndPickerVisibility

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 277 · function

```
void FSkeletalMeshComponentDetails::UpdateSkeletonNameAndPickerVisibility()
```

AST · строки 277–292

```
280 Записывает в Skeleton значение GetValidSkeletonFromRegisteredMeshes()
282 Если (Skeleton)
284   Записывает в bAnimPickerEnabled значение true
285   Записывает в SelectedSkeletonName значение FObjectPropertyBase::GetExportPath(Skeleton)
287 Иначе
289   Записывает в bAnimPickerEnabled значение false
290   Записывает в SelectedSkeletonName значение ""
```

<a id="sym-1028919"></a>

## FSkeletalMeshComponentDetails::RegisterSkeletalMeshPropertyChanged

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 294 · function

```
void FSkeletalMeshComponentDetails::RegisterSkeletalMeshPropertyChanged(TWeakObjectPtr<USkeletalMeshComponent> Mesh)
```

AST · строки 294–300

```
296 Если (Mesh.IsValid() && OnSkeletalMeshPropertyChanged.IsBound())
298   Вызывает OnSkeletalMeshPropertyChangedDelegateHandles.Add(Mesh.Get(), Mesh->RegisterOnSkeletalMeshPropertyChanged(OnSkeletalMeshPropertyChanged))
```

<a id="sym-1028920"></a>

## FSkeletalMeshComponentDetails::UnregisterSkeletalMeshPropertyChanged

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 302 · function

```
void FSkeletalMeshComponentDetails::UnregisterSkeletalMeshPropertyChanged(TWeakObjectPtr<USkeletalMeshComponent> Mesh)
```

AST · строки 302–309

```
304 Если (Mesh.IsValid())
306   Вызывает Mesh->UnregisterOnSkeletalMeshPropertyChanged(OnSkeletalMeshPropertyChangedDelegateHandles.FindRef(Mesh.Get()))
307   Вызывает OnSkeletalMeshPropertyChangedDelegateHandles.Remove(Mesh.Get())
```

<a id="sym-1028921"></a>

## FSkeletalMeshComponentDetails::UnregisterAllMeshPropertyChangedCallers

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 311 · function

```
void FSkeletalMeshComponentDetails::UnregisterAllMeshPropertyChangedCallers()
```

AST · строки 311–321

```
313 Цикл — for(auto MeshIter = SelectedObjects.CreateIterator() ; MeshIter ; ++MeshIter)
315   Если (USkeletalMeshComponent* Mesh = Cast<USkeletalMeshComponent>(MeshIter->Get()))
317     Вызывает Mesh->UnregisterOnSkeletalMeshPropertyChanged(OnSkeletalMeshPropertyChangedDelegateHandles.FindRef(Mesh))
318     Вызывает OnSkeletalMeshPropertyChangedDelegateHandles.Remove(Mesh)
```

<a id="sym-1028922"></a>

## FSkeletalMeshComponentDetails::AnimPickerIsEnabled

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 323 · function

```
bool FSkeletalMeshComponentDetails::AnimPickerIsEnabled() const
```

AST · строки 323–326

```
325 Возвращает bAnimPickerEnabled
```

<a id="sym-1028923"></a>

## FSkeletalMeshComponentDetails::GetClassPickerMenuContent

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 328 · function

```
TSharedRef<SWidget> FSkeletalMeshComponentDetails::GetClassPickerMenuContent()
```

AST · строки 328–350

```
330 Объявляет — TSharedPtr<FAnimBlueprintFilter> Filter = MakeShareable(new FAnimBlueprintFilter);
331 Вызывает Filter->AllowedChildrenOfClasses.Add(UAnimInstance::StaticClass())
333 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
334 Объявляет — FClassViewerInitializationOptions InitOptions;
335 Записывает в InitOptions.Mode значение EClassViewerMode::ClassPicker
336 Вызывает InitOptions.ClassFilters.Add(Filter.ToSharedRef())
337 Записывает в InitOptions.bShowNoneOption значение true
339 Возвращает SNew(SBorder) .Padding(3) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .ForegroundColor(FAppStyle::GetColor("DefaultForeground")) [ SNew(SBox) .WidthOverride(280.f) [ ClassViewerModule.CreateClassViewer(InitOptions, FOnClassPicked::CreateSP(this, &FSkeletalMeshComponentDetails::OnClassPicked)) ] ]
```

<a id="sym-1028924"></a>

## FSkeletalMeshComponentDetails::GetSelectedAnimBlueprintName

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 352 · function

```
FText FSkeletalMeshComponentDetails::GetSelectedAnimBlueprintName() const
```

AST · строки 352–366

```
354 Вызывает check(AnimationBlueprintHandle->IsValidHandle())
356 Объявляет — UObject* Object = NULL;
357 Вызывает AnimationBlueprintHandle->GetValue(Object)
358 Если (Object)
360   Возвращает FText::FromString(Object->GetName())
362 Иначе
364   Возвращает LOCTEXT("None", "None")
```

<a id="sym-1028925"></a>

## FSkeletalMeshComponentDetails::OnClassPicked

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 368 · function

```
void FSkeletalMeshComponentDetails::OnClassPicked(UClass * PickedClass)
```

AST · строки 368–375

```
370 Вызывает check(AnimationBlueprintHandle->IsValidHandle())
372 Вызывает ClassPickerComboButton->SetIsOpen(false)
374 Вызывает AnimationBlueprintHandle->SetValue(PickedClass)
```

<a id="sym-1028926"></a>

## FSkeletalMeshComponentDetails::OnBrowseToAnimBlueprint

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 377 · function

```
void FSkeletalMeshComponentDetails::OnBrowseToAnimBlueprint()
```

AST · строки 377–387

```
379 Вызывает check(AnimationBlueprintHandle->IsValidHandle())
381 Объявляет — UObject* Object = NULL;
382 Вызывает AnimationBlueprintHandle->GetValue(Object)
384 Объявляет — TArray<UObject*> Objects;
385 Вызывает Objects.Add(Object)
386 Вызывает GEditor->SyncBrowserToObjects(Objects)
```

<a id="sym-1028927"></a>

## FSkeletalMeshComponentDetails::UseSelectedAnimBlueprint

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 389 · function

```
void FSkeletalMeshComponentDetails::UseSelectedAnimBlueprint()
```

AST · строки 389–408

```
391 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
393 Объявляет — USelection* AssetSelection = GEditor->GetSelectedObjects();
394 Если (AssetSelection && AssetSelection->Num() == 1)
396   Объявляет — UAnimBlueprint* AnimBlueprintToAssign = AssetSelection->GetTop<UAnimBlueprint>();
397   Если (AnimBlueprintToAssign)
399     Если (USkeleton* AnimBlueprintSkeleton = AnimBlueprintToAssign->TargetSkeleton)
401       Если (Skeleton && Skeleton->IsCompatibleForEditor(AnimBlueprintSkeleton))
403         Вызывает OnClassPicked(AnimBlueprintToAssign->GetAnimBlueprintGeneratedClass())
```

<a id="sym-1028928"></a>

## FSkeletalMeshComponentDetails::PerformInitialRegistrationOfSkeletalMeshes

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 410 · function

```
void FSkeletalMeshComponentDetails::PerformInitialRegistrationOfSkeletalMeshes(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 410–425

```
412 Записывает в OnSkeletalMeshPropertyChanged значение USkeletalMeshComponent::FOnSkeletalMeshPropertyChanged::CreateSP(this, &FSkeletalMeshComponentDetails::SkeletalMeshPropertyChanged)
414 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
416 Вызывает check(SelectedObjects.Num() > 0)
418 Цикл — for (auto ObjectIter = SelectedObjects.CreateIterator(); ObjectIter; ++ObjectIter)
420   Если (USkeletalMeshComponent* Mesh = Cast<USkeletalMeshComponent>(ObjectIter->Get()))
422     Вызывает RegisterSkeletalMeshPropertyChanged(Mesh)
```

<a id="sym-1028929"></a>

## FSkeletalMeshComponentDetails::GetValidSkeletonFromRegisteredMeshes

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.cpp, строка 427 · function

```
USkeleton * FSkeletalMeshComponentDetails::GetValidSkeletonFromRegisteredMeshes() const
```

AST · строки 427–456

```
429 Объявляет — USkeleton* ResultSkeleton = NULL;
431 Цикл — for (auto ObjectIter = SelectedObjects.CreateConstIterator(); ObjectIter; ++ObjectIter)
433   Объявляет — USkeletalMeshComponent* const Mesh = Cast<USkeletalMeshComponent>(ObjectIter->Get());
434   Если ( !Mesh || !Mesh->GetSkeletalMeshAsset())
436     Переходит к следующей итерации — continue;
440   Если (!ResultSkeleton)
442     Записывает в ResultSkeleton значение Mesh->GetSkeletalMeshAsset()->GetSkeleton()
443     Переходит к следующей итерации — continue;
449   Если (Mesh->GetSkeletalMeshAsset()->GetSkeleton() != ResultSkeleton)
451     Возвращает NULL
455 Возвращает ResultSkeleton
```

<a id="sym-1028930"></a>

## FSkeletalMeshComponentDetails::FSkeletalMeshComponentDetails

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 31 · prototype

```
UE_API FSkeletalMeshComponentDetails::FSkeletalMeshComponentDetails()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028907)

<a id="sym-1028931"></a>

## FSkeletalMeshComponentDetails::~FSkeletalMeshComponentDetails

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 32 · prototype

```
UE_API FSkeletalMeshComponentDetails::~FSkeletalMeshComponentDetails()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028908)

<a id="sym-1028932"></a>

## FSkeletalMeshComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 35 · prototype

```
UE_API TSharedRef<IDetailCustomization> FSkeletalMeshComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028909)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028933"></a>

## FSkeletalMeshComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 38 · prototype

```
UE_API void FSkeletalMeshComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028910)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028934"></a>

## FSkeletalMeshComponentDetails::CreateAsyncSceneValueWidgetWithWarning

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 40 · prototype

```
UE_API TSharedRef<SWidget> FSkeletalMeshComponentDetails::CreateAsyncSceneValueWidgetWithWarning(const TSharedPtr<IPropertyHandle> & AsyncScenePropertyHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1028935"></a>

## FSkeletalMeshComponentDetails::UpdateAnimationCategory

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 43 · prototype

```
UE_API void FSkeletalMeshComponentDetails::UpdateAnimationCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028911)

<a id="sym-1028936"></a>

## FSkeletalMeshComponentDetails::UpdatePhysicsCategory

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 44 · prototype

```
UE_API void FSkeletalMeshComponentDetails::UpdatePhysicsCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028914)

<a id="sym-1028937"></a>

## FSkeletalMeshComponentDetails::VisibilityForAnimationMode

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 47 · prototype

```
UE_API EVisibility FSkeletalMeshComponentDetails::VisibilityForAnimationMode(EAnimationMode::Type AnimationMode) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028915)

Комментарий исходника

```
Function that returns whether the specified animation mode should be visible
```

<a id="sym-1028938"></a>

## FSkeletalMeshComponentDetails::VisibilityForBlueprintMode

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 50 · prototype

```
UE_API EVisibility FSkeletalMeshComponentDetails::VisibilityForBlueprintMode() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028913)

Комментарий исходника

```
Helper wrapper functions for VisibilityForAnimationMode
```

<a id="sym-1028939"></a>

## FSkeletalMeshComponentDetails::VisibilityForSingleAnimMode

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 51 · function

```
EVisibility FSkeletalMeshComponentDetails::VisibilityForSingleAnimMode() const
```

Возвращает результат VisibilityForAnimationMode с аргументами EAnimationMode::AnimationSingleNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает VisibilityForAnimationMode(EAnimationMode::AnimationSingleNode)
```

<a id="sym-1028940"></a>

## FSkeletalMeshComponentDetails::AnimPickerIsEnabled

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 52 · prototype

```
UE_API bool FSkeletalMeshComponentDetails::AnimPickerIsEnabled() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028922)

<a id="sym-1028941"></a>

## FSkeletalMeshComponentDetails::VisibilityForAnimModeProperty

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 54 · prototype

```
UE_API EVisibility FSkeletalMeshComponentDetails::VisibilityForAnimModeProperty() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028912)

<a id="sym-1028942"></a>

## FSkeletalMeshComponentDetails::OnShouldFilterAnimAsset

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 57 · prototype

```
UE_API bool FSkeletalMeshComponentDetails::OnShouldFilterAnimAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028916)

Комментарий исходника

```
Handler for filtering animation assets in the UI picker when asset mode is selected
```

<a id="sym-1028943"></a>

## FSkeletalMeshComponentDetails::PerformInitialRegistrationOfSkeletalMeshes

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 63 · prototype

```
UE_API void FSkeletalMeshComponentDetails::PerformInitialRegistrationOfSkeletalMeshes(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028928)

Комментарий исходника

```
Register/Unregister the mesh changed delegate to TargetComponent
```

<a id="sym-1028944"></a>

## FSkeletalMeshComponentDetails::RegisterSkeletalMeshPropertyChanged

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 64 · prototype

```
UE_API void FSkeletalMeshComponentDetails::RegisterSkeletalMeshPropertyChanged(TWeakObjectPtr<USkeletalMeshComponent> Mesh)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028919)

<a id="sym-1028945"></a>

## FSkeletalMeshComponentDetails::UnregisterSkeletalMeshPropertyChanged

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 65 · prototype

```
UE_API void FSkeletalMeshComponentDetails::UnregisterSkeletalMeshPropertyChanged(TWeakObjectPtr<USkeletalMeshComponent> Mesh)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028920)

<a id="sym-1028946"></a>

## FSkeletalMeshComponentDetails::UnregisterAllMeshPropertyChangedCallers

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 66 · prototype

```
UE_API void FSkeletalMeshComponentDetails::UnregisterAllMeshPropertyChangedCallers()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028921)

<a id="sym-1028947"></a>

## FSkeletalMeshComponentDetails::GetValidSkeletonFromRegisteredMeshes

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 72 · prototype

```
UE_API USkeleton * FSkeletalMeshComponentDetails::GetValidSkeletonFromRegisteredMeshes() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028929)

Комментарий исходника

```
Iterates over registered meshes and returns a pointer to the common skeleton used by all of them.
If the meshes use more than one different skeleton, NULL is returned.
```

<a id="sym-1028948"></a>

## FSkeletalMeshComponentDetails::SkeletalMeshPropertyChanged

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 75 · prototype

```
UE_API void FSkeletalMeshComponentDetails::SkeletalMeshPropertyChanged()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028917)

Комментарий исходника

```
Bound to the delegate used to detect changes in skeletal mesh properties
```

<a id="sym-1028949"></a>

## FSkeletalMeshComponentDetails::GetClassPickerMenuContent

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 78 · prototype

```
UE_API TSharedRef<SWidget> FSkeletalMeshComponentDetails::GetClassPickerMenuContent()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028923)

Комментарий исходника

```
Generates menu content for the class picker when it is clicked
```

<a id="sym-1028950"></a>

## FSkeletalMeshComponentDetails::GetSelectedAnimBlueprintName

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 81 · prototype

```
UE_API FText FSkeletalMeshComponentDetails::GetSelectedAnimBlueprintName() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028924)

Комментарий исходника

```
Gets the currently selected blueprint name to display on the class picker combo button
```

<a id="sym-1028951"></a>

## FSkeletalMeshComponentDetails::OnClassPicked

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 84 · prototype

```
UE_API void FSkeletalMeshComponentDetails::OnClassPicked(UClass * PickedClass)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028925)

Комментарий исходника

```
Callback from the class picker when the user selects a class
```

<a id="sym-1028952"></a>

## FSkeletalMeshComponentDetails::OnBrowseToAnimBlueprint

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 87 · prototype

```
UE_API void FSkeletalMeshComponentDetails::OnBrowseToAnimBlueprint()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028926)

Комментарий исходника

```
Callback from the detail panel to browse to the selected anim asset
```

<a id="sym-1028953"></a>

## FSkeletalMeshComponentDetails::UseSelectedAnimBlueprint

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 90 · prototype

```
UE_API void FSkeletalMeshComponentDetails::UseSelectedAnimBlueprint()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028927)

Комментарий исходника

```
Callback from the details panel to use the currently selected asset in the content browser
```

<a id="sym-1028954"></a>

## FSkeletalMeshComponentDetails::UpdateSkeletonNameAndPickerVisibility

Source/Editor/DetailCustomizations/Private/SkeletalMeshComponentDetails.h, строка 93 · prototype

```
UE_API void FSkeletalMeshComponentDetails::UpdateSkeletonNameAndPickerVisibility()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028918)

Комментарий исходника

```
Called when a skeletal mesh property changes.
```

<a id="sym-1028955"></a>

## FSkeletalMeshDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkeletalMeshDetails.cpp, строка 18 · function

```
void FSkeletalMeshDetails::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 18–27

```
20 Объявляет — static const auto AllowSkinnedMeshes = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.AllowSkinnedMeshes"));
21 Объявляет — static const bool bAllowSkinnedMeshes = (AllowSkinnedMeshes && AllowSkinnedMeshes->GetValueOnAnyThread() != 0);
22 Если (!bAllowSkinnedMeshes)
24   Объявляет — TSharedRef<IPropertyHandle> SettingsHandle = LayoutBuilder.GetProperty(FName("NaniteSettings"));
25   Вызывает LayoutBuilder.HideProperty(SettingsHandle)
```

<a id="sym-1028956"></a>

## FSkeletalMeshDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkeletalMeshDetails.cpp, строка 29 · function

```
TSharedRef<IDetailCustomization> FSkeletalMeshDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSkeletalMeshDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает MakeShareable(new FSkeletalMeshDetails)
```

<a id="sym-1028957"></a>

## FSkeletalMeshDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkeletalMeshDetails.h, строка 14 · prototype

```
void FSkeletalMeshDetails::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028955)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-1028958"></a>

## FSkeletalMeshDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkeletalMeshDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FSkeletalMeshDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028956)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028959"></a>

## FSkeletalMeshLODSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkeletalMeshLODSettingsDetails.cpp, строка 18 · function

```
void FSkeletalMeshLODSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 18–58

```
21 Объявляет — TSharedRef<IPropertyHandle> SettingsHandle= LayoutBuilder.GetProperty(FName("LODGroups"));
23 Объявляет — uint32 SettingChildHandleNum = 0;
25 Вызывает ensure(SettingsHandle->GetNumChildren(SettingChildHandleNum) != FPropertyAccess::Fail)
28 Объявляет — static bool bAutoMeshReductionAvailable = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface").GetSkeletalMeshReductionInterface() != NULL;
30 Цикл — for (uint32 Index = 0; Index < SettingChildHandleNum; ++Index)
32   Объявляет — TSharedPtr<IPropertyHandle> LODChildHandle = SettingsHandle->GetChildHandle(Index);
35   Если (LODChildHandle->IsValidHandle())
37     Если (LODChildHandle->GetIndexInArray() == 0)
39       Объявляет — static const TArray<FName> HiddenProperties = { GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODGroupSettings, BoneFilterActionOption), GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODGroupSettings, BoneList) };
41       Цикл — for (int32 HiddenPropIndex = 0; HiddenPropIndex < HiddenProperties.Num(); ++HiddenPropIndex)
43         Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = LODChildHandle->GetChildHandle(HiddenProperties[HiddenPropIndex]);
44         Вызывает LayoutBuilder.HideProperty(ChildHandle)
47     Если (!bAutoMeshReductionAvailable)
49       Объявляет — static const TArray<FName> HiddenProperties = { GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODGroupSettings, ReductionSettings) };
50       Цикл — for (int32 HiddenPropIndex = 0; HiddenPropIndex < HiddenProperties.Num(); ++HiddenPropIndex)
52         Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = LODChildHandle->GetChildHandle(HiddenProperties[HiddenPropIndex]);
53         Вызывает LayoutBuilder.HideProperty(ChildHandle)
```

<a id="sym-1028960"></a>

## FSkeletalMeshLODSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkeletalMeshLODSettingsDetails.cpp, строка 60 · function

```
TSharedRef<IDetailCustomization> FSkeletalMeshLODSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSkeletalMeshLODSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает MakeShareable(new FSkeletalMeshLODSettingsDetails)
```

<a id="sym-1028961"></a>

## FSkeletalMeshLODSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkeletalMeshLODSettingsDetails.h, строка 14 · prototype

```
void FSkeletalMeshLODSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028959)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-1028962"></a>

## FSkeletalMeshLODSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkeletalMeshLODSettingsDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FSkeletalMeshLODSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028960)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028963"></a>

## FSkeletalMeshReductionSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 41 · function

```
TSharedRef<IPropertyTypeCustomization> FSkeletalMeshReductionSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSkeletalMeshReductionSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает MakeShareable(new FSkeletalMeshReductionSettingsDetails)
```

<a id="sym-1028964"></a>

## FSkeletalMeshReductionSettingsDetails::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 46 · function

```
void FSkeletalMeshReductionSettingsDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 46–53

```
48 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-1028965"></a>

## FSkeletalMeshReductionSettingsDetails::UseNativeReductionTool

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 55 · function

```
bool FSkeletalMeshReductionSettingsDetails::UseNativeReductionTool() const
```

AST · строки 55–67

```
57 Если (IMeshReduction* SkeletalReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface").GetSkeletalMeshReductionInterface())
59   Объявляет — FString ModuleVersionString = SkeletalReductionModule->GetVersionString();
61   Объявляет — TArray<FString> SplitVersionString;
62   Вызывает ModuleVersionString.ParseIntoArray(SplitVersionString, TEXT("_"), true)
63   Возвращает SplitVersionString[0].Equals("QuadricSkeletalMeshReduction")
66 Возвращает false
```

<a id="sym-1028966"></a>

## FSkeletalMeshReductionSettingsDetails::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 69 · function

```
void FSkeletalMeshReductionSettingsDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 69–364

```
72 Объявляет — const TArray<FName> CustomizedProperties = { GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, ReductionMethod), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, NumOfTrianglesPercentage), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, MaxDeviationPercentage) };
78 Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
79 Объявляет — TArray<UObject*> Objects;
80 Вызывает StructPropertyHandle->GetOuterObjects(Objects)
81 Если (Objects.Num() > 0)
83   Записывает в SkeletalMesh значение Cast<USkeletalMesh>(Objects[0])
86 Записывает в ReductionMethodPropertyHandle значение StructPropertyHandle->GetChildHandle(CustomizedProperties[0])
87 Записывает в NumTrianglesPercentagePropertyHandle значение StructPropertyHandle->GetChildHandle(CustomizedProperties[1])
88 Записывает в MaxDeviationPercentagePropertyHandle значение StructPropertyHandle->GetChildHandle(CustomizedProperties[2])
90 Объявляет — bool bUseThirdPartyUI = !UseNativeReductionTool();
92 Объявляет — const int32 LODIndex = [StructPropertyHandle]() -> int32 { if (StructPropertyHandle->GetParentHandle().IsValid()) { if (StructPropertyHandle->GetParentHandle()->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FSkeletalMeshObject, LODInfo) || StructPropertyHandle->GetParentHandle()->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(USkeletalMeshLODSettings, LODGroups)) { return StructPropertyHandle->GetParentHandle()->GetIndexInArray(); } } return INDEX_NONE; }();
106 Объявляет — auto BaseLODCustomization = [LODIndex, &StructBuilder, &SkeletalMesh](TSharedPtr<IPropertyHandle>& BaseLODPropertyHandle) { // Only able to do this for LOD1 and above, so only show the property if this is the case if (LODIndex > 0) { bool AllowInline = SkeletalMesh && SkeletalMesh->HasMeshDescription(LODIndex); // Add and retrieve the default widgets IDetailPropertyRow& Row = StructBuilder.AddProperty(BaseLODPropertyHandle->AsShared()); TSharedPtr<SWidget> NameWidget; TSharedPtr<SWidget> ValueWidget; FDetailWidgetRow DefaultWidgetRow; Row.GetDefaultWidgets(NameWidget, ValueWidget, DefaultWidgetRow); // Customize the value property to be a spinbox with Max value cap so it is always < CurrentLODIndex Row.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(DefaultWidgetRow.ValueWidget.MinWidth) .MaxDesiredWidth(DefaultWidgetRow.ValueWidget.MaxWidth) [ SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0) .MaxValue(FMath::Max(LODIndex - (AllowInline ? 0 : 1), 0)) .Value_Lambda([BaseLODPropertyHandle]() -> int32 { int32 Value = INDEX_NONE; BaseLODPropertyHandle->GetValue(Value); return Value; }) .OnValueChanged_Lambda([BaseLODPropertyHandle](int32 NewValue) { BaseLODPropertyHandle->SetValue(NewValue); }) ]; } };
149 Если (bUseThirdPartyUI)
151   Вызывает StructBuilder.AddProperty(ReductionMethodPropertyHandle.ToSharedRef())
153   Операция — StructBuilder.AddCustomRow(LOCTEXT("PercentTriangles_Row", "Triangle Percentage")) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsDetails::GetVisibiltyIfCurrentReductionMethodIsNot, SMOT_MaxDeviation))) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("PercentTriangles", "Triangle Percentage")) .ToolTipText(LOCTEXT("PercentTriangles_ToolTip", "The simplification uses this percentage of source mesh's triangle count as a target.")) ] .ValueContent() [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.0f) .MaxValue(100.0f) .Value(this, &FSkeletalMeshReductionSettingsDetails::GetNumTrianglesPercentage) .OnValueChanged(this, &FSkeletalMeshReductionSettingsDetails::SetNumTrianglesPercentage) ]
172   Операция — StructBuilder.AddCustomRow(LOCTEXT("Accuracy_Row", "Accuracy Percentage")) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsDetails::GetVisibiltyIfCurrentReductionMethodIsNot, SMOT_NumOfTriangles))) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("PercentAccuracy", "Accuracy Percentage")) .ToolTipText(LOCTEXT("PercentAccuracy_ToolTip", "The simplification uses this as how much deviate from source mesh. Better works with hard surface meshes.")) ] .ValueContent() [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.0f) // if you set 100% accuracy, which will set 0.f as max deviation, simplygon ignores the value. Considered invalid. .MaxValue(100.f) .Value(this, &FSkeletalMeshReductionSettingsDetails::GetAccuracyPercentage) .OnValueChanged(this, &FSkeletalMeshReductionSettingsDetails::SetAccuracyPercentage) ]
193   Объявляет — const TArray<FName> CustomSimplifierOnlyProperties = { GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, NumOfVertPercentage), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, MaxNumOfVerts), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, MaxNumOfTriangles), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, MaxNumOfVertsPercentage), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, MaxNumOfTrianglesPercentage), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, TerminationCriterion), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, bLockEdges), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, bEnforceBoneBoundaries), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, bMergeCoincidentVertBones), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, VolumeImportance), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, bLockColorBounaries), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, bImproveTrianglesForCloth) };
208   Объявляет — uint32 NumChildren = 0;
210   Если (StructPropertyHandle->GetNumChildren(NumChildren) != FPropertyAccess::Fail)
212     Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
214       Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(Index);
217       Объявляет — FName PropertyName = ChildHandle->GetProperty()->GetFName();
219       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, BaseLOD))
221         Вызывает BaseLODCustomization(ChildHandle)
223       Иначе
225         Если (!CustomizedProperties.Contains(PropertyName) && !CustomSimplifierOnlyProperties.Contains(PropertyName))
227           Вызывает StructBuilder.AddProperty(ChildHandle.ToSharedRef())
233 Иначе
238   Объявляет — uint32 NumChildren;
239   Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
240   Объявляет — TMap<FName, TSharedPtr< IPropertyHandle > > PropertyHandles;
241   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
243     Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
244     Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
246     Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
254   Объявляет — const TArray<FName> UnWantedPropertyNames = { GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, ReductionMethod), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, MaxDeviationPercentage), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, SilhouetteImportance), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, TextureImportance), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, NormalsThreshold), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, ShadingImportance), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, SkinningImportance), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, WeldingThreshold), GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, bRecalcNormals), };
266   Объявляет — TArray<TSharedPtr<IPropertyHandle>> UnwantedPropertyHandles;
267   Перебор — for (const auto& UnwantedName : UnWantedPropertyNames)
269     Вызывает UnwantedPropertyHandles.Add(PropertyHandles.FindChecked(UnwantedName))
273   Записывает в TerminationCriterionPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, TerminationCriterion))
276   Объявляет — TSharedPtr<IPropertyHandle> VertPercentPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, NumOfVertPercentage));
277   Объявляет — TSharedPtr<IPropertyHandle> TriPercentPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, NumOfTrianglesPercentage));
279   Объявляет — TSharedPtr<IPropertyHandle> MaxNumOfVertsPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, MaxNumOfVerts));
280   Объявляет — TSharedPtr<IPropertyHandle> MaxNumOfTrisPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, MaxNumOfTriangles));
282   Объявляет — TSharedPtr<IPropertyHandle> MaxNumOfVertsPercentagePropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, MaxNumOfVertsPercentage));
283   Объявляет — TSharedPtr<IPropertyHandle> MaxNumOfTrisPercentagePropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, MaxNumOfTrianglesPercentage));
285   Цикл — for (auto Iter(PropertyHandles.CreateIterator()); Iter; ++Iter)
287     Если (UnwantedPropertyHandles.Contains(Iter.Value()))
289       Объявляет — IDetailPropertyRow& SettingsRow = StructBuilder.AddProperty(Iter.Value().ToSharedRef());
290       Вызывает SettingsRow.Visibility(TAttribute<EVisibility>(this, &FSkeletalMeshReductionSettingsDetails::GetVisibilityForThirdPartyTool))
292     Иначе
292       Если (Iter.Value()->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FSkeletalMeshOptimizationSettings, BaseLOD))
294         Вызывает BaseLODCustomization(Iter.Value())
296       Иначе
298         Объявляет — IDetailPropertyRow& SettingsRow = StructBuilder.AddProperty(Iter.Value().ToSharedRef());
301         Если (Iter.Value() == VertPercentPropertyHandle)
303           Объявляет — const TArray< SkeletalMeshTerminationCriterion > VizList = { SMTC_NumOfVerts, SMTC_TriangleOrVert };
309           Вызывает SettingsRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsDetails::ShowIfCurrentCriterionIs, VizList)))
311         Иначе
311           Если (Iter.Value() == TriPercentPropertyHandle)
313             Объявляет — const TArray< SkeletalMeshTerminationCriterion > VizList = { SMTC_NumOfTriangles, SMTC_TriangleOrVert };
319             Вызывает SettingsRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsDetails::ShowIfCurrentCriterionIs, VizList)))
321           Иначе
321             Если (Iter.Value() == MaxNumOfVertsPropertyHandle)
323               Объявляет — const TArray< SkeletalMeshTerminationCriterion > VizList = { SMTC_AbsNumOfVerts, SMTC_AbsTriangleOrVert };
329               Вызывает SettingsRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsDetails::ShowIfCurrentCriterionIs, VizList)))
331             Иначе
331               Если (Iter.Value() == MaxNumOfVertsPercentagePropertyHandle)
333                 Объявляет — const TArray< SkeletalMeshTerminationCriterion > VizList = { SMTC_NumOfVerts };
338                 Вызывает SettingsRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsDetails::ShowIfCurrentCriterionIs, VizList)))
340               Иначе
340                 Если (Iter.Value() == MaxNumOfTrisPropertyHandle)
342                   Объявляет — const TArray< SkeletalMeshTerminationCriterion > VizList = { SMTC_AbsNumOfTriangles, SMTC_AbsTriangleOrVert };
348                   Вызывает SettingsRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsDetails::ShowIfCurrentCriterionIs, VizList)))
350                 Иначе
350                   Если (Iter.Value() == MaxNumOfTrisPercentagePropertyHandle)
352                     Объявляет — const TArray< SkeletalMeshTerminationCriterion > VizList = { SMTC_NumOfTriangles };
357                     Вызывает SettingsRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsDetails::ShowIfCurrentCriterionIs, VizList)))
```

<a id="sym-1028967"></a>

## FSkeletalMeshReductionSettingsDetails::CustomizeChildren::__anon9a6f6bea0102

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 93 · function

```
int32 FSkeletalMeshReductionSettingsDetails::CustomizeChildren::__anon9a6f6bea0102()
```

Лямбда AST · строки 93–104

```
92 Захват лямбды — [StructPropertyHandle]
94 Если (StructPropertyHandle->GetParentHandle().IsValid())
96   Если (StructPropertyHandle->GetParentHandle()->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FSkeletalMeshObject, LODInfo) || StructPropertyHandle->GetParentHandle()->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(USkeletalMeshLODSettings, LODGroups))
99     Возвращает StructPropertyHandle->GetParentHandle()->GetIndexInArray()
103 Возвращает INDEX_NONE
```

<a id="sym-1028968"></a>

## FSkeletalMeshReductionSettingsDetails::CustomizeChildren::__anon9a6f6bea0202

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 107 · function

```
FSkeletalMeshReductionSettingsDetails::CustomizeChildren::__anon9a6f6bea0202(TSharedPtr<IPropertyHandle>& BaseLODPropertyHandle)
```

Лямбда AST · строки 107–146

```
106 Захват лямбды — [LODIndex, &StructBuilder, &SkeletalMesh]
109 Если (LODIndex > 0)
111   Объявляет — bool AllowInline = SkeletalMesh && SkeletalMesh->HasMeshDescription(LODIndex);
113   Объявляет — IDetailPropertyRow& Row = StructBuilder.AddProperty(BaseLODPropertyHandle->AsShared());
115   Объявляет — TSharedPtr<SWidget> NameWidget;
116   Объявляет — TSharedPtr<SWidget> ValueWidget;
117   Объявляет — FDetailWidgetRow DefaultWidgetRow;
118   Вызывает Row.GetDefaultWidgets(NameWidget, ValueWidget, DefaultWidgetRow)
121   Операция — Row.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(DefaultWidgetRow.ValueWidget.MinWidth) .MaxDesiredWidth(DefaultWidgetRow.ValueWidget.MaxWidth) [ SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0) .MaxValue(FMath::Max(LODIndex - (AllowInline ? 0 : 1), 0)) .Value_Lambda([BaseLODPropertyHandle]() -> int32 { int32 Value = INDEX_NONE; BaseLODPropertyHandle->GetValue(Value); return Value; }) .OnValueChanged_Lambda([BaseLODPropertyHandle](int32 NewValue) { BaseLODPropertyHandle->SetValue(NewValue); }) ]
```

<a id="sym-1028969"></a>

## FSkeletalMeshReductionSettingsDetails::CustomizeChildren::__anon9a6f6bea0202::__anon9a6f6bea0302

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 135 · function

```
int32 FSkeletalMeshReductionSettingsDetails::CustomizeChildren::__anon9a6f6bea0202::__anon9a6f6bea0302()
```

Лямбда AST · строки 135–139

```
134 Захват лямбды — [BaseLODPropertyHandle]
136 Объявляет — int32 Value = INDEX_NONE;
137 Вызывает BaseLODPropertyHandle->GetValue(Value)
138 Возвращает Value
```

<a id="sym-1028970"></a>

## FSkeletalMeshReductionSettingsDetails::CustomizeChildren::__anon9a6f6bea0202::__anon9a6f6bea0402

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 141 · function

```
FSkeletalMeshReductionSettingsDetails::CustomizeChildren::__anon9a6f6bea0202::__anon9a6f6bea0402(int32 NewValue)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [BaseLODPropertyHandle]
142 Вызывает BaseLODPropertyHandle->SetValue(NewValue)
```

<a id="sym-1028971"></a>

## FSkeletalMeshReductionSettingsDetails::ConvertToPercentage

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 366 · function

```
float FSkeletalMeshReductionSettingsDetails::ConvertToPercentage(float Input) const
```

Возвращает результат FMath::Clamp с аргументами Input*100.f, 0.f, 100.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает FMath::Clamp(Input*100.f, 0.f, 100.f)
```

<a id="sym-1028972"></a>

## FSkeletalMeshReductionSettingsDetails::ConvertToDecimal

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 371 · function

```
float FSkeletalMeshReductionSettingsDetails::ConvertToDecimal(float Input) const
```

Возвращает результат FMath::Clamp с аргументами Input / 100.f, 0.f, 1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает FMath::Clamp(Input / 100.f, 0.f, 1.f)
```

<a id="sym-1028973"></a>

## FSkeletalMeshReductionSettingsDetails::GetNumTrianglesPercentage

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 376 · function

```
float FSkeletalMeshReductionSettingsDetails::GetNumTrianglesPercentage() const
```

AST · строки 376–385

```
378 Объявляет — float CurrentValue;
379 Если (NumTrianglesPercentagePropertyHandle->GetValue(CurrentValue) != FPropertyAccess::Fail)
381   Возвращает ConvertToPercentage(CurrentValue)
384 Возвращает 0.f
```

<a id="sym-1028974"></a>

## FSkeletalMeshReductionSettingsDetails::SetNumTrianglesPercentage

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 387 · function

```
void FSkeletalMeshReductionSettingsDetails::SetNumTrianglesPercentage(float Value)
```

AST · строки 387–391

```
389 Объявляет — float PropertyValue = ConvertToDecimal(Value);
390 Вызывает ensure(NumTrianglesPercentagePropertyHandle->SetValue(PropertyValue) != FPropertyAccess::Fail)
```

<a id="sym-1028975"></a>

## FSkeletalMeshReductionSettingsDetails::GetAccuracyPercentage

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 394 · function

```
float FSkeletalMeshReductionSettingsDetails::GetAccuracyPercentage() const
```

AST · строки 394–403

```
396 Объявляет — float CurrentValue;
397 Если (MaxDeviationPercentagePropertyHandle->GetValue(CurrentValue) != FPropertyAccess::Fail)
399   Возвращает ConvertToPercentage(1.f-CurrentValue)
402 Возвращает 0.f
```

<a id="sym-1028976"></a>

## FSkeletalMeshReductionSettingsDetails::SetAccuracyPercentage

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 404 · function

```
void FSkeletalMeshReductionSettingsDetails::SetAccuracyPercentage(float Value)
```

AST · строки 404–408

```
406 Объявляет — float PropertyValue = 1.f - ConvertToDecimal(Value);
407 Вызывает ensure(MaxDeviationPercentagePropertyHandle->SetValue(PropertyValue) != FPropertyAccess::Fail)
```

<a id="sym-1028977"></a>

## FSkeletalMeshReductionSettingsDetails::GetVisibiltyIfCurrentReductionMethodIsNot

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 410 · function

```
EVisibility FSkeletalMeshReductionSettingsDetails::GetVisibiltyIfCurrentReductionMethodIsNot(enum SkeletalMeshOptimizationType ReductionType) const
```

AST · строки 410–423

```
412 Объявляет — uint8 CurrentEnum;
413 Если (ReductionMethodPropertyHandle->GetValue(CurrentEnum) != FPropertyAccess::Fail)
415   Объявляет — enum SkeletalMeshOptimizationType CurrentReductionType = (SkeletalMeshOptimizationType)CurrentEnum;
416   Если (CurrentReductionType != ReductionType)
418     Возвращает EVisibility::Visible
422 Возвращает EVisibility::Hidden
```

<a id="sym-1028978"></a>

## FSkeletalMeshReductionSettingsDetails::ShowIfCurrentCriterionIs

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 425 · function

```
EVisibility FSkeletalMeshReductionSettingsDetails::ShowIfCurrentCriterionIs(TArray<SkeletalMeshTerminationCriterion> TerminationCriterionArray) const
```

AST · строки 425–438

```
427 Объявляет — uint8 CurrentEnum;
428 Если (TerminationCriterionPropertyHandle->GetValue(CurrentEnum) != FPropertyAccess::Fail)
430   Объявляет — enum SkeletalMeshTerminationCriterion CurrentReductionType = (SkeletalMeshTerminationCriterion)CurrentEnum;
431   Если (TerminationCriterionArray.Contains(CurrentReductionType))
433     Возвращает EVisibility::Visible
437 Возвращает EVisibility::Hidden
```

<a id="sym-1028979"></a>

## FSkeletalMeshReductionSettingsDetails::UseNativeLODTool

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 440 · function

```
bool FSkeletalMeshReductionSettingsDetails::UseNativeLODTool() const
```

AST · строки 440–445

```
443 Объявляет — bool bRequestNative = true;
444 Возвращает bRequestNative
```

<a id="sym-1028980"></a>

## FSkeletalMeshReductionSettingsDetails::GetVisibilityForThirdPartyTool

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.cpp, строка 447 · function

```
EVisibility FSkeletalMeshReductionSettingsDetails::GetVisibilityForThirdPartyTool() const
```

AST · строки 447–457

```
449 Объявляет — EVisibility VisiblityValue = EVisibility::Visible;
451 Если (UseNativeLODTool())
453   Записывает в VisiblityValue значение EVisibility::Hidden
456 Возвращает VisiblityValue
```

<a id="sym-1028981"></a>

## FSkeletalMeshReductionSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 19 · prototype

```
TSharedRef<IPropertyTypeCustomization> FSkeletalMeshReductionSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028963)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028982"></a>

## FSkeletalMeshReductionSettingsDetails::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 22 · prototype

```
void FSkeletalMeshReductionSettingsDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028964)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1028983"></a>

## FSkeletalMeshReductionSettingsDetails::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 23 · prototype

```
void FSkeletalMeshReductionSettingsDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028966)

<a id="sym-1028984"></a>

## FSkeletalMeshReductionSettingsDetails::ConvertToPercentage

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 26 · prototype

```
float FSkeletalMeshReductionSettingsDetails::ConvertToPercentage(float Input) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028971)

<a id="sym-1028985"></a>

## FSkeletalMeshReductionSettingsDetails::ConvertToDecimal

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 27 · prototype

```
float FSkeletalMeshReductionSettingsDetails::ConvertToDecimal(float Input) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028972)

<a id="sym-1028986"></a>

## FSkeletalMeshReductionSettingsDetails::GetNumTrianglesPercentage

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 34 · prototype

```
float FSkeletalMeshReductionSettingsDetails::GetNumTrianglesPercentage() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028973)

<a id="sym-1028987"></a>

## FSkeletalMeshReductionSettingsDetails::SetNumTrianglesPercentage

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 35 · prototype

```
void FSkeletalMeshReductionSettingsDetails::SetNumTrianglesPercentage(float Value)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028974)

<a id="sym-1028988"></a>

## FSkeletalMeshReductionSettingsDetails::GetAccuracyPercentage

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 37 · prototype

```
float FSkeletalMeshReductionSettingsDetails::GetAccuracyPercentage() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028975)

<a id="sym-1028989"></a>

## FSkeletalMeshReductionSettingsDetails::SetAccuracyPercentage

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 38 · prototype

```
void FSkeletalMeshReductionSettingsDetails::SetAccuracyPercentage(float Value)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028976)

<a id="sym-1028990"></a>

## FSkeletalMeshReductionSettingsDetails::GetVisibiltyIfCurrentReductionMethodIsNot

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 41 · prototype

```
EVisibility FSkeletalMeshReductionSettingsDetails::GetVisibiltyIfCurrentReductionMethodIsNot(SkeletalMeshOptimizationType ReductionType) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028977)

Комментарий исходника

```
Used the the thrid-party UI.
```

<a id="sym-1028991"></a>

## FSkeletalMeshReductionSettingsDetails::ShowIfCurrentCriterionIs

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 44 · prototype

```
EVisibility FSkeletalMeshReductionSettingsDetails::ShowIfCurrentCriterionIs(TArray<SkeletalMeshTerminationCriterion> TerminationCriterionArray) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028978)

Комментарий исходника

```
Used by the native tool UI.
```

<a id="sym-1028992"></a>

## FSkeletalMeshReductionSettingsDetails::UseNativeLODTool

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 47 · prototype

```
bool FSkeletalMeshReductionSettingsDetails::UseNativeLODTool() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028979)

Комментарий исходника

```
Detect usage of thirdparty vs native tool
```

<a id="sym-1028993"></a>

## FSkeletalMeshReductionSettingsDetails::UseNativeReductionTool

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 48 · prototype

```
bool FSkeletalMeshReductionSettingsDetails::UseNativeReductionTool() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028965)

<a id="sym-1028994"></a>

## FSkeletalMeshReductionSettingsDetails::GetVisibilityForThirdPartyTool

Source/Editor/DetailCustomizations/Private/SkeletalMeshReductionSettingsDetails.h, строка 54 · prototype

```
EVisibility FSkeletalMeshReductionSettingsDetails::GetVisibilityForThirdPartyTool() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028980)

Комментарий исходника

```
Used to hide parameters that only make sense for the third party tool.
@return EVisibility::Visible if we are using the simplygon tool, otherwise EVisibility::Hidden
```

<a id="sym-1028995"></a>

## FSkeletonDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkeletonDetails.cpp, строка 9 · function

```
TSharedRef<IDetailCustomization> FSkeletonDetails::MakeInstance()
```

AST · строки 9–12

```
11 Возвращает MakeShareable(new FSkeletonDetails())
```

<a id="sym-1028996"></a>

## FSkeletonDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkeletonDetails.cpp, строка 14 · function

```
void FSkeletonDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 14–17

```
16 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(USkeleton, BoneTree))
```

<a id="sym-1028997"></a>

## FSkeletonDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkeletonDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FSkeletonDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028995)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1028998"></a>

## FSkeletonDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkeletonDetails.h, строка 17 · prototype

```
void FSkeletonDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028996)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1028999"></a>

## FSkinnedMeshComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.cpp, строка 42 · function

```
TSharedRef<IDetailCustomization> FSkinnedMeshComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSkinnedMeshComponentDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает MakeShareable(new FSkinnedMeshComponentDetails)
```

<a id="sym-1029000"></a>

## FSkinnedMeshComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.cpp, строка 47 · function

```
void FSkinnedMeshComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 47–76

```
49 Вызывает DetailBuilder.EditCategory("Mesh", FText::GetEmpty(), ECategoryPriority::Important)
50 Объявляет — IDetailCategoryBuilder& PhysicsCategory = DetailBuilder.EditCategory("Physics", FText::GetEmpty(), ECategoryPriority::TypeSpecific);
51 Объявляет — IDetailCategoryBuilder& LODCategory = DetailBuilder.EditCategory("LOD", LOCTEXT("LODCategoryName", "Level of Detail"), ECategoryPriority::Default);
54 Объявляет — TSharedRef<IPropertyHandle> PhysicsAssetProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkinnedMeshComponent, PhysicsAssetOverride));
55 Если (PhysicsAssetProperty->IsValidHandle())
57   Вызывает PhysicsCategory.AddProperty(GET_MEMBER_NAME_CHECKED(USkinnedMeshComponent, PhysicsAssetOverride))
58   Вызывает CreateActuallyUsedPhysicsAssetWidget(PhysicsCategory.AddCustomRow( LOCTEXT("CurrentPhysicsAsset", "Currently used Physics Asset"), true), &DetailBuilder)
61 Объявляет — IDetailCategoryBuilder& SkinWeightCategory = DetailBuilder.EditCategory("SkinWeights", LOCTEXT("SkinWeightsLabel", "Skin Weights"), ECategoryPriority::Default);
63 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
64 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
67 Если (Objects.Num() == 1)
69   Если (USkinnedMeshComponent* Component = Cast<USkinnedMeshComponent>(Objects[0]))
71     Записывает в WeakSkinnedMeshComponent значение Component
72     Вызывает PopulateSkinWeightProfileNames()
73     Вызывает CreateSkinWeightProfileSelectionWidget(SkinWeightCategory)
```

