# Записи 201001–202000

[По модулям](README.md) · [Предыдущий том](symbols-0201.md) · [Следующий том](symbols-0203.md)

<a id="sym-201001"></a>

## Generator::Connect

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialExpressions.h, строка 393 · function

```
void Generator::Connect(T & Target,const FMaterialExpressionConnection & Connection)
```

AST · строки 393–399

```
395 Если (UMaterialExpression* Expression = Connection.GetExpressionAndUse())
397   Вызывает Target.Connect(Connection.GetExpressionOutputIndex(), Expression)
```

<a id="sym-201002"></a>

## Generator::NewMaterialExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialExpressions.h, строка 402 · function

```
T * Generator::NewMaterialExpression(UObject * Parent)
```

AST · строки 402–420

```
404 Вызывает check(Parent != nullptr)
406 Объявляет — T* Expression = NewObject<T>(Parent);
407 Записывает в Expression->MaterialExpressionGuid значение FGuid::NewGuid()
408 Записывает в Expression->bCollapsed значение true
410 Если (Parent->IsA<UMaterial>())
412   Вызывает Cast<UMaterial>(Parent)->GetExpressionCollection().AddExpression(Expression)
414 Иначе
414   Если (Parent->IsA<UMaterialFunction>())
416     Вызывает Cast<UMaterialFunction>(Parent)->GetExpressionCollection().AddExpression(Expression)
419 Возвращает Expression
```

<a id="sym-201003"></a>

## Generator::FMaterialTextureFactory::FMaterialTextureFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.cpp, строка 16 · function

```
Generator::FMaterialTextureFactory::FMaterialTextureFactory()
```

AST · строки 16–19

```
17 Инициализирует — : Factory(nullptr)
18 Пустое тело функции.
```

<a id="sym-201004"></a>

## Generator::FMaterialTextureFactory::CreateTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.cpp, строка 21 · function

```
UTexture2D * Generator::FMaterialTextureFactory::CreateTexture(UObject * ParentPackage,const Common::FTextureProperty & Property,FTextureSourcePtr & Source,EObjectFlags Flags,TArray<MDLImporterLogging::FLogMessage> * InLogMessages)
```

AST · строки 21–118

```
24 Объявляет — TFunction<void(const FString&)> LogWarning = [InLogMessages](const FString& Message) -> void { if (InLogMessages) { InLogMessages->Emplace(MDLImporterLogging::EMessageSeverity::Warning, TEXT("Texture creation failed: ") + Message); } };
32 Объявляет — FString TextureName = AssetPrefix + TEXT("_") + ObjectTools::SanitizeObjectName(FPaths::GetBaseFilename(Property.Path));
33 Если (TextureName == TEXT("_"))
35   Вызывает LogWarning(TEXT("Texture does not have a name"))
36   Возвращает nullptr
39 Если (!ensure(ParentPackage))
41   Вызывает LogWarning(TEXT("Invalid package for texture ") + Property.Path)
42   Возвращает nullptr
46 Вызывает Factory->SuppressImportOverwriteDialog()
47 Вызывает UpdateTextureFactorySettings(Factory, Property)
53 Объявляет — const FString PackagePath = FPaths::GetPath(ParentPackage->GetPathName()) / TextureName;
54 Объявляет — UPackage* Package = CreatePackage(*UPackageTools::SanitizePackageName(*PackagePath));
58 Объявляет — UObject* Asset = LoadObject<UObject>(Package, *TextureName, nullptr, LOAD_NoWarn);
59 Если (Asset)
61   Если (ensure((Asset->IsA<UTexture2D>())))
63     Возвращает Cast<UTexture2D>(Asset)
67   Объявляет — FString AssetName;
68   Объявляет — FString NewPackagePath;
69   Вызывает IAssetTools::Get().CreateUniqueAssetName(PackagePath, FString(), /*out*/ NewPackagePath, /*out*/ AssetName)
71   Записывает в TextureName значение AssetName
73   Вызывает Package->MarkAsGarbage()
74   Записывает в Package значение CreatePackage(*NewPackagePath)
79 Объявляет — UTexture2D* Texture = nullptr;
80 Объявляет — const FString Extension = FPaths::GetExtension(Property.Path);
81 Если (Extension == TEXT("png") || Extension == TEXT("jpg") || Extension == TEXT("jpeg"))
83   Объявляет — bool bOperationCanceled = false;
84   Записывает в Texture значение static_cast<UTexture2D*>(Factory->FactoryCreateFile(UTexture2D::StaticClass(), Package, *TextureName, Flags, Property.Path, TEXT("MDL"), nullptr, bOperationCanceled))
86   Вызывает Texture->AssetImportData->Update(Property.Path)
87   Вызывает FAssetRegistryModule::AssetCreated(Texture)
88   Вызывает Texture->MarkPackageDirty()
90 Иначе
92   Если (!ensure(Source))
94     Вызывает LogWarning(TEXT("Not supported texture format '") + FPaths::GetExtension(Property.Path) + TEXT("' for ") + Property.Path)
95     Возвращает nullptr
98   Если (!ensure(Source->GetWidth() > 4 && Source->GetHeight() > 4))
100     Вызывает LogWarning(TEXT("Not supported texture size for ") + Property.Path)
101     Возвращает nullptr
104   Записывает в Texture значение Factory->CreateTexture2D(Package, *TextureName, Flags)
105   Вызывает Texture->Source.Init(*Source)
106   Вызывает Texture->Source.Compress()
108   Операция — delete Source
109   Записывает в Source значение nullptr
112 Если (Texture)
114   Вызывает UpdateTextureSettings(Texture, Property, InLogMessages)
117 Возвращает Texture
```

<a id="sym-201005"></a>

## Generator::FMaterialTextureFactory::CreateTexture::__anonca35284b0102

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.cpp, строка 25 · function

```
void Generator::FMaterialTextureFactory::CreateTexture::__anonca35284b0102(const FString& Message)
```

Лямбда AST · строки 25–30

```
24 Захват лямбды — [InLogMessages]
26 Если (InLogMessages)
28   Вызывает InLogMessages->Emplace(MDLImporterLogging::EMessageSeverity::Warning, TEXT("Texture creation failed: ") + Message)
```

<a id="sym-201006"></a>

## Generator::FMaterialTextureFactory::UpdateTextureFactorySettings

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.cpp, строка 120 · function

```
void Generator::FMaterialTextureFactory::UpdateTextureFactorySettings(UTextureFactory * TextureFactory,const Common::FTextureProperty & Property)
```

AST · строки 120–130

```
123 Записывает в TextureFactory->bUseHashAsGuid значение true
124 Записывает в TextureFactory->MipGenSettings значение Property.MipGenSettings
125 Записывает в TextureFactory->NoAlpha значение Property.bCompressionNoAlpha
126 Записывает в TextureFactory->CompressionSettings значение Property.CompressionSettings
127 Записывает в TextureFactory->LODGroup значение Property.LODGroup
128 Записывает в TextureFactory->bFlipNormalMapGreenChannel значение Property.bFlipGreenChannel
129 Записывает в TextureFactory->ColorSpaceMode значение Property.bIsSRGB ? ETextureSourceColorSpace::SRGB : ETextureSourceColorSpace::Linear
```

<a id="sym-201007"></a>

## Generator::FMaterialTextureFactory::UpdateTextureSettings

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.cpp, строка 132 · function

```
void Generator::FMaterialTextureFactory::UpdateTextureSettings(UTexture2D * Texture,const Common::FTextureProperty & Property,TArray<MDLImporterLogging::FLogMessage> * LogMessages)
```

AST · строки 132–171

```
134 Объявляет — TextureMipGenSettings MipGenSettings = Property.MipGenSettings;
136 Если (!Texture->Source.AreAllBlocksPowerOfTwo())
138   Записывает в MipGenSettings значение TMGS_NoMipmaps
140   Если (LogMessages)
142     Вызывает LogMessages->Emplace( MDLImporterLogging::EMessageSeverity::Warning, FString::Printf(TEXT("Texture %s does not have power of two dimensions and therefore no mipmaps will be generated"), *Texture->GetName()))
149 Объявляет — const bool bIsSRGB = Texture->IsNormalMap() ? false : Property.bIsSRGB;
151 Объявляет — const bool bSettingsChanged = (Texture->MipGenSettings != MipGenSettings || Texture->CompressionNoAlpha != Property.bCompressionNoAlpha || Texture->CompressionSettings != Property.CompressionSettings || Texture->Filter != Property.Filter || Texture->AddressY != Property.Address || Texture->AddressX != Property.Address || Texture->SRGB != bIsSRGB || Texture->bFlipGreenChannel != Property.bFlipGreenChannel);
157 Если (bSettingsChanged)
159   Вызывает Texture->PreEditChange(nullptr)
160   Записывает в Texture->MipGenSettings значение MipGenSettings
161   Записывает в Texture->CompressionNoAlpha значение Property.bCompressionNoAlpha
162   Записывает в Texture->CompressionSettings значение Property.CompressionSettings
163   Записывает в Texture->Filter значение Property.Filter
164   Записывает в Texture->AddressY значение Property.Address
165   Записывает в Texture->AddressX значение Property.Address
166   Записывает в Texture->LODGroup значение Property.LODGroup
167   Записывает в Texture->SRGB значение bIsSRGB
168   Записывает в Texture->bFlipGreenChannel значение Property.bFlipGreenChannel
169   Вызывает Texture->PostEditChange()
```

<a id="sym-201008"></a>

## Generator::FMaterialTextureFactory::FMaterialTextureFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 21 · prototype

```
Generator::FMaterialTextureFactory::FMaterialTextureFactory()
```

[Разбор связанной реализации](symbols-0202.md#sym-201003)

<a id="sym-201009"></a>

## Generator::FMaterialTextureFactory::SetFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 23 · prototype

```
void Generator::FMaterialTextureFactory::SetFactory(UTextureFactory * Factory)
```

[Разбор связанной реализации](symbols-0202.md#sym-201017)

<a id="sym-201010"></a>

## Generator::FMaterialTextureFactory::SetDefaultProperties

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 24 · prototype

```
void Generator::FMaterialTextureFactory::SetDefaultProperties(const Common::FTextureProperty & Properties)
```

[Разбор связанной реализации](symbols-0202.md#sym-201018)

<a id="sym-201011"></a>

## Generator::FMaterialTextureFactory::SetAssetPrefix

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 25 · prototype

```
void Generator::FMaterialTextureFactory::SetAssetPrefix(const FString & Suffix)
```

[Разбор связанной реализации](symbols-0202.md#sym-201019)

<a id="sym-201012"></a>

## Generator::FMaterialTextureFactory::CreateTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 27 · prototype

```
UTexture2D * Generator::FMaterialTextureFactory::CreateTexture(UObject * ParentPackage,const Common::FTextureProperty & Property,FTextureSourcePtr & Source,EObjectFlags Flags,TArray<MDLImporterLogging::FLogMessage> * InLogMessages=nullptr)
```

[Разбор связанной реализации](symbols-0202.md#sym-201004)

<a id="sym-201013"></a>

## Generator::FMaterialTextureFactory::CreateTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 29 · prototype

```
UTexture2D * Generator::FMaterialTextureFactory::CreateTexture(UObject * ParentPackage,const Common::FTextureProperty & Property,EObjectFlags Flags,TArray<MDLImporterLogging::FLogMessage> * InLogMessages=nullptr)
```

[Разбор связанной реализации](symbols-0202.md#sym-201020)

<a id="sym-201014"></a>

## Generator::FMaterialTextureFactory::CreateTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 31 · prototype

```
UTexture2D * Generator::FMaterialTextureFactory::CreateTexture(UObject * ParentPackage,const FString & FilePath,EObjectFlags Flags,TArray<MDLImporterLogging::FLogMessage> * InLogMessages=nullptr)
```

[Разбор связанной реализации](symbols-0202.md#sym-201021)

<a id="sym-201015"></a>

## Generator::FMaterialTextureFactory::UpdateTextureFactorySettings

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 34 · prototype

```
void Generator::FMaterialTextureFactory::UpdateTextureFactorySettings(UTextureFactory * TextureFactory,const Common::FTextureProperty & Property)
```

[Разбор связанной реализации](symbols-0202.md#sym-201006)

<a id="sym-201016"></a>

## Generator::FMaterialTextureFactory::UpdateTextureSettings

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 35 · prototype

```
void Generator::FMaterialTextureFactory::UpdateTextureSettings(UTexture2D * Texture,const Common::FTextureProperty & Property,TArray<MDLImporterLogging::FLogMessage> * LogMessages=nullptr)
```

[Разбор связанной реализации](symbols-0202.md#sym-201007)

<a id="sym-201017"></a>

## Generator::FMaterialTextureFactory::SetFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 43 · function

```
void Generator::FMaterialTextureFactory::SetFactory(UTextureFactory * InFactory)
```

Выполняет присваивание Factory из InFactory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в Factory значение InFactory
```

<a id="sym-201018"></a>

## Generator::FMaterialTextureFactory::SetDefaultProperties

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 48 · function

```
void Generator::FMaterialTextureFactory::SetDefaultProperties(const Common::FTextureProperty & Properties)
```

Выполняет присваивание DefaultProperties из Properties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в DefaultProperties значение Properties
```

<a id="sym-201019"></a>

## Generator::FMaterialTextureFactory::SetAssetPrefix

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 53 · function

```
void Generator::FMaterialTextureFactory::SetAssetPrefix(const FString & Prefix)
```

Выполняет присваивание AssetPrefix из Prefix. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в AssetPrefix значение Prefix
```

<a id="sym-201020"></a>

## Generator::FMaterialTextureFactory::CreateTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 58 · function

```
UTexture2D * Generator::FMaterialTextureFactory::CreateTexture(UObject * ParentPackage,const Common::FTextureProperty & Property,EObjectFlags Flags,TArray<MDLImporterLogging::FLogMessage> * InLogMessages)
```

AST · строки 58–63

```
61 Объявляет — FTextureSourcePtr None = nullptr;
62 Возвращает CreateTexture(ParentPackage, Property, None, Flags, InLogMessages)
```

<a id="sym-201021"></a>

## Generator::FMaterialTextureFactory::CreateTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/MaterialTextureFactory.h, строка 65 · function

```
UTexture2D * Generator::FMaterialTextureFactory::CreateTexture(UObject * ParentPackage,const FString & FilePath,EObjectFlags Flags,TArray<MDLImporterLogging::FLogMessage> * InLogMessages)
```

AST · строки 65–72

```
68 Объявляет — Common::FTextureProperty Property = DefaultProperties;
69 Записывает в Property.Path значение FilePath
70 Объявляет — FTextureSourcePtr None = nullptr;
71 Возвращает CreateTexture(ParentPackage, Property, None, Flags, InLogMessages)
```

<a id="sym-201022"></a>

## Generator::__anon2445e71c0111::ImportColorParameter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 41 · function

```
UMaterialExpression * Generator::__anon2445e71c0111::ImportColorParameter(const FString & Name,const mi::neuraylib::IValue & Value,UObject * Parent)
```

AST · строки 41–48

```
43 Объявляет — auto Color = mi::base::make_handle(Value.get_interface<const mi::neuraylib::IValue_color>());
44 Возвращает NewMaterialExpressionVectorParameter(Parent, Name, FLinearColor(mi::base::make_handle(Color->get_value(0))->get_value(), mi::base::make_handle(Color->get_value(1))->get_value(), mi::base::make_handle(Color->get_value(2))->get_value()))
```

<a id="sym-201023"></a>

## Generator::__anon2445e71c0111::ImportVectorParameter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 50 · function

```
UMaterialExpression * Generator::__anon2445e71c0111::ImportVectorParameter(const FString & Name,const mi::neuraylib::IValue & Value,UObject * Parent)
```

AST · строки 50–74

```
52 Объявляет — auto Vector = mi::base::make_handle(Value.get_interface<const mi::neuraylib::IValue_vector>());
54 Объявляет — FLinearColor DefaultValue(EForceInit::ForceInitToZero);
55 Цикл — for (mi::Size Index = 0; Index < Vector->get_size(); Index++)
57   Объявляет — mi::base::Handle<const mi::neuraylib::IValue> ElementValue(Vector->get_value(Index));
58   Вызывает check(ElementValue->get_kind() == mi::neuraylib::IValue::VK_FLOAT)
59   Записывает в DefaultValue.Component(Index) значение ElementValue.get_interface<const mi::neuraylib::IValue_float>()->get_value()
61 Объявляет — UMaterialExpressionVectorParameter* Parameter = NewMaterialExpressionVectorParameter(Parent, Name, DefaultValue);
62 Выбор ветви — switch (Vector->get_size())
64   Ветка 2
65     Возвращает NewMaterialExpressionComponentMask(Parent, Parameter, 3)
66   Ветка 3
67     Возвращает Parameter
68   Ветка 4
69     Возвращает NewMaterialExpressionAppendVector(Parent, {Parameter, 0}, {Parameter, 4})
70   Ветка default
71     Вызывает check(false)
72     Возвращает nullptr
```

<a id="sym-201024"></a>

## Generator::__anon2445e71c0111::GetValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 77 · function

```
ReturnType Generator::__anon2445e71c0111::GetValue(const mi::neuraylib::IValue & Value)
```

AST · строки 77–81

```
79 Объявляет — auto Handle = mi::base::make_handle(Value.get_interface<const MdlType>());
80 Возвращает Handle->get_value()
```

<a id="sym-201025"></a>

## Generator::__anon2445e71c0111::GetExpressionConstant

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 84 · function

```
ReturnType Generator::__anon2445e71c0111::GetExpressionConstant(const mi::base::Handle<const mi::neuraylib::IExpression> & Expression)
```

AST · строки 84–92

```
86 Вызывает check(Expression->get_kind() == mi::neuraylib::IExpression::EK_CONSTANT)
88 Объявляет — mi::base::Handle<const mi::neuraylib::IValue> Value(Expression.get_interface<const mi::neuraylib::IExpression_constant>()->get_value());
89 Вызывает check(Value.get_interface<const MDLType>())
91 Возвращает Value.get_interface<const MDLType>()->get_value()
```

<a id="sym-201026"></a>

## Generator::__anon2445e71c0111::GetExpressionConstant

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 95 · function

```
TArray<ReturnType> Generator::__anon2445e71c0111::GetExpressionConstant(const mi::base::Handle<const mi::neuraylib::IExpression_list> & ExpressionList)
```

AST · строки 95–103

```
97 Объявляет — TArray<ReturnType> ReturnValues;
98 Цикл — for (mi::Size Index = 0, Size = ExpressionList->get_size(); Index < Size; Index++)
100   Вызывает ReturnValues.Add(GetExpressionConstant<ReturnType, MDLType>(mi::base::make_handle(ExpressionList->get_expression(Index))))
102 Возвращает ReturnValues
```

<a id="sym-201027"></a>

## Generator::__anon2445e71c0111::GetParameterExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 105 · function

```
UMaterialExpression * Generator::__anon2445e71c0111::GetParameterExpression(UMaterialExpression * Expression)
```

AST · строки 105–122

```
107 Если (Expression->IsA<UMaterialExpressionAppendVector>())
109   Объявляет — UMaterialExpressionAppendVector* AppendVector = Cast<UMaterialExpressionAppendVector>(Expression);
110   Вызывает check(AppendVector->A.Expression == AppendVector->B.Expression)
111   Возвращает AppendVector->A.Expression
113 Иначе
113   Если (Expression->IsA<UMaterialExpressionComponentMask>())
115     Возвращает GetParameterExpression(Cast<UMaterialExpressionComponentMask>(Expression)->Input.Expression)
117   Иначе
119     Вызывает check(Expression->IsA<UMaterialExpressionParameter>() || Expression->IsA<UMaterialExpressionTextureSampleParameter>())
120     Возвращает Expression
```

<a id="sym-201028"></a>

## Generator::__anon2445e71c0111::IsParameterIgnored

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 124 · function

```
bool Generator::__anon2445e71c0111::IsParameterIgnored(const FString & AnnotationName)
```

AST · строки 124–155

```
126 Возвращает (AnnotationName == TEXT("::alg::base::annotations::gamma_type(::tex::gamma_mode)")) || (AnnotationName == TEXT("::alg::base::annotations::sampler_usage(string,string)")) || (AnnotationName == TEXT("::alg::base::annotations::visible_by_default(bool)")) || (AnnotationName == TEXT("::anno::author(string)")) || (AnnotationName == TEXT("::anno::contributor(string)")) || (AnnotationName == TEXT("::anno::copyright_notice(string)")) || (AnnotationName == TEXT("::anno::create(int,int,int,string)")) || (AnnotationName == TEXT("::anno::dependency(string,int,int,int,string)")) || (AnnotationName == TEXT("::anno::deprecated()")) || (AnnotationName == TEXT("::anno::deprecated(string)")) || (AnnotationName == TEXT("::anno::hard_range(double2,double2)")) || (AnnotationName == TEXT("::anno::hard_range(double3,double3)")) || (AnnotationName == TEXT("::anno::hard_range(double4,double4)")) || (AnnotationName == TEXT("::anno::hard_range(float2,float2)")) || (AnnotationName == TEXT("::anno::hard_range(float3,float3)")) || (AnnotationName == TEXT("::anno::hard_range(float4,float4)")) || (AnnotationName == TEXT("::anno::hard_range(int2,int2)")) || (AnnotationName == TEXT("::anno::hard_range(int3,int3)")) || (AnnotationName == TEXT("::anno::hard_range(int4,int4)")) || (AnnotationName == TEXT("::anno::hidden()")) || (AnnotationName == TEXT("::anno::key_words(string[])")) || (AnnotationName == TEXT("::anno::modified(int,int,int,string)")) || (AnnotationName == TEXT("::anno::in_group(string,string)")) || (AnnotationName == TEXT("::anno:in_group(string,string,string)")) || (AnnotationName == TEXT("::anno::soft_range(double2,double2)")) || (AnnotationName == TEXT("::anno::soft_range(double3,double3)")) || (AnnotationName == TEXT("::anno::soft_range(double4,double4)")) || (AnnotationName == TEXT("::anno::soft_range(float2,float2)")) || (AnnotationName == TEXT("::anno::soft_range(float3,float3)")) || (AnnotationName == TEXT("::anno::soft_range(float4,float4)")) || (AnnotationName == TEXT("::anno::soft_range(int2,int2)")) || (AnnotationName == TEXT("::anno::soft_range(int3,int3)")) || (AnnotationName == TEXT("::anno::soft_range(int4,int4)")) || (AnnotationName == TEXT("::anno::unused()")) || (AnnotationName == TEXT("::anno::unused(string)")) || (AnnotationName == TEXT("::anno::version(int,int,int,string)")) || (AnnotationName == TEXT("::core_definitions::ui_position(int)")) || (AnnotationName == TEXT("::ifm::enableIf(string,string)")) || (AnnotationName == TEXT("::ifm::mayaName(string)")) || (AnnotationName == TEXT("::ifm::state(string)")) || (AnnotationName == TEXT("::ifm::uiProperty(string,string,string)")) || (AnnotationName == TEXT("::ifm::visibleIf(string,string)")) || (AnnotationName == TEXT("::mdl::Lw::ColourShader()")) || (AnnotationName == TEXT("::mdl::Lw::DisabledIfFalse(string[N])")) || (AnnotationName == TEXT("::mdl::Lw::DisabledIfTrue(string[N])")) || (AnnotationName == TEXT("::mdl::Lw::FloatShader()")) || (AnnotationName == TEXT("::mdl::Lw::MaxValue(float)")) || (AnnotationName == TEXT("::mdl::Lw::MinValue(float)")) || (AnnotationName == TEXT("::mdl::Lw::UserLevel(int)"))
```

<a id="sym-201029"></a>

## Generator::__anon2445e71c0111::ImportAnnotationBlock

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 157 · function

```
void Generator::__anon2445e71c0111::ImportAnnotationBlock(const mi::neuraylib::IAnnotation_block & AnnotationBlock,mi::neuraylib::IValue::Kind Kind,bool bUseDisplayName,UMaterialExpression * ParameterExpression,TMap<FString,TArray<UMaterialExpression * >> & NamedParameterExpressions,TArray<MDLImporterLogging::FLogMessage> & LogMessages)
```

AST · строки 157–267

```
164 Объявляет — bool bHasGroupAnnotation = false;
165 Объявляет — FString DisplayName;
166 Цикл — for (mi::Size AnnotationBlockIndex = 0; AnnotationBlockIndex < AnnotationBlock.get_size(); AnnotationBlockIndex++)
168   Объявляет — mi::base::Handle<const mi::neuraylib::IAnnotation> Annotation(AnnotationBlock.get_annotation(AnnotationBlockIndex));
170   Объявляет — const FString AnnotationName = ANSI_TO_TCHAR(Annotation->get_name());
171   Если (AnnotationName == TEXT("::anno::description(string)"))
173     Объявляет — TArray<FString> Descriptions = GetExpressionConstant<FString, mi::neuraylib::IValue_string>(mi::base::make_handle(Annotation->get_arguments()));
175     Вызывает check(Descriptions.Num() == 1)
176     Записывает в ParameterExpression->Desc значение Descriptions[0]
178   Иначе
178     Если (AnnotationName == TEXT("::anno::display_name(string)"))
180       Если (bUseDisplayName)
182         Объявляет — TArray<FString> DisplayNames = GetExpressionConstant<FString, mi::neuraylib::IValue_string>(mi::base::make_handle(Annotation->get_arguments()));
184         Вызывает check(DisplayNames.Num() == 1)
185         Записывает в DisplayName значение DisplayNames[0]
186         Вызывает ParameterExpression->SetParameterName(*DisplayName)
187         Вызывает NamedParameterExpressions.FindOrAdd(*DisplayName).Add(ParameterExpression)
190     Иначе
190       Если ((AnnotationName == TEXT("::anno::hard_range(double,double)")) || (AnnotationName == TEXT("::anno::soft_range(double,double)")))
193         Вызывает check(Kind == mi::neuraylib::IValue::VK_DOUBLE)
194         Вызывает check(ParameterExpression->IsA<UMaterialExpressionScalarParameter>())
195         Объявляет — TArray<double> Range = GetExpressionConstant<double, mi::neuraylib::IValue_double>(mi::base::make_handle(Annotation->get_arguments()));
197         Вызывает check(Range.Num() == 2)
198         Объявляет — UMaterialExpressionScalarParameter* ScalarParameter = Cast<UMaterialExpressionScalarParameter>(ParameterExpression);
199         Записывает в ScalarParameter->SliderMin значение Range[0]
200         Записывает в ScalarParameter->SliderMax значение Range[1]
202       Иначе
202         Если ((AnnotationName == TEXT("::anno::hard_range(float,float)")) || (AnnotationName == TEXT("::anno::soft_range(float,float)")))
204           Вызывает check(Kind == mi::neuraylib::IValue::VK_FLOAT)
205           Вызывает check(ParameterExpression->IsA<UMaterialExpressionScalarParameter>())
206           Объявляет — TArray<float> Range = GetExpressionConstant<float, mi::neuraylib::IValue_float>(mi::base::make_handle(Annotation->get_arguments()));
208           Вызывает check(Range.Num() == 2)
209           Объявляет — UMaterialExpressionScalarParameter* ScalarParameter = Cast<UMaterialExpressionScalarParameter>(ParameterExpression);
210           Записывает в ScalarParameter->SliderMin значение Range[0]
211           Записывает в ScalarParameter->SliderMax значение Range[1]
213         Иначе
213           Если ((AnnotationName == TEXT("::anno::hard_range(int,int)")) || (AnnotationName == TEXT("::anno::soft_range(int,int)")))
215             Вызывает check(ParameterExpression->IsA<UMaterialExpressionScalarParameter>())
216             Объявляет — TArray<float> Range;
217             Если (Kind == mi::neuraylib::IValue::VK_FLOAT)
219               Записывает в Range значение GetExpressionConstant<float, mi::neuraylib::IValue_float>(mi::base::make_handle(Annotation->get_arguments()))
221             Иначе
223               Вызывает check(Kind == mi::neuraylib::IValue::VK_INT)
224               Объявляет — TArray<int> IntRange = GetExpressionConstant<int, mi::neuraylib::IValue_int>(mi::base::make_handle(Annotation->get_arguments()));
226               Цикл — for (int32 I = 0; I < IntRange.Num(); I++)
228                 Вызывает Range.Add(IntRange[I])
231             Вызывает check(Range.Num() == 2)
232             Объявляет — UMaterialExpressionScalarParameter* ScalarParameter = Cast<UMaterialExpressionScalarParameter>(ParameterExpression);
233             Записывает в ScalarParameter->SliderMin значение Range[0]
234             Записывает в ScalarParameter->SliderMax значение Range[1]
236           Иначе
236             Если (AnnotationName == TEXT("::anno::in_group(string)"))
238               Записывает в bHasGroupAnnotation значение true
240               Объявляет — TArray<FString> InGroups = GetExpressionConstant<FString, mi::neuraylib::IValue_string>(mi::base::make_handle(Annotation->get_arguments()));
242               Вызывает check(InGroups.Num() == 1)
243               Вызывает SetMaterialExpressionGroup(InGroups[0], ParameterExpression)
245             Иначе
245               Если (AnnotationName.StartsWith(TEXT("::nvidia::core_definitions::dimension(")))
249               Иначе
251                 Вызывает LogMessages.Emplace(MDLImporterLogging::EMessageSeverity::Warning, TEXT("Parameter Ignored: ") + AnnotationName)
254 Записывает в DisplayName значение DisplayName.ToLower()
255 Если (DisplayName.Find(TEXT("texture tiling")) != INDEX_NONE || // DisplayName.Find(TEXT("texture repetition")) != INDEX_NONE || // DisplayName.Find(TEXT("texture scale")) != INDEX_NONE || // DisplayName.Find(TEXT("scaling factor")) != INDEX_NONE)
260   Вызывает SetMaterialExpressionGroup(TEXT("Other"), ParameterExpression)
261   Вызывает ParameterExpression->SetParameterName(TEXT("Tiling Factor"))
263 Иначе
263   Если (!bHasGroupAnnotation)
265     Вызывает SetMaterialExpressionGroup(TEXT("Main"), ParameterExpression)
```

<a id="sym-201030"></a>

## Generator::FParameterExpressionFactory::FParameterExpressionFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 270 · function

```
Generator::FParameterExpressionFactory::FParameterExpressionFactory()
```

AST · строки 270–273

```
271 Инициализирует — : TextureFactory(nullptr)
272 Пустое тело функции.
```

<a id="sym-201031"></a>

## Generator::FParameterExpressionFactory::CreateExpressions

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 275 · function

```
void Generator::FParameterExpressionFactory::CreateExpressions(mi::neuraylib::ITransaction & Transaction)
```

AST · строки 275–326

```
277 Вызывает check(CurrentMDLMaterial)
278 Вызывает check(CurrentMDLMaterialDefinition)
279 Вызывает check(TextureFactory)
281 Объявляет — mi::base::Handle<const mi::neuraylib::IAnnotation_list> AnnotationList(CurrentMDLMaterialDefinition->get_parameter_annotations());
283 Объявляет — mi::Size ParameterCount = CurrentMDLMaterial->get_parameter_count();
284 Вызывает Parameters.SetNum(CurrentMDLMaterial->get_parameter_count())
286 Объявляет — TMap<FString, TArray<UMaterialExpression*> > NamedParameterExpressions;
287 Цикл — for (mi::Size ParameterIndex = 0; ParameterIndex < Parameters.Num(); ParameterIndex++)
289   Объявляет — FMaterialExpressionConnectionList& CurrentParameter = Parameters[ParameterIndex];
290   Вызывает CurrentParameter.Reset()
292   Объявляет — const auto Handle = mi::base::make_handle(CurrentMDLMaterial->get_argument(ParameterIndex));
293   Объявляет — const FString Name = ANSI_TO_TCHAR(CurrentMDLMaterial->get_parameter_name(ParameterIndex));
294   Объявляет — const mi::neuraylib::IValue::Kind Kind = Handle->get_kind();
295   Вызывает ImportParameter(Name, *Handle, Transaction, CurrentParameter)
297   Если (CurrentParameter.Num() != 1)
298     Переходит к следующей итерации — continue;
301   Вызывает check(CurrentParameter[0].GetConnectionType() == EConnectionType::Expression)
302   Объявляет — UMaterialExpression* ParameterExpression = GetParameterExpression(CurrentParameter[0].GetExpressionAndMaybeUse());
304   Объявляет — mi::base::Handle<const mi::neuraylib::IAnnotation_block> AnnotationBlock( AnnotationList->get_annotation_block(CurrentMDLMaterial->get_parameter_name(ParameterIndex)));
306   Если (AnnotationBlock)
308     Вызывает ImportAnnotationBlock(*AnnotationBlock, Kind, true, ParameterExpression, NamedParameterExpressions, LogMessages)
310   Иначе
312     Вызывает SetMaterialExpressionGroup(TEXT("Main"), ParameterExpression)
316 Перебор — for (auto& Elem : NamedParameterExpressions)
318   Если (Elem.Value.Num() > 1)
320     Цикл — for (int32 i = 0; i < Elem.Value.Num(); i++)
322       Вызывает Elem.Value[i]->SetParameterName(*(Elem.Value[i]->GetParameterName().ToString() + TEXT(" ") + FString::FromInt(i + 1)))
```

<a id="sym-201032"></a>

## Generator::FParameterExpressionFactory::GetExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 328 · function

```
const FMaterialExpressionConnectionList & Generator::FParameterExpressionFactory::GetExpression(const mi::neuraylib::IExpression_parameter & MDLExpression)
```

Границы Ctags · строки 328–335

```
331 Объявляет — const mi::Size Index = MDLExpression.get_index();
332 Вызывает check(Index < Parameters.Num())
333 Вызывает Parameters[Index].SetIsUsed()
334 Возвращает Parameters[Index]
```

<a id="sym-201033"></a>

## Generator::FParameterExpressionFactory::ImportParameter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 337 · function

```
void Generator::FParameterExpressionFactory::ImportParameter(const FString & Name,const mi::neuraylib::IValue & Value,mi::neuraylib::ITransaction & Transaction,FMaterialExpressionConnectionList & Parameter)
```

AST · строки 337–443

```
340 Объявляет — mi::base::Handle<const mi::neuraylib::IType> Type(Value.get_type());
341 Объявляет — const mi::neuraylib::IValue::Kind Kind = Value.get_kind();
342 Выбор ветви — switch (Kind)
344   Ветка mi::neuraylib::IValue::VK_BOOL
345     Вызывает Parameter.Add(NewMaterialExpressionStaticBoolParameter(CurrentMaterial, Name, GetValue<mi::neuraylib::IValue_bool, bool>(Value)))
346     Выходит из ближайшего цикла или switch — break;
347   Ветка mi::neuraylib::IValue::VK_INT
348     Вызывает Parameter.Add(NewMaterialExpressionScalarParameter(CurrentMaterial, Name, GetValue<mi::neuraylib::IValue_int, int>(Value)))
349     Выходит из ближайшего цикла или switch — break;
350   Ветка mi::neuraylib::IValue::VK_ENUM
351     Вызывает Parameter.Add(NewMaterialExpressionScalarParameter(CurrentMaterial, Name, GetValue<mi::neuraylib::IValue_enum, int>(Value)))
352     Выходит из ближайшего цикла или switch — break;
353   Ветка mi::neuraylib::IValue::VK_STRING
354     Выходит из ближайшего цикла или switch — break;
355   Ветка mi::neuraylib::IValue::VK_FLOAT
356     Вызывает Parameter.Add(NewMaterialExpressionScalarParameter(CurrentMaterial, Name, GetValue<mi::neuraylib::IValue_float, float>(Value)))
357     Выходит из ближайшего цикла или switch — break;
358   Ветка mi::neuraylib::IValue::VK_DOUBLE
359     Вызывает Parameter.Add(NewMaterialExpressionScalarParameter(CurrentMaterial, Name, GetValue<mi::neuraylib::IValue_double, double>(Value)))
360     Выходит из ближайшего цикла или switch — break;
361   Ветка mi::neuraylib::IValue::VK_VECTOR
362     Вызывает Parameter.Add(ImportVectorParameter(Name, Value, CurrentMaterial))
363     Выходит из ближайшего цикла или switch — break;
364   Ветка mi::neuraylib::IValue::VK_MATRIX
366     Объявляет — auto MatrixValue = mi::base::make_handle(Value.get_interface<const mi::neuraylib::IValue_matrix>());
367     Цикл — for (mi::Size Index = 0; Index < MatrixValue->get_size(); Index++)
369       Объявляет — auto Handle = mi::base::make_handle(MatrixValue->get_value(Index));
370       Вызывает ImportParameter(Name + TEXT("_") + FString::FromInt(Index), *Handle, Transaction, Parameter)
373     Выходит из ближайшего цикла или switch — break;
374   Ветка mi::neuraylib::IValue::VK_COLOR
375     Вызывает Parameter.Add(ImportColorParameter(Name, Value, CurrentMaterial))
376     Выходит из ближайшего цикла или switch — break;
377   Ветка mi::neuraylib::IValue::VK_ARRAY
379     Объявляет — auto ArrayValue = mi::base::make_handle(Value.get_interface<const mi::neuraylib::IValue_array>());
380     Цикл — for (mi::Size Index = 0; Index < ArrayValue->get_size(); Index++)
382       Объявляет — auto Handle = mi::base::make_handle(ArrayValue->get_value(Index));
383       Вызывает ImportParameter(Name + TEXT("_") + FString::FromInt(Index), *Handle, Transaction, Parameter)
386     Выходит из ближайшего цикла или switch — break;
387   Ветка mi::neuraylib::IValue::VK_STRUCT
389     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_struct> StructValue(Value.get_interface<const mi::neuraylib::IValue_struct>());
390     Цикл — for (mi::Size Index = 0; Index < StructValue->get_size(); Index++)
392       Объявляет — auto Handle = mi::base::make_handle(StructValue->get_value(Index));
393       Вызывает ImportParameter(Name + TEXT("_") + mi::base::make_handle(StructValue->get_type())->get_field_name(Index), *Handle, Transaction, Parameter)
397     Выходит из ближайшего цикла или switch — break;
398   Ветка mi::neuraylib::IValue::VK_INVALID_DF
399     Вызывает Parameter.Add(NewMaterialExpressionMakeMaterialAttributes(CurrentMaterial))
400     Выходит из ближайшего цикла или switch — break;
401   Ветка mi::neuraylib::IValue::VK_TEXTURE
403     Объявляет — auto Handle = mi::base::make_handle(Value.get_interface<const mi::neuraylib::IValue_texture>());
404     Объявляет — const mi::base::Handle<const mi::neuraylib::ITexture> MDLTexture(Transaction.access<mi::neuraylib::ITexture>(Handle->get_value()));
406     Объявляет — UTexture2D* Texture = nullptr;
408     Если (MDLTexture)
410       Объявляет — Common::FTextureProperty Property;
411       Записывает в Property.Path значение Mdl::Util::GetTextureFileName(MDLTexture.get())
412       Объявляет — float Gamma = MDLTexture->get_effective_gamma(0, 0);
413       Записывает в Property.bIsSRGB значение Gamma != 1.0
414       Если (!FPaths::GetExtension(Property.Path).IsEmpty())
416         Записывает в Texture значение TextureFactory->CreateTexture(CurrentMaterial->GetOuter(), Property, CurrentMaterial->GetFlags(), &LogMessages)
420     Вызывает Parameter.Add(NewMaterialExpressionTextureObjectParameter(CurrentMaterial, Name, Texture))
422     Выходит из ближайшего цикла или switch — break;
423   Ветка mi::neuraylib::IValue::VK_LIGHT_PROFILE
425     Объявляет — auto Handle = mi::base::make_handle(Value.get_interface<const mi::neuraylib::IValue_light_profile>());
427     Вызывает LogMessages.Emplace(MDLImporterLogging::EMessageSeverity::Warning, TEXT("Light profiles aren't supported."))
430     Вызывает check(Handle->get_value() == nullptr)
432     Выходит из ближайшего цикла или switch — break;
433   Ветка mi::neuraylib::IValue::VK_BSDF_MEASUREMENT
435     Объявляет — auto Handle = mi::base::make_handle(Value.get_interface<const mi::neuraylib::IValue_bsdf_measurement>());
437     Вызывает LogMessages.Emplace(MDLImporterLogging::EMessageSeverity::Error, TEXT("Measured BSDF or BTF textures aren't supported."))
439     Выходит из ближайшего цикла или switch — break;
440   Ветка default
441     Вызывает check(false)
```

<a id="sym-201034"></a>

## Generator::FParameterExpressionFactory::Cleanup

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 445 · function

```
void Generator::FParameterExpressionFactory::Cleanup()
```

Передаёт управление FBaseExpressionFactory::Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 445–448

```
447 Вызывает FBaseExpressionFactory::Cleanup()
```

<a id="sym-201035"></a>

## Generator::FParameterExpressionFactory::CleanupMaterialExpressions

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.cpp, строка 450 · function

```
void Generator::FParameterExpressionFactory::CleanupMaterialExpressions()
```

AST · строки 450–466

```
452 Перебор — for (FMaterialExpressionConnectionList& Parameter : Parameters)
454   Если (!Parameter.IsUsed())
456     Перебор — for (FMaterialExpressionConnection& Connection : Parameter.Connections)
458       Если (Connection.GetConnectionType() == EConnectionType::Expression)
460         Вызывает CurrentMaterial->GetExpressionCollection().RemoveExpression(Connection.GetExpressionUnused())
461         Вызывает Connection.DestroyExpression()
```

<a id="sym-201036"></a>

## Generator::FParameterExpressionFactory::FParameterExpressionFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.h, строка 26 · prototype

```
Generator::FParameterExpressionFactory::FParameterExpressionFactory()
```

[Разбор связанной реализации](symbols-0202.md#sym-201030)

<a id="sym-201037"></a>

## Generator::FParameterExpressionFactory::SetTextureFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.h, строка 28 · prototype

```
void Generator::FParameterExpressionFactory::SetTextureFactory(FMaterialTextureFactory * Factory)
```

[Разбор связанной реализации](symbols-0202.md#sym-201043)

<a id="sym-201038"></a>

## Generator::FParameterExpressionFactory::CreateExpressions

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.h, строка 30 · prototype

```
void Generator::FParameterExpressionFactory::CreateExpressions(mi::neuraylib::ITransaction & Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201031)

<a id="sym-201039"></a>

## Generator::FParameterExpressionFactory::GetExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.h, строка 32 · prototype

```
const FMaterialExpressionConnectionList & Generator::FParameterExpressionFactory::GetExpression(const mi::neuraylib::IExpression_parameter & MDLExpression)
```

[Разбор связанной реализации](symbols-0202.md#sym-201032)

<a id="sym-201040"></a>

## Generator::FParameterExpressionFactory::Cleanup

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.h, строка 34 · prototype

```
void Generator::FParameterExpressionFactory::Cleanup()
```

[Разбор связанной реализации](symbols-0202.md#sym-201034)

<a id="sym-201041"></a>

## Generator::FParameterExpressionFactory::CleanupMaterialExpressions

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.h, строка 36 · prototype

```
void Generator::FParameterExpressionFactory::CleanupMaterialExpressions()
```

[Разбор связанной реализации](symbols-0202.md#sym-201035)

<a id="sym-201042"></a>

## Generator::FParameterExpressionFactory::ImportParameter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.h, строка 38 · prototype

```
void Generator::FParameterExpressionFactory::ImportParameter(const FString & Name,const mi::neuraylib::IValue & Value,mi::neuraylib::ITransaction & Transaction,FMaterialExpressionConnectionList & Parameter)
```

[Разбор связанной реализации](symbols-0202.md#sym-201033)

<a id="sym-201043"></a>

## Generator::FParameterExpressionFactory::SetTextureFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/generator/ParameterExpressionFactory.h, строка 46 · function

```
void Generator::FParameterExpressionFactory::SetTextureFactory(FMaterialTextureFactory * Factory)
```

Выполняет присваивание TextureFactory из Factory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в TextureFactory значение Factory
```

<a id="sym-201044"></a>

## Mat::__anon698046790111::ExpressionMakeFLoat2

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/BakedMaterialFactory.cpp, строка 17 · function

```
UMaterialExpression * Mat::__anon698046790111::ExpressionMakeFLoat2(UMaterialExpression * Expression,Generator::FFunctionLoader & FunctionLoader,UMaterial & Material,int Index1=0,int Index2=0)
```

AST · строки 17–27

```
22 Объявляет — Generator::FMaterialExpressionConnectionList Inputs;
23 Вызывает Inputs.Emplace(Expression, Index1)
24 Вызывает Inputs.Emplace(Expression, Index2)
25 Объявляет — UMaterialFunction* MakeFloat = &FunctionLoader.Get(Generator::ECommonFunction::MakeFloat2);
26 Возвращает Generator::NewMaterialExpressionFunctionCall(&Material, MakeFloat, Inputs)
```

<a id="sym-201045"></a>

## Mat::__anon698046790111::ExpressionMakeFLoat2

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/BakedMaterialFactory.cpp, строка 29 · function

```
UMaterialExpression * Mat::__anon698046790111::ExpressionMakeFLoat2(UMaterialExpression * ExpressionX,UMaterialExpression * ExpressionY,Generator::FFunctionLoader & FunctionLoader,UMaterial & Material)
```

AST · строки 29–38

```
33 Объявляет — Generator::FMaterialExpressionConnectionList Inputs;
34 Вызывает Inputs.Emplace(ExpressionX, 0)
35 Вызывает Inputs.Emplace(ExpressionY, 0)
36 Объявляет — UMaterialFunction* MakeFloat = &FunctionLoader.Get(Generator::ECommonFunction::MakeFloat2);
37 Возвращает Generator::NewMaterialExpressionFunctionCall(&Material, MakeFloat, Inputs)
```

<a id="sym-201046"></a>

## Mat::__anon698046790111::ExpressionMakeFLoat3

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/BakedMaterialFactory.cpp, строка 40 · function

```
UMaterialExpression * Mat::__anon698046790111::ExpressionMakeFLoat3(UMaterialExpression * Expression,Generator::FFunctionLoader & FunctionLoader,UMaterial & Material)
```

AST · строки 40–48

```
42 Объявляет — Generator::FMaterialExpressionConnectionList Inputs;
43 Вызывает Inputs.Emplace(Expression, 0)
44 Вызывает Inputs.Emplace(Expression, 0)
45 Вызывает Inputs.Emplace(Expression, 0)
46 Объявляет — UMaterialFunction* MakeFloat = &FunctionLoader.Get(Generator::ECommonFunction::MakeFloat3);
47 Возвращает Generator::NewMaterialExpressionFunctionCall(&Material, MakeFloat, Inputs)
```

<a id="sym-201047"></a>

## Mat::FBakedMaterialFactory::FBakedMaterialFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/BakedMaterialFactory.cpp, строка 51 · function

```
Mat::FBakedMaterialFactory::FBakedMaterialFactory(Generator::FFunctionLoader & FunctionLoader)
```

AST · строки 51–54

```
52 Инициализирует — : FunctionLoader(FunctionLoader)
53 Пустое тело функции.
```

<a id="sym-201048"></a>

## Mat::FBakedMaterialFactory::Create

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/BakedMaterialFactory.cpp, строка 56 · function

```
void Mat::FBakedMaterialFactory::Create(const Mdl::FMaterial & MdlMaterial,const Mat::FParameterMap & Parameters,UMaterial & Material) const
```

AST · строки 56–148

```
58 Объявляет — UMaterialEditorOnlyData& MaterialEditorOnly = *Material.GetEditorOnlyData();
61 Объявляет — UMaterialExpressionClearCoatNormalCustomOutput* UnderClearCoat = nullptr;
63 Объявляет — const TObjectPtr<UMaterialExpression>* Found = Material.GetExpressions().FindByPredicate( [](const UMaterialExpression* Expr) { return Expr->IsA<UMaterialExpressionClearCoatNormalCustomOutput>(); });
65 Если (Found)
66   Записывает в UnderClearCoat значение Cast<UMaterialExpressionClearCoatNormalCustomOutput>(*Found)
67 Операция — ;
69 Объявляет — UMaterialExpression* Tiling = nullptr;
71 Объявляет — EMaterialParameter Maps[] = { EMaterialParameter::BaseColorMap, EMaterialParameter::ClearCoatNormalMap, EMaterialParameter::ClearCoatRoughnessMap, EMaterialParameter::ClearCoatWeightMap, EMaterialParameter::DisplacementMap, EMaterialParameter::EmissionColorMap, EMaterialParameter::MetallicMap, EMaterialParameter::NormalMap, EMaterialParameter::RoughnessMap, EMaterialParameter::SpecularMap, EMaterialParameter::SubSurfaceColorMap};
76 Перебор — for (EMaterialParameter MapType : Maps)
78   Если (Parameters.Contains(MapType))
80     Записывает в Tiling значение GetTilingParameter(FunctionLoader, Material)
81     Выходит из ближайшего цикла или switch — break;
84 Если (Tiling)
85   Вызывает Generator::SetMaterialExpressionGroup(TEXT("Other"), Tiling)
88 Объявляет — Mat::FMapConnecter MapConnecter(Parameters, FunctionLoader, Tiling, Material);
91 Вызывает MapConnecter.ConnectParameterMap(MaterialEditorOnly.BaseColor, TEXT("Color"), EMaterialParameter::BaseColor)
94 Вызывает MapConnecter.ConnectParameterMap(MaterialEditorOnly.Metallic, TEXT("BRDF"), EMaterialParameter::Metallic, false)
95 Вызывает MapConnecter.ConnectParameterMap(MaterialEditorOnly.Specular, TEXT("BRDF"), EMaterialParameter::Specular, false)
96 Вызывает MapConnecter.ConnectParameterMap(MaterialEditorOnly.Roughness, TEXT("BRDF"), EMaterialParameter::Roughness, false)
99 Если (UnderClearCoat)
101   Вызывает check(Material.GetShadingModels().HasShadingModel(EMaterialShadingModel::MSM_ClearCoat))
102   Вызывает MapConnecter.ConnectParameterMap(MaterialEditorOnly.ClearCoat, TEXT("Clear Coat"), EMaterialParameter::ClearCoatWeight, false)
103   Вызывает MapConnecter.ConnectParameterMap(MaterialEditorOnly.ClearCoatRoughness, TEXT("Clear Coat"), EMaterialParameter::ClearCoatRoughness, false)
105   Вызывает MapConnecter.ConnectNormalMap(MaterialEditorOnly.Normal, TEXT("Clear Coat"), EMaterialParameter::ClearCoatNormalMap)
106   Вызывает MapConnecter.ConnectNormalMap(UnderClearCoat->Input, TEXT("Normal"), EMaterialParameter::NormalMap)
108 Иначе
110   Вызывает MapConnecter.ConnectNormalMap(MaterialEditorOnly.Normal, TEXT("Normal"), EMaterialParameter::NormalMap)
112   Вызывает MapConnecter.DeleteExpressionMap(EMaterialParameter::ClearCoatWeight)
113   Вызывает MapConnecter.DeleteExpressionMap(EMaterialParameter::ClearCoatRoughness)
114   Вызывает MapConnecter.DeleteExpression(EMaterialParameter::ClearCoatNormalMap)
115   Вызывает MapConnecter.DeleteExpression(EMaterialParameter::ClearCoatNormalStrength)
119 Если (Material.GetShadingModels().HasShadingModel(EMaterialShadingModel::MSM_Subsurface))
120   Вызывает MapConnecter.ConnectParameterMap(MaterialEditorOnly.SubsurfaceColor, TEXT("Color"), EMaterialParameter::SubSurfaceColor)
121 Иначе
122   Вызывает MapConnecter.DeleteExpressionMap(EMaterialParameter::SubSurfaceColor)
125 Если (Parameters.Contains(EMaterialParameter::EmissionColorMap))
127   Объявляет — UMaterialExpression* StrengthParameter = ExpressionMakeFLoat3(Parameters[EMaterialParameter::EmissionStrength], FunctionLoader, Material);
128   Вызывает MapConnecter.ConnectParameterMap(MaterialEditorOnly.EmissiveColor, TEXT("Emission"), EMaterialParameter::EmissionColor, true, StrengthParameter)
130 Иначе
130   Если (Parameters.Contains(EMaterialParameter::EmissionColor))
132     Объявляет — UMaterialExpression* ColorParameter = Parameters[EMaterialParameter::EmissionColor];
133     Объявляет — UMaterialExpression* StrengthParameter = Parameters[EMaterialParameter::EmissionStrength];
135     Вызывает Generator::Connect(MaterialEditorOnly.EmissiveColor, Generator::NewMaterialExpressionMultiply(&Material, {ColorParameter, StrengthParameter}))
136     Вызывает Generator::SetMaterialExpressionGroup(TEXT("Emission"), ColorParameter)
137     Вызывает Generator::SetMaterialExpressionGroup(TEXT("Emission"), StrengthParameter)
139   Иначе
141     Вызывает MapConnecter.DeleteExpression(EMaterialParameter::EmissionStrength)
145 Вызывает MapConnecter.DeleteExpressionMap(EMaterialParameter::Opacity)
146 Вызывает MapConnecter.DeleteExpression(EMaterialParameter::IOR)
147 Вызывает MapConnecter.DeleteExpression(EMaterialParameter::AbsorptionColor)
```

<a id="sym-201049"></a>

## Mat::FBakedMaterialFactory::Create::__anon698046790202

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/BakedMaterialFactory.cpp, строка 64 · function

```
Mat::FBakedMaterialFactory::Create::__anon698046790202(const UMaterialExpression* Expr)
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — []
64 Возвращает Expr->IsA<UMaterialExpressionClearCoatNormalCustomOutput>()
```

<a id="sym-201050"></a>

## Mat::FBakedMaterialFactory::GetTilingParameter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/BakedMaterialFactory.cpp, строка 150 · function

```
UMaterialExpression * Mat::FBakedMaterialFactory::GetTilingParameter(Generator::FFunctionLoader & FunctionLoader,UMaterial & Material)
```

AST · строки 150–241

```
152 Объявляет — FString Name;
154 Объявляет — const TObjectPtr<UMaterialExpression>* Found = Material.GetExpressions().FindByPredicate( [&Name](UMaterialExpression* Expression) // { if (UMaterialExpressionScalarParameter* ScalarParameter = Cast<UMaterialExpressionScalarParameter>(Expression)) { Name = ScalarParameter->ParameterName.ToString().ToLower(); } else if (UMaterialExpressionVectorParameter* VectorParameter = Cast<UMaterialExpressionVectorParameter>(Expression)) { Name = VectorParameter->ParameterName.ToString().ToLower(); } else Name.Empty(); return Name.Find(TEXT("Tiling Factor")) != INDEX_NONE; });
171 Объявляет — const TObjectPtr<UMaterialExpression>* FoundU = Material.GetExpressions().FindByPredicate( [&Name](UMaterialExpression* Expression) // { if (UMaterialExpressionScalarParameter* ScalarParameter = Cast<UMaterialExpressionScalarParameter>(Expression)) { Name = ScalarParameter->ParameterName.ToString().ToLower(); } else if (UMaterialExpressionVectorParameter* VectorParameter = Cast<UMaterialExpressionVectorParameter>(Expression)) { Name = VectorParameter->ParameterName.ToString().ToLower(); } else Name.Empty(); return Name.Find(TEXT("U Tiling")) != INDEX_NONE; });
188 Объявляет — const TObjectPtr<UMaterialExpression>* FoundV = Material.GetExpressions().FindByPredicate( [&Name](UMaterialExpression* Expression) // { if (UMaterialExpressionScalarParameter* ScalarParameter = Cast<UMaterialExpressionScalarParameter>(Expression)) { Name = ScalarParameter->ParameterName.ToString().ToLower(); } else if (UMaterialExpressionVectorParameter* VectorParameter = Cast<UMaterialExpressionVectorParameter>(Expression)) { Name = VectorParameter->ParameterName.ToString().ToLower(); } else Name.Empty(); return Name.Find(TEXT("V Tiling")) != INDEX_NONE; });
205 Объявляет — UMaterialExpression* Result = NULL;
207 Если (FoundU && FoundV)
209   Записывает в Result значение ExpressionMakeFLoat2(*FoundU, *FoundV, FunctionLoader, Material)
212 Если (Found)
214   Объявляет — UMaterialExpression* Expression = *Found;
215   Вызывает check(Expression)
216   Объявляет — UMaterialExpression* TilingFactorFloat2;
217   Если (Expression->IsA<UMaterialExpressionScalarParameter>())
218     Записывает в TilingFactorFloat2 значение ExpressionMakeFLoat2(Expression, FunctionLoader, Material)
219   Иначе
220     Записывает в TilingFactorFloat2 значение ExpressionMakeFLoat2(Expression, FunctionLoader, Material, 0, 1)
222   Если (!Result)
224     Записывает в Result значение TilingFactorFloat2
226   Иначе
228     Записывает в Result значение Generator::NewMaterialExpressionMultiply(&Material, TilingFactorFloat2, Result)
233 Если (!Result)
235   Объявляет — UMaterialExpression* Tiling = Generator::NewMaterialExpressionScalarParameter(&Material, TEXT("Tiling Factor"), 1.f);
236   Вызывает Generator::SetMaterialExpressionGroup(TEXT("Other"), Tiling)
237   Записывает в Result значение ExpressionMakeFLoat2(Tiling, FunctionLoader, Material)
240 Возвращает Result
```

<a id="sym-201051"></a>

## Mat::FBakedMaterialFactory::GetTilingParameter::__anon698046790302

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/BakedMaterialFactory.cpp, строка 156 · function

```
Mat::FBakedMaterialFactory::GetTilingParameter::__anon698046790302(UMaterialExpression* Expression)
```

Лямбда AST · строки 156–169

```
155 Захват лямбды — [&Name]
157 Если (UMaterialExpressionScalarParameter* ScalarParameter = Cast<UMaterialExpressionScalarParameter>(Expression))
159   Записывает в Name значение ScalarParameter->ParameterName.ToString().ToLower()
161 Иначе
161   Если (UMaterialExpressionVectorParameter* VectorParameter = Cast<UMaterialExpressionVectorParameter>(Expression))
163     Записывает в Name значение VectorParameter->ParameterName.ToString().ToLower()
165   Иначе
166     Вызывает Name.Empty()
168 Возвращает Name.Find(TEXT("Tiling Factor")) != INDEX_NONE
```

<a id="sym-201052"></a>

## Mat::FBakedMaterialFactory::GetTilingParameter::__anon698046790402

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/BakedMaterialFactory.cpp, строка 173 · function

```
Mat::FBakedMaterialFactory::GetTilingParameter::__anon698046790402(UMaterialExpression* Expression)
```

Лямбда AST · строки 173–186

```
172 Захват лямбды — [&Name]
174 Если (UMaterialExpressionScalarParameter* ScalarParameter = Cast<UMaterialExpressionScalarParameter>(Expression))
176   Записывает в Name значение ScalarParameter->ParameterName.ToString().ToLower()
178 Иначе
178   Если (UMaterialExpressionVectorParameter* VectorParameter = Cast<UMaterialExpressionVectorParameter>(Expression))
180     Записывает в Name значение VectorParameter->ParameterName.ToString().ToLower()
182   Иначе
183     Вызывает Name.Empty()
185 Возвращает Name.Find(TEXT("U Tiling")) != INDEX_NONE
```

<a id="sym-201053"></a>

## Mat::FBakedMaterialFactory::GetTilingParameter::__anon698046790502

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/BakedMaterialFactory.cpp, строка 190 · function

```
Mat::FBakedMaterialFactory::GetTilingParameter::__anon698046790502(UMaterialExpression* Expression)
```

Лямбда AST · строки 190–203

```
189 Захват лямбды — [&Name]
191 Если (UMaterialExpressionScalarParameter* ScalarParameter = Cast<UMaterialExpressionScalarParameter>(Expression))
193   Записывает в Name значение ScalarParameter->ParameterName.ToString().ToLower()
195 Иначе
195   Если (UMaterialExpressionVectorParameter* VectorParameter = Cast<UMaterialExpressionVectorParameter>(Expression))
197     Записывает в Name значение VectorParameter->ParameterName.ToString().ToLower()
199   Иначе
200     Вызывает Name.Empty()
202 Возвращает Name.Find(TEXT("V Tiling")) != INDEX_NONE
```

<a id="sym-201054"></a>

## Mat::FBakedMaterialFactory::FBakedMaterialFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/BakedMaterialFactory.h, строка 17 · prototype

```
Mat::FBakedMaterialFactory::FBakedMaterialFactory(Generator::FFunctionLoader & FunctionLoader)
```

[Разбор связанной реализации](symbols-0202.md#sym-201047)

<a id="sym-201055"></a>

## Mat::FBakedMaterialFactory::Create

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/BakedMaterialFactory.h, строка 19 · prototype

```
void Mat::FBakedMaterialFactory::Create(const Mdl::FMaterial & MdlMaterial,const Mat::FParameterMap & Parameters,UMaterial & Material) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201048)

<a id="sym-201056"></a>

## Mat::FBakedMaterialFactory::GetTilingParameter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/BakedMaterialFactory.h, строка 21 · prototype

```
UMaterialExpression * Mat::FBakedMaterialFactory::GetTilingParameter(Generator::FFunctionLoader & FunctionLoader,UMaterial & Material)
```

[Разбор связанной реализации](symbols-0202.md#sym-201050)

<a id="sym-201057"></a>

## Mat::__anoneda971f40111::ConnectParameter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/CarpaintMaterialFactory.cpp, строка 24 · function

```
void Mat::__anoneda971f40111::ConnectParameter(TargetMap & Target,const FString & GroupName,UMaterialExpression * Expression)
```

AST · строки 24–31

```
26 Если (!Expression)
27   Завершает вызов без значения
29 Вызывает Generator::Connect(Target, Expression)
30 Вызывает Generator::SetMaterialExpressionGroup(GroupName, Expression)
```

<a id="sym-201058"></a>

## Mat::__anoneda971f40111::SetTextureParameterName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/CarpaintMaterialFactory.cpp, строка 33 · function

```
void Mat::__anoneda971f40111::SetTextureParameterName(const FString & Name,UMaterialExpression * Expression)
```

AST · строки 33–36

```
35 Вызывает Cast<UMaterialExpressionTextureObjectParameter>(Expression)->SetParameterName(*Name)
```

<a id="sym-201059"></a>

## Mat::__anoneda971f40111::AddFunctionInput

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/CarpaintMaterialFactory.cpp, строка 38 · function

```
void Mat::__anoneda971f40111::AddFunctionInput(Generator::FMaterialExpressionConnectionList & Inputs,const FString & GroupName,UMaterialExpression * Expression)
```

AST · строки 38–44

```
40 Вызывает check(Expression)
42 Вызывает Inputs.Emplace(Expression)
43 Вызывает Generator::SetMaterialExpressionGroup(GroupName, Expression)
```

<a id="sym-201060"></a>

## Mat::__anoneda971f40111::GetScalarParameter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/CarpaintMaterialFactory.cpp, строка 46 · function

```
UMaterialExpression * Mat::__anoneda971f40111::GetScalarParameter(UMaterial & OutMaterial,const FString & Name,const FString & GroupName,float Value)
```

AST · строки 46–51

```
48 Объявляет — UMaterialExpression* Parameter = Generator::NewMaterialExpressionScalarParameter(&OutMaterial, Name, Value);
49 Вызывает Generator::SetMaterialExpressionGroup(GroupName, Parameter)
50 Возвращает Parameter
```

<a id="sym-201061"></a>

## Mat::__anoneda971f40111::GetNormalMapParameter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/CarpaintMaterialFactory.cpp, строка 53 · function

```
UMaterialExpression * Mat::__anoneda971f40111::GetNormalMapParameter(UMaterial & Material)
```

AST · строки 53–60

```
55 Объявляет — UTexture* Texture = LoadObject<UTexture>(nullptr, TEXT("/Engine/EngineMaterials/FlatNormal.FlatNormal"));
56 Вызывает check(Texture)
57 Объявляет — UMaterialExpression* Parameter = Generator::NewMaterialExpressionTextureObjectParameter(&Material, "Normal Map", Texture);
58 Вызывает Generator::SetMaterialExpressionGroup(TEXT("Other"), Parameter)
59 Возвращает Parameter
```

<a id="sym-201062"></a>

## Mat::FCarpaintMaterialFactory::FCarpaintMaterialFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/CarpaintMaterialFactory.cpp, строка 63 · function

```
Mat::FCarpaintMaterialFactory::FCarpaintMaterialFactory(Generator::FFunctionLoader & FunctionLoader)
```

AST · строки 63–67

```
64 Инициализирует — : FunctionLoader(FunctionLoader)
66 Вызывает Inputs.Reserve(15)
```

<a id="sym-201063"></a>

## Mat::FCarpaintMaterialFactory::Create

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/CarpaintMaterialFactory.cpp, строка 69 · function

```
void Mat::FCarpaintMaterialFactory::Create(const Mdl::FMaterial & MdlMaterial,const Mat::FParameterMap & Parameters,UMaterial & Material) const
```

AST · строки 69–146

```
71 Вызывает check(MdlMaterial.Carpaint.bEnabled)
74 Объявляет — UMaterialExpressionClearCoatNormalCustomOutput* UnderClearCoat;
76 Объявляет — auto Found = Material.GetExpressions().FindByPredicate( [](const UMaterialExpression* Expr) { return Expr->IsA<UMaterialExpressionClearCoatNormalCustomOutput>(); });
78 Вызывает check(Found)
79 Записывает в UnderClearCoat значение Cast<UMaterialExpressionClearCoatNormalCustomOutput>(*Found)
80 Операция — ;
82 Объявляет — UMaterialExpression* Tiling = Parameters[EMaterialParameter::TilingU];
83 Вызывает Generator::SetMaterialExpressionGroup(TEXT("Other"), Tiling)
85 Объявляет — UMaterialFunction* MapCall;
86 Объявляет — UMaterialExpression* Expression;
89 Вызывает SetTextureParameterName(TEXT("Color Table"), Parameters[EMaterialParameter::BaseColorMap])
91 Объявляет — UMaterialEditorOnlyData& MaterialEditorOnly = *Material.GetEditorOnlyData();
94 Вызывает ConnectParameter(MaterialEditorOnly.ClearCoat, TEXT("Clear Coat"), Parameters[EMaterialParameter::ClearCoatWeight])
95 Вызывает ConnectParameter(MaterialEditorOnly.ClearCoatRoughness, TEXT("Clear Coat"), Parameters[EMaterialParameter::ClearCoatRoughness])
97 Записывает в Expression значение Generator::NewMaterialExpressionVectorParameter(&Material, TEXT("Light Direction"), FLinearColor(0.5f, 0.25f, 1.f))
98 Вызывает Generator::SetMaterialExpressionGroup(TEXT("Other"), Expression)
99 Записывает в MapCall значение &FunctionLoader.Get(Generator::ECommonFunction::AngularDirection)
100 Объявляет — UMaterialExpression* ThetaAngles = Generator::NewMaterialExpressionFunctionCall(&Material, MapCall, {Expression});
103 Объявляет — TTuple<UMaterialExpression*, int> FlakesColor = CreateFlakes(MdlMaterial, Parameters, ThetaAngles, Tiling, Material);
106 Вызывает Inputs.Empty()
107 Записывает в MapCall значение &FunctionLoader.Get(Generator::ECommonFunction::CarColorTable)
108 Вызывает Inputs.Emplace(ThetaAngles)
109 Вызывает AddFunctionInput(Inputs, TEXT("Color Shift"), Parameters[EMaterialParameter::BaseColorMap])
110 Записывает в Expression значение Generator::NewMaterialExpressionVectorParameter(&Material, TEXT("Color Intensity"), MdlMaterial.BaseColor.Value)
111 Вызывает Generator::SetMaterialExpressionGroup(TEXT("Color Shift"), Expression)
112 Вызывает AddFunctionInput(Inputs, TEXT("Color Shift"), Expression)
113 Если (FlakesColor.Get<0>())
114   Вызывает Inputs.Emplace(Generator::FMaterialExpressionConnection(FlakesColor.Get<0>(), FlakesColor.Get<1>()))
115 Иначе
116   Вызывает Inputs.Emplace(Generator::NewMaterialExpressionConstant(&Material, 0.f))
117 Вызывает Generator::Connect(MaterialEditorOnly.BaseColor, Generator::NewMaterialExpressionFunctionCall(&Material, MapCall, Inputs))
119 Записывает в MapCall значение &FunctionLoader.Get(Generator::ECommonFunction::NormalMap)
122 Если (Parameters.Contains(EMaterialParameter::ClearCoatNormalMap))
124   Вызывает Inputs.Empty()
125   Вызывает AddFunctionInput(Inputs, TEXT("Clear Coat"), Parameters[EMaterialParameter::ClearCoatNormalMap])
126   Вызывает Inputs.Emplace(Tiling)
127   Вызывает AddFunctionInput(Inputs, TEXT("Clear Coat"), Parameters[EMaterialParameter::ClearCoatNormalStrength])
128   Вызывает Generator::Connect(MaterialEditorOnly.Normal, Generator::NewMaterialExpressionFunctionCall(&Material, MapCall, Inputs))
132 Вызывает Inputs.Empty()
133 Вызывает AddFunctionInput(Inputs, TEXT("Normal"), GetNormalMapParameter(Material))
134 Вызывает Inputs.Emplace(Tiling)
135 Вызывает AddFunctionInput(Inputs, TEXT("Normal"), GetScalarParameter(Material, TEXT("Normal Strength"), TEXT("Normal"), MdlMaterial.Normal.Strength))
136 Вызывает Generator::Connect(UnderClearCoat->Input, Generator::NewMaterialExpressionFunctionCall(&Material, MapCall, Inputs))
139 Если (!FlakesColor.Get<0>())
142   Вызывает ConnectParameter(MaterialEditorOnly.Metallic, TEXT("BRDF"), Parameters[EMaterialParameter::Metallic])
143   Вызывает ConnectParameter(MaterialEditorOnly.Specular, TEXT("BRDF"), Parameters[EMaterialParameter::Specular])
144   Вызывает ConnectParameter(MaterialEditorOnly.Roughness, TEXT("BRDF"), Parameters[EMaterialParameter::Roughness])
```

<a id="sym-201064"></a>

## Mat::FCarpaintMaterialFactory::Create::__anoneda971f40202

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/CarpaintMaterialFactory.cpp, строка 77 · function

```
Mat::FCarpaintMaterialFactory::Create::__anoneda971f40202(const UMaterialExpression* Expr)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — []
77 Возвращает Expr->IsA<UMaterialExpressionClearCoatNormalCustomOutput>()
```

<a id="sym-201065"></a>

## Mat::FCarpaintMaterialFactory::CreateFlakes

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/CarpaintMaterialFactory.cpp, строка 148 · function

```
TTuple<UMaterialExpression *,int> Mat::FCarpaintMaterialFactory::CreateFlakes(const Mdl::FMaterial & MdlMaterial,const FParameterMap & Parameters,UMaterialExpression * ThetaAngles,UMaterialExpression * Tiling,UMaterial & Material) const
```

AST · строки 148–201

```
152 Объявляет — TTuple<UMaterialExpression*, int> ColorConnection = MakeTuple<UMaterialExpression*, int>(nullptr, 0);
153 Если (!MdlMaterial.Carpaint.Flakes.Depth)
154   Возвращает ColorConnection
156 Объявляет — const auto& CarpaintProperties = MdlMaterial.Carpaint;
157 Вызывает Inputs.Empty()
158 Вызывает Inputs.Emplace(Generator::NewMaterialExpressionConstant(&Material, CarpaintProperties.FlakesColorValue[0], CarpaintProperties.FlakesColorValue[1], CarpaintProperties.FlakesColorValue[2]))
159 Вызывает Inputs.Emplace(ThetaAngles)
160 Вызывает Inputs.Emplace(Parameters[EMaterialParameter::CarFlakesMap])
161 Вызывает Inputs.Emplace(Generator::NewMaterialExpressionConstant(&Material, CarpaintProperties.Flakes.Depth))
162 Вызывает Inputs.Emplace(Generator::NewMaterialExpressionConstant(&Material, CarpaintProperties.Flakes.Size))
163 Вызывает Inputs.Emplace(Parameters[EMaterialParameter::CarFlakesLut])
164 Вызывает Inputs.Emplace(Generator::NewMaterialExpressionConstant(&Material, CarpaintProperties.ThetaFiLUT.TexelSize))
165 Вызывает Inputs.Emplace(Generator::NewMaterialExpressionConstant(&Material, CarpaintProperties.NumThetaF))
166 Вызывает Inputs.Emplace(Generator::NewMaterialExpressionConstant(&Material, CarpaintProperties.NumThetaI))
167 Вызывает Inputs.Emplace(Generator::NewMaterialExpressionConstant(&Material, CarpaintProperties.MaxThetaI))
168 Вызывает Inputs.Emplace(Tiling)
170 Объявляет — UMaterialFunction* Function = &FunctionLoader.Get(Generator::ECommonFunction::CarFlakes);
171 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = Generator::NewMaterialExpressionFunctionCall(&Material, Function, Inputs);
172 Вызывает check(FunctionCall->FunctionOutputs.Num() == 4)
174 Вызывает Generator::SetMaterialExpressionGroup(TEXT("Flakes"), Parameters[EMaterialParameter::CarFlakesMap])
176 Объявляет — UMaterialEditorOnlyData& MaterialEditorOnly = *Material.GetEditorOnlyData();
179 Вызывает Inputs.Empty()
180 Вызывает Inputs.Emplace(FunctionCall, 1)
181 Вызывает Inputs.Emplace(Parameters[EMaterialParameter::Metallic])
182 Вызывает Generator::Connect(MaterialEditorOnly.Metallic, Generator::NewMaterialExpressionSaturate(&Material, Generator::NewMaterialExpressionAdd(&Material, Inputs)))
184 Вызывает Inputs.Empty()
185 Вызывает Inputs.Emplace(FunctionCall, 3)
186 Вызывает Inputs.Emplace(Parameters[EMaterialParameter::Roughness])
187 Вызывает Generator::Connect(MaterialEditorOnly.Roughness, Generator::NewMaterialExpressionSaturate(&Material, Generator::NewMaterialExpressionAdd(&Material, Inputs)))
189 Вызывает Inputs.Empty()
190 Вызывает Inputs.Emplace(FunctionCall, 2)
191 Вызывает Inputs.Emplace(Parameters[EMaterialParameter::Specular])
192 Вызывает Generator::Connect(MaterialEditorOnly.Specular, Generator::NewMaterialExpressionSaturate(&Material, Generator::NewMaterialExpressionAdd(&Material, Inputs)))
195 Вызывает Generator::SetMaterialExpressionGroup(TEXT("BRDF"), Parameters[EMaterialParameter::Metallic])
196 Вызывает Generator::SetMaterialExpressionGroup(TEXT("BRDF"), Parameters[EMaterialParameter::Roughness])
197 Вызывает Generator::SetMaterialExpressionGroup(TEXT("BRDF"), Parameters[EMaterialParameter::Specular])
199 Записывает в ColorConnection.Get<0>() значение FunctionCall
200 Возвращает ColorConnection
```

<a id="sym-201066"></a>

## Mat::FCarpaintMaterialFactory::FCarpaintMaterialFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/CarpaintMaterialFactory.h, строка 18 · prototype

```
Mat::FCarpaintMaterialFactory::FCarpaintMaterialFactory(Generator::FFunctionLoader & FunctionLoader)
```

[Разбор связанной реализации](symbols-0202.md#sym-201062)

<a id="sym-201067"></a>

## Mat::FCarpaintMaterialFactory::Create

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/CarpaintMaterialFactory.h, строка 20 · prototype

```
void Mat::FCarpaintMaterialFactory::Create(const Mdl::FMaterial & MdlMaterial,const Mat::FParameterMap & Parameters,UMaterial & Material) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201063)

<a id="sym-201068"></a>

## Mat::FCarpaintMaterialFactory::CreateFlakes

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/CarpaintMaterialFactory.h, строка 23 · prototype

```
TTuple<UMaterialExpression *,int> Mat::FCarpaintMaterialFactory::CreateFlakes(const Mdl::FMaterial & MdlMaterial,const Mat::FParameterMap & Parameters,UMaterialExpression * ThetaAngles,UMaterialExpression * Tiling,UMaterial & OutMaterial) const
```

Реализация для этой записи пока не установлена.

<a id="sym-201069"></a>

## Mat::FMapConnecter::FMapConnecter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/MapConnecter.h, строка 15 · function

```
Mat::FMapConnecter::FMapConnecter(const FParameterMap & Parameters,Generator::FFunctionLoader & FunctionLoader,UMaterialExpression * Tiling,UMaterial & Material)
```

AST · строки 15–22

```
16 Инициализирует — : Parameters(Parameters) , FunctionLoader(FunctionLoader) , Tiling(Tiling) , Material(Material)
21 Вызывает Inputs.Reserve(5)
```

<a id="sym-201070"></a>

## Mat::FMapConnecter::DeleteExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/MapConnecter.h, строка 24 · function

```
void Mat::FMapConnecter::DeleteExpression(EMaterialParameter Parameter)
```

AST · строки 24–31

```
26 Если (!Parameters.Contains(Parameter))
27   Завершает вызов без значения
29 Объявляет — UMaterialExpression* Expression = Parameters[Parameter];
30 Вызывает Material.GetExpressionCollection().RemoveExpression(Expression)
```

<a id="sym-201071"></a>

## Mat::FMapConnecter::DeleteExpressionMap

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/MapConnecter.h, строка 33 · function

```
void Mat::FMapConnecter::DeleteExpressionMap(EMaterialParameter Parameter)
```

AST · строки 33–39

```
35 Вызывает DeleteExpression(Parameter)
37 Объявляет — const EMaterialParameter ParameterTexture = (EMaterialParameter)(int(Parameter) + 1);
38 Вызывает DeleteExpression(ParameterTexture)
```

<a id="sym-201072"></a>

## Mat::FMapConnecter::ConnectParameter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/MapConnecter.h, строка 42 · function

```
void Mat::FMapConnecter::ConnectParameter(TargetMap & Target,const FString & GroupName,EMaterialParameter Parameter)
```

AST · строки 42–50

```
44 Если (!Parameters.Contains(Parameter))
45   Завершает вызов без значения
47 Объявляет — UMaterialExpression* Expression = Parameters[Parameter];
48 Вызывает Generator::Connect(Target, Expression)
49 Вызывает Generator::SetMaterialExpressionGroup(GroupName, Expression)
```

<a id="sym-201073"></a>

## Mat::FMapConnecter::CreateMapCall

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/MapConnecter.h, строка 52 · function

```
UMaterialExpression * Mat::FMapConnecter::CreateMapCall(const FString & GroupName,EMaterialParameter Parameter,bool bIsColorMap,UMaterialExpression * ColorExpression)
```

AST · строки 52–65

```
55 Объявляет — UMaterialFunction* MapCall = &FunctionLoader.Get(bIsColorMap ? Generator::ECommonFunction::ColorMap : Generator::ECommonFunction::GrayscaleMap);
58 Вызывает Inputs.Empty()
59 Вызывает Inputs.Emplace(Parameters[Parameter])
60 Вызывает Inputs.Emplace(Tiling, 0)
61 Вызывает Inputs.Emplace(ColorExpression, 0)
62 Вызывает Generator::SetMaterialExpressionGroup(GroupName, Inputs[0].GetExpressionUnused())
64 Возвращает Generator::NewMaterialExpressionFunctionCall(&Material, MapCall, Inputs)
```

<a id="sym-201074"></a>

## Mat::FMapConnecter::CreateParameterMap

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/MapConnecter.h, строка 67 · function

```
UMaterialExpression * Mat::FMapConnecter::CreateParameterMap(const FString & GroupName,EMaterialParameter Parameter,bool bIsColorMap=true,UMaterialExpression * ColorExpression=nullptr)
```

AST · строки 67–84

```
70 Объявляет — const EMaterialParameter ParameterTexture = (EMaterialParameter)(int(Parameter) + 1);
72 Объявляет — UMaterialExpression* Expression = nullptr;
73 Если (Parameters.Contains(ParameterTexture))
75   Записывает в Expression значение CreateMapCall(GroupName, ParameterTexture, bIsColorMap, ColorExpression)
77 Иначе
77   Если (Parameters.Contains(Parameter))
79     Записывает в Expression значение Parameters[Parameter]
80     Вызывает Generator::SetMaterialExpressionGroup(GroupName, Expression)
83 Возвращает Expression
```

<a id="sym-201075"></a>

## Mat::FMapConnecter::ConnectParameterMap

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/MapConnecter.h, строка 87 · function

```
UMaterialExpression * Mat::FMapConnecter::ConnectParameterMap(TargetMap & Target,const FString & GroupName,EMaterialParameter Parameter,bool bIsColorMap=true,UMaterialExpression * ColorExpression=nullptr)
```

AST · строки 87–95

```
90 Объявляет — UMaterialExpression* Expression = CreateParameterMap(GroupName, Parameter, bIsColorMap, ColorExpression);
92 Если (Expression)
93   Вызывает Generator::Connect(Target, Expression)
94 Возвращает Expression
```

<a id="sym-201076"></a>

## Mat::FMapConnecter::ConnectNormalMap

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/MapConnecter.h, строка 98 · function

```
UMaterialExpression * Mat::FMapConnecter::ConnectNormalMap(TargetMap & Target,const FString & GroupName,EMaterialParameter Parameter)
```

AST · строки 98–116

```
100 Если (!Parameters.Contains(Parameter))
101   Возвращает nullptr
103 Объявляет — const EMaterialParameter ParameterStrength = (EMaterialParameter)(int(Parameter) + 1);
104 Вызывает Inputs.Empty()
105 Вызывает Inputs.Emplace(Parameters[Parameter])
106 Вызывает Inputs.Emplace(Tiling, 0)
107 Вызывает Inputs.Emplace(Parameters[ParameterStrength])
108 Вызывает Generator::SetMaterialExpressionGroup(GroupName, Inputs[0].GetExpressionAndUse())
109 Вызывает Generator::SetMaterialExpressionGroup(GroupName, Inputs[2].GetExpressionAndUse())
111 Объявляет — UMaterialFunction* MapCall = &FunctionLoader.Get(Generator::ECommonFunction::NormalMap);
112 Объявляет — UMaterialExpression* Expression = Generator::NewMaterialExpressionFunctionCall(&Material, MapCall, Inputs);
113 Вызывает Generator::Connect(Target, Expression)
115 Возвращает Expression
```

<a id="sym-201077"></a>

## Mat::IMaterialFactory::~IMaterialFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/MaterialFactory.h, строка 57 · function

```
Mat::IMaterialFactory::~IMaterialFactory()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-201078"></a>

## Mat::IMaterialFactory::Create

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/MaterialFactory.h, строка 59 · prototype

```
void Mat::IMaterialFactory::Create(const Mdl::FMaterial & MdlMaterial,const Mat::FParameterMap & Parameters,UMaterial & Material) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201079"></a>

## Mat::FTranslucentMaterialFactory::FTranslucentMaterialFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/TranslucentMaterialFactory.cpp, строка 12 · function

```
Mat::FTranslucentMaterialFactory::FTranslucentMaterialFactory(Generator::FFunctionLoader & FunctionLoader)
```

AST · строки 12–15

```
13 Инициализирует — : FunctionLoader(FunctionLoader)
14 Пустое тело функции.
```

<a id="sym-201080"></a>

## Mat::FTranslucentMaterialFactory::Create

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/TranslucentMaterialFactory.cpp, строка 17 · function

```
void Mat::FTranslucentMaterialFactory::Create(const Mdl::FMaterial & MdlMaterial,const Mat::FParameterMap & Parameters,UMaterial & Material) const
```

AST · строки 17–100

```
20 Объявляет — UMaterialExpression* Tiling = nullptr;
22 Объявляет — EMaterialParameter Maps[] = {EMaterialParameter::BaseColorMap, EMaterialParameter::MetallicMap, EMaterialParameter::NormalMap, EMaterialParameter::OpacityMap, EMaterialParameter::RoughnessMap, EMaterialParameter::SpecularMap, EMaterialParameter::SubSurfaceColor};
25 Перебор — for (EMaterialParameter MapType : Maps)
27   Если (Parameters.Contains(MapType))
29     Записывает в Tiling значение FBakedMaterialFactory::GetTilingParameter(FunctionLoader, Material)
30     Выходит из ближайшего цикла или switch — break;
33 Если (Tiling)
34   Вызывает Generator::SetMaterialExpressionGroup(TEXT("Other"), Tiling)
37 Объявляет — Mat::FMapConnecter MapConnecter(Parameters, FunctionLoader, Tiling, Material);
38 Объявляет — UMaterialFunction* MapCall = nullptr;
39 Объявляет — UMaterialExpression* Expression = nullptr;
41 Объявляет — UMaterialEditorOnlyData& MaterialEditorOnly = *Material.GetEditorOnlyData();
44 Объявляет — UMaterialExpression* NormalExpression = MapConnecter.ConnectNormalMap(MaterialEditorOnly.Normal, TEXT("Normal"), EMaterialParameter::NormalMap);
47 Вызывает MapConnecter.ConnectParameterMap(MaterialEditorOnly.Metallic, TEXT("BRDF"), EMaterialParameter::Metallic, false)
48 Вызывает MapConnecter.ConnectParameterMap(MaterialEditorOnly.Specular, TEXT("BRDF"), EMaterialParameter::Specular, false)
49 Вызывает MapConnecter.ConnectParameterMap(MaterialEditorOnly.Roughness, TEXT("BRDF"), EMaterialParameter::Roughness, false)
51 Если (Material.BlendMode == BLEND_Masked && Parameters.Contains(EMaterialParameter::OpacityMap))
56   Вызывает MapConnecter.ConnectParameterMap(MaterialEditorOnly.BaseColor, TEXT("Color"), EMaterialParameter::BaseColor)
58   Объявляет — UMaterialExpression* Opacity = MapConnecter.CreateMapCall(TEXT("Opacity"), EMaterialParameter::OpacityMap, false, nullptr);
60   Записывает в MapCall значение &FunctionLoader.Get(Generator::ECommonFunction::DitherTemporalAA)
61   Вызывает Generator::Connect(MaterialEditorOnly.OpacityMask, Generator::NewMaterialExpressionFunctionCall(&Material, MapCall, {{Opacity, 0}, {nullptr, 0}}))
62   Вызывает MapConnecter.DeleteExpression(EMaterialParameter::AbsorptionColor)
63   Вызывает MapConnecter.DeleteExpression(EMaterialParameter::IOR)
65 Иначе
65   Если (Material.BlendMode == BLEND_Translucent)
70     Записывает в Expression значение MapConnecter.CreateParameterMap(TEXT("Color"), EMaterialParameter::BaseColor)
71     Записывает в Expression значение Generator::NewMaterialExpressionMultiply(&Material, {Expression, Parameters[EMaterialParameter::Opacity]})
72     Вызывает Generator::Connect(MaterialEditorOnly.BaseColor, Expression)
75     Записывает в Expression значение Generator::NewMaterialExpressionVectorParameter(&Material, TEXT("Local Bounds Adjustment"), FLinearColor(0.f, 0.f, 1.f))
76     Вызывает Generator::SetMaterialExpressionGroup(TEXT("Translucency"), Expression)
77     Записывает в MapCall значение &FunctionLoader.Get(Generator::ECommonFunction::EstimateObjectThickness)
78     Объявляет — UMaterialExpression* PathLengthExpression = Generator::NewMaterialExpressionFunctionCall(&Material, MapCall, {{Expression, 0}, {Expression, 4}});
82     Записывает в Expression значение Generator::NewMaterialExpressionVectorParameter(&Material, TEXT("Surface Transmission Color"), FLinearColor(1.f, 1.f, 1.f))
83     Вызывает Generator::SetMaterialExpressionGroup(TEXT("Translucency"), Expression)
84     Вызывает Generator::SetMaterialExpressionGroup(TEXT("Translucency"), Parameters[EMaterialParameter::AbsorptionColor])
85     Вызывает Generator::SetMaterialExpressionGroup(TEXT("Translucency"), Parameters[EMaterialParameter::IOR])
86     Записывает в MapCall значение &FunctionLoader.Get(Generator::ECommonFunction::VolumeAbsorptionColor)
87     Объявляет — UMaterialExpression* VolumeAbsorptionExpression = Generator::NewMaterialExpressionFunctionCall(&Material, MapCall, {{Parameters[EMaterialParameter::AbsorptionColor], 0}, // {Expression, 0}, // {Parameters[EMaterialParameter::IOR], 0}, // {PathLengthExpression, 0}, // {NormalExpression, 0}});
94     Вызывает Generator::Connect(MaterialEditorOnly.EmissiveColor, VolumeAbsorptionExpression)
97     Записывает в MapCall значение &FunctionLoader.Get(Generator::ECommonFunction::TranslucentOpacity)
98     Вызывает Generator::Connect(MaterialEditorOnly.Opacity, Generator::NewMaterialExpressionFunctionCall(&Material, MapCall, {}))
```

<a id="sym-201081"></a>

## Mat::FTranslucentMaterialFactory::FTranslucentMaterialFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/TranslucentMaterialFactory.h, строка 17 · prototype

```
Mat::FTranslucentMaterialFactory::FTranslucentMaterialFactory(Generator::FFunctionLoader & FunctionLoader)
```

[Разбор связанной реализации](symbols-0202.md#sym-201079)

<a id="sym-201082"></a>

## Mat::FTranslucentMaterialFactory::Create

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/material/TranslucentMaterialFactory.h, строка 19 · prototype

```
void Mat::FTranslucentMaterialFactory::Create(const Mdl::FMaterial & MdlMaterial,const Mat::FParameterMap & Parameters,UMaterial & Material) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201080)

<a id="sym-201083"></a>

## Mdl::__anon1ecd2cc80111::MaterialIsHidden

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 44 · function

```
bool Mdl::__anon1ecd2cc80111::MaterialIsHidden(const char * MaterialName,mi::neuraylib::ITransaction & Transaction)
```

AST · строки 44–63

```
46 Объявляет — mi::base::Handle<const mi::neuraylib::IMaterial_definition> MaterialDefinition = mi::base::make_handle(Transaction.access<mi::neuraylib::IMaterial_definition>(MaterialName));
49 Объявляет — const mi::base::Handle<const mi::neuraylib::IAnnotation_block> AnnotationBlock(MaterialDefinition->get_annotations());
50 Если (AnnotationBlock)
52   Цикл — for (mi::Size annoIdx = 0; annoIdx < AnnotationBlock->get_size(); annoIdx++)
54     Объявляет — mi::base::Handle<const mi::neuraylib::IAnnotation> Annotation(AnnotationBlock->get_annotation(annoIdx));
55     Объявляет — const char* anno = Annotation->get_name();
56     Если (strcmp(Annotation->get_name(), "::anno::hidden()") == 0)
58       Возвращает true
62 Возвращает false
```

<a id="sym-201084"></a>

## Mdl::__anon1ecd2cc80111::NormalizeDirectoryPathForMdl

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 65 · function

```
FString Mdl::__anon1ecd2cc80111::NormalizeDirectoryPathForMdl(const TCHAR * DirectoryPath)
```

AST · строки 65–72

```
67 Объявляет — FString NormalizedPath = DirectoryPath;
68 Вызывает FPaths::NormalizeDirectoryName(NormalizedPath)
69 Обновляет NormalizedPath операцией += с TEXT("/")
71 Возвращает NormalizedPath
```

<a id="sym-201085"></a>

## Mdl::FLogger::message

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 78 · function

```
void Mdl::FLogger::message(mi::base::Message_severity Level,const char * ModuleCategory,const mi::base::Message_details &,const char * Message)
```

AST · строки 78–104

```
80 Выбор ветви — switch (Level)
82   Ветка mi::base::MESSAGE_SEVERITY_FATAL
83     Вызывает Messages.Emplace(MDLImporterLogging::EMessageSeverity::Error, FString(UTF8_TO_TCHAR(Message)))
84     Вызывает UE_LOGF(LogMDLImporter, Fatal, "topic: %ls, %ls", UTF8_TO_TCHAR(ModuleCategory), UTF8_TO_TCHAR(Message))
85     Выходит из ближайшего цикла или switch — break;
86   Ветка mi::base::MESSAGE_SEVERITY_ERROR
87     Вызывает Messages.Emplace(MDLImporterLogging::EMessageSeverity::Error, FString(UTF8_TO_TCHAR(Message)))
88     Вызывает UE_LOGF(LogMDLImporter, Error, "topic: %ls, %ls", UTF8_TO_TCHAR(ModuleCategory), UTF8_TO_TCHAR(Message))
89     Выходит из ближайшего цикла или switch — break;
90   Ветка mi::base::MESSAGE_SEVERITY_WARNING
91     Вызывает Messages.Emplace(MDLImporterLogging::EMessageSeverity::Warning, FString(UTF8_TO_TCHAR(Message)))
92     Вызывает UE_LOGF(LogMDLImporter, Warning, "topic: %ls, %ls", UTF8_TO_TCHAR(ModuleCategory), UTF8_TO_TCHAR(Message))
93     Выходит из ближайшего цикла или switch — break;
94   Ветка mi::base::MESSAGE_SEVERITY_INFO
95     Вызывает UE_LOGF(LogMDLImporter, Log, "topic: %ls, %ls", UTF8_TO_TCHAR(ModuleCategory), UTF8_TO_TCHAR(Message))
96     Выходит из ближайшего цикла или switch — break;
97   Ветка mi::base::MESSAGE_SEVERITY_VERBOSE
98   Ветка mi::base::MESSAGE_SEVERITY_DEBUG
99     Вызывает UE_LOGF(LogMDLImporter, Verbose, "topic: %ls, %ls", UTF8_TO_TCHAR(ModuleCategory), UTF8_TO_TCHAR(Message))
100     Выходит из ближайшего цикла или switch — break;
101   Ветка default
102     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-201086"></a>

## Mdl::FApiContext::FApiContext

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 109 · function

```
Mdl::FApiContext::FApiContext()
```

AST · строки 109–112

```
110 Инициализирует — : DsoHandle(nullptr)
111 Пустое тело функции.
```

<a id="sym-201087"></a>

## Mdl::FApiContext::~FApiContext

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 114 · function

```
Mdl::FApiContext::~FApiContext()
```

Передаёт управление Unload с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает Unload(false)
```

<a id="sym-201088"></a>

## Mdl::FApiContext::Load

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 119 · function

```
bool Mdl::FApiContext::Load(const FString & LibrariesPath,const FString & ModulesPath)
```

AST с фрагментами · строки 119–201

```
123 Объявляет — FString FilePath = FPaths::Combine(LibrariesPath, TEXT("libmdl_sdk" MI_BASE_DLL_FILE_EXT));
124 Записывает в DsoHandle значение FPlatformProcess::GetDllHandle(*FilePath)
126 Если (!DsoHandle)
128   Вызывает UE_LOGF(LogMDLImporter, Error, "Error: Library %ls does not exist in the path %ls", TEXT("libmdl_sdk" MI_BASE_DLL_FILE_EXT), *LibrariesPath)
129   Возвращает false
132 Объявляет — void* SymbolPtr = FPlatformProcess::GetDllExport(DsoHandle, TEXT("mi_factory"));
133 Если (!SymbolPtr)
135   Вызывает UE_LOGF(LogMDLImporter, Error, "Error: Symbol %ls does not exist in the library %ls", TEXT("mi_factory"), TEXT("libmdl_sdk" MI_BASE_DLL_FILE_EXT))
136   Возвращает false
139 Объявляет — mi::neuraylib::INeuray* Neuray = mi::neuraylib::mi_factory<mi::neuraylib::INeuray>(SymbolPtr);
140 Если (!Neuray)
142   Объявляет — mi::base::Handle<mi::neuraylib::IVersion> Version(mi::neuraylib::mi_factory<mi::neuraylib::IVersion>(SymbolPtr));
143   Если (!Version)
145     Вызывает UE_LOGF(LogMDLImporter, Error, "Error: Incompatible library.")
147   Иначе
149     Вызывает UE_LOGF(LogMDLImporter, Error, "Error: Library version %ls does not match header version %ls.", ANSI_TO_TCHAR(Version->get_product_version()), ANSI_TO_TCHAR(MI_NEURAYLIB_PRODUCT_VERSION_STRING))
153   Возвращает false
156 Записывает в NeurayHandle значение Neuray
158 Объявляет — mi::neuraylib::IMdl_compiler* Compiler = NeurayHandle->get_api_component<mi::neuraylib::IMdl_compiler>();
161 Объявляет — mi::base::Handle<mi::neuraylib::IPlugin_configuration> PluginConfig(NeurayHandle->get_api_component<mi::neuraylib::IPlugin_configuration>());
162 Объявляет — FString FreeimageModulePath = FPaths::Combine(LibrariesPath, TEXT("nv_freeimage" MI_BASE_DLL_FILE_EXT));
163 Объявляет — mi::Sint32 Result = PluginConfig->load_plugin_library(TCHAR_TO_ANSI(*FreeimageModulePath));
164 Если ( Result != 0)
166   Вызывает UE_LOGF(LogMDLImporter, Error, "mi::neuraylib::IPlugin_configuration::load_plugin_library() failed with return code %d.", Result)
167   Возвращает false
171 Объявляет — FString DistillerModulePath = FPaths::Combine(LibrariesPath, TEXT("mdl_distiller" MI_BASE_DLL_FILE_EXT));
172 Записывает в Result значение PluginConfig->load_plugin_library(TCHAR_TO_ANSI(*DistillerModulePath))
173 Если ( Result != 0)
175   Вызывает UE_LOGF(LogMDLImporter, Error, "mi::neuraylib::IPlugin_configuration::load_plugin_library() failed with return code %d.", Result)
176   Возвращает false
179 Записывает в Result значение Neuray->start(true)
180 Если (Result)
182   Вызывает UE_LOGF(LogMDLImporter, Error, "mi::neuraylib::INeuray::start() failed with return code %d.", Result)
183   Возвращает false
186 Записывает в CompilerHandle значение NeurayHandle->get_api_component<mi::neuraylib::IMdl_compiler>()
187 Записывает в DatabaseHandle значение NeurayHandle->get_api_component<mi::neuraylib::IDatabase>()
188 Записывает в FactoryHandle значение NeurayHandle->get_api_component<mi::neuraylib::IMdl_factory>()
189 Вызывает DistillerPtr.Reset(new FMaterialDistiller(NeurayHandle))
191 Записывает в LoggerPtr значение new FLogger()
193 Записывает в ConfigHandle значение NeurayHandle->get_api_component<mi::neuraylib::IMdl_configuration>()
194 Вызывает ConfigHandle->set_logger(LoggerPtr)
196 Вызывает AddSearchPath(ModulesPath)
198 Вызывает LogInfo()
200 Возвращает true
```

<a id="sym-201089"></a>

## Mdl::FApiContext::Unload

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 203 · function

```
void Mdl::FApiContext::Unload(bool bClearDatabaseOnly)
```

AST · строки 203–227

```
205 Если (bClearDatabaseOnly)
207   Вызывает DatabaseHandle->garbage_collection()
208   Завершает вызов без значения
210 Вызывает DistillerPtr.Reset()
211 Вызывает ConfigHandle.reset()
212 Вызывает CompilerHandle.reset()
213 Вызывает DatabaseHandle.reset()
214 Вызывает FactoryHandle.reset()
216 Если (NeurayHandle)
218   Записывает в MDL_CHECK_RESULT_MSG("Failed to shutdown neuray!") значение NeurayHandle->shutdown(true)
220 Записывает в NeurayHandle значение 0
222 Если (DsoHandle)
224   Вызывает FPlatformProcess::FreeDllHandle(DsoHandle)
225   Записывает в DsoHandle значение nullptr
```

<a id="sym-201090"></a>

## Mdl::FApiContext::AddSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 229 · function

```
void Mdl::FApiContext::AddSearchPath(const FString & ModulesPath)
```

AST · строки 229–238

```
231 Если (ModulesPath.IsEmpty() || !FPaths::DirectoryExists(ModulesPath))
233   Завершает вызов без значения
236 Объявляет — const FString AbsolutePath = NormalizeDirectoryPathForMdl(*ModulesPath);
237 Записывает в MDL_CHECK_RESULT() значение ConfigHandle->add_mdl_path(TCHAR_TO_ANSI(*AbsolutePath))
```

<a id="sym-201091"></a>

## Mdl::FApiContext::RemoveSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 240 · function

```
void Mdl::FApiContext::RemoveSearchPath(const FString & ModulesPath)
```

AST · строки 240–249

```
242 Если (ModulesPath.IsEmpty() || !FPaths::DirectoryExists(ModulesPath))
244   Завершает вызов без значения
247 Объявляет — const FString AbsolutePath = NormalizeDirectoryPathForMdl(*ModulesPath);
248 Записывает в MDL_CHECK_RESULT() значение ConfigHandle->remove_mdl_path(TCHAR_TO_ANSI(*AbsolutePath))
```

<a id="sym-201092"></a>

## Mdl::FApiContext::AddResourceSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 251 · function

```
void Mdl::FApiContext::AddResourceSearchPath(const FString & ResourcesPath)
```

AST · строки 251–260

```
253 Если (ResourcesPath.IsEmpty() || !FPaths::DirectoryExists(ResourcesPath))
255   Завершает вызов без значения
258 Объявляет — const FString AbsolutePath = NormalizeDirectoryPathForMdl(*ResourcesPath);
259 Записывает в MDL_CHECK_RESULT() значение ConfigHandle->add_resource_path(TCHAR_TO_ANSI(*AbsolutePath))
```

<a id="sym-201093"></a>

## Mdl::FApiContext::RemoveResourceSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 262 · function

```
void Mdl::FApiContext::RemoveResourceSearchPath(const FString & ResourcesPath)
```

AST · строки 262–271

```
264 Если (ResourcesPath.IsEmpty() || !FPaths::DirectoryExists(ResourcesPath))
266   Завершает вызов без значения
269 Объявляет — const FString AbsolutePath = NormalizeDirectoryPathForMdl(*ResourcesPath);
270 Записывает в MDL_CHECK_RESULT() значение ConfigHandle->remove_resource_path(TCHAR_TO_ANSI(*AbsolutePath))
```

<a id="sym-201094"></a>

## Mdl::FApiContext::LoadModule

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 273 · function

```
bool Mdl::FApiContext::LoadModule(const FString & InModuleName,FMaterialCollection & OutMaterials)
```

AST · строки 273–343

```
276 Объявляет — const mi::base::Handle<mi::neuraylib::IScope> Scope(DatabaseHandle->get_global_scope());
277 Объявляет — const mi::base::Handle<mi::neuraylib::ITransaction> Transaction(Scope->create_transaction());
279 Объявляет — mi::base::Handle<mi::neuraylib::IMdl_impexp_api> MdlImpExpApi(NeurayHandle->get_api_component<mi::neuraylib::IMdl_impexp_api>());
281 Объявляет — mi::Sint32 Result = MdlImpExpApi->load_module(Transaction.get(), TCHAR_TO_ANSI(*InModuleName));
282 Если (Result < 0)
284   Вызывает UE_LOGF(LogMDLImporter, Error, "Failed to load MDL module (%u): %ls", Result, *InModuleName)
285   Записывает в MDL_CHECK_RESULT() значение Transaction->commit()
286   Возвращает false
289 Объявляет — const FString ElementName = TEXT("mdl") + InModuleName;
291 Объявляет — mi::base::Handle<const mi::neuraylib::IModule> Module(Transaction->access<mi::neuraylib::IModule>(TCHAR_TO_ANSI(*ElementName)));
292 Если (!Module.is_valid_interface())
294   Вызывает UE_LOGF(LogMDLImporter, Error, "Invalid Module interface: %ls", *ElementName)
295   Записывает в MDL_CHECK_RESULT() значение Transaction->commit()
296   Возвращает false
299 Объявляет — const mi::Size Count = Module->get_material_count();
300 Вызывает OutMaterials.Reserve(static_cast<int32>(Count))
301 Записывает в OutMaterials.Name значение InModuleName
302 Вызывает OutMaterials.Name.RemoveAt(0, 2)
303 Цикл — for (mi::Size Index = 0; Index < Count; ++Index)
305   Объявляет — const char* Name = Module->get_material(Index);
306   Если (MaterialIsHidden(Name, *Transaction))
308     Переходит к следующей итерации — continue;
311   Объявляет — mi::base::Handle<const mi::neuraylib::IMaterial_definition> MaterialDefinition = mi::base::make_handle((*Transaction).access<mi::neuraylib::IMaterial_definition>(Name));
314   Объявляет — FString MdlName = ANSI_TO_TCHAR(MaterialDefinition->get_mdl_name());
315   Объявляет — FString MdlModuleName = ANSI_TO_TCHAR(MaterialDefinition->get_mdl_module_name());
316   Объявляет — FString MdlSimpleName = ANSI_TO_TCHAR(MaterialDefinition->get_mdl_simple_name());
318   Объявляет — FMaterial& Material = OutMaterials.Create();
319   Записывает в Material.Id значение Index
322   Объявляет — FString MaterialMdlDbName = ANSI_TO_TCHAR(Name);
324   Объявляет — int32 OpeningBracketIndex = INDEX_NONE;
325   Вызывает MaterialMdlDbName.FindChar(TEXT('('), OpeningBracketIndex)
328   Объявляет — const int32 Found = MaterialMdlDbName.Find(TEXT("::"), ESearchCase::IgnoreCase, ESearchDir::FromEnd, OpeningBracketIndex);
329   Если ((Found - 2) > 0)
331     Записывает в MaterialMdlDbName значение MaterialMdlDbName.Right(MaterialMdlDbName.Len() - Found - 2)
334   Записывает в Material.BaseName значение MaterialMdlDbName
337   Записывает в Material.Name значение MdlSimpleName
340 Записывает в MDL_CHECK_RESULT() значение Transaction->commit()
342 Возвращает true
```

<a id="sym-201095"></a>

## Mdl::FApiContext::UnloadModule

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 345 · function

```
bool Mdl::FApiContext::UnloadModule(const FString & InModuleName)
```

AST · строки 345–366

```
347 Объявляет — const mi::base::Handle<mi::neuraylib::IScope> Scope(DatabaseHandle->get_global_scope());
348 Объявляет — const mi::base::Handle<mi::neuraylib::ITransaction> Transaction(Scope->create_transaction());
350 Объявляет — const FString ElementName = TEXT("mdl") + InModuleName;
352 Объявляет — const auto* Module = Transaction->access<mi::neuraylib::IModule>(TCHAR_TO_ANSI(*ElementName));
353 Если (Module)
355   Объявляет — const mi::Size Count = Module->get_material_count();
356   Цикл — for (mi::Size i = 0; i < Count; ++i)
358     Записывает в MDL_CHECK_RESULT() значение Transaction->remove(Module->get_material(i))
361   Вызывает Module->release()
362   Записывает в MDL_CHECK_RESULT() значение Transaction->remove(TCHAR_TO_ANSI(*ElementName))
364 Записывает в MDL_CHECK_RESULT() значение Transaction->commit()
365 Возвращает Module != nullptr
```

<a id="sym-201096"></a>

## Mdl::FApiContext::LogInfo

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 368 · function

```
void Mdl::FApiContext::LogInfo()
```

AST · строки 368–387

```
370 Объявляет — mi::base::Handle<const mi::neuraylib::IVersion> Version(NeurayHandle->get_api_component<const mi::neuraylib::IVersion>());
372 Вызывает UE_LOGF(LogMDLImporter, Log, "MDL SDK header version          = %ls", TEXT(MI_NEURAYLIB_PRODUCT_VERSION_STRING))
373 Вызывает UE_LOGF(LogMDLImporter, Log, "MDL SDK library product name    = %ls", UTF8_TO_TCHAR(Version->get_product_name()))
374 Вызывает UE_LOGF(LogMDLImporter, Log, "MDL SDK library product version = %ls", UTF8_TO_TCHAR(Version->get_product_version()))
375 Вызывает UE_LOGF(LogMDLImporter, Log, "MDL SDK library build number    = %ls", UTF8_TO_TCHAR(Version->get_build_number()))
376 Вызывает UE_LOGF(LogMDLImporter, Log, "MDL SDK library build date      = %ls", UTF8_TO_TCHAR(Version->get_build_date()))
377 Вызывает UE_LOGF(LogMDLImporter, Log, "MDL SDK library build platform  = %ls", UTF8_TO_TCHAR(Version->get_build_platform()))
378 Вызывает UE_LOGF(LogMDLImporter, Log, "MDL SDK library version string  = \"%ls\"", UTF8_TO_TCHAR(Version->get_string()))
380 Объявляет — mi::base::Uuid NeurayIdLibArray = Version->get_neuray_iid();
381 Объявляет — mi::base::Uuid NeurayIdInterface = mi::neuraylib::INeuray::IID();
383 Вызывает UE_LOGF(LogMDLImporter, Log, "MDL SDK header interface ID           = <%2x, %2x, %2x, %2x>", NeurayIdInterface.m_id1, NeurayIdInterface.m_id2, NeurayIdInterface.m_id3, NeurayIdInterface.m_id4)
385 Вызывает UE_LOGF(LogMDLImporter, Log, "MDL SDK library interface ID          = <%2x, %2x, %2x, %2x>\n", NeurayIdLibArray.m_id1, NeurayIdLibArray.m_id2, NeurayIdLibArray.m_id3, NeurayIdLibArray.m_id4)
```

<a id="sym-201097"></a>

## Mdl::FApiContext::GetLogMessages

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.cpp, строка 389 · function

```
TArray<MDLImporterLogging::FLogMessage> Mdl::FApiContext::GetLogMessages() const
```

AST · строки 389–394

```
391 Объявляет — TArray<MDLImporterLogging::FLogMessage> Messages;
392 Вызывает Swap(Messages, LoggerPtr->Messages)
393 Возвращает Messages
```

<a id="sym-201098"></a>

## Mdl::IApiContext::~IApiContext

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 17 · prototype

```
Mdl::IApiContext::~IApiContext()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-201099"></a>

## Mdl::IApiContext::Load

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 26 · function

```
bool Mdl::IApiContext::Load(const FString & LibrariesPath,const FString & ModulesPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–29

```
28 Возвращает false
```

<a id="sym-201100"></a>

## Mdl::IApiContext::Unload

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 35 · function

```
void Mdl::IApiContext::Unload(bool bClearDatabaseOnly)
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-201101"></a>

## Mdl::IApiContext::AddSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 40 · function

```
void Mdl::IApiContext::AddSearchPath(const FString & ModulesPath)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-201102"></a>

## Mdl::IApiContext::RemoveSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 41 · function

```
void Mdl::IApiContext::RemoveSearchPath(const FString & ModulesPath)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-201103"></a>

## Mdl::IApiContext::AddResourceSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 46 · function

```
void Mdl::IApiContext::AddResourceSearchPath(const FString & ResourcesPath)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-201104"></a>

## Mdl::IApiContext::RemoveResourceSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 47 · function

```
void Mdl::IApiContext::RemoveResourceSearchPath(const FString & ResourcesPath)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-201105"></a>

## Mdl::IApiContext::LoadModule

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 58 · function

```
bool Mdl::IApiContext::LoadModule(const FString & InModuleName,FMaterialCollection & OutMaterials)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-201106"></a>

## Mdl::IApiContext::UnloadModule

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 62 · function

```
bool Mdl::IApiContext::UnloadModule(const FString & InModuleName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–65

```
64 Возвращает false
```

<a id="sym-201107"></a>

## Mdl::IApiContext::GetDistiller

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 70 · function

```
FMaterialDistiller * Mdl::IApiContext::GetDistiller()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 70–73

```
72 Возвращает nullptr
```

<a id="sym-201108"></a>

## Mdl::IApiContext::GetLogMessages

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 78 · function

```
TArray<MDLImporterLogging::FLogMessage> Mdl::IApiContext::GetLogMessages() const
```

AST · строки 78–81

```
80 Возвращает TArray<MDLImporterLogging::FLogMessage>()
```

<a id="sym-201109"></a>

## Mdl::Detail::GetFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 105 · prototype

```
mi::neuraylib::IMdl_factory * Mdl::Detail::GetFactory(const IApiContext & Context)
```

[Разбор связанной реализации](symbols-0202.md#sym-201123)

<a id="sym-201110"></a>

## Mdl::FApiContext::FApiContext

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 111 · prototype

```
Mdl::FApiContext::FApiContext()
```

[Разбор связанной реализации](symbols-0202.md#sym-201086)

<a id="sym-201111"></a>

## Mdl::FApiContext::~FApiContext

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 112 · prototype

```
Mdl::FApiContext::~FApiContext()
```

[Разбор связанной реализации](symbols-0202.md#sym-201087)

<a id="sym-201112"></a>

## Mdl::FApiContext::Load

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 114 · prototype

```
bool Mdl::FApiContext::Load(const FString & LibrariesPath,const FString & ModulesPath)
```

[Разбор связанной реализации](symbols-0202.md#sym-201088)

<a id="sym-201113"></a>

## Mdl::FApiContext::Unload

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 115 · prototype

```
void Mdl::FApiContext::Unload(bool bClearDatabaseOnly)
```

[Разбор связанной реализации](symbols-0202.md#sym-201089)

<a id="sym-201114"></a>

## Mdl::FApiContext::AddSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 117 · prototype

```
void Mdl::FApiContext::AddSearchPath(const FString & ModulesPath)
```

[Разбор связанной реализации](symbols-0202.md#sym-201090)

<a id="sym-201115"></a>

## Mdl::FApiContext::RemoveSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 118 · prototype

```
void Mdl::FApiContext::RemoveSearchPath(const FString & ModulesPath)
```

[Разбор связанной реализации](symbols-0202.md#sym-201091)

<a id="sym-201116"></a>

## Mdl::FApiContext::AddResourceSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 120 · prototype

```
void Mdl::FApiContext::AddResourceSearchPath(const FString & ResourcesPath)
```

[Разбор связанной реализации](symbols-0202.md#sym-201092)

<a id="sym-201117"></a>

## Mdl::FApiContext::RemoveResourceSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 121 · prototype

```
void Mdl::FApiContext::RemoveResourceSearchPath(const FString & ResourcesPath)
```

[Разбор связанной реализации](symbols-0202.md#sym-201093)

<a id="sym-201118"></a>

## Mdl::FApiContext::LoadModule

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 123 · prototype

```
bool Mdl::FApiContext::LoadModule(const FString & InFilePath,FMaterialCollection & OutMaterials)
```

[Разбор связанной реализации](symbols-0202.md#sym-201094)

<a id="sym-201119"></a>

## Mdl::FApiContext::UnloadModule

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 124 · prototype

```
bool Mdl::FApiContext::UnloadModule(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0202.md#sym-201095)

<a id="sym-201120"></a>

## Mdl::FApiContext::GetDistiller

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 126 · prototype

```
FMaterialDistiller * Mdl::FApiContext::GetDistiller()
```

[Разбор связанной реализации](symbols-0202.md#sym-201124)

<a id="sym-201121"></a>

## Mdl::FApiContext::GetLogMessages

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 128 · prototype

```
TArray<MDLImporterLogging::FLogMessage> Mdl::FApiContext::GetLogMessages() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201097)

<a id="sym-201122"></a>

## Mdl::FApiContext::LogInfo

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 131 · prototype

```
void Mdl::FApiContext::LogInfo()
```

[Разбор связанной реализации](symbols-0202.md#sym-201096)

<a id="sym-201123"></a>

## Mdl::Detail::GetFactory

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 148 · function

```
mi::neuraylib::IMdl_factory * Mdl::Detail::GetFactory(const IApiContext & Context)
```

AST · строки 148–151

```
150 Возвращает static_cast<const FApiContext&>(Context).FactoryHandle.get()
```

<a id="sym-201124"></a>

## Mdl::FApiContext::GetDistiller

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ApiContext.h, строка 154 · function

```
FMaterialDistiller * Mdl::FApiContext::GetDistiller()
```

Возвращает результат DistillerPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает DistillerPtr.Get()
```

<a id="sym-201125"></a>

## Mdl::FArgumentGetter::FArgumentGetter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ArgumentGetter.h, строка 21 · function

```
Mdl::FArgumentGetter::FArgumentGetter(const mi::neuraylib::ICompiled_material * Material,mi::base::Handle<const mi::neuraylib::IExpression_direct_call> & ParentCall)
```

AST · строки 21–25

```
22 Инициализирует — : Material(Material) , ParentCall(ParentCall)
24 Пустое тело функции.
```

<a id="sym-201126"></a>

## Mdl::FArgumentGetter::Get

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ArgumentGetter.h, строка 27 · function

```
const mi::neuraylib::IExpression * Mdl::FArgumentGetter::Get(const char * ArgumentName)
```

AST · строки 27–30

```
29 Возвращает Lookup::GetArgument(Material, ParentCall.get(), ArgumentName)
```

<a id="sym-201127"></a>

## Mdl::FArgumentGetter::Get

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ArgumentGetter.h, строка 32 · function

```
const mi::neuraylib::IExpression * Mdl::FArgumentGetter::Get(const char * InSubPath,const char * InArgumentName)
```

AST · строки 32–36

```
34 Объявляет — mi::base::Handle<const mi::neuraylib::IExpression_direct_call> TmpCall(Lookup::GetCall(InSubPath, Material, ParentCall.get()));
35 Возвращает Lookup::GetArgument(Material, TmpCall.get(), InArgumentName)
```

<a id="sym-201128"></a>

## Mdl::FArgumentGetter::GetFromSubPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/ArgumentGetter.h, строка 38 · function

```
const mi::neuraylib::IExpression * Mdl::FArgumentGetter::GetFromSubPath(const char * ArgumentName)
```

AST · строки 38–41

```
40 Возвращает Get(TCHAR_TO_ANSI(*SubPath), ArgumentName)
```

<a id="sym-201129"></a>

## __anon3fcb1b8d0111::SetValueFrom

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 31 · function

```
bool __anon3fcb1b8d0111::SetValueFrom(const mi::IData & ValueData,OutputType & OutValue,SetFunc Func)
```

AST · строки 31–45

```
33 Объявляет — InputType InValue;
34 Если (mi::get_value(&ValueData, InValue) == 0)
36   Объявляет — const auto DefaultValue = OutValue;
37   Вызывает Func(InValue, OutValue)
38   Возвращает OutValue != DefaultValue
41 Вызывает checkSlow(false)
42 Вызывает UE_LOGF(LogMDLImporter, Error, "Dynamic type doesn't have correct Value type : %s", ValueData.get_type_name())
44 Возвращает false
```

<a id="sym-201130"></a>

## Mdl::FBakeParam::FBakeParam

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 49 · function

```
Mdl::FBakeParam::FBakeParam()
```

AST · строки 49–55

```
50 Инициализирует — : Id(0) , RemapFunc(nullptr) , InputExpression(nullptr) , ExpressionData(nullptr)
54 Пустое тело функции.
```

<a id="sym-201131"></a>

## Mdl::FBakeParam::FBakeParam

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 57 · function

```
Mdl::FBakeParam::FBakeParam(int Id,FMaterial::FExpressionEntry & ExpressionEntry,Common::FTextureProperty & TextureEntry,EValueType ValueType,FRemapFunc RemapFunc)
```

AST · строки 57–66

```
59 Инициализирует — : Id(Id) , ValueType(ValueType) , RemapFunc(RemapFunc) , InputExpression(nullptr) , BakedTextureData(CreateTextureBakeData(TextureEntry.Path, TextureEntry.Source)) , ExpressionData(&ExpressionEntry)
65 Пустое тело функции.
```

<a id="sym-201132"></a>

## Mdl::FBakeParam::SetExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 68 · function

```
bool Mdl::FBakeParam::SetExpression(UMaterialExpression * Expression,bool bIsTexture,int32 Index)
```

AST · строки 68–78

```
70 Вызывает check(ExpressionData)
71 Если (!ExpressionData)
72   Возвращает false
74 Записывает в ExpressionData->Expression значение Expression
75 Записывает в ExpressionData->Index значение Index
76 Записывает в ExpressionData->bIsTexture значение bIsTexture
77 Возвращает true
```

<a id="sym-201133"></a>

## Mdl::FBakeParam::SetBakedValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 80 · function

```
bool Mdl::FBakeParam::SetBakedValue(mi::IData & ValueData)
```

AST · строки 80–94

```
82 Если (!BakedData.IsValid())
84   Возвращает false
87 Если (RemapFunc)
89   Вызывает RemapFunc(ValueData)
92 Вызывает BakedData->SetValue(ValueData)
93 Возвращает true
```

<a id="sym-201134"></a>

## Mdl::FBakeParam::SetBakedTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 96 · function

```
bool Mdl::FBakeParam::SetBakedTexture(const FString & Name,mi::neuraylib::ICanvas & CanvasData)
```

AST · строки 96–115

```
98 Если (!BakedTextureData.IsValid())
100   Возвращает false
103 Если (RemapFunc)
105   Вызывает RemapFunc(CanvasData)
108 Объявляет — mi::base::Handle<const mi::neuraylib::ITile> Tile(CanvasData.get_tile());
109 Объявляет — const mi::Float32* Buffer = static_cast<const mi::Float32*>(Tile->get_data());
111 Вызывает BakedTextureData->SetName(Name)
112 Объявляет — const int Channels = Mdl::Util::GetChannelCount(CanvasData);
113 Вызывает BakedTextureData->SetData(Buffer, Tile->get_resolution_x(), Tile->get_resolution_y(), Channels)
114 Возвращает true
```

<a id="sym-201135"></a>

## Mdl::FBakeTextureData::FBakeTextureData

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 117 · function

```
Mdl::FBakeTextureData::FBakeTextureData(FString & Name,FTextureSourcePtr & Source)
```

AST · строки 117–122

```
118 Инициализирует — : Name(Name) , Source(Source)
121 Вызывает check(Source == nullptr)
```

<a id="sym-201136"></a>

## Mdl::FBakeTextureData::SetName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 124 · function

```
void Mdl::FBakeTextureData::SetName(const FString & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в Name значение InName
```

<a id="sym-201137"></a>

## Mdl::FBakeTextureData::SetData

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 129 · function

```
void Mdl::FBakeTextureData::SetData(const float * InData,int InWidth,int InHeight,int InChannels)
```

AST · строки 129–133

```
131 Вызывает check(Source == nullptr)
132 Записывает в Source значение Common::CreateTextureSource(InData, InWidth, InHeight, InChannels, true)
```

<a id="sym-201138"></a>

## Mdl::Detail::FBakedFloatValue::SetValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 137 · function

```
bool Mdl::Detail::FBakedFloatValue::SetValue(const mi::IData & ValueData)
```

AST · строки 137–143

```
139 Возвращает SetValueFrom<mi::Float32, float>(ValueData, BakeDst, [](const mi::Float32& InValue, float& OutValue) { OutValue = InValue; checkSlow(InValue >= 0.f); })
```

<a id="sym-201139"></a>

## Mdl::Detail::FBakedFloatValue::SetValue::__anon3fcb1b8d0202

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 139 · function

```
Mdl::Detail::FBakedFloatValue::SetValue::__anon3fcb1b8d0202(const mi::Float32& InValue, float& OutValue)
```

Лямбда AST · строки 139–142

```
139 Захват лямбды — []
140 Записывает в OutValue значение InValue
141 Вызывает checkSlow(InValue >= 0.f)
```

<a id="sym-201140"></a>

## Mdl::Detail::FBakedVectorValue::SetValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 145 · function

```
bool Mdl::Detail::FBakedVectorValue::SetValue(const mi::IData & ValueData)
```

AST · строки 145–152

```
147 Возвращает SetValueFrom<mi::Color, FVector3f>(ValueData, BakeDst, [](const mi::Color& InValue, FVector3f& OutValue) { OutValue.X = InValue.r; OutValue.Y = InValue.g; OutValue.Z = InValue.b; })
```

<a id="sym-201141"></a>

## Mdl::Detail::FBakedVectorValue::SetValue::__anon3fcb1b8d0302

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 147 · function

```
Mdl::Detail::FBakedVectorValue::SetValue::__anon3fcb1b8d0302(const mi::Color& InValue, FVector3f& OutValue)
```

Лямбда AST · строки 147–151

```
147 Захват лямбды — []
148 Записывает в OutValue.X значение InValue.r
149 Записывает в OutValue.Y значение InValue.g
150 Записывает в OutValue.Z значение InValue.b
```

<a id="sym-201142"></a>

## Mdl::Detail::FBakedLinearColorValue::SetValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 154 · function

```
bool Mdl::Detail::FBakedLinearColorValue::SetValue(const mi::IData & ValueData)
```

AST · строки 154–162

```
156 Возвращает SetValueFrom<mi::Color, FLinearColor>(ValueData, BakeDst, [](const mi::Color& InColor, FLinearColor& OutColor) { OutColor.R = InColor.r; OutColor.G = InColor.g; OutColor.B = InColor.b; OutColor.A = InColor.a; })
```

<a id="sym-201143"></a>

## Mdl::Detail::FBakedLinearColorValue::SetValue::__anon3fcb1b8d0402

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.cpp, строка 156 · function

```
Mdl::Detail::FBakedLinearColorValue::SetValue::__anon3fcb1b8d0402(const mi::Color& InColor, FLinearColor& OutColor)
```

Лямбда AST · строки 156–161

```
156 Захват лямбды — []
157 Записывает в OutColor.R значение InColor.r
158 Записывает в OutColor.G значение InColor.g
159 Записывает в OutColor.B значение InColor.b
160 Записывает в OutColor.A значение InColor.a
```

<a id="sym-201144"></a>

## Mdl::IBakeDestination::~IBakeDestination

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 31 · prototype

```
Mdl::IBakeDestination::~IBakeDestination()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-201145"></a>

## Mdl::IBakeDestination::SetValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 33 · prototype

```
bool Mdl::IBakeDestination::SetValue(const mi::IData & ValueData)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201146"></a>

## Mdl::FBakeTextureData::FBakeTextureData

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 41 · prototype

```
Mdl::FBakeTextureData::FBakeTextureData(FString & Name,FTextureSourcePtr & Source)
```

[Разбор связанной реализации](symbols-0202.md#sym-201135)

<a id="sym-201147"></a>

## Mdl::FBakeTextureData::SetName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 43 · prototype

```
void Mdl::FBakeTextureData::SetName(const FString & Name)
```

[Разбор связанной реализации](symbols-0202.md#sym-201136)

<a id="sym-201148"></a>

## Mdl::FBakeTextureData::SetData

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 44 · prototype

```
void Mdl::FBakeTextureData::SetData(const float * Data,int Width,int Height,int Channels)
```

[Разбор связанной реализации](symbols-0202.md#sym-201137)

<a id="sym-201149"></a>

## Mdl::FBakeParam::FBakeParam

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 63 · prototype

```
Mdl::FBakeParam::FBakeParam()
```

[Разбор связанной реализации](symbols-0202.md#sym-201130)

<a id="sym-201150"></a>

## Mdl::FBakeParam::FBakeParam

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 65 · prototype

```
Mdl::FBakeParam::FBakeParam(int Id,FMaterial::FExpressionEntry & ExpressionEntry,Common::FTextureProperty & TextureEntry,EValueType ValueType,FRemapFunc RemapFunc=nullptr)
```

[Разбор связанной реализации](symbols-0202.md#sym-201131)

<a id="sym-201151"></a>

## Mdl::FBakeParam::FBakeParam

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 72 · prototype

```
Mdl::FBakeParam::FBakeParam(int Id,FMaterial::TPropertyEntry<T,D> & Map,FRemapFunc RemapFunc=nullptr)
```

[Разбор связанной реализации](symbols-0202.md#sym-201165)

<a id="sym-201152"></a>

## Mdl::FBakeParam::FBakeParam

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 75 · prototype

```
Mdl::FBakeParam::FBakeParam(int Id,FMaterial::TMapEntry<T,D> & Map,FRemapFunc RemapFunc=nullptr)
```

[Разбор связанной реализации](symbols-0202.md#sym-201166)

<a id="sym-201153"></a>

## Mdl::FBakeParam::SetExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 78 · prototype

```
bool Mdl::FBakeParam::SetExpression(UMaterialExpression * Expression,bool bIsTexture,int32 Index)
```

[Разбор связанной реализации](symbols-0202.md#sym-201132)

Комментарий исходника

```
@note The remap function will be ignored.
```

<a id="sym-201154"></a>

## Mdl::FBakeParam::SetBakedValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 80 · prototype

```
bool Mdl::FBakeParam::SetBakedValue(mi::IData & ValueData)
```

[Разбор связанной реализации](symbols-0202.md#sym-201133)

Комментарий исходника

```
@note Will remap the baked value via the remap function.
```

<a id="sym-201155"></a>

## Mdl::FBakeParam::SetBakedTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 82 · prototype

```
bool Mdl::FBakeParam::SetBakedTexture(const FString & Name,mi::neuraylib::ICanvas & CanvasData)
```

[Разбор связанной реализации](symbols-0202.md#sym-201134)

Комментарий исходника

```
@note Will remap the canvas via the remap function.
```

<a id="sym-201156"></a>

## Mdl::FBakeParam::HasBakedData

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 84 · prototype

```
bool Mdl::FBakeParam::HasBakedData() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201167)

<a id="sym-201157"></a>

## Mdl::FBakeParam::HasBakedTextureData

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 85 · prototype

```
bool Mdl::FBakeParam::HasBakedTextureData() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201168)

<a id="sym-201158"></a>

## Mdl::FBakeParam::CreateTextureBakeData

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 88 · function

```
FBakeTextureData * Mdl::FBakeParam::CreateTextureBakeData(FString & Path,FBakeTextureData::FTextureSourcePtr & Source)
```

AST · строки 88–96

```
90 Если (Source)
92   Вызывает UE_LOGF(LogMDLImporter, Log, "The texture was already baked: %ls", *Path)
93   Возвращает nullptr
95 Возвращает new FBakeTextureData(Path, Source)
```

<a id="sym-201159"></a>

## Mdl::Detail::FBakedFloatValue::FBakedFloatValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 111 · function

```
Mdl::Detail::FBakedFloatValue::FBakedFloatValue(float & Dst)
```

AST · строки 111–114

```
112 Инициализирует — : BakeDst(Dst)
113 Пустое тело функции.
```

<a id="sym-201160"></a>

## Mdl::Detail::FBakedFloatValue::SetValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 115 · prototype

```
bool Mdl::Detail::FBakedFloatValue::SetValue(const mi::IData & ValueData)
```

[Разбор связанной реализации](symbols-0202.md#sym-201138)

<a id="sym-201161"></a>

## Mdl::Detail::FBakedVectorValue::FBakedVectorValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 123 · function

```
Mdl::Detail::FBakedVectorValue::FBakedVectorValue(FVector3f & Dst)
```

AST · строки 123–126

```
124 Инициализирует — : BakeDst(Dst)
125 Пустое тело функции.
```

<a id="sym-201162"></a>

## Mdl::Detail::FBakedVectorValue::SetValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 127 · prototype

```
bool Mdl::Detail::FBakedVectorValue::SetValue(const mi::IData & ValueData)
```

[Разбор связанной реализации](symbols-0202.md#sym-201140)

<a id="sym-201163"></a>

## Mdl::Detail::FBakedLinearColorValue::FBakedLinearColorValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 135 · function

```
Mdl::Detail::FBakedLinearColorValue::FBakedLinearColorValue(FLinearColor & Dst)
```

AST · строки 135–138

```
136 Инициализирует — : BakeDst(Dst)
137 Пустое тело функции.
```

<a id="sym-201164"></a>

## Mdl::Detail::FBakedLinearColorValue::SetValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 139 · prototype

```
bool Mdl::Detail::FBakedLinearColorValue::SetValue(const mi::IData & ValueData)
```

[Разбор связанной реализации](symbols-0202.md#sym-201142)

<a id="sym-201165"></a>

## Mdl::FBakeParam::FBakeParam

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 169 · function

```
Mdl::FBakeParam::FBakeParam(int Id,FMaterial::TPropertyEntry<T,D> & PropertyEntry,FRemapFunc RemapFunc)
```

AST · строки 169–180

```
170 Инициализирует — : Id(Id) , RemapFunc(RemapFunc) , InputExpression(nullptr) , ExpressionData(&PropertyEntry.ExpressionData)
175 Операция — typedef Detail::TGetValueTypeHelper<typename FMaterial::TMapEntry<T, D>::Type> GetValueHelper;
176 Операция — typedef typename GetValueHelper::BakeType BakeType;
178 Записывает в ValueType значение GetValueHelper::TypeValue
179 Записывает в BakedData значение TSharedPtr<IBakeDestination>(new BakeType(PropertyEntry.Value))
```

<a id="sym-201166"></a>

## Mdl::FBakeParam::FBakeParam

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 183 · function

```
Mdl::FBakeParam::FBakeParam(int Id,FMaterial::TMapEntry<T,D> & MapEntry,FRemapFunc RemapFunc)
```

AST · строки 183–195

```
184 Инициализирует — : Id(Id) , RemapFunc(RemapFunc) , InputExpression(nullptr) , BakedTextureData(CreateTextureBakeData(MapEntry.Texture.Path, MapEntry.Texture.Source)) , ExpressionData(&MapEntry.ExpressionData)
190 Операция — typedef Detail::TGetValueTypeHelper<typename FMaterial::TMapEntry<T, D>::Type> GetValueHelper;
191 Операция — typedef typename GetValueHelper::BakeType BakeType;
193 Записывает в ValueType значение GetValueHelper::TypeValue
194 Записывает в BakedData значение TSharedPtr<IBakeDestination>(new BakeType(MapEntry.Value))
```

<a id="sym-201167"></a>

## Mdl::FBakeParam::HasBakedData

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 197 · function

```
bool Mdl::FBakeParam::HasBakedData() const
```

Возвращает результат BakedData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает BakedData.IsValid()
```

<a id="sym-201168"></a>

## Mdl::FBakeParam::HasBakedTextureData

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/BakeParam.h, строка 202 · function

```
bool Mdl::FBakeParam::HasBakedTextureData() const
```

Возвращает результат BakedTextureData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает BakedTextureData.IsValid()
```

<a id="sym-201169"></a>

## Mdl::ToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Common.h, строка 47 · prototype

```
const TCHAR * Mdl::ToString(EValueType Type)
```

[Разбор связанной реализации](symbols-0202.md#sym-201352)

<a id="sym-201170"></a>

## Mdl::ToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Common.h, строка 48 · prototype

```
const TCHAR * Mdl::ToString(EParameterType Type)
```

[Разбор связанной реализации](symbols-0202.md#sym-201353)

<a id="sym-201171"></a>

## Mdl::ComponentCount

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Common.h, строка 49 · prototype

```
uint32 Mdl::ComponentCount(EValueType Type)
```

[Разбор связанной реализации](symbols-0202.md#sym-201354)

<a id="sym-201172"></a>

## Mdl::Detail::FCheckRes::FCheckRes

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Common.h, строка 67 · function

```
Mdl::Detail::FCheckRes::FCheckRes(int Result)
```

AST · строки 67–74

```
69 Если (Result)
71   Вызывает checkSlow(false)
72   Вызывает UE_LOGF(LogMDLImporter, Error, "Function returned: %d at line: %d", Result, LineNumber)
```

<a id="sym-201173"></a>

## Mdl::IMapDistilHandler::~IMapDistilHandler

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MapDistilHandler.h, строка 24 · prototype

```
Mdl::IMapDistilHandler::~IMapDistilHandler()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-201174"></a>

## Mdl::IMapDistilHandler::PreImport

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MapDistilHandler.h, строка 26 · prototype

```
void Mdl::IMapDistilHandler::PreImport(const mi::neuraylib::IMaterial_definition & MDLMaterialDefinition,const mi::neuraylib::ICompiled_material & MDLMaterial,mi::neuraylib::ITransaction & MDLTransaction)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201175"></a>

## Mdl::IMapDistilHandler::Import

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MapDistilHandler.h, строка 33 · prototype

```
bool Mdl::IMapDistilHandler::Import(const FString & MapName,bool bIsTexture,Mdl::FBakeParam & MapBakeParam)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201176"></a>

## Mdl::IMapDistilHandler::PostImport

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MapDistilHandler.h, строка 35 · prototype

```
void Mdl::IMapDistilHandler::PostImport()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201177"></a>

## Mdl::FMaterial::FExpressionEntry::FExpressionEntry

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 36 · function

```
Mdl::FMaterial::FExpressionEntry::FExpressionEntry()
```

AST · строки 36–41

```
37 Инициализирует — : Expression(nullptr) , Index(0) , bIsTexture(false)
40 Пустое тело функции.
```

<a id="sym-201178"></a>

## Mdl::FMaterial::TPropertyEntry::TPropertyEntry

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 54 · function

```
Mdl::FMaterial::TPropertyEntry::TPropertyEntry()
```

AST · строки 54–57

```
55 Инициализирует — : Value(DefaultValue / 255.f)
56 Пустое тело функции.
```

<a id="sym-201179"></a>

## Mdl::FMaterial::TPropertyEntry::WasProcessed

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 60 · prototype

```
bool Mdl::FMaterial::TPropertyEntry::WasProcessed() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201204)

Комментарий исходника

```
Returns true if a value was baked or an expression created.
```

<a id="sym-201180"></a>

## Mdl::FMaterial::TPropertyEntry::WasValueBaked

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 62 · prototype

```
bool Mdl::FMaterial::TPropertyEntry::WasValueBaked() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201203)

Комментарий исходника

```
Returns true if a map parameter was baked and the baked value is different from the default one.
```

<a id="sym-201181"></a>

## Mdl::FMaterial::TPropertyEntry::HasExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 63 · prototype

```
bool Mdl::FMaterial::TPropertyEntry::HasExpression() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201205)

<a id="sym-201182"></a>

## Mdl::FMaterial::TMapEntry::WasProcessed

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 73 · prototype

```
bool Mdl::FMaterial::TMapEntry::WasProcessed() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201206)

Комментарий исходника

```
Returns true if a texture was baked or an expression created.
```

<a id="sym-201183"></a>

## Mdl::FMaterial::TMapEntry::HasTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 74 · prototype

```
bool Mdl::FMaterial::TMapEntry::HasTexture() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201207)

<a id="sym-201184"></a>

## Mdl::FMaterial::FNormalMapEntry::FNormalMapEntry

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 84 · function

```
Mdl::FMaterial::FNormalMapEntry::FNormalMapEntry()
```

AST · строки 84–87

```
85 Инициализирует — : Strength(1.f)
86 Пустое тело функции.
```

<a id="sym-201185"></a>

## Mdl::FMaterial::FNormalMapEntry::WasProcessed

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 90 · prototype

```
bool Mdl::FMaterial::FNormalMapEntry::WasProcessed() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201208)

Комментарий исходника

```
Returns true if a texture was baked or an expression created.
```

<a id="sym-201186"></a>

## Mdl::FMaterial::FNormalMapEntry::HasExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 91 · prototype

```
bool Mdl::FMaterial::FNormalMapEntry::HasExpression() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201209)

<a id="sym-201187"></a>

## Mdl::FMaterial::FTextureArrayEntry::FTextureArrayEntry

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 103 · function

```
Mdl::FMaterial::FTextureArrayEntry::FTextureArrayEntry()
```

AST · строки 103–107

```
104 Инициализирует — : Depth(0) , Size(0)
106 Пустое тело функции.
```

<a id="sym-201188"></a>

## Mdl::FMaterial::FCarpaintEntry::FThetaSliceLUT::FThetaSliceLUT

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 122 · function

```
Mdl::FMaterial::FCarpaintEntry::FThetaSliceLUT::FThetaSliceLUT()
```

AST · строки 122–125

```
123 Инициализирует — : TexelSize(0.f)
124 Пустое тело функции.
```

<a id="sym-201189"></a>

## Mdl::FMaterial::FCarpaintEntry::FCarpaintEntry

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 135 · function

```
Mdl::FMaterial::FCarpaintEntry::FCarpaintEntry()
```

AST · строки 135–141

```
136 Инициализирует — : NumThetaI(0) , NumThetaF(0) , MaxThetaI(0) , bEnabled(false)
140 Пустое тело функции.
```

<a id="sym-201190"></a>

## Mdl::FMaterial::GetBaseName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 151 · function

```
FString Mdl::FMaterial::GetBaseName()
```

AST · строки 151–154

```
153 Возвращает BaseName
```

<a id="sym-201191"></a>

## Mdl::FMaterial::FMaterial

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 183 · prototype

```
Mdl::FMaterial::FMaterial()
```

[Разбор связанной реализации](symbols-0202.md#sym-201197)

<a id="sym-201192"></a>

## Mdl::FMaterial::ExecutePostProcess

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 185 · prototype

```
void Mdl::FMaterial::ExecutePostProcess()
```

[Разбор связанной реализации](symbols-0202.md#sym-201199)

<a id="sym-201193"></a>

## Mdl::FMaterial::Disable

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 186 · prototype

```
void Mdl::FMaterial::Disable()
```

[Разбор связанной реализации](symbols-0202.md#sym-201200)

<a id="sym-201194"></a>

## Mdl::FMaterial::IsDisabled

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 187 · prototype

```
bool Mdl::FMaterial::IsDisabled() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201201)

<a id="sym-201195"></a>

## Mdl::FMaterial::SetPreferredSize

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 189 · prototype

```
void Mdl::FMaterial::SetPreferredSize(int Width,int Height)
```

[Разбор связанной реализации](symbols-0202.md#sym-201202)

<a id="sym-201196"></a>

## Mdl::FMaterial::operator ==

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 191 · prototype

```
bool Mdl::FMaterial::operator ==(const FMaterial & Other) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201198)

<a id="sym-201197"></a>

## Mdl::FMaterial::FMaterial

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 194 · function

```
Mdl::FMaterial::FMaterial()
```

AST · строки 194–215

```
195 Инициализирует — : PreferredWidth(0) , PreferredHeight(0) , TilingFactor(1.f) , Tiling(1.f, 1.f)
200 Объявляет — using namespace Common;
202 Вызывает BaseColor.Texture.SetTextureMode(ETextureMode::Color)
203 Вызывает Metallic.Texture.SetTextureMode(ETextureMode::Grayscale)
204 Вызывает Specular.Texture.SetTextureMode(ETextureMode::Grayscale)
205 Вызывает Roughness.Texture.SetTextureMode(ETextureMode::Grayscale)
206 Вызывает Opacity.Texture.SetTextureMode(ETextureMode::Grayscale)
207 Вызывает Emission.Texture.SetTextureMode(ETextureMode::Color)
208 Вызывает Scattering.Texture.SetTextureMode(ETextureMode::Color)
209 Вызывает Normal.Texture.SetTextureMode(ETextureMode::Normal)
210 Вызывает Displacement.Texture.SetTextureMode(ETextureMode::Displace)
212 Вызывает Clearcoat.Roughness.Texture.SetTextureMode(ETextureMode::Grayscale)
213 Вызывает Clearcoat.Weight.Texture.SetTextureMode(ETextureMode::Grayscale)
214 Вызывает Clearcoat.Normal.Texture.SetTextureMode(ETextureMode::Normal)
```

<a id="sym-201198"></a>

## Mdl::FMaterial::operator ==

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 217 · function

```
bool Mdl::FMaterial::operator ==(const FMaterial & Other) const
```

AST · строки 217–220

```
219 Возвращает Id == Other.Id && Name == Other.Name
```

<a id="sym-201199"></a>

## Mdl::FMaterial::ExecutePostProcess

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 222 · function

```
void Mdl::FMaterial::ExecutePostProcess()
```

AST · строки 222–228

```
224 Если (PostProcessFunction)
226   Вызывает PostProcessFunction(*this)
```

<a id="sym-201200"></a>

## Mdl::FMaterial::Disable

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 230 · function

```
void Mdl::FMaterial::Disable()
```

Передаёт управление Name.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает Name.Empty()
```

<a id="sym-201201"></a>

## Mdl::FMaterial::IsDisabled

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 235 · function

```
bool Mdl::FMaterial::IsDisabled() const
```

Возвращает результат Name.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает Name.IsEmpty()
```

<a id="sym-201202"></a>

## Mdl::FMaterial::SetPreferredSize

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 240 · function

```
void Mdl::FMaterial::SetPreferredSize(int Width,int Height)
```

AST · строки 240–245

```
243 Записывает в PreferredWidth значение Common::HighestPowerofTwo(Width)
244 Записывает в PreferredHeight значение Common::HighestPowerofTwo(Height)
```

<a id="sym-201203"></a>

## Mdl::FMaterial::TPropertyEntry::WasValueBaked

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 250 · function

```
bool Mdl::FMaterial::TPropertyEntry::WasValueBaked() const
```

Границы Ctags · строки 250–254

```
252 Объявляет — TPropertyEntry Default;
253 Возвращает Value != Default.Value
```

<a id="sym-201204"></a>

## Mdl::FMaterial::TPropertyEntry::WasProcessed

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 257 · function

```
bool Mdl::FMaterial::TPropertyEntry::WasProcessed() const
```

Границы Ctags · строки 257–260

```
259 Возвращает WasValueBaked() || ExpressionData.Expression != nullptr
```

<a id="sym-201205"></a>

## Mdl::FMaterial::TPropertyEntry::HasExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 263 · function

```
bool Mdl::FMaterial::TPropertyEntry::HasExpression() const
```

Результат определяет оператор != для левого операнда ExpressionData.Expression и правого операнда nullptr.

Границы Ctags · строки 263–266

```
265 Возвращает ExpressionData.Expression != nullptr
```

<a id="sym-201206"></a>

## Mdl::FMaterial::TMapEntry::WasProcessed

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 269 · function

```
bool Mdl::FMaterial::TMapEntry::WasProcessed() const
```

Границы Ctags · строки 269–272

```
271 Возвращает !Texture.Path.IsEmpty() || this->ExpressionData.Expression != nullptr
```

<a id="sym-201207"></a>

## Mdl::FMaterial::TMapEntry::HasTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 275 · function

```
bool Mdl::FMaterial::TMapEntry::HasTexture() const
```

Границы Ctags · строки 275–278

```
277 Возвращает !Texture.Path.IsEmpty() || (this->ExpressionData.Expression && this->ExpressionData.bIsTexture)
```

<a id="sym-201208"></a>

## Mdl::FMaterial::FNormalMapEntry::WasProcessed

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 280 · function

```
bool Mdl::FMaterial::FNormalMapEntry::WasProcessed() const
```

Границы Ctags · строки 280–283

```
282 Возвращает !Texture.Path.IsEmpty() || ExpressionData.Expression != nullptr
```

<a id="sym-201209"></a>

## Mdl::FMaterial::FNormalMapEntry::HasExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Material.h, строка 285 · function

```
bool Mdl::FMaterial::FNormalMapEntry::HasExpression() const
```

Результат определяет оператор != для левого операнда ExpressionData.Expression и правого операнда nullptr.

Границы Ctags · строки 285–288

```
287 Возвращает ExpressionData.Expression != nullptr
```

<a id="sym-201210"></a>

## Mdl::FMaterialCollection::Count

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 13 · prototype

```
int32 Mdl::FMaterialCollection::Count() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201222)

<a id="sym-201211"></a>

## Mdl::FMaterialCollection::Create

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 15 · prototype

```
FMaterial & Mdl::FMaterialCollection::Create()
```

[Разбор связанной реализации](symbols-0202.md#sym-201224)

<a id="sym-201212"></a>

## Mdl::FMaterialCollection::Reserve

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 16 · prototype

```
void Mdl::FMaterialCollection::Reserve(int32 Count)
```

[Разбор связанной реализации](symbols-0202.md#sym-201223)

<a id="sym-201213"></a>

## Mdl::FMaterialCollection::Remove

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 17 · prototype

```
void Mdl::FMaterialCollection::Remove(const FMaterial & Material)
```

[Разбор связанной реализации](symbols-0202.md#sym-201225)

<a id="sym-201214"></a>

## Mdl::FMaterialCollection::RemoveAt

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 18 · prototype

```
void Mdl::FMaterialCollection::RemoveAt(int32 Index)
```

[Разбор связанной реализации](symbols-0202.md#sym-201226)

<a id="sym-201215"></a>

## Mdl::FMaterialCollection::operator []

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 20 · prototype

```
FMaterial & Mdl::FMaterialCollection::operator [](int32 Index)
```

[Разбор связанной реализации](symbols-0202.md#sym-201227)

<a id="sym-201216"></a>

## Mdl::FMaterialCollection::operator []

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 21 · prototype

```
const FMaterial & Mdl::FMaterialCollection::operator [](int32 Index) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201228)

<a id="sym-201217"></a>

## Mdl::FMaterialCollection::FindByPredicate

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 24 · prototype

```
const FMaterial * Mdl::FMaterialCollection::FindByPredicate(Predicate Pred) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201229)

<a id="sym-201218"></a>

## Mdl::FMaterialCollection::begin

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 34 · function

```
TArray<FMaterial>::RangedForIteratorType Mdl::FMaterialCollection::begin()
```

Возвращает результат Data.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 34–37

```
36 Возвращает Data.begin()
```

<a id="sym-201219"></a>

## Mdl::FMaterialCollection::begin

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 38 · function

```
TArray<FMaterial>::RangedForConstIteratorType Mdl::FMaterialCollection::begin() const
```

Возвращает результат Data.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–41

```
40 Возвращает Data.begin()
```

<a id="sym-201220"></a>

## Mdl::FMaterialCollection::end

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 42 · function

```
TArray<FMaterial>::RangedForIteratorType Mdl::FMaterialCollection::end()
```

Возвращает результат Data.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–45

```
44 Возвращает Data.end()
```

<a id="sym-201221"></a>

## Mdl::FMaterialCollection::end

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 46 · function

```
TArray<FMaterial>::RangedForConstIteratorType Mdl::FMaterialCollection::end() const
```

Возвращает результат Data.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 46–49

```
48 Возвращает Data.end()
```

<a id="sym-201222"></a>

## Mdl::FMaterialCollection::Count

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 52 · function

```
int32 Mdl::FMaterialCollection::Count() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Data.Num()
```

<a id="sym-201223"></a>

## Mdl::FMaterialCollection::Reserve

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 57 · function

```
void Mdl::FMaterialCollection::Reserve(int32 Count)
```

Передаёт управление Data.Reserve с аргументами Count. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Data.Reserve(Count)
```

<a id="sym-201224"></a>

## Mdl::FMaterialCollection::Create

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 62 · function

```
FMaterial & Mdl::FMaterialCollection::Create()
```

Возвращает результат Data.Emplace_GetRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–65

```
64 Возвращает Data.Emplace_GetRef()
```

<a id="sym-201225"></a>

## Mdl::FMaterialCollection::Remove

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 67 · function

```
void Mdl::FMaterialCollection::Remove(const FMaterial & Material)
```

Передаёт управление Data.Remove с аргументами Material. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Data.Remove(Material)
```

<a id="sym-201226"></a>

## Mdl::FMaterialCollection::RemoveAt

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 72 · function

```
void Mdl::FMaterialCollection::RemoveAt(int32 Index)
```

Передаёт управление Data.RemoveAt с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Data.RemoveAt(Index)
```

<a id="sym-201227"></a>

## Mdl::FMaterialCollection::operator []

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 77 · function

```
FMaterial & Mdl::FMaterialCollection::operator [](int32 Index)
```

Возвращает результат индексирования Data значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Data.

Границы Ctags · строки 77–80

```
79 Возвращает Data[Index]
```

<a id="sym-201228"></a>

## Mdl::FMaterialCollection::operator []

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 82 · function

```
const FMaterial & Mdl::FMaterialCollection::operator [](int32 Index) const
```

Возвращает результат индексирования Data значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Data.

Границы Ctags · строки 82–85

```
84 Возвращает Data[Index]
```

<a id="sym-201229"></a>

## Mdl::FMaterialCollection::FindByPredicate

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialCollection.h, строка 88 · function

```
const FMaterial * Mdl::FMaterialCollection::FindByPredicate(Predicate Pred) const
```

Возвращает результат Data.FindByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Data.FindByPredicate(Pred)
```

<a id="sym-201230"></a>

## Mdl::__anon4ea0e7a40111::CreateDistilledMaterial

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 53 · function

```
const mi::neuraylib::ICompiled_material * Mdl::__anon4ea0e7a40111::CreateDistilledMaterial(mi::neuraylib::ITransaction * Transaction,mi::neuraylib::IMdl_distiller_api * Distiller,const FString & MaterialDbName,const char * TargetModel)
```

AST · строки 53–77

```
58 Объявляет — mi::base::Handle<const mi::neuraylib::ICompiled_material> CompiledMaterial( Transaction->access<mi::neuraylib::ICompiled_material>(TCHAR_TO_ANSI(*MaterialDbName)));
61 Если (!CompiledMaterial)
63   Возвращает nullptr
66 Объявляет — mi::Sint32 Result = 0;
67 Объявляет — mi::base::Handle<const mi::neuraylib::ICompiled_material> DistilledMaterial( Distiller->distill_material(CompiledMaterial.get(), TargetModel, nullptr, &Result));
69 Записывает в MDL_CHECK_RESULT() значение Result
71 Если (DistilledMaterial)
73   Вызывает DistilledMaterial->retain()
76 Возвращает DistilledMaterial.get()
```

<a id="sym-201231"></a>

## Mdl::__anon4ea0e7a40111::RemapNormalTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 79 · function

```
void Mdl::__anon4ea0e7a40111::RemapNormalTexture(mi::base::IInterface & CanvasInterface)
```

AST · строки 79–93

```
81 Объявляет — mi::base::Handle<mi::neuraylib::ICanvas> Canvas(CanvasInterface.get_interface<mi::neuraylib::ICanvas>());
82 Если (!Canvas)
84   Завершает вызов без значения
87 Объявляет — mi::base::Handle<mi::neuraylib::ITile> Tile(Canvas->get_tile());
88 Объявляет — mi::Float32* Buffer = static_cast<mi::Float32*>(Tile->get_data());
90 Объявляет — const mi::Uint32 ChannelCount = 3;
91 Объявляет — const mi::Uint32 Count = Canvas->get_resolution_x() * Canvas->get_resolution_y() * ChannelCount;
92 Вызывает Common::RemapNormalFlipGreen(Count, Buffer)
```

<a id="sym-201232"></a>

## Mdl::__anon4ea0e7a40111::RemapRoughness

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 95 · function

```
void Mdl::__anon4ea0e7a40111::RemapRoughness(mi::base::IInterface & DataInterface)
```

AST · строки 95–120

```
97 Объявляет — mi::Float32 Value;
98 Если (mi::get_value(static_cast<mi::IData*>(&DataInterface), Value) == 0)
100   Записывает в Value значение FMath::Sqrt(Value)
101   Вызывает static_cast<mi::IFloat32&>(DataInterface).set_value(Value)
102   Завершает вызов без значения
105 Объявляет — mi::base::Handle<mi::neuraylib::ICanvas> Canvas(DataInterface.get_interface<mi::neuraylib::ICanvas>());
106 Если (!Canvas)
108   Завершает вызов без значения
111 Объявляет — mi::base::Handle<mi::neuraylib::ITile> Tile(Canvas->get_tile());
112 Объявляет — mi::Float32* Buffer = static_cast<mi::Float32*>(Tile->get_data());
114 Объявляет — const mi::Uint32 ChannelCount = 1;
115 Объявляет — const mi::Uint32 Count = Canvas->get_resolution_x() * Canvas->get_resolution_y() * ChannelCount;
116 Цикл — for (mi::Uint32 Index = 0; Index < Count; ++Index)
118   Записывает в Buffer[Index] значение FMath::Sqrt(Buffer[Index])
```

<a id="sym-201233"></a>

## Mdl::__anon4ea0e7a40111::GetParam

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 122 · function

```
FBakeParam & Mdl::__anon4ea0e7a40111::GetParam(int Id,TArray<FBakeParam> & MaterialBakeParam)
```

Границы Ctags · строки 122–126

```
124 Объявляет — FBakeParam* Found = MaterialBakeParam.FindByPredicate([Id](const FBakeParam& Param) { return Param.Id == Id; });
125 Возвращает *Found
```

<a id="sym-201234"></a>

## Mdl::__anon4ea0e7a40111::GetParam::__anon4ea0e7a40202

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 124 · function

```
Mdl::__anon4ea0e7a40111::GetParam::__anon4ea0e7a40202(const FBakeParam& Param)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [Id]
124 Возвращает Param.Id == Id
```

<a id="sym-201235"></a>

## Mdl::__anon4ea0e7a40111::GetParam

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 128 · function

```
FBakeParam & Mdl::__anon4ea0e7a40111::GetParam(EParameterType Type,TArray<FBakeParam> & MaterialBakeParam)
```

Границы Ctags · строки 128–131

```
130 Возвращает GetParam((int)Type, MaterialBakeParam)
```

<a id="sym-201236"></a>

## Mdl::__anon4ea0e7a40111::HandleMaterialSemanticUnreal

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 134 · function

```
void Mdl::__anon4ea0e7a40111::HandleMaterialSemanticUnreal(mi::neuraylib::ITransaction * Transaction,const mi::neuraylib::ICompiled_material * CompiledMaterial,TArray<FBakeParam> & BakeParams)
```

AST · строки 134–225

```
139 Объявляет — Mdl::FSemanticParser Parser("surface.scattering", Transaction, CompiledMaterial);
140 Объявляет — Mdl::FArgumentGetter ArgumentGetter(CompiledMaterial, Parser.ParentCall);
143 Если (Parser.Semantic == mi::neuraylib::IFunction_definition::DS_INTRINSIC_DF_CUSTOM_CURVE_LAYER)
146   Записывает в GetParam(EParameterType::ClearcoatWeight, BakeParams).InputBakePath значение Parser.PathPrefix + TEXT("weight")
147   Записывает в GetParam(EParameterType::ClearcoatWeight, BakeParams).InputExpression значение ArgumentGetter.Get("weight")
148   Записывает в GetParam(EParameterType::ClearcoatRoughness, BakeParams).InputBakePath значение Parser.PathPrefix + TEXT("layer.roughness_u")
149   Записывает в GetParam(EParameterType::ClearcoatRoughness, BakeParams).InputExpression значение ArgumentGetter.Get("layer", "roughness_u")
150   Записывает в GetParam(EParameterType::ClearcoatNormal, BakeParams).InputBakePath значение Parser.PathPrefix + TEXT("normal")
151   Записывает в GetParam(EParameterType::ClearcoatNormal, BakeParams).InputExpression значение ArgumentGetter.Get("normal")
153   Вызывает Parser.SetNextCall("base")
157 Если (Parser.Semantic == mi::neuraylib::IFunction_definition::DS_INTRINSIC_DF_WEIGHTED_LAYER)
160   Записывает в GetParam(EParameterType::Normal, BakeParams).InputBakePath значение Parser.PathPrefix + TEXT("normal")
161   Записывает в GetParam(EParameterType::Normal, BakeParams).InputExpression значение ArgumentGetter.Get("normal")
163   Вызывает Parser.SetNextCall("layer")
166 Если (Parser.Semantic == mi::neuraylib::IFunction_definition::DS_INTRINSIC_DF_NORMALIZED_MIX)
169   Записывает в ArgumentGetter.SubPath значение TEXT("components.1")
171   Записывает в GetParam(EParameterType::Metallic, BakeParams).InputBakePath значение Parser.PathPrefix + TEXT("components.1.weight")
172   Записывает в GetParam(EParameterType::Metallic, BakeParams).InputExpression значение ArgumentGetter.GetFromSubPath("weight")
174   Записывает в ArgumentGetter.SubPath значение TEXT("components.1.component")
176   Записывает в GetParam(EParameterType::Roughness, BakeParams).InputBakePath значение Parser.PathPrefix + TEXT("components.1.component.roughness_u")
177   Записывает в GetParam(EParameterType::Roughness, BakeParams).InputExpression значение ArgumentGetter.GetFromSubPath("roughness_u")
179   Записывает в GetParam(EParameterType::BaseColor, BakeParams).InputBakePath значение Parser.PathPrefix + TEXT("components.1.component.tint")
180   Записывает в GetParam(EParameterType::BaseColor, BakeParams).InputExpression значение ArgumentGetter.GetFromSubPath("tint")
182   Вызывает Parser.SetNextCall("components.0.component")
184 Если (Parser.Semantic == mi::neuraylib::IFunction_definition::DS_INTRINSIC_DF_CUSTOM_CURVE_LAYER)
187   Записывает в GetParam(EParameterType::Specular, BakeParams).InputBakePath значение Parser.PathPrefix + TEXT("weight")
188   Записывает в GetParam(EParameterType::Specular, BakeParams).InputExpression значение ArgumentGetter.Get("weight")
189   Если (GetParam(EParameterType::Roughness, BakeParams).InputBakePath.IsEmpty())
191     Записывает в GetParam(EParameterType::Roughness, BakeParams).InputBakePath значение Parser.PathPrefix + TEXT("layer.roughness_u")
192     Записывает в GetParam(EParameterType::Roughness, BakeParams).InputExpression значение ArgumentGetter.Get("layer", "roughness_u")
195   Вызывает Parser.SetNextCall("base")
198 Если (Parser.Semantic == mi::neuraylib::IFunction_definition::DS_INTRINSIC_DF_MICROFACET_GGX_VCAVITIES_BSDF)
200   Если (GetParam(EParameterType::Metallic, BakeParams).InputBakePath.IsEmpty())
202     Объявляет — mi::base::Handle<mi::IFloat32> Value(Transaction->create<mi::IFloat32>());
203     Вызывает Value->set_value(1.f)
204     Вызывает GetParam(EParameterType::Metallic, BakeParams).SetBakedValue(*Value)
206   Если (GetParam(EParameterType::Roughness, BakeParams).InputBakePath.IsEmpty())
208     Записывает в GetParam(EParameterType::Roughness, BakeParams).InputBakePath значение Parser.PathPrefix + TEXT("roughness_u")
209     Записывает в GetParam(EParameterType::Roughness, BakeParams).InputExpression значение ArgumentGetter.Get("roughness_u")
211   Если (GetParam(EParameterType::BaseColor, BakeParams).InputBakePath.IsEmpty())
213     Записывает в GetParam(EParameterType::BaseColor, BakeParams).InputBakePath значение Parser.PathPrefix + TEXT("tint")
214     Записывает в GetParam(EParameterType::BaseColor, BakeParams).InputExpression значение ArgumentGetter.Get("tint")
217 Иначе
217   Если (Parser.Semantic == mi::neuraylib::IFunction_definition::DS_INTRINSIC_DF_DIFFUSE_REFLECTION_BSDF)
219     Если (GetParam(EParameterType::BaseColor, BakeParams).InputBakePath.IsEmpty())
221       Записывает в GetParam(EParameterType::BaseColor, BakeParams).InputBakePath значение Parser.PathPrefix + "tint"
222       Записывает в GetParam(EParameterType::BaseColor, BakeParams).InputExpression значение ArgumentGetter.Get("tint")
```

<a id="sym-201237"></a>

## Mdl::__anon4ea0e7a40111::SetupBaseMaterial

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 227 · function

```
void Mdl::__anon4ea0e7a40111::SetupBaseMaterial(mi::neuraylib::ITransaction * Transaction,const mi::neuraylib::ICompiled_material * DistilledMaterial,Mdl::FMaterial & Material,TArray<FBakeParam> & MaterialBakeParams,float MetersPerSceneUnit)
```

AST · строки 227–313

```
233 Объявляет — TArray<FBakeParam>& BakeParams = MaterialBakeParams;
235 Вызывает BakeParams.Emplace((int)EParameterType::BaseColor, Material.BaseColor)
236 Вызывает BakeParams.Emplace((int)EParameterType::Metallic, Material.Metallic)
237 Вызывает BakeParams.Emplace((int)EParameterType::Roughness, Material.Roughness, RemapRoughness)
238 Вызывает BakeParams.Emplace((int)EParameterType::Specular, Material.Specular)
239 Вызывает BakeParams.Emplace((int)EParameterType::Opacity, Material.Opacity)
240 Вызывает BakeParams.Emplace((int)EParameterType::Normal, Material.Normal.ExpressionData, Material.Normal.Texture, // Mdl::EValueType::Float3, RemapNormalTexture)
243 Вызывает BakeParams.Emplace((int)EParameterType::Emission, Material.Emission, [&Material](mi::base::IInterface& ColorInterface) { mi::Color Color; if (mi::get_value(static_cast<mi::IData*>(&ColorInterface), Color) == 0) { Material.EmissionStrength.Value = FMath::Max(FMath::Max(Color.r, Color.g), Color.b); if (Material.EmissionStrength.Value) { Color.r /= Material.EmissionStrength.Value; Color.g /= Material.EmissionStrength.Value; Color.b /= Material.EmissionStrength.Value; static_cast<mi::IColor3&>(ColorInterface).set_value(Color); } } })
258 Вызывает BakeParams.Emplace((int)EParameterType::Displacement, Material.Displacement.ExpressionData, Material.Displacement.Texture, Mdl::EValueType::Float3, [&Material, MetersPerSceneUnit](mi::base::IInterface& ColorInterface) // { mi::base::Handle<mi::neuraylib::ICanvas> Canvas(ColorInterface.get_interface<mi::neuraylib::ICanvas>()); mi::base::Handle<mi::neuraylib::ITile> Tile(Canvas->get_tile()); const char* PixelType = Tile->get_type(); mi::Float32* Data = static_cast<mi::Float32*>(Tile->get_data()); const mi::Uint32 ChannelCount = 3; const mi::Uint32 Count = Canvas->get_resolution_x() * Canvas->get_resolution_y() * ChannelCount; float MaxValue = 0.f; for (mi::Uint32 Index = 0; Index < Count; Index += ChannelCount) { MaxValue = FMath::Max(Data[Index], MaxValue); MaxValue = FMath::Max(Data[Index + 1], MaxValue); MaxValue = FMath::Max(Data[Index + 2], MaxValue); } Material.Displacement.Strength = MaxValue / MetersPerSceneUnit; // meters to unreal units for (mi::Uint32 Index = 0; Index < Count; Index += ChannelCount) { Data[Index] = Data[Index] / MaxValue; Data[Index + 1] = Data[Index + 1] / MaxValue; Data[Index + 2] = Data[Index + 2] / MaxValue; } })
286 Вызывает BakeParams.Emplace((int)EParameterType::ClearcoatWeight, Material.Clearcoat.Weight)
287 Вызывает BakeParams.Emplace((int)EParameterType::ClearcoatRoughness, Material.Clearcoat.Roughness, RemapRoughness)
288 Вызывает BakeParams.Emplace((int)EParameterType::ClearcoatNormal, Material.Clearcoat.Normal.ExpressionData, Material.Clearcoat.Normal.Texture, Mdl::EValueType::Float3, RemapNormalTexture)
291 Вызывает BakeParams.Emplace((int)EParameterType::IOR, Material.IOR)
293 Вызывает HandleMaterialSemanticUnreal(Transaction, DistilledMaterial, MaterialBakeParams)
297 Объявляет — auto& OpacityParam = GetParam(EParameterType::Opacity, BakeParams);
299 Записывает в OpacityParam.InputBakePath значение Lookup::GetValidSubExpression("geometry.cutout_opacity", DistilledMaterial)
300 Записывает в OpacityParam.InputExpression значение DistilledMaterial->lookup_sub_expression("geometry.cutout_opacity")
303 Записывает в GetParam(EParameterType::Displacement, BakeParams).InputBakePath значение Lookup::GetValidSubExpression("geometry.displacement", DistilledMaterial)
307 Записывает в GetParam(EParameterType::IOR, BakeParams).InputBakePath значение Lookup::GetValidSubExpression("ior", DistilledMaterial)
310 Записывает в GetParam(EParameterType::Emission, BakeParams).InputBakePath значение Lookup::GetValidSubExpression("surface.emission.intensity", DistilledMaterial)
312 Записывает в GetParam(EParameterType::Emission, BakeParams).InputExpression значение DistilledMaterial->lookup_sub_expression("surface.emission.intensity")
```

<a id="sym-201238"></a>

## Mdl::__anon4ea0e7a40111::SetupBaseMaterial::__anon4ea0e7a40302

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 243 · function

```
Mdl::__anon4ea0e7a40111::SetupBaseMaterial::__anon4ea0e7a40302(mi::base::IInterface& ColorInterface)
```

Лямбда AST · строки 243–256

```
243 Захват лямбды — [&Material]
244 Объявляет — mi::Color Color;
245 Если (mi::get_value(static_cast<mi::IData*>(&ColorInterface), Color) == 0)
247   Записывает в Material.EmissionStrength.Value значение FMath::Max(FMath::Max(Color.r, Color.g), Color.b)
248   Если (Material.EmissionStrength.Value)
250     Обновляет Color.r операцией /= с Material.EmissionStrength.Value
251     Обновляет Color.g операцией /= с Material.EmissionStrength.Value
252     Обновляет Color.b операцией /= с Material.EmissionStrength.Value
253     Вызывает static_cast<mi::IColor3&>(ColorInterface).set_value(Color)
```

<a id="sym-201239"></a>

## Mdl::__anon4ea0e7a40111::SetupBaseMaterial::__anon4ea0e7a40402

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 261 · function

```
Mdl::__anon4ea0e7a40111::SetupBaseMaterial::__anon4ea0e7a40402(mi::base::IInterface& ColorInterface)
```

Лямбда AST · строки 261–284

```
260 Захват лямбды — [&Material, MetersPerSceneUnit]
262 Объявляет — mi::base::Handle<mi::neuraylib::ICanvas> Canvas(ColorInterface.get_interface<mi::neuraylib::ICanvas>());
263 Объявляет — mi::base::Handle<mi::neuraylib::ITile> Tile(Canvas->get_tile());
264 Объявляет — const char* PixelType = Tile->get_type();
265 Объявляет — mi::Float32* Data = static_cast<mi::Float32*>(Tile->get_data());
267 Объявляет — const mi::Uint32 ChannelCount = 3;
268 Объявляет — const mi::Uint32 Count = Canvas->get_resolution_x() * Canvas->get_resolution_y() * ChannelCount;
270 Объявляет — float MaxValue = 0.f;
271 Цикл — for (mi::Uint32 Index = 0; Index < Count; Index += ChannelCount)
273   Записывает в MaxValue значение FMath::Max(Data[Index], MaxValue)
274   Записывает в MaxValue значение FMath::Max(Data[Index + 1], MaxValue)
275   Записывает в MaxValue значение FMath::Max(Data[Index + 2], MaxValue)
277 Записывает в Material.Displacement.Strength значение MaxValue / MetersPerSceneUnit
278 Цикл — for (mi::Uint32 Index = 0; Index < Count; Index += ChannelCount)
280   Записывает в Data[Index] значение Data[Index] / MaxValue
281   Записывает в Data[Index + 1] значение Data[Index + 1] / MaxValue
282   Записывает в Data[Index + 2] значение Data[Index + 2] / MaxValue
```

<a id="sym-201240"></a>

## Mdl::__anon4ea0e7a40111::SetupExtraMaterialProperties

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 315 · function

```
void Mdl::__anon4ea0e7a40111::SetupExtraMaterialProperties(mi::neuraylib::ITransaction * Transaction,const mi::neuraylib::ICompiled_material * CompiledMaterial,Mdl::FMaterial & Material,TArray<FBakeParam> & MaterialBakeParams)
```

AST · строки 315–327

```
320 Объявляет — TArray<FBakeParam>& BakeParams = MaterialBakeParams;
322 Вызывает BakeParams.Emplace((int)EParameterType::VolumeAbsorption, Material.Absorption)
323 Вызывает BakeParams.Emplace((int)EParameterType::VolumeScattering, Material.Scattering)
325 Записывает в GetParam(EParameterType::VolumeAbsorption, BakeParams).InputBakePath значение TEXT("volume.absorption_coefficient")
326 Записывает в GetParam(EParameterType::VolumeScattering, BakeParams).InputBakePath значение TEXT("volume.scattering_coefficient")
```

<a id="sym-201241"></a>

## Mdl::__anon4ea0e7a40111::PrintDebug

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 329 · function

```
void Mdl::__anon4ea0e7a40111::PrintDebug(const mi::neuraylib::ICompiled_material * CompiledMaterial,const mi::neuraylib::ICompiled_material * DistilledMaterial,mi::neuraylib::ITransaction * Transaction)
```

AST · строки 329–341

```
332 Ветка препроцессора — #if MDL_DEBUG_PRINT_MATERIAL != 0
333   Объявляет — Mdl::FMaterialPrinter Printer;
334   Ветка препроцессора — #if MDL_DEBUG_PRINT_MATERIAL & 1
335     Вызывает UE_LOGF(LogMDLImporter, Log, "Compiled:\n%ls", *Printer.Print(*CompiledMaterial, Transaction))
337   Ветка препроцессора — #if MDL_DEBUG_PRINT_MATERIAL & 2
338     Вызывает UE_LOGF(LogMDLImporter, Log, "Distilled:\n%ls", *Printer.Print(*DistilledMaterial, Transaction))
```

<a id="sym-201242"></a>

## Mdl::__anon4ea0e7a40111::GetMapPriority

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 343 · function

```
int Mdl::__anon4ea0e7a40111::GetMapPriority(EParameterType MapType)
```

AST · строки 343–357

```
345 Объявляет — int Priority = 10;
346 Выбор ветви — switch (MapType)
349   Ветка EParameterType::Normal
350     Записывает в Priority значение 0
351   Ветка EParameterType::ClearcoatNormal
352     Записывает в Priority значение 1
353   Ветка default
354     Выходит из ближайшего цикла или switch — break;
356 Возвращает Priority
```

<a id="sym-201243"></a>

## Mdl::FMaterialDistiller::FMaterialDistiller

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 360 · function

```
Mdl::FMaterialDistiller::FMaterialDistiller(mi::base::Handle<mi::neuraylib::INeuray> Handle)
```

AST · строки 360–372

```
361 Инициализирует — : Neuray(Handle) , Handle(Handle->get_api_component<mi::neuraylib::IMdl_distiller_api>()) , ImageApi(Neuray->get_api_component<mi::neuraylib::IImage_api>()) , MapHandler(nullptr)
366 Записывает в BakeResolution значение 1024
367 Записывает в BakeSamples значение 2
368 Записывает в MetersPerSceneUnit значение 1.f
370 Перебор — for (FIntPoint& Size : BakeCanvasesSize)
371   Записывает в Size.X значение Size.Y = 0
```

<a id="sym-201244"></a>

## Mdl::FMaterialDistiller::~FMaterialDistiller

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 374 · function

```
Mdl::FMaterialDistiller::~FMaterialDistiller()
```

AST · строки 374–374

```
374 Пустое тело функции.
```

<a id="sym-201245"></a>

## Mdl::FMaterialDistiller::Distil

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 376 · function

```
bool Mdl::FMaterialDistiller::Distil(FMaterialCollection & Materials,FProgressFunc ProgressFunc) const
```

AST · строки 376–425

```
378 Объявляет — mi::base::Handle<mi::neuraylib::IDatabase> Database(Neuray->get_api_component<mi::neuraylib::IDatabase>());
380 Объявляет — int MaterialIndex = 0;
381 Перебор — for (FMaterial& Material : Materials)
383   Если (Material.IsDisabled())
385     Переходит к следующей итерации — continue;
388   Объявляет — mi::base::Handle<mi::neuraylib::IScope> Scope(Database->get_global_scope());
389   Объявляет — mi::base::Handle<mi::neuraylib::ITransaction> Transaction(Scope->create_transaction());
392   Объявляет — FString MaterialDbName = Mdl::Util::GetMaterialDatabaseName(Materials.Name, Material.BaseName);
393   Объявляет — const FString MaterialInstanceDbName = Mdl::Util::GetMaterialInstanceName(MaterialDbName);
394   Объявляет — const FString MaterialCompiledDbName = MaterialDbName + TEXT("_compiled");
395   Если (!Material.InstantiateFunction)
397     Вызывает Mdl::Util::CreateMaterialInstance(Transaction.get(), MaterialDbName, MaterialInstanceDbName)
399   Иначе
401     Записывает в MaterialDbName значение Material.InstantiateFunction(Neuray.get(), Transaction.get())
405   Объявляет — const bool bClassCompilation = true;
406   Вызывает Mdl::Util::CompileMaterialInstance(Transaction.get(), Neuray.get(), MaterialInstanceDbName, MaterialCompiledDbName, true, MetersPerSceneUnit)
408   Объявляет — const FString MaterialName = Materials.Count() == 1 ? Material.Name : Materials.Name + TEXT("_") + Material.Name;
409   Вызывает Distil(Transaction.get(), MaterialName, MaterialDbName, MaterialCompiledDbName, Material)
411   Записывает в MDL_CHECK_RESULT() значение Transaction->remove(TCHAR_TO_ANSI(*MaterialInstanceDbName))
412   Записывает в MDL_CHECK_RESULT() значение Transaction->remove(TCHAR_TO_ANSI(*MaterialCompiledDbName))
414   Вызывает Transaction->commit()
416   Вызывает Material.ExecutePostProcess()
418   Если (ProgressFunc)
420     Вызывает ProgressFunc(Material.Name, MaterialIndex++)
424 Возвращает true
```

<a id="sym-201246"></a>

## Mdl::FMaterialDistiller::Distil

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 429 · function

```
void Mdl::FMaterialDistiller::Distil(mi::neuraylib::ITransaction * Transaction,const FString & MaterialName,const FString & MaterialDbName,const FString & MaterialCompiledDbName,FMaterial & Material) const
```

AST · строки 429–480

```
437 Объявляет — static const char* TargetModel = "u" "e" "4";
439 Объявляет — TArray<FBakeParam> MaterialBakeParams;
440 Вызывает MaterialBakeParams.Reserve((int)EParameterType::Count)
442 Объявляет — mi::base::Handle<const mi::neuraylib::ICompiled_material> CompiledMaterial( Transaction->access<mi::neuraylib::ICompiled_material>(TCHAR_TO_ANSI(*MaterialCompiledDbName)));
445 Объявляет — mi::base::Handle<const mi::neuraylib::IMaterial_definition> MaterialDefinition( Transaction->access<mi::neuraylib::IMaterial_definition>(TCHAR_TO_ANSI(*MaterialDbName)));
448 Объявляет — const mi::neuraylib::ICompiled_material* DistilledMaterial = CreateDistilledMaterial(Transaction, Handle.get(), MaterialCompiledDbName, TargetModel);
450 Если (!DistilledMaterial)
451   Завершает вызов без значения
453 Вызывает PrintDebug(CompiledMaterial.get(), DistilledMaterial, Transaction)
456 Вызывает MaterialBakeParams.Empty()
457 Вызывает SetupBaseMaterial(Transaction, DistilledMaterial, Material, MaterialBakeParams, MetersPerSceneUnit)
458 Вызывает SetupExtraMaterialProperties(Transaction, DistilledMaterial, Material, MaterialBakeParams)
459 Если (Material.PreProcessFunction)
461   Вызывает Material.PreProcessFunction(Transaction, MaterialBakeParams)
465 Объявляет — FIntPoint BakeTextureSize;
466 Записывает в BakeTextureSize.X значение FMath::Max<uint32>(BakeResolution, Material.PreferredWidth)
467 Записывает в BakeTextureSize.Y значение FMath::Max<uint32>(BakeResolution, Material.PreferredHeight)
469 Если (MapHandler)
471   Вызывает MapHandler->PreImport(*MaterialDefinition, *DistilledMaterial, *Transaction)
473 Вызывает DistilMaps(Transaction, MaterialName, DistilledMaterial, BakeTextureSize, MaterialBakeParams)
474 Если (MapHandler)
476   Вызывает MapHandler->PostImport()
479 Вызывает DistilledMaterial->release()
```

<a id="sym-201247"></a>

## Mdl::FMaterialDistiller::BakeConstantValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 482 · function

```
void Mdl::FMaterialDistiller::BakeConstantValue(mi::neuraylib::ITransaction * Transaction,const mi::neuraylib::IBaker * Baker,int MapTypeInt,FBakeParam & MapBakeParam) const
```

AST · строки 482–557

```
487 Объявляет — const EParameterType MapType = static_cast<EParameterType>(MapTypeInt);
488 Если (!MapBakeParam.HasBakedData())
490   Вызывает UE_LOGF(LogMDLImporter, Log, "Bake value was null for: %ls", Mdl::ToString(MapType))
491   Завершает вызов без значения
495 Объявляет — mi::base::Handle<mi::IData> ValueData;
496 Выбор ветви — switch (MapBakeParam.ValueType)
498   Ветка Mdl::EValueType::Float
500     Объявляет — mi::base::Handle<mi::IFloat32> Value(Transaction->create<mi::IFloat32>());
501     Записывает в ValueData значение Value->get_interface<mi::IData>()
502     Выходит из ближайшего цикла или switch — break;
504   Ветка Mdl::EValueType::Float3
506     Объявляет — mi::base::Handle<mi::IFloat32_3> Value(Transaction->create<mi::IFloat32_3>());
507     Записывает в ValueData значение Value->get_interface<mi::IData>()
508     Выходит из ближайшего цикла или switch — break;
510   Ветка Mdl::EValueType::ColorRGB
512     Объявляет — mi::base::Handle<mi::IColor> Value(Transaction->create<mi::IColor>());
513     Записывает в ValueData значение Value->get_interface<mi::IData>()
514     Выходит из ближайшего цикла или switch — break;
516   Ветка default
518     Вызывает UE_LOGF(LogMDLImporter, Log, "Ignoring unsupported value type : %d", (int)MapBakeParam.ValueType)
519     Завершает вызов без значения
524 Записывает в MDL_CHECK_RESULT() значение Baker->bake_constant(ValueData.get(), BakeSamples)
525 Если (MapBakeParam.SetBakedValue(*ValueData.get()))
528   Выбор ветви — switch (MapBakeParam.ValueType)
530     Ветка Mdl::EValueType::Float
532       Объявляет — float Value;
533       Вызывает make_handle(ValueData->get_interface<mi::IFloat32>())->get_value(Value)
534       Вызывает UE_LOGF(LogMDLImporter, Log, "Baked value: %f for: %ls from: %ls", Value, Mdl::ToString(MapType), *MapBakeParam.InputBakePath)
535       Выходит из ближайшего цикла или switch — break;
537     Ветка Mdl::EValueType::Float3
539       Объявляет — mi::Float32_3 Value;
540       Вызывает make_handle(ValueData->get_interface<mi::IFloat32_3>())->get_value(Value)
541       Вызывает UE_LOGF(LogMDLImporter, Log, "Baked float3: %f %f %f for: %ls from: %ls", Value.x, Value.y, Value.z, Mdl::ToString(MapType), *MapBakeParam.InputBakePath)
543       Выходит из ближайшего цикла или switch — break;
545     Ветка Mdl::EValueType::ColorRGB
547       Объявляет — mi::Color Value;
548       Вызывает make_handle(ValueData->get_interface<mi::IColor>())->get_value(Value)
549       Вызывает UE_LOGF(LogMDLImporter, Log, "Baked color: %f %f %f %f for: %ls from: %ls", Value.r, Value.g, Value.b, Value.a, Mdl::ToString(MapType), *MapBakeParam.InputBakePath)
551       Выходит из ближайшего цикла или switch — break;
553     Ветка default
554       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-201248"></a>

## Mdl::FMaterialDistiller::IsEmptyTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 559 · function

```
bool Mdl::FMaterialDistiller::IsEmptyTexture(const mi::neuraylib::IBaker * Baker,EValueType ValueType) const
```

AST · строки 559–597

```
561 Объявляет — const uint32 Size = 64;
562 Объявляет — const uint32 ChannelCount = ComponentCount(ValueType);
563 Вызывает check(ChannelCount <= 4)
564 Объявляет — mi::base::Handle<mi::neuraylib::ICanvas>& Canvas = PreBakeCanvases[(int)ValueType];
565 Если (Canvas == nullptr)
567   Записывает в Canvas значение ImageApi->create_canvas(TCHAR_TO_ANSI(Mdl::ToString(ValueType)), Size, Size)
569 Записывает в MDL_CHECK_RESULT() значение Baker->bake_texture(Canvas.get(), 1)
571 Объявляет — mi::base::Handle<const mi::neuraylib::ITile> Tile(Canvas->get_tile());
572 Объявляет — const mi::Float32* Buffer = static_cast<const mi::Float32*>(Tile->get_data());
574 Вызывает check(4 >= ChannelCount)
575 Объявляет — FVector4 CurrentValue(0);
576 Объявляет — FVector4 NextValue(0);
578 Цикл — for (uint32 Index = 0; Index < Size * Size - ChannelCount; Index += ChannelCount)
580   Объявляет — const mi::Float32* BufferCurrent = Buffer + Index;
581   Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < ChannelCount; ++ChannelIndex)
583     Записывает в CurrentValue[ChannelIndex] значение BufferCurrent[ChannelIndex]
585   Записывает в BufferCurrent значение Buffer + Index + ChannelCount
586   Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < ChannelCount; ++ChannelIndex)
588     Записывает в NextValue[ChannelIndex] значение BufferCurrent[ChannelIndex]
590   Если (!CurrentValue.Equals(NextValue))
592     Возвращает false
596 Возвращает true
```

<a id="sym-201249"></a>

## Mdl::FMaterialDistiller::BakeTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 599 · function

```
void Mdl::FMaterialDistiller::BakeTexture(const FString & MaterialName,const mi::neuraylib::IBaker * Baker,int MapTypeInt,FIntPoint BakeTextureSize,FBakeParam & MapBakeParam) const
```

AST · строки 599–637

```
602 Если (!MapBakeParam.HasBakedTextureData())
604   Вызывает UE_LOGF(LogMDLImporter, Log, "Bake texture path is null : %d", MapTypeInt)
605   Завершает вызов без значения
609 Если (IsEmptyTexture(Baker, MapBakeParam.ValueType))
611   Вызывает UE_LOGF(LogMDLImporter, Log, "Bake texture was empty: %d", MapTypeInt)
612   Завершает вызов без значения
616 Объявляет — mi::base::Handle<mi::neuraylib::ICanvas>& Canvas = BakeCanvases[(int)MapBakeParam.ValueType];
617 Если (Canvas == nullptr || BakeCanvasesSize[(int)MapBakeParam.ValueType] != BakeTextureSize)
619   Записывает в Canvas значение ImageApi->create_canvas(TCHAR_TO_ANSI(Mdl::ToString(MapBakeParam.ValueType)), BakeTextureSize.X, BakeTextureSize.Y)
623 Записывает в MDL_CHECK_RESULT() значение Baker->bake_texture(Canvas.get(), BakeSamples)
625 Объявляет — const EParameterType MapType = static_cast<EParameterType>(MapTypeInt);
626 Объявляет — const FString TextureName = MaterialName + TEXT("_") + Mdl::ToString(MapType);
627 Если (MapBakeParam.SetBakedTexture(TextureName, *Canvas))
629   Вызывает UE_LOGF(LogMDLImporter, Log, "Baked texture %ls for: %ls from: %ls with gamma: %f", *FPaths::GetBaseFilename(TextureName), Mdl::ToString(MapType), *MapBakeParam.InputBakePath, Canvas->get_gamma())
632 Иначе
634   Вызывает UE_LOGF(LogMDLImporter, Warning, "Failed to bake texture %ls for: %ls from: %ls", *FPaths::GetBaseFilename(TextureName), Mdl::ToString(MapType), *MapBakeParam.InputBakePath)
```

<a id="sym-201250"></a>

## Mdl::FMaterialDistiller::DistilMaps

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 639 · function

```
void Mdl::FMaterialDistiller::DistilMaps(mi::neuraylib::ITransaction * Transaction,const FString & MaterialName,const mi::neuraylib::ICompiled_material * Material,FIntPoint BakeTextureSize,TArray<FBakeParam> & MaterialBakeParams) const
```

AST · строки 639–693

```
646 Если (MapHandler)
648   Вызывает MaterialBakeParams.Sort([](const auto& Lhs, const auto& Rhs) // { int LhsPriority = GetMapPriority(static_cast<EParameterType>(Lhs.Id)); int RhsPriority = GetMapPriority(static_cast<EParameterType>(Rhs.Id)); return LhsPriority < RhsPriority; })
656 Перебор — for (FBakeParam& MapBakeParam : MaterialBakeParams)
658   Объявляет — const EParameterType MapType = static_cast<EParameterType>(MapBakeParam.Id);
660   Объявляет — const auto ExpressionHandle = mi::base::make_handle(MapBakeParam.InputExpression);
663   Если (MapBakeParam.InputBakePath.IsEmpty())
665     Записывает в MapBakeParam.InputExpression значение nullptr
666     Переходит к следующей итерации — continue;
670   Объявляет — mi::base::Handle<const mi::neuraylib::IBaker> Baker( Handle->create_baker(Material, TCHAR_TO_ANSI(*MapBakeParam.InputBakePath), mi::neuraylib::BAKE_ON_CPU));
672   Вызывает checkSlow(Baker.is_valid_interface())
674   Объявляет — const bool bIsTexture = !Baker->is_uniform();
675   Если (MapHandler && MapHandler->Import(Mdl::ToString(MapType), bIsTexture, MapBakeParam))
679   Иначе
681     Если (bIsTexture)
683       Вызывает BakeTexture(MaterialName, Baker.get(), (int)MapType, BakeTextureSize, MapBakeParam)
685     Иначе
687       Вызывает BakeConstantValue(Transaction, Baker.get(), (int)MapType, MapBakeParam)
691   Записывает в MapBakeParam.InputExpression значение nullptr
```

<a id="sym-201251"></a>

## Mdl::FMaterialDistiller::DistilMaps::__anon4ea0e7a40502

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.cpp, строка 649 · function

```
Mdl::FMaterialDistiller::DistilMaps::__anon4ea0e7a40502(const auto& Lhs, const auto& Rhs)
```

Лямбда AST · строки 649–653

```
648 Захват лямбды — []
650 Объявляет — int LhsPriority = GetMapPriority(static_cast<EParameterType>(Lhs.Id));
651 Объявляет — int RhsPriority = GetMapPriority(static_cast<EParameterType>(Rhs.Id));
652 Возвращает LhsPriority < RhsPriority
```

<a id="sym-201252"></a>

## Mdl::IMaterialDistiller::~IMaterialDistiller

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 28 · prototype

```
Mdl::IMaterialDistiller::~IMaterialDistiller()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-201253"></a>

## Mdl::IMaterialDistiller::SetMapHanlder

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 33 · function

```
void Mdl::IMaterialDistiller::SetMapHanlder(IMapDistilHandler * MapHandler)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-201254"></a>

## Mdl::IMaterialDistiller::SetBakingSettings

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 41 · function

```
void Mdl::IMaterialDistiller::SetBakingSettings(uint32 Resolution,uint32 Samples)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-201255"></a>

## Mdl::IMaterialDistiller::SetMetersPerSceneUnit

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 46 · function

```
void Mdl::IMaterialDistiller::SetMetersPerSceneUnit(float MetersPerSceneUnit)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-201256"></a>

## Mdl::IMaterialDistiller::Distil

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 55 · function

```
bool Mdl::IMaterialDistiller::Distil(FMaterialCollection & Materials,FProgressFunc ProgressFunc) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–58

```
57 Возвращает false
```

<a id="sym-201257"></a>

## Mdl::FMaterialDistiller::FMaterialDistiller

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 82 · prototype

```
Mdl::FMaterialDistiller::FMaterialDistiller()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-201258"></a>

## Mdl::FMaterialDistiller::~FMaterialDistiller

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 84 · prototype

```
Mdl::FMaterialDistiller::~FMaterialDistiller()
```

[Разбор связанной реализации](symbols-0202.md#sym-201244)

<a id="sym-201259"></a>

## Mdl::FMaterialDistiller::SetMapHanlder

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 86 · prototype

```
void Mdl::FMaterialDistiller::SetMapHanlder(IMapDistilHandler * MapHandler)
```

[Разбор связанной реализации](symbols-0202.md#sym-201270)

<a id="sym-201260"></a>

## Mdl::FMaterialDistiller::SetBakingSettings

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 88 · prototype

```
void Mdl::FMaterialDistiller::SetBakingSettings(uint32 Resolution,uint32 Samples)
```

[Разбор связанной реализации](symbols-0202.md#sym-201271)

<a id="sym-201261"></a>

## Mdl::FMaterialDistiller::SetMetersPerSceneUnit

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 90 · prototype

```
void Mdl::FMaterialDistiller::SetMetersPerSceneUnit(float MetersPerSceneUnit)
```

[Разбор связанной реализации](symbols-0202.md#sym-201272)

<a id="sym-201262"></a>

## Mdl::FMaterialDistiller::Distil

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 92 · prototype

```
bool Mdl::FMaterialDistiller::Distil(FMaterialCollection & Materials,FProgressFunc ProgressFunc) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201245)

<a id="sym-201263"></a>

## Mdl::FMaterialDistiller::FMaterialDistiller

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 95 · prototype

```
Mdl::FMaterialDistiller::FMaterialDistiller(mi::base::Handle<mi::neuraylib::INeuray> Handle)
```

[Разбор связанной реализации](symbols-0202.md#sym-201243)

<a id="sym-201264"></a>

## Mdl::FMaterialDistiller::Distil

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 97 · prototype

```
void Mdl::FMaterialDistiller::Distil(mi::neuraylib::ITransaction * Transaction,const FString & MaterialName,const FString & MaterialDbName,const FString & MaterialCompiledDbName,FMaterial & Material) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201246)

<a id="sym-201265"></a>

## Mdl::FMaterialDistiller::BakeConstantValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 103 · prototype

```
void Mdl::FMaterialDistiller::BakeConstantValue(mi::neuraylib::ITransaction * Transaction,const mi::neuraylib::IBaker * Baker,int MapType,FBakeParam & MapBakeParam) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201247)

<a id="sym-201266"></a>

## Mdl::FMaterialDistiller::IsEmptyTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 108 · prototype

```
bool Mdl::FMaterialDistiller::IsEmptyTexture(const mi::neuraylib::IBaker * Baker,EValueType ValueType) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201248)

<a id="sym-201267"></a>

## Mdl::FMaterialDistiller::BakeTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 110 · prototype

```
void Mdl::FMaterialDistiller::BakeTexture(const FString & MaterialName,const mi::neuraylib::IBaker * Baker,int MapType,FIntPoint BakeTextureSize,FBakeParam & MapBakeParam) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201249)

<a id="sym-201268"></a>

## Mdl::FMaterialDistiller::DistilMaps

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 116 · prototype

```
void Mdl::FMaterialDistiller::DistilMaps(mi::neuraylib::ITransaction * Transaction,const FString & MaterialName,const mi::neuraylib::ICompiled_material * Material,FIntPoint BakeTextureSize,TArray<FBakeParam> & MaterialBakeParams) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201250)

<a id="sym-201269"></a>

## Mdl::FMaterialDistiller::ClosestPowerOfTwo

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 123 · function

```
int Mdl::FMaterialDistiller::ClosestPowerOfTwo(int Value)
```

AST · строки 123–132

```
125 Операция — --Value
126 Обновляет Value операцией |= с Value >> 1
127 Обновляет Value операцией |= с Value >> 2
128 Обновляет Value операцией |= с Value >> 4
129 Обновляет Value операцией |= с Value >> 8
130 Обновляет Value операцией |= с Value >> 16
131 Возвращает ++Value
```

<a id="sym-201270"></a>

## Mdl::FMaterialDistiller::SetMapHanlder

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 150 · function

```
void Mdl::FMaterialDistiller::SetMapHanlder(IMapDistilHandler * Handler)
```

Выполняет присваивание MapHandler из Handler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в MapHandler значение Handler
```

<a id="sym-201271"></a>

## Mdl::FMaterialDistiller::SetBakingSettings

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 155 · function

```
void Mdl::FMaterialDistiller::SetBakingSettings(uint32 Resolution,uint32 Samples)
```

AST · строки 155–159

```
157 Записывает в BakeResolution значение FMath::Min<uint32>(ClosestPowerOfTwo(Resolution), 16384)
158 Записывает в BakeSamples значение FMath::Min<uint32>(ClosestPowerOfTwo(Samples), 16)
```

<a id="sym-201272"></a>

## Mdl::FMaterialDistiller::SetMetersPerSceneUnit

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialDistiller.h, строка 161 · function

```
void Mdl::FMaterialDistiller::SetMetersPerSceneUnit(float InMetersPerSceneUnit)
```

Выполняет присваивание MetersPerSceneUnit из InMetersPerSceneUnit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–164

```
163 Записывает в MetersPerSceneUnit значение InMetersPerSceneUnit
```

<a id="sym-201273"></a>

## __anon9956bc7c0111::GetIndentation

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 29 · function

```
FString __anon9956bc7c0111::GetIndentation(int32 Indent,int32 Offset=0)
```

AST · строки 29–33

```
31 Объявляет — int32 Count = FMath::Max(0, Indent + Offset);
32 Возвращает FString::ChrN(2 * Count, ' ')
```

<a id="sym-201274"></a>

## __anon9956bc7c0111::IsConstructor

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 35 · function

```
bool __anon9956bc7c0111::IsConstructor(mi::neuraylib::IFunction_definition::Semantics Semantic)
```

AST · строки 35–39

```
37 Возвращает Semantic >= mi::neuraylib::IFunction_definition::DS_CONV_CONSTRUCTOR && Semantic <= mi::neuraylib::IFunction_definition::DS_TEXTURE_CONSTRUCTOR
```

<a id="sym-201275"></a>

## __anon9956bc7c0111::IsTypeConverter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 41 · function

```
bool __anon9956bc7c0111::IsTypeConverter(mi::neuraylib::IFunction_definition::Semantics Semantic)
```

AST · строки 41–45

```
43 Возвращает Semantic == mi::neuraylib::IFunction_definition::DS_CONV_CONSTRUCTOR || Semantic == mi::neuraylib::IFunction_definition::DS_CONV_OPERATOR
```

<a id="sym-201276"></a>

## __anon9956bc7c0111::IsArrayConstructor

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 47 · function

```
bool __anon9956bc7c0111::IsArrayConstructor(mi::neuraylib::IFunction_definition::Semantics Semantic)
```

Результат определяет оператор == для левого операнда Semantic и правого операнда mi::neuraylib::IFunction_definition::DS_INTRINSIC_DAG_ARRAY_CONSTRUCTOR.

AST · строки 47–50

```
49 Возвращает Semantic == mi::neuraylib::IFunction_definition::DS_INTRINSIC_DAG_ARRAY_CONSTRUCTOR
```

<a id="sym-201277"></a>

## __anon9956bc7c0111::IsArrayIndexOperator

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 52 · function

```
bool __anon9956bc7c0111::IsArrayIndexOperator(mi::neuraylib::IFunction_definition::Semantics Semantic)
```

Результат определяет оператор == для левого операнда Semantic и правого операнда mi::neuraylib::IFunction_definition::DS_ARRAY_INDEX.

AST · строки 52–55

```
54 Возвращает Semantic == mi::neuraylib::IFunction_definition::DS_ARRAY_INDEX
```

<a id="sym-201278"></a>

## __anon9956bc7c0111::IsUnaryOperator

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 57 · function

```
bool __anon9956bc7c0111::IsUnaryOperator(mi::neuraylib::IFunction_definition::Semantics Semantic)
```

AST · строки 57–60

```
59 Возвращает Semantic >= mi::neuraylib::IFunction_definition::DS_UNARY_FIRST && Semantic <= mi::neuraylib::IFunction_definition::DS_UNARY_LAST
```

<a id="sym-201279"></a>

## __anon9956bc7c0111::IsBinaryOperator

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 62 · function

```
bool __anon9956bc7c0111::IsBinaryOperator(mi::neuraylib::IFunction_definition::Semantics Semantic)
```

AST · строки 62–65

```
64 Возвращает Semantic >= mi::neuraylib::IFunction_definition::DS_BINARY_FIRST && Semantic <= mi::neuraylib::IFunction_definition::DS_BINARY_LAST
```

<a id="sym-201280"></a>

## __anon9956bc7c0111::IsTernaryOperator

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 67 · function

```
bool __anon9956bc7c0111::IsTernaryOperator(mi::neuraylib::IFunction_definition::Semantics Semantic)
```

Результат определяет оператор == для левого операнда Semantic и правого операнда mi::neuraylib::IFunction_definition::DS_TERNARY.

AST · строки 67–70

```
69 Возвращает Semantic == mi::neuraylib::IFunction_definition::DS_TERNARY
```

<a id="sym-201281"></a>

## __anon9956bc7c0111::IsSelectorOperator

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 72 · function

```
bool __anon9956bc7c0111::IsSelectorOperator(mi::neuraylib::IFunction_definition::Semantics Semantic)
```

AST · строки 72–76

```
74 Возвращает Semantic == mi::neuraylib::IFunction_definition::DS_SELECT || Semantic == mi::neuraylib::IFunction_definition::DS_INTRINSIC_DAG_FIELD_ACCESS
```

<a id="sym-201282"></a>

## __anon9956bc7c0111::IsCallLikeOperator

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 78 · function

```
bool __anon9956bc7c0111::IsCallLikeOperator(mi::neuraylib::IFunction_definition::Semantics Semantic)
```

AST · строки 78–85

```
81 Возвращает (Semantic >= mi::neuraylib::IFunction_definition::DS_INTRINSIC_MATH_FIRST && Semantic <= mi::neuraylib::IFunction_definition::DS_INTRINSIC_DEBUG_LAST) || // this includes standard function calls Semantic == mi::neuraylib::IFunction_definition::DS_UNKNOWN
```

<a id="sym-201283"></a>

## __anon9956bc7c0111::operator <<

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 87 · function

```
FString & __anon9956bc7c0111::operator <<(FString & Str,float Value)
```

Границы Ctags · строки 87–90

```
89 Возвращает Str += FString::SanitizeFloat(Value)
```

<a id="sym-201284"></a>

## __anon9956bc7c0111::operator <<

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 92 · function

```
FString & __anon9956bc7c0111::operator <<(FString & Str,double Value)
```

Границы Ctags · строки 92–95

```
94 Возвращает Str += FString::SanitizeFloat(Value)
```

<a id="sym-201285"></a>

## __anon9956bc7c0111::operator <<

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 97 · function

```
FString & __anon9956bc7c0111::operator <<(FString & Str,int Value)
```

Границы Ctags · строки 97–100

```
99 Возвращает Str += FString::FromInt(Value)
```

<a id="sym-201286"></a>

## __anon9956bc7c0111::operator <<

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 102 · function

```
FString & __anon9956bc7c0111::operator <<(FString & Str,const FString & Other)
```

Границы Ctags · строки 102–105

```
104 Возвращает Str += Other
```

<a id="sym-201287"></a>

## Mdl::FMaterialPrinter::Print

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 110 · function

```
FString Mdl::FMaterialPrinter::Print(const mi::neuraylib::ICompiled_material & Material,mi::neuraylib::ITransaction * Transaction)
```

AST · строки 110–158

```
114 Вызывает TraverseResult.Empty()
115 Записывает в Indent значение 0
116 Вызывает Imports.Empty()
118 Вызывает UsedModules.Empty()
119 Вызывает UsedResources.Empty()
121 Вызывает ParametersToInline.Empty()
122 Вызывает TraverseInlineSwap.Empty()
123 Записывает в IndentInlineSwap значение 0
125 Записывает в TraversalStage значение ETraveralStage::Start
128 Вызывает IMaterialTraverser::Traverse(Material, Transaction)
130 Объявляет — FString Output;
131 Операция — Output << "mdl 1.4;\n\n"
134 Объявляет — int32 LastPos = INDEX_NONE;
135 Объявляет — FString LastModule("");
136 Перебор — for (const FString& Import : Imports)
138   Объявляет — const int32 CurrentPos = Import.Find(TEXT("::"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
139   Если (CurrentPos != LastPos || Import.Find(LastModule) != 0)
141     Записывает в LastModule значение Import.Mid(0, CurrentPos)
142     Записывает в LastPos значение CurrentPos
143     Операция — Output << TEXT("// import ") << LastModule << TEXT("::*;\n")
144     Вызывает UsedModules.Add(LastModule)
146   Если (CurrentPos == 0)
148     Операция — Output << TEXT("//* ")
151   Операция — Output << TEXT("import ") << Import << TEXT(";\n")
155 Операция — Output << TraverseResult
157 Возвращает Output
```

<a id="sym-201288"></a>

## Mdl::FMaterialPrinter::Print

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 160 · function

```
FString Mdl::FMaterialPrinter::Print(const mi::neuraylib::IMaterial_instance & Material,mi::neuraylib::IMdl_factory * MdlFactory,mi::neuraylib::ITransaction * Transaction)
```

AST · строки 160–189

```
164 Объявляет — FString Output;
166 Объявляет — mi::base::Handle<mi::neuraylib::IExpression_factory> ExpressionFactory(MdlFactory->create_expression_factory(Transaction));
168 Объявляет — const mi::Size Count = Material.get_parameter_count();
169 Объявляет — mi::base::Handle<const mi::neuraylib::IExpression_list> Arguments(Material.get_arguments());
171 Объявляет — FString DumpedText;
172 Цикл — for (mi::Size Index = 0; Index < Count; ++Index)
174   Объявляет — mi::base::Handle<const mi::neuraylib::IExpression> Argument(Arguments->get_expression(Index));
176   Объявляет — const char* Name = Material.get_parameter_name(Index);
177   Объявляет — mi::base::Handle<const mi::IString> ArgumentText(ExpressionFactory->dump(Argument.get(), Name, 1));
179   Записывает в DumpedText значение UTF8_TO_TCHAR(ArgumentText->get_c_str())
180   Если (DumpedText.Len() > 512)
182     Вызывает DumpedText.RemoveAt(512, DumpedText.Len() - 512)
183     Обновляет DumpedText операцией += с TEXT("\n\t\t...")
185   Операция — Output << TEXT("    argument ") << DumpedText << TEXT("\n")
187 Операция — Output << TEXT("\n")
188 Возвращает Output
```

<a id="sym-201289"></a>

## Mdl::FMaterialPrinter::StageBegin

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 191 · function

```
void Mdl::FMaterialPrinter::StageBegin(const mi::neuraylib::ICompiled_material & Material,ETraveralStage Stage,mi::neuraylib::ITransaction *)
```

AST · строки 191–211

```
193 Записывает в TraversalStage значение Stage
195 Выбор ветви — switch (Stage)
197   Ветка ETraveralStage::Parameters
199     Операция — TraverseResult << TEXT("(\n")
200     Выходит из ближайшего цикла или switch — break;
202   Ветка ETraveralStage::Temporaries
204     Операция — TraverseResult << (Material.get_temporary_count() == 0 ? TEXT(" = ") : TEXT(" = let{\n"))
205     Выходит из ближайшего цикла или switch — break;
207   Ветка ETraveralStage::Body
208   Ветка default
209     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-201290"></a>

## Mdl::FMaterialPrinter::StageEnd

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 213 · function

```
void Mdl::FMaterialPrinter::StageEnd(const mi::neuraylib::ICompiled_material & Material,ETraveralStage Stage,mi::neuraylib::ITransaction *)
```

AST · строки 213–237

```
215 Выбор ветви — switch (Stage)
217   Ветка ETraveralStage::Parameters
219     Операция — TraverseResult << TEXT(")\n")
222     Выходит из ближайшего цикла или switch — break;
224   Ветка ETraveralStage::Temporaries
226     Операция — TraverseResult << (Material.get_temporary_count() == 0 ? TEXT("") : TEXT("} in "))
227     Выходит из ближайшего цикла или switch — break;
229   Ветка ETraveralStage::Body
231     Операция — TraverseResult << TEXT(";\n")
232     Выходит из ближайшего цикла или switch — break;
234   Ветка default
235     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-201291"></a>

## Mdl::FMaterialPrinter::HandleModulesAndImports

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 239 · function

```
void Mdl::FMaterialPrinter::HandleModulesAndImports(const mi::base::Handle<const mi::neuraylib::IFunction_definition> & FuncDef,int SemanticInt,FString & FunctionName)
```

AST · строки 239–319

```
243 Объявляет — const auto Semantic = static_cast<mi::neuraylib::IFunction_definition::Semantics>(SemanticInt);
244 Объявляет — const FString ModuleName = FuncDef->get_module();
245 Если (ModuleName == TEXT("mdl::<builtins>"))
247   Завершает вызов без значения
252 Если (IsTypeConverter(Semantic))
257   Объявляет — bool bDropQualification = true;
259   Объявляет — const mi::base::Handle<const mi::neuraylib::IType> ReturnType(FuncDef->get_return_type());
261   Объявляет — const mi::base::Handle<const mi::neuraylib::IType_struct> ReturnTypeStruct( ReturnType->get_interface<const mi::neuraylib::IType_struct>());
264   Объявляет — const mi::base::Handle<const mi::neuraylib::IType_enum> ReturnTypeEnum(ReturnType->get_interface<const mi::neuraylib::IType_enum>());
266   Объявляет — const mi::base::Handle<const mi::neuraylib::IType_array> ReturnTypeArray(ReturnType->get_interface<const mi::neuraylib::IType_array>());
268   Если (ReturnTypeStruct || ReturnTypeEnum)
270     Записывает в bDropQualification значение false
272   Иначе
272     Если (ReturnTypeArray)
274       Объявляет — const mi::base::Handle<const mi::neuraylib::IType> ReturnTypeArrayEType(ReturnTypeArray->get_element_type());
276       Объявляет — const mi::base::Handle<const mi::neuraylib::IType_struct> ReturnTypeEStruct( ReturnTypeArrayEType->get_interface<const mi::neuraylib::IType_struct>());
279       Объявляет — const mi::base::Handle<const mi::neuraylib::IType_enum> ReturnTypeEEnum( ReturnTypeArrayEType->get_interface<const mi::neuraylib::IType_enum>());
282       Если (ReturnTypeEStruct || ReturnTypeEEnum)
284         Записывает в bDropQualification значение false
288   Если (bDropQualification)
291     Объявляет — const int32 Found = FunctionName.Find(TEXT("::"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
292     Если (Found != INDEX_NONE)
294       Записывает в FunctionName значение FunctionName.Mid(Found + 2)
297   Иначе
300     Вызывает Imports.Add(FunctionName)
304 Иначе
304   Если (IsSelectorOperator(Semantic))
307     Если (FunctionName.Find(TEXT("::"), ESearchCase::IgnoreCase, ESearchDir::FromEnd) != INDEX_NONE)
309       Объявляет — int32 PosDot = 0;
310       Вызывает FunctionName.FindChar('.', PosDot)
311       Вызывает Imports.Add(FunctionName.Mid(0, PosDot))
315   Иначе
317     Вызывает Imports.Add(FunctionName)
```

<a id="sym-201292"></a>

## Mdl::FMaterialPrinter::HandleVisitBeginExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 321 · function

```
void Mdl::FMaterialPrinter::HandleVisitBeginExpression(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

AST · строки 321–448

```
325 Выбор ветви — switch (Element.Expression->get_kind())
327   Ветка mi::neuraylib::IExpression::EK_CONSTANT
328     Завершает вызов без значения
330   Ветка mi::neuraylib::IExpression::EK_CALL
331     Завершает вызов без значения
333   Ветка mi::neuraylib::IExpression::EK_PARAMETER
335     Объявляет — mi::base::Handle<const mi::neuraylib::IExpression_parameter> ExprParam( Element.Expression->get_interface<const mi::neuraylib::IExpression_parameter>());
339     Объявляет — bool bWasGenerated;
340     Объявляет — FString Name = GetParameterName(Material, ExprParam->get_index(), &bWasGenerated);
343     Если (!bKeepCompiledStructure && bWasGenerated)
346       Объявляет — FString ToInline = ParametersToInline[Name];
347       Объявляет — const FString Replace = TEXT("\n") + GetIndentation(Indent);
348       Вызывает ToInline.ReplaceInline(TEXT("\n"), *Replace)
349       Операция — TraverseResult << ToInline
350       Операция — TraverseResult << TEXT("/*inlined generated param*/")
353     Иначе
355       Операция — TraverseResult << Name << TEXT("/*param*/")
358     Завершает вызов без значения
360   Ветка mi::neuraylib::IExpression::EK_DIRECT_CALL
362     Объявляет — const mi::base::Handle<const mi::neuraylib::IExpression_direct_call> ExprDcall( Element.Expression->get_interface<const mi::neuraylib::IExpression_direct_call>());
364     Объявляет — const mi::base::Handle<const mi::neuraylib::IExpression_list> Args(ExprDcall->get_arguments());
365     Объявляет — const mi::base::Handle<const mi::neuraylib::IFunction_definition> FuncDef( Transaction->access<mi::neuraylib::IFunction_definition>(ExprDcall->get_definition()));
367     Объявляет — const mi::neuraylib::IFunction_definition::Semantics Semantic = FuncDef->get_semantic();
369     Объявляет — FString FunctionName = FuncDef->get_mdl_name();
370     Объявляет — int32 Index = 0;
371     Вызывает FunctionName.FindChar('(', Index)
372     Записывает в FunctionName значение FunctionName.Mid(0, Index)
375     Вызывает HandleModulesAndImports(FuncDef, Semantic, FunctionName)
378     Если (IsArrayConstructor(Semantic))
381       Объявляет — const mi::base::Handle<const mi::neuraylib::IExpression> ArgZero(Args->get_expression(mi::Size(0)));
382       Объявляет — const mi::base::Handle<const mi::neuraylib::IType> ArgZeroType(ArgZero->get_type());
383       Объявляет — const FString TypeString = TypeToString(ArgZeroType.get());
384       Операция — TraverseResult << TypeString << TEXT("[](/*array constructor*/")
385       Завершает вызов без значения
389     Если (IsSelectorOperator(Semantic) || IsUnaryOperator(Semantic) || IsArrayIndexOperator(Semantic))
391       Завершает вызов без значения
394     Если (IsBinaryOperator(Semantic) || IsTernaryOperator(Semantic))
396       Операция — TraverseResult << TEXT("(")
397       Завершает вызов без значения
400     Если (IsTypeConverter(Semantic))
402       Операция — TraverseResult << FunctionName << TEXT("(")
403       Завершает вызов без значения
406     Объявляет — mi::Size ArgCount = FuncDef->get_parameter_count();
407     Если (IsConstructor(Semantic))
409       Если (ArgCount > 0)
411         Операция — TraverseResult << FunctionName << TEXT("(/*constructor*/")
413       Иначе
415         Операция — TraverseResult << FunctionName << TEXT("()/*constructor*/")
417       Завершает вызов без значения
420     Если (IsCallLikeOperator(Semantic))
422       Если (ArgCount > 0)
424         Операция — TraverseResult << FunctionName << TEXT("(/*call*/")
426       Иначе
428         Операция — TraverseResult << FunctionName << TEXT("()/*call*/")
430       Завершает вызов без значения
433     Вызывает UE_LOGF(LogMDLImporter, Error, "[MaterialPrinter] ran into unhandled Semantic: '%ls' Semantic: '%d'", *FunctionName, Semantic)
434     Завершает вызов без значения
436   Ветка mi::neuraylib::IExpression::EK_TEMPORARY
438     Объявляет — const mi::base::Handle<const mi::neuraylib::IExpression_temporary> ExprTemp( Element.Expression->get_interface<const mi::neuraylib::IExpression_temporary>());
440     Операция — TraverseResult << GetTemporaryName(ExprTemp->get_index())
441     Завершает вызов без значения
443   Ветка mi::neuraylib::IExpression::EK_FORCE_32_BIT
444     Завершает вызов без значения
445   Ветка default
446     Завершает вызов без значения
```

<a id="sym-201293"></a>

## Mdl::FMaterialPrinter::HandleVisitBeginValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 450 · function

```
void Mdl::FMaterialPrinter::HandleVisitBeginValue(const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

AST · строки 450–639

```
452 Выбор ветви — switch (Element.Value->get_kind())
454   Ветка mi::neuraylib::IValue::VK_BOOL
456     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_bool> ValueBool(Element.Value->get_interface<const mi::neuraylib::IValue_bool>());
457     Операция — TraverseResult << (ValueBool->get_value() ? TEXT("true") : TEXT("false"))
458     Завершает вызов без значения
460   Ветка mi::neuraylib::IValue::VK_INT
462     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_int> ValueInt(Element.Value->get_interface<const mi::neuraylib::IValue_int>());
463     Операция — TraverseResult << ValueInt->get_value()
464     Завершает вызов без значения
466   Ветка mi::neuraylib::IValue::VK_ENUM
468     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_enum> ValueEnum(Element.Value->get_interface<const mi::neuraylib::IValue_enum>());
470     Объявляет — const mi::base::Handle<const mi::neuraylib::IType_enum> TypeEnum(ValueEnum->get_type());
472     Объявляет — FString EnumName = EnumTypeToString(TypeEnum.get());
473     Объявляет — int32 Index = EnumName.Find(TEXT("::"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
474     Объявляет — FString EnumNamespace = EnumName.Mid(0, Index);
476     Операция — TraverseResult << EnumNamespace << TEXT("::" << ValueEnum->get_name()) << TEXT("/*enum of type: '") << EnumName << TEXT("'*/")
477     Завершает вызов без значения
479   Ветка mi::neuraylib::IValue::VK_FLOAT
481     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_float> ValueFloat( Element.Value->get_interface<const mi::neuraylib::IValue_float>());
483     Операция — TraverseResult << ValueFloat->get_value() << TEXT("f")
484     Завершает вызов без значения
486   Ветка mi::neuraylib::IValue::VK_DOUBLE
488     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_double> ValueDouble( Element.Value->get_interface<const mi::neuraylib::IValue_double>());
490     Операция — TraverseResult << ValueDouble->get_value()
491     Завершает вызов без значения
493   Ветка mi::neuraylib::IValue::VK_STRING
495     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_string> ValueString( Element.Value->get_interface<const mi::neuraylib::IValue_string>());
497     Операция — TraverseResult << TEXT("\"") << ValueString->get_value() << TEXT("\"")
498     Завершает вызов без значения
500   Ветка mi::neuraylib::IValue::VK_VECTOR
502     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_vector> ValueVector( Element.Value->get_interface<const mi::neuraylib::IValue_vector>());
504     Объявляет — const mi::base::Handle<const mi::neuraylib::IType_vector> VectorType(ValueVector->get_type());
505     Операция — TraverseResult << VectorTypeToString(VectorType.get()) << TEXT("(")
506     Завершает вызов без значения
508   Ветка mi::neuraylib::IValue::VK_MATRIX
510     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_matrix> ValueMatrix( Element.Value->get_interface<const mi::neuraylib::IValue_matrix>());
512     Объявляет — const mi::base::Handle<const mi::neuraylib::IType_matrix> MatrixType(ValueMatrix->get_type());
513     Операция — TraverseResult << MatrixTypeToString(MatrixType.get()) << TEXT("(")
514     Завершает вызов без значения
516   Ветка mi::neuraylib::IValue::VK_COLOR
518     Операция — TraverseResult << TEXT("color(")
519     Завершает вызов без значения
521   Ветка mi::neuraylib::IValue::VK_ARRAY
523     Объявляет — const mi::base::Handle<const mi::neuraylib::IType> Type(Element.Value->get_type());
524     Объявляет — const mi::base::Handle<const mi::neuraylib::IType_array> ArrayType(Type.get_interface<const mi::neuraylib::IType_array>());
525     Операция — TraverseResult << ArrayTypeToString(ArrayType.get()) << TEXT("(")
526     Завершает вызов без значения
528   Ветка mi::neuraylib::IValue::VK_STRUCT
530     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_struct> ValueStruct( Element.Value->get_interface<const mi::neuraylib::IValue_struct>());
532     Объявляет — const mi::base::Handle<const mi::neuraylib::IType_struct> StrucType(ValueStruct->get_type());
535     Объявляет — bool bIsKeyword;
536     Объявляет — FString TypeName = StructTypeToString(StrucType.get(), &bIsKeyword);
537     Операция — TraverseResult << TypeName << TEXT("(")
539     Если (!bIsKeyword)
541       Операция — TraverseResult << TEXT("/*struct*/")
543     Завершает вызов без значения
545   Ветка mi::neuraylib::IValue::VK_INVALID_DF
547     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_invalid_df> InvalidDf( Element.Value->get_interface<const mi::neuraylib::IValue_invalid_df>());
549     Объявляет — const mi::base::Handle<const mi::neuraylib::IType_reference> RefType(InvalidDf->get_type());
552     Операция — TraverseResult << TypeToString(RefType.get()) << TEXT("()")
553     Завершает вызов без значения
555   Ветка mi::neuraylib::IValue::VK_TEXTURE
557     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_texture> TextureValue( Element.Value->get_interface<const mi::neuraylib::IValue_texture>());
559     Объявляет — const mi::base::Handle<const mi::neuraylib::IType_texture> TextureType(TextureValue->get_type());
560     Операция — TraverseResult << TypeToString(TextureType.get()) << TEXT("(")
562     Объявляет — const char* MdlPath = TextureValue->get_file_path();
563     Если (MdlPath)
565       Операция — TraverseResult << TEXT('\"') << UTF8_TO_TCHAR(MdlPath) << TEXT('\"')
566       Вызывает UsedResources.Add(UTF8_TO_TCHAR(MdlPath))
569       Объявляет — const mi::base::Handle<const mi::neuraylib::ITexture> Texture( Transaction->access<mi::neuraylib::ITexture>(TextureValue->get_value()));
572       Если (Texture)
575         Объявляет — const float Gamma = Texture->get_gamma();
576         Если (FMath::IsNearlyEqual(Gamma, 0.0f))
578           Операция — TraverseResult << TEXT(", gamma: ::tex::gamma_default")
580         Иначе
580           Если (FMath::IsNearlyEqual(Gamma, 1.0f))
582             Операция — TraverseResult << TEXT(", gamma: ::tex::gamma_linear")
584           Иначе
584             Если (FMath::IsNearlyEqual(Gamma, 2.2f))
586               Операция — TraverseResult << TEXT(", gamma: ::tex::gamma_srgb")
588         Вызывает Imports.Add("::tex::gamma_mode")
590       Иначе
593         Вызывает UE_LOGF(LogMDLImporter, Error, "[MaterialPrinter] unresolved texture: '%s'", MdlPath)
596     Операция — TraverseResult << TEXT(")")
597     Завершает вызов без значения
599   Ветка mi::neuraylib::IValue::VK_LIGHT_PROFILE
601     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_light_profile> ValueLightProfile( Element.Value->get_interface<const mi::neuraylib::IValue_light_profile>());
603     Объявляет — const mi::base::Handle<const mi::neuraylib::IType_light_profile> TypeLightProfile(ValueLightProfile->get_type());
605     Операция — TraverseResult << TypeToString(TypeLightProfile.get()) << TEXT("(")
607     Объявляет — const char* MdlPath = ValueLightProfile->get_file_path();
608     Если (MdlPath)
610       Вызывает UsedResources.Add(UTF8_TO_TCHAR(MdlPath))
611       Операция — TraverseResult << TEXT('\"') << UTF8_TO_TCHAR(MdlPath) << TEXT('\"')
614     Операция — TraverseResult << TEXT(")")
615     Завершает вызов без значения
617   Ветка mi::neuraylib::IValue::VK_BSDF_MEASUREMENT
619     Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_bsdf_measurement> ValueBsdfMeasurement( Element.Value->get_interface<const mi::neuraylib::IValue_bsdf_measurement>());
621     Объявляет — const mi::base::Handle<const mi::neuraylib::IType_bsdf_measurement> TypeBsdfMeasurement(ValueBsdfMeasurement->get_type());
623     Операция — TraverseResult << TypeToString(TypeBsdfMeasurement.get()) << TEXT("(")
625     Объявляет — const char* MDLPath = ValueBsdfMeasurement->get_file_path();
626     Если (MDLPath)
628       Вызывает UsedResources.Add(UTF8_TO_TCHAR(MDLPath))
629       Операция — TraverseResult << TEXT("\"") << UTF8_TO_TCHAR(MDLPath) << TEXT("\"")
632     Операция — TraverseResult << TEXT(")")
633     Завершает вызов без значения
636   Ветка default
637     Завершает вызов без значения
```

<a id="sym-201294"></a>

## Mdl::FMaterialPrinter::VisitBegin

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 641 · function

```
void Mdl::FMaterialPrinter::VisitBegin(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

AST · строки 641–697

```
645 Операция — Indent++
648 Если (Element.Expression)
650   Вызывает HandleVisitBeginExpression(Material, Element, Transaction)
653 Иначе
653   Если (Element.Value)
655     Вызывает HandleVisitBeginValue(Element, Transaction)
658   Иначе
658     Если (Element.Parameter)
660       Объявляет — bool bWasGenerated;
661       Объявляет — FString Name = GetParameterName(Material, Element.SiblingIndex, &bWasGenerated);
666       Если (!bKeepCompiledStructure && bWasGenerated)
668         Записывает в TraverseInlineSwap значение TraverseResult
669         Вызывает TraverseResult.Reset()
671         Вызывает Swap(Indent, IndentInlineSwap)
672         Записывает в Indent значение 0
675       Иначе
677         Объявляет — mi::base::Handle<const mi::neuraylib::IType> Type(Element.Parameter->Value->get_type());
679         Операция — TraverseResult << GetIndentation(Indent) << TEXT("uniform " << TypeToString(Type.get())) << TEXT(" ") << Name << TEXT(" = ")
683     Иначе
683       Если (Element.Temporary)
685         Объявляет — mi::base::Handle<const mi::neuraylib::IType> TemporaryReturnType(Element.Temporary->Expression->get_type());
688         Объявляет — const FString ReturnType = TypeToString(TemporaryReturnType.get());
690         Если (ReturnType.Find(TEXT("::"), ESearchCase::IgnoreCase, ESearchDir::FromEnd) != INDEX_NONE)
692           Вызывает Imports.Add(ReturnType)
695         Операция — TraverseResult << GetIndentation(Indent) << ReturnType << TEXT(" ") << GetTemporaryName(Element.SiblingIndex) << TEXT(" = ")
```

<a id="sym-201295"></a>

## Mdl::FMaterialPrinter::HandleVisitChildExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 699 · function

```
void Mdl::FMaterialPrinter::HandleVisitChildExpression(const FTraversalElement & Element,uint32 ChildIndex,mi::neuraylib::ITransaction * Transaction)
```

AST · строки 699–790

```
701 Выбор ветви — switch (Element.Expression->get_kind())
703   Ветка mi::neuraylib::IExpression::EK_DIRECT_CALL
705     Объявляет — const mi::base::Handle<const mi::neuraylib::IExpression_direct_call> ExprDcall( Element.Expression->get_interface<const mi::neuraylib::IExpression_direct_call>());
707     Объявляет — const mi::base::Handle<const mi::neuraylib::IExpression_list> Arguments(ExprDcall->get_arguments());
708     Объявляет — const mi::base::Handle<const mi::neuraylib::IFunction_definition> FuncDef( Transaction->access<mi::neuraylib::IFunction_definition>(ExprDcall->get_definition()));
710     Объявляет — const mi::neuraylib::IFunction_definition::Semantics Semantic = FuncDef->get_semantic();
712     Объявляет — FString FunctionName = FuncDef->get_mdl_name();
713     Объявляет — int32 Index = 0;
714     Вызывает FunctionName.FindChar('(', Index)
715     Записывает в FunctionName значение FunctionName.Mid(0, Index)
719     Если (IsSelectorOperator(Semantic))
721       Завершает вызов без значения
724     Если (IsUnaryOperator(Semantic))
726       Объявляет — FString Op = FunctionName.Mid(8);
727       Операция — TraverseResult << Op
728       Завершает вызов без значения
731     Если (IsBinaryOperator(Semantic))
733       Если (ChildIndex == 1)
735         Объявляет — FString Op = FunctionName.Mid(8);
736         Операция — TraverseResult << TEXT(" ") << Op << TEXT(" ")
738       Завершает вызов без значения
741     Если (IsTernaryOperator(Semantic))
743       Если (ChildIndex == 1)
745         Операция — TraverseResult << TEXT("\n") << GetIndentation(Indent) << TEXT("? ")
747       Иначе
747         Если (ChildIndex == 2)
749           Операция — TraverseResult << TEXT("\n") << GetIndentation(Indent) << TEXT(": ")
751       Завершает вызов без значения
754     Если (IsArrayIndexOperator(Semantic))
756       Если (ChildIndex == 1)
758         Операция — TraverseResult << TEXT("[")
760       Завершает вызов без значения
764     Если (IsTypeConverter(Semantic))
766       Операция — TraverseResult << (ChildIndex == 0 ? "" : ",")
767       Завершает вызов без значения
772     Если (IsCallLikeOperator(Semantic) || IsConstructor(Semantic))
774       Операция — TraverseResult << (ChildIndex == 0 ? "\n" : ",\n") << GetIndentation(Indent) << Arguments->get_name(ChildIndex) << TEXT(": ")
776       Завершает вызов без значения
779     Если (IsArrayConstructor(Semantic))
781       Операция — TraverseResult << (ChildIndex == 0 ? "\n" : ",\n") << GetIndentation(Indent)
782       Завершает вызов без значения
784     Вызывает UE_LOGF(LogMDLImporter, Error, "[MaterialPrinter] ran into unhandled Semantic: '%ls' Semantic: '%d'", *FunctionName, Semantic)
785     Завершает вызов без значения
787   Ветка default
788     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-201296"></a>

## Mdl::FMaterialPrinter::VisitChild

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 792 · function

```
void Mdl::FMaterialPrinter::VisitChild(const mi::neuraylib::ICompiled_material &,const FTraversalElement & Element,uint32,uint32 ChildIndex,mi::neuraylib::ITransaction * Transaction)
```

AST · строки 792–827

```
796 Если (Element.Expression)
798   Вызывает HandleVisitChildExpression(Element, ChildIndex, Transaction)
801 Иначе
801   Если (Element.Value)
803     Выбор ветви — switch (Element.Value->get_kind())
805       Ветка mi::neuraylib::IValue::VK_VECTOR
806       Ветка mi::neuraylib::IValue::VK_COLOR
807       Ветка mi::neuraylib::IValue::VK_ARRAY
809         Если (ChildIndex != 0)
811           Операция — TraverseResult << TEXT(", ")
813         Завершает вызов без значения
816       Ветка mi::neuraylib::IValue::VK_MATRIX
817       Ветка mi::neuraylib::IValue::VK_STRUCT
819         Операция — TraverseResult << (ChildIndex == 0 ? TEXT("\n") : TEXT(",\n")) << GetIndentation(Indent)
820         Завершает вызов без значения
823       Ветка default
824         Завершает вызов без значения
```

<a id="sym-201297"></a>

## Mdl::FMaterialPrinter::HandleVisitEndExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 829 · function

```
void Mdl::FMaterialPrinter::HandleVisitEndExpression(const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

AST · строки 829–906

```
831 Выбор ветви — switch (Element.Expression->get_kind())
833   Ветка mi::neuraylib::IExpression::EK_DIRECT_CALL
835     Объявляет — const mi::base::Handle<const mi::neuraylib::IExpression_direct_call> ExprDcall( Element.Expression->get_interface<const mi::neuraylib::IExpression_direct_call>());
837     Объявляет — const mi::base::Handle<const mi::neuraylib::IExpression_list> Args(ExprDcall->get_arguments());
838     Объявляет — const mi::base::Handle<const mi::neuraylib::IFunction_definition> FuncDef( Transaction->access<mi::neuraylib::IFunction_definition>(ExprDcall->get_definition()));
841     Объявляет — const mi::neuraylib::IFunction_definition::Semantics Semantic = FuncDef->get_semantic();
843     Если (IsUnaryOperator(Semantic))
845       Выходит из ближайшего цикла или switch — break;
848     Если (IsArrayIndexOperator(Semantic))
850       Операция — TraverseResult << TEXT("]")
851       Выходит из ближайшего цикла или switch — break;
853     Если (IsSelectorOperator(Semantic))
855       Объявляет — FString Selector = UTF8_TO_TCHAR(FuncDef->get_mdl_name());
856       Объявляет — int32 Index = 0;
857       Вызывает Selector.FindChar('(', Index)
858       Записывает в Selector значение Selector.Mid(0, Index)
859       Записывает в Index значение 0
860       Вызывает Selector.FindLastChar('.', Index)
861       Записывает в Selector значение Selector.Mid(Index)
862       Операция — TraverseResult << Selector
863       Выходит из ближайшего цикла или switch — break;
866     Если (IsBinaryOperator(Semantic) || IsTernaryOperator(Semantic))
868       Операция — TraverseResult << TEXT(")")
869       Выходит из ближайшего цикла или switch — break;
871     Если (IsTypeConverter(Semantic))
873       Операция — TraverseResult << TEXT(")/*type conversion*/")
874       Выходит из ближайшего цикла или switch — break;
878     Если (IsCallLikeOperator(Semantic) || IsConstructor(Semantic))
880       Объявляет — mi::Size ArgCount = FuncDef->get_parameter_count();
881       Если (ArgCount == 0)
883         Выходит из ближайшего цикла или switch — break;
886       Операция — TraverseResult << TEXT("\n") << GetIndentation(Indent, -1) << TEXT(")")
887       Выходит из ближайшего цикла или switch — break;
890     Если (IsArrayConstructor(Semantic))
894       Операция — TraverseResult << TEXT("\n") << GetIndentation(Indent, -1) << TEXT(")")
895       Выходит из ближайшего цикла или switch — break;
899     Объявляет — FString Name = UTF8_TO_TCHAR(FuncDef->get_mdl_name());
900     Вызывает UE_LOGF(LogMDLImporter, Error, "[MaterialPrinter] ran into unhandled Semantic: '%ls' Semantic: '%d'", *Name, Semantic)
901     Выходит из ближайшего цикла или switch — break;
903   Ветка default
904     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-201298"></a>

## Mdl::FMaterialPrinter::HandleVisitEndParameter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 908 · function

```
void Mdl::FMaterialPrinter::HandleVisitEndParameter(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element)
```

AST · строки 908–948

```
911 Объявляет — bool bWasGenerated;
912 Объявляет — FString Name = GetParameterName(Material, Element.SiblingIndex, &bWasGenerated);
919 Если (!bKeepCompiledStructure && bWasGenerated)
922   Вызывает ParametersToInline.Add(Name, TraverseResult)
924   Вызывает TraverseResult.Reset()
925   Записывает в TraverseResult значение TraverseInlineSwap
927   Вызывает Swap(Indent, IndentInlineSwap)
932   Если (Element.SiblingIndex == Element.SiblingCount - 1)
936     Если (TraverseResult.EndsWith(TEXT(",\n")))
938       Вызывает TraverseResult.RemoveAt(TraverseResult.Len() - 2, 2)
939       Операция — TraverseResult << TEXT("\n")
944 Иначе
946   Операция — TraverseResult << ((Element.SiblingIndex < Element.SiblingCount - 1) ? ",\n" : "\n")
```

<a id="sym-201299"></a>

## Mdl::FMaterialPrinter::VisitEnd

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 950 · function

```
void Mdl::FMaterialPrinter::VisitEnd(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

AST · строки 950–997

```
955 Если (Element.Expression)
957   Вызывает HandleVisitEndExpression(Element, Transaction)
961 Иначе
961   Если (Element.Value)
963     Выбор ветви — switch (Element.Value->get_kind())
965       Ветка mi::neuraylib::IValue::VK_VECTOR
966       Ветка mi::neuraylib::IValue::VK_COLOR
967       Ветка mi::neuraylib::IValue::VK_ARRAY
969         Операция — TraverseResult << TEXT(")")
970         Выходит из ближайшего цикла или switch — break;
973       Ветка mi::neuraylib::IValue::VK_STRUCT
974       Ветка mi::neuraylib::IValue::VK_MATRIX
976         Операция — TraverseResult << TEXT("\n") << GetIndentation(Indent, -1) << TEXT(")")
977         Выходит из ближайшего цикла или switch — break;
980       Ветка default
981         Выходит из ближайшего цикла или switch — break;
985   Иначе
985     Если (Element.Parameter)
987       Вызывает HandleVisitEndParameter(Material, Element)
991     Иначе
991       Если (Element.Temporary)
993         Операция — TraverseResult << TEXT(";\n")
996 Операция — Indent--
```

<a id="sym-201300"></a>

## Mdl::FMaterialPrinter::TypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 999 · function

```
FString Mdl::FMaterialPrinter::TypeToString(const mi::neuraylib::IType * Type)
```

AST · строки 999–1071

```
1001 Объявляет — mi::base::Handle<const mi::neuraylib::IType_atomic> AtomicType(Type->get_interface<const mi::neuraylib::IType_atomic>());
1002 Если (AtomicType)
1004   Возвращает AtomicTypeToString(AtomicType.get())
1007 Выбор ветви — switch (Type->get_kind())
1009   Ветка mi::neuraylib::IType::TK_COLOR
1011     Возвращает TEXT("color")
1013   Ветка mi::neuraylib::IType::TK_STRUCT
1015     Объявляет — mi::base::Handle<const mi::neuraylib::IType_struct> StructType(Type->get_interface<const mi::neuraylib::IType_struct>());
1016     Возвращает StructTypeToString(StructType.get())
1018   Ветка mi::neuraylib::IType::TK_ARRAY
1020     Объявляет — mi::base::Handle<const mi::neuraylib::IType_array> ArrayType(Type->get_interface<const mi::neuraylib::IType_array>());
1021     Возвращает ArrayTypeToString(ArrayType.get())
1023   Ветка mi::neuraylib::IType::TK_VECTOR
1025     Объявляет — mi::base::Handle<const mi::neuraylib::IType_vector> VectorType(Type->get_interface<const mi::neuraylib::IType_vector>());
1026     Возвращает VectorTypeToString(VectorType.get())
1029   Ветка mi::neuraylib::IType::TK_TEXTURE
1031     Объявляет — mi::base::Handle<const mi::neuraylib::IType_texture> TextureType(Type->get_interface<const mi::neuraylib::IType_texture>());
1032     Выбор ветви — switch (TextureType->get_shape())
1034       Ветка mi::neuraylib::IType_texture::TS_2D
1035         Возвращает TEXT("texture_2d")
1037       Ветка mi::neuraylib::IType_texture::TS_3D
1038         Возвращает TEXT("texture_3d")
1040       Ветка mi::neuraylib::IType_texture::TS_CUBE
1041         Возвращает TEXT("texture_cube")
1043       Ветка mi::neuraylib::IType_texture::TS_PTEX
1044         Возвращает TEXT("texture_ptex")
1046       Ветка default
1047         Выходит из ближайшего цикла или switch — break;
1050     Выходит из ближайшего цикла или switch — break;
1052   Ветка mi::neuraylib::IType::TK_LIGHT_PROFILE
1053     Возвращает TEXT("light_profile")
1055   Ветка mi::neuraylib::IType::TK_BSDF_MEASUREMENT
1056     Возвращает TEXT("bsdf_measurement")
1058   Ветка mi::neuraylib::IType::TK_BSDF
1059     Возвращает TEXT("bsdf")
1061   Ветка mi::neuraylib::IType::TK_EDF
1062     Возвращает TEXT("edf")
1064   Ветка mi::neuraylib::IType::TK_VDF
1065     Возвращает TEXT("vdf")
1067   Ветка default
1068     Выходит из ближайшего цикла или switch — break;
1070 Возвращает TEXT("UNKNOWN_TYPE")
```

<a id="sym-201301"></a>

## Mdl::FMaterialPrinter::EnumTypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 1073 · function

```
FString Mdl::FMaterialPrinter::EnumTypeToString(const mi::neuraylib::IType_enum * EnumType)
```

AST · строки 1073–1080

```
1075 Объявляет — FString Symbol = EnumType->get_symbol();
1078 Вызывает Imports.Add(Symbol)
1079 Возвращает Symbol
```

<a id="sym-201302"></a>

## Mdl::FMaterialPrinter::StructTypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 1082 · function

```
FString Mdl::FMaterialPrinter::StructTypeToString(const mi::neuraylib::IType_struct * StructType,bool * bIsMaterialKeyword)
```

AST с фрагментами · строки 1082–1113

```
1084 Объявляет — FString Symbol = UTF8_TO_TCHAR(StructType->get_symbol());
1088 Если (Symbol == TEXT("::material") || Symbol == TEXT("::bsdf") || Symbol == TEXT("::edf") || Symbol == TEXT("::vdf") || Symbol == TEXT("::material_surface") || Symbol == TEXT("::material_emission") || Symbol == TEXT("::material_volume") || Symbol == TEXT("::material_geometry"))
1092   Если (bKeepCompiledStructure && TraversalStage == ETraveralStage::Parameters)
1094     Вызывает UE_LOG(LogMDLImporter, Error, TEXT("[MaterialPrinter]The compiled material defines a \
					parameter of type '%s' ', which results in the printing of invalid mdl code."), *Symbol.Mid(2))
1099   Если (bIsMaterialKeyword)
1101     Записывает в *bIsMaterialKeyword значение true
1103   Возвращает Symbol.Mid(2)
1105 Если (bIsMaterialKeyword)
1107   Записывает в *bIsMaterialKeyword значение false
1111 Вызывает Imports.Add(Symbol)
1112 Возвращает Symbol
```

<a id="sym-201303"></a>

## Mdl::FMaterialPrinter::AtomicTypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 1115 · function

```
FString Mdl::FMaterialPrinter::AtomicTypeToString(const mi::neuraylib::IType_atomic * AtomicType)
```

AST · строки 1115–1138

```
1117 Выбор ветви — switch (AtomicType->get_kind())
1119   Ветка mi::neuraylib::IType::TK_BOOL
1120     Возвращает TEXT("bool")
1121   Ветка mi::neuraylib::IType::TK_INT
1122     Возвращает TEXT("int")
1123   Ветка mi::neuraylib::IType::TK_FLOAT
1124     Возвращает TEXT("float")
1125   Ветка mi::neuraylib::IType::TK_DOUBLE
1126     Возвращает TEXT("double")
1127   Ветка mi::neuraylib::IType::TK_STRING
1128     Возвращает TEXT("string")
1129   Ветка mi::neuraylib::IType::TK_ENUM
1131     Объявляет — mi::base::Handle<const mi::neuraylib::IType_enum> EnumType(AtomicType->get_interface<const mi::neuraylib::IType_enum>());
1132     Возвращает EnumTypeToString(EnumType.get())
1134   Ветка default
1135     Выходит из ближайшего цикла или switch — break;
1137 Возвращает TEXT("UNKNOWN_TYPE")
```

<a id="sym-201304"></a>

## Mdl::FMaterialPrinter::VectorTypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 1140 · function

```
FString Mdl::FMaterialPrinter::VectorTypeToString(const mi::neuraylib::IType_vector * VectorType)
```

AST · строки 1140–1144

```
1142 Объявляет — const mi::base::Handle<const mi::neuraylib::IType_atomic> ElemType(VectorType->get_element_type());
1143 Возвращает AtomicTypeToString(ElemType.get()) + FString::FromInt(VectorType->get_size())
```

<a id="sym-201305"></a>

## Mdl::FMaterialPrinter::MatrixTypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 1146 · function

```
FString Mdl::FMaterialPrinter::MatrixTypeToString(const mi::neuraylib::IType_matrix * MatrixType)
```

AST · строки 1146–1155

```
1148 Объявляет — const mi::base::Handle<const mi::neuraylib::IType_vector> ColumnType(MatrixType->get_element_type());
1150 Объявляет — const mi::base::Handle<const mi::neuraylib::IType_atomic> ElemType(ColumnType->get_element_type());
1152 Объявляет — FString Result = AtomicTypeToString(ElemType.get());
1153 Операция — Result << FString::FromInt(ColumnType->get_size()) << FString(TEXT("x")) << (int)MatrixType->get_size()
1154 Возвращает Result
```

<a id="sym-201306"></a>

## Mdl::FMaterialPrinter::ArrayTypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.cpp, строка 1157 · function

```
FString Mdl::FMaterialPrinter::ArrayTypeToString(const mi::neuraylib::IType_array * ArrayType)
```

AST · строки 1157–1174

```
1159 Объявляет — const mi::base::Handle<const mi::neuraylib::IType> ElemType(ArrayType->get_element_type());
1161 Объявляет — const mi::base::Handle<const mi::neuraylib::IType_atomic> AtomicType(ElemType->get_interface<const mi::neuraylib::IType_atomic>());
1163 Объявляет — FString Result = TypeToString(ElemType.get());
1164 Если (ArrayType->is_immediate_sized())
1166   Операция — Result << FString(TEXT("[")) << (int)ArrayType->get_size() << TEXT("]")
1168 Иначе
1170   Операция — Result << TEXT("[]")
1173 Возвращает Result
```

<a id="sym-201307"></a>

## Mdl::FMaterialPrinter::Print

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 36 · prototype

```
FString Mdl::FMaterialPrinter::Print(const mi::neuraylib::ICompiled_material & Material,mi::neuraylib::ITransaction * Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201287)

<a id="sym-201308"></a>

## Mdl::FMaterialPrinter::Print

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 38 · prototype

```
FString Mdl::FMaterialPrinter::Print(const mi::neuraylib::IMaterial_instance & Material,mi::neuraylib::IMdl_factory * MdlFactory,mi::neuraylib::ITransaction * Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201288)

<a id="sym-201309"></a>

## Mdl::FMaterialPrinter::StageBegin

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 46 · prototype

```
void Mdl::FMaterialPrinter::StageBegin(const mi::neuraylib::ICompiled_material & Material,ETraveralStage Stage,mi::neuraylib::ITransaction * Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201289)

<a id="sym-201310"></a>

## Mdl::FMaterialPrinter::StageEnd

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 47 · prototype

```
void Mdl::FMaterialPrinter::StageEnd(const mi::neuraylib::ICompiled_material & Material,ETraveralStage Stage,mi::neuraylib::ITransaction * Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201290)

<a id="sym-201311"></a>

## Mdl::FMaterialPrinter::VisitBegin

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 48 · prototype

```
void Mdl::FMaterialPrinter::VisitBegin(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201294)

<a id="sym-201312"></a>

## Mdl::FMaterialPrinter::VisitChild

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 51 · prototype

```
void Mdl::FMaterialPrinter::VisitChild(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element,uint32 childrenCount,uint32 ChildIndex,mi::neuraylib::ITransaction * Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201296)

<a id="sym-201313"></a>

## Mdl::FMaterialPrinter::VisitEnd

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 53 · prototype

```
void Mdl::FMaterialPrinter::VisitEnd(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201299)

<a id="sym-201314"></a>

## Mdl::FMaterialPrinter::EnumTypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 59 · prototype

```
FString Mdl::FMaterialPrinter::EnumTypeToString(const mi::neuraylib::IType_enum * EnumType)
```

[Разбор связанной реализации](symbols-0202.md#sym-201301)

Комментарий исходника

```
Returns the type of an enum as string.
```

<a id="sym-201315"></a>

## Mdl::FMaterialPrinter::StructTypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 61 · prototype

```
FString Mdl::FMaterialPrinter::StructTypeToString(const mi::neuraylib::IType_struct * StructType,bool * bIsMaterialKeyword=nullptr)
```

[Разбор связанной реализации](symbols-0202.md#sym-201302)

Комментарий исходника

```
Returns the type of a struct as string.
```

<a id="sym-201316"></a>

## Mdl::FMaterialPrinter::AtomicTypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 63 · prototype

```
FString Mdl::FMaterialPrinter::AtomicTypeToString(const mi::neuraylib::IType_atomic * AtomicType)
```

[Разбор связанной реализации](symbols-0202.md#sym-201303)

Комментарий исходника

```
Returns the type of an elemental type as string.
```

<a id="sym-201317"></a>

## Mdl::FMaterialPrinter::VectorTypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 65 · prototype

```
FString Mdl::FMaterialPrinter::VectorTypeToString(const mi::neuraylib::IType_vector * VectorType)
```

[Разбор связанной реализации](symbols-0202.md#sym-201304)

Комментарий исходника

```
Returns a vector type as string.
```

<a id="sym-201318"></a>

## Mdl::FMaterialPrinter::MatrixTypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 67 · prototype

```
FString Mdl::FMaterialPrinter::MatrixTypeToString(const mi::neuraylib::IType_matrix * MatrixType)
```

[Разбор связанной реализации](symbols-0202.md#sym-201305)

Комментарий исходника

```
Returns a matrix type as string.
```

<a id="sym-201319"></a>

## Mdl::FMaterialPrinter::ArrayTypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 69 · prototype

```
FString Mdl::FMaterialPrinter::ArrayTypeToString(const mi::neuraylib::IType_array * ArrayType)
```

[Разбор связанной реализации](symbols-0202.md#sym-201306)

Комментарий исходника

```
Returns an array type as string.
```

<a id="sym-201320"></a>

## Mdl::FMaterialPrinter::TypeToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 71 · prototype

```
FString Mdl::FMaterialPrinter::TypeToString(const mi::neuraylib::IType * Type)
```

[Разбор связанной реализации](symbols-0202.md#sym-201300)

Комментарий исходника

```
Returns the name of type as string.
```

<a id="sym-201321"></a>

## Mdl::FMaterialPrinter::HandleModulesAndImports

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 73 · prototype

```
void Mdl::FMaterialPrinter::HandleModulesAndImports(const mi::base::Handle<const mi::neuraylib::IFunction_definition> & FuncDef,int Semantic,FString & FunctionName)
```

[Разбор связанной реализации](symbols-0202.md#sym-201291)

<a id="sym-201322"></a>

## Mdl::FMaterialPrinter::HandleVisitBeginExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 74 · prototype

```
void Mdl::FMaterialPrinter::HandleVisitBeginExpression(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201292)

<a id="sym-201323"></a>

## Mdl::FMaterialPrinter::HandleVisitBeginValue

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 77 · prototype

```
void Mdl::FMaterialPrinter::HandleVisitBeginValue(const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201293)

<a id="sym-201324"></a>

## Mdl::FMaterialPrinter::HandleVisitChildExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 79 · prototype

```
void Mdl::FMaterialPrinter::HandleVisitChildExpression(const FTraversalElement & Element,uint32 ChildIndex,mi::neuraylib::ITransaction * Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201295)

<a id="sym-201325"></a>

## Mdl::FMaterialPrinter::HandleVisitEndExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 81 · prototype

```
void Mdl::FMaterialPrinter::HandleVisitEndExpression(const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201297)

<a id="sym-201326"></a>

## Mdl::FMaterialPrinter::HandleVisitEndParameter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialPrinter.h, строка 82 · prototype

```
void Mdl::FMaterialPrinter::HandleVisitEndParameter(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element)
```

[Разбор связанной реализации](symbols-0202.md#sym-201298)

<a id="sym-201327"></a>

## Mdl::IMaterialTraverser::Traverse

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.cpp, строка 23 · function

```
void Mdl::IMaterialTraverser::Traverse(const mi::neuraylib::ICompiled_material & Material,mi::neuraylib::ITransaction * Transaction)
```

AST · строки 23–56

```
25 Объявляет — mi::base::Handle<const mi::neuraylib::IExpression_direct_call> Body(Material.get_body());
28 Вызывает StageBegin(Material, ETraveralStage::Parameters, Transaction)
29 Объявляет — const uint32 ParamCount = Material.get_parameter_count();
30 Цикл — for (uint32 Index = 0; Index < ParamCount; ++Index)
32   Объявляет — const mi::base::Handle<const mi::neuraylib::IValue> Argugment(Material.get_argument(Index));
33   Объявляет — FParameter Parameter(Argugment.get());
34   Вызывает Traverse(Material, FTraversalElement(&Parameter, ParamCount, Index), Transaction)
36 Вызывает StageEnd(Material, ETraveralStage::Parameters, Transaction)
39 Вызывает StageBegin(Material, ETraveralStage::Temporaries, Transaction)
40 Объявляет — const uint32 TempCount = Material.get_temporary_count();
41 Цикл — for (uint32 Index = 0; Index < TempCount; ++Index)
43   Объявляет — const mi::base::Handle<const mi::neuraylib::IExpression> ReferencedExpression(Material.get_temporary(Index));
44   Объявляет — FTemporary Temporary(ReferencedExpression.get());
45   Вызывает Traverse(Material, FTraversalElement(&Temporary, TempCount, Index), Transaction)
47 Вызывает StageEnd(Material, ETraveralStage::Temporaries, Transaction)
50 Вызывает StageBegin(Material, ETraveralStage::Body, Transaction)
51 Вызывает Traverse(Material, FTraversalElement(Body.get()), Transaction)
52 Вызывает StageEnd(Material, ETraveralStage::Body, Transaction)
55 Вызывает StageBegin(Material, ETraveralStage::Finished, Transaction)
```

<a id="sym-201328"></a>

## Mdl::IMaterialTraverser::Traverse

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.cpp, строка 58 · function

```
void Mdl::IMaterialTraverser::Traverse(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

AST · строки 58–161

```
62 Вызывает VisitBegin(Material, Element, Transaction)
65 Если (Element.Expression)
67   Выбор ветви — switch (Element.Expression->get_kind())
69     Ветка mi::neuraylib::IExpression::EK_CONSTANT
71       Объявляет — const mi::base::Handle<const mi::neuraylib::IExpression_constant> ExprConstant( Element.Expression->get_interface<const mi::neuraylib::IExpression_constant>());
73       Объявляет — const mi::base::Handle<const mi::neuraylib::IValue> Value(ExprConstant->get_value());
75       Вызывает Traverse(Material, FTraversalElement(Value.get()), Transaction)
76       Выходит из ближайшего цикла или switch — break;
79     Ветка mi::neuraylib::IExpression::EK_DIRECT_CALL
81       Объявляет — const mi::base::Handle<const mi::neuraylib::IExpression_direct_call> ExprDcall( Element.Expression->get_interface<const mi::neuraylib::IExpression_direct_call>());
83       Объявляет — const mi::base::Handle<const mi::neuraylib::IExpression_list> Arguments(ExprDcall->get_arguments());
85       Объявляет — const uint32 ArgCount = Arguments->get_size();
86       Цикл — for (uint32 ArgIndex = 0; ArgIndex < ArgCount; ++ArgIndex)
88         Объявляет — mi::base::Handle<const mi::neuraylib::IExpression> Expression(Arguments->get_expression(ArgIndex));
90         Вызывает VisitChild(Material, Element, ArgCount, ArgIndex, Transaction)
91         Вызывает Traverse(Material, FTraversalElement(Expression.get(), ArgCount, ArgIndex), Transaction)
93       Выходит из ближайшего цикла или switch — break;
96     Ветка mi::neuraylib::IExpression::EK_PARAMETER
97     Ветка mi::neuraylib::IExpression::EK_TEMPORARY
98     Ветка mi::neuraylib::IExpression::EK_CALL
99     Ветка mi::neuraylib::IExpression::EK_FORCE_32_BIT
100       Выходит из ближайшего цикла или switch — break;
101     Ветка default
102       Выходит из ближайшего цикла или switch — break;
106 Иначе
106   Если (Element.Value)
108     Выбор ветви — switch (Element.Value->get_kind())
110       Ветка mi::neuraylib::IValue::VK_BOOL
111       Ветка mi::neuraylib::IValue::VK_INT
112       Ветка mi::neuraylib::IValue::VK_FLOAT
113       Ветка mi::neuraylib::IValue::VK_DOUBLE
114       Ветка mi::neuraylib::IValue::VK_STRING
115       Ветка mi::neuraylib::IValue::VK_ENUM
116       Ветка mi::neuraylib::IValue::VK_INVALID_DF
117       Ветка mi::neuraylib::IValue::VK_TEXTURE
118       Ветка mi::neuraylib::IValue::VK_LIGHT_PROFILE
119       Ветка mi::neuraylib::IValue::VK_BSDF_MEASUREMENT
120         Выходит из ближайшего цикла или switch — break;
123       Ветка mi::neuraylib::IValue::VK_VECTOR
124       Ветка mi::neuraylib::IValue::VK_MATRIX
125       Ветка mi::neuraylib::IValue::VK_COLOR
126       Ветка mi::neuraylib::IValue::VK_ARRAY
127       Ветка mi::neuraylib::IValue::VK_STRUCT
129         Объявляет — const mi::base::Handle<const mi::neuraylib::IValue_compound> ValueCompound( Element.Value->get_interface<const mi::neuraylib::IValue_compound>());
132         Объявляет — uint32 CompoundSize = ValueCompound->get_size();
133         Цикл — for (uint32 Index = 0; Index < CompoundSize; ++Index)
135           Объявляет — const mi::base::Handle<const mi::neuraylib::IValue> CompoundElement(ValueCompound->get_value(Index));
137           Вызывает VisitChild(Material, Element, CompoundSize, Index, Transaction)
138           Вызывает Traverse(Material, FTraversalElement(CompoundElement.get(), CompoundSize, Index), Transaction)
140         Выходит из ближайшего цикла или switch — break;
143       Ветка mi::neuraylib::IValue::VK_FORCE_32_BIT
144         Выходит из ближайшего цикла или switch — break;
145       Ветка default
146         Выходит из ближайшего цикла или switch — break;
150   Иначе
150     Если (Element.Parameter)
152       Вызывает Traverse(Material, FTraversalElement(Element.Parameter->Value), Transaction)
155     Иначе
155       Если (Element.Temporary)
157         Вызывает Traverse(Material, FTraversalElement(Element.Temporary->Expression), Transaction)
160 Вызывает VisitEnd(Material, Element, Transaction)
```

<a id="sym-201329"></a>

## Mdl::IMaterialTraverser::GetParameterName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.cpp, строка 163 · function

```
FString Mdl::IMaterialTraverser::GetParameterName(const mi::neuraylib::ICompiled_material & Material,uint32 Index,bool * bWasGenerated) const
```

AST · строки 163–174

```
165 Объявляет — FString Name = UTF8_TO_TCHAR(Material.get_parameter_name(Index));
168 Если (bWasGenerated)
170   Объявляет — int32 Found = 0;
171   Записывает в *bWasGenerated значение Name.FindChar('.', Found)
173 Возвращает Name
```

<a id="sym-201330"></a>

## Mdl::IMaterialTraverser::~IMaterialTraverser

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 27 · function

```
Mdl::IMaterialTraverser::~IMaterialTraverser()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-201331"></a>

## Mdl::IMaterialTraverser::FParameter::FParameter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 52 · function

```
Mdl::IMaterialTraverser::FParameter::FParameter(const mi::neuraylib::IValue * Value)
```

AST · строки 52–55

```
53 Инициализирует — : Value(Value)
54 Пустое тело функции.
```

<a id="sym-201332"></a>

## Mdl::IMaterialTraverser::FTemporary::FTemporary

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 66 · function

```
Mdl::IMaterialTraverser::FTemporary::FTemporary(const mi::neuraylib::IExpression * Expression)
```

AST · строки 66–69

```
67 Инициализирует — : Expression(Expression)
68 Пустое тело функции.
```

<a id="sym-201333"></a>

## Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 81 · prototype

```
Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement(const mi::neuraylib::IExpression * Expression,uint32 SiblingCount=1,uint32 SiblingIndex=0)
```

[Разбор связанной реализации](symbols-0202.md#sym-201347)

<a id="sym-201334"></a>

## Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 82 · prototype

```
Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement(const mi::neuraylib::IValue * Value,uint32 SiblingCount=1,uint32 SiblingIndex=0)
```

[Разбор связанной реализации](symbols-0202.md#sym-201348)

<a id="sym-201335"></a>

## Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 83 · prototype

```
Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement(const FParameter * Parameter,uint32 SiblingCount=1,uint32 SiblingIndex=0)
```

[Разбор связанной реализации](symbols-0202.md#sym-201349)

<a id="sym-201336"></a>

## Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 84 · prototype

```
Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement(const FTemporary * Temporary,uint32 SiblingCount=1,uint32 SiblingIndex=0)
```

[Разбор связанной реализации](symbols-0202.md#sym-201350)

<a id="sym-201337"></a>

## Mdl::IMaterialTraverser::IMaterialTraverser

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 103 · function

```
Mdl::IMaterialTraverser::IMaterialTraverser()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-201338"></a>

## Mdl::IMaterialTraverser::Traverse

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 112 · prototype

```
void Mdl::IMaterialTraverser::Traverse(const mi::neuraylib::ICompiled_material & Material,mi::neuraylib::ITransaction * Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201327)

Комментарий исходника

```
Traverses a compiled material and calls the corresponding virtual visit methods.
This method is meant to be called by deriving class to start the actual traversal.

@param Material - The material that is traversed.
@param Transaction - The transaction from which to access material data.
```

<a id="sym-201339"></a>

## Mdl::IMaterialTraverser::StageBegin

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 121 · prototype

```
void Mdl::IMaterialTraverser::StageBegin(const mi::neuraylib::ICompiled_material & Material,ETraveralStage Stage,mi::neuraylib::ITransaction * Transaction)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201340"></a>

## Mdl::IMaterialTraverser::StageEnd

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 132 · prototype

```
void Mdl::IMaterialTraverser::StageEnd(const mi::neuraylib::ICompiled_material & Material,ETraveralStage Stage,mi::neuraylib::ITransaction * Transaction)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201341"></a>

## Mdl::IMaterialTraverser::VisitBegin

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 141 · prototype

```
void Mdl::IMaterialTraverser::VisitBegin(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201342"></a>

## Mdl::IMaterialTraverser::VisitChild

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 156 · prototype

```
void Mdl::IMaterialTraverser::VisitChild(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element,uint32 ChildrenCount,uint32 ChildIndex,mi::neuraylib::ITransaction * Transaction)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201343"></a>

## Mdl::IMaterialTraverser::VisitEnd

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 166 · prototype

```
void Mdl::IMaterialTraverser::VisitEnd(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201344"></a>

## Mdl::IMaterialTraverser::GetParameterName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 179 · prototype

```
FString Mdl::IMaterialTraverser::GetParameterName(const mi::neuraylib::ICompiled_material & Material,uint32 Index,bool * bWasGenerated=nullptr) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201329)

Комментарий исходника

```
Gets the name of a parameter of the traversed material.

@param  Material - The material that is traversed.
@param  Index - Index of the parameter in the materials parameter list.
@param  bWasGenerated - Optional output parameter that indicates whether the parameter
was generated by the compiler rather than defined in the material definition.
@return The parameter name.
```

<a id="sym-201345"></a>

## Mdl::IMaterialTraverser::GetTemporaryName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 188 · prototype

```
FString Mdl::IMaterialTraverser::GetTemporaryName(uint32 Index) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201351)

Комментарий исходника

```
Gets the name of a temporary of the traversed material.
Since the name is usually unknown, due to optimization, a proper name is generated.

@param  Index - Index of the parameter in the materials temporary list.
@return The temporary name.
```

<a id="sym-201346"></a>

## Mdl::IMaterialTraverser::Traverse

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 199 · prototype

```
void Mdl::IMaterialTraverser::Traverse(const mi::neuraylib::ICompiled_material & Material,const FTraversalElement & Element,mi::neuraylib::ITransaction * Transaction)
```

[Разбор связанной реализации](symbols-0202.md#sym-201328)

Комментарий исходника

```
Recursive function that is used for the actual traversal.
The names of templates are lost during compilation. Therefore, we generate numbered ones.

@param Material - The material that is traversed..
@param Element - The element that is currently visited.
@param Transaction - The transaction from which to access material data.
```

<a id="sym-201347"></a>

## Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 202 · function

```
Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement(const mi::neuraylib::IExpression * Expression,uint32 SiblingCount,uint32 SiblingIndex)
```

Границы Ctags · строки 202–211

```
210 Пустое тело функции.
```

<a id="sym-201348"></a>

## Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 213 · function

```
Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement(const mi::neuraylib::IValue * Value,uint32 SiblingCount,uint32 SiblingIndex)
```

Границы Ctags · строки 213–222

```
221 Пустое тело функции.
```

<a id="sym-201349"></a>

## Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 224 · function

```
Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement(const FParameter * Parameter,uint32 SiblingCount,uint32 SiblingIndex)
```

Границы Ctags · строки 224–233

```
232 Пустое тело функции.
```

<a id="sym-201350"></a>

## Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 235 · function

```
Mdl::IMaterialTraverser::FTraversalElement::FTraversalElement(const FTemporary * Temporary,uint32 SiblingCount,uint32 SiblingIndex)
```

Границы Ctags · строки 235–244

```
243 Пустое тело функции.
```

<a id="sym-201351"></a>

## Mdl::IMaterialTraverser::GetTemporaryName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MaterialTraverser.h, строка 246 · function

```
FString Mdl::IMaterialTraverser::GetTemporaryName(uint32 Index) const
```

AST · строки 246–249

```
248 Возвращает FString("temporary_") + FString::FromInt(Index)
```

<a id="sym-201352"></a>

## Mdl::ToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MdlCommon.cpp, строка 10 · function

```
const TCHAR * Mdl::ToString(EValueType Type)
```

AST · строки 10–29

```
13 Выбор ветви — switch (Type)
15   Ветка Mdl::EValueType::Float
16     Возвращает TEXT("Float32")
17   Ветка Mdl::EValueType::Float2
18     Возвращает TEXT("Float32<2>")
19   Ветка Mdl::EValueType::Float3
20     Возвращает TEXT("Float32<3>")
21   Ветка Mdl::EValueType::ColorRGB
22     Возвращает TEXT("Rgb_fp")
23   Ветка Mdl::EValueType::ColorRGBA
24     Возвращает TEXT("Color")
25   Ветка default
26     Вызывает checkSlow(false)
27     Возвращает TEXT("Float32")
```

<a id="sym-201353"></a>

## Mdl::ToString

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MdlCommon.cpp, строка 31 · function

```
const TCHAR * Mdl::ToString(EParameterType Type)
```

AST · строки 31–68

```
33 Выбор ветви — switch (Type)
35   Ветка Mdl::EParameterType::BaseColor
36     Возвращает TEXT("BaseColor")
37   Ветка Mdl::EParameterType::Metallic
38     Возвращает TEXT("Metallic")
39   Ветка Mdl::EParameterType::Specular
40     Возвращает TEXT("Specular")
41   Ветка Mdl::EParameterType::Roughness
42     Возвращает TEXT("Roughness")
43   Ветка Mdl::EParameterType::Opacity
44     Возвращает TEXT("Opacity")
45   Ветка Mdl::EParameterType::Normal
46     Возвращает TEXT("Normal")
47   Ветка Mdl::EParameterType::Displacement
48     Возвращает TEXT("Displacement")
49   Ветка Mdl::EParameterType::ClearcoatWeight
50     Возвращает TEXT("ClearcoatWeight")
51   Ветка Mdl::EParameterType::ClearcoatRoughness
52     Возвращает TEXT("ClearcoatRoughness")
53   Ветка Mdl::EParameterType::ClearcoatNormal
54     Возвращает TEXT("ClearcoatNormal")
55   Ветка Mdl::EParameterType::IOR
56     Возвращает TEXT("IOR")
57   Ветка Mdl::EParameterType::VolumeAbsorption
58     Возвращает TEXT("VolumeAbsorption")
59   Ветка Mdl::EParameterType::VolumeScattering
60     Возвращает TEXT("VolumeScattering")
61   Ветка Mdl::EParameterType::Emission
62     Возвращает TEXT("Emission")
63   Ветка Mdl::EParameterType::Count
64     Возвращает TEXT("Count")
65   Ветка default
66     Возвращает TEXT("Unknown")
```

<a id="sym-201354"></a>

## Mdl::ComponentCount

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/MdlCommon.cpp, строка 70 · function

```
uint32 Mdl::ComponentCount(EValueType Type)
```

AST · строки 70–87

```
72 Выбор ветви — switch (Type)
74   Ветка Mdl::EValueType::Float
75     Возвращает 1
76   Ветка Mdl::EValueType::Float2
77     Возвращает 2
78   Ветка Mdl::EValueType::Float3
79   Ветка Mdl::EValueType::ColorRGB
80     Возвращает 3
81   Ветка Mdl::EValueType::ColorRGBA
82     Возвращает 4
83   Ветка default
84     Вызывает checkSlow(false)
85     Возвращает 0
```

<a id="sym-201355"></a>

## Mdl::FSemanticParser::FSemanticParser

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/SemanticParser.h, строка 24 · function

```
Mdl::FSemanticParser::FSemanticParser(const char * BasePath,mi::neuraylib::ITransaction * Transaction,const mi::neuraylib::ICompiled_material * Material)
```

AST · строки 24–32

```
25 Инициализирует — : ParentCall(Lookup::GetCall(BasePath, Material)) , Semantic((mi::neuraylib::IFunction_definition::Semantics)Lookup::GetSemantic(Transaction, ParentCall.get())) , Transaction(Transaction) , Material(Material)
30 Записывает в PathPrefix значение ANSI_TO_TCHAR(BasePath)
31 Вызывает PathPrefix.Append(TEXT("."))
```

<a id="sym-201356"></a>

## Mdl::FSemanticParser::SetNextCall

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/SemanticParser.h, строка 34 · function

```
void Mdl::FSemanticParser::SetNextCall(const char * SubPath)
```

AST · строки 34–40

```
36 Записывает в ParentCall значение Lookup::GetCall(SubPath, Material, ParentCall.get())
37 Записывает в Semantic значение (mi::neuraylib::IFunction_definition::Semantics)Lookup::GetSemantic(Transaction, ParentCall.get())
38 Вызывает PathPrefix.Append(ANSI_TO_TCHAR(SubPath))
39 Вызывает PathPrefix.Append(TEXT("."))
```

<a id="sym-201357"></a>

## Mdl::__anonc2f8abdd0111::GetPixelType

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 37 · function

```
const char * Mdl::__anonc2f8abdd0111::GetPixelType(int Channels)
```

AST · строки 37–55

```
40 Выбор ветви — switch (Channels)
42   Ветка 1
43     Возвращает "Float32"
44   Ветка 2
45     Возвращает "Float32<2>"
46   Ветка 3
47     Возвращает "Rgb_fp"
48   Ветка 4
49     Возвращает "Color"
50   Ветка default
51     Выходит из ближайшего цикла или switch — break;
53 Вызывает UE_LOGF(LogMDLImporter, Error, "Unsupported channel count %d", Channels)
54 Возвращает nullptr
```

<a id="sym-201358"></a>

## Mdl::Util::GetTextureFileName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 59 · function

```
FString Mdl::Util::GetTextureFileName(const mi::neuraylib::ITexture * Texture)
```

AST · строки 59–67

```
61 Вызывает check(Texture)
62 Объявляет — FString FileName = ANSI_TO_TCHAR(Texture->get_image());
63 Вызывает FileName.RemoveFromStart("MI_default_image_")
64 Вызывает FileName.RemoveFromEnd("_")
65 Вызывает FPaths::NormalizeDirectoryName(FileName)
66 Возвращает FileName
```

<a id="sym-201359"></a>

## Mdl::Util::CreateMaterialInstance

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 69 · function

```
bool Mdl::Util::CreateMaterialInstance(mi::neuraylib::ITransaction * Transaction,const FString & MaterialDbName,const FString & MaterialInstanceDbName)
```

AST · строки 69–96

```
71 Объявляет — mi::base::Handle<const mi::neuraylib::IMaterial_definition> MaterialCheck( Transaction->access<mi::neuraylib::IMaterial_definition>(TCHAR_TO_ANSI(*MaterialInstanceDbName)));
73 Если (MaterialCheck)
75   Вызывает UE_LOGF(LogMDLImporter, Log, "Material instance was already created %ls", *MaterialInstanceDbName)
77   Возвращает false
82 Объявляет — mi::base::Handle<const mi::neuraylib::IMaterial_definition> MaterialDefinition( Transaction->access<mi::neuraylib::IMaterial_definition>(TCHAR_TO_ANSI(*MaterialDbName)));
84 Если (!MaterialDefinition)
86   Возвращает false
89 Объявляет — mi::Sint32 Result;
90 Объявляет — mi::base::Handle<mi::neuraylib::IMaterial_instance> MaterialInstance(MaterialDefinition->create_material_instance(nullptr, &Result));
91 Записывает в MDL_CHECK_RESULT() значение Result
93 Записывает в MDL_CHECK_RESULT() значение Transaction->store(MaterialInstance.get(), TCHAR_TO_ANSI(*MaterialInstanceDbName))
95 Возвращает true
```

<a id="sym-201360"></a>

## Mdl::Util::CompileMaterialInstance

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 98 · function

```
bool Mdl::Util::CompileMaterialInstance(mi::neuraylib::ITransaction * Transaction,mi::neuraylib::INeuray * Neuray,const FString & MaterialInstanceDbName,const FString & MaterialCompiledDbName,bool bIsClassCompilation,float MetersPerSceneUnit)
```

AST · строки 98–143

```
105 Объявляет — mi::base::Handle<const mi::neuraylib::IMaterial_instance> MaterialInstance( Transaction->access<mi::neuraylib::IMaterial_instance>(TCHAR_TO_ANSI(*MaterialInstanceDbName)));
107 Если (!MaterialInstance)
109   Возвращает false
112 Объявляет — mi::Uint32 Flags = bIsClassCompilation ? mi::neuraylib::IMaterial_instance::CLASS_COMPILATION : mi::neuraylib::IMaterial_instance::DEFAULT_OPTIONS;
115 Объявляет — mi::neuraylib::IMdl_factory* MdlFactory = Neuray->get_api_component<mi::neuraylib::IMdl_factory>();
116 Объявляет — mi::base::Handle<mi::neuraylib::IMdl_execution_context> Context(MdlFactory->create_execution_context());
117 Вызывает Context->set_option(TCHAR_TO_ANSI(TEXT("mdl_meters_per_scene_unit")), MetersPerSceneUnit)
121 Объявляет — mi::base::Handle<mi::neuraylib::ICompiled_material> CompiledMaterial( MaterialInstance->create_compiled_material(Flags, Context.get()));
124 Объявляет — uint64 ErrorCount = Context->get_error_messages_count();
125 Если (ErrorCount != 0)
127   Вызывает UE_LOGF(LogMDLImporter, Error, "There were errors creating compiled material '%ls':", *MaterialInstanceDbName)
128   Цикл — for (uint64 Index = 0; Index < ErrorCount; Index++)
130     Объявляет — const mi::neuraylib::IMessage* Message = Context->get_error_message(Index);
131     Если (Message)
133       Вызывает UE_LOGF(LogMDLImporter, Error, "Error %llu: '%ls'", Index, ANSI_TO_TCHAR(Message->get_string()))
136   Возвращает false
140 Записывает в MDL_CHECK_RESULT() значение Transaction->store(CompiledMaterial.get(), TCHAR_TO_ANSI(*MaterialCompiledDbName))
142 Возвращает true
```

<a id="sym-201361"></a>

## Mdl::Util::CreateCanvas

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 145 · function

```
mi::neuraylib::ICanvas * Mdl::Util::CreateCanvas(int Channels,int Width,int Height,mi::neuraylib::INeuray * Neuray,float Gamma)
```

AST · строки 145–152

```
147 Объявляет — mi::neuraylib::IImage_api* ImageApi = Neuray->get_api_component<mi::neuraylib::IImage_api>();
148 Объявляет — const char* PixelType = GetPixelType(Channels);
149 Объявляет — mi::neuraylib::ICanvas* Canvas = ImageApi->create_canvas(PixelType, Width, Height, 1, false, Gamma);
151 Возвращает Canvas
```

<a id="sym-201362"></a>

## Mdl::Util::CreateCanvas

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 154 · function

```
mi::neuraylib::ICanvas * Mdl::Util::CreateCanvas(int Channels,int Width,int Height,const void * Src,bool bFlipY,mi::neuraylib::INeuray * Neuray,float Gamma)
```

AST · строки 154–163

```
157 Объявляет — mi::neuraylib::IImage_api* ImageApi = Neuray->get_api_component<mi::neuraylib::IImage_api>();
158 Объявляет — const char* PixelType = GetPixelType(Channels);
159 Объявляет — mi::neuraylib::ICanvas* Canvas = ImageApi->create_canvas(PixelType, Width, Height, 1, false, Gamma);
160 Записывает в MDL_CHECK_RESULT() значение ImageApi->write_raw_pixels(Width, Height, Canvas, 0, 0, 0, Src, bFlipY, PixelType)
162 Возвращает Canvas
```

<a id="sym-201363"></a>

## Mdl::Util::CreateTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 165 · function

```
FString Mdl::Util::CreateTexture(mi::neuraylib::ITransaction * Transaction,const FString & TextureDbName,mi::neuraylib::ICanvas * Canvas,bool bIsShared)
```

AST · строки 165–183

```
171 Объявляет — mi::base::Handle<mi::neuraylib::IImage> Image(Transaction->create<mi::neuraylib::IImage>("Image"));
172 Записывает в MDL_CHECK_RESULT() значение Image->set_from_canvas(Canvas, bIsShared) == false
173 Объявляет — const FString ImageDbName = TextureDbName + TEXT("_image");
174 Записывает в MDL_CHECK_RESULT() значение Transaction->store(Image.get(), TCHAR_TO_ANSI(*ImageDbName))
177 Объявляет — mi::base::Handle<mi::neuraylib::ITexture> Texture(Transaction->create<mi::neuraylib::ITexture>("Texture"));
178 Записывает в MDL_CHECK_RESULT() значение Texture->set_image(TCHAR_TO_ANSI(*ImageDbName))
179 Объявляет — const FString ResultTextureDbName = TextureDbName + TEXT("_texture");
180 Записывает в MDL_CHECK_RESULT() значение Transaction->store(Texture.get(), TCHAR_TO_ANSI(*ResultTextureDbName))
182 Возвращает ResultTextureDbName
```

<a id="sym-201364"></a>

## Mdl::Util::GetChannelCount

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 185 · function

```
int Mdl::Util::GetChannelCount(const mi::neuraylib::ICanvas & Canvas)
```

AST · строки 185–200

```
187 Объявляет — mi::base::Handle<const mi::neuraylib::ITile> Tile(Canvas.get_tile());
189 Объявляет — const FString Type = ANSI_TO_TCHAR(Tile->get_type());
190 Если (Type == TEXT("Float32"))
191   Возвращает 1
192 Если (Type == TEXT("Float32<2>"))
193   Возвращает 2
194 Если (Type == TEXT("Rgb_fp") || Type == TEXT("Float32<3>"))
195   Возвращает 3
196 Если (Type == TEXT("Color") || Type == TEXT("Float32<4>"))
197   Возвращает 4
198 Вызывает check(false)
199 Возвращает 0
```

<a id="sym-201365"></a>

## Mdl::Lookup::GetDirectCall

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 207 · function

```
const mi::neuraylib::IExpression_direct_call * Mdl::Lookup::GetDirectCall(const mi::neuraylib::IExpression * Expression,const mi::neuraylib::ICompiled_material * Material)
```

AST · строки 207–233

```
210 Если (!Expression)
212   Возвращает nullptr
215 Выбор ветви — switch (Expression->get_kind())
217   Ветка mi::neuraylib::IExpression::EK_DIRECT_CALL
218     Возвращает Expression->get_interface<mi::neuraylib::IExpression_direct_call>()
219   Ветка mi::neuraylib::IExpression::EK_TEMPORARY
221     Объявляет — mi::base::Handle<const mi::neuraylib::IExpression_temporary> ExpressionTemp( Expression->get_interface<const mi::neuraylib::IExpression_temporary>());
223     Объявляет — mi::base::Handle<const mi::neuraylib::IExpression_direct_call> ResultCall( Material->get_temporary<const mi::neuraylib::IExpression_direct_call>(ExpressionTemp->get_index()));
226     Вызывает ResultCall->retain()
227     Возвращает ResultCall.get()
229   Ветка default
230     Выходит из ближайшего цикла или switch — break;
232 Возвращает nullptr
```

<a id="sym-201366"></a>

## Mdl::Lookup::GetCallFromArgument

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 236 · function

```
const mi::neuraylib::IExpression_direct_call * Mdl::Lookup::GetCallFromArgument(const mi::neuraylib::ICompiled_material * Material,const mi::neuraylib::IExpression_direct_call * Call,const char * ArgumentName)
```

AST · строки 236–248

```
240 Если (!Call)
242   Возвращает nullptr
245 Объявляет — mi::base::Handle<const mi::neuraylib::IExpression_list> CallArguments(Call->get_arguments());
246 Объявляет — mi::base::Handle<const mi::neuraylib::IExpression> Arg(CallArguments->get_expression(ArgumentName));
247 Возвращает GetDirectCall(Arg.get(), Material)
```

<a id="sym-201367"></a>

## Mdl::Lookup::GetCall

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 252 · function

```
const mi::neuraylib::IExpression_direct_call * Mdl::Lookup::GetCall(const char * Path,const mi::neuraylib::ICompiled_material * Material,const mi::neuraylib::IExpression_direct_call * ParentCall)
```

AST · строки 252–286

```
256 Объявляет — mi::base::Handle<const mi::neuraylib::IExpression_direct_call> ResultCall;
258 Если (ParentCall == nullptr)
260   Объявляет — mi::base::Handle<const mi::neuraylib::IExpression> Expression(Material->lookup_sub_expression(Path));
261   Записывает в ResultCall значение GetDirectCall(Expression.get(), Material)
263 Иначе
265   Записывает в ResultCall значение mi::base::make_handle_dup(ParentCall)
267   Объявляет — TArray<FString> Paths;
268   Объявляет — const FString RemainingPath = Path;
269   Вызывает RemainingPath.ParseIntoArray(Paths, TEXT("."), true)
270   Перебор — for (const FString& Arg : Paths)
272     Записывает в ResultCall значение GetCallFromArgument(Material, ResultCall.get(), TCHAR_TO_ANSI(*Arg))
273     Если (!ResultCall)
275       Возвращает nullptr
279 Если (!ResultCall)
281   Возвращает nullptr
284 Вызывает ResultCall->retain()
285 Возвращает ResultCall.get()
```

<a id="sym-201368"></a>

## Mdl::Lookup::GetSemantic

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 290 · function

```
int Mdl::Lookup::GetSemantic(mi::neuraylib::ITransaction * Transaction,const mi::neuraylib::IExpression_direct_call * Call)
```

AST · строки 290–302

```
292 Если (!Call)
294   Возвращает mi::neuraylib::IFunction_definition::DS_UNKNOWN
297 Объявляет — mi::base::Handle<const mi::neuraylib::IFunction_definition> FunctionDef( Transaction->access<const mi::neuraylib::IFunction_definition>(Call->get_definition()));
299 Вызывает check(FunctionDef.is_valid_interface())
301 Возвращает FunctionDef->get_semantic()
```

<a id="sym-201369"></a>

## Mdl::Lookup::GetValidSubExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 304 · function

```
FString Mdl::Lookup::GetValidSubExpression(const char * SubExpression,const mi::neuraylib::ICompiled_material * Material)
```

AST · строки 304–317

```
306 Если (!SubExpression)
308   Возвращает FString()
311 Объявляет — mi::base::Handle<const mi::neuraylib::IExpression> Emission(Material->lookup_sub_expression(SubExpression));
312 Если (Emission.is_valid_interface())
314   Возвращает ANSI_TO_TCHAR(SubExpression)
316 Возвращает FString()
```

<a id="sym-201370"></a>

## Mdl::Lookup::GetCallDefinition

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 319 · function

```
FString Mdl::Lookup::GetCallDefinition(const char * SubExpression,const mi::neuraylib::ICompiled_material * Material)
```

AST · строки 319–335

```
321 Если (!SubExpression)
323   Возвращает FString()
326 Объявляет — mi::base::Handle<const mi::neuraylib::IExpression> Expression(Material->lookup_sub_expression(SubExpression));
328 Если (Expression.is_valid_interface() && Expression->get_kind() == mi::neuraylib::IExpression::EK_DIRECT_CALL)
330   Объявляет — mi::base::Handle<const mi::neuraylib::IExpression_direct_call> Call( Expression->get_interface<mi::neuraylib::IExpression_direct_call>());
332   Возвращает UTF8_TO_TCHAR(Call->get_definition())
334 Возвращает FString()
```

<a id="sym-201371"></a>

## Mdl::Lookup::GetArgument

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.cpp, строка 337 · function

```
const mi::neuraylib::IExpression * Mdl::Lookup::GetArgument(const mi::neuraylib::ICompiled_material * Material,const mi::neuraylib::IExpression_direct_call * ParentCall,const char * ArgumentName)
```

AST · строки 337–349

```
341 Если (!ParentCall)
343   Возвращает mi::base::make_handle<const mi::neuraylib::IExpression>(nullptr).get()
345 Объявляет — mi::base::Handle<const mi::neuraylib::IExpression_list> CallArgs(ParentCall->get_arguments());
347 Объявляет — const mi::neuraylib::IExpression* Arg = CallArgs->get_expression(ArgumentName);
348 Возвращает Arg
```

<a id="sym-201372"></a>

## Mdl::Util::GetMaterialDatabaseName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 29 · prototype

```
FString Mdl::Util::GetMaterialDatabaseName(const FString & ModuleName,const FString & MaterialName,bool bIgnorePrefix=false)
```

[Разбор связанной реализации](symbols-0202.md#sym-201389)

<a id="sym-201373"></a>

## Mdl::Util::GetMaterialInstanceName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 30 · prototype

```
FString Mdl::Util::GetMaterialInstanceName(const FString & MaterialDbName)
```

[Разбор связанной реализации](symbols-0202.md#sym-201390)

<a id="sym-201374"></a>

## Mdl::Util::GetModuleName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 31 · prototype

```
FString Mdl::Util::GetModuleName(const FString & MaterialDbName)
```

[Разбор связанной реализации](symbols-0202.md#sym-201391)

<a id="sym-201375"></a>

## Mdl::Util::GetTextureFileName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 32 · prototype

```
FString Mdl::Util::GetTextureFileName(const mi::neuraylib::ITexture * Texture)
```

[Разбор связанной реализации](symbols-0202.md#sym-201358)

<a id="sym-201376"></a>

## Mdl::Util::CreateMaterialInstance

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 38 · prototype

```
bool Mdl::Util::CreateMaterialInstance(mi::neuraylib::ITransaction * Transaction,const FString & MaterialDbName,const FString & MaterialInstanceDbName)
```

[Разбор связанной реализации](symbols-0202.md#sym-201359)

Комментарий исходника

```
Create a material instance from the material definition with the default arguments.
@return true if a new material instance was created, false if was previously created.
```

<a id="sym-201377"></a>

## Mdl::Util::CompileMaterialInstance

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 43 · prototype

```
bool Mdl::Util::CompileMaterialInstance(mi::neuraylib::ITransaction * Transaction,mi::neuraylib::INeuray * Neuray,const FString & MaterialInstanceDbName,const FString & MaterialCompiledDbName,bool bIsClassCompilation,float MetersPerSceneUnit)
```

[Разбор связанной реализации](symbols-0202.md#sym-201360)

Комментарий исходника

```
Compile a new material instance and stores it.
```

<a id="sym-201378"></a>

## Mdl::Util::CreateCanvas

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 53 · prototype

```
mi::neuraylib::ICanvas * Mdl::Util::CreateCanvas(int Channels,int Width,int Height,mi::neuraylib::INeuray * Neuray,float Gamma=1.f)
```

[Разбор связанной реализации](symbols-0202.md#sym-201361)

Комментарий исходника

```
Creates a image canvas with the size.
```

<a id="sym-201379"></a>

## Mdl::Util::CreateCanvas

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 58 · prototype

```
mi::neuraylib::ICanvas * Mdl::Util::CreateCanvas(int Channels,int Width,int Height,const void * Src,bool bFlipY,mi::neuraylib::INeuray * Neuray,float Gamma=1.f)
```

[Разбор связанной реализации](symbols-0202.md#sym-201362)

Комментарий исходника

```
Creates a image canvas with the given buffer data.
```

<a id="sym-201380"></a>

## Mdl::Util::CreateTexture

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 65 · prototype

```
FString Mdl::Util::CreateTexture(mi::neuraylib::ITransaction * Transaction,const FString & TextureDbName,mi::neuraylib::ICanvas * Canvas,bool bIsShared=false)
```

[Разбор связанной реализации](symbols-0202.md#sym-201363)

Комментарий исходника

```
Creates a texture in the database with the given canvas.
@return the texture's DB name.
```

<a id="sym-201381"></a>

## Mdl::Util::GetChannelCount

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 70 · prototype

```
int Mdl::Util::GetChannelCount(const mi::neuraylib::ICanvas & Canvas)
```

[Разбор связанной реализации](symbols-0202.md#sym-201364)

<a id="sym-201382"></a>

## Mdl::Lookup::GetCall

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 78 · prototype

```
const mi::neuraylib::IExpression_direct_call * Mdl::Lookup::GetCall(const char * Path,const mi::neuraylib::ICompiled_material * Material,const mi::neuraylib::IExpression_direct_call * ParentCall=nullptr)
```

[Разбор связанной реализации](symbols-0202.md#sym-201367)

Комментарий исходника

```
Looks up the sub expression 'path' within the compiled material starting at parent_call.
If parent_call is nullptr, the  material will be traversed from the root.
```

<a id="sym-201383"></a>

## Mdl::Lookup::GetSemantic

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 86 · prototype

```
int Mdl::Lookup::GetSemantic(mi::neuraylib::ITransaction * Transaction,const mi::neuraylib::IExpression_direct_call * Call)
```

[Разбор связанной реализации](symbols-0202.md#sym-201368)

Комментарий исходника

```
Returns the semantic of the function definition which corresponds to
the given call or DS::UNKNOWN in case the expression is nullptr.
```

<a id="sym-201384"></a>

## Mdl::Lookup::GetArgument

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 88 · prototype

```
const mi::neuraylib::IExpression * Mdl::Lookup::GetArgument(const mi::neuraylib::ICompiled_material * Material,const mi::neuraylib::IExpression_direct_call * ParentCall,const char * ArgumentName)
```

[Разбор связанной реализации](symbols-0202.md#sym-201371)

<a id="sym-201385"></a>

## Mdl::Lookup::GetValidSubExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 92 · prototype

```
FString Mdl::Lookup::GetValidSubExpression(const char * SubExpression,const mi::neuraylib::ICompiled_material * Material)
```

[Разбор связанной реализации](symbols-0202.md#sym-201369)

<a id="sym-201386"></a>

## Mdl::Lookup::GetValidSubExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 93 · prototype

```
FString Mdl::Lookup::GetValidSubExpression(const FString & SubExpression,const mi::neuraylib::ICompiled_material * Material)
```

[Разбор связанной реализации](symbols-0202.md#sym-201392)

<a id="sym-201387"></a>

## Mdl::Lookup::GetCallDefinition

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 95 · prototype

```
FString Mdl::Lookup::GetCallDefinition(const char * SubExpression,const mi::neuraylib::ICompiled_material * Material)
```

[Разбор связанной реализации](symbols-0202.md#sym-201370)

<a id="sym-201388"></a>

## Mdl::Lookup::GetCallDefinition

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 96 · prototype

```
FString Mdl::Lookup::GetCallDefinition(const FString & SubExpression,const mi::neuraylib::ICompiled_material * Material)
```

[Разбор связанной реализации](symbols-0202.md#sym-201393)

<a id="sym-201389"></a>

## Mdl::Util::GetMaterialDatabaseName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 103 · function

```
FString Mdl::Util::GetMaterialDatabaseName(const FString & ModuleName,const FString & MaterialName,bool bIgnorePrefix)
```

AST · строки 103–108

```
105 Если (bIgnorePrefix)
106   Возвращает TEXT("::") + ModuleName + TEXT("::") + MaterialName
107 Возвращает TEXT("mdl::") + ModuleName + TEXT("::") + MaterialName
```

<a id="sym-201390"></a>

## Mdl::Util::GetMaterialInstanceName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 110 · function

```
FString Mdl::Util::GetMaterialInstanceName(const FString & MaterialDbName)
```

AST · строки 110–113

```
112 Возвращает MaterialDbName + TEXT("_instanced")
```

<a id="sym-201391"></a>

## Mdl::Util::GetModuleName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 115 · function

```
FString Mdl::Util::GetModuleName(const FString & MaterialDbName)
```

AST · строки 115–121

```
117 Объявляет — FString ModuleName = MaterialDbName;
118 Вызывает ModuleName.RemoveAt(0, 2)
119 Записывает в ModuleName значение ModuleName.Mid(0, ModuleName.Find(TEXT("::")))
120 Возвращает ModuleName
```

<a id="sym-201392"></a>

## Mdl::Lookup::GetValidSubExpression

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 126 · function

```
FString Mdl::Lookup::GetValidSubExpression(const FString & SubExpression,const mi::neuraylib::ICompiled_material * Material)
```

AST · строки 126–129

```
128 Возвращает GetValidSubExpression(SubExpression.IsEmpty() ? nullptr : TCHAR_TO_ANSI(*SubExpression), Material)
```

<a id="sym-201393"></a>

## Mdl::Lookup::GetCallDefinition

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Private/mdl/Utility.h, строка 131 · function

```
FString Mdl::Lookup::GetCallDefinition(const FString & SubExpression,const mi::neuraylib::ICompiled_material * Material)
```

AST · строки 131–134

```
133 Возвращает GetCallDefinition(SubExpression.IsEmpty() ? nullptr : TCHAR_TO_ANSI(*SubExpression), Material)
```

<a id="sym-201394"></a>

## IMDLImporterModule::GetMDLImporter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLImporterModule.h, строка 21 · prototype

```
FMDLImporter & IMDLImporterModule::GetMDLImporter()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201395"></a>

## IMDLImporterModule::CreateFileImporter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLImporterModule.h, строка 23 · prototype

```
TUniquePtr<IMdlFileImporter> IMDLImporterModule::CreateFileImporter()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201396"></a>

## IMDLImporterModule::IsLoaded

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLImporterModule.h, строка 25 · prototype

```
bool IMDLImporterModule::IsLoaded()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201397"></a>

## IMDLImporterModule::Get

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLImporterModule.h, строка 32 · prototype

```
IMDLImporterModule & IMDLImporterModule::Get()
```

[Разбор связанной реализации](symbols-0202.md#sym-201400)

Комментарий исходника

```
Singleton-like access to MDLImporter

@return Returns MDLImporter singleton instance, loading the module on demand if needed
```

<a id="sym-201398"></a>

## IMDLImporterModule::IsAvailable

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLImporterModule.h, строка 39 · prototype

```
bool IMDLImporterModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0202.md#sym-201399)

Комментарий исходника

```
Checks to see if this module is loaded and ready.  It is only valid to call Get() if IsAvailable() returns true.

@return True if the module is loaded and ready to use
```

<a id="sym-201399"></a>

## IMDLImporterModule::IsAvailable

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLImporterModule.h, строка 43 · function

```
bool IMDLImporterModule::IsAvailable()
```

AST · строки 43–46

```
45 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-201400"></a>

## IMDLImporterModule::Get

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLImporterModule.h, строка 48 · function

```
IMDLImporterModule & IMDLImporterModule::Get()
```

Границы Ctags · строки 48–51

```
50 Возвращает FModuleManager::LoadModuleChecked<IMDLImporterModule>(ModuleName)
```

<a id="sym-201401"></a>

## UMDLImporterOptions::GetMdlSystemPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLImporterOptions.h, строка 45 · prototype

```
FString UMDLImporterOptions::GetMdlSystemPath()
```

[Разбор связанной реализации](symbols-0201.md#sym-200327)

<a id="sym-201402"></a>

## UMDLImporterOptions::GetMdlUserPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLImporterOptions.h, строка 46 · prototype

```
FString UMDLImporterOptions::GetMdlUserPath()
```

[Разбор связанной реализации](symbols-0201.md#sym-200328)

<a id="sym-201403"></a>

## FMdlMaterialImporter::ImportMaterialFromModule

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLMaterialImporter.h, строка 15 · prototype

```
UMaterialInterface * FMdlMaterialImporter::ImportMaterialFromModule(UPackage * ParentPackage,EObjectFlags ObjectFlags,const FString & MdlModuleName,const FString & MdlDefinitionName,const UMDLImporterOptions & ImporterOptions)
```

[Разбор связанной реализации](symbols-0201.md#sym-200373)

<a id="sym-201404"></a>

## FMdlMaterialImporter::AddSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLMaterialImporter.h, строка 18 · prototype

```
void FMdlMaterialImporter::AddSearchPath(const FString & SearchPath)
```

[Разбор связанной реализации](symbols-0201.md#sym-200371)

<a id="sym-201405"></a>

## FMdlMaterialImporter::RemoveSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLMaterialImporter.h, строка 19 · prototype

```
void FMdlMaterialImporter::RemoveSearchPath(const FString & SearchPath)
```

[Разбор связанной реализации](symbols-0201.md#sym-200372)

<a id="sym-201406"></a>

## FMdlMaterialImporter::FScopedSearchPath::FScopedSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLMaterialImporter.h, строка 24 · function

```
FMdlMaterialImporter::FScopedSearchPath::FScopedSearchPath(const FString & InSearchPath)
```

AST · строки 24–28

```
25 Инициализирует — : SearchPath( InSearchPath )
27 Вызывает AddSearchPath( SearchPath )
```

<a id="sym-201407"></a>

## FMdlMaterialImporter::FScopedSearchPath::~FScopedSearchPath

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLMaterialImporter.h, строка 30 · function

```
FMdlMaterialImporter::FScopedSearchPath::~FScopedSearchPath()
```

Передаёт управление RemoveSearchPath с аргументами  SearchPath . Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает RemoveSearchPath( SearchPath )
```

<a id="sym-201408"></a>

## UE::Mdl::Util::ConvertFilePathToModuleName

Plugins/Enterprise/MDLImporter/Source/MDLImporter/Public/MDLMaterialImporter.h, строка 46 · prototype

```
FString UE::Mdl::Util::ConvertFilePathToModuleName(const TCHAR * FilePath)
```

[Разбор связанной реализации](symbols-0201.md#sym-200374)

<a id="sym-201409"></a>

## UE::VariantManager::Get_CVar_VariantManager_CapturePropertyDialog

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/ConsoleVariables.cpp, строка 24 · function

```
TAutoConsoleVariable<int32> & UE::VariantManager::Get_CVar_VariantManager_CapturePropertyDialog()
```

Границы Ctags · строки 24–24

```
24 Возвращает CVar_VariantManager_CapturePropertyDialog
```

<a id="sym-201410"></a>

## UE::VariantManager::Get_CVar_VariantManager_FunctionArgumentsUI

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/ConsoleVariables.cpp, строка 26 · function

```
TAutoConsoleVariable<bool> & UE::VariantManager::Get_CVar_VariantManager_FunctionArgumentsUI()
```

Границы Ctags · строки 26–26

```
26 Возвращает CVar_VariantManager_FunctionArgumentsUI
```

<a id="sym-201411"></a>

## UE::VariantManager::Get_CVar_VariantManager_AssetPicker

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/ConsoleVariables.cpp, строка 28 · function

```
TAutoConsoleVariable<bool> & UE::VariantManager::Get_CVar_VariantManager_AssetPicker()
```

Границы Ctags · строки 28–28

```
28 Возвращает CVar_VariantManager_AssetPicker
```

<a id="sym-201412"></a>

## UE::VariantManager::Get_CVar_VariantManager_CapturePropertyDialog

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/ConsoleVariables.h, строка 10 · prototype

```
TAutoConsoleVariable<int32> & UE::VariantManager::Get_CVar_VariantManager_CapturePropertyDialog()
```

[Разбор связанной реализации](symbols-0202.md#sym-201409)

Комментарий исходника

```
Controls which Capture Property Dialog UI is used (0=default, 1=updated with last used, two columns)
```

<a id="sym-201413"></a>

## UE::VariantManager::Get_CVar_VariantManager_FunctionArgumentsUI

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/ConsoleVariables.h, строка 12 · prototype

```
TAutoConsoleVariable<bool> & UE::VariantManager::Get_CVar_VariantManager_FunctionArgumentsUI()
```

[Разбор связанной реализации](symbols-0202.md#sym-201410)

Комментарий исходника

```
Enables UI for editing function caller arguments
```

<a id="sym-201414"></a>

## UE::VariantManager::Get_CVar_VariantManager_AssetPicker

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/ConsoleVariables.h, строка 14 · prototype

```
TAutoConsoleVariable<bool> & UE::VariantManager::Get_CVar_VariantManager_AssetPicker()
```

[Разбор связанной реализации](symbols-0202.md#sym-201411)

Комментарий исходника

```
Improves the layout and adds asset picker to switch between Level Variant Sets.
```

<a id="sym-201415"></a>

## LoadWidthHeightFromIniFile

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.cpp, строка 28 · function

```
void LoadWidthHeightFromIniFile(float & OutWidth,float & OutHeight,FString WindowName)
```

AST · строки 28–46

```
30 Объявляет — FString WidthKey = *(WindowName + TEXT("Width"));
31 Объявляет — FString HeightKey = *(WindowName + TEXT("Height"));
34 Объявляет — FString WidthStr;
35 Если (GConfig->GetString(TEXT("VariantManager"), *WidthKey, WidthStr, GEditorPerProjectIni))
37   Записывает в OutWidth значение FCString::Atof(*WidthStr)
41 Объявляет — FString HeightStr;
42 Если (GConfig->GetString(TEXT("VariantManager"), *HeightKey, HeightStr, GEditorPerProjectIni))
44   Записывает в OutHeight значение FCString::Atof(*HeightStr)
```

<a id="sym-201416"></a>

## SaveWidthHeightToIniFile

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.cpp, строка 48 · function

```
void SaveWidthHeightToIniFile(float InWidth,float InHeight,FString WindowName)
```

AST · строки 48–52

```
50 Вызывает GConfig->SetString(TEXT("VariantManager"), *(WindowName + TEXT("Width")), *FString::SanitizeFloat(InWidth), GEditorPerProjectIni)
51 Вызывает GConfig->SetString(TEXT("VariantManager"), *(WindowName + TEXT("Height")), *FString::SanitizeFloat(InHeight), GEditorPerProjectIni)
```

<a id="sym-201417"></a>

## SanitizeWindowSize

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.cpp, строка 54 · function

```
void SanitizeWindowSize(float & InOutWidth,float & InOutHeight,const TSharedRef<SWindow> Window)
```

AST · строки 54–99

```
56 Объявляет — FIntPoint Res = GEngine->GetGameUserSettings()->GetDesktopResolution();
58 Объявляет — float ScaleFactor = 1.0f;
59 Объявляет — FVector2D BorderSize = FVector2D::ZeroVector;
63 Если (Window->IsActive())
65   Объявляет — FVector2D ClientSize = Window->GetClientSizeInScreen();
66   Объявляет — FVector2D WindowSize = Window->GetWindowSizeFromClientSize(ClientSize);
67   Записывает в BorderSize значение WindowSize - ClientSize
69   Записывает в ScaleFactor значение Window->GetDPIScaleFactor() * FSlateApplicationBase::Get().GetApplicationScale()
74 Иначе
76   Объявляет — TSharedPtr<SWindow> TopLevelWindow = FSlateApplicationBase::Get().GetActiveTopLevelWindow();
77   Если (TopLevelWindow.IsValid())
79     Объявляет — FVector2D ClientSize = TopLevelWindow->GetClientSizeInScreen();
80     Объявляет — FVector2D WindowSize = TopLevelWindow->GetWindowSizeFromClientSize(ClientSize);
81     Записывает в BorderSize значение WindowSize - ClientSize
83     Записывает в ScaleFactor значение TopLevelWindow->GetDPIScaleFactor() * FSlateApplicationBase::Get().GetApplicationScale()
88 Записывает в BorderSize.X значение FMath::Max(BorderSize.X, 10.0f)
89 Записывает в BorderSize.Y значение FMath::Max(BorderSize.Y, 34.0f)
91 Если (ScaleFactor <= 0.0f)
93   Записывает в ScaleFactor значение 1.0f
97 Записывает в InOutWidth значение FMath::Clamp(InOutWidth, 136.0f, ((float)Res.X - BorderSize.X) / ScaleFactor)
98 Записывает в InOutHeight значение FMath::Clamp(InOutHeight, 40.0f, ((float)Res.Y - BorderSize.Y) / ScaleFactor)
```

<a id="sym-201418"></a>

## SCaptureDialog::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.cpp, строка 101 · function

```
void SCaptureDialog::Construct(const FArguments & InArgs)
```

AST · строки 101–330

```
103 Записывает в bUserAccepted значение false
104 Объявляет — ECaptureDialogType DialogType = InArgs._DialogType;
105 Объявляет — const TArray<UObject*>* ObjectsToCapture = InArgs._ObjectsToCapture;
106 Если (ObjectsToCapture)
108   Вызывает FVariantManagerPropertyCapturer::CaptureProperties(*ObjectsToCapture, CapturedProperties)
110 Иначе
112   Записывает в DialogType значение ECaptureDialogType::Property
115 Объявляет — FString WindowName;
116 Объявляет — FString WindowTitle;
117 Объявляет — float InitialWidth;
118 Объявляет — float InitialHeight;
120 Выбор ветви — switch (DialogType)
122   Ветка ECaptureDialogType::Property
123     Записывает в InitialWidth значение PROPERTY_DEFAULT_WIDTH
124     Записывает в InitialHeight значение PROPERTY_DEFAULT_HEIGHT
125     Записывает в WindowName значение TEXT("PropertyDialog")
126     Записывает в WindowTitle значение TEXT("Capture new properties")
127     Выходит из ближайшего цикла или switch — break;
128   Ветка ECaptureDialogType::ActorAndProperty
129     Записывает в InitialWidth значение ACTOR_PROPERTY_DEFAULT_WIDTH
130     Записывает в InitialHeight значение ACTOR_PROPERTY_DEFAULT_HEIGHT
131     Записывает в WindowName значение TEXT("ActorPropertyDialog")
132     Записывает в WindowTitle значение TEXT("Capture new actors and properties")
133     Выходит из ближайшего цикла или switch — break;
134   Ветка default
135     Вызывает UE_LOGF(LogVariantManager, Error, "Invalid SCaptureDialog type!")
136     Завершает вызов без значения
139 Объявляет — TSharedRef<SVerticalBox> MainVerticalBox = SNew(SVerticalBox);
141 Записывает в DialogVersion значение UE::VariantManager::Get_CVar_VariantManager_CapturePropertyDialog().GetValueOnAnyThread()
143 Если (DialogVersion == 1)
145   Записывает в Splitter значение SNew(SSplitter) .Orientation(Orient_Vertical)
148   Если (DialogType == ECaptureDialogType::ActorAndProperty)
150     Записывает в ActorWidget значение SNew(SCapturedActorsWidgetTwo).Actors(ObjectsToCapture)
151     Операция — Splitter->AddSlot() .SizeRule(SSplitter::FractionOfParent) .Value(0.2) [ SNew(SBox) .Padding(0.0f, 0.0f, 0.0f, 10.0f) [ ActorWidget.ToSharedRef() ] ]
163   Записывает в PropertiesWidget значение SNew(SCapturedPropertiesWidgetTwo).PropertyPaths(&CapturedProperties)
164   Записывает в SearchBox значение SNew(SSearchBox) .HintText(LOCTEXT("SCapturedPropertiesWidget", "Filter")) .OnTextChanged(PropertiesWidget.ToSharedRef(), &SCapturedPropertiesWidgetBase::FilterPropertyPaths)
168   Операция — Splitter->AddSlot() .SizeRule(SSplitter::FractionOfParent) .Value(0.7) [ SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(20.0f) .AutoHeight() .VAlign(VAlign_Fill) .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SearchBox.ToSharedRef() ] + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 10.0f) .AutoHeight() .FillHeight(1.0f) .VAlign(VAlign_Top) [ PropertiesWidget.ToSharedRef() ] ]
193   Операция — MainVerticalBox->AddSlot() .Padding(0.0f, 0.0f, 0.0f, 10.0f) .FillHeight(1.0f) [ Splitter.ToSharedRef() ]
200 Иначе
202   Если (DialogType == ECaptureDialogType::ActorAndProperty)
204     Записывает в ActorWidget значение SNew(SCapturedActorsWidget).Actors(ObjectsToCapture)
205     Операция — MainVerticalBox->AddSlot() .Padding(0.0f, 0.0f, 0.0f, 10.0f) .AutoHeight() [ ActorWidget.ToSharedRef() ]
213   Записывает в PropertiesWidget значение SNew(SCapturedPropertiesWidget).PropertyPaths(&CapturedProperties)
215   Записывает в SearchBox значение SNew(SSearchBox) .HintText(LOCTEXT("SCapturedPropertiesWidget", "Filter")) .OnTextChanged(PropertiesWidget.ToSharedRef(), &SCapturedPropertiesWidgetBase::FilterPropertyPaths)
222   Операция — MainVerticalBox->AddSlot() .MaxHeight(20.0f) .AutoHeight() .VAlign(VAlign_Fill) .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SearchBox.ToSharedRef() ]
231   Операция — MainVerticalBox->AddSlot() .Padding(0.0f, 0.0f, 0.0f, 10.0f) .AutoHeight() .FillHeight(1.0f) .VAlign(VAlign_Top) [ PropertiesWidget.ToSharedRef() ]
241 Операция — MainVerticalBox->AddSlot() .MaxHeight(30.0f) .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f) [ SNew(STextBlock) .Text_Lambda([this]() { if (ActorWidget && PropertiesWidget) { return FText::FormatOrdered(LOCTEXT("ActorsPropertiesFmt", "{0} Actors selected and {1} Properties selected"), ActorWidget->GetCurrentCheckedActors().Num(), PropertiesWidget->GetCurrentCheckedProperties().Num()); } else if (PropertiesWidget) { return FText::FormatOrdered(LOCTEXT("PropertiesFmt", "{0} Properties selected"), PropertiesWidget->GetCurrentCheckedProperties().Num()); } return FText::GetEmpty(); }) .Visibility(UE::VariantManager::Get_CVar_VariantManager_CapturePropertyDialog().GetValueOnAnyThread() == 0 ? EVisibility::Hidden : EVisibility::Visible) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) +SUniformGridPanel::Slot(0,0) [ SNew(SPrimaryButton) .Text(NSLOCTEXT("SCapturedPropertiesWidget", "ClassPickerSelectButton", "Select")) .OnClicked(this, &SCaptureDialog::OnDialogConfirmed) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .Text(NSLOCTEXT("SCapturedPropertiesWidget", "ClassPickerCancelButton", "Cancel")) .TextStyle(FAppStyle::Get(), "DialogButtonText") .OnClicked(this, &SCaptureDialog::OnDialogCanceled) ] ] ]
295 Вызывает SetOnWindowClosed(FOnWindowClosed::CreateLambda([=](const TSharedRef<SWindow>& WindowArg) { FVector2D ClientSize = WindowArg->GetClientSizeInScreen(); // Remove the effects of DPI scaling before saving float ScaleFactor = WindowArg->GetDPIScaleFactor() * FSlateApplicationBase::Get().GetApplicationScale(); if (ScaleFactor <= 0.0f) { ScaleFactor = 1.0f; } float Width = ClientSize.X / ScaleFactor; float Height = ClientSize.Y / ScaleFactor; SanitizeWindowSize(Width, Height, WindowArg); SaveWidthHeightToIniFile(Width, Height, WindowName); }))
312 Вызывает LoadWidthHeightFromIniFile(InitialWidth, InitialHeight, WindowName)
313 Вызывает SanitizeWindowSize(InitialWidth, InitialHeight, SharedThis(this))
315 Вызывает SWindow::Construct(SWindow::FArguments() .Title(FText::FromString(WindowTitle)) .AutoCenter(EAutoCenter::PreferredWorkArea) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(InitialWidth, InitialHeight)) .IsTopmostWindow(true) [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) .Padding(FMargin(10.0f, 10.0f, 10.0f, 10.0f)) [ MainVerticalBox ] ])
```

<a id="sym-201419"></a>

## SCaptureDialog::Construct::__anonda2830a80102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.cpp, строка 255 · function

```
SCaptureDialog::Construct::__anonda2830a80102()
```

Лямбда AST · строки 255–269

```
254 Захват лямбды — [this]
256 Если (ActorWidget && PropertiesWidget)
258   Возвращает FText::FormatOrdered(LOCTEXT("ActorsPropertiesFmt", "{0} Actors selected and {1} Properties selected"), ActorWidget->GetCurrentCheckedActors().Num(), PropertiesWidget->GetCurrentCheckedProperties().Num())
262 Иначе
262   Если (PropertiesWidget)
264     Возвращает FText::FormatOrdered(LOCTEXT("PropertiesFmt", "{0} Properties selected"), PropertiesWidget->GetCurrentCheckedProperties().Num())
268 Возвращает FText::GetEmpty()
```

<a id="sym-201420"></a>

## SCaptureDialog::Construct::__anonda2830a80202

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.cpp, строка 296 · function

```
SCaptureDialog::Construct::__anonda2830a80202(const TSharedRef<SWindow>& WindowArg)
```

Лямбда AST · строки 296–310

```
295 Захват лямбды — [=]
297 Объявляет — FVector2D ClientSize = WindowArg->GetClientSizeInScreen();
300 Объявляет — float ScaleFactor = WindowArg->GetDPIScaleFactor() * FSlateApplicationBase::Get().GetApplicationScale();
301 Если (ScaleFactor <= 0.0f)
303   Записывает в ScaleFactor значение 1.0f
305 Объявляет — float Width = ClientSize.X / ScaleFactor;
306 Объявляет — float Height = ClientSize.Y / ScaleFactor;
308 Вызывает SanitizeWindowSize(Width, Height, WindowArg)
309 Вызывает SaveWidthHeightToIniFile(Width, Height, WindowName)
```

<a id="sym-201421"></a>

## SCaptureDialog::GetCurrentCheckedActors

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.cpp, строка 332 · function

```
TArray<UObject * > SCaptureDialog::GetCurrentCheckedActors()
```

AST · строки 332–340

```
334 Если (ActorWidget.IsValid())
336   Возвращает ActorWidget->GetCurrentCheckedActors()
339 Возвращает TArray<UObject*>()
```

<a id="sym-201422"></a>

## SCaptureDialog::GetCurrentCheckedProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.cpp, строка 342 · function

```
TArray<TSharedPtr<FCapturableProperty>> SCaptureDialog::GetCurrentCheckedProperties()
```

AST · строки 342–350

```
344 Если (PropertiesWidget.IsValid())
346   Возвращает PropertiesWidget->GetCurrentCheckedProperties()
349 Возвращает TArray<TSharedPtr<FCapturableProperty>>()
```

<a id="sym-201423"></a>

## SCaptureDialog::OpenCaptureDialogAsModalWindow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.cpp, строка 352 · function

```
TSharedPtr<SCaptureDialog> SCaptureDialog::OpenCaptureDialogAsModalWindow(ECaptureDialogType DialogType,const TArray<UObject * > & ObjectsToCapture)
```

AST · строки 352–361

```
354 Объявляет — TSharedPtr<SCaptureDialog> CaptureWindow = SNew(SCaptureDialog) .DialogType(DialogType) .ObjectsToCapture(&ObjectsToCapture);
358 Вызывает GEditor->EditorAddModalWindow(CaptureWindow.ToSharedRef())
360 Возвращает CaptureWindow
```

<a id="sym-201424"></a>

## SCaptureDialog::OnDialogConfirmed

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.cpp, строка 363 · function

```
FReply SCaptureDialog::OnDialogConfirmed()
```

AST · строки 363–376

```
365 Записывает в bUserAccepted значение true
367 Если (DialogVersion == 1 && PropertiesWidget.IsValid())
370   Вызывает StaticCastSharedPtr<SCapturedPropertiesWidgetTwo>(PropertiesWidget)->SaveFavorites()
373 Вызывает RequestDestroyWindow()
375 Возвращает FReply::Handled()
```

<a id="sym-201425"></a>

## SCaptureDialog::OnDialogCanceled

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.cpp, строка 378 · function

```
FReply SCaptureDialog::OnDialogCanceled()
```

AST · строки 378–384

```
380 Записывает в bUserAccepted значение false
381 Вызывает RequestDestroyWindow()
383 Возвращает FReply::Handled()
```

<a id="sym-201426"></a>

## SCaptureDialog::OnKeyDown

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.cpp, строка 386 · function

```
FReply SCaptureDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 386–398

```
388 Если (InKeyEvent.GetKey() == EKeys::Escape)
390   Возвращает OnDialogCanceled()
392 Иначе
392   Если (InKeyEvent.GetKey() == EKeys::Enter)
394     Возвращает OnDialogConfirmed()
397 Возвращает FReply::Unhandled()
```

<a id="sym-201427"></a>

## SCaptureDialog::SLATE_BEGIN_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.h, строка 23 · function

```
SCaptureDialog::SLATE_BEGIN_ARGS(SCaptureDialog)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-201428"></a>

## SCaptureDialog::SLATE_ARGUMENT

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.h, строка 24 · prototype

```
SCaptureDialog::SLATE_ARGUMENT(ECaptureDialogType,DialogType)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-201429"></a>

## SCaptureDialog::GetCurrentCheckedActors

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.h, строка 30 · prototype

```
TArray<UObject * > SCaptureDialog::GetCurrentCheckedActors()
```

[Разбор связанной реализации](symbols-0202.md#sym-201421)

<a id="sym-201430"></a>

## SCaptureDialog::GetCurrentCheckedProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.h, строка 31 · prototype

```
TArray<TSharedPtr<FCapturableProperty>> SCaptureDialog::GetCurrentCheckedProperties()
```

[Разбор связанной реализации](symbols-0202.md#sym-201422)

<a id="sym-201431"></a>

## SCaptureDialog::GetUserAccepted

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.h, строка 32 · function

```
bool SCaptureDialog::GetUserAccepted()
```

AST · строки 32–32

```
32 Возвращает bUserAccepted
```

<a id="sym-201432"></a>

## SCaptureDialog::OpenCaptureDialogAsModalWindow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.h, строка 34 · prototype

```
TSharedPtr<SCaptureDialog> SCaptureDialog::OpenCaptureDialogAsModalWindow(ECaptureDialogType DialogType,const TArray<UObject * > & ObjectsToCapture)
```

[Разбор связанной реализации](symbols-0202.md#sym-201423)

<a id="sym-201433"></a>

## SCaptureDialog::OnDialogConfirmed

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.h, строка 38 · prototype

```
FReply SCaptureDialog::OnDialogConfirmed()
```

[Разбор связанной реализации](symbols-0202.md#sym-201424)

<a id="sym-201434"></a>

## SCaptureDialog::OnDialogCanceled

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.h, строка 39 · prototype

```
FReply SCaptureDialog::OnDialogCanceled()
```

[Разбор связанной реализации](symbols-0202.md#sym-201425)

<a id="sym-201435"></a>

## SCaptureDialog::OnKeyDown

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCaptureDialog.h, строка 42 · prototype

```
FReply SCaptureDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0202.md#sym-201426)

Комментарий исходника

```
Overloaded from SWidget
```

<a id="sym-201436"></a>

## SCapturedActorsWidget::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidget.cpp, строка 14 · function

```
void SCapturedActorsWidget::Construct(const FArguments & InArgs)
```

AST · строки 14–44

```
16 Если (InArgs._Actors)
18   Перебор — for (UObject* Actor : *InArgs._Actors)
20     Если (Actor)
22       Вызывает ActorChecked.Add(Actor, true)
23       Вызывает AllActors.Add(Actor)
28 Операция — ChildSlot [ SNew(SExpandableArea) .InitiallyCollapsed(false) .Padding(0.0f) .MaxHeight(150.0f) .AreaTitle(NSLOCTEXT("SCapturedActorsWidget", "SelectedActorsText", "Captured Actors")) .BodyContent() [ SNew(SListView<UObject*>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&AllActors) .OnGenerateRow(this, &SCapturedActorsWidget::MakeRow) .Visibility(EVisibility::Visible) ] ]
```

<a id="sym-201437"></a>

## SCapturedActorsWidget::MakeRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidget.cpp, строка 46 · function

```
TSharedRef<ITableRow> SCapturedActorsWidget::MakeRow(UObject * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 46–82

```
48 Вызывает ensure(ActorChecked.Contains(Item))
50 Объявляет — AActor* ItemAsActor = Cast<AActor>(Item);
51 Если (ensure(ItemAsActor))
53   Возвращает SNew(STableRow<UObject*>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(8.0f, 2.0f, 10.0f, 4.0f) .MaxWidth(15.0f) .AutoWidth() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("SCapturedActorCheckboxTooltip", "Capture this actor to the variant")) .IsChecked(ActorChecked[Item] ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda([this, Item](ECheckBoxState NewAutoCloseState) { ActorChecked[Item] = (NewAutoCloseState == ECheckBoxState::Checked); }) ] + SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 2.0f, 4.0f) .FillWidth(1.0) .VAlign(VAlign_Bottom) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromString(ItemAsActor->GetActorLabel())) ] ]
81 Возвращает SNew(STableRow<UObject*>, OwnerTable)
```

<a id="sym-201438"></a>

## SCapturedActorsWidget::MakeRow::__anon59d060cc0102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidget.cpp, строка 65 · function

```
SCapturedActorsWidget::MakeRow::__anon59d060cc0102(ECheckBoxState NewAutoCloseState)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [this, Item]
66 Записывает в ActorChecked[Item] значение (NewAutoCloseState == ECheckBoxState::Checked)
```

<a id="sym-201439"></a>

## SCapturedActorsWidget::GetCurrentCheckedActors

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidget.cpp, строка 84 · function

```
TArray<UObject * > SCapturedActorsWidget::GetCurrentCheckedActors()
```

AST · строки 84–96

```
86 Объявляет — TArray<UObject*> CheckedActors;
87 Перебор — for (auto Pair : ActorChecked)
89   Если (Pair.Value)
91     Вызывает CheckedActors.Add(Pair.Key)
95 Возвращает CheckedActors
```

<a id="sym-201440"></a>

## SCapturedActorsWidget::SLATE_BEGIN_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidget.h, строка 14 · function

```
SCapturedActorsWidget::SLATE_BEGIN_ARGS(SCapturedActorsWidget)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-201441"></a>

## SCapturedActorsWidget::SLATE_ARGUMENT

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidget.h, строка 15 · function

```
SCapturedActorsWidget::SLATE_ARGUMENT(const TArray<UObject * > *,Actors)
```

Границы Ctags · строки 15–20

```
19 Пустое тело функции.
```

<a id="sym-201442"></a>

## SCapturedActorsWidget::~SCapturedActorsWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidget.h, строка 22 · prototype

```
SCapturedActorsWidget::~SCapturedActorsWidget()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-201443"></a>

## SCapturedActorsWidget::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidget.h, строка 24 · prototype

```
void SCapturedActorsWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0202.md#sym-201436)

<a id="sym-201444"></a>

## SCapturedActorsWidget::GetCurrentCheckedActors

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidget.h, строка 25 · prototype

```
TArray<UObject * > SCapturedActorsWidget::GetCurrentCheckedActors()
```

[Разбор связанной реализации](symbols-0202.md#sym-201439)

<a id="sym-201445"></a>

## SCapturedActorsWidget::MakeRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidget.h, строка 29 · prototype

```
TSharedRef<ITableRow> SCapturedActorsWidget::MakeRow(UObject * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0202.md#sym-201437)

<a id="sym-201446"></a>

## SCapturedActorsWidgetTwo::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidgetTwo.cpp, строка 18 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCapturedActorsWidgetTwo::Construct(const FArguments & InArgs)
```

AST · строки 18–69

```
20 Если (InArgs._Actors)
22   Перебор — for (UObject* Actor : *InArgs._Actors)
24     Если (Actor)
26       Вызывает ActorChecked.Add(Actor, true)
27       Вызывает AllActors.Add(Actor)
32 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("SelectedActorsText", "Captured Actors")) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(ActorListView, SListView<UObject*>) .SelectionMode(ESelectionMode::Multi) .ListItemsSource(&AllActors) .OnGenerateRow(this, &SCapturedActorsWidgetTwo::MakeRow) .OnSelectionChanged(this, &SCapturedActorsWidgetTwo::OnSelectionChanged) .Visibility(EVisibility::Visible) ] ]
56 Объявляет — TArray<UObject*> ActorsToSelect;
57 Перебор — for (const TPair<UObject*, bool>& Pair : ActorChecked)
59   Если (Pair.Value)
61     Вызывает ActorsToSelect.Add(Pair.Key)
65 Если (ActorsToSelect.Num() > 0)
67   Вызывает ActorListView->SetItemSelection(ActorsToSelect, true, ESelectInfo::OnNavigation)
```

<a id="sym-201447"></a>

## SCapturedActorsWidgetTwo::MakeRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidgetTwo.cpp, строка 71 · function

```
TSharedRef<ITableRow> SCapturedActorsWidgetTwo::MakeRow(UObject * Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 71–103

```
73 Если (ensure(ActorChecked.Contains(Item)))
75   Объявляет — AActor* ItemAsActor = Cast<AActor>(Item);
76   Если (ensure(ItemAsActor))
78     Возвращает SNew(STableRow<UObject*>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(8.0f, 2.0f, 10.0f, 4.0f) .MaxWidth(15.0f) .AutoWidth() [ SNew(SImage) .Image(FClassIconFinder::FindIconForActor(ItemAsActor)) ] + SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 2.0f, 4.0f) .FillWidth(1.0) .VAlign(VAlign_Bottom) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromString(ItemAsActor->GetActorLabel())) ] ]
102 Возвращает SNew(STableRow<UObject*>, OwnerTable)
```

<a id="sym-201448"></a>

## SCapturedActorsWidgetTwo::OnSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidgetTwo.cpp, строка 105 · function

```
void SCapturedActorsWidgetTwo::OnSelectionChanged(UObject * Object,ESelectInfo::Type SelectType)
```

AST · строки 105–112

```
107 Перебор — for (UObject* Item : ActorListView->GetItems())
109   Объявляет — const bool bSelected = ActorListView->IsItemSelected(Item);
110   Вызывает ActorChecked.Emplace(Item, bSelected)
```

<a id="sym-201449"></a>

## SCapturedActorsWidgetTwo::SLATE_BEGIN_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidgetTwo.h, строка 16 · function

```
SCapturedActorsWidgetTwo::SLATE_BEGIN_ARGS(SCapturedActorsWidgetTwo)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-201450"></a>

## SCapturedActorsWidgetTwo::SLATE_ARGUMENT

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidgetTwo.h, строка 17 · prototype

```
SCapturedActorsWidgetTwo::SLATE_ARGUMENT(const TArray<UObject * > *,Actors)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-201451"></a>

## SCapturedActorsWidgetTwo::MakeRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidgetTwo.h, строка 24 · prototype

```
TSharedRef<ITableRow> SCapturedActorsWidgetTwo::MakeRow(UObject * Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201447)

<a id="sym-201452"></a>

## SCapturedActorsWidgetTwo::OnSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedActorsWidgetTwo.h, строка 25 · prototype

```
void SCapturedActorsWidgetTwo::OnSelectionChanged(UObject * Object,ESelectInfo::Type SelectType)
```

[Разбор связанной реализации](symbols-0202.md#sym-201448)

<a id="sym-201453"></a>

## SCapturedPropertiesWidget::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.cpp, строка 14 · function

```
void SCapturedPropertiesWidget::Construct(const FArguments & InArgs)
```

AST · строки 14–35

```
16 Записывает в CapturedProperties значение *InArgs._PropertyPaths
17 Записывает в FilteredCapturedProperties значение CapturedProperties
19 Операция — ChildSlot [ SNew(SExpandableArea) .InitiallyCollapsed(false) .Padding(0.0f) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .AreaTitle(NSLOCTEXT("SCapturedPropertiesWidget", "CapturedPropertiesText", "Captured Properties")) .BodyContent() [ SAssignNew(PropListView, SListView<TSharedPtr<FCapturableProperty>>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&FilteredCapturedProperties) .OnGenerateRow(this, &SCapturedPropertiesWidget::MakeCapturedPropertyWidget) .Visibility(EVisibility::Visible) ] ]
```

<a id="sym-201454"></a>

## SCapturedPropertiesWidget::MakeCapturedPropertyWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.cpp, строка 37 · function

```
TSharedRef<ITableRow> SCapturedPropertiesWidget::MakeCapturedPropertyWidget(TSharedPtr<FCapturableProperty> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 37–66

```
39 Возвращает SNew(STableRow<TSharedPtr<FPropertyPath>>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(8.0f, 2.0f, 10.0f, 4.0f) .MaxWidth(15.0f) .AutoWidth() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("SCapturedPropertyCheckboxTooltip", "Capture this property to the variant")) .IsChecked(Item->Checked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda([Item](ECheckBoxState NewAutoCloseState) { Item->Checked = (NewAutoCloseState == ECheckBoxState::Checked); }) ] + SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 2.0f, 4.0f) .FillWidth(1.0) .VAlign(VAlign_Bottom) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromString(Item->DisplayName)) ] ]
```

<a id="sym-201455"></a>

## SCapturedPropertiesWidget::MakeCapturedPropertyWidget::__anon75207d4d0102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.cpp, строка 52 · function

```
SCapturedPropertiesWidget::MakeCapturedPropertyWidget::__anon75207d4d0102(ECheckBoxState NewAutoCloseState)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [Item]
53 Записывает в Item->Checked значение (NewAutoCloseState == ECheckBoxState::Checked)
```

<a id="sym-201456"></a>

## SCapturedPropertiesWidget::GetCurrentCheckedProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.cpp, строка 68 · function

```
TArray<TSharedPtr<FCapturableProperty>> SCapturedPropertiesWidget::GetCurrentCheckedProperties()
```

AST · строки 68–77

```
70 Объявляет — TArray<TSharedPtr<FCapturableProperty>> Result = CapturedProperties;
71 Вызывает Result.RemoveAll([](const TSharedPtr<FCapturableProperty>& PropCapture) { return !PropCapture->Checked; })
76 Возвращает Result
```

<a id="sym-201457"></a>

## SCapturedPropertiesWidget::GetCurrentCheckedProperties::__anon75207d4d0202

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.cpp, строка 72 · function

```
SCapturedPropertiesWidget::GetCurrentCheckedProperties::__anon75207d4d0202(const TSharedPtr<FCapturableProperty>& PropCapture)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Возвращает !PropCapture->Checked
```

<a id="sym-201458"></a>

## SCapturedPropertiesWidget::FilterPropertyPaths

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.cpp, строка 79 · function

```
void SCapturedPropertiesWidget::FilterPropertyPaths(const FText & Filter)
```

AST · строки 79–111

```
81 Вызывает FilteredCapturedProperties.SetNumUninitialized(0, EAllowShrinking::No)
84 Объявляет — TArray<FString> FilterStrings;
86 Объявляет — FString FilterString = Filter.ToString();
87 Вызывает FilterString.TrimStartAndEndInline()
88 Вызывает FilterString.ParseIntoArray(FilterStrings, TEXT(" "), true /*bCullEmpty*/)
90 Перебор — for (TSharedPtr<FCapturableProperty>& PropCapture : CapturedProperties)
92   Объявляет — bool bPassedTextFilter = true;
95   Перебор — for (const FString& String : FilterStrings)
97     Если (!PropCapture->DisplayName.Contains(String))
99       Записывает в bPassedTextFilter значение false
100       Выходит из ближайшего цикла или switch — break;
104   Если (bPassedTextFilter)
106     Вызывает FilteredCapturedProperties.Add(PropCapture)
110 Вызывает PropListView->RebuildList()
```

<a id="sym-201459"></a>

## SCapturedPropertiesWidgetBase::GetCurrentCheckedProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.h, строка 16 · prototype

```
TArray<TSharedPtr<FCapturableProperty>> SCapturedPropertiesWidgetBase::GetCurrentCheckedProperties()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201460"></a>

## SCapturedPropertiesWidgetBase::FilterPropertyPaths

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.h, строка 17 · prototype

```
void SCapturedPropertiesWidgetBase::FilterPropertyPaths(const FText & Filter)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-201461"></a>

## SCapturedPropertiesWidget::SLATE_BEGIN_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.h, строка 23 · function

```
SCapturedPropertiesWidget::SLATE_BEGIN_ARGS(SCapturedPropertiesWidget)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-201462"></a>

## SCapturedPropertiesWidget::SLATE_ARGUMENT

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.h, строка 24 · function

```
SCapturedPropertiesWidget::SLATE_ARGUMENT(TArray<TSharedPtr<FCapturableProperty>> *,PropertyPaths)
```

Границы Ctags · строки 24–29

```
28 Пустое тело функции.
```

<a id="sym-201463"></a>

## SCapturedPropertiesWidget::~SCapturedPropertiesWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.h, строка 31 · prototype

```
SCapturedPropertiesWidget::~SCapturedPropertiesWidget()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-201464"></a>

## SCapturedPropertiesWidget::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.h, строка 33 · prototype

```
void SCapturedPropertiesWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0202.md#sym-201453)

<a id="sym-201465"></a>

## SCapturedPropertiesWidget::GetCurrentCheckedProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.h, строка 34 · prototype

```
TArray<TSharedPtr<FCapturableProperty>> SCapturedPropertiesWidget::GetCurrentCheckedProperties()
```

[Разбор связанной реализации](symbols-0202.md#sym-201456)

<a id="sym-201466"></a>

## SCapturedPropertiesWidget::FilterPropertyPaths

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.h, строка 35 · prototype

```
void SCapturedPropertiesWidget::FilterPropertyPaths(const FText & Filter)
```

[Разбор связанной реализации](symbols-0202.md#sym-201458)

<a id="sym-201467"></a>

## SCapturedPropertiesWidget::MakeCapturedPropertyWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidget.h, строка 39 · prototype

```
TSharedRef<ITableRow> SCapturedPropertiesWidget::MakeCapturedPropertyWidget(TSharedPtr<FCapturableProperty> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0202.md#sym-201454)

<a id="sym-201468"></a>

## LoadFavoritesFromIniFile

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 18 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void LoadFavoritesFromIniFile(TSet<FName> & OutFavoriteProperties)
```

AST · строки 18–26

```
20 Вызывает OutFavoriteProperties.Empty()
22 Объявляет — TArray<FString> Properties;
23 Вызывает GConfig->GetSingleLineArray(TEXT("VariantManager"), TEXT("FavoriteProperties"), Properties, GEditorPerProjectIni)
25 Вызывает Algo::Transform(Properties, OutFavoriteProperties, [](const FString& Value) { return FName(*Value); })
```

<a id="sym-201469"></a>

## LoadFavoritesFromIniFile::__anonc16d31e70102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 25 · function

```
LoadFavoritesFromIniFile::__anonc16d31e70102(const FString& Value)
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — []
25 Возвращает FName(*Value)
```

<a id="sym-201470"></a>

## SaveFavoritesToIniFile

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 28 · function

```
void SaveFavoritesToIniFile(const TSet<FName> & FavoriteProperties)
```

AST · строки 28–35

```
30 Объявляет — TArray<FString> Properties;
31 Вызывает Algo::Transform(FavoriteProperties, Properties, [](const FName& Name) { return Name.ToString(); })
33 Вызывает GConfig->SetSingleLineArray(TEXT("VariantManager"), TEXT("FavoriteProperties"), Properties, GEditorPerProjectIni)
34 Вызывает GConfig->Flush(false, GEditorPerProjectIni)
```

<a id="sym-201471"></a>

## SaveFavoritesToIniFile::__anonc16d31e70202

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 31 · function

```
SaveFavoritesToIniFile::__anonc16d31e70202(const FName& Name)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Возвращает Name.ToString()
```

<a id="sym-201472"></a>

## SCapturedPropertiesWidgetTwo::~SCapturedPropertiesWidgetTwo

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 41 · function

```
SCapturedPropertiesWidgetTwo::~SCapturedPropertiesWidgetTwo()
```

Передаёт управление SaveFavorites без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает SaveFavorites()
```

<a id="sym-201473"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 46 · prototype

```
DECLARE_DELEGATE_OneParam(FFavoriteChanged,bool)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (FFavoriteChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-201474"></a>

## SFavoriteWidget::SLATE_BEGIN_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 51 · function

```
SFavoriteWidget::SLATE_BEGIN_ARGS(SFavoriteWidget)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-201475"></a>

## SFavoriteWidget::SLATE_EVENT

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 52 · function

```
SFavoriteWidget::SLATE_EVENT(FFavoriteChanged,OnFavoriteChanged)
```

Границы Ctags · строки 52–71

```
58 Записывает в TargetProperty значение InTargetRow
59 Записывает в OnFavoriteChanged значение InArgs._OnFavoriteChanged
61 Вызывает SImage::Construct( SImage::FArguments() .ColorAndOpacity(this, &SFavoriteWidget::GetForegroundColor) .Image(this, &SFavoriteWidget::GetBrush) )
67 Записывает в FavoriteHoveredBrush значение FAppStyle::GetBrush("Icons.Star")
68 Записывает в FavoriteNotHoveredBrush значение FAppStyle::GetBrush("Icons.Star")
69 Записывает в NotFavoriteHoveredBrush значение FAppStyle::GetBrush("PropertyWindow.Favorites_Disabled")
70 Записывает в NotFavoriteNotHoveredBrush значение FAppStyle::GetBrush("PropertyWindow.Favorites_Disabled")
```

<a id="sym-201476"></a>

## SFavoriteWidget::HandleClick

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 74 · function

```
FReply SFavoriteWidget::HandleClick() const
```

AST · строки 74–84

```
76 Если (!IsEnabled())
78   Возвращает FReply::Unhandled()
81 Вызывает ToggleFavorite()
83 Возвращает FReply::Handled()
```

<a id="sym-201477"></a>

## SFavoriteWidget::OnMouseButtonDoubleClick

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 86 · function

```
FReply SFavoriteWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает HandleClick()
```

<a id="sym-201478"></a>

## SFavoriteWidget::OnMouseButtonDown

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 91 · function

```
FReply SFavoriteWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 91–99

```
93 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
95   Возвращает HandleClick()
98 Возвращает FReply::Unhandled()
```

<a id="sym-201479"></a>

## SFavoriteWidget::OnMouseButtonUp

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 101 · function

```
FReply SFavoriteWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 101–109

```
103 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
105   Возвращает FReply::Handled()
108 Возвращает FReply::Unhandled()
```

<a id="sym-201480"></a>

## SFavoriteWidget::GetBrush

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 111 · function

```
const FSlateBrush * SFavoriteWidget::GetBrush() const
```

AST · строки 111–126

```
113 Если (IsFavorite())
115   Возвращает IsHovered() ? FavoriteHoveredBrush : FavoriteNotHoveredBrush
117 Иначе
119   Если (IsEnabled())
121     Возвращает IsHovered() ? NotFavoriteHoveredBrush : NotFavoriteNotHoveredBrush
125 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-201481"></a>

## SFavoriteWidget::GetForegroundColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 128 · function

```
FSlateColor SFavoriteWidget::GetForegroundColor() const
```

AST · строки 128–141

```
130 Если (!IsFavorite() && !IsEnabled())
132   Возвращает FLinearColor::Transparent
135 Если (IsHovered())
137   Возвращает FAppStyle::Get().GetSlateColor("Colors.ForegroundHover")
140 Возвращает FSlateColor::UseForeground()
```

<a id="sym-201482"></a>

## SFavoriteWidget::IsFavorite

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 143 · function

```
bool SFavoriteWidget::IsFavorite() const
```

Выбирает возвращаемое выражение по условию TargetProperty. При истинном условии вычисляется TargetProperty->Favorite, при ложном — false.

AST · строки 143–146

```
145 Возвращает TargetProperty ? TargetProperty->Favorite : false
```

<a id="sym-201483"></a>

## SFavoriteWidget::ToggleFavorite

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 148 · function

```
void SFavoriteWidget::ToggleFavorite() const
```

AST · строки 148–154

```
150 Если (TargetProperty)
152   Вызывает OnFavoriteChanged.ExecuteIfBound(!TargetProperty->Favorite)
```

<a id="sym-201484"></a>

## SCapturedPropertiesWidgetTwo::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 167 · function

```
void SCapturedPropertiesWidgetTwo::Construct(const FArguments & InArgs)
```

AST · строки 167–270

```
169 Если (InArgs._PropertyPaths)
171   Записывает в CapturedProperties значение *InArgs._PropertyPaths
174 Записывает в FilteredCapturedProperties значение CapturedProperties
176 Вызывает LoadAndMarkFavorites()
178 Вызывает AddFilters()
180 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2.f) .AutoHeight() [ // Filter bar: SAssignNew(FilterBar, SBasicFilterBar<TSharedPtr<FCapturableProperty>>) .CustomFilters(Filters) .FilterPillStyle(EFilterPillStyle::Basic) .bPinAllFrontendFilters(true) .bSortFilters(false) .OnFilterChanged_Raw(this, &SCapturedPropertiesWidgetTwo::OnFilterChanged) ] + SVerticalBox::Slot() .Padding(2.0f) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("CapturedPropertiesText", "Captured Properties")) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(PropListView, SListView<TSharedPtr<FCapturableProperty>>) .SelectionMode(ESelectionMode::Multi) .ListItemsSource(&FilteredCapturedProperties) .OnGenerateRow(this, &SCapturedPropertiesWidgetTwo::MakeCapturedPropertyWidget) .Visibility(EVisibility::Visible) .OnSelectionChanged_Lambda([this](const TSharedPtr<FCapturableProperty>& Item, ESelectInfo::Type Type) { for (TSharedPtr<FCapturableProperty>& Prop : CapturedProperties) { Prop->Checked = PropListView->IsItemSelected(Prop); } }) .OnItemToString_Debug_Lambda([](const TSharedPtr<FCapturableProperty>& Item) { return Item->DisplayName; }) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column(ColumnPath) .DefaultLabel(LOCTEXT("PathColumnHeader", "Path")) .SortMode(this, &SCapturedPropertiesWidgetTwo::GetSortMode, ColumnPath) .SortPriority(this, &SCapturedPropertiesWidgetTwo::GetSortPriority, ColumnPath) .OnSort(this, &SCapturedPropertiesWidgetTwo::HandleSort) .FillWidth(0.7f) + SHeaderRow::Column(ColumnProperty) .DefaultLabel(LOCTEXT("PropertyColumnHeader", "Property")) .SortMode(this, &SCapturedPropertiesWidgetTwo::GetSortMode, ColumnProperty) .SortPriority(this, &SCapturedPropertiesWidgetTwo::GetSortPriority, ColumnProperty) .OnSort(this, &SCapturedPropertiesWidgetTwo::HandleSort) .FillWidth(0.3f) + SHeaderRow::Column(ColumnFavorite) .DefaultLabel(LOCTEXT("FavoriteColumnHeader", "Favorite")) .ToolTipText(LOCTEXT("FavoriteColumnHeader", "Favorite")) .SortMode(this, &SCapturedPropertiesWidgetTwo::GetSortMode, ColumnFavorite) .SortPriority(this, &SCapturedPropertiesWidgetTwo::GetSortPriority, ColumnFavorite) .OnSort(this, &SCapturedPropertiesWidgetTwo::HandleSort) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .VAlignCell(VAlign_Center) .HAlignCell(HAlign_Center) .FixedWidth(24.0f) .HeaderContentPadding(FMargin(4.0f, 0, 0, 0)) [ SNew(SImage) .Image(FVariantManagerStyle::Get().GetBrush("VariantManager.IconFavorite")) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D(16, 16)) ] ) ] ]
263 Записывает в SortColumn значение ColumnFavorite
264 Записывает в SortMode значение EColumnSortMode::Ascending
265 Записывает в SortPriority значение EColumnSortPriority::Primary
267 Вызывает SortItems()
269 Вызывает PropListView->GetHeaderRow()->RefreshColumns()
```

<a id="sym-201485"></a>

## SCapturedPropertiesWidgetTwo::Construct::__anonc16d31e70302

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 214 · function

```
SCapturedPropertiesWidgetTwo::Construct::__anonc16d31e70302(const TSharedPtr<FCapturableProperty>& Item, ESelectInfo::Type Type)
```

Лямбда AST · строки 214–219

```
213 Захват лямбды — [this]
215 Перебор — for (TSharedPtr<FCapturableProperty>& Prop : CapturedProperties)
217   Записывает в Prop->Checked значение PropListView->IsItemSelected(Prop)
```

<a id="sym-201486"></a>

## SCapturedPropertiesWidgetTwo::Construct::__anonc16d31e70402

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 221 · function

```
SCapturedPropertiesWidgetTwo::Construct::__anonc16d31e70402(const TSharedPtr<FCapturableProperty>& Item)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — []
222 Возвращает Item->DisplayName
```

<a id="sym-201487"></a>

## SCapturedPropertiesWidgetTwo::HandleSort

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 272 · function

```
void SCapturedPropertiesWidgetTwo::HandleSort(const EColumnSortPriority::Type NewSortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

AST · строки 272–290

```
277 Если (NewSortPriority == EColumnSortPriority::Primary)
279   Записывает в SortColumn значение ColumnId
280   Записывает в SortMode значение NewSortMode
281   Записывает в SortPriority значение NewSortPriority
284 Вызывает SortItems()
286 Если (PropListView)
288   Вызывает PropListView->RequestListRefresh()
```

<a id="sym-201488"></a>

## SCapturedPropertiesWidgetTwo::SortItems

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 292 · function

```
void SCapturedPropertiesWidgetTwo::SortItems()
```

AST · строки 292–327

```
294 Объявляет — auto SortFn = [this](const TSharedPtr<FCapturableProperty>& A, const TSharedPtr<FCapturableProperty>& B) { if (SortColumn == ColumnFavorite) { if (A->Favorite != B->Favorite) // strict-weak-ordering, A=B must return false { const bool bRet = A->Favorite < B->Favorite; return SortMode == EColumnSortMode::Ascending ? bRet : !bRet; } } else if (SortColumn == ColumnPath) { if (A->SubPath != B->SubPath) { const bool bRet = A->SubPath < B->SubPath; return SortMode == EColumnSortMode::Ascending ? bRet : !bRet; } } else if (SortColumn == ColumnProperty) { if (A->PropertyName != B->PropertyName) { const bool bRet = A->PropertyName < B->PropertyName; return SortMode == EColumnSortMode::Ascending ? bRet : !bRet; } } return false; };
326 Вызывает FilteredCapturedProperties.Sort(SortFn)
```

<a id="sym-201489"></a>

## SCapturedPropertiesWidgetTwo::SortItems::__anonc16d31e70502

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 295 · function

```
SCapturedPropertiesWidgetTwo::SortItems::__anonc16d31e70502(const TSharedPtr<FCapturableProperty>& A, const TSharedPtr<FCapturableProperty>& B)
```

Лямбда AST · строки 295–325

```
294 Захват лямбды — [this]
296 Если (SortColumn == ColumnFavorite)
298   Если (A->Favorite != B->Favorite)
300     Объявляет — const bool bRet = A->Favorite < B->Favorite;
302     Возвращает SortMode == EColumnSortMode::Ascending ? bRet : !bRet
305 Иначе
305   Если (SortColumn == ColumnPath)
307     Если (A->SubPath != B->SubPath)
309       Объявляет — const bool bRet = A->SubPath < B->SubPath;
311       Возвращает SortMode == EColumnSortMode::Ascending ? bRet : !bRet
314   Иначе
314     Если (SortColumn == ColumnProperty)
316       Если (A->PropertyName != B->PropertyName)
318         Объявляет — const bool bRet = A->PropertyName < B->PropertyName;
320         Возвращает SortMode == EColumnSortMode::Ascending ? bRet : !bRet
324 Возвращает false
```

<a id="sym-201490"></a>

## FFavoritePropertyItemFilter::FFavoritePropertyItemFilter

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 333 · function

```
FFavoritePropertyItemFilter::FFavoritePropertyItemFilter()
```

AST · строки 333–336

```
333 Инициализирует — : FFilterBase(MakeShared<FFilterCategory>(LOCTEXT("Title", "Title"), LOCTEXT("Tooltip", "Tooltip")))
335 Пустое тело функции.
```

<a id="sym-201491"></a>

## FFavoritePropertyItemFilter::ActiveStateChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 338 · function

```
void FFavoritePropertyItemFilter::ActiveStateChanged(bool bActive)
```

AST · строки 338–338

```
338 Вызывает OnChanged().Broadcast()
```

<a id="sym-201492"></a>

## FFavoritePropertyItemFilter::GetColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 339 · function

```
FLinearColor FFavoritePropertyItemFilter::GetColor() const
```

AST · строки 339–339

```
339 Возвращает FLinearColor::Red
```

<a id="sym-201493"></a>

## FFavoritePropertyItemFilter::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 340 · function

```
FText FFavoritePropertyItemFilter::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FavoritesFilterText", "Favorites". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–340

```
340 Возвращает LOCTEXT("FavoritesFilterText", "Favorites")
```

<a id="sym-201494"></a>

## FFavoritePropertyItemFilter::GetIconName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 342 · function

```
FName FFavoritePropertyItemFilter::GetIconName() const
```

AST · строки 342–342

```
342 Возвращает NAME_None
```

<a id="sym-201495"></a>

## FFavoritePropertyItemFilter::GetName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 343 · function

```
FString FFavoritePropertyItemFilter::GetName() const
```

AST · строки 343–343

```
343 Возвращает GetDisplayName().ToString()
```

<a id="sym-201496"></a>

## FFavoritePropertyItemFilter::GetToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 344 · function

```
FText FFavoritePropertyItemFilter::GetToolTipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает FText::GetEmpty()
```

<a id="sym-201497"></a>

## FFavoritePropertyItemFilter::IsInverseFilter

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 346 · function

```
bool FFavoritePropertyItemFilter::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 346–346

```
346 Возвращает false
```

<a id="sym-201498"></a>

## FFavoritePropertyItemFilter::LoadSettings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 347 · function

```
void FFavoritePropertyItemFilter::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 347–347

```
347 Пустое тело функции.
```

<a id="sym-201499"></a>

## FFavoritePropertyItemFilter::ModifyContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 348 · function

```
void FFavoritePropertyItemFilter::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 348–348

```
348 Пустое тело функции.
```

<a id="sym-201500"></a>

## FFavoritePropertyItemFilter::OnChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 349 · function

```
FChangedEvent & FFavoritePropertyItemFilter::OnChanged()
```

Границы Ctags · строки 349–349

```
349 Возвращает ChangedEvent
```

<a id="sym-201501"></a>

## FFavoritePropertyItemFilter::PassesFilter

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 350 · function

```
bool FFavoritePropertyItemFilter::PassesFilter(TSharedPtr<FCapturableProperty> InItem) const
```

AST · строки 350–353

```
352 Возвращает InItem && InItem->Favorite
```

<a id="sym-201502"></a>

## FFavoritePropertyItemFilter::SaveSettings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 354 · function

```
void FFavoritePropertyItemFilter::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 354–354

```
354 Пустое тело функции.
```

<a id="sym-201503"></a>

## FActorPropertyItemFilter::FActorPropertyItemFilter

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 361 · function

```
FActorPropertyItemFilter::FActorPropertyItemFilter()
```

AST · строки 361–364

```
361 Инициализирует — : FFilterBase(MakeShared<FFilterCategory>(LOCTEXT("Title", "Title"), LOCTEXT("Tooltip", "Tooltip")))
363 Пустое тело функции.
```

<a id="sym-201504"></a>

## FActorPropertyItemFilter::ActiveStateChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 366 · function

```
void FActorPropertyItemFilter::ActiveStateChanged(bool bActive)
```

AST · строки 366–366

```
366 Вызывает OnChanged().Broadcast()
```

<a id="sym-201505"></a>

## FActorPropertyItemFilter::GetColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 367 · function

```
FLinearColor FActorPropertyItemFilter::GetColor() const
```

AST · строки 367–367

```
367 Возвращает FLinearColor::Red
```

<a id="sym-201506"></a>

## FActorPropertyItemFilter::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 368 · function

```
FText FActorPropertyItemFilter::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ActorFilterText", "Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–368

```
368 Возвращает LOCTEXT("ActorFilterText", "Actor")
```

<a id="sym-201507"></a>

## FActorPropertyItemFilter::GetIconName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 370 · function

```
FName FActorPropertyItemFilter::GetIconName() const
```

AST · строки 370–370

```
370 Возвращает NAME_None
```

<a id="sym-201508"></a>

## FActorPropertyItemFilter::GetName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 371 · function

```
FString FActorPropertyItemFilter::GetName() const
```

AST · строки 371–371

```
371 Возвращает GetDisplayName().ToString()
```

<a id="sym-201509"></a>

## FActorPropertyItemFilter::GetToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 372 · function

```
FText FActorPropertyItemFilter::GetToolTipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает FText::GetEmpty()
```

<a id="sym-201510"></a>

## FActorPropertyItemFilter::IsInverseFilter

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 374 · function

```
bool FActorPropertyItemFilter::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 374–374

```
374 Возвращает false
```

<a id="sym-201511"></a>

## FActorPropertyItemFilter::LoadSettings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 375 · function

```
void FActorPropertyItemFilter::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-201512"></a>

## FActorPropertyItemFilter::ModifyContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 376 · function

```
void FActorPropertyItemFilter::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 376–376

```
376 Пустое тело функции.
```

<a id="sym-201513"></a>

## FActorPropertyItemFilter::OnChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 377 · function

```
FChangedEvent & FActorPropertyItemFilter::OnChanged()
```

Границы Ctags · строки 377–377

```
377 Возвращает ChangedEvent
```

<a id="sym-201514"></a>

## FActorPropertyItemFilter::PassesFilter

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 378 · function

```
bool FActorPropertyItemFilter::PassesFilter(TSharedPtr<FCapturableProperty> InItem) const
```

AST · строки 378–381

```
380 Возвращает InItem && InItem->bIsActor
```

<a id="sym-201515"></a>

## FActorPropertyItemFilter::SaveSettings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 382 · function

```
void FActorPropertyItemFilter::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 382–382

```
382 Пустое тело функции.
```

<a id="sym-201516"></a>

## FComponentPropertyItemFilter::FComponentPropertyItemFilter

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 389 · function

```
FComponentPropertyItemFilter::FComponentPropertyItemFilter()
```

AST · строки 389–392

```
389 Инициализирует — : FFilterBase(MakeShared<FFilterCategory>(LOCTEXT("Title", "Title"), LOCTEXT("Tooltip", "Tooltip")))
391 Пустое тело функции.
```

<a id="sym-201517"></a>

## FComponentPropertyItemFilter::ActiveStateChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 394 · function

```
void FComponentPropertyItemFilter::ActiveStateChanged(bool bActive)
```

AST · строки 394–394

```
394 Вызывает OnChanged().Broadcast()
```

<a id="sym-201518"></a>

## FComponentPropertyItemFilter::GetColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 395 · function

```
FLinearColor FComponentPropertyItemFilter::GetColor() const
```

AST · строки 395–395

```
395 Возвращает FLinearColor::Red
```

<a id="sym-201519"></a>

## FComponentPropertyItemFilter::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 396 · function

```
FText FComponentPropertyItemFilter::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ComponentFilterText", "Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–396

```
396 Возвращает LOCTEXT("ComponentFilterText", "Component")
```

<a id="sym-201520"></a>

## FComponentPropertyItemFilter::GetIconName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 398 · function

```
FName FComponentPropertyItemFilter::GetIconName() const
```

AST · строки 398–398

```
398 Возвращает NAME_None
```

<a id="sym-201521"></a>

## FComponentPropertyItemFilter::GetName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 399 · function

```
FString FComponentPropertyItemFilter::GetName() const
```

AST · строки 399–399

```
399 Возвращает GetDisplayName().ToString()
```

<a id="sym-201522"></a>

## FComponentPropertyItemFilter::GetToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 400 · function

```
FText FComponentPropertyItemFilter::GetToolTipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–400

```
400 Возвращает FText::GetEmpty()
```

<a id="sym-201523"></a>

## FComponentPropertyItemFilter::IsInverseFilter

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 402 · function

```
bool FComponentPropertyItemFilter::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 402–402

```
402 Возвращает false
```

<a id="sym-201524"></a>

## FComponentPropertyItemFilter::LoadSettings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 403 · function

```
void FComponentPropertyItemFilter::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 403–403

```
403 Пустое тело функции.
```

<a id="sym-201525"></a>

## FComponentPropertyItemFilter::ModifyContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 404 · function

```
void FComponentPropertyItemFilter::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 404–404

```
404 Пустое тело функции.
```

<a id="sym-201526"></a>

## FComponentPropertyItemFilter::OnChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 405 · function

```
FChangedEvent & FComponentPropertyItemFilter::OnChanged()
```

Границы Ctags · строки 405–405

```
405 Возвращает ChangedEvent
```

<a id="sym-201527"></a>

## FComponentPropertyItemFilter::PassesFilter

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 406 · function

```
bool FComponentPropertyItemFilter::PassesFilter(TSharedPtr<FCapturableProperty> InItem) const
```

AST · строки 406–409

```
408 Возвращает InItem && !InItem->bIsActor
```

<a id="sym-201528"></a>

## FComponentPropertyItemFilter::SaveSettings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 410 · function

```
void FComponentPropertyItemFilter::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 410–410

```
410 Пустое тело функции.
```

<a id="sym-201529"></a>

## SCapturedPropertiesWidgetTwo::AddFilters

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 413 · function

```
void SCapturedPropertiesWidgetTwo::AddFilters()
```

AST · строки 413–418

```
415 Вызывает Filters.Add(MakeShared<FFavoritePropertyItemFilter>())
416 Вызывает Filters.Add(MakeShared<FActorPropertyItemFilter>())
417 Вызывает Filters.Add(MakeShared<FComponentPropertyItemFilter>())
```

<a id="sym-201530"></a>

## SCapturedPropertiesWidgetTwo::LoadAndMarkFavorites

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 420 · function

```
void SCapturedPropertiesWidgetTwo::LoadAndMarkFavorites()
```

AST · строки 420–433

```
422 Вызывает LoadFavoritesFromIniFile(FavoriteProperties)
424 Перебор — for (TSharedPtr<FCapturableProperty>& CapturedProperty : CapturedProperties)
426   Объявляет — TWeakFieldPtr<FProperty> Property = CapturedProperty->Prop.GetLeafMostProperty().Property;
428   Если (Property.IsValid())
430     Записывает в CapturedProperty->Favorite значение FavoriteProperties.Contains(Property->NamePrivate)
```

<a id="sym-201531"></a>

## SCapturedPropertiesWidgetTwo::SetFavorite

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 435 · function

```
void SCapturedPropertiesWidgetTwo::SetFavorite(const TSharedPtr<FCapturableProperty> & InProperty,bool bFavorite)
```

AST · строки 435–459

```
437 Если (InProperty && InProperty->Prop.GetLeafMostProperty().Property.IsValid())
439   Объявляет — const FName PropName = InProperty->Prop.GetLeafMostProperty().Property->NamePrivate;
441   Если (bFavorite)
443     Вызывает FavoriteProperties.Add(PropName)
445   Иначе
447     Вызывает FavoriteProperties.Remove(PropName)
450   Перебор — for (TSharedPtr<FCapturableProperty>& CapturedProperty : CapturedProperties)
452     Объявляет — TWeakFieldPtr<FProperty> Property = CapturedProperty->Prop.GetLeafMostProperty().Property;
453     Если (Property.IsValid())
455       Записывает в CapturedProperty->Favorite значение FavoriteProperties.Contains(Property->NamePrivate)
```

<a id="sym-201532"></a>

## SCapturedPropertiesWidgetTwo::SaveFavorites

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 461 · function

```
void SCapturedPropertiesWidgetTwo::SaveFavorites() const
```

Передаёт управление SaveFavoritesToIniFile с аргументами FavoriteProperties. Сам вызов записан как отдельная инструкция.

AST · строки 461–464

```
463 Вызывает SaveFavoritesToIniFile(FavoriteProperties)
```

<a id="sym-201533"></a>

## SCapturedPropertiesMultiColumnTableRow::SLATE_BEGIN_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 468 · function

```
SCapturedPropertiesMultiColumnTableRow::SLATE_BEGIN_ARGS(SCapturedPropertiesMultiColumnTableRow)
```

AST · строки 468–468

```
468 Пустое тело функции.
```

<a id="sym-201534"></a>

## SCapturedPropertiesMultiColumnTableRow::SLATE_ATTRIBUTE

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 469 · prototype

```
SCapturedPropertiesMultiColumnTableRow::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-201535"></a>

## SCapturedPropertiesMultiColumnTableRow::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 476 · function

```
void SCapturedPropertiesMultiColumnTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,SCapturedPropertiesWidgetTwo * InParent)
```

AST · строки 476–489

```
478 Вызывает check(InArgs._ViewModel)
480 Записывает в HighlightText значение InArgs._HighlightText
481 Записывает в ViewModel значение InArgs._ViewModel
483 Записывает в Parent значение InParent
485 Вызывает SMultiColumnTableRow::Construct( FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow")), InOwnerTableView)
```

<a id="sym-201536"></a>

## SCapturedPropertiesMultiColumnTableRow::GenerateWidgetForColumn

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 491 · function

```
TSharedRef<SWidget> SCapturedPropertiesMultiColumnTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 491–560

```
493 Если (InColumnName == ColumnFavorite)
495   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 4.0f)) [ SNew(SFavoriteWidget, ViewModel) .IsEnabled_Lambda([this]() { if (IsSelected()) { return true; } if (IsHovered() || IsDirectlyHovered()) { return true; } return false; }) .OnFavoriteChanged_Lambda([this](bool bFavorite) { if (Parent) { Parent->SetFavorite(ViewModel, bFavorite); } }) ]
522 Иначе
522   Если (InColumnName == ColumnPath)
524     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 4.0f)) [ SNew(SHorizontalBox) .Visibility(EVisibility::HitTestInvisible) + SHorizontalBox::Slot() .Padding(8.0f, 2.0f, 10.0f, 4.0f) .MaxWidth(15.0f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(ViewModel->bIsActor ? "ClassIcon.Actor" : "ClassIcon.ActorComponent")) ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString(ViewModel->SubPath)) .HighlightText(HighlightText) ] ]
547   Иначе
547     Если (InColumnName == ColumnProperty)
549       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 4.0f)) .Visibility(EVisibility::HitTestInvisible) [ SNew(STextBlock) .Text(FText::FromString(ViewModel->PropertyName)) .HighlightText(HighlightText) ]
559 Возвращает SNullWidget::NullWidget
```

<a id="sym-201537"></a>

## SCapturedPropertiesMultiColumnTableRow::GenerateWidgetForColumn::__anonc16d31e70602

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 500 · function

```
SCapturedPropertiesMultiColumnTableRow::GenerateWidgetForColumn::__anonc16d31e70602()
```

Лямбда AST · строки 500–512

```
499 Захват лямбды — [this]
501 Если (IsSelected())
503   Возвращает true
506 Если (IsHovered() || IsDirectlyHovered())
508   Возвращает true
511 Возвращает false
```

<a id="sym-201538"></a>

## SCapturedPropertiesMultiColumnTableRow::GenerateWidgetForColumn::__anonc16d31e70702

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 514 · function

```
SCapturedPropertiesMultiColumnTableRow::GenerateWidgetForColumn::__anonc16d31e70702(bool bFavorite)
```

Лямбда AST · строки 514–519

```
513 Захват лямбды — [this]
515 Если (Parent)
517   Вызывает Parent->SetFavorite(ViewModel, bFavorite)
```

<a id="sym-201539"></a>

## SCapturedPropertiesWidgetTwo::MakeCapturedPropertyWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 567 · function

```
TSharedRef<ITableRow> SCapturedPropertiesWidgetTwo::MakeCapturedPropertyWidget(TSharedPtr<FCapturableProperty> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 567–574

```
571 Возвращает SNew(SCapturedPropertiesMultiColumnTableRow, OwnerTable, this) .ViewModel(Item) .HighlightText(HighlightText)
```

<a id="sym-201540"></a>

## SCapturedPropertiesWidgetTwo::GetCurrentCheckedProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 576 · function

```
TArray<TSharedPtr<FCapturableProperty>> SCapturedPropertiesWidgetTwo::GetCurrentCheckedProperties()
```

AST · строки 576–585

```
578 Объявляет — TArray<TSharedPtr<FCapturableProperty>> Result = CapturedProperties;
579 Вызывает Result.RemoveAll([](const TSharedPtr<FCapturableProperty>& PropCapture) { return !PropCapture->Checked; })
584 Возвращает Result
```

<a id="sym-201541"></a>

## SCapturedPropertiesWidgetTwo::GetCurrentCheckedProperties::__anonc16d31e70802

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 580 · function

```
SCapturedPropertiesWidgetTwo::GetCurrentCheckedProperties::__anonc16d31e70802(const TSharedPtr<FCapturableProperty>& PropCapture)
```

Лямбда AST · строки 580–582

```
579 Захват лямбды — []
581 Возвращает !PropCapture->Checked
```

<a id="sym-201542"></a>

## SCapturedPropertiesWidgetTwo::FilterPropertyPaths

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 587 · function

```
void SCapturedPropertiesWidgetTwo::FilterPropertyPaths(const FText & Filter)
```

AST · строки 587–592

```
589 Вызывает HighlightText.Set(Filter)
591 Вызывает OnFilterChanged()
```

<a id="sym-201543"></a>

## SCapturedPropertiesWidgetTwo::OnFilterChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 594 · function

```
void SCapturedPropertiesWidgetTwo::OnFilterChanged()
```

AST · строки 594–666

```
597 Перебор — for (TSharedPtr<FCapturableProperty>& PropCapture : CapturedProperties)
599   Записывает в PropCapture->Checked значение false
602 Если (PropListView)
604   Вызывает PropListView->ClearSelection()
607 Вызывает FilteredCapturedProperties.SetNumUninitialized(0, EAllowShrinking::No)
610 Объявляет — TArray<FString> FilterStrings;
612 Объявляет — FString FilterString = HighlightText.Get().ToString();
613 Вызывает FilterString.TrimStartAndEndInline()
614 Вызывает FilterString.ParseIntoArray(FilterStrings, TEXT(" "), true /*bCullEmpty*/)
616 Перебор — for (TSharedPtr<FCapturableProperty>& PropCapture : CapturedProperties)
618   Объявляет — bool bPassedTextFilter = true;
621   Перебор — for (const FString& String : FilterStrings)
623     Если (!PropCapture->DisplayName.Contains(String))
625       Записывает в bPassedTextFilter значение false
626       Выходит из ближайшего цикла или switch — break;
630   Если (bPassedTextFilter)
632     Объявляет — bool bPassesFilterBar = false;
633     Объявляет — int ActiveFilters = 0;
634     Перебор — for (const TSharedRef<FFilterBase<TSharedPtr<FCapturableProperty>>>& Filter : Filters)
636       Если (Filter->IsActive())
638         Операция — ActiveFilters++
640         Если (bool bPassesFilter = Filter->PassesFilter(PropCapture))
642           Записывает в bPassesFilterBar значение true
643           Выходит из ближайшего цикла или switch — break;
648     Если (ActiveFilters == 0)
650       Записывает в bPassesFilterBar значение true
653     Если (bPassesFilterBar)
655       Вызывает FilteredCapturedProperties.Add(PropCapture)
660 Вызывает SortItems()
662 Если (PropListView)
664   Вызывает PropListView->RebuildList()
```

<a id="sym-201544"></a>

## SCapturedPropertiesWidgetTwo::GetSortMode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 668 · function

```
EColumnSortMode::Type SCapturedPropertiesWidgetTwo::GetSortMode(const FName ColumnName) const
```

AST · строки 668–671

```
670 Возвращает ColumnName == SortColumn ? SortMode : EColumnSortMode::None
```

<a id="sym-201545"></a>

## SCapturedPropertiesWidgetTwo::GetSortPriority

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.cpp, строка 673 · function

```
EColumnSortPriority::Type SCapturedPropertiesWidgetTwo::GetSortPriority(const FName ColumnName) const
```

AST · строки 673–676

```
675 Возвращает ColumnName == SortColumn ? SortPriority : EColumnSortPriority::None
```

<a id="sym-201546"></a>

## SCapturedPropertiesWidgetTwo::SLATE_BEGIN_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 20 · function

```
SCapturedPropertiesWidgetTwo::SLATE_BEGIN_ARGS(SCapturedPropertiesWidgetTwo)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-201547"></a>

## SCapturedPropertiesWidgetTwo::SLATE_ARGUMENT

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 21 · prototype

```
SCapturedPropertiesWidgetTwo::SLATE_ARGUMENT(TArray<TSharedPtr<FCapturableProperty>> *,PropertyPaths)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-201548"></a>

## SCapturedPropertiesWidgetTwo::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 27 · prototype

```
void SCapturedPropertiesWidgetTwo::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0202.md#sym-201484)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-201549"></a>

## SCapturedPropertiesWidgetTwo::GetCurrentCheckedProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 30 · prototype

```
TArray<TSharedPtr<FCapturableProperty>> SCapturedPropertiesWidgetTwo::GetCurrentCheckedProperties()
```

[Разбор связанной реализации](symbols-0202.md#sym-201540)

<a id="sym-201550"></a>

## SCapturedPropertiesWidgetTwo::FilterPropertyPaths

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 31 · prototype

```
void SCapturedPropertiesWidgetTwo::FilterPropertyPaths(const FText & Filter)
```

[Разбор связанной реализации](symbols-0202.md#sym-201542)

<a id="sym-201551"></a>

## SCapturedPropertiesWidgetTwo::SetFavorite

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 33 · prototype

```
void SCapturedPropertiesWidgetTwo::SetFavorite(const TSharedPtr<FCapturableProperty> & Property,bool bFavorite)
```

[Разбор связанной реализации](symbols-0202.md#sym-201531)

<a id="sym-201552"></a>

## SCapturedPropertiesWidgetTwo::SaveFavorites

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 34 · prototype

```
void SCapturedPropertiesWidgetTwo::SaveFavorites() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201532)

<a id="sym-201553"></a>

## SCapturedPropertiesWidgetTwo::GetSortMode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 37 · prototype

```
EColumnSortMode::Type SCapturedPropertiesWidgetTwo::GetSortMode(const FName ColumnName) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201544)

<a id="sym-201554"></a>

## SCapturedPropertiesWidgetTwo::GetSortPriority

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 38 · prototype

```
EColumnSortPriority::Type SCapturedPropertiesWidgetTwo::GetSortPriority(FName ColumnName) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201545)

<a id="sym-201555"></a>

## SCapturedPropertiesWidgetTwo::HandleSort

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 39 · prototype

```
void SCapturedPropertiesWidgetTwo::HandleSort(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

[Разбор связанной реализации](symbols-0202.md#sym-201487)

<a id="sym-201556"></a>

## SCapturedPropertiesWidgetTwo::SortItems

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 40 · prototype

```
void SCapturedPropertiesWidgetTwo::SortItems()
```

[Разбор связанной реализации](symbols-0202.md#sym-201488)

<a id="sym-201557"></a>

## SCapturedPropertiesWidgetTwo::AddFilters

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 42 · prototype

```
void SCapturedPropertiesWidgetTwo::AddFilters()
```

[Разбор связанной реализации](symbols-0202.md#sym-201529)

<a id="sym-201558"></a>

## SCapturedPropertiesWidgetTwo::OnFilterChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 43 · prototype

```
void SCapturedPropertiesWidgetTwo::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0202.md#sym-201543)

<a id="sym-201559"></a>

## SCapturedPropertiesWidgetTwo::LoadAndMarkFavorites

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 45 · prototype

```
void SCapturedPropertiesWidgetTwo::LoadAndMarkFavorites()
```

[Разбор связанной реализации](symbols-0202.md#sym-201530)

<a id="sym-201560"></a>

## SCapturedPropertiesWidgetTwo::MakeCapturedPropertyWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SCapturedPropertiesWidgetTwo.h, строка 48 · prototype

```
TSharedRef<ITableRow> SCapturedPropertiesWidgetTwo::MakeCapturedPropertyWidget(TSharedPtr<FCapturableProperty> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0202.md#sym-201539)

<a id="sym-201561"></a>

## SEditFunctionCallerArgumentsDialog::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SEditFunctionCallerArgumentsDialog.cpp, строка 20 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SEditFunctionCallerArgumentsDialog::Construct(const FArguments & InArgs,const FName & InFunctionName,const TMap<FName,FString> & InFunctionArguments)
```

AST · строки 20–83

```
22 Вызывает CallerArguments.Reset(NewObject<UEditFunctionCallerArguments>())
23 Записывает в CallerArguments->FunctionName значение InFunctionName
24 Записывает в CallerArguments->Arguments значение InFunctionArguments
26 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
27 Объявляет — FDetailsViewArgs DetailsViewArgs;
28 Записывает в DetailsViewArgs.bAllowSearch значение false
29 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
30 Записывает в DetailsViewArgs.bHideSelectionTip значение true
31 Записывает в PropertyView значение EditModule.CreateDetailView(DetailsViewArgs)
32 Вызывает PropertyView->SetObject(CallerArguments.Get())
34 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("WindowTitle", "Edit Function Caller Arguments")) .AutoCenter(EAutoCenter::PreferredWorkArea) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(500, 500)) .IsTopmostWindow(true) [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) .Padding(FMargin(10.0f, 10.0f, 10.0f, 10.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ PropertyView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f) [ SNew(SSpacer) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) +SUniformGridPanel::Slot(0,0) [ SNew(SPrimaryButton) .Text(LOCTEXT("OkButton", "OK")) .OnClicked(this, &SEditFunctionCallerArgumentsDialog::OnDialogConfirmed) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .TextStyle(FAppStyle::Get(), "DialogButtonText") .OnClicked(this, &SEditFunctionCallerArgumentsDialog::OnDialogCanceled) ] ] ] ])
```

<a id="sym-201562"></a>

## SEditFunctionCallerArgumentsDialog::OpenDialogAsModalWindow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SEditFunctionCallerArgumentsDialog.cpp, строка 86 · function

```
TSharedPtr<SEditFunctionCallerArgumentsDialog> SEditFunctionCallerArgumentsDialog::OpenDialogAsModalWindow(const FName & FunctionName,const TMap<FName,FString> & Arguments)
```

AST · строки 86–96

```
90 Объявляет — TSharedPtr<SEditFunctionCallerArgumentsDialog> Dialog = SNew(SEditFunctionCallerArgumentsDialog, FunctionName, Arguments);
92 Вызывает GEditor->EditorAddModalWindow(Dialog.ToSharedRef())
94 Возвращает Dialog
```

<a id="sym-201563"></a>

## SEditFunctionCallerArgumentsDialog::GetFunctionArguments

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SEditFunctionCallerArgumentsDialog.cpp, строка 98 · function

```
TMap<FName,FString> SEditFunctionCallerArgumentsDialog::GetFunctionArguments() const
```

AST · строки 98–106

```
100 Если (CallerArguments)
102   Возвращает CallerArguments->Arguments
105 Возвращает {}
```

<a id="sym-201564"></a>

## SEditFunctionCallerArgumentsDialog::OnDialogConfirmed

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SEditFunctionCallerArgumentsDialog.cpp, строка 108 · function

```
FReply SEditFunctionCallerArgumentsDialog::OnDialogConfirmed()
```

AST · строки 108–114

```
110 Записывает в bUserAccepted значение true
111 Вызывает RequestDestroyWindow()
113 Возвращает FReply::Handled()
```

<a id="sym-201565"></a>

## SEditFunctionCallerArgumentsDialog::OnDialogCanceled

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SEditFunctionCallerArgumentsDialog.cpp, строка 116 · function

```
FReply SEditFunctionCallerArgumentsDialog::OnDialogCanceled()
```

AST · строки 116–122

```
118 Записывает в bUserAccepted значение false
119 Вызывает RequestDestroyWindow()
121 Возвращает FReply::Handled()
```

<a id="sym-201566"></a>

## SEditFunctionCallerArgumentsDialog::SLATE_BEGIN_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SEditFunctionCallerArgumentsDialog.h, строка 32 · function

```
SEditFunctionCallerArgumentsDialog::SLATE_BEGIN_ARGS(SEditFunctionCallerArgumentsDialog)
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-201567"></a>

## SEditFunctionCallerArgumentsDialog::SLATE_END_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SEditFunctionCallerArgumentsDialog.h, строка 36 · prototype

```
SEditFunctionCallerArgumentsDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-201568"></a>

## SEditFunctionCallerArgumentsDialog::OpenDialogAsModalWindow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SEditFunctionCallerArgumentsDialog.h, строка 42 · prototype

```
TSharedPtr<SEditFunctionCallerArgumentsDialog> SEditFunctionCallerArgumentsDialog::OpenDialogAsModalWindow(const FName & FunctionName,const TMap<FName,FString> & Arguments)
```

[Разбор связанной реализации](symbols-0202.md#sym-201562)

<a id="sym-201569"></a>

## SEditFunctionCallerArgumentsDialog::GetUserAccepted

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SEditFunctionCallerArgumentsDialog.h, строка 45 · function

```
bool SEditFunctionCallerArgumentsDialog::GetUserAccepted() const
```

AST · строки 45–45

```
45 Возвращает bUserAccepted
```

<a id="sym-201570"></a>

## SEditFunctionCallerArgumentsDialog::GetFunctionArguments

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SEditFunctionCallerArgumentsDialog.h, строка 47 · prototype

```
TMap<FName,FString> SEditFunctionCallerArgumentsDialog::GetFunctionArguments() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201563)

<a id="sym-201571"></a>

## SEditFunctionCallerArgumentsDialog::OnDialogConfirmed

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SEditFunctionCallerArgumentsDialog.h, строка 50 · prototype

```
FReply SEditFunctionCallerArgumentsDialog::OnDialogConfirmed()
```

[Разбор связанной реализации](symbols-0202.md#sym-201564)

<a id="sym-201572"></a>

## SEditFunctionCallerArgumentsDialog::OnDialogCanceled

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/Dialogs/SEditFunctionCallerArgumentsDialog.h, строка 51 · prototype

```
FReply SEditFunctionCallerArgumentsDialog::OnDialogCanceled()
```

[Разбор связанной реализации](symbols-0202.md#sym-201565)

<a id="sym-201573"></a>

## FVariantManagerActorNode::FVariantManagerActorNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 25 · function

```
FVariantManagerActorNode::FVariantManagerActorNode(UVariantObjectBinding * InObjectBinding,TSharedPtr<FVariantManagerDisplayNode> InParentNode,TWeakPtr<FVariantManager> InVariantManager)
```

AST · строки 25–30

```
26 Инициализирует — : FVariantManagerDisplayNode(InParentNode, nullptr) , ObjectBinding(InObjectBinding) , VariantManager(InVariantManager)
29 Пустое тело функции.
```

<a id="sym-201574"></a>

## FVariantManagerActorNode::GetObjectBinding

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 32 · function

```
TWeakObjectPtr<UVariantObjectBinding> FVariantManagerActorNode::GetObjectBinding() const
```

AST · строки 32–35

```
34 Возвращает ObjectBinding
```

<a id="sym-201575"></a>

## FVariantManagerActorNode::BuildContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 37 · function

```
void FVariantManagerActorNode::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 37–69

```
39 Вызывает FVariantManagerDisplayNode::BuildContextMenu(MenuBuilder)
41 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("ActorEditSectionText", "Edit"))
42 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().RemoveActorBindings)
43 Вызывает MenuBuilder.EndSection()
45 Вызывает MenuBuilder.BeginSection("Actor", LOCTEXT("ActorSectionText", "Actor"))
46 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().AddPropertyCaptures)
47 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().AddFunction)
49 Объявляет — int32 NumSelectedNodes = 0;
50 Если (TSharedPtr<FVariantManager> PinnedVariantManager = VariantManager.Pin())
52   Объявляет — FVariantManagerSelection& Selection = PinnedVariantManager->GetSelection();
53   Записывает в NumSelectedNodes значение Selection.GetSelectedActorNodes().Num()
56 Если (NumSelectedNodes > 1)
58   Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().RebindActorDisabled)
60 Иначе
62   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("RebindActorName", "Rebind to other Actor"), LOCTEXT("RebindActorName_Tooltip", "Connect this binding to a different actor and try reusing the captured properties"), FNewMenuDelegate::CreateSP(this, &FVariantManagerActorNode::AddAssignActorSubMenu))
68 Вызывает MenuBuilder.EndSection()
```

<a id="sym-201576"></a>

## FVariantManagerActorNode::GetDisplayNameToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 71 · function

```
FText FVariantManagerActorNode::GetDisplayNameToolTipText() const
```

AST · строки 71–79

```
73 Если (const UClass* BindingClass = GetClassForObjectBinding())
75   Возвращает FText::FromString(BindingClass->GetName())
78 Возвращает LOCTEXT("FailedToResolveTooltip", "Binding can't be resolved. Right-click to rebind to another actor")
```

<a id="sym-201577"></a>

## FVariantManagerActorNode::GetIconBrush

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 81 · function

```
const FSlateBrush * FVariantManagerActorNode::GetIconBrush() const
```

AST · строки 81–89

```
83 Если (const UClass* BindingClass = GetClassForObjectBinding())
85   Возвращает FSlateIconFinder::FindIconBrushForClass(BindingClass)
88 Возвращает FAppStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
```

<a id="sym-201578"></a>

## FVariantManagerActorNode::GetIconOverlayBrush

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 91 · function

```
const FSlateBrush * FVariantManagerActorNode::GetIconOverlayBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 91–94

```
93 Возвращает nullptr
```

<a id="sym-201579"></a>

## FVariantManagerActorNode::GetType

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 96 · function

```
EVariantManagerNodeType FVariantManagerActorNode::GetType() const
```

AST · строки 96–99

```
98 Возвращает EVariantManagerNodeType::Actor
```

<a id="sym-201580"></a>

## FVariantManagerActorNode::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 101 · function

```
FText FVariantManagerActorNode::GetDisplayName() const
```

AST · строки 101–118

```
103 Объявляет — FText NewDisplayText = ObjectBinding->GetDisplayText();
108 Если (NewDisplayText.ToString() != OldDisplayText.ToString())
110   Если (TSharedPtr<FVariantManager> VarMan = GetVariantManager().Pin())
112     Вызывает VarMan->GetVariantManagerWidget()->RefreshPropertyList()
114   Записывает в OldDisplayText значение NewDisplayText
117 Возвращает NewDisplayText
```

<a id="sym-201581"></a>

## FVariantManagerActorNode::GetDisplayNameColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 120 · function

```
FSlateColor FVariantManagerActorNode::GetDisplayNameColor() const
```

AST · строки 120–128

```
122 Если (GetClassForObjectBinding())
124   Возвращает FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
127 Возвращает FSlateColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f))
```

<a id="sym-201582"></a>

## FVariantManagerActorNode::SetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 130 · function

```
void FVariantManagerActorNode::SetDisplayName(const FText & NewDisplayName)
```

AST · строки 130–142

```
132 Объявляет — UObject* Obj = ObjectBinding->GetObject();
134 Если (AActor* ObjAsActor = Cast<AActor>(Obj))
136   Вызывает ObjAsActor->SetActorLabel(*NewDisplayName.ToString())
138 Иначе
140   Вызывает Obj->Rename(*NewDisplayName.ToString())
```

<a id="sym-201583"></a>

## FVariantManagerActorNode::IsSelectable

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 144 · function

```
bool FVariantManagerActorNode::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 144–147

```
146 Возвращает true
```

<a id="sym-201584"></a>

## FVariantManagerActorNode::CanDrag

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 149 · function

```
bool FVariantManagerActorNode::CanDrag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–152

```
151 Возвращает true
```

<a id="sym-201585"></a>

## FVariantManagerActorNode::GetVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 154 · function

```
TWeakPtr<FVariantManager> FVariantManagerActorNode::GetVariantManager() const
```

AST · строки 154–157

```
156 Возвращает VariantManager
```

<a id="sym-201586"></a>

## FVariantManagerActorNode::CanDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 159 · function

```
TOptional<EItemDropZone> FVariantManagerActorNode::CanDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone) const
```

AST · строки 159–314

```
161 Объявляет — TSharedPtr<FActorDragDropGraphEdOp> ActorDragDrop = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>();
162 Объявляет — TSharedPtr<FVariantManagerDragDropOp> VarManDragDrop = DragDropEvent.GetOperationAs<FVariantManagerDragDropOp>();
164 Объявляет — TSharedPtr<FVariantManager> VarMan = GetVariantManager().Pin();
165 Если (!VarMan.IsValid())
167   Возвращает TOptional<EItemDropZone>()
170 Если (ActorDragDrop.IsValid())
172   Объявляет — UVariant* Var = GetObjectBinding()->GetParent();
173   Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsWeCanAdd;
175   Вызывает VarMan->CanAddActorsToVariant(ActorDragDrop->Actors, Var, ActorsWeCanAdd)
176   Объявляет — int32 NumActorsWeCanAdd = ActorsWeCanAdd.Num();
180   Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
182   Если (NumActorsWeCanAdd > 0)
184     Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_BindActors", "Bind {0} {0}|plural(one=actor,other=actors) to variant '{1}'"), NumActorsWeCanAdd, Var->GetDisplayText());
188     Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
190     Вызывает DecoratedDragDropOp->SetToolTip(NewHoverText, NewHoverIcon)
192     Возвращает ItemDropZone == EItemDropZone::AboveItem ? ItemDropZone : EItemDropZone::BelowItem
194   Иначе
196     Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_ActorsAlreadyBound", "Actors already bound to variant '{0}'!"), Var->GetDisplayText());
199     Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
201     Вызывает DecoratedDragDropOp->SetToolTip(NewHoverText, NewHoverIcon)
203     Возвращает TOptional<EItemDropZone>()
206 Иначе
206   Если (VarManDragDrop.IsValid())
209     Объявляет — TArray<UVariantObjectBinding*> DraggedBindings;
210     Объявляет — TArray<UObject*> DraggedActors;
211     Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& DraggedNode : VarManDragDrop->GetDraggedNodes())
213       Если (DraggedNode->GetType() == EVariantManagerNodeType::Actor)
215         Если (TSharedPtr<FVariantManagerActorNode> DraggedActorNode = StaticCastSharedRef<FVariantManagerActorNode>(DraggedNode))
217           Если (UVariantObjectBinding* DraggedBinding = DraggedActorNode->GetObjectBinding().Get())
219             Объявляет — UObject* DraggedActor = DraggedBinding->GetObject();
220             Если (!DraggedActors.Contains(DraggedActor))
222               Вызывает DraggedBindings.Add(DraggedBinding)
223               Вызывает DraggedActors.Add(DraggedActor)
230     Объявляет — int32 NumBindingsWeCanCopy = 0;
231     Объявляет — int32 NumOwnBindings = 0;
232     Объявляет — UVariant* Var = GetObjectBinding()->GetParent();
235     Цикл — for (int32 Index = DraggedBindings.Num() - 1; Index >= 0; Index--)
237       Если (DraggedBindings[Index]->GetParent() == Var)
239         Вызывает DraggedBindings.RemoveAt(Index)
240         Вызывает DraggedActors.RemoveAt(Index)
241         Обновляет NumOwnBindings операцией += с 1
246     Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsToCheck;
247     Перебор — for (UObject* Actor : DraggedActors)
249       Если (AActor* ActualActor = Cast<AActor>(Actor))
251         Вызывает ActorsToCheck.Add(ActualActor)
254     Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsWeCanAdd;
255     Вызывает VarMan->CanAddActorsToVariant(ActorsToCheck, Var, ActorsWeCanAdd)
256     Обновляет NumBindingsWeCanCopy операцией += с ActorsWeCanAdd.Num()
260     Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
262     Объявляет — FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
263     Объявляет — bool bIsCopy = ModifierKeysState.IsControlDown();
266     Если (NumBindingsWeCanCopy > 0 && bIsCopy)
268       Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_CopyActorBindings", "Copy {0} actor {0}|plural(one=binding,other=bindings) to variant '{1}'"), NumBindingsWeCanCopy, Var->GetDisplayText());
272       Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
274       Вызывает DecoratedDragDropOp->SetToolTip(NewHoverText, NewHoverIcon)
276       Возвращает ItemDropZone == EItemDropZone::AboveItem ? ItemDropZone : EItemDropZone::BelowItem
279     Иначе
279       Если ((NumOwnBindings+NumBindingsWeCanCopy) > 0 && !bIsCopy)
281         Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_MoveActorBindings", "Move {0} actor {0}|plural(one=binding,other=bindings) to variant '{1}'"), NumOwnBindings + NumBindingsWeCanCopy, Var->GetDisplayText());
285         Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
287         Вызывает DecoratedDragDropOp->SetToolTip(NewHoverText, NewHoverIcon)
289         Возвращает ItemDropZone == EItemDropZone::AboveItem ? ItemDropZone : EItemDropZone::BelowItem
292       Иначе
292         Если (DraggedBindings.Num() > 0)
294           Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_AllBindingsAlreadyExist", "All bindings already exist on variant '{0}'!"), Var->GetDisplayText());
297           Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
299           Вызывает DecoratedDragDropOp->SetToolTip(NewHoverText, NewHoverIcon)
301           Возвращает TOptional<EItemDropZone>()
305 Если (VarManDragDrop.IsValid())
307   Вызывает VarManDragDrop->ResetToDefaultToolTip()
309 Иначе
309   Если (ActorDragDrop.IsValid())
311     Вызывает ActorDragDrop->ResetToDefaultToolTip()
313 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-201587"></a>

## FVariantManagerActorNode::Drop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 316 · function

```
void FVariantManagerActorNode::Drop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone)
```

AST · строки 316–452

```
318 Объявляет — TSharedPtr<FActorDragDropGraphEdOp> ActorDragDrop = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>();
319 Объявляет — TSharedPtr<FVariantManagerDragDropOp> VarManDragDrop = DragDropEvent.GetOperationAs<FVariantManagerDragDropOp>();
321 Объявляет — TSharedPtr<FVariantManager> VarMan = GetVariantManager().Pin();
322 Если (!VarMan.IsValid())
324   Завершает вызов без значения
327 Если (ActorDragDrop.IsValid())
329   Объявляет — UVariant* Var = GetObjectBinding()->GetParent();
331   Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsWeCanAdd;
332   Вызывает VarMan->CanAddActorsToVariant(ActorDragDrop->Actors, Var, ActorsWeCanAdd)
334   Объявляет — int32 NumActorsWeCanAdd = ActorsWeCanAdd.Num();
335   Если (NumActorsWeCanAdd > 0)
337     Объявляет — TArray<AActor*> Actors;
338     Вызывает Actors.Reserve(ActorDragDrop->Actors.Num())
339     Перебор — for (TWeakObjectPtr<AActor> Actor : ActorDragDrop->Actors)
341       Объявляет — AActor* RawActor = Actor.Get();
342       Если (RawActor)
344         Вызывает Actors.Add(RawActor)
348     Объявляет — int32 TargetIndex = Var->GetBindingIndex(GetObjectBinding().Get());
349     Если (TargetIndex != INDEX_NONE && ItemDropZone != EItemDropZone::AboveItem)
351       Обновляет TargetIndex операцией += с 1
354     Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ActorNodeDropSceneActors", "Drop {0} scene {0}|plural(one=actor,other=actors) near actor binding '{1}'"), Actors.Num(), GetDisplayName()));
359     Вызывает VarMan->CreateObjectBindingsAndCaptures(Actors, {Var}, TargetIndex)
361     Вызывает VarMan->GetVariantManagerWidget()->RefreshActorList()
364 Иначе
364   Если (VarManDragDrop.IsValid())
367     Объявляет — TArray<UVariantObjectBinding*> DraggedBindings;
368     Объявляет — TArray<UObject*> DraggedActors;
369     Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& DraggedNode : VarManDragDrop->GetDraggedNodes())
371       Если (DraggedNode->GetType() == EVariantManagerNodeType::Actor)
373         Объявляет — TSharedPtr<FVariantManagerActorNode> DraggedActorNode = StaticCastSharedRef<FVariantManagerActorNode>(DraggedNode);
374         Если (DraggedActorNode.IsValid())
376           Объявляет — UVariantObjectBinding* DraggedBinding = DraggedActorNode->GetObjectBinding().Get();
377           Если (DraggedBinding)
379             Объявляет — UObject* DraggedActor = DraggedBinding->GetObject();
380             Если (!DraggedActors.Contains(DraggedActor))
382               Вызывает DraggedBindings.Add(DraggedBinding)
383               Вызывает DraggedActors.Add(DraggedActor)
390     Объявляет — UVariant* Var = GetObjectBinding()->GetParent();
392     Объявляет — int32 TargetIndex = Var->GetBindingIndex(GetObjectBinding().Get());
393     Если (TargetIndex != INDEX_NONE && ItemDropZone != EItemDropZone::AboveItem)
395       Обновляет TargetIndex операцией += с 1
398     Объявляет — FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
400     Объявляет — TSet<UObject*> BoundObjects;
401     Перебор — for (UVariantObjectBinding* Binding : Var->GetBindings())
403       Вызывает BoundObjects.Add(Binding->GetObject())
407     Если (ModifierKeysState.IsControlDown())
410       Объявляет — TArray<UVariantObjectBinding*> BindingsWeCanDuplicate;
411       Перебор — for (UVariantObjectBinding* DraggedBinding : DraggedBindings)
413         Объявляет — UObject* DraggedObject = DraggedBinding->GetObject();
414         Если (DraggedObject && !BoundObjects.Contains(DraggedObject))
416           Вызывает BindingsWeCanDuplicate.Add(DraggedBinding)
420       Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ActorNodeDropActors", "Drop {0} actor {0}|plural(one=binding,other=bindings) near actor binding '{1}'"), BindingsWeCanDuplicate.Num(), GetDisplayName()));
425       Вызывает VarMan->DuplicateObjectBindings(BindingsWeCanDuplicate, Var, TargetIndex)
428     Иначе
432       Объявляет — TArray<UVariantObjectBinding*> BindingsWeCanMove;
433       Перебор — for (UVariantObjectBinding* DraggedBinding : DraggedBindings)
435         Объявляет — UObject* DraggedObject = DraggedBinding->GetObject();
436         Если (DraggedObject && (!BoundObjects.Contains(DraggedObject) || DraggedBinding->GetParent() == Var))
438           Вызывает BindingsWeCanMove.Add(DraggedBinding)
442       Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ActorNodeDropActors", "Drop {0} actor {0}|plural(one=binding,other=bindings) near actor binding '{1}'"), BindingsWeCanMove.Num(), GetDisplayName()));
447       Вызывает VarMan->AddObjectBindings(BindingsWeCanMove, Var, TargetIndex, true)
450     Вызывает VarMan->GetVariantManagerWidget()->RefreshActorList()
```

<a id="sym-201588"></a>

## FVariantManagerActorNode::GetClassForObjectBinding

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 454 · function

```
const UClass * FVariantManagerActorNode::GetClassForObjectBinding() const
```

AST · строки 454–465

```
456 Если (ObjectBinding.IsValid())
458   Если (UObject* Obj = ObjectBinding->GetObject())
460     Возвращает Obj->GetClass()
464 Возвращает nullptr
```

<a id="sym-201589"></a>

## FVariantManagerActorNode::AddAssignActorSubMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 467 · function

```
void FVariantManagerActorNode::AddAssignActorSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 467–540

```
473 Объявляет — TSet<const AActor*> BoundActors;
474 Если (ObjectBinding.IsValid())
476   Если (UVariant* ParentVariant = ObjectBinding->GetParent())
478     Перебор — for (UVariantObjectBinding* Binding : ParentVariant->GetBindings())
480       Если (AActor* BoundActor = Cast<AActor>(Binding->GetObject()))
482         Вызывает BoundActors.Add(BoundActor)
488 Объявляет — auto IsActorValidForAssignment = [BoundActors](const AActor* InActor) { return !BoundActors.Contains(InActor); };
493 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().RebindToSelected, NAME_None, TAttribute<FText>(), TAttribute<FText>(this, &FVariantManagerActorNode::GetRebindToSelectedTooltip))
499 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
502 Записывает в InitOptions.bShowHeaderRow значение false
503 Записывает в InitOptions.bShowSearchBox значение true
504 Записывает в InitOptions.bShowCreateNewFolder значение false
505 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
507 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0))
510 Вызывает InitOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda( IsActorValidForAssignment ))
514 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
515 Объявляет — TSharedRef< SWidget > MiniSceneOutliner = SNew( SBox ) .MaxDesiredHeight(400.0f) .WidthOverride(300.0f) [ SceneOutlinerModule.CreateActorPicker( InitOptions, FOnActorPicked::CreateLambda([&](AActor* Actor) { FSlateApplication::Get().DismissAllMenus(); if (Actor && ObjectBinding.IsValid()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("RebindToActorTransaction", "Rebind variant to actor '{0}'"), FText::FromString(Actor->GetActorLabel()))); ObjectBinding->SetObject(Actor); } }) ) ];
538 Вызывает MenuBuilder.AddMenuSeparator()
539 Вызывает MenuBuilder.AddWidget(MiniSceneOutliner, FText::GetEmpty(), true)
```

<a id="sym-201590"></a>

## FVariantManagerActorNode::AddAssignActorSubMenu::__anonee4e3c8c0102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 489 · function

```
FVariantManagerActorNode::AddAssignActorSubMenu::__anonee4e3c8c0102(const AActor* InActor)
```

Лямбда AST · строки 489–491

```
488 Захват лямбды — [BoundActors]
490 Возвращает !BoundActors.Contains(InActor)
```

<a id="sym-201591"></a>

## FVariantManagerActorNode::AddAssignActorSubMenu::__anonee4e3c8c0202

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 523 · function

```
FVariantManagerActorNode::AddAssignActorSubMenu::__anonee4e3c8c0202(AActor* Actor)
```

Лямбда AST · строки 523–534

```
522 Захват лямбды — [&]
524 Вызывает FSlateApplication::Get().DismissAllMenus()
526 Если (Actor && ObjectBinding.IsValid())
528   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("RebindToActorTransaction", "Rebind variant to actor '{0}'"), FText::FromString(Actor->GetActorLabel())));
532   Вызывает ObjectBinding->SetObject(Actor)
```

<a id="sym-201592"></a>

## FVariantManagerActorNode::GetRebindToSelectedTooltip

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 542 · function

```
FText FVariantManagerActorNode::GetRebindToSelectedTooltip() const
```

AST · строки 542–563

```
544 Если (TSharedPtr<FVariantManager> PinnedVariantManager = VariantManager.Pin())
546   Если (TSharedPtr<SVariantManager> VariantManagerWidget = PinnedVariantManager->GetVariantManagerWidget())
548     Объявляет — UVariantObjectBinding* SelectedBinding = nullptr;
549     Объявляет — UObject* SelectedObject = nullptr;
550     Вызывает VariantManagerWidget->GetSelectedBindingAndEditorActor(SelectedBinding, SelectedObject)
552     Объявляет — AActor* SelectedActor = Cast<AActor>(SelectedObject);
554     Если (SelectedBinding && SelectedActor)
556       Возвращает FText::Format(LOCTEXT("RebindToThisActorTooltipFound", "Rebind to '{0}'"), FText::FromString(SelectedActor->GetActorLabel()))
562 Возвращает LOCTEXT("RebindToThisActorTooltipDisabled", "Cannot rebind to this selected actor")
```

<a id="sym-201593"></a>

## FVariantManagerActorNode::GetCustomOutlinerContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.cpp, строка 565 · function

```
TSharedRef<SWidget> FVariantManagerActorNode::GetCustomOutlinerContent(TSharedPtr<SVariantManagerTableRow> InTableRow)
```

AST · строки 565–613

```
567 Возвращает SNew(SBox) [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(this, &FVariantManagerDisplayNode::GetNodeBorderImage) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) [ SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin( 4.0, 0.0f, 0.0f, 0.0f )) .HeightOverride(26) .ToolTipText(this, &FVariantManagerActorNode::GetDisplayNameToolTipText) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 6.f, 0.f)) [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage) .Image(this, &FVariantManagerActorNode::GetIconBrush) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(EditableLabel, SInlineEditableTextBlock) .IsReadOnly(this, &FVariantManagerDisplayNode::IsReadOnly) .Font(FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")) .OnTextCommitted(this, &FVariantManagerDisplayNode::HandleNodeLabelTextChanged) .Text(this, &FVariantManagerDisplayNode::GetDisplayName) .ToolTipText(this, &FVariantManagerDisplayNode::GetDisplayNameToolTipText) .Clipping(EWidgetClipping::ClipToBounds) ] ] ] ]
```

<a id="sym-201594"></a>

## FVariantManagerActorNode::FVariantManagerActorNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 21 · prototype

```
FVariantManagerActorNode::FVariantManagerActorNode(UVariantObjectBinding * InObjectBinding,TSharedPtr<FVariantManagerDisplayNode> InParentNode,TWeakPtr<FVariantManager> InVariantManager)
```

[Разбор связанной реализации](symbols-0202.md#sym-201573)

<a id="sym-201595"></a>

## FVariantManagerActorNode::GetObjectBinding

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 24 · prototype

```
TWeakObjectPtr<UVariantObjectBinding> FVariantManagerActorNode::GetObjectBinding() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201574)

Комментарий исходника

```
Gets the UVariantObjectBinding held by this actor node
```

<a id="sym-201596"></a>

## FVariantManagerActorNode::BuildContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 27 · prototype

```
void FVariantManagerActorNode::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0202.md#sym-201575)

Комментарий исходника

```
Begin FVariantManagerDisplayNode interface
```

<a id="sym-201597"></a>

## FVariantManagerActorNode::GetDisplayNameToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 28 · prototype

```
FText FVariantManagerActorNode::GetDisplayNameToolTipText() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201576)

<a id="sym-201598"></a>

## FVariantManagerActorNode::GetIconBrush

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 29 · prototype

```
const FSlateBrush * FVariantManagerActorNode::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201577)

<a id="sym-201599"></a>

## FVariantManagerActorNode::GetIconOverlayBrush

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 30 · prototype

```
const FSlateBrush * FVariantManagerActorNode::GetIconOverlayBrush() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201578)

<a id="sym-201600"></a>

## FVariantManagerActorNode::GetType

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 31 · prototype

```
EVariantManagerNodeType FVariantManagerActorNode::GetType() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201579)

<a id="sym-201601"></a>

## FVariantManagerActorNode::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 32 · prototype

```
FText FVariantManagerActorNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201580)

<a id="sym-201602"></a>

## FVariantManagerActorNode::GetDisplayNameColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 33 · prototype

```
FSlateColor FVariantManagerActorNode::GetDisplayNameColor() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201581)

<a id="sym-201603"></a>

## FVariantManagerActorNode::SetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 34 · prototype

```
void FVariantManagerActorNode::SetDisplayName(const FText & NewDisplayName)
```

[Разбор связанной реализации](symbols-0202.md#sym-201582)

<a id="sym-201604"></a>

## FVariantManagerActorNode::IsSelectable

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 35 · prototype

```
bool FVariantManagerActorNode::IsSelectable() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201583)

<a id="sym-201605"></a>

## FVariantManagerActorNode::CanDrag

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 36 · prototype

```
bool FVariantManagerActorNode::CanDrag() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201584)

<a id="sym-201606"></a>

## FVariantManagerActorNode::GetVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 37 · prototype

```
TWeakPtr<FVariantManager> FVariantManagerActorNode::GetVariantManager() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201585)

<a id="sym-201607"></a>

## FVariantManagerActorNode::CanDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 38 · prototype

```
TOptional<EItemDropZone> FVariantManagerActorNode::CanDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201586)

<a id="sym-201608"></a>

## FVariantManagerActorNode::Drop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 39 · prototype

```
void FVariantManagerActorNode::Drop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-0202.md#sym-201587)

<a id="sym-201609"></a>

## FVariantManagerActorNode::GetCustomOutlinerContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 40 · prototype

```
TSharedRef<SWidget> FVariantManagerActorNode::GetCustomOutlinerContent(TSharedPtr<SVariantManagerTableRow> InTableRow)
```

[Разбор связанной реализации](symbols-0202.md#sym-201593)

<a id="sym-201610"></a>

## FVariantManagerActorNode::GetRebindToSelectedTooltip

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 45 · prototype

```
FText FVariantManagerActorNode::GetRebindToSelectedTooltip() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201592)

Комментарий исходника

```
Gets the tooltip to show on the 'RebindToSelected' button
```

<a id="sym-201611"></a>

## FVariantManagerActorNode::GetClassForObjectBinding

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 48 · prototype

```
const UClass * FVariantManagerActorNode::GetClassForObjectBinding() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201588)

Комментарий исходника

```
Gets the class of the UObject that is bound to our ObjectBinding, or nullptr
```

<a id="sym-201612"></a>

## FVariantManagerActorNode::AddAssignActorSubMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerActorNode.h, строка 51 · prototype

```
void FVariantManagerActorNode::AddAssignActorSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0202.md#sym-201589)

Комментарий исходника

```
Creates the floating submenu that is shown when mousing over the "Rebind to other actor" right-click option
```

<a id="sym-201613"></a>

## FVariantColorNodeImpl::GetCommonColorFromPropertyValues

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerColorPropertyNode.cpp, строка 25 · function

```
EGetCommonColorResult FVariantColorNodeImpl::GetCommonColorFromPropertyValues(FLinearColor & OutColor,const TArray<TWeakObjectPtr<UPropertyValue>> & PropertyValues)
```

AST · строки 25–88

```
28 Объявляет — UPropertyValue* ValidPropVal = nullptr;
29 Перебор — for (const TWeakObjectPtr<UPropertyValue>& PropVal : PropertyValues)
31   Объявляет — UPropertyValue* PropertyValue = PropVal.Get();
32   Если (!PropertyValue)
34     Переходит к следующей итерации — continue;
37   Если (!PropertyValue->HasRecordedData())
39     Вызывает PropertyValue->RecordDataFromResolvedObject()
43   Если (PropertyValue->HasRecordedData())
45     Записывает в ValidPropVal значение PropertyValue
46     Выходит из ближайшего цикла или switch — break;
49 Если (!ValidPropVal)
51   Возвращает EGetCommonColorResult::Failed
55 Объявляет — const TArray<uint8>& FirstRecordedData = ValidPropVal->GetRecordedData();
56 Перебор — for (const TWeakObjectPtr<UPropertyValue>& PropVal : PropertyValues)
58   Объявляет — UPropertyValue* PropertyValue = PropVal.Get();
59   Если (PropertyValue && (PropertyValue->GetRecordedData() != FirstRecordedData))
61     Возвращает EGetCommonColorResult::MultipleValues
65 Объявляет — UScriptStruct* Struct = ValidPropVal->GetStructPropertyStruct();
66 Если (!Struct)
68   Возвращает EGetCommonColorResult::Failed
71 Объявляет — FName StructName = Struct->GetFName();
72 Если (StructName == NAME_Color && FirstRecordedData.Num() == sizeof(FColor))
75   Объявляет — FColor Result = *((FColor*)FirstRecordedData.GetData());
76   Записывает в OutColor значение FLinearColor(Result)
78   Возвращает EGetCommonColorResult::OK
80 Иначе
80   Если (StructName == NAME_LinearColor && FirstRecordedData.Num() == sizeof(FLinearColor))
82     Записывает в OutColor значение *((FLinearColor*)FirstRecordedData.GetData())
84     Возвращает EGetCommonColorResult::OK
87 Возвращает EGetCommonColorResult::Failed
```

<a id="sym-201614"></a>

## FVariantManagerColorPropertyNode::FVariantManagerColorPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerColorPropertyNode.cpp, строка 91 · function

```
FVariantManagerColorPropertyNode::FVariantManagerColorPropertyNode(TArray<UPropertyValue * > InPropertyValues,TWeakPtr<FVariantManager> InVariantManager)
```

AST · строки 91–94

```
92 Инициализирует — : FVariantManagerPropertyNode(InPropertyValues, InVariantManager)
93 Пустое тело функции.
```

<a id="sym-201615"></a>

## FVariantManagerColorPropertyNode::OnClickColorBlock

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerColorPropertyNode.cpp, строка 96 · function

```
FReply FVariantManagerColorPropertyNode::OnClickColorBlock(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 96–115

```
98 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
100   Возвращает FReply::Unhandled()
103 Объявляет — FColorPickerArgs PickerArgs;
105 Записывает в PickerArgs.bOnlyRefreshOnOk значение true
106 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
107 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &FVariantManagerColorPropertyNode::OnSetColorFromColorPicker)
110 Вызывает FVariantColorNodeImpl::GetCommonColorFromPropertyValues(PickerArgs.InitialColor, PropertyValues)
112 Вызывает OpenColorPicker(PickerArgs)
114 Возвращает FReply::Handled()
```

<a id="sym-201616"></a>

## FVariantManagerColorPropertyNode::OnSetColorFromColorPicker

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerColorPropertyNode.cpp, строка 117 · function

```
void FVariantManagerColorPropertyNode::OnSetColorFromColorPicker(FLinearColor NewColor)
```

AST · строки 117–164

```
119 Записывает в CachedColor значение NewColor
121 Объявляет — UPropertyValue* ValidPropVal = nullptr;
122 Перебор — for (const TWeakObjectPtr<UPropertyValue>& PropVal : PropertyValues)
124   Если (UPropertyValue* PropertyValue = PropVal.Get())
126     Записывает в ValidPropVal значение PropertyValue
127     Выходит из ближайшего цикла или switch — break;
130 Если (!ValidPropVal)
132   Завершает вызов без значения
135 Объявляет — UScriptStruct* Struct = ValidPropVal->GetStructPropertyStruct();
136 Объявляет — FName StructName = Struct->GetFName();
138 Объявляет — FScopedTransaction Transaction( FText::Format(LOCTEXT("SetColorProperty", "Edit captured property '{0}'"), FText::FromName(ValidPropVal->GetPropertyName())));
142 Если (StructName == NAME_Color)
144   Объявляет — FColor Color = NewColor.ToFColor(false);
146   Перебор — for (TWeakObjectPtr<UPropertyValue> PropVal : PropertyValues)
148     Если (UPropertyValue* PropertyValue = PropVal.Get())
150       Вызывает PropertyValue->SetRecordedData((uint8*)&Color, sizeof(FColor))
154 Иначе
154   Если (StructName == NAME_LinearColor)
156     Перебор — for (TWeakObjectPtr<UPropertyValue> PropVal : PropertyValues)
158       Если (UPropertyValue* PropertyValue = PropVal.Get())
160         Вызывает PropertyValue->SetRecordedData((uint8*)&NewColor, sizeof(FLinearColor))
```

<a id="sym-201617"></a>

## FVariantManagerColorPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerColorPropertyNode.cpp, строка 166 · function

```
TSharedPtr<SWidget> FVariantManagerColorPropertyNode::GetPropertyValueWidget()
```

AST · строки 166–226

```
168 Если (PropertyValues.Num() < 1)
170   Вызывает UE_LOGF(LogVariantManager, Error, "PropertyNode has no UPropertyValues!")
171   Возвращает SNullWidget::NullWidget
175 Объявляет — FVariantColorNodeImpl::EGetCommonColorResult ColorResult = FVariantColorNodeImpl::GetCommonColorFromPropertyValues(CachedColor, PropertyValues);
178 Если (ColorResult == FVariantColorNodeImpl::EGetCommonColorResult::Failed)
180   Объявляет — UPropertyValue* ValidPropVal = nullptr;
181   Перебор — for (const TWeakObjectPtr<UPropertyValue>& PropVal : PropertyValues)
183     Если (UPropertyValue* PropertyValue = PropVal.Get())
185       Записывает в ValidPropVal значение PropertyValue
186       Выходит из ближайшего цикла или switch — break;
189   Возвращает GetFailedToResolveWidget(ValidPropVal)
191 Иначе
191   Если (ColorResult == FVariantColorNodeImpl::EGetCommonColorResult::MultipleValues)
193     Возвращает GetMultipleValuesWidget()
197 Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 4.0f, 0.0f)) // Extra padding to match the internal padding of single property nodes [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f) [ // Displays the color with alpha unless it is ignored SNew(SColorBlock) .Color_Lambda([&](){ return CachedColor; }) .ShowBackgroundForAlpha(true) .OnMouseButtonDown(this, &FVariantManagerColorPropertyNode::OnClickColorBlock) .Size(FVector2D(35.0f, 17.0f)) .IsEnabled(true) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f) [ // Displays the color without alpha SNew(SColorBlock) .Color_Lambda([&](){ return CachedColor; }) .ShowBackgroundForAlpha(false) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .OnMouseButtonDown(this, &FVariantManagerColorPropertyNode::OnClickColorBlock) .Size(FVector2D(35.0f, 17.0f)) ] ]
```

<a id="sym-201618"></a>

## FVariantManagerColorPropertyNode::GetPropertyValueWidget::__anona96107370102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerColorPropertyNode.cpp, строка 207 · function

```
FVariantManagerColorPropertyNode::GetPropertyValueWidget::__anona96107370102()
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — [&]
207 Возвращает CachedColor
```

<a id="sym-201619"></a>

## FVariantManagerColorPropertyNode::GetPropertyValueWidget::__anona96107370202

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerColorPropertyNode.cpp, строка 219 · function

```
FVariantManagerColorPropertyNode::GetPropertyValueWidget::__anona96107370202()
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — [&]
219 Возвращает CachedColor
```

<a id="sym-201620"></a>

## FVariantManagerColorPropertyNode::FVariantManagerColorPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerColorPropertyNode.h, строка 13 · prototype

```
FVariantManagerColorPropertyNode::FVariantManagerColorPropertyNode(TArray<UPropertyValue * > InPropertyValues,TWeakPtr<FVariantManager> InVariantManager)
```

[Разбор связанной реализации](symbols-0202.md#sym-201614)

<a id="sym-201621"></a>

## FVariantManagerColorPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerColorPropertyNode.h, строка 16 · prototype

```
TSharedPtr<SWidget> FVariantManagerColorPropertyNode::GetPropertyValueWidget()
```

[Разбор связанной реализации](symbols-0202.md#sym-201617)

<a id="sym-201622"></a>

## FVariantManagerColorPropertyNode::OnClickColorBlock

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerColorPropertyNode.h, строка 19 · prototype

```
FReply FVariantManagerColorPropertyNode::OnClickColorBlock(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0202.md#sym-201615)

<a id="sym-201623"></a>

## FVariantManagerColorPropertyNode::OnSetColorFromColorPicker

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerColorPropertyNode.h, строка 20 · prototype

```
void FVariantManagerColorPropertyNode::OnSetColorFromColorPicker(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0202.md#sym-201616)

<a id="sym-201624"></a>

## FVariantManagerDisplayNode::FVariantManagerDisplayNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 14 · function

```
FVariantManagerDisplayNode::FVariantManagerDisplayNode(TSharedPtr<FVariantManagerDisplayNode> InParentNode,TWeakPtr<FVariantManagerNodeTree> InParentTree)
```

AST · строки 14–23

```
15 Инициализирует — : VirtualTop( 0.f ) , VirtualBottom( 0.f ) , ParentNode( InParentNode ) , ParentTree( InParentTree ) , bExpanded( false ) , bSelected( false )
22 Записывает в BackgroundBrush значение nullptr
```

<a id="sym-201625"></a>

## FVariantManagerDisplayNode::GetRowStyle

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 25 · function

```
const FTableRowStyle * FVariantManagerDisplayNode::GetRowStyle() const
```

AST · строки 25–28

```
27 Возвращает &FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SimpleTableView.Row")
```

<a id="sym-201626"></a>

## FVariantManagerDisplayNode::GetDisplayNameColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 30 · function

```
FSlateColor FVariantManagerDisplayNode::GetDisplayNameColor() const
```

AST · строки 30–33

```
32 Возвращает FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
```

<a id="sym-201627"></a>

## FVariantManagerDisplayNode::GetDisplayNameToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 35 · function

```
FText FVariantManagerDisplayNode::GetDisplayNameToolTipText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FText()
```

<a id="sym-201628"></a>

## FVariantManagerDisplayNode::HandleNodeLabelTextChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 40 · function

```
void FVariantManagerDisplayNode::HandleNodeLabelTextChanged(const FText & NewLabel,ETextCommit::Type CommitType)
```

Передаёт управление SetDisplayName с аргументами NewLabel. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает SetDisplayName(NewLabel)
```

<a id="sym-201629"></a>

## FVariantManagerDisplayNode::OnDoubleClick

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 45 · function

```
FReply FVariantManagerDisplayNode::OnDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FReply::Unhandled()
```

<a id="sym-201630"></a>

## FVariantManagerDisplayNode::GetCustomOutlinerContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 50 · function

```
TSharedRef<SWidget> FVariantManagerDisplayNode::GetCustomOutlinerContent(TSharedPtr<SVariantManagerTableRow> InTableRow)
```

AST · строки 50–62

```
52 Возвращает SNew(SBox) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .HeightOverride(13) [ SNew(SBorder) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) ]
```

<a id="sym-201631"></a>

## FVariantManagerDisplayNode::GetIconBrush

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 64 · function

```
const FSlateBrush * FVariantManagerDisplayNode::GetIconBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 64–67

```
66 Возвращает nullptr
```

<a id="sym-201632"></a>

## FVariantManagerDisplayNode::GetIconOverlayBrush

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 69 · function

```
const FSlateBrush * FVariantManagerDisplayNode::GetIconOverlayBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 69–72

```
71 Возвращает nullptr
```

<a id="sym-201633"></a>

## FVariantManagerDisplayNode::GetIconColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 74 · function

```
FSlateColor FVariantManagerDisplayNode::GetIconColor() const
```

Возвращает результат FSlateColor с аргументами  FLinearColor::White . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FSlateColor( FLinearColor::White )
```

<a id="sym-201634"></a>

## FVariantManagerDisplayNode::GetIconToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 79 · function

```
FText FVariantManagerDisplayNode::GetIconToolTipText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает FText()
```

<a id="sym-201635"></a>

## FVariantManagerDisplayNode::GetNodeBorderImage

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 84 · function

```
const FSlateBrush * FVariantManagerDisplayNode::GetNodeBorderImage() const
```

AST · строки 84–87

```
86 Возвращает BackgroundBrush
```

<a id="sym-201636"></a>

## FVariantManagerDisplayNode::BuildContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 89 · function

```
void FVariantManagerDisplayNode::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 89–92

```
90 Пустое тело функции.
```

<a id="sym-201637"></a>

## FVariantManagerDisplayNode::GetVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 94 · function

```
TWeakPtr<FVariantManager> FVariantManagerDisplayNode::GetVariantManager() const
```

AST · строки 94–103

```
96 Объявляет — TWeakPtr<FVariantManagerNodeTree> WeakTree = GetParentTree();
97 Если (WeakTree.IsValid())
99   Возвращает TWeakPtr<FVariantManager>(WeakTree.Pin()->GetVariantManager().AsShared())
102 Возвращает nullptr
```

<a id="sym-201638"></a>

## FVariantManagerDisplayNode::SetExpansionState

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 105 · function

```
void FVariantManagerDisplayNode::SetExpansionState(bool bInExpanded)
```

AST · строки 105–108

```
106 Пустое тело функции.
```

<a id="sym-201639"></a>

## FVariantManagerDisplayNode::IsExpanded

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 110 · function

```
bool FVariantManagerDisplayNode::IsExpanded() const
```

AST · строки 110–113

```
112 Возвращает bExpanded
```

<a id="sym-201640"></a>

## FVariantManagerDisplayNode::IsHidden

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 115 · function

```
bool FVariantManagerDisplayNode::IsHidden() const
```

AST · строки 115–122

```
117 Если (ParentTree.IsValid())
119   Возвращает ParentTree.Pin()->HasActiveFilter() && !ParentTree.Pin()->IsNodeFiltered(AsShared())
121 Возвращает true
```

<a id="sym-201641"></a>

## FVariantManagerDisplayNode::IsHovered

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 124 · function

```
bool FVariantManagerDisplayNode::IsHovered() const
```

AST · строки 124–131

```
126 Если (ParentTree.IsValid())
128   Возвращает ParentTree.Pin()->GetHoveredNode().Get() == this
130 Возвращает false
```

<a id="sym-201642"></a>

## FVariantManagerDisplayNode::HandleContextMenuRenameNodeExecute

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 133 · function

```
void FVariantManagerDisplayNode::HandleContextMenuRenameNodeExecute()
```

Передаёт управление RenameRequestedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает RenameRequestedEvent.Broadcast()
```

<a id="sym-201643"></a>

## FVariantManagerDisplayNode::HandleContextMenuRenameNodeCanExecute

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.cpp, строка 138 · function

```
bool FVariantManagerDisplayNode::HandleContextMenuRenameNodeCanExecute() const
```

AST · строки 138–141

```
140 Возвращает !IsReadOnly()
```

<a id="sym-201644"></a>

## FVariantManagerDisplayNode::FVariantManagerDisplayNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 40 · prototype

```
FVariantManagerDisplayNode::FVariantManagerDisplayNode(TSharedPtr<FVariantManagerDisplayNode> InParentNode,TWeakPtr<FVariantManagerNodeTree> InParentTree)
```

[Разбор связанной реализации](symbols-0202.md#sym-201624)

<a id="sym-201645"></a>

## FVariantManagerDisplayNode::~FVariantManagerDisplayNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 42 · prototype

```
FVariantManagerDisplayNode::~FVariantManagerDisplayNode()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-201646"></a>

## FVariantManagerDisplayNode::GetType

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 44 · function

```
EVariantManagerNodeType FVariantManagerDisplayNode::GetType() const
```

AST · строки 44–47

```
46 Возвращает EVariantManagerNodeType::Spacer
```

<a id="sym-201647"></a>

## FVariantManagerDisplayNode::IsSelectable

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 49 · function

```
bool FVariantManagerDisplayNode::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–52

```
51 Возвращает false
```

<a id="sym-201648"></a>

## FVariantManagerDisplayNode::IsReadOnly

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 54 · function

```
bool FVariantManagerDisplayNode::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–57

```
56 Возвращает true
```

<a id="sym-201649"></a>

## FVariantManagerDisplayNode::StartRenaming

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 58 · function

```
void FVariantManagerDisplayNode::StartRenaming() const
```

Передаёт управление EditableLabel->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает EditableLabel->EnterEditingMode()
```

<a id="sym-201650"></a>

## FVariantManagerDisplayNode::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 62 · function

```
FText FVariantManagerDisplayNode::GetDisplayName() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FText()
```

<a id="sym-201651"></a>

## FVariantManagerDisplayNode::GetRowStyle

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 67 · prototype

```
const FTableRowStyle * FVariantManagerDisplayNode::GetRowStyle() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201625)

<a id="sym-201652"></a>

## FVariantManagerDisplayNode::GetDisplayNameColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 68 · prototype

```
FSlateColor FVariantManagerDisplayNode::GetDisplayNameColor() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201626)

<a id="sym-201653"></a>

## FVariantManagerDisplayNode::GetDisplayNameToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 69 · prototype

```
FText FVariantManagerDisplayNode::GetDisplayNameToolTipText() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201627)

<a id="sym-201654"></a>

## FVariantManagerDisplayNode::SetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 70 · function

```
void FVariantManagerDisplayNode::SetDisplayName(const FText & NewDisplayName)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-201655"></a>

## FVariantManagerDisplayNode::HandleNodeLabelTextChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 71 · prototype

```
void FVariantManagerDisplayNode::HandleNodeLabelTextChanged(const FText & NewLabel,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0202.md#sym-201628)

<a id="sym-201656"></a>

## FVariantManagerDisplayNode::IsResizable

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 73 · function

```
bool FVariantManagerDisplayNode::IsResizable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-201657"></a>

## FVariantManagerDisplayNode::Resize

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 77 · function

```
void FVariantManagerDisplayNode::Resize(float NewSize)
```

AST · строки 77–80

```
78 Пустое тело функции.
```

<a id="sym-201658"></a>

## FVariantManagerDisplayNode::OnDoubleClick

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 82 · prototype

```
FReply FVariantManagerDisplayNode::OnDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0202.md#sym-201629)

<a id="sym-201659"></a>

## FVariantManagerDisplayNode::GetCustomOutlinerContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 84 · prototype

```
TSharedRef<SWidget> FVariantManagerDisplayNode::GetCustomOutlinerContent(TSharedPtr<SVariantManagerTableRow> InTableRow)
```

[Разбор связанной реализации](symbols-0202.md#sym-201630)

<a id="sym-201660"></a>

## FVariantManagerDisplayNode::GetIconBrush

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 86 · prototype

```
const FSlateBrush * FVariantManagerDisplayNode::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201631)

<a id="sym-201661"></a>

## FVariantManagerDisplayNode::GetIconOverlayBrush

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 87 · prototype

```
const FSlateBrush * FVariantManagerDisplayNode::GetIconOverlayBrush() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201632)

<a id="sym-201662"></a>

## FVariantManagerDisplayNode::GetIconColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 88 · prototype

```
FSlateColor FVariantManagerDisplayNode::GetIconColor() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201633)

<a id="sym-201663"></a>

## FVariantManagerDisplayNode::GetIconToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 89 · prototype

```
FText FVariantManagerDisplayNode::GetIconToolTipText() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201634)

<a id="sym-201664"></a>

## FVariantManagerDisplayNode::GetNodeBorderImage

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 90 · prototype

```
const FSlateBrush * FVariantManagerDisplayNode::GetNodeBorderImage() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201635)

<a id="sym-201665"></a>

## FVariantManagerDisplayNode::BuildContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 91 · prototype

```
void FVariantManagerDisplayNode::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0202.md#sym-201636)

<a id="sym-201666"></a>

## FVariantManagerDisplayNode::GetNumChildren

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 93 · function

```
uint32 FVariantManagerDisplayNode::GetNumChildren() const
```

Возвращает результат ChildNodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает ChildNodes.Num()
```

<a id="sym-201667"></a>

## FVariantManagerDisplayNode::GetChildNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 97 · function

```
const TArray<TSharedRef<FVariantManagerDisplayNode>> & FVariantManagerDisplayNode::GetChildNodes() const
```

Границы Ctags · строки 97–100

```
99 Возвращает ChildNodes
```

<a id="sym-201668"></a>

## FVariantManagerDisplayNode::AddChild

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 101 · function

```
void FVariantManagerDisplayNode::AddChild(TSharedRef<FVariantManagerDisplayNode> NewChild)
```

Передаёт управление ChildNodes.Add с аргументами NewChild. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает ChildNodes.Add(NewChild)
```

<a id="sym-201669"></a>

## FVariantManagerDisplayNode::SortChildNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 107 · function

```
void FVariantManagerDisplayNode::SortChildNodes(const PREDICATE_CLASS & Predicate)
```

AST · строки 107–115

```
109 Вызывает ChildNodes.StableSort(Predicate)
111 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& ChildNode : ChildNodes)
113   Вызывает ChildNode->SortChildNodes(Predicate)
```

<a id="sym-201670"></a>

## FVariantManagerDisplayNode::GetParent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 116 · function

```
TSharedPtr<FVariantManagerDisplayNode> FVariantManagerDisplayNode::GetParent() const
```

Возвращает результат ParentNode.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает ParentNode.Pin()
```

<a id="sym-201671"></a>

## FVariantManagerDisplayNode::SetParent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 120 · function

```
void FVariantManagerDisplayNode::SetParent(TSharedPtr<FVariantManagerDisplayNode> NewParent)
```

Выполняет присваивание ParentNode из NewParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–123

```
122 Записывает в ParentNode значение NewParent
```

<a id="sym-201672"></a>

## FVariantManagerDisplayNode::GetOutermostParent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 124 · function

```
TSharedRef<FVariantManagerDisplayNode> FVariantManagerDisplayNode::GetOutermostParent()
```

AST · строки 124–128

```
126 Объявляет — TSharedPtr<FVariantManagerDisplayNode> Parent = ParentNode.Pin();
127 Возвращает Parent.IsValid() ? Parent->GetOutermostParent() : AsShared()
```

<a id="sym-201673"></a>

## FVariantManagerDisplayNode::GetVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 130 · prototype

```
TWeakPtr<FVariantManager> FVariantManagerDisplayNode::GetVariantManager() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201637)

<a id="sym-201674"></a>

## FVariantManagerDisplayNode::GetParentTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 132 · function

```
TWeakPtr<FVariantManagerNodeTree> FVariantManagerDisplayNode::GetParentTree() const
```

AST · строки 132–135

```
134 Возвращает ParentTree
```

<a id="sym-201675"></a>

## FVariantManagerDisplayNode::SetExpansionState

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 137 · prototype

```
void FVariantManagerDisplayNode::SetExpansionState(bool bInExpanded)
```

[Разбор связанной реализации](symbols-0202.md#sym-201638)

<a id="sym-201676"></a>

## FVariantManagerDisplayNode::IsExpanded

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 138 · prototype

```
bool FVariantManagerDisplayNode::IsExpanded() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201639)

<a id="sym-201677"></a>

## FVariantManagerDisplayNode::IsHidden

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 139 · prototype

```
bool FVariantManagerDisplayNode::IsHidden() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201640)

<a id="sym-201678"></a>

## FVariantManagerDisplayNode::IsHovered

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 140 · prototype

```
bool FVariantManagerDisplayNode::IsHovered() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201641)

<a id="sym-201679"></a>

## FVariantManagerDisplayNode::IsSelected

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 141 · function

```
bool FVariantManagerDisplayNode::IsSelected() const
```

AST · строки 141–144

```
143 Возвращает bSelected
```

<a id="sym-201680"></a>

## FVariantManagerDisplayNode::SetSelected

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 146 · function

```
void FVariantManagerDisplayNode::SetSelected(bool bShouldBeSelected)
```

Выполняет присваивание bSelected из bShouldBeSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в bSelected значение bShouldBeSelected
```

<a id="sym-201681"></a>

## FVariantManagerDisplayNode::GetVirtualTop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 151 · function

```
float FVariantManagerDisplayNode::GetVirtualTop() const
```

AST · строки 151–154

```
153 Возвращает VirtualTop
```

<a id="sym-201682"></a>

## FVariantManagerDisplayNode::GetVirtualBottom

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 155 · function

```
float FVariantManagerDisplayNode::GetVirtualBottom() const
```

AST · строки 155–158

```
157 Возвращает VirtualBottom
```

<a id="sym-201683"></a>

## FVariantManagerDisplayNode::DECLARE_EVENT

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 160 · prototype

```
FVariantManagerDisplayNode::DECLARE_EVENT(FVariantManagerDisplayNode,FRequestRenameEvent)
```

Явное объявление · строки 160–160

```
Объявляет событие. Аргументы объявления — (FVariantManagerDisplayNode,FRequestRenameEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-201684"></a>

## FVariantManagerDisplayNode::OnRenameRequested

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 161 · function

```
FRequestRenameEvent & FVariantManagerDisplayNode::OnRenameRequested()
```

Границы Ctags · строки 161–161

```
161 Возвращает RenameRequestedEvent
```

<a id="sym-201685"></a>

## FVariantManagerDisplayNode::CanDrag

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 163 · function

```
bool FVariantManagerDisplayNode::CanDrag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–166

```
165 Возвращает false
```

<a id="sym-201686"></a>

## FVariantManagerDisplayNode::CanDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 167 · function

```
TOptional<EItemDropZone> FVariantManagerDisplayNode::CanDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone) const
```

AST · строки 167–170

```
169 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-201687"></a>

## FVariantManagerDisplayNode::Drop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 171 · function

```
void FVariantManagerDisplayNode::Drop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone)
```

AST · строки 171–173

```
172 Пустое тело функции.
```

<a id="sym-201688"></a>

## FVariantManagerDisplayNode::HandleContextMenuRenameNodeExecute

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 178 · prototype

```
void FVariantManagerDisplayNode::HandleContextMenuRenameNodeExecute()
```

[Разбор связанной реализации](symbols-0202.md#sym-201642)

Комментарий исходника

```
Callback for executing a "Rename Node" context menu action.
```

<a id="sym-201689"></a>

## FVariantManagerDisplayNode::HandleContextMenuRenameNodeCanExecute

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerDisplayNode.h, строка 181 · prototype

```
bool FVariantManagerDisplayNode::HandleContextMenuRenameNodeCanExecute() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201643)

Комментарий исходника

```
Callback for determining whether a "Rename Node" context menu action can execute.
```

<a id="sym-201690"></a>

## FVariantManagerEnumPropertyNode::FVariantManagerEnumPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerEnumPropertyNode.cpp, строка 16 · function

```
FVariantManagerEnumPropertyNode::FVariantManagerEnumPropertyNode(TArray<UPropertyValue * > InPropertyValues,TWeakPtr<FVariantManager> InVariantManager)
```

AST · строки 16–19

```
17 Инициализирует — : FVariantManagerPropertyNode(InPropertyValues, InVariantManager)
18 Пустое тело функции.
```

<a id="sym-201691"></a>

## FVariantManagerEnumPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerEnumPropertyNode.cpp, строка 21 · function

```
TSharedPtr<SWidget> FVariantManagerEnumPropertyNode::GetPropertyValueWidget()
```

AST · строки 21–107

```
23 Если (PropertyValues.Num() < 1)
25   Вызывает UE_LOGF(LogVariantManager, Error, "PropertyNode has no UPropertyValues!")
26   Возвращает SNew(SBox)
30 Объявляет — UPropertyValue* FirstPropertyValue = PropertyValues[0].Get();
31 Объявляет — uint32 FirstPropHash = FirstPropertyValue->GetPropertyPathHash();
32 Перебор — for (TWeakObjectPtr<UPropertyValue> PropertyValue : PropertyValues)
34   Если (!PropertyValue.IsValid())
36     Вызывает UE_LOGF(LogVariantManager, Error, "PropertyValue was invalid!")
37     Возвращает SNew(SBox)
40   Если (PropertyValue.Get()->GetPropertyPathHash() != FirstPropHash)
42     Вызывает UE_LOGF(LogVariantManager, Error, "A PropertyNode's PropertyValue array describes properties with different paths!")
43     Возвращает SNew(SBox)
48 Объявляет — bool bAtLeastOneResolved = false;
49 Перебор — for (TWeakObjectPtr<UPropertyValue> WeakPropertyValue : PropertyValues)
51   Объявляет — UPropertyValue* PropValRaw = WeakPropertyValue.Get();
52   Если (PropValRaw->Resolve())
54     Если (!PropValRaw->HasRecordedData())
56       Вызывает PropValRaw->RecordDataFromResolvedObject()
59     Записывает в bAtLeastOneResolved значение true
62 Если (!bAtLeastOneResolved)
64   Возвращает GetFailedToResolveWidget(FirstPropertyValue)
68 Объявляет — bool bSameValue = true;
69 Объявляет — const TArray<uint8>& FirstRecordedData = FirstPropertyValue->GetRecordedData();
70 Перебор — for (TWeakObjectPtr<UPropertyValue> WeakPropertyValue : PropertyValues)
72   Объявляет — const TArray<uint8>& RecordedData = WeakPropertyValue.Get()->GetRecordedData();
74   Если (RecordedData != FirstRecordedData)
76     Записывает в bSameValue значение false
77     Выходит из ближайшего цикла или switch — break;
81 Вызывает UpdateComboboxStrings()
83 Вызывает SAssignNew(Combobox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&EnumDisplayTexts) .OnGenerateWidget_Lambda([bSameValue](TSharedPtr<FString> Item) { return SNew(STextBlock).Text(FText::FromString(*Item)); }) .Content() [ SNew(STextBlock) .Text(this, &FVariantManagerEnumPropertyNode::GetRecordedEnumDisplayText, bSameValue) ] .OnSelectionChanged(this, &FVariantManagerEnumPropertyNode::OnComboboxSelectionChanged)
96 Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(3.0f, 0.0f, 3.0f, 0.0f)) [ SNew(SBox) .HeightOverride(21) .Padding(0) [ Combobox.ToSharedRef() ] ]
```

<a id="sym-201692"></a>

## FVariantManagerEnumPropertyNode::GetPropertyValueWidget::__anon083dc74d0102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerEnumPropertyNode.cpp, строка 86 · function

```
FVariantManagerEnumPropertyNode::GetPropertyValueWidget::__anon083dc74d0102(TSharedPtr<FString> Item)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [bSameValue]
87 Возвращает SNew(STextBlock).Text(FText::FromString(*Item))
```

<a id="sym-201693"></a>

## FVariantManagerEnumPropertyNode::OnComboboxSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerEnumPropertyNode.cpp, строка 109 · function

```
void FVariantManagerEnumPropertyNode::OnComboboxSelectionChanged(TSharedPtr<FString> NewItem,ESelectInfo::Type SelectType)
```

AST · строки 109–143

```
111 Если (!Combobox.IsValid() || !NewItem.IsValid() || PropertyValues.Num() < 1)
113   Завершает вызов без значения
116 Объявляет — TWeakObjectPtr<UPropertyValue> PropertyValue = PropertyValues[0];
117 Если (!PropertyValue.IsValid())
119   Завершает вызов без значения
122 Объявляет — int32 ComboboxItemIndex = EnumDisplayTexts.Find(NewItem);
123 Если (ComboboxItemIndex == INDEX_NONE)
125   Вызывает UE_LOGF(LogVariantManager, Warning, "FVariantManagerEnumPropertyNode::OnComboboxSelectionChanged: Invalid Combobox selection: %ls", **NewItem)
126   Завершает вызов без значения
129 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("PropertyNodeUpdateRecordedData", "Edit captured property '{0}'"), FText::FromName(PropertyValue->GetPropertyName())));
133 Объявляет — int32 EnumIndex = EnumIndices[ComboboxItemIndex];
134 Перебор — for (TWeakObjectPtr<UPropertyValue> WeakPropertyValue : PropertyValues)
136   Если (WeakPropertyValue.IsValid())
138     Вызывает WeakPropertyValue.Get()->SetRecordedDataFromEnumIndex(EnumIndex)
142 Вызывает GetVariantManager().Pin()->GetVariantManagerWidget()->RefreshPropertyList()
```

<a id="sym-201694"></a>

## FVariantManagerEnumPropertyNode::GetRecordedEnumDisplayText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerEnumPropertyNode.cpp, строка 145 · function

```
FText FVariantManagerEnumPropertyNode::GetRecordedEnumDisplayText(bool bSameValue) const
```

AST · строки 145–173

```
147 Если (!bSameValue)
149   Возвращает LOCTEXT("MultipleValuesLabel", "Multiple Values")
157 Если (PropertyValues.Num() >= 1)
159   Объявляет — UPropertyValue* FirstPropertyValue = PropertyValues[0].Get();
161   Если (UEnum* Enum = FirstPropertyValue->GetEnumPropertyEnum())
163     Объявляет — int32 EnumIndex = FirstPropertyValue->GetRecordedDataAsEnumIndex();
164     Объявляет — FText EnumDisplayNameText = Enum->GetDisplayNameTextByIndex(EnumIndex);
165     Если (!EnumDisplayNameText.IsEmpty())
167       Возвращает EnumDisplayNameText
172 Возвращает FText()
```

<a id="sym-201695"></a>

## FVariantManagerEnumPropertyNode::UpdateComboboxStrings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerEnumPropertyNode.cpp, строка 175 · function

```
void FVariantManagerEnumPropertyNode::UpdateComboboxStrings()
```

AST · строки 175–233

```
177 Если (PropertyValues.Num() < 1)
179   Завершает вызов без значения
182 Объявляет — TWeakObjectPtr<UPropertyValue> WeakProp = PropertyValues[0];
183 Если (!WeakProp.IsValid())
185   Завершает вызов без значения
188 Объявляет — UPropertyValue* PropertyValue = WeakProp.Get();
189 Объявляет — UEnum* Enum = PropertyValue->GetEnumPropertyEnum();
190 Если (!Enum)
192   Завершает вызов без значения
195 Объявляет — TArray<FName> AllowedPropertyEnums = PropertyValue->GetValidEnumsFromPropertyOverride();
198 Объявляет — FString DocLink = PropertyValue->GetEnumDocumentationLink();
200 Вызывает EnumDisplayTexts.Empty()
201 Вызывает EnumRichToolTips.Empty()
202 Вызывает EnumIndices.Empty()
205 Цикл — for(int32 EnumIndex = 0; EnumIndex < Enum->NumEnums() - 1; ++EnumIndex)
207   Объявляет — bool bShouldBeHidden = Enum->HasMetaData(TEXT("Hidden"), EnumIndex) || Enum->HasMetaData(TEXT("Spacer"), EnumIndex);
208   Если (!bShouldBeHidden && AllowedPropertyEnums.Num() != 0)
210     Записывает в bShouldBeHidden значение AllowedPropertyEnums.Find(Enum->GetNameByIndex(EnumIndex)) == INDEX_NONE
213   Если ( !bShouldBeHidden )
216     Объявляет — FString EnumName = Enum->GetNameStringByIndex(EnumIndex);
217     Объявляет — FString EnumDisplayName = Enum->GetDisplayNameTextByIndex(EnumIndex).ToString();
219     Если (EnumDisplayName.Len() == 0)
221       Записывает в EnumDisplayName значение MoveTemp(EnumName)
224     Вызывает EnumIndices.Add(EnumIndex)
226     Объявляет — TSharedPtr<FString> EnumStr(new FString(EnumDisplayName));
227     Вызывает EnumDisplayTexts.Add(EnumStr)
229     Объявляет — FText EnumValueToolTip = Enum->GetToolTipTextByIndex(EnumIndex);
230     Вызывает EnumRichToolTips.Add(IDocumentation::Get()->CreateToolTip(MoveTemp(EnumValueToolTip), nullptr, DocLink, MoveTemp(EnumName)))
```

<a id="sym-201696"></a>

## FVariantManagerEnumPropertyNode::FVariantManagerEnumPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerEnumPropertyNode.h, строка 14 · prototype

```
FVariantManagerEnumPropertyNode::FVariantManagerEnumPropertyNode(TArray<UPropertyValue * > InPropertyValues,TWeakPtr<FVariantManager> InVariantManager)
```

[Разбор связанной реализации](symbols-0202.md#sym-201690)

<a id="sym-201697"></a>

## FVariantManagerEnumPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerEnumPropertyNode.h, строка 17 · prototype

```
TSharedPtr<SWidget> FVariantManagerEnumPropertyNode::GetPropertyValueWidget()
```

[Разбор связанной реализации](symbols-0202.md#sym-201691)

<a id="sym-201698"></a>

## FVariantManagerEnumPropertyNode::OnComboboxSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerEnumPropertyNode.h, строка 20 · prototype

```
void FVariantManagerEnumPropertyNode::OnComboboxSelectionChanged(TSharedPtr<FString> NewItem,ESelectInfo::Type SelectType)
```

[Разбор связанной реализации](symbols-0202.md#sym-201693)

<a id="sym-201699"></a>

## FVariantManagerEnumPropertyNode::GetRecordedEnumDisplayText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerEnumPropertyNode.h, строка 21 · prototype

```
FText FVariantManagerEnumPropertyNode::GetRecordedEnumDisplayText(bool bSameValue) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201694)

<a id="sym-201700"></a>

## FVariantManagerEnumPropertyNode::UpdateComboboxStrings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerEnumPropertyNode.h, строка 22 · prototype

```
void FVariantManagerEnumPropertyNode::UpdateComboboxStrings()
```

[Разбор связанной реализации](symbols-0202.md#sym-201695)

<a id="sym-201701"></a>

## FVariantManagerFunctionPropertyNode::FVariantManagerFunctionPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 30 · function

```
FVariantManagerFunctionPropertyNode::FVariantManagerFunctionPropertyNode(TWeakObjectPtr<UVariantObjectBinding> InObjectBinding,FFunctionCaller & InCaller,TWeakPtr<FVariantManager> InVariantManager)
```

AST · строки 30–35

```
31 Инициализирует — : FVariantManagerPropertyNode(TArray<UPropertyValue*>(), InVariantManager) , ObjectBinding(InObjectBinding) , FunctionCaller(InCaller)
34 Пустое тело функции.
```

<a id="sym-201702"></a>

## FVariantManagerFunctionPropertyNode::GetType

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 37 · function

```
EVariantManagerNodeType FVariantManagerFunctionPropertyNode::GetType() const
```

AST · строки 37–40

```
39 Возвращает EVariantManagerNodeType::Function
```

<a id="sym-201703"></a>

## FVariantManagerFunctionPropertyNode::BuildContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 42 · function

```
void FVariantManagerFunctionPropertyNode::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 42–62

```
44 Вызывает MenuBuilder.BeginSection(TEXT("FunctionCaller"), LOCTEXT("FunctionCallerText", "Function Caller"))
45 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().CallFunction)
46 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().RemoveFunction)
48 Если (UE::VariantManager::Get_CVar_VariantManager_FunctionArgumentsUI().GetValueOnGameThread())
50   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CallerArguments_Text", "Edit Arguments..."), LOCTEXT("CallerArguments_Tooltip", "Modifies arguments that are to be passed to function caller"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icon.Details"), FUIAction( FExecuteAction::CreateSP(this, &FVariantManagerFunctionPropertyNode::OnEditArguments), FCanExecuteAction::CreateLambda([this]() { return FunctionCaller.CanHaveArguments(); }) ) )
61 Вызывает MenuBuilder.EndSection()
```

<a id="sym-201704"></a>

## FVariantManagerFunctionPropertyNode::BuildContextMenu::__anonad310fde0102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 56 · function

```
FVariantManagerFunctionPropertyNode::BuildContextMenu::__anonad310fde0102()
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [this]
56 Возвращает FunctionCaller.CanHaveArguments()
```

<a id="sym-201705"></a>

## FVariantManagerFunctionPropertyNode::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 64 · function

```
FText FVariantManagerFunctionPropertyNode::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "NodeDisplayName", "Function caller". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает LOCTEXT("NodeDisplayName", "Function caller")
```

<a id="sym-201706"></a>

## FVariantManagerFunctionPropertyNode::GetDisplayNameToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 69 · function

```
FText FVariantManagerFunctionPropertyNode::GetDisplayNameToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeToolTipText", "Reference to one of the functions of the parent LevelVariantSets' FunctionDirector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает LOCTEXT("NodeToolTipText", "Reference to one of the functions of the parent LevelVariantSets' FunctionDirector")
```

<a id="sym-201707"></a>

## FVariantManagerFunctionPropertyNode::GetObjectBinding

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 74 · function

```
TWeakObjectPtr<UVariantObjectBinding> FVariantManagerFunctionPropertyNode::GetObjectBinding() const
```

AST · строки 74–77

```
76 Возвращает ObjectBinding
```

<a id="sym-201708"></a>

## FVariantManagerFunctionPropertyNode::GetFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 79 · function

```
FFunctionCaller & FVariantManagerFunctionPropertyNode::GetFunctionCaller() const
```

Границы Ctags · строки 79–82

```
81 Возвращает FunctionCaller
```

<a id="sym-201709"></a>

## FVariantManagerFunctionPropertyNode::GetDisplayOrder

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 84 · function

```
uint32 FVariantManagerFunctionPropertyNode::GetDisplayOrder() const
```

Возвращает результат FunctionCaller.GetDisplayOrder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FunctionCaller.GetDisplayOrder()
```

<a id="sym-201710"></a>

## FVariantManagerFunctionPropertyNode::SetDisplayOrder

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 89 · function

```
void FVariantManagerFunctionPropertyNode::SetDisplayOrder(uint32 InDisplayOrder)
```

Передаёт управление FunctionCaller.SetDisplayOrder с аргументами InDisplayOrder. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает FunctionCaller.SetDisplayOrder(InDisplayOrder)
```

<a id="sym-201711"></a>

## FVariantManagerFunctionPropertyNode::SetBindingTargetFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 94 · function

```
void FVariantManagerFunctionPropertyNode::SetBindingTargetFunction(UK2Node_FunctionEntry * NewFunctionEntry)
```

AST · строки 94–104

```
96 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetFunctionCallerFunction", "Set a new function to be called by a FunctionCaller"));
98 Если (ObjectBinding.IsValid())
100   Вызывает ObjectBinding->Modify()
103 Вызывает FunctionCaller.SetFunctionEntry(NewFunctionEntry)
```

<a id="sym-201712"></a>

## FVariantManagerFunctionPropertyNode::CreateDirectorFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 106 · function

```
void FVariantManagerFunctionPropertyNode::CreateDirectorFunction(ULevelVariantSets * InLevelVariantSets,UClass * PinClassType)
```

AST · строки 106–118

```
108 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = GetVariantManager().Pin();
109 Если (PinnedVariantManager.IsValid())
111   Объявляет — const bool bCreateWithArguments = UE::VariantManager::Get_CVar_VariantManager_FunctionArgumentsUI().GetValueOnAnyThread();
113   Объявляет — UK2Node_FunctionEntry* NewFunctionEntry = PinnedVariantManager->CreateDirectorFunction(InLevelVariantSets, FName(), PinClassType, bCreateWithArguments);
114   Вызывает SetBindingTargetFunction(NewFunctionEntry)
116   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewFunctionEntry, false)
```

<a id="sym-201713"></a>

## FVariantManagerFunctionPropertyNode::CreateDirectorFunctionFromFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 120 · function

```
void FVariantManagerFunctionPropertyNode::CreateDirectorFunctionFromFunction(UFunction * QuickBindFunction,UClass * PinClassType)
```

AST · строки 120–132

```
122 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = GetVariantManager().Pin();
123 Если (PinnedVariantManager.IsValid())
125   Объявляет — const bool bCreateWithArguments = UE::VariantManager::Get_CVar_VariantManager_FunctionArgumentsUI().GetValueOnAnyThread();
127   Объявляет — UK2Node_FunctionEntry* NewFunctionEntry = PinnedVariantManager->CreateDirectorFunctionFromFunction(QuickBindFunction, PinClassType, bCreateWithArguments);
128   Вызывает SetBindingTargetFunction(NewFunctionEntry)
130   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewFunctionEntry, false)
```

<a id="sym-201714"></a>

## FVariantManagerFunctionPropertyNode::NavigateToDefinition

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 134 · function

```
void FVariantManagerFunctionPropertyNode::NavigateToDefinition()
```

AST · строки 134–158

```
136 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = GetVariantManager().Pin();
137 Если (!PinnedVariantManager.IsValid())
139   Завершает вызов без значения
142 Если (ULevelVariantSets* LVS = PinnedVariantManager->GetCurrentLevelVariantSets())
144   Если (UK2Node_FunctionEntry* EntryPoint = FunctionCaller.GetFunctionEntry())
146     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(EntryPoint, false)
148   Иначе
151     Объявляет — TSharedPtr<IBlueprintEditor> BlueprintEditor = FKismetEditorUtilities::GetIBlueprintEditorForObject(LVS->GetDirectorGeneratedBlueprint(), true);
152     Если (BlueprintEditor.IsValid())
154       Вызывает BlueprintEditor->FocusWindow()
```

<a id="sym-201715"></a>

## FVariantManagerFunctionPropertyNode::GetMenuContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 160 · function

```
TSharedRef<SWidget> FVariantManagerFunctionPropertyNode::GetMenuContent()
```

AST · строки 160–318

```
162 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = GetVariantManager().Pin();
163 Если (!PinnedVariantManager.IsValid())
165   Возвращает SNullWidget::NullWidget
168 Объявляет — ULevelVariantSets* LVS = PinnedVariantManager->GetCurrentLevelVariantSets();
170 Если (LVS == nullptr)
172   Возвращает SNullWidget::NullWidget
175 Объявляет — UVariantObjectBinding* Binding = GetObjectBinding().Get();
176 Объявляет — UClass* BoundObjectClass = nullptr;
177 Если (Binding)
179   Объявляет — UObject* BoundObject = GetValid(Binding->GetObject());
180   Если (BoundObject && !BoundObject->IsUnreachable())
182     Записывает в BoundObjectClass значение BoundObject->GetClass()
186 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, true);
188 Если (BoundObjectClass)
190   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateNewFunctionText", "Create New Function"), LOCTEXT("CreateNewFunctionTooltip", "Creates a new function in this FunctionDirector."), FSlateIcon(FVariantManagerStyle::GetAppStyleSetName(), "VariantManager.AddFunction"), FUIAction( FExecuteAction::CreateSP(this, &FVariantManagerFunctionPropertyNode::CreateDirectorFunction, LVS, BoundObjectClass) ) )
199   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("CreateQuickBinding_Text", "Create Quick Binding"), LOCTEXT("CreateQuickBinding_Tooltip", "Shows a list of functions on this object binding that can be bound directly to this event"), FNewMenuDelegate::CreateSP(this, &FVariantManagerFunctionPropertyNode::PopulateQuickBindSubMenu, BoundObjectClass), false /* bInOpenSubMenuOnClick */, FSlateIcon(FVariantManagerStyle::GetAppStyleSetName(), "VariantManager.AddBinding"), true /* bInShouldCloseWindowAfterMenuSelection */ )
209 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearCaller_Text", "Clear"), LOCTEXT("ClearCaller_Tooltip", "Unbinds the current function from this function caller"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction( FExecuteAction::CreateSP(this, &FVariantManagerFunctionPropertyNode::SetBindingTargetFunction, (UK2Node_FunctionEntry*)nullptr) ) )
218 Объявляет — UBlueprint* DirectorBP = GetValid(Cast<UBlueprint>(LVS->GetDirectorGeneratedBlueprint()));
219 Если (BoundObjectClass && DirectorBP && !DirectorBP->IsUnreachable())
221   Объявляет — FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Function_16x");
223   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ExistingFunctionCallers", "Existing functions"))
225   Объявляет — UK2Node_FunctionEntry* SelectedFunction = FunctionCaller.GetFunctionEntry();
226   Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
227   Перебор — for (UEdGraph* FunctionGraph : DirectorBP->FunctionGraphs)
229     Вызывает EntryNodes.Reset()
230     Вызывает FunctionGraph->GetNodesOfClass<UK2Node_FunctionEntry>(EntryNodes)
232     Объявляет — bool bRightTargetType = false;
233     Объявляет — FText TooltipText;
234     Объявляет — UK2Node_FunctionEntry* ThisFunc = nullptr;
236     Если (EntryNodes.Num() == 1)
238       Записывает в ThisFunc значение EntryNodes[0]
240       Если (FunctionCaller.IsValidFunction(ThisFunc))
242         Если (ThisFunc->UserDefinedPins.Num() == 0)
244           Записывает в bRightTargetType значение true
245           Записывает в TooltipText значение LOCTEXT("ValidNoInputTooltip", "Valid function with no input pins")
247         Иначе
249           Объявляет — TSharedPtr<FUserPinInfo>& PinInfo = ThisFunc->UserDefinedPins[0];
250           Объявляет — FEdGraphPinType& Type = PinInfo->PinType;
251           Объявляет — UClass* PinClass = Cast<UClass>(Type.PinSubCategoryObject.Get());
253           Если (PinClass)
256             Если (BoundObjectClass->IsChildOf(PinClass))
258               Записывает в bRightTargetType значение true
259               Записывает в TooltipText значение ThisFunc->GetTooltipText()
261             Иначе
263               Записывает в TooltipText значение FText::Format( LOCTEXT("WrongPinTypeTooltipWithClass", "Input pin '{0}' of type '{1}' must be a reference\nto an object of a class parent to '{2}'"), FText::FromName(PinInfo->PinName), FText::FromString(PinClass->GetName()), FText::FromString(BoundObjectClass->GetName()))
270           Иначе
272             Записывает в TooltipText значение FText::Format( LOCTEXT("WrongPinTypeTooltip", "Input pin '{0}' is of an invalid class type!"), FText::FromName(PinInfo->PinName))
278       Иначе
280         Если (UE::VariantManager::Get_CVar_VariantManager_FunctionArgumentsUI().GetValueOnAnyThread())
282           Записывает в TooltipText значение LOCTEXT("InvalidTooltipFunctionArguments", "Function must be valid and have either: \n - Zero input pins;\n - One input pin (with type matching the bound actor's class);\n - Two input pins (with types: the bound actor's class, arguments as map of Name to String);\n - 4 input pins (with types: the bound actor's class, Level Variant Sets, Variant Set and Variant)\n - 5 input pins (with types: the bound actor's class, Level Variant Sets, Variant Set, Variant and arguments as map of Name to String)")
284         Иначе
286           Записывает в TooltipText значение LOCTEXT("InvalidTooltip", "Function must be valid and have either: \n - Zero input pins;\n - One input pin (with type matching the bound actor's class);\n - 4 input pins (with types: the bound actor's class, Level Variant Sets, Variant Set and Variant)")
290     Иначе
292       Записывает в TooltipText значение LOCTEXT("InvalidEntryNodeTooltip", "Cannot call a function with more or less than one entry node!")
295     Вызывает MenuBuilder.AddMenuEntry( FunctionCaller.CanHaveArguments(ThisFunc) ? FText::FormatOrdered(LOCTEXT("FunctionWithArguments", "{0} (...)"), FText::FromString(FunctionGraph->GetName())) : FText::FromString(FunctionGraph->GetName()), TooltipText, Icon, FUIAction( FExecuteAction::CreateSP(this, &FVariantManagerFunctionPropertyNode::SetBindingTargetFunction, ThisFunc), FCanExecuteAction::CreateLambda([bRightTargetType]{ return bRightTargetType; }), FIsActionChecked::CreateLambda([SelectedFunction, ThisFunc]() { return ThisFunc == SelectedFunction; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
314   Вызывает MenuBuilder.EndSection()
317 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-201716"></a>

## FVariantManagerFunctionPropertyNode::GetMenuContent::__anonad310fde0202

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 303 · function

```
FVariantManagerFunctionPropertyNode::GetMenuContent::__anonad310fde0202
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [bRightTargetType]
303 Возвращает bRightTargetType
```

<a id="sym-201717"></a>

## FVariantManagerFunctionPropertyNode::GetMenuContent::__anonad310fde0302

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 305 · function

```
FVariantManagerFunctionPropertyNode::GetMenuContent::__anonad310fde0302()
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [SelectedFunction, ThisFunc]
306 Возвращает ThisFunc == SelectedFunction
```

<a id="sym-201718"></a>

## FVariantManagerFunctionPropertyNode::PopulateQuickBindSubMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 320 · function

```
void FVariantManagerFunctionPropertyNode::PopulateQuickBindSubMenu(FMenuBuilder & MenuBuilder,UClass * TemplateClass)
```

AST · строки 320–392

```
322 Объявляет — FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Function_16x");
324 Объявляет — TArray<UFunction*> Functions;
327 Объявляет — TSharedRef<SBox> Box = SNew(SBox) .HeightOverride(500.0f) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f));
331 Объявляет — FMenuBuilder ListMenuBuilder = FMenuBuilder(true, nullptr, nullptr, false);
333 Объявляет — UClass* SuperClass = TemplateClass;
334 Цикл с условием — while (SuperClass)
336   Вызывает ListMenuBuilder.BeginSection(NAME_None, SuperClass->GetDisplayNameText())
338   Вызывает Functions.Reset()
339   Перебор — for (UFunction* Function : TFieldRange<UFunction>(SuperClass, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::ExcludeDeprecated))
341     Если (Function->HasAllFunctionFlags(FUNC_BlueprintCallable|FUNC_Public))
343       Вызывает Functions.Add(Function)
347   Вызывает Algo::SortBy(Functions, &UFunction::GetFName, FNameLexicalLess())
349   Перебор — for (UFunction* Function : Functions)
351     Вызывает ListMenuBuilder.AddMenuEntry( FText::FromName(Function->GetFName()), FText(), Icon, FUIAction( FExecuteAction::CreateSP(this, &FVariantManagerFunctionPropertyNode::CreateDirectorFunctionFromFunction, Function, TemplateClass) ) )
361   Вызывает ListMenuBuilder.EndSection()
363   Записывает в SuperClass значение SuperClass->GetSuperClass()
371 Объявляет — TSharedRef<SWidget> ResultWidget = ListMenuBuilder.MakeWidget();
372 Объявляет — FName Type = ResultWidget->GetType();
373 Если (Type == FName(TEXT("SMultiBoxWidget")))
375   Объявляет — TSharedRef<SMultiBoxWidget> MultiBox = StaticCastSharedRef<SMultiBoxWidget>(ResultWidget);
376   Объявляет — FChildren* Children = MultiBox->GetChildren();
377   Цикл — for (int32 Index = 0; Index < Children->Num(); Index++)
379     Объявляет — TSharedRef<SWidget> ChildWidget = Children->GetChildAt(Index);
380     Объявляет — FName ChildType = ChildWidget->GetType();
382     Если (ChildType == FName(TEXT("SBorder")))
384       Объявляет — TSharedRef<SBorder> BorderChild = StaticCastSharedRef<SBorder>(ChildWidget);
385       Вызывает BorderChild->SetBorderBackgroundColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
390 Вызывает Box->SetContent(ResultWidget)
391 Вызывает MenuBuilder.AddWidget(Box, FText(), true)
```

<a id="sym-201719"></a>

## FVariantManagerFunctionPropertyNode::GetFunctionIcon

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 394 · function

```
const FSlateBrush * FVariantManagerFunctionPropertyNode::GetFunctionIcon() const
```

AST · строки 394–402

```
396 Если (FunctionCaller.IsValidFunction(FunctionCaller.GetFunctionEntry()))
398   Возвращает FAppStyle::GetBrush("GraphEditor.Function_16x")
401 Возвращает FAppStyle::GetBrush("Sequencer.UnboundEvent")
```

<a id="sym-201720"></a>

## FVariantManagerFunctionPropertyNode::ResetMultipleValuesToDefault

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 404 · function

```
FReply FVariantManagerFunctionPropertyNode::ResetMultipleValuesToDefault()
```

AST · строки 404–408

```
406 Вызывает SetBindingTargetFunction(nullptr)
407 Возвращает FReply::Handled()
```

<a id="sym-201721"></a>

## FVariantManagerFunctionPropertyNode::PropertiesHaveSameValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 410 · function

```
bool FVariantManagerFunctionPropertyNode::PropertiesHaveSameValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 410–413

```
412 Возвращает true
```

<a id="sym-201722"></a>

## FVariantManagerFunctionPropertyNode::PropertiesHaveDefaultValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 415 · function

```
bool FVariantManagerFunctionPropertyNode::PropertiesHaveDefaultValue() const
```

AST · строки 415–418

```
417 Возвращает FunctionCaller.GetFunctionEntry() == nullptr
```

<a id="sym-201723"></a>

## FVariantManagerFunctionPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 420 · function

```
TSharedPtr<SWidget> FVariantManagerFunctionPropertyNode::GetPropertyValueWidget()
```

AST · строки 420–528

```
422 Объявляет — const bool bFunctionArgumentsUI = UE::VariantManager::Get_CVar_VariantManager_FunctionArgumentsUI().GetValueOnAnyThread();
426 Объявляет — TSharedRef<SWidget> BrowseButton = bFunctionArgumentsUI ? PropertyCustomizationHelpers::MakeEditButton(FSimpleDelegate::CreateSP(this, &FVariantManagerFunctionPropertyNode::NavigateToDefinition), LOCTEXT("EditFunction_Tip", "Edit this function")) : PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate::CreateSP(this, &FVariantManagerFunctionPropertyNode::NavigateToDefinition), LOCTEXT("NavigateToDefinition_Tip", "Navigate to this function's definition"));
429 Объявляет — TSharedRef<SButton> BrowseButtonAsButton = StaticCastSharedRef<SButton>(BrowseButton);
430 Вызывает BrowseButtonAsButton->SetForegroundColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
432 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
436 Объявляет — TSharedPtr<SWidget> Box = SNew(SBox) .MinDesiredWidth(200.f) .Padding(FMargin(4.0f, 3.0f, 0.0f, 2.0f)) [ SAssignNew(HorizontalBox, SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SComboButton) .ButtonStyle( FAppStyle::Get(), "PropertyEditor.AssetComboStyle" ) .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OnGetMenuContent(this, &FVariantManagerFunctionPropertyNode::GetMenuContent) .CollapseMenuOnParentFocus(true) .ContentPadding(FMargin(4.f, 0.f)) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(this, &FVariantManagerFunctionPropertyNode::GetFunctionIcon) ] + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("PropertyEditor.AssetClass")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this]() { return FText::FromName(FunctionCaller.FunctionName); }) ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(7.0f, 0.0f, 6.0f, 0.0f)) [ BrowseButtonAsButton ] ];
487 Если (bFunctionArgumentsUI)
489   Если (this->FunctionCaller.CanHaveArguments())
491     Если (const UGraphEditorSettings* EditorSettings = GetDefault<UGraphEditorSettings>())
493       Операция — HorizontalBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(7.0f, 0.0f, 6.0f, 0.0f)) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .ToolTipText(this, &FVariantManagerFunctionPropertyNode::GetFunctionArgumentsTooltipText) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked_Lambda([this]() { OnEditArguments(); return FReply::Handled(); }) .ContentPadding(0.0f) .IsFocusable(true) [ SNew(SLayeredImage, TAttribute<const FSlateBrush*>(FAppStyle::GetBrush(TEXT("Kismet.VariableList.MapValueTypeIcon"))), FSlateColor::UseSubduedForeground()) .Image(FAppStyle::GetBrush(TEXT("Kismet.VariableList.MapKeyTypeIcon"))) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
527 Возвращает Box
```

<a id="sym-201724"></a>

## FVariantManagerFunctionPropertyNode::GetPropertyValueWidget::__anonad310fde0402

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 471 · function

```
FVariantManagerFunctionPropertyNode::GetPropertyValueWidget::__anonad310fde0402()
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [this]
472 Возвращает FText::FromName(FunctionCaller.FunctionName)
```

<a id="sym-201725"></a>

## FVariantManagerFunctionPropertyNode::GetPropertyValueWidget::__anonad310fde0502

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 508 · function

```
FVariantManagerFunctionPropertyNode::GetPropertyValueWidget::__anonad310fde0502()
```

Лямбда AST · строки 508–511

```
507 Захват лямбды — [this]
509 Вызывает OnEditArguments()
510 Возвращает FReply::Handled()
```

<a id="sym-201726"></a>

## FVariantManagerFunctionPropertyNode::OnEditArguments

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 530 · function

```
void FVariantManagerFunctionPropertyNode::OnEditArguments()
```

AST · строки 530–560

```
532 Объявляет — TSharedPtr<SEditFunctionCallerArgumentsDialog> Dialog = SEditFunctionCallerArgumentsDialog::OpenDialogAsModalWindow( FunctionCaller.FunctionName, FunctionCaller.FunctionArguments);
537 Если (Dialog->GetUserAccepted())
539   Объявляет — const TMap<FName, FString> FunctionArguments = Dialog->GetFunctionArguments();
541   Если (TStrongObjectPtr<UVariantObjectBinding> VariantObjectBinding = GetObjectBinding().Pin())
543     Объявляет — TArray<FFunctionCaller>& FunctionCallers = VariantObjectBinding->GetFunctionCallers();
545     Если (FFunctionCaller* Found = FunctionCallers.FindByPredicate([FunctionName=FunctionCaller.FunctionName](const FFunctionCaller& Element) { return Element.FunctionName == FunctionName; }))
550       Объявляет — FScopedTransaction EditFunctionArguments( *FunctionCaller.FunctionName.ToString(), LOCTEXT("EditFunctionCallerArgumentsTransaction", "Edit Function Caller Arguments"), VariantObjectBinding.Get());
555       Вызывает VariantObjectBinding->Modify()
556       Записывает в Found->FunctionArguments значение FunctionArguments
```

<a id="sym-201727"></a>

## FVariantManagerFunctionPropertyNode::OnEditArguments::__anonad310fde0602

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 546 · function

```
FVariantManagerFunctionPropertyNode::OnEditArguments::__anonad310fde0602(const FFunctionCaller& Element)
```

Лямбда AST · строки 546–548

```
545 Захват лямбды — [FunctionName=FunctionCaller.FunctionName]
547 Возвращает Element.FunctionName == FunctionName
```

<a id="sym-201728"></a>

## FVariantManagerFunctionPropertyNode::GetFunctionArgumentsTooltipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.cpp, строка 562 · function

```
FText FVariantManagerFunctionPropertyNode::GetFunctionArgumentsTooltipText() const
```

AST · строки 562–580

```
564 Если (FunctionCaller.FunctionArguments.Num() == 0)
566   Возвращает LOCTEXT("NoFunctionArguments", "No function arguments specified.")
569 Объявляет — FTextBuilder TextBuilder;
570 Вызывает TextBuilder.AppendLineFormat(LOCTEXT("FunctionArguments", "{0} function arguments:"), FFormatOrderedArguments({ FText::AsNumber(FunctionCaller.FunctionArguments.Num()) }))
573 Перебор — for (const TTuple<FName, FString>& Pair : FunctionCaller.FunctionArguments)
575   Вызывает TextBuilder.AppendLineFormat(LOCTEXT("FunctionArgumentsPairFmt", "{0} = {1}"), FFormatOrderedArguments({ FText::FromName(Pair.Key), FText::FromString(Pair.Value) }))
579 Возвращает TextBuilder.ToText()
```

<a id="sym-201729"></a>

## FVariantManagerFunctionPropertyNode::FVariantManagerFunctionPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 21 · prototype

```
FVariantManagerFunctionPropertyNode::FVariantManagerFunctionPropertyNode(TWeakObjectPtr<UVariantObjectBinding> InObjectBinding,FFunctionCaller & InCaller,TWeakPtr<FVariantManager> InVariantManager)
```

[Разбор связанной реализации](symbols-0202.md#sym-201701)

<a id="sym-201730"></a>

## FVariantManagerFunctionPropertyNode::GetType

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 24 · prototype

```
EVariantManagerNodeType FVariantManagerFunctionPropertyNode::GetType() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201702)

Комментарий исходника

```
FVariantManagerDisplayNode interface
```

<a id="sym-201731"></a>

## FVariantManagerFunctionPropertyNode::BuildContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 25 · prototype

```
void FVariantManagerFunctionPropertyNode::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0202.md#sym-201703)

<a id="sym-201732"></a>

## FVariantManagerFunctionPropertyNode::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 26 · prototype

```
FText FVariantManagerFunctionPropertyNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201705)

<a id="sym-201733"></a>

## FVariantManagerFunctionPropertyNode::GetDisplayNameToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 27 · prototype

```
FText FVariantManagerFunctionPropertyNode::GetDisplayNameToolTipText() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201706)

<a id="sym-201734"></a>

## FVariantManagerFunctionPropertyNode::GetObjectBinding

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 30 · prototype

```
TWeakObjectPtr<UVariantObjectBinding> FVariantManagerFunctionPropertyNode::GetObjectBinding() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201707)

<a id="sym-201735"></a>

## FVariantManagerFunctionPropertyNode::GetFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 31 · prototype

```
FFunctionCaller & FVariantManagerFunctionPropertyNode::GetFunctionCaller() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201708)

<a id="sym-201736"></a>

## FVariantManagerFunctionPropertyNode::GetDisplayOrder

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 36 · prototype

```
uint32 FVariantManagerFunctionPropertyNode::GetDisplayOrder() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201709)

Комментарий исходника

```
Get the order with which the VariantManager should display this in a property list. Lower values will be shown higher up
```

<a id="sym-201737"></a>

## FVariantManagerFunctionPropertyNode::SetDisplayOrder

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 41 · prototype

```
void FVariantManagerFunctionPropertyNode::SetDisplayOrder(uint32 InDisplayOrder)
```

[Разбор связанной реализации](symbols-0202.md#sym-201710)

Комментарий исходника

```
Set the order with which the VariantManager should display this in a property list. Lower values will be shown higher up
```

<a id="sym-201738"></a>

## FVariantManagerFunctionPropertyNode::SetBindingTargetFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 46 · prototype

```
void FVariantManagerFunctionPropertyNode::SetBindingTargetFunction(UK2Node_FunctionEntry * NewFunctionEntry)
```

[Разбор связанной реализации](symbols-0202.md#sym-201711)

Комментарий исходника

```
Set the target function as the selected option both for this node as well as for the underlying binding
```

<a id="sym-201739"></a>

## FVariantManagerFunctionPropertyNode::CreateDirectorFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 49 · prototype

```
void FVariantManagerFunctionPropertyNode::CreateDirectorFunction(ULevelVariantSets * InLevelVariantSets,UClass * PinClassType)
```

[Разбор связанной реализации](symbols-0202.md#sym-201712)

Комментарий исходника

```
Create a new blank director function
```

<a id="sym-201740"></a>

## FVariantManagerFunctionPropertyNode::CreateDirectorFunctionFromFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 51 · prototype

```
void FVariantManagerFunctionPropertyNode::CreateDirectorFunctionFromFunction(UFunction * QuickBindFunction,UClass * PinClassType)
```

[Разбор связанной реализации](symbols-0202.md#sym-201713)

<a id="sym-201741"></a>

## FVariantManagerFunctionPropertyNode::NavigateToDefinition

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 54 · prototype

```
void FVariantManagerFunctionPropertyNode::NavigateToDefinition()
```

[Разбор связанной реализации](symbols-0202.md#sym-201714)

Комментарий исходника

```
Navigate to the function whose name is FunctionName
```

<a id="sym-201742"></a>

## FVariantManagerFunctionPropertyNode::GetMenuContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 57 · prototype

```
TSharedRef<SWidget> FVariantManagerFunctionPropertyNode::GetMenuContent()
```

[Разбор связанной реализации](symbols-0202.md#sym-201715)

Комментарий исходника

```
Generate the drop down menu
```

<a id="sym-201743"></a>

## FVariantManagerFunctionPropertyNode::PopulateQuickBindSubMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 60 · prototype

```
void FVariantManagerFunctionPropertyNode::PopulateQuickBindSubMenu(FMenuBuilder & MenuBuilder,UClass * TemplateClass)
```

[Разбор связанной реализации](symbols-0202.md#sym-201718)

Комментарий исходника

```
Populate the menu builder with entries according to UClass' functions
```

<a id="sym-201744"></a>

## FVariantManagerFunctionPropertyNode::GetFunctionIcon

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 63 · prototype

```
const FSlateBrush * FVariantManagerFunctionPropertyNode::GetFunctionIcon() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201719)

Комментарий исходника

```
Get the icon to display on the main combo button
```

<a id="sym-201745"></a>

## FVariantManagerFunctionPropertyNode::ResetMultipleValuesToDefault

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 68 · prototype

```
FReply FVariantManagerFunctionPropertyNode::ResetMultipleValuesToDefault()
```

[Разбор связанной реализации](symbols-0202.md#sym-201720)

Комментарий исходника

```
Reset recorded data of all property values to nullptr
```

<a id="sym-201746"></a>

## FVariantManagerFunctionPropertyNode::RecordMultipleValues

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 71 · function

```
FReply FVariantManagerFunctionPropertyNode::RecordMultipleValues()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает FReply::Handled()
```

<a id="sym-201747"></a>

## FVariantManagerFunctionPropertyNode::PropertiesHaveSameValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 74 · prototype

```
bool FVariantManagerFunctionPropertyNode::PropertiesHaveSameValue() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201721)

Комментарий исходника

```
Returns true if all properties have the exact same value bytes
```

<a id="sym-201748"></a>

## FVariantManagerFunctionPropertyNode::PropertiesHaveDefaultValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 77 · prototype

```
bool FVariantManagerFunctionPropertyNode::PropertiesHaveDefaultValue() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201722)

Комментарий исходника

```
Returns true if all properties have the exact same value bytes as the CDO
```

<a id="sym-201749"></a>

## FVariantManagerFunctionPropertyNode::PropertiesHaveCurrentValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 80 · function

```
bool FVariantManagerFunctionPropertyNode::PropertiesHaveCurrentValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-201750"></a>

## FVariantManagerFunctionPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 83 · prototype

```
TSharedPtr<SWidget> FVariantManagerFunctionPropertyNode::GetPropertyValueWidget()
```

[Разбор связанной реализации](symbols-0202.md#sym-201723)

Комментарий исходника

```
Generate the widget for the entire row
```

<a id="sym-201751"></a>

## FVariantManagerFunctionPropertyNode::OnEditArguments

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 86 · prototype

```
void FVariantManagerFunctionPropertyNode::OnEditArguments()
```

[Разбор связанной реализации](symbols-0202.md#sym-201726)

Комментарий исходника

```
Opens Edit Arguments dialog
```

<a id="sym-201752"></a>

## FVariantManagerFunctionPropertyNode::GetFunctionArgumentsTooltipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerFunctionPropertyNode.h, строка 89 · prototype

```
FText FVariantManagerFunctionPropertyNode::GetFunctionArgumentsTooltipText() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201728)

Комментарий исходника

```
Formats supplied function arguments into tooltip text
```

<a id="sym-201753"></a>

## FVariantManagerOptionPropertyNode::FVariantManagerOptionPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.cpp, строка 15 · function

```
FVariantManagerOptionPropertyNode::FVariantManagerOptionPropertyNode(TArray<UPropertyValue * > InPropertyValues,TWeakPtr<FVariantManager> InVariantManager)
```

AST · строки 15–18

```
16 Инициализирует — : FVariantManagerPropertyNode(InPropertyValues, InVariantManager)
17 Пустое тело функции.
```

<a id="sym-201754"></a>

## FVariantManagerOptionPropertyNode::GetDisplayNameToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.cpp, строка 20 · function

```
FText FVariantManagerOptionPropertyNode::GetDisplayNameToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SelectedOptionTooltip", "Which child actor is visible". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("SelectedOptionTooltip", "Which child actor is visible")
```

<a id="sym-201755"></a>

## FVariantManagerOptionPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.cpp, строка 25 · function

```
TSharedPtr<SWidget> FVariantManagerOptionPropertyNode::GetPropertyValueWidget()
```

AST · строки 25–102

```
27 Если (PropertyValues.Num() != 1)
29   Возвращает SNew(SBox)
32 Объявляет — TWeakObjectPtr<UPropertyValue> PropValPtr = PropertyValues[0];
33 Если (!PropValPtr.IsValid())
35   Вызывает UE_LOGF(LogVariantManager, Error, "PropertyValue was invalid!")
36   Возвращает SNew(SBox)
39 Объявляет — ASwitchActor* SwitchActor = GetSwitchActor();
40 Если (!SwitchActor)
42   Возвращает SNew(SBox)
45 Объявляет — TArray<AActor*> ActorOptions = SwitchActor->GetOptions();
47 Объявляет — UPropertyValue* PropVal = PropertyValues[0].Get();
48 Если (PropVal->Resolve())
50   Если (!PropVal->HasRecordedData())
52     Вызывает PropVal->RecordDataFromResolvedObject()
55 Иначе
57   Возвращает GetFailedToResolveWidget(PropVal)
60 Вызывает Options.Reset()
61 Вызывает Algo::Transform(ActorOptions, Options, [](const AActor* Actor) { return MakeShared<FString>(Actor->GetActorLabel()); })
70 Объявляет — TSharedPtr<FString>* InitiallySelected = nullptr;
71 Объявляет — int32 SelectedIndex = *((int32*)PropVal->GetRecordedData().GetData());
72 Если (Options.IsValidIndex(SelectedIndex))
74   Записывает в InitiallySelected значение &Options[SelectedIndex]
77 Операция — SAssignNew(ComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&Options) .InitiallySelectedItem(InitiallySelected? *InitiallySelected : nullptr) .OnComboBoxOpening(this, &FVariantManagerOptionPropertyNode::OnComboBoxOpening) .OnSelectionChanged(this, &FVariantManagerOptionPropertyNode::OnComboBoxOptionChanged) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) { return SNew(STextBlock).Text(Item.IsValid() ? FText::FromString(*Item) : FText::GetEmpty()); }) .Content() [ SNew(STextBlock).Text(this, &FVariantManagerOptionPropertyNode::GetComboBoxSelectedOptionText) ]
91 Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(3.0f, 0.0f, 3.0f, 0.0f)) [ SNew(SBox) .HeightOverride(21) .Padding(0) [ ComboBox.ToSharedRef() ] ]
```

<a id="sym-201756"></a>

## FVariantManagerOptionPropertyNode::GetPropertyValueWidget::__anon77f1f8310102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.cpp, строка 62 · function

```
FVariantManagerOptionPropertyNode::GetPropertyValueWidget::__anon77f1f8310102(const AActor* Actor)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Возвращает MakeShared<FString>(Actor->GetActorLabel())
```

<a id="sym-201757"></a>

## FVariantManagerOptionPropertyNode::GetPropertyValueWidget::__anon77f1f8310202

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.cpp, строка 83 · function

```
FVariantManagerOptionPropertyNode::GetPropertyValueWidget::__anon77f1f8310202(TSharedPtr<FString> Item)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — []
84 Возвращает SNew(STextBlock).Text(Item.IsValid() ? FText::FromString(*Item) : FText::GetEmpty())
```

<a id="sym-201758"></a>

## FVariantManagerOptionPropertyNode::GetSwitchActor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.cpp, строка 104 · function

```
ASwitchActor * FVariantManagerOptionPropertyNode::GetSwitchActor()
```

AST · строки 104–129

```
106 Если (PropertyValues.Num() != 1)
108   Возвращает nullptr
111 Объявляет — TWeakObjectPtr<UPropertyValue> PropValPtr = PropertyValues[0];
112 Если (!PropValPtr.IsValid())
114   Возвращает nullptr
117 Объявляет — UVariantObjectBinding* Binding = PropValPtr->GetParent();
118 Если (!Binding)
120   Возвращает nullptr
123 Если (ASwitchActor* Actor = Cast<ASwitchActor>(Binding->GetObject()))
125   Возвращает Actor
128 Возвращает nullptr
```

<a id="sym-201759"></a>

## FVariantManagerOptionPropertyNode::OnComboBoxOpening

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.cpp, строка 131 · function

```
void FVariantManagerOptionPropertyNode::OnComboBoxOpening()
```

AST · строки 131–162

```
133 Объявляет — ASwitchActor* SwitchActor = GetSwitchActor();
134 Если (SwitchActor == nullptr)
136   Завершает вызов без значения
139 Объявляет — TArray<AActor*> Actors = SwitchActor->GetOptions();
140 Объявляет — TSharedPtr<FString> OldSelection = ComboBox->GetSelectedItem();
142 Вызывает Options.Reset()
143 Вызывает Algo::Transform(Actors, Options, [](const AActor* Actor) { return MakeShared<FString>(Actor->GetActorLabel()); })
148 Вызывает ComboBox->ClearSelection()
149 Вызывает ComboBox->RefreshOptions()
153 Если (OldSelection.IsValid())
155   Объявляет — FString OldStr = *OldSelection;
156   Объявляет — TSharedPtr<FString>* NewSelection = Options.FindByPredicate([&OldStr](const TSharedPtr<FString>& Item) { return Item.IsValid() && *Item == OldStr; });
160   Вызывает ComboBox->SetSelectedItem(*NewSelection)
```

<a id="sym-201760"></a>

## FVariantManagerOptionPropertyNode::OnComboBoxOpening::__anon77f1f8310302

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.cpp, строка 144 · function

```
FVariantManagerOptionPropertyNode::OnComboBoxOpening::__anon77f1f8310302(const AActor* Actor)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — []
145 Возвращает MakeShared<FString>(Actor->GetActorLabel())
```

<a id="sym-201761"></a>

## FVariantManagerOptionPropertyNode::OnComboBoxOpening::__anon77f1f8310402

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.cpp, строка 157 · function

```
FVariantManagerOptionPropertyNode::OnComboBoxOpening::__anon77f1f8310402(const TSharedPtr<FString>& Item)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [&OldStr]
158 Возвращает Item.IsValid() && *Item == OldStr
```

<a id="sym-201762"></a>

## FVariantManagerOptionPropertyNode::OnComboBoxOptionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.cpp, строка 164 · function

```
void FVariantManagerOptionPropertyNode::OnComboBoxOptionChanged(TSharedPtr<FString> NewOption,ESelectInfo::Type SelectType)
```

AST · строки 164–185

```
166 Если (PropertyValues.Num() != 1 || !NewOption.IsValid())
168   Завершает вызов без значения
171 Объявляет — TWeakObjectPtr<UPropertyValue> PropValPtr = PropertyValues[0];
172 Если (!PropValPtr.IsValid())
174   Завершает вызов без значения
177 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("OptionChangedTransaction", "Edit captured property '{0}' with option '{1}'"), FText::FromName(PropValPtr->GetPropertyName()), FText::FromString(NewOption.IsValid()? *NewOption : TEXT("None"))) );
183 Объявляет — int32 Index = Options.Find(NewOption);
184 Вызывает PropValPtr->SetRecordedData((uint8*)&Index, sizeof(int32))
```

<a id="sym-201763"></a>

## FVariantManagerOptionPropertyNode::GetComboBoxSelectedOptionText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.cpp, строка 187 · function

```
FText FVariantManagerOptionPropertyNode::GetComboBoxSelectedOptionText() const
```

AST · строки 187–196

```
189 Объявляет — TSharedPtr<FString> SelectedItem = ComboBox->GetSelectedItem();
190 Если (SelectedItem.IsValid())
192   Возвращает FText::FromString(*SelectedItem)
195 Возвращает FText::GetEmpty()
```

<a id="sym-201764"></a>

## FVariantManagerOptionPropertyNode::FVariantManagerOptionPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.h, строка 14 · prototype

```
FVariantManagerOptionPropertyNode::FVariantManagerOptionPropertyNode(TArray<UPropertyValue * > InPropertyValues,TWeakPtr<FVariantManager> InVariantManager)
```

[Разбор связанной реализации](symbols-0202.md#sym-201753)

<a id="sym-201765"></a>

## FVariantManagerOptionPropertyNode::GetDisplayNameToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.h, строка 15 · prototype

```
FText FVariantManagerOptionPropertyNode::GetDisplayNameToolTipText() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201754)

<a id="sym-201766"></a>

## FVariantManagerOptionPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.h, строка 18 · prototype

```
TSharedPtr<SWidget> FVariantManagerOptionPropertyNode::GetPropertyValueWidget()
```

[Разбор связанной реализации](symbols-0202.md#sym-201755)

<a id="sym-201767"></a>

## FVariantManagerOptionPropertyNode::GetSwitchActor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.h, строка 21 · prototype

```
ASwitchActor * FVariantManagerOptionPropertyNode::GetSwitchActor()
```

[Разбор связанной реализации](symbols-0202.md#sym-201758)

<a id="sym-201768"></a>

## FVariantManagerOptionPropertyNode::OnComboBoxOpening

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.h, строка 23 · prototype

```
void FVariantManagerOptionPropertyNode::OnComboBoxOpening()
```

[Разбор связанной реализации](symbols-0202.md#sym-201759)

<a id="sym-201769"></a>

## FVariantManagerOptionPropertyNode::OnComboBoxOptionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.h, строка 24 · prototype

```
void FVariantManagerOptionPropertyNode::OnComboBoxOptionChanged(TSharedPtr<FString> NewOption,ESelectInfo::Type SelectType)
```

[Разбор связанной реализации](symbols-0202.md#sym-201762)

<a id="sym-201770"></a>

## FVariantManagerOptionPropertyNode::GetComboBoxSelectedOptionText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerOptionPropertyNode.h, строка 25 · prototype

```
FText FVariantManagerOptionPropertyNode::GetComboBoxSelectedOptionText() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201763)

<a id="sym-201771"></a>

## FVariantManagerPropertyNode::FVariantManagerPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 28 · function

```
FVariantManagerPropertyNode::FVariantManagerPropertyNode(TArray<UPropertyValue * > InPropertyValues,TWeakPtr<FVariantManager> InVariantManager)
```

AST · строки 28–33

```
29 Инициализирует — : FVariantManagerDisplayNode(nullptr, nullptr) , PropertyValues(InPropertyValues) , VariantManager(InVariantManager)
32 Пустое тело функции.
```

<a id="sym-201772"></a>

## FVariantManagerPropertyNode::BuildContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 35 · function

```
void FVariantManagerPropertyNode::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 35–44

```
37 Вызывает FVariantManagerDisplayNode::BuildContextMenu(MenuBuilder)
39 Вызывает MenuBuilder.BeginSection(TEXT("Captured property"), LOCTEXT("CapturedPropertyText", "Captured property"))
40 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().ApplyProperty)
41 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().RecordProperty)
42 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().RemoveCapture)
43 Вызывает MenuBuilder.EndSection()
```

<a id="sym-201773"></a>

## FVariantManagerPropertyNode::GetDisplayNameToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 46 · function

```
FText FVariantManagerPropertyNode::GetDisplayNameToolTipText() const
```

AST · строки 46–54

```
48 Если (PropertyValues.Num() < 1 || !PropertyValues[0].IsValid())
50   Возвращает FText()
53 Возвращает PropertyValues[0].Get()->GetPropertyTooltip()
```

<a id="sym-201774"></a>

## FVariantManagerPropertyNode::GetIconOverlayBrush

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 56 · function

```
const FSlateBrush * FVariantManagerPropertyNode::GetIconOverlayBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 56–59

```
58 Возвращает nullptr
```

<a id="sym-201775"></a>

## FVariantManagerPropertyNode::GetIconToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 61 · function

```
FText FVariantManagerPropertyNode::GetIconToolTipText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает FText()
```

<a id="sym-201776"></a>

## FVariantManagerPropertyNode::GetType

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 66 · function

```
EVariantManagerNodeType FVariantManagerPropertyNode::GetType() const
```

AST · строки 66–69

```
68 Возвращает EVariantManagerNodeType::Property
```

<a id="sym-201777"></a>

## FVariantManagerPropertyNode::IsReadOnly

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 71 · function

```
bool FVariantManagerPropertyNode::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–74

```
73 Возвращает true
```

<a id="sym-201778"></a>

## FVariantManagerPropertyNode::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 76 · function

```
FText FVariantManagerPropertyNode::GetDisplayName() const
```

AST · строки 76–84

```
78 Если (PropertyValues.Num() < 1 || !PropertyValues[0].IsValid())
80   Возвращает FText()
83 Возвращает FText::FromString(PropertyValues[0].Get()->GetFullDisplayString())
```

<a id="sym-201779"></a>

## FVariantManagerPropertyNode::SetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 86 · function

```
void FVariantManagerPropertyNode::SetDisplayName(const FText & NewDisplayName)
```

AST · строки 86–89

```
88 Завершает вызов без значения
```

<a id="sym-201780"></a>

## FVariantManagerPropertyNode::IsSelectable

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 91 · function

```
bool FVariantManagerPropertyNode::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–94

```
93 Возвращает true
```

<a id="sym-201781"></a>

## FVariantManagerPropertyNode::CanDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 96 · function

```
TOptional<EItemDropZone> FVariantManagerPropertyNode::CanDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone) const
```

AST · строки 96–138

```
98 Объявляет — TSharedPtr<FVariantManagerDragDropOp> VarManDragDrop = DragDropEvent.GetOperationAs<FVariantManagerDragDropOp>();
99 Если (!VarManDragDrop.IsValid())
101   Возвращает TOptional<EItemDropZone>()
104 Объявляет — TSharedPtr<FVariantManager> VarMan = GetVariantManager().Pin();
105 Если (!VarMan.IsValid())
107   Возвращает TOptional<EItemDropZone>()
110 Объявляет — TArray<FDisplayNodeRef> PropOrFuncNodes;
111 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& DraggedNode : VarManDragDrop->GetDraggedNodes())
113   Если ((DraggedNode->GetType() == EVariantManagerNodeType::Property || DraggedNode->GetType() == EVariantManagerNodeType::Function ) && DraggedNode != SharedThis(this))
117     Вызывает PropOrFuncNodes.Add(DraggedNode)
121 Если (PropOrFuncNodes.Num() > 0)
123   Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_Captures", "Reorder '{0}'"), PropOrFuncNodes[0]->GetDisplayName());
125   Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
127   Вызывает VarManDragDrop->SetToolTip(NewHoverText, NewHoverIcon)
129   Возвращает ItemDropZone == EItemDropZone::AboveItem ? ItemDropZone : EItemDropZone::BelowItem
132 Если (VarManDragDrop.IsValid())
134   Вызывает VarManDragDrop->ResetToDefaultToolTip()
137 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-201782"></a>

## FVariantManagerPropertyNode::Drop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 140 · function

```
void FVariantManagerPropertyNode::Drop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone)
```

AST · строки 140–167

```
142 Объявляет — TSharedPtr<FVariantManager> VarMan = GetVariantManager().Pin();
143 Если (!VarMan.IsValid())
145   Завершает вызов без значения
148 Объявляет — TSharedPtr<SVariantManager> VarManWidget = VarMan->GetVariantManagerWidget();
149 Если (!VarManWidget.IsValid())
151   Завершает вызов без значения
154 Объявляет — TSharedPtr<FVariantManagerDragDropOp> VarManDragDrop = DragDropEvent.GetOperationAs<FVariantManagerDragDropOp>();
155 Если (!VarManDragDrop.IsValid())
157   Завершает вызов без значения
160 Объявляет — TArray<TSharedPtr<FVariantManagerPropertyNode>> DraggedPropertyNodes;
161 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& DraggedNode : VarManDragDrop->GetDraggedNodes())
163   Вызывает DraggedPropertyNodes.Add(StaticCastSharedRef<FVariantManagerPropertyNode>(DraggedNode))
166 Вызывает VarManWidget->ReorderPropertyNodes(DraggedPropertyNodes, SharedThis(this), ItemDropZone)
```

<a id="sym-201783"></a>

## FVariantManagerPropertyNode::RecursiveDisableOldResetButton

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 171 · function

```
bool FVariantManagerPropertyNode::RecursiveDisableOldResetButton(TSharedPtr<SWidget> Widget)
```

AST · строки 171–190

```
173 Объявляет — FString TypeString = Widget->GetTypeAsString();
174 Если (TypeString == TEXT("SResetToDefaultPropertyEditor"))
176   Вызывает Widget->SetVisibility(EVisibility::Collapsed)
177   Возвращает true
180 Объявляет — FChildren* Children = Widget->GetChildren();
181 Цикл — for (int32 Index = 0; Index < Children->Num(); ++Index)
183   Если (RecursiveDisableOldResetButton(Children->GetChildAt(Index)))
185     Возвращает true
189 Возвращает false
```

<a id="sym-201784"></a>

## FVariantManagerPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 192 · function

```
TSharedPtr<SWidget> FVariantManagerPropertyNode::GetPropertyValueWidget()
```

AST · строки 192–359

```
194 Если (PropertyValues.Num() < 1)
196   Вызывает UE_LOGF(LogVariantManager, Error, "PropertyNode has no UPropertyValues!")
197   Возвращает SNew(SBox)
201 Объявляет — UPropertyValue* FirstPropertyValue = PropertyValues[0].Get();
203 Если (!FirstPropertyValue)
205   Вызывает UE_LOGF(LogVariantManager, Error, "PropertyNode has no first property value!")
206   Возвращает SNew(SBox)
209 Объявляет — uint32 FirstPropHash = FirstPropertyValue->GetPropertyPathHash();
210 Перебор — for (TWeakObjectPtr<UPropertyValue> PropertyValue : PropertyValues)
212   Если (!PropertyValue.IsValid())
214     Вызывает UE_LOGF(LogVariantManager, Error, "PropertyValue was invalid!")
215     Возвращает SNew(SBox)
218   Если (PropertyValue.Get()->GetPropertyPathHash() != FirstPropHash)
220     Вызывает UE_LOGF(LogVariantManager, Error, "A PropertyNode's PropertyValue array describes properties with different paths!")
221     Возвращает SNew(SBox)
226 Объявляет — bool bAtLeastOneResolved = false;
227 Объявляет — bool bSomeFailedToResolve = false;
228 Перебор — for (TWeakObjectPtr<UPropertyValue> WeakPropertyValue : PropertyValues)
230   Если (WeakPropertyValue.IsValid() && WeakPropertyValue->Resolve())
232     Если (!WeakPropertyValue->HasRecordedData())
234       Вызывает WeakPropertyValue->RecordDataFromResolvedObject()
237     Записывает в bAtLeastOneResolved значение true
239   Иначе
241     Записывает в bSomeFailedToResolve значение true
244 Если (!bAtLeastOneResolved)
246   Возвращает GetFailedToResolveWidget(FirstPropertyValue)
249 Если (bSomeFailedToResolve)
251   Вызывает UE_LOGF(LogVariantManager, Warning, "Some properties of capture '%ls' failed to resolve!", *GetDisplayName().ToString())
254 Если (!PropertiesHaveSameValue())
256   Возвращает GetMultipleValuesWidget()
259 Объявляет — FSinglePropertyParams InitParams;
260 Записывает в InitParams.NamePlacement значение EPropertyNamePlacement::Hidden
262 Объявляет — UPropertyTemplateObject* Template = NewObject<UPropertyTemplateObject>(GetTransientPackage());
263 Вызывает SinglePropertyViewTemplate.Reset(Template)
265 Объявляет — FFieldClass* PropertyClass = FirstPropertyValue->GetPropertyClass();
268 Объявляет — FObjectPropertyBase* TemplateObjectProp = nullptr;
269 Если (PropertyClass && PropertyClass->IsChildOf(FObjectPropertyBase::StaticClass()))
271   Цикл — for (TFieldIterator<FObjectPropertyBase> PropertyIterator(Template->GetClass()); PropertyIterator; ++PropertyIterator)
273     Объявляет — FObjectPropertyBase* ObjectProp = *PropertyIterator;
274     Если (ObjectProp->GetClass() == PropertyClass)
276       Записывает в TemplateObjectProp значение ObjectProp
277       Выходит из ближайшего цикла или switch — break;
286 Если (TemplateObjectProp)
288   Записывает в TemplateObjectProp->PropertyClass значение FirstPropertyValue->GetObjectPropertyObjectClass()
291 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
292 Объявляет — TSharedPtr<ISinglePropertyView> SinglePropView = PropertyEditorModule.CreateSingleProperty( SinglePropertyViewTemplate.Get(), UPropertyTemplateObject::GetPropertyNameFromClass(PropertyClass), InitParams);
298 Если (TemplateObjectProp)
300   Записывает в TemplateObjectProp->PropertyClass значение UObject::StaticClass()
303 Если (!SinglePropView)
305   Возвращает SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("UnsupportedPropertyType", "Unsupported property type!")) .Font(FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")) .ColorAndOpacity(this, &FVariantManagerDisplayNode::GetDisplayNameColor) .ToolTipText(FText::Format( LOCTEXT("UnsupportedPropertyTypeTooltip", "Properties of class '{0}' can't be captured yet!"), FText::FromString(FirstPropertyValue->GetPropertyClass()->GetName()))) ]
319 Вызывает RecursiveDisableOldResetButton(SinglePropView)
321 Объявляет — TSharedPtr<IPropertyHandle> PropHandle = SinglePropView->GetPropertyHandle();
324 Объявляет — TArray<void*> RawDataForEachObject;
325 Вызывает PropHandle->AccessRawData(RawDataForEachObject)
326 Объявляет — void* SinglePropWidgetDataPtr = RawDataForEachObject.IsValidIndex(0) ? RawDataForEachObject[0] : // We'll always pass just a single object nullptr;
330 Объявляет — const TArray<uint8>& FirstRecordedData = FirstPropertyValue->GetRecordedData();
332 Если (SinglePropWidgetDataPtr)
334   Если (FSoftObjectProperty* Prop = CastField<FSoftObjectProperty>(PropHandle->GetProperty()))
336     Если (FirstRecordedData.Num() >= sizeof(UObject*))
338       Объявляет — UObject* TargetObject = *((UObject**)(FirstRecordedData.GetData()));
339       Вызывает Prop->SetObjectPropertyValue(SinglePropWidgetDataPtr, TargetObject)
342   Иначе
344     Если (FirstRecordedData.Num() >= FirstPropertyValue->GetValueSizeInBytes())
346       Если (const uint8* DataPtr = FirstRecordedData.GetData())
348         Вызывает FMemory::Memcpy((uint8*)SinglePropWidgetDataPtr, DataPtr, FirstPropertyValue->GetValueSizeInBytes())
356 Вызывает PropHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FVariantManagerPropertyNode::UpdateRecordedDataFromSinglePropView, SinglePropView))
358 Возвращает SinglePropView
```

<a id="sym-201785"></a>

## FVariantManagerPropertyNode::GetCustomOutlinerContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 361 · function

```
TSharedRef<SWidget> FVariantManagerPropertyNode::GetCustomOutlinerContent(TSharedPtr<SVariantManagerTableRow> InTableRow)
```

AST · строки 361–416

```
364 Если (TSharedPtr<FVariantManager> VariantManagerPtr = GetVariantManager().Pin())
366   Если (TSharedPtr<SVariantManager> VariantManagerWidget = VariantManagerPtr->GetVariantManagerWidget())
368     Объявляет — FVariantManagerPropertiesColumnSizeData& ColumnSizeData = VariantManagerWidget->GetPropertiesColumnSizeData();
370     Возвращает SNew(SBox) [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(this, &FVariantManagerDisplayNode::GetNodeBorderImage) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) [ SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(ColumnSizeData.NameColumnWidth) .OnSlotResized(ColumnSizeData.OnSplitterNameColumnChanged) [ SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin( 4.0, 0.0f, 0.0f, 0.0f )) .HeightOverride(26) // Sum of paddings for the rows used in a details view like this [ SAssignNew(EditableLabel, SInlineEditableTextBlock) .IsReadOnly(true) .Font(FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")) .ColorAndOpacity(this, &FVariantManagerDisplayNode::GetDisplayNameColor) .OnTextCommitted(this, &FVariantManagerDisplayNode::HandleNodeLabelTextChanged) .Text(this, &FVariantManagerDisplayNode::GetDisplayName) .ToolTipText(this, &FVariantManagerDisplayNode::GetDisplayNameToolTipText) .Clipping(EWidgetClipping::ClipToBounds) ] ] + SSplitter::Slot() .Value(ColumnSizeData.ValueColumnWidth) .OnSlotResized(ColumnSizeData.OnSplitterValueColumnChanged) [ GetCustomValueContent() ] ] ]
415 Возвращает SNullWidget::NullWidget
```

<a id="sym-201786"></a>

## FVariantManagerPropertyNode::GetCustomValueContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 418 · function

```
TSharedRef<SWidget> FVariantManagerPropertyNode::GetCustomValueContent()
```

AST · строки 418–479

```
420 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SBox) .Padding(FMargin( 3.0, 0.0f, 3.0f, 0.0f )) [ GetPropertyValueWidget().ToSharedRef() ] ] +SHorizontalBox::Slot() .Padding( FMargin(0.0f, 0.0f, 3.0f, 0.0) ) .AutoWidth() .VAlign( VAlign_Center ) [ SNew(SBox) [ SAssignNew(RecordButton, SButton) .IsFocusable(false) .ToolTipText(LOCTEXT("UseCurrentTooltip", "Record the current value for this property")) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .ContentPadding(6.0f) .OnClicked(this, &FVariantManagerPropertyNode::RecordMultipleValues) .Visibility(FVariantManagerPropertyNode::GetRecordButtonVisibility()) .Content() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .ShadowColorAndOpacity(FVector::ZeroVector) .ShadowOffset(FVector::ZeroVector) .Text(FEditorFontGlyphs::Download) .Justification(ETextJustify::Center) .Margin(FMargin(0.0f, 3.0f, 0.0f, 0.0f)) ] ] ] +SHorizontalBox::Slot() .Padding( FMargin(0.0f, 0.0f, 3.0f, 0.0) ) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) [ SAssignNew(ResetButton, SButton) .IsFocusable(false) .ToolTipText(LOCTEXT("ResetTooltip", "Reset to the property's default value")) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .ContentPadding(FMargin(3.0f, 8.0f)) .OnClicked(this, &FVariantManagerPropertyNode::ResetMultipleValuesToDefault) .Visibility(FVariantManagerPropertyNode::GetResetButtonVisibility()) .Content() [ SNew(SImage) .Image( FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault") ) ] ] ]
```

<a id="sym-201787"></a>

## FVariantManagerPropertyNode::GetDisplayOrder

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 481 · function

```
uint32 FVariantManagerPropertyNode::GetDisplayOrder() const
```

AST · строки 481–493

```
483 Объявляет — uint32 DisplayOrder = UINT32_MAX;
484 Перебор — for (const TWeakObjectPtr<UPropertyValue>& PropertyValue : PropertyValues)
486   Если (PropertyValue.IsValid())
488     Записывает в DisplayOrder значение FMath::Min(DisplayOrder, PropertyValue->GetDisplayOrder())
492 Возвращает DisplayOrder
```

<a id="sym-201788"></a>

## FVariantManagerPropertyNode::SetDisplayOrder

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 495 · function

```
void FVariantManagerPropertyNode::SetDisplayOrder(uint32 InDisplayOrder)
```

AST · строки 495–504

```
497 Перебор — for (const TWeakObjectPtr<UPropertyValue>& PropertyValue : PropertyValues)
499   Если (PropertyValue.IsValid())
501     Вызывает PropertyValue->SetDisplayOrder(InDisplayOrder)
```

<a id="sym-201789"></a>

## FVariantManagerPropertyNode::IsActorProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 506 · function

```
bool FVariantManagerPropertyNode::IsActorProperty() const
```

AST · строки 506–517

```
508 Перебор — for (const TWeakObjectPtr<UPropertyValue>& PropertyValue : PropertyValues)
510   Если (TStrongObjectPtr<UPropertyValue> PropValue = PropertyValue.Pin())
512     Возвращает !(PropertyValue->GetPropertyParentContainerClass() && !PropertyValue->GetPropertyParentContainerClass()->IsChildOf(AActor::StaticClass()))
516 Возвращает true
```

<a id="sym-201790"></a>

## FVariantManagerPropertyNode::GetSubPath

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 519 · function

```
FString FVariantManagerPropertyNode::GetSubPath() const
```

AST · строки 519–538

```
521 Объявляет — FString SubPath = TEXT("Actor");
523 Если (GetType() == EVariantManagerNodeType::Property)
525   Перебор — for (const TWeakObjectPtr<UPropertyValue>& PropertyValue : PropertyValues)
527     Если (TStrongObjectPtr<UPropertyValue> PropValue = PropertyValue.Pin())
529       Если (PropValue->GetPropertyParentContainerClass() && !PropValue->GetPropertyParentContainerClass()->IsChildOf(AActor::StaticClass()))
531         Записывает в SubPath значение PropValue->GetBaseDisplayString().TrimStartAndEnd()
537 Возвращает SubPath
```

<a id="sym-201791"></a>

## FVariantManagerPropertyNode::GetPropertyName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 540 · function

```
FString FVariantManagerPropertyNode::GetPropertyName() const
```

AST · строки 540–551

```
542 Перебор — for (const TWeakObjectPtr<UPropertyValue>& PropertyValue : PropertyValues)
544   Если (TStrongObjectPtr<UPropertyValue> PropValue = PropertyValue.Pin())
546     Возвращает PropValue->GetPropertyName().ToString()
550 Возвращает FString()
```

<a id="sym-201792"></a>

## FVariantManagerPropertyNode::UpdateRecordedDataFromSinglePropView

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 553 · function

```
void FVariantManagerPropertyNode::UpdateRecordedDataFromSinglePropView(TSharedPtr<ISinglePropertyView> SinglePropView)
```

AST · строки 553–589

```
558 Объявляет — TSharedPtr<IPropertyHandle> PropHandle = SinglePropView->GetPropertyHandle();
559 Объявляет — TArray<void*> RawDataForEachObject;
560 Вызывает PropHandle->AccessRawData(RawDataForEachObject)
561 Объявляет — void* SinglePropWidgetDataPtr = RawDataForEachObject.IsValidIndex(0) ? RawDataForEachObject[0] : // We'll always pass just a single object nullptr;
565 Если (SinglePropWidgetDataPtr)
567   Перебор — for (TWeakObjectPtr<UPropertyValue> PropertyValuePtr : PropertyValues)
569     Объявляет — UPropertyValue* PropertyValue = PropertyValuePtr.Get();
570     Если (!PropertyValue)
572       Переходит к следующей итерации — continue;
575     Если (FSoftObjectProperty* Prop = CastField<FSoftObjectProperty>(PropHandle->GetProperty()))
577       Объявляет — UObject* NewObj = Prop->LoadObjectPropertyValue(SinglePropWidgetDataPtr);
578       Вызывает PropertyValue->SetRecordedData(reinterpret_cast<uint8*>(&NewObj), sizeof(UObject*))
580     Иначе
582       Вызывает PropertyValue->SetRecordedData(static_cast<uint8*>(SinglePropWidgetDataPtr), PropHandle->GetProperty()->GetElementSize())
587 Вызывает RecordButton->SetVisibility(GetRecordButtonVisibility())
588 Вызывает ResetButton->SetVisibility(GetResetButtonVisibility())
```

<a id="sym-201793"></a>

## FVariantManagerPropertyNode::ResetMultipleValuesToDefault

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 591 · function

```
FReply FVariantManagerPropertyNode::ResetMultipleValuesToDefault()
```

AST · строки 591–631

```
593 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ResetPropertyValue", "Reset {0} property {0}|plural(one=capture,other=captures) to default"), PropertyValues.Num() ));
598 Объявляет — TArray<uint8> DefaultValue;
599 Перебор — for (TWeakObjectPtr<UPropertyValue> PropertyValue : PropertyValues)
601   Если (PropertyValue.IsValid())
603     Записывает в DefaultValue значение PropertyValue->GetDefaultValue()
604     Выходит из ближайшего цикла или switch — break;
608 Если (DefaultValue.Num() == 0)
610   Вызывает UE_LOGF(LogVariantManager, Error, "Failed to find a valid default value for property '%ls'", *GetDisplayName().ToString())
611   Возвращает FReply::Handled()
614 Перебор — for (TWeakObjectPtr<UPropertyValue> PropertyValue : PropertyValues)
616   Если (PropertyValue.IsValid())
618     Вызывает PropertyValue->SetRecordedData(DefaultValue.GetData(), DefaultValue.Num())
622 Если (TSharedPtr<FVariantManager> VariantManagerPtr = GetVariantManager().Pin())
624   Если (TSharedPtr<SVariantManager> VariantManagerWidget = VariantManagerPtr->GetVariantManagerWidget())
626     Вызывает VariantManagerWidget->RefreshPropertyList()
630 Возвращает FReply::Handled()
```

<a id="sym-201794"></a>

## FVariantManagerPropertyNode::RecordMultipleValues

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 633 · function

```
FReply FVariantManagerPropertyNode::RecordMultipleValues()
```

AST · строки 633–657

```
635 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("RecordedNewDataForProperty", "Recorded new data for {0} property {0}|plural(one=capture,other=captures)"), PropertyValues.Num() ));
640 Перебор — for (TWeakObjectPtr<UPropertyValue> PropertyValue : PropertyValues)
642   Если (PropertyValue.IsValid() && PropertyValue->HasValidResolve())
644     Вызывает PropertyValue->RecordDataFromResolvedObject()
648 Если (TSharedPtr<FVariantManager> VariantManagerPtr = GetVariantManager().Pin())
650   Если (TSharedPtr<SVariantManager> VariantManagerWidgetPtr = VariantManagerPtr->GetVariantManagerWidget())
652     Вызывает VariantManagerWidgetPtr->RefreshPropertyList()
656 Возвращает FReply::Handled()
```

<a id="sym-201795"></a>

## FVariantManagerPropertyNode::PropertiesHaveSameValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 659 · function

```
bool FVariantManagerPropertyNode::PropertiesHaveSameValue() const
```

AST · строки 659–680

```
661 Если (PropertyValues.Num() > 1 && PropertyValues[0].IsValid())
663   Если (UPropertyValue* FirstProp = PropertyValues[0].Get())
665     Объявляет — const TArray<uint8>& FirstPropVal = FirstProp->GetRecordedData();
666     Цикл — for (int32 Index = 1; Index < PropertyValues.Num(); ++Index)
668       Объявляет — TWeakObjectPtr<UPropertyValue> WeakPropertyValue = PropertyValues[Index];
669       Если (!WeakPropertyValue.IsValid() || !WeakPropertyValue->HasValidResolve() || WeakPropertyValue->GetRecordedData() != FirstPropVal)
673         Возвращает false
679 Возвращает true
```

<a id="sym-201796"></a>

## FVariantManagerPropertyNode::PropertiesHaveDefaultValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 682 · function

```
bool FVariantManagerPropertyNode::PropertiesHaveDefaultValue() const
```

AST · строки 682–698

```
684 Если (!PropertiesHaveSameValue())
686   Возвращает false
689 Если (PropertyValues.Num() > 0 && PropertyValues[0].IsValid())
691   Если (UPropertyValue* FirstProp = PropertyValues[0].Get())
693     Возвращает FirstProp->GetDefaultValue() == FirstProp->GetRecordedData()
697 Возвращает false
```

<a id="sym-201797"></a>

## FVariantManagerPropertyNode::PropertiesHaveCurrentValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 700 · function

```
bool FVariantManagerPropertyNode::PropertiesHaveCurrentValue() const
```

AST · строки 700–714

```
702 Перебор — for (TWeakObjectPtr<UPropertyValue> Prop : PropertyValues)
704   Если (Prop.IsValid())
706     Если (!Prop->IsRecordedDataCurrent())
708       Возвращает false
713 Возвращает true
```

<a id="sym-201798"></a>

## FVariantManagerPropertyNode::GetMultipleValuesWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 716 · function

```
TSharedRef<SWidget> FVariantManagerPropertyNode::GetMultipleValuesWidget()
```

AST · строки 716–729

```
718 Возвращает SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("MultipleValuesLabel", "Multiple Values")) .Font(FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")) .ColorAndOpacity(this, &FVariantManagerDisplayNode::GetDisplayNameColor) .ToolTipText(LOCTEXT("MultipleValuesTooltip", "The selected actors have different values for this property")) ]
```

<a id="sym-201799"></a>

## FVariantManagerPropertyNode::GetFailedToResolveWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 731 · function

```
TSharedRef<SWidget> FVariantManagerPropertyNode::GetFailedToResolveWidget(const UPropertyValue * Property)
```

AST · строки 731–761

```
733 Если (!Property)
735   Возвращает SNullWidget::NullWidget
738 Объявляет — FString ActorName;
740 Если (UVariantObjectBinding* Binding = Property->GetParent())
742   Если (AActor* Actor = Cast<AActor>(Binding->GetObject()))
744     Записывает в ActorName значение Actor->GetActorLabel()
748 Возвращает SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("FailedToResolveText", "Failed to resolve!")) .Font(FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")) .ColorAndOpacity(this, &FVariantManagerDisplayNode::GetDisplayNameColor) .ToolTipText(FText::Format( LOCTEXT("FailedToResolveTooltip", "Make sure actor '{0}' has a property with path '{1}'"), FText::FromString(ActorName), FText::FromString(Property->GetFullDisplayString()))) ]
```

<a id="sym-201800"></a>

## FVariantManagerPropertyNode::GetResetButtonVisibility

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 763 · function

```
EVisibility FVariantManagerPropertyNode::GetResetButtonVisibility() const
```

AST · строки 763–776

```
765 Объявляет — bool bNoneResolved = true;
766 Перебор — for (TWeakObjectPtr<UPropertyValue> WeakPropertyValue : PropertyValues)
768   Если (WeakPropertyValue.IsValid() && WeakPropertyValue->HasValidResolve())
770     Записывает в bNoneResolved значение false
771     Выходит из ближайшего цикла или switch — break;
775 Возвращает bNoneResolved || PropertiesHaveDefaultValue() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-201801"></a>

## FVariantManagerPropertyNode::GetRecordButtonVisibility

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.cpp, строка 778 · function

```
EVisibility FVariantManagerPropertyNode::GetRecordButtonVisibility() const
```

AST · строки 778–791

```
780 Объявляет — bool bNoneResolved = true;
781 Перебор — for (TWeakObjectPtr<UPropertyValue> WeakPropertyValue : PropertyValues)
783   Если (WeakPropertyValue.IsValid() && WeakPropertyValue->HasValidResolve())
785     Записывает в bNoneResolved значение false
786     Выходит из ближайшего цикла или switch — break;
790 Возвращает bNoneResolved || PropertiesHaveCurrentValue() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-201802"></a>

## FVariantManagerPropertyNode::FVariantManagerPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 24 · prototype

```
FVariantManagerPropertyNode::FVariantManagerPropertyNode(TArray<UPropertyValue * > InPropertyValues,TWeakPtr<FVariantManager> InVariantManager)
```

[Разбор связанной реализации](symbols-0202.md#sym-201771)

<a id="sym-201803"></a>

## FVariantManagerPropertyNode::GetPropertyValues

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 26 · function

```
const TArray<TWeakObjectPtr<UPropertyValue>> & FVariantManagerPropertyNode::GetPropertyValues() const
```

Границы Ctags · строки 26–29

```
28 Возвращает PropertyValues
```

<a id="sym-201804"></a>

## FVariantManagerPropertyNode::BuildContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 32 · prototype

```
void FVariantManagerPropertyNode::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0202.md#sym-201772)

Комментарий исходника

```
FVariantManagerDisplayNode interface
```

<a id="sym-201805"></a>

## FVariantManagerPropertyNode::GetDisplayNameToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 33 · prototype

```
FText FVariantManagerPropertyNode::GetDisplayNameToolTipText() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201773)

<a id="sym-201806"></a>

## FVariantManagerPropertyNode::GetIconOverlayBrush

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 34 · prototype

```
const FSlateBrush * FVariantManagerPropertyNode::GetIconOverlayBrush() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201774)

<a id="sym-201807"></a>

## FVariantManagerPropertyNode::GetIconToolTipText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 35 · prototype

```
FText FVariantManagerPropertyNode::GetIconToolTipText() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201775)

<a id="sym-201808"></a>

## FVariantManagerPropertyNode::GetType

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 36 · prototype

```
EVariantManagerNodeType FVariantManagerPropertyNode::GetType() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201776)

<a id="sym-201809"></a>

## FVariantManagerPropertyNode::IsReadOnly

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 37 · prototype

```
bool FVariantManagerPropertyNode::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201777)

<a id="sym-201810"></a>

## FVariantManagerPropertyNode::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 38 · prototype

```
FText FVariantManagerPropertyNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201778)

<a id="sym-201811"></a>

## FVariantManagerPropertyNode::SetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 39 · prototype

```
void FVariantManagerPropertyNode::SetDisplayName(const FText & NewDisplayName)
```

[Разбор связанной реализации](symbols-0202.md#sym-201779)

<a id="sym-201812"></a>

## FVariantManagerPropertyNode::IsSelectable

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 40 · prototype

```
bool FVariantManagerPropertyNode::IsSelectable() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201780)

<a id="sym-201813"></a>

## FVariantManagerPropertyNode::CanDrag

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 41 · function

```
bool FVariantManagerPropertyNode::CanDrag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-201814"></a>

## FVariantManagerPropertyNode::CanDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 42 · prototype

```
TOptional<EItemDropZone> FVariantManagerPropertyNode::CanDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201781)

<a id="sym-201815"></a>

## FVariantManagerPropertyNode::Drop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 43 · prototype

```
void FVariantManagerPropertyNode::Drop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-0202.md#sym-201782)

<a id="sym-201816"></a>

## FVariantManagerPropertyNode::GetVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 44 · function

```
TWeakPtr<FVariantManager> FVariantManagerPropertyNode::GetVariantManager() const
```

AST · строки 44–47

```
46 Возвращает VariantManager
```

<a id="sym-201817"></a>

## FVariantManagerPropertyNode::GetCustomOutlinerContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 53 · prototype

```
TSharedRef<SWidget> FVariantManagerPropertyNode::GetCustomOutlinerContent(TSharedPtr<SVariantManagerTableRow> InTableRow)
```

[Разбор связанной реализации](symbols-0202.md#sym-201785)

Комментарий исходника

```
Full outliner content for this property node. This includes name, splitter and value content.
```

<a id="sym-201818"></a>

## FVariantManagerPropertyNode::GetCustomValueContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 58 · prototype

```
TSharedRef<SWidget> FVariantManagerPropertyNode::GetCustomValueContent()
```

[Разбор связанной реализации](symbols-0202.md#sym-201786)

Комментарий исходника

```
Just value content for this property node.
```

<a id="sym-201819"></a>

## FVariantManagerPropertyNode::GetDisplayOrder

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 63 · prototype

```
uint32 FVariantManagerPropertyNode::GetDisplayOrder() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201787)

Комментарий исходника

```
Get the order with which the VariantManager should display this in a property list. Lower values will be shown higher up
```

<a id="sym-201820"></a>

## FVariantManagerPropertyNode::SetDisplayOrder

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 68 · prototype

```
void FVariantManagerPropertyNode::SetDisplayOrder(uint32 InDisplayOrder)
```

[Разбор связанной реализации](symbols-0202.md#sym-201788)

Комментарий исходника

```
Set the order with which the VariantManager should display this in a property list. Lower values will be shown higher up
```

<a id="sym-201821"></a>

## FVariantManagerPropertyNode::IsActorProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 73 · prototype

```
bool FVariantManagerPropertyNode::IsActorProperty() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201789)

Комментарий исходника

```
Flag if this is an Actor or Actor Component property.
```

<a id="sym-201822"></a>

## FVariantManagerPropertyNode::GetSubPath

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 78 · prototype

```
FString FVariantManagerPropertyNode::GetSubPath() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201790)

Комментарий исходника

```
Path without the property name
```

<a id="sym-201823"></a>

## FVariantManagerPropertyNode::GetPropertyName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 83 · prototype

```
FString FVariantManagerPropertyNode::GetPropertyName() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201791)

Комментарий исходника

```
Name of the property (last part of the path)
```

<a id="sym-201824"></a>

## FVariantManagerPropertyNode::UpdateRecordedDataFromSinglePropView

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 88 · prototype

```
void FVariantManagerPropertyNode::UpdateRecordedDataFromSinglePropView(TSharedPtr<ISinglePropertyView> SinglePropView)
```

[Разбор связанной реализации](symbols-0202.md#sym-201792)

Комментарий исходника

```
Callback for when user updates the property widget
```

<a id="sym-201825"></a>

## FVariantManagerPropertyNode::ResetMultipleValuesToDefault

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 91 · prototype

```
FReply FVariantManagerPropertyNode::ResetMultipleValuesToDefault()
```

[Разбор связанной реализации](symbols-0202.md#sym-201793)

Комментарий исходника

```
Reset recorded data of all property values to the CDO value
```

<a id="sym-201826"></a>

## FVariantManagerPropertyNode::RecordMultipleValues

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 94 · prototype

```
FReply FVariantManagerPropertyNode::RecordMultipleValues()
```

[Разбор связанной реализации](symbols-0202.md#sym-201794)

Комментарий исходника

```
Reset recorded data from all property values
```

<a id="sym-201827"></a>

## FVariantManagerPropertyNode::PropertiesHaveSameValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 97 · prototype

```
bool FVariantManagerPropertyNode::PropertiesHaveSameValue() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201795)

Комментарий исходника

```
Returns true if all properties have the exact same value bytes
```

<a id="sym-201828"></a>

## FVariantManagerPropertyNode::PropertiesHaveDefaultValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 100 · prototype

```
bool FVariantManagerPropertyNode::PropertiesHaveDefaultValue() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201796)

Комментарий исходника

```
Returns true if all properties have the exact same value bytes as the CDO
```

<a id="sym-201829"></a>

## FVariantManagerPropertyNode::PropertiesHaveCurrentValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 104 · prototype

```
bool FVariantManagerPropertyNode::PropertiesHaveCurrentValue() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201797)

Комментарий исходника

```
Returns true if all UPropertyValues have recorded data that matches the current value of the
properties they are tracking
```

<a id="sym-201830"></a>

## FVariantManagerPropertyNode::GetMultipleValuesWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 107 · prototype

```
TSharedRef<SWidget> FVariantManagerPropertyNode::GetMultipleValuesWidget()
```

[Разбор связанной реализации](symbols-0202.md#sym-201798)

Комментарий исходника

```
Returns a widget that is displayed when PropertyValues have different recorded data
```

<a id="sym-201831"></a>

## FVariantManagerPropertyNode::GetFailedToResolveWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 110 · prototype

```
TSharedRef<SWidget> FVariantManagerPropertyNode::GetFailedToResolveWidget(const UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0202.md#sym-201799)

Комментарий исходника

```
Returns a widget that is displayed when we fail to resolve PropertyValues
```

<a id="sym-201832"></a>

## FVariantManagerPropertyNode::RecursiveDisableOldResetButton

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 112 · prototype

```
bool FVariantManagerPropertyNode::RecursiveDisableOldResetButton(TSharedPtr<SWidget> Widget)
```

[Разбор связанной реализации](symbols-0202.md#sym-201783)

<a id="sym-201833"></a>

## FVariantManagerPropertyNode::GetResetButtonVisibility

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 114 · prototype

```
EVisibility FVariantManagerPropertyNode::GetResetButtonVisibility() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201800)

<a id="sym-201834"></a>

## FVariantManagerPropertyNode::GetRecordButtonVisibility

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 115 · prototype

```
EVisibility FVariantManagerPropertyNode::GetRecordButtonVisibility() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201801)

<a id="sym-201835"></a>

## FVariantManagerPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerPropertyNode.h, строка 117 · prototype

```
TSharedPtr<SWidget> FVariantManagerPropertyNode::GetPropertyValueWidget()
```

[Разбор связанной реализации](symbols-0202.md#sym-201784)

<a id="sym-201836"></a>

## FVariantManagerStringPropertyNode::FVariantManagerStringPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStringPropertyNode.cpp, строка 19 · function

```
FVariantManagerStringPropertyNode::FVariantManagerStringPropertyNode(TArray<UPropertyValue * > InPropertyValues,TWeakPtr<FVariantManager> InVariantManager)
```

AST · строки 19–22

```
20 Инициализирует — : FVariantManagerPropertyNode(InPropertyValues, InVariantManager)
21 Пустое тело функции.
```

<a id="sym-201837"></a>

## FVariantManagerStringPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStringPropertyNode.cpp, строка 24 · function

```
TSharedPtr<SWidget> FVariantManagerStringPropertyNode::GetPropertyValueWidget()
```

AST · строки 24–152

```
26 Если (PropertyValues.Num() < 1)
28   Вызывает UE_LOGF(LogVariantManager, Error, "PropertyNode has no UPropertyValues!")
29   Возвращает SNew(SBox)
33 Объявляет — UPropertyValue* FirstPropertyValue = PropertyValues[0].Get();
34 Объявляет — uint32 FirstPropHash = FirstPropertyValue->GetPropertyPathHash();
35 Перебор — for (TWeakObjectPtr<UPropertyValue> PropertyValue : PropertyValues)
37   Если (!PropertyValue.IsValid())
39     Вызывает UE_LOGF(LogVariantManager, Error, "PropertyValue was invalid!")
40     Возвращает SNew(SBox)
43   Если (PropertyValue.Get()->GetPropertyPathHash() != FirstPropHash)
45     Вызывает UE_LOGF(LogVariantManager, Error, "A PropertyNode's PropertyValue array describes properties with different paths!")
46     Возвращает SNew(SBox)
51 Объявляет — bool bAtLeastOneResolved = false;
52 Перебор — for (TWeakObjectPtr<UPropertyValue> WeakPropertyValue : PropertyValues)
54   Объявляет — UPropertyValue* PropValRaw = WeakPropertyValue.Get();
55   Если (PropValRaw->Resolve())
57     Если (!PropValRaw->HasRecordedData())
59       Вызывает PropValRaw->RecordDataFromResolvedObject()
62     Записывает в bAtLeastOneResolved значение true
65 Если (!bAtLeastOneResolved)
67   Возвращает GetFailedToResolveWidget(FirstPropertyValue)
71 Если (!PropertiesHaveSameValue())
73   Возвращает GetMultipleValuesWidget()
76 Объявляет — FSinglePropertyParams InitParams;
77 Записывает в InitParams.NamePlacement значение EPropertyNamePlacement::Hidden
79 Объявляет — UPropertyTemplateObject* Template = NewObject<UPropertyTemplateObject>(GetTransientPackage());
80 Вызывает SinglePropertyViewTemplate.Reset(Template)
84 Объявляет — FObjectProperty* TemplateObjectProp = nullptr;
85 Если (FirstPropertyValue->GetPropertyClass() == FObjectProperty::StaticClass())
87   Цикл — for (TFieldIterator<FObjectProperty> PropertyIterator(Template->GetClass()); PropertyIterator; ++PropertyIterator)
89     Записывает в TemplateObjectProp значение *PropertyIterator
97 Если (TemplateObjectProp)
99   Записывает в TemplateObjectProp->PropertyClass значение FirstPropertyValue->GetObjectPropertyObjectClass()
102 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
103 Объявляет — TSharedPtr<ISinglePropertyView> SinglePropView = PropertyEditorModule.CreateSingleProperty( SinglePropertyViewTemplate.Get(), UPropertyTemplateObject::GetPropertyNameFromClass(FirstPropertyValue->GetPropertyClass()), InitParams);
108 Если (TemplateObjectProp)
110   Записывает в TemplateObjectProp->PropertyClass значение UObject::StaticClass()
113 Если (!SinglePropView)
115   Возвращает SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("UnsupportedPropertyType", "Unsupported property type!")) .Font(FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")) .ColorAndOpacity(this, &FVariantManagerDisplayNode::GetDisplayNameColor) .ToolTipText(FText::Format( LOCTEXT("UnsupportedPropertyTypeTooltip", "Properties of class '{0}' can't be captured yet!"), FText::FromString(FirstPropertyValue->GetPropertyClass()->GetName()))) ]
129 Вызывает RecursiveDisableOldResetButton(SinglePropView)
133 Объявляет — TSharedPtr<IPropertyHandle> PropHandle = SinglePropView->GetPropertyHandle();
134 Если (FirstPropertyValue->GetPropertyClass()->IsChildOf(FStrProperty::StaticClass()))
136   Вызывает PropHandle->SetValue(FirstPropertyValue->GetStrPropertyString(), EPropertyValueSetFlags::NotTransactable)
138 Иначе
138   Если (FirstPropertyValue->GetPropertyClass()->IsChildOf(FNameProperty::StaticClass()))
140     Вызывает PropHandle->SetValue(FirstPropertyValue->GetNamePropertyName(), EPropertyValueSetFlags::NotTransactable)
142   Иначе
142     Если (FirstPropertyValue->GetPropertyClass()->IsChildOf(FTextProperty::StaticClass()))
144       Вызывает PropHandle->SetValue(FirstPropertyValue->GetTextPropertyText(), EPropertyValueSetFlags::NotTransactable)
149 Вызывает PropHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FVariantManagerStringPropertyNode::UpdateRecordedDataFromSinglePropView, SinglePropView))
151 Возвращает SinglePropView
```

<a id="sym-201838"></a>

## FVariantManagerStringPropertyNode::UpdateRecordedDataFromSinglePropView

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStringPropertyNode.cpp, строка 154 · function

```
void FVariantManagerStringPropertyNode::UpdateRecordedDataFromSinglePropView(TSharedPtr<ISinglePropertyView> SinglePropView)
```

AST · строки 154–184

```
156 Объявляет — TSharedPtr<IPropertyHandle> PropHandle = SinglePropView->GetPropertyHandle();
157 Перебор — for (TWeakObjectPtr<UPropertyValue> PropertyValue : PropertyValues)
159   Если (PropertyValue.IsValid())
161     Если (PropertyValue->GetPropertyClass()->IsChildOf(FStrProperty::StaticClass()))
163       Объявляет — FString CurValue;
164       Вызывает PropHandle->GetValue(CurValue)
165       Вызывает PropertyValue.Get()->SetRecordedData((uint8*)&CurValue, sizeof(FString))
167     Иначе
167       Если (PropertyValue->GetPropertyClass()->IsChildOf(FNameProperty::StaticClass()))
169         Объявляет — FName CurValue;
170         Вызывает PropHandle->GetValue(CurValue)
171         Вызывает PropertyValue.Get()->SetRecordedData((uint8*)&CurValue, sizeof(FName))
173       Иначе
173         Если (PropertyValue->GetPropertyClass()->IsChildOf(FTextProperty::StaticClass()))
175           Объявляет — FText CurValue;
176           Вызывает PropHandle->GetValue(CurValue)
177           Вызывает PropertyValue.Get()->SetRecordedData((uint8*)&CurValue, sizeof(FText))
182 Вызывает RecordButton->SetVisibility(GetRecordButtonVisibility())
183 Вызывает ResetButton->SetVisibility(GetResetButtonVisibility())
```

<a id="sym-201839"></a>

## FVariantManagerStringPropertyNode::FVariantManagerStringPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStringPropertyNode.h, строка 25 · prototype

```
FVariantManagerStringPropertyNode::FVariantManagerStringPropertyNode(TArray<UPropertyValue * > InPropertyValues,TWeakPtr<FVariantManager> InVariantManager)
```

[Разбор связанной реализации](symbols-0202.md#sym-201836)

<a id="sym-201840"></a>

## FVariantManagerStringPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStringPropertyNode.h, строка 29 · prototype

```
TSharedPtr<SWidget> FVariantManagerStringPropertyNode::GetPropertyValueWidget()
```

[Разбор связанной реализации](symbols-0202.md#sym-201837)

<a id="sym-201841"></a>

## FVariantManagerStringPropertyNode::UpdateRecordedDataFromSinglePropView

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStringPropertyNode.h, строка 32 · prototype

```
void FVariantManagerStringPropertyNode::UpdateRecordedDataFromSinglePropView(TSharedPtr<ISinglePropertyView> SinglePropView)
```

[Разбор связанной реализации](symbols-0202.md#sym-201838)

Комментарий исходника

```
Callback for when user updates the property widget
```

<a id="sym-201842"></a>

## GetLabel

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 17 · function

```
TSharedRef<SWidget> GetLabel(const FNumericProperty * InProp)
```

AST · строки 17–44

```
19 Объявляет — FString PropName = InProp->GetName();
21 Объявляет — static FString RName = FString(TEXT("R"));
22 Объявляет — static FString XName = FString(TEXT("X"));
23 Объявляет — static FString GName = FString(TEXT("G"));
24 Объявляет — static FString YName = FString(TEXT("Y"));
25 Объявляет — static FString BName = FString(TEXT("B"));
26 Объявляет — static FString ZName = FString(TEXT("Z"));
28 Объявляет — const FLinearColor* Background = &FLinearColor::Transparent;
30 Если (PropName == RName || PropName == XName)
32   Записывает в Background значение &SNumericEntryBox<uint8>::RedLabelBackgroundColor
34 Иначе
34   Если (PropName == GName || PropName == YName)
36     Записывает в Background значение &SNumericEntryBox<uint8>::GreenLabelBackgroundColor
38   Иначе
38     Если (PropName == BName || PropName == ZName)
40       Записывает в Background значение &SNumericEntryBox<uint8>::BlueLabelBackgroundColor
43 Возвращает SNumericEntryBox<int32>::BuildNarrowColorLabel( *Background )
```

<a id="sym-201843"></a>

## ExtractNumericMetadata

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 47 · function

```
void ExtractNumericMetadata(FProperty * Property,TOptional<NumericType> & MinValue,TOptional<NumericType> & MaxValue,TOptional<NumericType> & SliderMinValue,TOptional<NumericType> & SliderMaxValue,NumericType & SliderExponent,NumericType & Delta,float & ShiftMultiplier,float & CtrlMultiplier,bool & SupportDynamicSliderMaxValue,bool & SupportDynamicSliderMinValue)
```

AST · строки 47–118

```
49 Объявляет — const FString& MetaUIMinString = Property->GetMetaData(TEXT("UIMin"));
50 Объявляет — const FString& MetaUIMaxString = Property->GetMetaData(TEXT("UIMax"));
51 Объявляет — const FString& SliderExponentString = Property->GetMetaData(TEXT("SliderExponent"));
52 Объявляет — const FString& DeltaString = Property->GetMetaData(TEXT("Delta"));
53 Объявляет — const FString& ShiftMultiplierString = Property->GetMetaData(TEXT("ShiftMultiplier"));
54 Объявляет — const FString& CtrlMultiplierString = Property->GetMetaData(TEXT("CtrlMultiplier"));
55 Объявляет — const FString& SupportDynamicSliderMaxValueString = Property->GetMetaData(TEXT("SupportDynamicSliderMaxValue"));
56 Объявляет — const FString& SupportDynamicSliderMinValueString = Property->GetMetaData(TEXT("SupportDynamicSliderMinValue"));
57 Объявляет — const FString& ClampMinString = Property->GetMetaData(TEXT("ClampMin"));
58 Объявляет — const FString& ClampMaxString = Property->GetMetaData(TEXT("ClampMax"));
61 Объявляет — const FString& UIMinString = MetaUIMinString.Len() ? MetaUIMinString : ClampMinString;
62 Объявляет — const FString& UIMaxString = MetaUIMaxString.Len() ? MetaUIMaxString : ClampMaxString;
64 Объявляет — NumericType ClampMin = TNumericLimits<NumericType>::Lowest();
65 Объявляет — NumericType ClampMax = TNumericLimits<NumericType>::Max();
67 Если (!ClampMinString.IsEmpty())
69   Вызывает TTypeFromString<NumericType>::FromString(ClampMin, *ClampMinString)
72 Если (!ClampMaxString.IsEmpty())
74   Вызывает TTypeFromString<NumericType>::FromString(ClampMax, *ClampMaxString)
77 Объявляет — NumericType UIMin = TNumericLimits<NumericType>::Lowest();
78 Объявляет — NumericType UIMax = TNumericLimits<NumericType>::Max();
79 Вызывает TTypeFromString<NumericType>::FromString(UIMin, *UIMinString)
80 Вызывает TTypeFromString<NumericType>::FromString(UIMax, *UIMaxString)
82 Записывает в SliderExponent значение NumericType(1)
84 Если (SliderExponentString.Len())
86   Вызывает TTypeFromString<NumericType>::FromString(SliderExponent, *SliderExponentString)
89 Записывает в Delta значение NumericType(0)
91 Если (DeltaString.Len())
93   Вызывает TTypeFromString<NumericType>::FromString(Delta, *DeltaString)
96 Записывает в ShiftMultiplier значение 10.f
97 Если (ShiftMultiplierString.Len())
99   Вызывает TTypeFromString<float>::FromString(ShiftMultiplier, *ShiftMultiplierString)
102 Записывает в CtrlMultiplier значение 0.1f
103 Если (CtrlMultiplierString.Len())
105   Вызывает TTypeFromString<float>::FromString(CtrlMultiplier, *CtrlMultiplierString)
108 Объявляет — const NumericType ActualUIMin = FMath::Max(UIMin, ClampMin);
109 Объявляет — const NumericType ActualUIMax = FMath::Min(UIMax, ClampMax);
111 Записывает в MinValue значение ClampMinString.Len() ? ClampMin : TOptional<NumericType>()
112 Записывает в MaxValue значение ClampMaxString.Len() ? ClampMax : TOptional<NumericType>()
113 Записывает в SliderMinValue значение (UIMinString.Len()) ? ActualUIMin : TOptional<NumericType>()
114 Записывает в SliderMaxValue значение (UIMaxString.Len()) ? ActualUIMax : TOptional<NumericType>()
116 Записывает в SupportDynamicSliderMaxValue значение SupportDynamicSliderMaxValueString.Len() > 0 && SupportDynamicSliderMaxValueString.ToBool()
117 Записывает в SupportDynamicSliderMinValue значение SupportDynamicSliderMinValueString.Len() > 0 && SupportDynamicSliderMinValueString.ToBool()
```

<a id="sym-201844"></a>

## FVariantManagerStructPropertyNode::GenerateFloatEntryBox

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 123 · function

```
TSharedRef<SWidget> FVariantManagerStructPropertyNode::GenerateFloatEntryBox(FNumericProperty * Prop,int32 RecordedElementSize,int32 Offset)
```

AST с фрагментами · строки 123–159

```
125 Объявляет — TOptional<F> MinValue, MaxValue, SliderMinValue, SliderMaxValue;
126 Объявляет — F SliderExponent, Delta;
127 Объявляет — float ShiftMultiplier = 10.f;
128 Объявляет — float CtrlMultiplier = 0.1f;
129 Объявляет — bool SupportDynamicSliderMaxValue = false;
130 Объявляет — bool SupportDynamicSliderMinValue = false;
132 Вызывает ExtractNumericMetadata(Prop, MinValue, MaxValue, SliderMinValue, SliderMaxValue, SliderExponent, Delta, ShiftMultiplier, CtrlMultiplier, SupportDynamicSliderMaxValue, SupportDynamicSliderMinValue)
134 Возвращает SNew(SNumericEntryBox<double>) .AllowSpin(true) .Font( FAppStyle::GetFontStyle( "PropertyWindow.NormalFont" ) ) .OnBeginSliderMovement(this, &FVariantManagerStructPropertyNode::OnBeginSliderMovement, Prop) .OnEndSliderMovement(this, &FVariantManagerStructPropertyNode::OnFloatEndSliderMovement, Prop, RecordedElementSize, Offset) .OnValueChanged(this, &FVariantManagerStructPropertyNode::OnFloatValueChanged, Prop) .OnValueCommitted(this, &FVariantManagerStructPropertyNode::OnFloatPropCommitted, Prop, RecordedElementSize, Offset) .Value(this, &FVariantManagerStructPropertyNode::GetFloatValueFromCache, Prop) .UndeterminedString(LOCTEXT("MultipleValuesLabel", "Multiple Values")) .ShiftMultiplier(ShiftMultiplier) .CtrlMultiplier(CtrlMultiplier) .SupportDynamicSliderMaxValue(SupportDynamicSliderMaxValue) .SupportDynamicSliderMinValue(SupportDynamicSliderMinValue) .MinValue(GET_OR_EMPTY(MinValue, double)) .MaxValue(GET_OR_EMPTY(MaxValue, double)) .MinSliderValue(GET_OR_EMPTY(SliderMinValue, double)) .MaxSliderValue(GET_OR_EMPTY(SliderMaxValue, double)) .SliderExponent(SliderExponent) .Delta(Delta) .LabelPadding( FMargin( 3 ) ) .LabelLocation( SNumericEntryBox<double>::ELabelLocation::Inside ) .Label() [ GetLabel(Prop) ]
```

<a id="sym-201845"></a>

## FVariantManagerStructPropertyNode::GenerateSignedEntryBox

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 162 · function

```
TSharedRef<SWidget> FVariantManagerStructPropertyNode::GenerateSignedEntryBox(FNumericProperty * Prop,int32 Offset)
```

AST · строки 162–198

```
164 Объявляет — TOptional<S> MinValue, MaxValue, SliderMinValue, SliderMaxValue;
165 Объявляет — S SliderExponent, Delta;
166 Объявляет — float ShiftMultiplier = 10.f;
167 Объявляет — float CtrlMultiplier = 0.1f;
168 Объявляет — bool SupportDynamicSliderMaxValue = false;
169 Объявляет — bool SupportDynamicSliderMinValue = false;
171 Вызывает ExtractNumericMetadata(Prop, MinValue, MaxValue, SliderMinValue, SliderMaxValue, SliderExponent, Delta, ShiftMultiplier, CtrlMultiplier, SupportDynamicSliderMaxValue, SupportDynamicSliderMinValue)
173 Возвращает SNew(SNumericEntryBox<int64>) .AllowSpin(true) .Font( FAppStyle::GetFontStyle( "PropertyWindow.NormalFont" ) ) .OnBeginSliderMovement(this, &FVariantManagerStructPropertyNode::OnBeginSliderMovement, Prop) .OnEndSliderMovement(this, &FVariantManagerStructPropertyNode::OnSignedEndSliderMovement, Prop, Offset) .OnValueChanged(this, &FVariantManagerStructPropertyNode::OnSignedValueChanged, Prop) .OnValueCommitted(this, &FVariantManagerStructPropertyNode::OnSignedPropCommitted, Prop, Offset) .Value(this, &FVariantManagerStructPropertyNode::GetSignedValueFromCache, Prop) .UndeterminedString(LOCTEXT("MultipleValuesLabel", "Multiple Values")) .ShiftMultiplier(ShiftMultiplier) .CtrlMultiplier(CtrlMultiplier) .SupportDynamicSliderMaxValue(SupportDynamicSliderMaxValue) .SupportDynamicSliderMinValue(SupportDynamicSliderMinValue) .MinValue(GET_OR_EMPTY(MinValue, int64)) .MaxValue(GET_OR_EMPTY(MaxValue, int64)) .MinSliderValue(GET_OR_EMPTY(SliderMinValue, int64)) .MaxSliderValue(GET_OR_EMPTY(SliderMaxValue, int64)) .SliderExponent(SliderExponent) .Delta(Delta) .LabelPadding( FMargin( 3 ) ) .LabelLocation( SNumericEntryBox<int64>::ELabelLocation::Inside ) .Label() [ GetLabel(Prop) ]
```

<a id="sym-201846"></a>

## FVariantManagerStructPropertyNode::GenerateUnsignedEntryBox

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 201 · function

```
TSharedRef<SWidget> FVariantManagerStructPropertyNode::GenerateUnsignedEntryBox(FNumericProperty * Prop,int32 Offset)
```

AST · строки 201–237

```
203 Объявляет — TOptional<U> MinValue, MaxValue, SliderMinValue, SliderMaxValue;
204 Объявляет — U SliderExponent, Delta;
205 Объявляет — float ShiftMultiplier = 10.f;
206 Объявляет — float CtrlMultiplier = 0.1f;
207 Объявляет — bool SupportDynamicSliderMaxValue = false;
208 Объявляет — bool SupportDynamicSliderMinValue = false;
210 Вызывает ExtractNumericMetadata(Prop, MinValue, MaxValue, SliderMinValue, SliderMaxValue, SliderExponent, Delta, ShiftMultiplier, CtrlMultiplier, SupportDynamicSliderMaxValue, SupportDynamicSliderMinValue)
212 Возвращает SNew(SNumericEntryBox<uint64>) .AllowSpin(true) .Font( FAppStyle::GetFontStyle( "PropertyWindow.NormalFont" ) ) .OnBeginSliderMovement(this, &FVariantManagerStructPropertyNode::OnBeginSliderMovement, Prop) .OnEndSliderMovement(this, &FVariantManagerStructPropertyNode::OnUnsignedEndSliderMovement, Prop, Offset) .OnValueChanged(this, &FVariantManagerStructPropertyNode::OnUnsignedValueChanged, Prop) .OnValueCommitted(this, &FVariantManagerStructPropertyNode::OnUnsignedPropCommitted, Prop, Offset) .Value(this, &FVariantManagerStructPropertyNode::GetUnsignedValueFromCache, Prop) .UndeterminedString(LOCTEXT("MultipleValuesLabel", "Multiple Values")) .ShiftMultiplier(ShiftMultiplier) .CtrlMultiplier(CtrlMultiplier) .SupportDynamicSliderMaxValue(SupportDynamicSliderMaxValue) .SupportDynamicSliderMinValue(SupportDynamicSliderMinValue) .MinValue(GET_OR_EMPTY(MinValue, uint64)) .MaxValue(GET_OR_EMPTY(MaxValue, uint64)) .MinSliderValue(GET_OR_EMPTY(SliderMinValue, uint64)) .MaxSliderValue(GET_OR_EMPTY(SliderMaxValue, uint64)) .SliderExponent(SliderExponent) .Delta(Delta) .LabelPadding( FMargin( 3 ) ) .LabelLocation( SNumericEntryBox<uint64>::ELabelLocation::Inside ) .Label() [ GetLabel(Prop) ]
```

<a id="sym-201847"></a>

## FVariantManagerStructPropertyNode::FVariantManagerStructPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 239 · function

```
FVariantManagerStructPropertyNode::FVariantManagerStructPropertyNode(TArray<UPropertyValue * > InPropertyValues,TWeakPtr<FVariantManager> InVariantManager)
```

AST · строки 239–242

```
240 Инициализирует — : FVariantManagerPropertyNode(InPropertyValues, InVariantManager)
241 Пустое тело функции.
```

<a id="sym-201848"></a>

## FVariantManagerStructPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 244 · function

```
TSharedPtr<SWidget> FVariantManagerStructPropertyNode::GetPropertyValueWidget()
```

AST · строки 244–455

```
246 Если (PropertyValues.Num() < 1)
248   Вызывает UE_LOGF(LogVariantManager, Error, "PropertyNode has no UPropertyValues!")
249   Возвращает SNew(SBox)
253 Объявляет — UPropertyValue* FirstPropertyValue = PropertyValues[0].Get();
254 Объявляет — uint32 FirstPropHash = FirstPropertyValue->GetPropertyPathHash();
255 Перебор — for (TWeakObjectPtr<UPropertyValue> PropertyValue : PropertyValues)
257   Если (!PropertyValue.IsValid())
259     Вызывает UE_LOGF(LogVariantManager, Error, "PropertyValue was invalid!")
260     Возвращает SNew(SBox)
263   Если (PropertyValue.Get()->GetPropertyPathHash() != FirstPropHash)
265     Вызывает UE_LOGF(LogVariantManager, Error, "A PropertyNode's PropertyValue array describes properties with different paths!")
266     Возвращает SNew(SBox)
271 Объявляет — bool bAtLeastOneResolved = false;
272 Перебор — for (TWeakObjectPtr<UPropertyValue> WeakPropertyValue : PropertyValues)
274   Объявляет — UPropertyValue* PropValRaw = WeakPropertyValue.Get();
275   Если (PropValRaw->Resolve())
277     Если (!PropValRaw->HasRecordedData())
279       Вызывает PropValRaw->RecordDataFromResolvedObject()
282     Записывает в bAtLeastOneResolved значение true
285 Если (!bAtLeastOneResolved)
287   Возвращает GetFailedToResolveWidget(FirstPropertyValue)
290 Объявляет — TArray<uint8> FirstRecordedData = FirstPropertyValue->GetRecordedData();
292 Объявляет — UScriptStruct* StructClassToEdit = FirstPropertyValue->GetStructPropertyStruct();
295 Объявляет — bool bIsRotator = (StructClassToEdit->GetFName() == NAME_Rotator);
296 Если (bIsRotator)
298   Объявляет — static UPackage* CoreUObjectPkg = FindObjectChecked<UPackage>(nullptr, TEXT("/Script/CoreUObject"));
299   Записывает в StructClassToEdit значение FindObjectChecked<UScriptStruct>(CoreUObjectPkg, TEXT("Vector"))
302 Объявляет — TSharedPtr<SHorizontalBox> HorizBox = SNew(SHorizontalBox);
303 Объявляет — FMargin CommonMargin = FMargin(0.0f, 0.0f, 3.0f, 0.0f);
305 Объявляет — FMargin LastMargin = CommonMargin;
306 Записывает в LastMargin.Right значение 4.0f
308 Объявляет — FNumericProperty* LastProp = nullptr;
309 Цикл — for (TFieldIterator<FNumericProperty> NumPropIter(StructClassToEdit); NumPropIter; ++NumPropIter)
311   Записывает в LastProp значение *NumPropIter
314 Цикл — for (TFieldIterator<FNumericProperty> NumPropIter(StructClassToEdit); NumPropIter; ++NumPropIter)
316   Объявляет — FNumericProperty* Prop = *NumPropIter;
319   Объявляет — int32 Size = Prop->GetElementSize();
320   Объявляет — int32 Offset = Prop->GetOffset_ForInternal();
321   Объявляет — bool bSameValue = true;
325   Объявляет — const size_t RotatorElementSize = sizeof(FRotator().Roll);
326   Если (bIsRotator)
328     Объявляет — const size_t VectorElementSize = sizeof( FVector().X );
330     Выбор ветви — switch (Offset)
332       Ветка 0
333         Записывает в Offset значение 2 * RotatorElementSize
334         Выходит из ближайшего цикла или switch — break;
335       Ветка VectorElementSize
336         Записывает в Offset значение 0
337         Выходит из ближайшего цикла или switch — break;
338       Ветка VectorElementSize * 2
339         Записывает в Offset значение RotatorElementSize
340         Выходит из ближайшего цикла или switch — break;
341       Ветка default
342         Вызывает check(false)
343         Выходит из ближайшего цикла или switch — break;
349   Объявляет — const size_t RecordedElementSize = bIsRotator ? RotatorElementSize : Prop->GetElementSize();
351   Объявляет — FMargin& MarginToUse = (Prop == LastProp) ? LastMargin : CommonMargin;
353   Если (Prop->IsFloatingPoint())
355     Объявляет — TOptional<double>& StoredValue = FloatValues.FindOrAdd(Prop);
356     Записывает в StoredValue значение GetFloatValueFromPropertyValue(Prop, RecordedElementSize, Offset)
358     Объявляет — TSharedPtr<SWidget> EntryBox = nullptr;
359     Выбор ветви — switch (Size)
361       Ветка sizeof(float)
362         Записывает в EntryBox значение GenerateFloatEntryBox<float>(Prop, RecordedElementSize, Offset)
363         Выходит из ближайшего цикла или switch — break;
364       Ветка sizeof(double)
365         Записывает в EntryBox значение GenerateFloatEntryBox<double>(Prop, RecordedElementSize, Offset)
366         Выходит из ближайшего цикла или switch — break;
367       Ветка default
368         Выходит из ближайшего цикла или switch — break;
371     Если (EntryBox.IsValid())
373       Операция — HorizBox->AddSlot() .Padding(MarginToUse) [ EntryBox.ToSharedRef() ]
381   Иначе
381     Если (Prop->CanHoldValue(-1))
383       Объявляет — TOptional<int64>& StoredValue = SignedValues.FindOrAdd(Prop);
384       Записывает в StoredValue значение GetSignedValueFromPropertyValue(Prop, Offset)
386       Объявляет — TSharedPtr<SWidget> EntryBox = nullptr;
387       Выбор ветви — switch (Size)
389         Ветка sizeof(int8)
390           Записывает в EntryBox значение GenerateSignedEntryBox<int8>(Prop, Offset)
391           Выходит из ближайшего цикла или switch — break;
392         Ветка sizeof(int16)
393           Записывает в EntryBox значение GenerateSignedEntryBox<int16>(Prop, Offset)
394           Выходит из ближайшего цикла или switch — break;
395         Ветка sizeof(int32)
396           Записывает в EntryBox значение GenerateSignedEntryBox<int32>(Prop, Offset)
397           Выходит из ближайшего цикла или switch — break;
398         Ветка sizeof(int64)
399           Записывает в EntryBox значение GenerateSignedEntryBox<int64>(Prop, Offset)
400           Выходит из ближайшего цикла или switch — break;
401         Ветка default
402           Выходит из ближайшего цикла или switch — break;
405       Если (EntryBox.IsValid())
407         Операция — HorizBox->AddSlot() .Padding(MarginToUse) [ EntryBox.ToSharedRef() ]
415     Иначе
417       Объявляет — TOptional<uint64>& StoredValue = UnsignedValues.FindOrAdd(Prop);
418       Записывает в StoredValue значение GetUnsignedValueFromPropertyValue(Prop, Offset)
420       Объявляет — TSharedPtr<SWidget> EntryBox = nullptr;
421       Выбор ветви — switch (Size)
423         Ветка sizeof(uint8)
424           Записывает в EntryBox значение GenerateUnsignedEntryBox<uint8>(Prop, Offset)
425           Выходит из ближайшего цикла или switch — break;
426         Ветка sizeof(uint16)
427           Записывает в EntryBox значение GenerateUnsignedEntryBox<uint16>(Prop, Offset)
428           Выходит из ближайшего цикла или switch — break;
429         Ветка sizeof(uint32)
430           Записывает в EntryBox значение GenerateUnsignedEntryBox<uint32>(Prop, Offset)
431           Выходит из ближайшего цикла или switch — break;
432         Ветка sizeof(uint64)
433           Записывает в EntryBox значение GenerateUnsignedEntryBox<uint64>(Prop, Offset)
434           Выходит из ближайшего цикла или switch — break;
435         Ветка default
436           Выходит из ближайшего цикла или switch — break;
439       Если (EntryBox.IsValid())
441         Операция — HorizBox->AddSlot() .Padding(MarginToUse) [ EntryBox.ToSharedRef() ]
450 Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) // Extra padding to match the internal padding of single property nodes [ HorizBox.ToSharedRef() ]
```

<a id="sym-201849"></a>

## FVariantManagerStructPropertyNode::OnFloatPropCommitted

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 457 · function

```
void FVariantManagerStructPropertyNode::OnFloatPropCommitted(double InValue,ETextCommit::Type InCommitType,FNumericProperty * Prop,int32 RecordedElementSize,int32 Offset)
```

AST · строки 457–520

```
459 Если (!Prop || PropertyValues.Num() < 1 || !PropertyValues[0].IsValid())
461   Завершает вызов без значения
464 Объявляет — UPropertyValue* FirstPropertyValue = PropertyValues[0].Get();
466 Объявляет — const TArray<uint8>& RecordedBytes = FirstPropertyValue->GetRecordedData();
468 Объявляет — TArray<uint8> InValueBytes;
469 Вызывает InValueBytes.SetNumUninitialized( RecordedElementSize )
471 Выбор ветви — switch ( RecordedElementSize )
473   Ветка sizeof(float)
475     Объявляет — const float OldValue = *( reinterpret_cast< const float* >( RecordedBytes.GetData() + Offset ) );
476     Объявляет — const float CastValue = static_cast< float >( InValue );
478     Если ( OldValue == CastValue )
480       Завершает вызов без значения
483     Вызывает FMemory::Memcpy(InValueBytes.GetData(), (uint8*)(&CastValue), RecordedElementSize )
484     Выходит из ближайшего цикла или switch — break;
486   Ветка sizeof(double)
488     Объявляет — const double OldValue = *( reinterpret_cast< const double* >( RecordedBytes.GetData() + Offset ) );
490     Если ( OldValue == InValue )
492       Завершает вызов без значения
495     Вызывает FMemory::Memcpy(InValueBytes.GetData(), (uint8*)(&InValue), RecordedElementSize )
496     Выходит из ближайшего цикла или switch — break;
498   Ветка default
499     Вызывает UE_LOGF(LogVariantManager, Error, "Float property has unhandled size %d!", RecordedElementSize )
500     Завершает вызов без значения
503 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("EditCapturedProperty", "Edit captured property '{0}'"), FText::FromName(FirstPropertyValue->GetPropertyName())));
507 Объявляет — TOptional<double>& StoredVal = FloatValues.FindOrAdd(Prop);
508 Записывает в StoredVal значение InValue
510 Перебор — for (TWeakObjectPtr<UPropertyValue> PropertyValue : PropertyValues)
512   Если (PropertyValue.IsValid())
514     Вызывает PropertyValue.Get()->SetRecordedData(InValueBytes.GetData(), RecordedElementSize, Offset)
518 Вызывает RecordButton->SetVisibility(GetRecordButtonVisibility())
519 Вызывает ResetButton->SetVisibility(GetResetButtonVisibility())
```

<a id="sym-201850"></a>

## FVariantManagerStructPropertyNode::OnSignedPropCommitted

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 522 · function

```
void FVariantManagerStructPropertyNode::OnSignedPropCommitted(int64 InValue,ETextCommit::Type InCommitType,FNumericProperty * Prop,int32 Offset)
```

AST · строки 522–589

```
524 Если (!Prop || PropertyValues.Num() < 1 || !PropertyValues[0].IsValid())
526   Завершает вызов без значения
529 Объявляет — UPropertyValue* FirstPropertyValue = PropertyValues[0].Get();
530 Объявляет — int32 Size = Prop->GetElementSize();
531 Объявляет — TArray<uint8> InValueBytes;
532 Вызывает InValueBytes.SetNumUninitialized(Size)
535 Объявляет — const TArray<uint8>& RecordedBytes = FirstPropertyValue->GetRecordedData();
536 Объявляет — int64 OldValue = Prop->GetSignedIntPropertyValue(RecordedBytes.GetData() + Offset);
537 Если (OldValue == InValue)
539   Завершает вызов без значения
542 Выбор ветви — switch (Size)
544   Ветка sizeof(int8)
546     Объявляет — int8 CastValue = static_cast<int8>(InValue);
547     Вызывает FMemory::Memcpy(InValueBytes.GetData(), (uint8*)(&CastValue), Size)
549   Ветка sizeof(int16)
551     Объявляет — int16 CastValue = static_cast<int16>(InValue);
552     Вызывает FMemory::Memcpy(InValueBytes.GetData(), (uint8*)(&CastValue), Size)
553     Выходит из ближайшего цикла или switch — break;
555   Ветка sizeof(int32)
557     Объявляет — int32 CastValue = static_cast<int32>(InValue);
558     Вызывает FMemory::Memcpy(InValueBytes.GetData(), (uint8*)(&CastValue), Size)
559     Выходит из ближайшего цикла или switch — break;
561   Ветка sizeof(int64)
563     Объявляет — int64 CastValue = static_cast<int64>(InValue);
564     Вызывает FMemory::Memcpy(InValueBytes.GetData(), (uint8*)(&CastValue), Size)
565     Выходит из ближайшего цикла или switch — break;
567   Ветка default
568     Вызывает UE_LOGF(LogVariantManager, Error, "Signed int property has unhandled size %d!", Size)
569     Завершает вызов без значения
572 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("StructPropertyNodeUpdateRecordedData", "Capture new data from property capture '{0}'"), FText::FromName(FirstPropertyValue->GetPropertyName())));
576 Объявляет — TOptional<int64>& StoredVal = SignedValues.FindOrAdd(Prop);
577 Записывает в StoredVal значение InValue
579 Перебор — for (TWeakObjectPtr<UPropertyValue> PropertyValue : PropertyValues)
581   Если (PropertyValue.IsValid())
583     Вызывает PropertyValue.Get()->SetRecordedData(InValueBytes.GetData(), Size, Offset)
587 Вызывает RecordButton->SetVisibility(GetRecordButtonVisibility())
588 Вызывает ResetButton->SetVisibility(GetResetButtonVisibility())
```

<a id="sym-201851"></a>

## FVariantManagerStructPropertyNode::OnUnsignedPropCommitted

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 591 · function

```
void FVariantManagerStructPropertyNode::OnUnsignedPropCommitted(uint64 InValue,ETextCommit::Type InCommitType,FNumericProperty * Prop,int32 Offset)
```

AST · строки 591–658

```
593 Если (!Prop || PropertyValues.Num() < 1 || !PropertyValues[0].IsValid())
595   Завершает вызов без значения
598 Объявляет — UPropertyValue* FirstPropertyValue = PropertyValues[0].Get();
599 Объявляет — int32 Size = Prop->GetElementSize();
600 Объявляет — TArray<uint8> InValueBytes;
601 Вызывает InValueBytes.SetNumUninitialized(Size)
604 Объявляет — const TArray<uint8>& RecordedBytes = FirstPropertyValue->GetRecordedData();
605 Объявляет — uint64 OldValue = Prop->GetUnsignedIntPropertyValue(RecordedBytes.GetData() + Offset);
606 Если (OldValue == InValue)
608   Завершает вызов без значения
611 Выбор ветви — switch (Size)
613   Ветка sizeof(uint8)
615     Объявляет — uint8 CastValue = static_cast<uint8>(InValue);
616     Вызывает FMemory::Memcpy(InValueBytes.GetData(), (uint8*)(&CastValue), Size)
618   Ветка sizeof(uint16)
620     Объявляет — uint16 CastValue = static_cast<uint16>(InValue);
621     Вызывает FMemory::Memcpy(InValueBytes.GetData(), (uint8*)(&CastValue), Size)
622     Выходит из ближайшего цикла или switch — break;
624   Ветка sizeof(uint32)
626     Объявляет — uint32 CastValue = static_cast<uint32>(InValue);
627     Вызывает FMemory::Memcpy(InValueBytes.GetData(), (uint8*)(&CastValue), Size)
628     Выходит из ближайшего цикла или switch — break;
630   Ветка sizeof(uint64)
632     Объявляет — uint64 CastValue = static_cast<uint64>(InValue);
633     Вызывает FMemory::Memcpy(InValueBytes.GetData(), (uint8*)(&CastValue), Size)
634     Выходит из ближайшего цикла или switch — break;
636   Ветка default
637     Вызывает UE_LOGF(LogVariantManager, Error, "Unsigned int property has unhandled size %d!", Size)
638     Завершает вызов без значения
641 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("StructPropertyNodeUpdateRecordedData", "Capture new data from property capture '{0}'"), FText::FromName(FirstPropertyValue->GetPropertyName())));
645 Объявляет — TOptional<uint64>& StoredVal = UnsignedValues.FindOrAdd(Prop);
646 Записывает в StoredVal значение InValue
648 Перебор — for (TWeakObjectPtr<UPropertyValue> PropertyValue : PropertyValues)
650   Если (PropertyValue.IsValid())
652     Вызывает PropertyValue.Get()->SetRecordedData(InValueBytes.GetData(), Size, Offset)
656 Вызывает RecordButton->SetVisibility(GetRecordButtonVisibility())
657 Вызывает ResetButton->SetVisibility(GetResetButtonVisibility())
```

<a id="sym-201852"></a>

## FVariantManagerStructPropertyNode::GetFloatValueFromPropertyValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 660 · function

```
TOptional<double> FVariantManagerStructPropertyNode::GetFloatValueFromPropertyValue(FNumericProperty * Prop,int32 RecordedElementSize,int32 Offset) const
```

AST · строки 660–717

```
662 Объявляет — int32 NumPropVals = PropertyValues.Num();
663 Если (Prop == nullptr || NumPropVals < 1)
665   Возвращает TOptional<double>()
668 Объявляет — const TArray<uint8>* FirstRecordedData = nullptr;
670 Объявляет — bool bSameValue = true;
671 Перебор — for (TWeakObjectPtr<UPropertyValue> WeakPropertyValue : PropertyValues)
674   Если (!WeakPropertyValue.IsValid())
676     Записывает в FirstRecordedData значение nullptr
677     Выходит из ближайшего цикла или switch — break;
680   Объявляет — const TArray<uint8>& RecordedData = WeakPropertyValue.Get()->GetRecordedData();
681   Если (FirstRecordedData == nullptr)
683     Записывает в FirstRecordedData значение &RecordedData
685   Иначе
687     Цикл — for (int32 Index = 0; Index < RecordedElementSize; Index++)
689       Если ((*FirstRecordedData)[Offset + Index] != RecordedData[Offset + Index])
691         Записывает в bSameValue значение false
692         Выходит из ближайшего цикла или switch — break;
697   Если (!bSameValue)
699     Записывает в FirstRecordedData значение nullptr
700     Выходит из ближайшего цикла или switch — break;
704 Если ( FirstRecordedData )
706   Если ( RecordedElementSize == sizeof( float ) )
708     Возвращает *( reinterpret_cast< const float* >( FirstRecordedData->GetData() + Offset ) )
710   Иначе
710     Если ( RecordedElementSize == sizeof( double ) )
712       Возвращает *( reinterpret_cast< const double* >( FirstRecordedData->GetData() + Offset ) )
716 Возвращает TOptional<double>()
```

<a id="sym-201853"></a>

## FVariantManagerStructPropertyNode::GetSignedValueFromPropertyValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 719 · function

```
TOptional<int64> FVariantManagerStructPropertyNode::GetSignedValueFromPropertyValue(FNumericProperty * Prop,int32 Offset) const
```

AST · строки 719–773

```
721 Объявляет — int32 NumPropVals = PropertyValues.Num();
722 Если (Prop == nullptr || NumPropVals < 1)
724   Возвращает TOptional<int64>()
727 Объявляет — int32 Size = Prop->GetElementSize();
729 Объявляет — const TArray<uint8>* FirstRecordedData = nullptr;
731 Объявляет — bool bSameValue = true;
732 Перебор — for (TWeakObjectPtr<UPropertyValue> WeakPropertyValue : PropertyValues)
735   Если (!WeakPropertyValue.IsValid())
737     Записывает в FirstRecordedData значение nullptr
738     Выходит из ближайшего цикла или switch — break;
741   Объявляет — const TArray<uint8>& RecordedData = WeakPropertyValue.Get()->GetRecordedData();
742   Если (FirstRecordedData == nullptr)
744     Записывает в FirstRecordedData значение &RecordedData
746   Иначе
748     Цикл — for (int32 Index = 0; Index < Size; Index++)
750       Если ((*FirstRecordedData)[Offset + Index] != RecordedData[Offset + Index])
752         Записывает в bSameValue значение false
753         Выходит из ближайшего цикла или switch — break;
758   Если (!bSameValue)
760     Записывает в FirstRecordedData значение nullptr
761     Выходит из ближайшего цикла или switch — break;
765 Если (FirstRecordedData == nullptr)
767   Возвращает TOptional<int64>()
769 Иначе
771   Возвращает Prop->GetSignedIntPropertyValue(FirstRecordedData->GetData() + Offset)
```

<a id="sym-201854"></a>

## FVariantManagerStructPropertyNode::GetUnsignedValueFromPropertyValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 775 · function

```
TOptional<uint64> FVariantManagerStructPropertyNode::GetUnsignedValueFromPropertyValue(FNumericProperty * Prop,int32 Offset) const
```

AST · строки 775–829

```
777 Объявляет — int32 NumPropVals = PropertyValues.Num();
778 Если (Prop == nullptr || NumPropVals < 1)
780   Возвращает TOptional<uint64>()
783 Объявляет — int32 Size = Prop->GetElementSize();
785 Объявляет — const TArray<uint8>* FirstRecordedData = nullptr;
787 Объявляет — bool bSameValue = true;
788 Перебор — for (TWeakObjectPtr<UPropertyValue> WeakPropertyValue : PropertyValues)
791   Если (!WeakPropertyValue.IsValid())
793     Записывает в FirstRecordedData значение nullptr
794     Выходит из ближайшего цикла или switch — break;
797   Объявляет — const TArray<uint8>& RecordedData = WeakPropertyValue.Get()->GetRecordedData();
798   Если (FirstRecordedData == nullptr)
800     Записывает в FirstRecordedData значение &RecordedData
802   Иначе
804     Цикл — for (int32 Index = 0; Index < Size; Index++)
806       Если ((*FirstRecordedData)[Offset + Index] != RecordedData[Offset + Index])
808         Записывает в bSameValue значение false
809         Выходит из ближайшего цикла или switch — break;
814   Если (!bSameValue)
816     Записывает в FirstRecordedData значение nullptr
817     Выходит из ближайшего цикла или switch — break;
821 Если (FirstRecordedData == nullptr)
823   Возвращает TOptional<uint64>()
825 Иначе
827   Возвращает Prop->GetUnsignedIntPropertyValue(FirstRecordedData->GetData() + Offset)
```

<a id="sym-201855"></a>

## FVariantManagerStructPropertyNode::GetFloatValueFromCache

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 831 · function

```
TOptional<double> FVariantManagerStructPropertyNode::GetFloatValueFromCache(FNumericProperty * Prop) const
```

AST · строки 831–839

```
833 Если (const TOptional<double>* FoundValue = FloatValues.Find(Prop))
835   Возвращает *FoundValue
838 Возвращает TOptional<double>()
```

<a id="sym-201856"></a>

## FVariantManagerStructPropertyNode::GetSignedValueFromCache

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 841 · function

```
TOptional<int64> FVariantManagerStructPropertyNode::GetSignedValueFromCache(FNumericProperty * Prop) const
```

AST · строки 841–849

```
843 Если (const TOptional<int64>* FoundValue = SignedValues.Find(Prop))
845   Возвращает *FoundValue
848 Возвращает TOptional<int64>()
```

<a id="sym-201857"></a>

## FVariantManagerStructPropertyNode::GetUnsignedValueFromCache

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 851 · function

```
TOptional<uint64> FVariantManagerStructPropertyNode::GetUnsignedValueFromCache(FNumericProperty * Prop) const
```

AST · строки 851–859

```
853 Если (const TOptional<uint64>* FoundValue = UnsignedValues.Find(Prop))
855   Возвращает *FoundValue
858 Возвращает TOptional<uint64>()
```

<a id="sym-201858"></a>

## FVariantManagerStructPropertyNode::OnBeginSliderMovement

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 861 · function

```
void FVariantManagerStructPropertyNode::OnBeginSliderMovement(FNumericProperty * Prop)
```

Выполняет присваивание bIsUsingSlider из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 861–864

```
863 Записывает в bIsUsingSlider значение true
```

<a id="sym-201859"></a>

## FVariantManagerStructPropertyNode::OnFloatEndSliderMovement

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 866 · function

```
void FVariantManagerStructPropertyNode::OnFloatEndSliderMovement(double LastValue,FNumericProperty * Prop,int32 RecordedElementSize,int32 Offset)
```

AST · строки 866–870

```
868 Записывает в bIsUsingSlider значение false
869 Вызывает OnFloatPropCommitted(LastValue, ETextCommit::Type::Default, Prop, RecordedElementSize, Offset)
```

<a id="sym-201860"></a>

## FVariantManagerStructPropertyNode::OnSignedEndSliderMovement

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 872 · function

```
void FVariantManagerStructPropertyNode::OnSignedEndSliderMovement(int64 LastValue,FNumericProperty * Prop,int32 Offset)
```

AST · строки 872–876

```
874 Записывает в bIsUsingSlider значение false
875 Вызывает OnSignedPropCommitted(LastValue, ETextCommit::Type::Default, Prop, Offset)
```

<a id="sym-201861"></a>

## FVariantManagerStructPropertyNode::OnUnsignedEndSliderMovement

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 878 · function

```
void FVariantManagerStructPropertyNode::OnUnsignedEndSliderMovement(uint64 LastValue,FNumericProperty * Prop,int32 Offset)
```

AST · строки 878–882

```
880 Записывает в bIsUsingSlider значение false
881 Вызывает OnUnsignedPropCommitted(LastValue, ETextCommit::Type::Default, Prop, Offset)
```

<a id="sym-201862"></a>

## FVariantManagerStructPropertyNode::OnFloatValueChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 884 · function

```
void FVariantManagerStructPropertyNode::OnFloatValueChanged(double NewValue,FNumericProperty * Prop)
```

AST · строки 884–893

```
886 Если (!bIsUsingSlider)
888   Завершает вызов без значения
891 Объявляет — TOptional<double>& StoredVal = FloatValues.FindOrAdd(Prop);
892 Записывает в StoredVal значение NewValue
```

<a id="sym-201863"></a>

## FVariantManagerStructPropertyNode::OnSignedValueChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 895 · function

```
void FVariantManagerStructPropertyNode::OnSignedValueChanged(int64 NewValue,FNumericProperty * Prop)
```

AST · строки 895–904

```
897 Если (!bIsUsingSlider)
899   Завершает вызов без значения
902 Объявляет — TOptional<int64>& StoredVal = SignedValues.FindOrAdd(Prop);
903 Записывает в StoredVal значение NewValue
```

<a id="sym-201864"></a>

## FVariantManagerStructPropertyNode::OnUnsignedValueChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.cpp, строка 906 · function

```
void FVariantManagerStructPropertyNode::OnUnsignedValueChanged(uint64 NewValue,FNumericProperty * Prop)
```

AST · строки 906–915

```
908 Если (!bIsUsingSlider)
910   Завершает вызов без значения
913 Объявляет — TOptional<uint64>& StoredVal = UnsignedValues.FindOrAdd(Prop);
914 Записывает в StoredVal значение NewValue
```

<a id="sym-201865"></a>

## FVariantManagerStructPropertyNode::FVariantManagerStructPropertyNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 16 · prototype

```
FVariantManagerStructPropertyNode::FVariantManagerStructPropertyNode(TArray<UPropertyValue * > InPropertyValues,TWeakPtr<FVariantManager> InVariantManager)
```

[Разбор связанной реализации](symbols-0202.md#sym-201847)

<a id="sym-201866"></a>

## FVariantManagerStructPropertyNode::GetPropertyValueWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 20 · prototype

```
TSharedPtr<SWidget> FVariantManagerStructPropertyNode::GetPropertyValueWidget()
```

[Разбор связанной реализации](symbols-0202.md#sym-201848)

<a id="sym-201867"></a>

## FVariantManagerStructPropertyNode::OnFloatPropCommitted

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 24 · prototype

```
void FVariantManagerStructPropertyNode::OnFloatPropCommitted(double InValue,ETextCommit::Type InCommitType,FNumericProperty * Prop,int32 RecordedElementSize,int32 Offset)
```

[Разбор связанной реализации](symbols-0202.md#sym-201849)

<a id="sym-201868"></a>

## FVariantManagerStructPropertyNode::OnSignedPropCommitted

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 25 · prototype

```
void FVariantManagerStructPropertyNode::OnSignedPropCommitted(int64 InValue,ETextCommit::Type InCommitType,FNumericProperty * Prop,int32 Offset)
```

[Разбор связанной реализации](symbols-0202.md#sym-201850)

<a id="sym-201869"></a>

## FVariantManagerStructPropertyNode::OnUnsignedPropCommitted

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 26 · prototype

```
void FVariantManagerStructPropertyNode::OnUnsignedPropCommitted(uint64 InValue,ETextCommit::Type InCommitType,FNumericProperty * Prop,int32 Offset)
```

[Разбор связанной реализации](symbols-0202.md#sym-201851)

<a id="sym-201870"></a>

## FVariantManagerStructPropertyNode::GetFloatValueFromPropertyValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 28 · prototype

```
TOptional<double> FVariantManagerStructPropertyNode::GetFloatValueFromPropertyValue(FNumericProperty * Prop,int32 RecordedElementSize,int32 Offset) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201852)

<a id="sym-201871"></a>

## FVariantManagerStructPropertyNode::GetSignedValueFromPropertyValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 29 · prototype

```
TOptional<int64> FVariantManagerStructPropertyNode::GetSignedValueFromPropertyValue(FNumericProperty * Prop,int32 Offset) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201853)

<a id="sym-201872"></a>

## FVariantManagerStructPropertyNode::GetUnsignedValueFromPropertyValue

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 30 · prototype

```
TOptional<uint64> FVariantManagerStructPropertyNode::GetUnsignedValueFromPropertyValue(FNumericProperty * Prop,int32 Offset) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201854)

<a id="sym-201873"></a>

## FVariantManagerStructPropertyNode::GetFloatValueFromCache

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 32 · prototype

```
TOptional<double> FVariantManagerStructPropertyNode::GetFloatValueFromCache(FNumericProperty * Prop) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201855)

<a id="sym-201874"></a>

## FVariantManagerStructPropertyNode::GetSignedValueFromCache

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 33 · prototype

```
TOptional<int64> FVariantManagerStructPropertyNode::GetSignedValueFromCache(FNumericProperty * Prop) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201856)

<a id="sym-201875"></a>

## FVariantManagerStructPropertyNode::GetUnsignedValueFromCache

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 34 · prototype

```
TOptional<uint64> FVariantManagerStructPropertyNode::GetUnsignedValueFromCache(FNumericProperty * Prop) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201857)

<a id="sym-201876"></a>

## FVariantManagerStructPropertyNode::OnBeginSliderMovement

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 36 · prototype

```
void FVariantManagerStructPropertyNode::OnBeginSliderMovement(FNumericProperty * Prop)
```

[Разбор связанной реализации](symbols-0202.md#sym-201858)

<a id="sym-201877"></a>

## FVariantManagerStructPropertyNode::OnFloatEndSliderMovement

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 38 · prototype

```
void FVariantManagerStructPropertyNode::OnFloatEndSliderMovement(double LastValue,FNumericProperty * Prop,int32 RecordedElementSize,int32 Offset)
```

[Разбор связанной реализации](symbols-0202.md#sym-201859)

<a id="sym-201878"></a>

## FVariantManagerStructPropertyNode::OnSignedEndSliderMovement

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 39 · prototype

```
void FVariantManagerStructPropertyNode::OnSignedEndSliderMovement(int64 LastValue,FNumericProperty * Prop,int32 Offset)
```

[Разбор связанной реализации](symbols-0202.md#sym-201860)

<a id="sym-201879"></a>

## FVariantManagerStructPropertyNode::OnUnsignedEndSliderMovement

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 40 · prototype

```
void FVariantManagerStructPropertyNode::OnUnsignedEndSliderMovement(uint64 LastValue,FNumericProperty * Prop,int32 Offset)
```

[Разбор связанной реализации](symbols-0202.md#sym-201861)

<a id="sym-201880"></a>

## FVariantManagerStructPropertyNode::OnFloatValueChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 42 · prototype

```
void FVariantManagerStructPropertyNode::OnFloatValueChanged(double NewValue,FNumericProperty * Prop)
```

[Разбор связанной реализации](symbols-0202.md#sym-201862)

<a id="sym-201881"></a>

## FVariantManagerStructPropertyNode::OnSignedValueChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 43 · prototype

```
void FVariantManagerStructPropertyNode::OnSignedValueChanged(int64 NewValue,FNumericProperty * Prop)
```

[Разбор связанной реализации](symbols-0202.md#sym-201863)

<a id="sym-201882"></a>

## FVariantManagerStructPropertyNode::OnUnsignedValueChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 44 · prototype

```
void FVariantManagerStructPropertyNode::OnUnsignedValueChanged(uint64 NewValue,FNumericProperty * Prop)
```

[Разбор связанной реализации](symbols-0202.md#sym-201864)

<a id="sym-201883"></a>

## FVariantManagerStructPropertyNode::GenerateFloatEntryBox

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 47 · prototype

```
TSharedRef<SWidget> FVariantManagerStructPropertyNode::GenerateFloatEntryBox(FNumericProperty * Prop,int32 RecordedElementSize,int32 Offset)
```

[Разбор связанной реализации](symbols-0202.md#sym-201844)

<a id="sym-201884"></a>

## FVariantManagerStructPropertyNode::GenerateSignedEntryBox

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 49 · prototype

```
TSharedRef<SWidget> FVariantManagerStructPropertyNode::GenerateSignedEntryBox(FNumericProperty * Prop,int32 Offset)
```

[Разбор связанной реализации](symbols-0202.md#sym-201845)

<a id="sym-201885"></a>

## FVariantManagerStructPropertyNode::GenerateUnsignedEntryBox

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerStructPropertyNode.h, строка 51 · prototype

```
TSharedRef<SWidget> FVariantManagerStructPropertyNode::GenerateUnsignedEntryBox(FNumericProperty * Prop,int32 Offset)
```

[Разбор связанной реализации](symbols-0202.md#sym-201846)

<a id="sym-201886"></a>

## FVariantManagerVariantNode::FVariantManagerVariantNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 33 · function

```
FVariantManagerVariantNode::FVariantManagerVariantNode(UVariant & InVariant,TSharedPtr<FVariantManagerDisplayNode> InParentNode,TWeakPtr<FVariantManagerNodeTree> InParentTree)
```

AST · строки 33–38

```
34 Инициализирует — : FVariantManagerDisplayNode(InParentNode, InParentTree ) , Variant(InVariant)
36 Пустое тело функции.
```

<a id="sym-201887"></a>

## FVariantManagerVariantNode::OnDoubleClick

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 40 · function

```
FReply FVariantManagerVariantNode::OnDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 40–53

```
42 Объявляет — TSharedPtr<FVariantManager> VarMan = GetVariantManager().Pin();
43 Если (VarMan.IsValid())
45   Объявляет — TSharedPtr<SVariantManager> SVarMan = VarMan->GetVariantManagerWidget();
46   Если (SVarMan.IsValid())
48     Вызывает SVarMan->SwitchOnVariant(&Variant)
52 Возвращает FReply::Handled()
```

<a id="sym-201888"></a>

## FVariantManagerVariantNode::GetCustomOutlinerContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 55 · function

```
TSharedRef<SWidget> FVariantManagerVariantNode::GetCustomOutlinerContent(TSharedPtr<SVariantManagerTableRow> InTableRow)
```

AST · строки 55–124

```
57 Объявляет — const bool bUseNewAssetPicker = UE::VariantManager::Get_CVar_VariantManager_AssetPicker().GetValueOnGameThread();
59 Объявляет — FSlateFontInfo NodeFont = FAppStyle::GetFontStyle(bUseNewAssetPicker ? "NormalFont" : "Sequencer.AnimationOutliner.RegularFont");
61 Записывает в EditableLabel значение SNew(SInlineEditableTextBlock) .IsReadOnly(this, &FVariantManagerDisplayNode::IsReadOnly) .Font(NodeFont) .OnTextCommitted(this, &FVariantManagerDisplayNode::HandleNodeLabelTextChanged) .Text(this, &FVariantManagerDisplayNode::GetDisplayName) .ToolTipText(this, &FVariantManagerDisplayNode::GetDisplayNameToolTipText) .Clipping(EWidgetClipping::ClipToBounds)
69 Записывает в RadioButton значение SNew(SCheckBox) .HAlign(HAlign_Right) .Padding(FMargin(0)) .Style(FVariantManagerStyle::Get(), "VariantManager.VariantRadioButton") .ToolTipText(LOCTEXT("ActivateVariantRadioToolTip", "Activate the variant")) .IsChecked(FVariantManagerVariantNode::IsRadioButtonChecked()) .OnCheckStateChanged(this, &FVariantManagerVariantNode::OnRadioButtonStateChanged)
77 Возвращает SNew(SBox) .HeightOverride(40) [ SNew(SBorder) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .BorderImage(nullptr) .Padding(FMargin(26.0f, 0.0f, 2.0f, 0.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) [ RadioButton.ToSharedRef() ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SAssetDropTarget) .OnAreAssetsAcceptableForDrop(this, &FVariantManagerVariantNode::AreAssetsAcceptableForDrop) .OnAssetsDropped(this, &FVariantManagerVariantNode::HandleAssetsDropped) [ SNew(SBox) .Padding(FMargin(4.f, 0.f, 4.f, 0.f)) [ GetThumbnailWidget() ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillWidth(1.0f) .Padding(FMargin(4.f, 0.f, 4.f, 0.f)) [ EditableLabel.ToSharedRef() ] ] ]
```

<a id="sym-201889"></a>

## FVariantManagerVariantNode::GetType

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 126 · function

```
EVariantManagerNodeType FVariantManagerVariantNode::GetType() const
```

AST · строки 126–129

```
128 Возвращает EVariantManagerNodeType::Variant
```

<a id="sym-201890"></a>

## FVariantManagerVariantNode::IsReadOnly

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 131 · function

```
bool FVariantManagerVariantNode::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–134

```
133 Возвращает false
```

<a id="sym-201891"></a>

## FVariantManagerVariantNode::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 136 · function

```
FText FVariantManagerVariantNode::GetDisplayName() const
```

Возвращает результат Variant.GetDisplayText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает Variant.GetDisplayText()
```

<a id="sym-201892"></a>

## FVariantManagerVariantNode::SetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 141 · function

```
void FVariantManagerVariantNode::SetDisplayName(const FText & NewDisplayName)
```

AST · строки 141–168

```
143 Объявляет — FString NewDisplayNameStr = NewDisplayName.ToString();
145 Если ( Variant.GetDisplayText().ToString() != NewDisplayNameStr )
147   Вызывает Variant.Modify()
149   Если (UVariantSet* Parent = Variant.GetParent())
151     Записывает в NewDisplayNameStr значение Parent->GetUniqueVariantName(NewDisplayNameStr)
152     Если (NewDisplayNameStr != NewDisplayName.ToString())
154       Объявляет — FNotificationInfo Info(FText::Format( LOCTEXT("VariantNodeDuplicateNameNotification", "Variant set '{0}' already has a variant named '{1}'.\nNew name will be modified to '{2}' for uniqueness."), Parent->GetDisplayText(), NewDisplayName, FText::FromString(NewDisplayNameStr)));
160       Записывает в Info.ExpireDuration значение 5.0f
161       Записывает в Info.bUseLargeFont значение false
162       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
166   Вызывает Variant.SetDisplayText(FText::FromString(NewDisplayNameStr))
```

<a id="sym-201893"></a>

## FVariantManagerVariantNode::HandleNodeLabelTextChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 170 · function

```
void FVariantManagerVariantNode::HandleNodeLabelTextChanged(const FText & NewLabel,ETextCommit::Type CommitType)
```

AST · строки 170–176

```
172 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT( "VariantManagerRenameVariantTransaction", "Rename variant to '{0}'" ), NewLabel));
173 Вызывает Variant.Modify()
175 Вызывает FVariantManagerDisplayNode::HandleNodeLabelTextChanged(NewLabel, CommitType)
```

<a id="sym-201894"></a>

## FVariantManagerVariantNode::IsSelectable

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 178 · function

```
bool FVariantManagerVariantNode::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 178–181

```
180 Возвращает true
```

<a id="sym-201895"></a>

## FVariantManagerVariantNode::CanDrag

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 183 · function

```
bool FVariantManagerVariantNode::CanDrag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 183–186

```
185 Возвращает true
```

<a id="sym-201896"></a>

## FVariantManagerVariantNode::CanDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 188 · function

```
TOptional<EItemDropZone> FVariantManagerVariantNode::CanDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone) const
```

AST · строки 188–334

```
190 Объявляет — TSharedPtr<FActorDragDropGraphEdOp> ActorDragDrop = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>();
191 Объявляет — TSharedPtr<FVariantManagerDragDropOp> VarManDragDrop = DragDropEvent.GetOperationAs<FVariantManagerDragDropOp>();
193 Объявляет — TSharedPtr<FVariantManager> VarMan = GetVariantManager().Pin();
194 Если (!VarMan.IsValid())
196   Возвращает TOptional<EItemDropZone>()
200 Если (ActorDragDrop.IsValid())
202   Объявляет — UVariant* Var = &GetVariant();
203   Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsWeCanAdd;
205   Вызывает VarMan->CanAddActorsToVariant(ActorDragDrop->Actors, Var, ActorsWeCanAdd)
206   Объявляет — int32 NumActorsWeCanAdd = ActorsWeCanAdd.Num();
210   Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
212   Если (NumActorsWeCanAdd > 0)
214     Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_BindActors", "Bind {0} {0}|plural(one=actor,other=actors) to variant '{1}'"), NumActorsWeCanAdd, GetVariant().GetDisplayText());
218     Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
220     Вызывает DecoratedDragDropOp->SetToolTip(NewHoverText, NewHoverIcon)
222     Возвращает EItemDropZone::OntoItem
224   Иначе
226     Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_ActorsAlreadyBound", "Actors already bound to variant '{0}'!"), GetVariant().GetDisplayText());
229     Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
231     Вызывает DecoratedDragDropOp->SetToolTip(NewHoverText, NewHoverIcon)
233     Возвращает TOptional<EItemDropZone>()
237 Иначе
237   Если (VarManDragDrop.IsValid())
239     Объявляет — UVariant* Var = &GetVariant();
240     Объявляет — UVariantSet* ParentVarSet = Var->GetParent();
242     Объявляет — TArray<TWeakObjectPtr<AActor>> DraggedBoundActors;
243     Объявляет — TArray<UVariant*> DraggedVariants;
244     Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& DraggedNode : VarManDragDrop->GetDraggedNodes())
246       Если (DraggedNode->GetType() == EVariantManagerNodeType::Actor)
248         Объявляет — TSharedPtr<FVariantManagerActorNode> DraggedActorNode = StaticCastSharedRef<FVariantManagerActorNode>(DraggedNode);
249         Если (DraggedActorNode.IsValid())
251           Объявляет — UObject* DraggedObj = DraggedActorNode->GetObjectBinding()->GetObject();
252           Объявляет — AActor* DraggedActor = Cast<AActor>(DraggedObj);
254           Если (DraggedActor)
256             Вызывает DraggedBoundActors.AddUnique(DraggedActor)
260       Иначе
260         Если (DraggedNode->GetType() == EVariantManagerNodeType::Variant)
262           Объявляет — TSharedPtr<FVariantManagerVariantNode> VarNode = StaticCastSharedRef<FVariantManagerVariantNode>(DraggedNode);
263           Если (VarNode.IsValid())
265             Объявляет — UVariant* VarNodeVariant = &VarNode->GetVariant();
266             Если (VarNodeVariant)
268               Вызывает DraggedVariants.Add(VarNodeVariant)
274     Если (DraggedBoundActors.Num() > 0)
276       Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsWeCanAdd;
278       Вызывает VarMan->CanAddActorsToVariant(DraggedBoundActors, Var, ActorsWeCanAdd)
279       Объявляет — int32 NumActorsWeCanAdd = ActorsWeCanAdd.Num();
281       Если (NumActorsWeCanAdd > 0)
283         Объявляет — FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
285         Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_ApplyActors", "{0} {1} actor {1}|plural(one=binding,other=bindings) to variant '{2}'"), ModifierKeysState.IsControlDown() ? LOCTEXT("Copy", "Copy") : LOCTEXT("Move", "Move"), NumActorsWeCanAdd, GetVariant().GetDisplayText());
290         Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
292         Вызывает VarManDragDrop->SetToolTip(NewHoverText, NewHoverIcon)
294         Возвращает EItemDropZone::OntoItem
296       Иначе
298         Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_ActorsAlreadyBound", "Actors already bound to variant '{0}'!"), GetVariant().GetDisplayText());
301         Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
303         Вызывает VarManDragDrop->SetToolTip(NewHoverText, NewHoverIcon)
305         Возвращает TOptional<EItemDropZone>()
308     Иначе
308       Если (DraggedVariants.Num() > 0)
310         Объявляет — FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
312         Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_ApplyVariants", "{0} {1} {1}|plural(one=variant,other=variants) to set '{2}'"), ModifierKeysState.IsControlDown() ? LOCTEXT("Copy", "Copy") : LOCTEXT("Move", "Move"), DraggedVariants.Num(), ParentVarSet->GetDisplayText());
317         Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
319         Вызывает VarManDragDrop->SetToolTip(NewHoverText, NewHoverIcon)
321         Возвращает ItemDropZone == EItemDropZone::AboveItem ? ItemDropZone : EItemDropZone::BelowItem
325 Если (VarManDragDrop.IsValid())
327   Вызывает VarManDragDrop->ResetToDefaultToolTip()
329 Иначе
329   Если (ActorDragDrop.IsValid())
331     Вызывает ActorDragDrop->ResetToDefaultToolTip()
333 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-201897"></a>

## FVariantManagerVariantNode::Drop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 336 · function

```
void FVariantManagerVariantNode::Drop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone)
```

AST · строки 336–474

```
338 Объявляет — TSharedPtr<FActorDragDropGraphEdOp> ActorDragDrop = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>();
339 Объявляет — TSharedPtr<FVariantManagerDragDropOp> VarManDragDrop = DragDropEvent.GetOperationAs<FVariantManagerDragDropOp>();
341 Объявляет — TSharedPtr<FVariantManager> VarMan = GetVariantManager().Pin();
342 Если (!VarMan.IsValid())
344   Завершает вызов без значения
347 Объявляет — UVariant* Var = &GetVariant();
349 Если (ActorDragDrop.IsValid())
351   Объявляет — TArray<AActor*> Actors;
352   Вызывает Actors.Reserve(ActorDragDrop->Actors.Num())
353   Перебор — for (TWeakObjectPtr<AActor> Actor : ActorDragDrop->Actors)
355     Объявляет — AActor* RawActor = Actor.Get();
356     Если (RawActor->IsValidLowLevel())
358       Вызывает Actors.Add(RawActor)
362   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("VariantNodeDropSceneActors", "Drop {0} scene {0}|plural(one=actor,other=actors) on variant '{1}'"), Actors.Num(), GetDisplayName()));
367   Вызывает VarMan->CreateObjectBindingsAndCaptures(Actors, {Var})
368   Вызывает VarMan->GetVariantManagerWidget()->RefreshActorList()
370 Иначе
370   Если (VarManDragDrop.IsValid())
372     Объявляет — TArray<UVariantObjectBinding*> DraggedBindings;
373     Объявляет — TSet<UObject*> DraggedActors;
374     Объявляет — TArray<UVariant*> DraggedVariants;
376     Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& DraggedNode : VarManDragDrop->GetDraggedNodes())
378       Если (DraggedNode->GetType() == EVariantManagerNodeType::Actor)
380         Объявляет — TSharedPtr<FVariantManagerActorNode> DraggedActorNode = StaticCastSharedRef<FVariantManagerActorNode>(DraggedNode);
381         Если (DraggedActorNode.IsValid())
383           Объявляет — UVariantObjectBinding* DraggedBinding = DraggedActorNode->GetObjectBinding().Get();
384           Если (DraggedBinding)
386             Объявляет — UObject* DraggedActor = DraggedBinding->GetObject();
387             Если (!DraggedActors.Contains(DraggedActor))
389               Вызывает DraggedBindings.Add(DraggedBinding)
390               Вызывает DraggedActors.Add(DraggedActor)
395       Иначе
395         Если (DraggedNode->GetType() == EVariantManagerNodeType::Variant)
397           Объявляет — TSharedPtr<FVariantManagerVariantNode> VarNode = StaticCastSharedRef<FVariantManagerVariantNode>(DraggedNode);
398           Если (VarNode.IsValid())
400             Объявляет — UVariant* VarNodeVariant = &VarNode->GetVariant();
401             Если (VarNodeVariant)
403               Вызывает DraggedVariants.Add(VarNodeVariant)
409     Если (DraggedBindings.Num() > 0)
411       Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("VariantNodeDropBindings", "Drop {0} actor {0}|plural(one=binding,other=bindings) on variant '{1}'"), DraggedBindings.Num(), GetDisplayName()));
416       Объявляет — FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
417       Если (ModifierKeysState.IsControlDown())
419         Вызывает VarMan->DuplicateObjectBindings(DraggedBindings, Var)
421       Иначе
423         Вызывает VarMan->MoveObjectBindings(DraggedBindings, Var)
427       Объявляет — TSet<FString>& SelectedPaths = VarMan->GetSelection().GetSelectedNodePaths();
428       Перебор — for (UVariantObjectBinding* Binding : DraggedBindings)
430         Вызывает SelectedPaths.Add(Binding->GetPathName())
433       Вызывает VarMan->GetVariantManagerWidget()->RefreshActorList()
435     Иначе
435       Если (DraggedVariants.Num() > 0)
437         Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("VariantNodeDropVariants", "Drop {0} {0}|plural(one=variant,other=variants) near variant '{1}'"), DraggedVariants.Num(), GetDisplayName()));
442         Объявляет — UVariantSet* ParentVarSet = Var->GetParent();
443         Если (!ParentVarSet)
445           Завершает вызов без значения
448         Объявляет — int32 TargetIndex = ParentVarSet->GetVariantIndex(Var);
449         Если (TargetIndex != INDEX_NONE && ItemDropZone != EItemDropZone::AboveItem)
451           Обновляет TargetIndex операцией += с 1
454         Объявляет — FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
455         Если (ModifierKeysState.IsControlDown())
457           Вызывает VarMan->DuplicateVariants(DraggedVariants, Var->GetParent(), TargetIndex)
459         Иначе
461           Вызывает VarMan->MoveVariants(DraggedVariants, Var->GetParent(), TargetIndex)
464           Объявляет — TSet<FString>& SelectedPaths = VarMan->GetSelection().GetSelectedNodePaths();
465           Перебор — for (UVariant* DraggedVariant : DraggedVariants)
467             Вызывает SelectedPaths.Add(DraggedVariant->GetPathName())
471         Вызывает VarMan->GetVariantManagerWidget()->RefreshVariantTree()
```

<a id="sym-201898"></a>

## FVariantManagerVariantNode::BuildContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 476 · function

```
void FVariantManagerVariantNode::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 476–490

```
478 Вызывает FVariantManagerDisplayNode::BuildContextMenu(MenuBuilder)
480 Вызывает MenuBuilder.BeginSection(TEXT("Variant"), LOCTEXT("VariantSectionText", "Variant"))
481 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().AddSelectedActorsCommand)
482 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().SwitchOnSelectedVariantCommand)
483 Вызывает MenuBuilder.EndSection()
484 Вызывает MenuBuilder.BeginSection(TEXT("Thumbnail"), LOCTEXT("ThumbnailSectionText", "Thumbnail"))
485 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().CreateThumbnailCommand)
486 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().SelectThumbnailAssetCommand)
487 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().LoadThumbnailCommand)
488 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().ClearThumbnailCommand)
489 Вызывает MenuBuilder.EndSection()
```

<a id="sym-201899"></a>

## FVariantManagerVariantNode::GetVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 492 · function

```
UVariant & FVariantManagerVariantNode::GetVariant() const
```

Границы Ctags · строки 492–495

```
494 Возвращает Variant
```

<a id="sym-201900"></a>

## FVariantManagerVariantNode::GetThumbnailWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 497 · function

```
TSharedRef<SWidget> FVariantManagerVariantNode::GetThumbnailWidget()
```

AST · строки 497–533

```
499 Объявляет — TSharedPtr<SWidget> ThumbnailWidget = nullptr;
502 Если (UTexture2D* CreatedThumbnail = Variant.GetThumbnail())
504   Если (!ImageBrush.IsValid() || ImageBrush->GetResourceObject() != CreatedThumbnail)
506     Записывает в ImageBrush значение MakeShareable( new FSlateImageBrush((UObject*)CreatedThumbnail, FVector2D(CreatedThumbnail->GetSizeX(), CreatedThumbnail->GetSizeY())))
510   Если (ImageBrush.IsValid())
512     Записывает в ThumbnailWidget значение SNew(SImage).Image(ImageBrush.Get())
515 Иначе
517   Записывает в ThumbnailWidget значение SNew(SImage).Image(FVariantManagerStyle::Get().GetBrush("VariantManager.Variant"))
521 Если (!ThumbnailWidget.IsValid())
523   Объявляет — TSharedRef<FAssetThumbnail> AssetThumbnail = MakeShared<FAssetThumbnail>(&Variant, VARIANT_MANAGER_THUMBNAIL_SIZE, VARIANT_MANAGER_THUMBNAIL_SIZE, UThumbnailManager::Get().GetSharedThumbnailPool());
524   Записывает в ThumbnailWidget значение AssetThumbnail->MakeThumbnailWidget()
527 Возвращает SNew(SBox) .WidthOverride(32) .HeightOverride(32) [ ThumbnailWidget.IsValid() ? ThumbnailWidget.ToSharedRef() : SNullWidget::NullWidget ]
```

<a id="sym-201901"></a>

## FVariantManagerVariantNode::AreAssetsAcceptableForDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 535 · function

```
bool FVariantManagerVariantNode::AreAssetsAcceptableForDrop(TArrayView<FAssetData> AssetDatas) const
```

AST · строки 535–560

```
537 Если (AssetDatas.Num() == 1)
539   Объявляет — const FAssetData& AssetData = AssetDatas[0];
540   Если (UObject* Object = AssetData.GetAsset())
542     Если (Cast<ULevelVariantSets>(Object))
544       Возвращает false
548     Объявляет — FName ObjectName = *Object->GetFullName();
549     Объявляет — FThumbnailMap Map;
550     Вызывает ThumbnailTools::ConditionallyLoadThumbnailsForObjects({ObjectName}, Map)
552     Если (FObjectThumbnail* OldThumbnail = Map.Find(ObjectName))
554       Возвращает true
559 Возвращает false
```

<a id="sym-201902"></a>

## FVariantManagerVariantNode::HandleAssetsDropped

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 562 · function

```
void FVariantManagerVariantNode::HandleAssetsDropped(const FDragDropEvent & DragDropEvent,TArrayView<FAssetData> AssetDatas)
```

AST · строки 562–581

```
564 Если (AssetDatas.Num() == 1)
566   Объявляет — const FAssetData& AssetData = AssetDatas[0];
567   Если (UObject* Asset = AssetData.GetAsset())
569     Объявляет — FScopedTransaction Transaction(LOCTEXT("VariantNodeSetThumbnailTransaction", "Set thumbnail for variant"));
570     Вызывает Variant.Modify()
571     Вызывает Variant.SetThumbnailFromObject(Asset)
572     Если (TSharedPtr<FVariantManager> VariantManager = GetVariantManager().Pin())
574       Если (TSharedPtr<SVariantManager> VariantManagerWidget = VariantManager->GetVariantManagerWidget())
576         Вызывает VariantManagerWidget->RefreshVariantTree()
```

<a id="sym-201903"></a>

## FVariantManagerVariantNode::IsRadioButtonChecked

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 582 · function

```
ECheckBoxState FVariantManagerVariantNode::IsRadioButtonChecked() const
```

AST · строки 582–585

```
584 Возвращает Variant.IsActive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-201904"></a>

## FVariantManagerVariantNode::OnRadioButtonStateChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.cpp, строка 587 · function

```
void FVariantManagerVariantNode::OnRadioButtonStateChanged(ECheckBoxState NewState)
```

AST · строки 587–604

```
589 Объявляет — TSharedPtr<FVariantManager> VarMan = GetVariantManager().Pin();
590 Если (VarMan.IsValid())
592   Объявляет — TSharedPtr<SVariantManager> SVarMan = VarMan->GetVariantManagerWidget();
593   Если (SVarMan.IsValid())
595     Если (NewState == ECheckBoxState::Checked)
597       Вызывает SVarMan->SwitchOnVariant(&Variant)
601     Вызывает SVarMan->RefreshVariantTree()
```

<a id="sym-201905"></a>

## FVariantManagerVariantNode::FVariantManagerVariantNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 22 · prototype

```
FVariantManagerVariantNode::FVariantManagerVariantNode(UVariant & InVariant,TSharedPtr<FVariantManagerDisplayNode> InParentNode,TWeakPtr<FVariantManagerNodeTree> InParentTree)
```

[Разбор связанной реализации](symbols-0202.md#sym-201886)

<a id="sym-201906"></a>

## FVariantManagerVariantNode::OnDoubleClick

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 25 · prototype

```
FReply FVariantManagerVariantNode::OnDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0202.md#sym-201887)

Комментарий исходника

```
FVariantManagerDisplayNode interface
```

<a id="sym-201907"></a>

## FVariantManagerVariantNode::GetCustomOutlinerContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 26 · prototype

```
TSharedRef<SWidget> FVariantManagerVariantNode::GetCustomOutlinerContent(TSharedPtr<SVariantManagerTableRow> InTableRow)
```

[Разбор связанной реализации](symbols-0202.md#sym-201888)

<a id="sym-201908"></a>

## FVariantManagerVariantNode::GetType

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 27 · prototype

```
EVariantManagerNodeType FVariantManagerVariantNode::GetType() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201889)

<a id="sym-201909"></a>

## FVariantManagerVariantNode::IsReadOnly

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 28 · prototype

```
bool FVariantManagerVariantNode::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201890)

<a id="sym-201910"></a>

## FVariantManagerVariantNode::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 29 · prototype

```
FText FVariantManagerVariantNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201891)

<a id="sym-201911"></a>

## FVariantManagerVariantNode::SetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 30 · prototype

```
void FVariantManagerVariantNode::SetDisplayName(const FText & NewDisplayName)
```

[Разбор связанной реализации](symbols-0202.md#sym-201892)

<a id="sym-201912"></a>

## FVariantManagerVariantNode::HandleNodeLabelTextChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 31 · prototype

```
void FVariantManagerVariantNode::HandleNodeLabelTextChanged(const FText & NewLabel,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0202.md#sym-201893)

<a id="sym-201913"></a>

## FVariantManagerVariantNode::IsSelectable

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 32 · prototype

```
bool FVariantManagerVariantNode::IsSelectable() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201894)

<a id="sym-201914"></a>

## FVariantManagerVariantNode::CanDrag

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 33 · prototype

```
bool FVariantManagerVariantNode::CanDrag() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201895)

<a id="sym-201915"></a>

## FVariantManagerVariantNode::CanDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 34 · prototype

```
TOptional<EItemDropZone> FVariantManagerVariantNode::CanDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201896)

<a id="sym-201916"></a>

## FVariantManagerVariantNode::Drop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 35 · prototype

```
void FVariantManagerVariantNode::Drop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-0202.md#sym-201897)

<a id="sym-201917"></a>

## FVariantManagerVariantNode::BuildContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 36 · prototype

```
void FVariantManagerVariantNode::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0202.md#sym-201898)

<a id="sym-201918"></a>

## FVariantManagerVariantNode::GetVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 40 · prototype

```
UVariant & FVariantManagerVariantNode::GetVariant() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201899)

Комментарий исходника

```
Gets the folder data for this display node.
```

<a id="sym-201919"></a>

## FVariantManagerVariantNode::GetThumbnailWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 41 · prototype

```
TSharedRef<SWidget> FVariantManagerVariantNode::GetThumbnailWidget()
```

[Разбор связанной реализации](symbols-0202.md#sym-201900)

<a id="sym-201920"></a>

## FVariantManagerVariantNode::AreAssetsAcceptableForDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 44 · prototype

```
bool FVariantManagerVariantNode::AreAssetsAcceptableForDrop(TArrayView<FAssetData> AssetDatas) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201901)

<a id="sym-201921"></a>

## FVariantManagerVariantNode::HandleAssetsDropped

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 45 · prototype

```
void FVariantManagerVariantNode::HandleAssetsDropped(const FDragDropEvent & DragDropEvent,TArrayView<FAssetData> AssetDatas)
```

[Разбор связанной реализации](symbols-0202.md#sym-201902)

<a id="sym-201922"></a>

## FVariantManagerVariantNode::IsRadioButtonChecked

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 49 · prototype

```
ECheckBoxState FVariantManagerVariantNode::IsRadioButtonChecked() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201903)

<a id="sym-201923"></a>

## FVariantManagerVariantNode::OnRadioButtonStateChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantNode.h, строка 50 · prototype

```
void FVariantManagerVariantNode::OnRadioButtonStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0202.md#sym-201904)

<a id="sym-201924"></a>

## FVariantManagerVariantSetNode::FVariantManagerVariantSetNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 38 · function

```
FVariantManagerVariantSetNode::FVariantManagerVariantSetNode(UVariantSet & InVariantSet,TSharedPtr<FVariantManagerDisplayNode> InParentNode,TWeakPtr<FVariantManagerNodeTree> InParentTree)
```

AST · строки 38–52

```
39 Инициализирует — : FVariantManagerDisplayNode(InParentNode, InParentTree) , VariantSet(InVariantSet)
42 Записывает в ExpandedBackgroundBrush значение FAppStyle::GetBrush("Sequencer.AnimationOutliner.TopLevelBorder_Expanded")
43 Записывает в CollapsedBackgroundBrush значение FAppStyle::GetBrush("Sequencer.AnimationOutliner.TopLevelBorder_Collapsed")
44 Записывает в RowStyle значение FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SimpleTableView.Row")
45 Вызывает RowStyle .SetEvenRowBackgroundBrush(FSlateRoundedBoxBrush(FStyleColors::Header, 2.f, FStyleColors::Transparent, 1.f)) .SetOddRowBackgroundBrush(FSlateRoundedBoxBrush(FStyleColors::Header, 2.f, FStyleColors::Transparent, 1.f)) .SetEvenRowBackgroundHoveredBrush(FSlateRoundedBoxBrush(FStyleColors::SelectHover, 2.f)) .SetOddRowBackgroundHoveredBrush(FSlateRoundedBoxBrush(FStyleColors::SelectHover, 2.f))
51 Записывает в bExpanded значение InVariantSet.IsExpanded()
```

<a id="sym-201925"></a>

## FVariantManagerVariantSetNode::GetRowStyle

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 54 · function

```
const FTableRowStyle * FVariantManagerVariantSetNode::GetRowStyle() const
```

Применяет унарный оператор & к RowStyle и возвращает результат.

AST · строки 54–57

```
56 Возвращает &RowStyle
```

<a id="sym-201926"></a>

## FVariantManagerVariantSetNode::GetCustomOutlinerContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 59 · function

```
TSharedRef<SWidget> FVariantManagerVariantSetNode::GetCustomOutlinerContent(TSharedPtr<SVariantManagerTableRow> InTableRow)
```

AST · строки 59–169

```
61 Объявляет — FSlateFontInfo NodeFont = FAppStyle::GetFontStyle("BoldFont");
63 Записывает в EditableLabel значение SNew(SInlineEditableTextBlock) .IsReadOnly(this, &FVariantManagerDisplayNode::IsReadOnly) .Font(NodeFont) .OnTextCommitted(this, &FVariantManagerDisplayNode::HandleNodeLabelTextChanged) .Text(this, &FVariantManagerDisplayNode::GetDisplayName) .ToolTipText(this, &FVariantManagerDisplayNode::GetDisplayNameToolTipText) .Clipping(EWidgetClipping::ClipToBounds)
71 Объявляет — bool bIsFirstRowOfTree = false;
72 Объявляет — TSharedPtr<FVariantManagerNodeTree> PinnedParentTree = ParentTree.Pin();
73 Если ( PinnedParentTree.IsValid() )
75   Объявляет — const TArray< TSharedRef<FVariantManagerDisplayNode> >& RootNodes = PinnedParentTree->GetRootNodes();
76   Если ( RootNodes.Num() > 0 && RootNodes[ 0 ] == SharedThis( this ) )
78     Записывает в bIsFirstRowOfTree значение true
82 Возвращает SNew( SBorder ) .BorderImage(nullptr) [ SNew(SBox) .HeightOverride(48) [ SNew(SBorder) .BorderImage(nullptr) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.f, 0.f, 4.f, 0.f)) .VAlign(VAlign_Center) .MaxWidth(24.0f) .AutoWidth() [ SNew(SExpanderArrow, InTableRow).IndentAmount( FVariantManagerStyle::Get().GetFloat( "VariantManager.Spacings.IndentAmount" ) ) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SAssetDropTarget) .OnAreAssetsAcceptableForDrop(this, &FVariantManagerVariantSetNode::AreAssetsAcceptableForDrop) .OnAssetsDropped(this, &FVariantManagerVariantSetNode::HandleAssetsDropped) [ SNew(SBox) .Padding(FMargin(4.f, 0.f, 4.f, 0.f)) [ GetThumbnailWidget() ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(4.f, 0.f, 4.f, 0.f)) .FillWidth(1.0f) [ EditableLabel.ToSharedRef() ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .MaxWidth(24.0f) .AutoWidth() .Padding(FMargin(4.f, 0.f, 4.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this] { TSharedPtr<FVariantManager> VariantManagerPtr = GetVariantManager().Pin(); if (VariantManagerPtr.IsValid()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("VariantSetNodeAddVariantTransaction", "Create a new variant for variant set '{0}'"), GetDisplayName())); VariantManagerPtr->CreateVariant(&GetVariantSet()); if (TSharedPtr<SVariantManager> VariantManagerWidget = VariantManagerPtr->GetVariantManagerWidget()) { VariantManagerWidget->RefreshVariantTree(); } } return FReply::Handled(); }) .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("AddVariantToolTip", "Add a new variant")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] ]
```

<a id="sym-201927"></a>

## FVariantManagerVariantSetNode::GetCustomOutlinerContent::__anonee4928540102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 141 · function

```
FVariantManagerVariantSetNode::GetCustomOutlinerContent::__anonee4928540102
```

Лямбда AST · строки 141–157

```
140 Захват лямбды — [this]
142 Объявляет — TSharedPtr<FVariantManager> VariantManagerPtr = GetVariantManager().Pin();
143 Если (VariantManagerPtr.IsValid())
145   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("VariantSetNodeAddVariantTransaction", "Create a new variant for variant set '{0}'"), GetDisplayName()));
149   Вызывает VariantManagerPtr->CreateVariant(&GetVariantSet())
150   Если (TSharedPtr<SVariantManager> VariantManagerWidget = VariantManagerPtr->GetVariantManagerWidget())
152     Вызывает VariantManagerWidget->RefreshVariantTree()
156 Возвращает FReply::Handled()
```

<a id="sym-201928"></a>

## FVariantManagerVariantSetNode::GetThumbnailWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 171 · function

```
TSharedRef<SWidget> FVariantManagerVariantSetNode::GetThumbnailWidget()
```

AST · строки 171–209

```
173 Объявляет — TSharedPtr<SWidget> ThumbnailWidget = nullptr;
176 Если (UTexture2D* CreatedThumbnail = VariantSet.GetThumbnail())
178   Если (!ImageBrush.IsValid() || ImageBrush->GetResourceObject() != CreatedThumbnail)
180     Записывает в ImageBrush значение MakeShareable( new FSlateImageBrush((UObject*)CreatedThumbnail, FVector2D(CreatedThumbnail->GetSizeX(), CreatedThumbnail->GetSizeY())))
184   Если (ImageBrush.IsValid())
186     Записывает в ThumbnailWidget значение SNew(SImage).Image(ImageBrush.Get())
189 Иначе
191   Записывает в ThumbnailWidget значение SNew(SImage).Image(FVariantManagerStyle::Get().GetBrush("VariantManager.VariantSet"))
195 Если (!ThumbnailWidget.IsValid())
197   Записывает в ThumbnailPool значение MakeShared<FAssetThumbnailPool>(1)
199   Объявляет — TSharedRef<FAssetThumbnail> AssetThumbnail = MakeShared<FAssetThumbnail>(&VariantSet, VARIANT_MANAGER_THUMBNAIL_SIZE, VARIANT_MANAGER_THUMBNAIL_SIZE, ThumbnailPool);
200   Записывает в ThumbnailWidget значение AssetThumbnail->MakeThumbnailWidget()
203 Возвращает SNew(SBox) .WidthOverride(40) .HeightOverride(40) [ ThumbnailWidget.IsValid() ? ThumbnailWidget.ToSharedRef() : SNullWidget::NullWidget ]
```

<a id="sym-201929"></a>

## FVariantManagerVariantSetNode::SetExpansionState

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 211 · function

```
void FVariantManagerVariantSetNode::SetExpansionState(bool bInExpanded)
```

AST · строки 211–216

```
213 Записывает в bExpanded значение bInExpanded
215 Вызывает VariantSet.SetExpanded(bInExpanded)
```

<a id="sym-201930"></a>

## FVariantManagerVariantSetNode::GetType

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 218 · function

```
EVariantManagerNodeType FVariantManagerVariantSetNode::GetType() const
```

AST · строки 218–221

```
220 Возвращает EVariantManagerNodeType::VariantSet
```

<a id="sym-201931"></a>

## FVariantManagerVariantSetNode::IsReadOnly

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 223 · function

```
bool FVariantManagerVariantSetNode::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 223–226

```
225 Возвращает false
```

<a id="sym-201932"></a>

## FVariantManagerVariantSetNode::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 228 · function

```
FText FVariantManagerVariantSetNode::GetDisplayName() const
```

Возвращает результат VariantSet.GetDisplayText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает VariantSet.GetDisplayText()
```

<a id="sym-201933"></a>

## FVariantManagerVariantSetNode::SetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 233 · function

```
void FVariantManagerVariantSetNode::SetDisplayName(const FText & NewDisplayName)
```

AST · строки 233–260

```
235 Объявляет — FString NewDisplayNameStr = NewDisplayName.ToString();
237 Если ( VariantSet.GetDisplayText().ToString() != NewDisplayName.ToString() )
239   Вызывает VariantSet.Modify()
241   Если (ULevelVariantSets* Parent = VariantSet.GetParent())
243     Записывает в NewDisplayNameStr значение Parent->GetUniqueVariantSetName(NewDisplayNameStr)
244     Если (NewDisplayNameStr != NewDisplayName.ToString())
246       Объявляет — FNotificationInfo Info(FText::Format( LOCTEXT("VariantNodeDuplicateNameNotification", "LevelVariantSets '{0}' already has a variant set named '{1}'.\nNew name will be modified to '{2}' for uniqueness."), FText::FromString(Parent->GetName()), NewDisplayName, FText::FromString(NewDisplayNameStr)));
252       Записывает в Info.ExpireDuration значение 5.0f
253       Записывает в Info.bUseLargeFont значение false
254       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
258   Вызывает VariantSet.SetDisplayText(FText::FromString(NewDisplayNameStr))
```

<a id="sym-201934"></a>

## FVariantManagerVariantSetNode::HandleNodeLabelTextChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 262 · function

```
void FVariantManagerVariantSetNode::HandleNodeLabelTextChanged(const FText & NewLabel,ETextCommit::Type CommitType)
```

AST · строки 262–268

```
264 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT( "VariantManagerRenameVariantSetTransaction", "Rename variant set to '{0}'" ), NewLabel));
265 Вызывает VariantSet.Modify()
267 Вызывает FVariantManagerDisplayNode::HandleNodeLabelTextChanged(NewLabel, CommitType)
```

<a id="sym-201935"></a>

## FVariantManagerVariantSetNode::IsSelectable

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 270 · function

```
bool FVariantManagerVariantSetNode::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 270–273

```
272 Возвращает true
```

<a id="sym-201936"></a>

## FVariantManagerVariantSetNode::CanDrag

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 275 · function

```
bool FVariantManagerVariantSetNode::CanDrag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 275–278

```
277 Возвращает true
```

<a id="sym-201937"></a>

## FVariantManagerVariantSetNode::CanDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 280 · function

```
TOptional<EItemDropZone> FVariantManagerVariantSetNode::CanDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone) const
```

AST · строки 280–509

```
282 Объявляет — TSharedPtr<FActorDragDropGraphEdOp> ActorDragDrop = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>();
283 Объявляет — TSharedPtr<FVariantManagerDragDropOp> VarManDragDrop = DragDropEvent.GetOperationAs<FVariantManagerDragDropOp>();
285 Объявляет — TSharedPtr<FVariantManager> VarMan = GetVariantManager().Pin();
286 Если (!VarMan.IsValid())
288   Возвращает TOptional<EItemDropZone>()
291 Если (ActorDragDrop.IsValid())
294   Объявляет — TArray<AActor*> Actors;
295   Вызывает Actors.Reserve(ActorDragDrop->Actors.Num())
296   Перебор — for (TWeakObjectPtr<AActor> Actor : ActorDragDrop->Actors)
298     Объявляет — AActor* RawActor = Actor.Get();
299     Если (RawActor)
301       Вызывает Actors.Add(RawActor)
305   Объявляет — int32 NumVarsThatCanAccept = 0;
308   Объявляет — TArray<UVariant*> Vars;
309   Объявляет — TSet<TWeakObjectPtr<AActor>> AllActorsWeCanAdd;
310   Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& ChildNode : GetChildNodes())
312     Если (ChildNode->GetType() == EVariantManagerNodeType::Variant)
314       Объявляет — TSharedPtr<FVariantManagerVariantNode> ChildNodeAsVarNode = StaticCastSharedRef<FVariantManagerVariantNode>(ChildNode);
315       Если (ChildNodeAsVarNode.IsValid())
317         Объявляет — UVariant* Var = &ChildNodeAsVarNode->GetVariant();
319         Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsWeCanAdd;
320         Вызывает VarMan->CanAddActorsToVariant(ActorDragDrop->Actors, Var, ActorsWeCanAdd)
322         Если (ActorsWeCanAdd.Num() > 0)
324           Обновляет NumVarsThatCanAccept операцией += с 1
326           Вызывает AllActorsWeCanAdd.Append(ActorsWeCanAdd)
332   Объявляет — int32 NumActorsWeCanAdd = AllActorsWeCanAdd.Num();
336   Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
338   Если (NumActorsWeCanAdd > 0 && NumVarsThatCanAccept > 0)
340     Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_BindActors", "Bind {0} {0}|plural(one=actor,other=actors) to {1} {1}|plural(one=variant,other=variants)"), NumActorsWeCanAdd, NumVarsThatCanAccept);
344     Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
346     Вызывает DecoratedDragDropOp->SetToolTip(NewHoverText, NewHoverIcon)
348     Возвращает EItemDropZone::OntoItem
350   Иначе
350     Если (GetChildNodes().Num() < 1)
352       Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_NoVariantsInSet", "Variant set '{0}' has no variants!"), GetVariantSet().GetDisplayText());
355       Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
357       Вызывает DecoratedDragDropOp->SetToolTip(NewHoverText, NewHoverIcon)
359       Возвращает TOptional<EItemDropZone>()
361     Иначе
363       Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_ActorsAlreadyBound", "Actors already bound to all variants of set '{0}'!"), GetVariantSet().GetDisplayText());
366       Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
368       Вызывает DecoratedDragDropOp->SetToolTip(NewHoverText, NewHoverIcon)
370       Возвращает TOptional<EItemDropZone>()
373 Иначе
373   Если (VarManDragDrop.IsValid())
376     Объявляет — TArray<TWeakObjectPtr<AActor>> DraggedBoundActors;
377     Объявляет — TArray<UVariant*> DraggedVariants;
378     Объявляет — TArray<UVariantSet*> DraggedVariantSets;
379     Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& DraggedNode : VarManDragDrop->GetDraggedNodes())
381       Если (DraggedNode->GetType() == EVariantManagerNodeType::Actor)
383         Объявляет — TSharedPtr<FVariantManagerActorNode> DraggedActorNode = StaticCastSharedRef<FVariantManagerActorNode>(DraggedNode);
384         Если (DraggedActorNode.IsValid())
386           Объявляет — UObject* DraggedObj = DraggedActorNode->GetObjectBinding()->GetObject();
387           Объявляет — AActor* DraggedActor = Cast<AActor>(DraggedObj);
389           Если (DraggedActor)
391             Вызывает DraggedBoundActors.AddUnique(DraggedActor)
395       Иначе
395         Если (DraggedNode->GetType() == EVariantManagerNodeType::Variant)
397           Объявляет — TSharedPtr<FVariantManagerVariantNode> DraggedVariantNode = StaticCastSharedRef<FVariantManagerVariantNode>(DraggedNode);
398           Если (DraggedVariantNode.IsValid())
400             Вызывает DraggedVariants.Add(&DraggedVariantNode->GetVariant())
403         Иначе
403           Если (DraggedNode->GetType() == EVariantManagerNodeType::VariantSet)
405             Объявляет — TSharedPtr<FVariantManagerVariantSetNode> DraggedVariantSetNode = StaticCastSharedRef<FVariantManagerVariantSetNode>(DraggedNode);
406             Если (DraggedVariantSetNode.IsValid())
408               Вызывает DraggedVariantSets.Add(&DraggedVariantSetNode->GetVariantSet())
413     Объявляет — int32 NumVariants = GetChildNodes().Num();
414     Объявляет — int32 NumDraggedBoundActors = DraggedBoundActors.Num();
415     Объявляет — int32 NumDraggedVariants = DraggedVariants.Num();
416     Объявляет — int32 NumDraggedVariantSets = DraggedVariantSets.Num();
418     Если (NumDraggedBoundActors > 0)
421       Объявляет — TSet<TWeakObjectPtr<AActor>> AllActorsWeCanAdd;
422       Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsWeCanAdd;
424       Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& ChildNode : GetChildNodes())
426         Если (ChildNode->GetType() == EVariantManagerNodeType::Variant)
428           Объявляет — TSharedPtr<FVariantManagerVariantNode> ChildVarNode = StaticCastSharedRef<FVariantManagerVariantNode>(ChildNode);
429           Объявляет — UVariant* Var = &ChildVarNode->GetVariant();
431           Вызывает VarMan->CanAddActorsToVariant(DraggedBoundActors, Var, ActorsWeCanAdd)
432           Вызывает AllActorsWeCanAdd.Append(ActorsWeCanAdd)
436       Объявляет — int32 NumActorsWeCanAdd = AllActorsWeCanAdd.Num();
438       Объявляет — FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
440       Если (!ModifierKeysState.IsControlDown())
443         Вызывает VarManDragDrop->ResetToDefaultToolTip()
445       Иначе
445         Если (NumActorsWeCanAdd > 0)
447           Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_CopyActors", "Copy {0} actor {0}|plural(one=binding,other=bindings) to {1} {1}|plural(one=variant,other=variants)"), NumActorsWeCanAdd, NumVariants);
451           Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
453           Вызывает VarManDragDrop->SetToolTip(NewHoverText, NewHoverIcon)
455           Возвращает EItemDropZone::OntoItem
457         Иначе
459           Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_ActorsAlreadyBound", "Actors already bound to all variants of set '{0}'!"), GetVariantSet().GetDisplayText());
462           Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
464           Вызывает VarManDragDrop->SetToolTip(NewHoverText, NewHoverIcon)
466           Возвращает TOptional<EItemDropZone>()
469     Иначе
469       Если (NumDraggedVariants > 0)
471         Объявляет — FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
473         Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_ApplyVariantsToSet", "{0} {1} {1}|plural(one=variant,other=variants) to set '{2}'"), ModifierKeysState.IsControlDown() ? LOCTEXT("Copy", "Copy") : LOCTEXT("Move", "Move"), NumDraggedVariants, GetVariantSet().GetDisplayText());
478         Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
480         Вызывает VarManDragDrop->SetToolTip(NewHoverText, NewHoverIcon)
482         Возвращает EItemDropZone::OntoItem
484       Иначе
484         Если (NumDraggedVariantSets > 0)
486           Объявляет — FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
488           Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDrop_ApplyVariantToSets", "{0} {1} variant {1}|plural(one=set,other=sets)"), ModifierKeysState.IsControlDown() ? LOCTEXT("Copy", "Copy") : LOCTEXT("Move", "Move"), NumDraggedVariants);
492           Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
494           Вызывает VarManDragDrop->SetToolTip(NewHoverText, NewHoverIcon)
496           Возвращает ItemDropZone == EItemDropZone::AboveItem ? ItemDropZone : EItemDropZone::BelowItem
500 Если (VarManDragDrop.IsValid())
502   Вызывает VarManDragDrop->ResetToDefaultToolTip()
504 Иначе
504   Если (ActorDragDrop.IsValid())
506     Вызывает ActorDragDrop->ResetToDefaultToolTip()
508 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-201938"></a>

## FVariantManagerVariantSetNode::Drop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 511 · function

```
void FVariantManagerVariantSetNode::Drop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone)
```

AST · строки 511–722

```
513 Объявляет — TSharedPtr<FActorDragDropGraphEdOp> ActorDragDrop = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>();
514 Объявляет — TSharedPtr<FVariantManagerDragDropOp> VarManDragDrop = DragDropEvent.GetOperationAs<FVariantManagerDragDropOp>();
516 Объявляет — TSharedPtr<FVariantManager> VarMan = GetVariantManager().Pin();
517 Если (!VarMan.IsValid())
519   Завершает вызов без значения
522 Объявляет — UVariantSet* VarSet = &GetVariantSet();
524 Если (ActorDragDrop.IsValid())
527   Объявляет — TArray<AActor*> Actors;
528   Вызывает Actors.Reserve(ActorDragDrop->Actors.Num())
529   Перебор — for (TWeakObjectPtr<AActor> Actor : ActorDragDrop->Actors)
531     Объявляет — AActor* RawActor = Actor.Get();
532     Если (RawActor)
534       Вызывает Actors.Add(RawActor)
539   Объявляет — TArray<UVariant*> Vars;
540   Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& ChildNode : GetChildNodes())
542     Если (ChildNode->GetType() == EVariantManagerNodeType::Variant && ChildNode->CanDrop(DragDropEvent, ItemDropZone))
544       Объявляет — TSharedPtr<FVariantManagerVariantNode> ChildNodeAsVarNode = StaticCastSharedRef<FVariantManagerVariantNode>(ChildNode);
545       Если (ChildNodeAsVarNode.IsValid())
547         Вызывает Vars.Add(&ChildNodeAsVarNode->GetVariant())
552   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("VariantSetNodeDropSceneActors", "Drop {0} scene {0}|plural(one=actor,other=actors) on variant set '{1}'"), Actors.Num(), GetDisplayName()));
558   Вызывает VarMan->CreateObjectBindingsAndCaptures(Actors, Vars)
559   Если (TSharedPtr<SVariantManager> VariantManagerWidget = VarMan->GetVariantManagerWidget())
561     Вызывает VariantManagerWidget->RefreshActorList()
564 Иначе
564   Если (VarManDragDrop.IsValid())
567     Объявляет — TArray<UVariant*> DraggedVariants;
568     Объявляет — TArray<UVariantSet*> DraggedVariantSets;
569     Объявляет — TArray<UVariantObjectBinding*> DraggedBindings;
570     Объявляет — TSet<UObject*> DraggedActors;
571     Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& DraggedNode : VarManDragDrop->GetDraggedNodes())
573       Если (DraggedNode->GetType() == EVariantManagerNodeType::Actor)
575         Объявляет — TSharedPtr<FVariantManagerActorNode> DraggedActorNode = StaticCastSharedRef<FVariantManagerActorNode>(DraggedNode);
576         Если (DraggedActorNode.IsValid())
578           Объявляет — UVariantObjectBinding* DraggedBinding = DraggedActorNode->GetObjectBinding().Get();
579           Если (DraggedBinding)
581             Объявляет — UObject* DraggedActor = DraggedBinding->GetObject();
582             Если (!DraggedActors.Contains(DraggedActor))
584               Вызывает DraggedBindings.Add(DraggedBinding)
585               Вызывает DraggedActors.Add(DraggedActor)
590       Иначе
590         Если (DraggedNode->GetType() == EVariantManagerNodeType::Variant)
592           Объявляет — TSharedPtr<FVariantManagerVariantNode> DraggedVariantNode = StaticCastSharedRef<FVariantManagerVariantNode>(DraggedNode);
593           Если (DraggedVariantNode.IsValid())
595             Вызывает DraggedVariants.Add(&DraggedVariantNode->GetVariant())
598         Иначе
598           Если (DraggedNode->GetType() == EVariantManagerNodeType::VariantSet)
600             Объявляет — TSharedPtr<FVariantManagerVariantSetNode> DraggedVariantSetNode = StaticCastSharedRef<FVariantManagerVariantSetNode>(DraggedNode);
601             Если (DraggedVariantSetNode.IsValid())
603               Вызывает DraggedVariantSets.Add(&DraggedVariantSetNode->GetVariantSet())
608     Объявляет — int32 NumDraggedBindings = DraggedBindings.Num();
609     Объявляет — int32 NumDraggedVariants = DraggedVariants.Num();
610     Объявляет — int32 NumDraggedVariantSets = DraggedVariantSets.Num();
612     Если (NumDraggedBindings > 0)
614       Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("VariantSetNodeDropBindings", "Drop {0} actor {0}|plural(one=binding,other=bindings) on variant set '{1}'"), NumDraggedBindings, GetDisplayName()));
620       Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& ChildNode : GetChildNodes())
622         Если (ChildNode->GetType() == EVariantManagerNodeType::Variant)
624           Объявляет — TSharedPtr<FVariantManagerVariantNode> ChildVarNode = StaticCastSharedRef<FVariantManagerVariantNode>(ChildNode);
625           Объявляет — UVariant* Var = &ChildVarNode->GetVariant();
627           Вызывает VarMan->DuplicateObjectBindings(DraggedBindings, Var)
629         Иначе
629           Если (ChildNode->GetType() == EVariantManagerNodeType::VariantSet)
631             Объявляет — TSharedPtr<FVariantManagerVariantSetNode> VariantSetNode = StaticCastSharedRef<FVariantManagerVariantSetNode>(ChildNode);
632             Если (VariantSetNode.IsValid())
634               Вызывает DraggedVariantSets.Add(&VariantSetNode->GetVariantSet())
640       Объявляет — TSet<FString>& SelectedPaths = VarMan->GetSelection().GetSelectedNodePaths();
641       Перебор — for (UVariantObjectBinding* Binding : DraggedBindings)
643         Вызывает SelectedPaths.Add(Binding->GetPathName())
646       Если (TSharedPtr<SVariantManager> VariantManagerWidget = VarMan->GetVariantManagerWidget())
648         Вызывает VariantManagerWidget->RefreshActorList()
651     Иначе
651       Если (NumDraggedVariants > 0)
653         Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("VariantSetNodeDropVariants", "Drop {0} {0}|plural(one=variant,other=variants) on variant set '{1}'"), NumDraggedVariants, GetDisplayName()));
658         Объявляет — FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
659         Если (ModifierKeysState.IsControlDown())
661           Вызывает VarMan->DuplicateVariants(DraggedVariants, &GetVariantSet())
663         Иначе
665           Вызывает VarMan->MoveVariants(DraggedVariants, &GetVariantSet())
669         Объявляет — TSet<FString>& SelectedPaths = VarMan->GetSelection().GetSelectedNodePaths();
670         Перебор — for (UVariant* Variant : DraggedVariants)
672           Вызывает SelectedPaths.Add(Variant->GetPathName())
675         Если (TSharedPtr<SVariantManager> VariantManagerWidget = VarMan->GetVariantManagerWidget())
677           Вызывает VariantManagerWidget->RefreshVariantTree()
680       Иначе
680         Если (NumDraggedVariantSets > 0)
682           Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("VariantSetNodeDropVariantSets", "Drop {0} variant {0}|plural(one=set,other=sets) near variant set '{1}'"), NumDraggedVariantSets, GetDisplayName()));
687           Объявляет — ULevelVariantSets* ParentLevelVarSet = VarSet->GetParent();
688           Если (!ParentLevelVarSet )
690             Завершает вызов без значения
693           Объявляет — int32 TargetIndex = ParentLevelVarSet ->GetVariantSetIndex(VarSet);
694           Если (TargetIndex != INDEX_NONE && ItemDropZone != EItemDropZone::AboveItem)
696             Обновляет TargetIndex операцией += с 1
699           Объявляет — FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
700           Если (ModifierKeysState.IsControlDown())
702             Вызывает VarMan->DuplicateVariantSets(DraggedVariantSets, ParentLevelVarSet, TargetIndex)
704           Иначе
706             Вызывает VarMan->MoveVariantSets(DraggedVariantSets, ParentLevelVarSet, TargetIndex)
709             Объявляет — TSet<FString>& SelectedPaths = VarMan->GetSelection().GetSelectedNodePaths();
710             Перебор — for (UVariantSet* DraggedVariantSet : DraggedVariantSets)
712               Вызывает SelectedPaths.Add(DraggedVariantSet->GetPathName())
716           Если (TSharedPtr<SVariantManager> VariantManagerWidget = VarMan->GetVariantManagerWidget())
718             Вызывает VariantManagerWidget->RefreshVariantTree()
```

<a id="sym-201939"></a>

## FVariantManagerVariantSetNode::BuildContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 724 · function

```
void FVariantManagerVariantSetNode::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 724–757

```
726 Вызывает FVariantManagerDisplayNode::BuildContextMenu(MenuBuilder)
728 Вызывает MenuBuilder.BeginSection("VariantSet", LOCTEXT("VariantSetSectionText", "VariantSet"))
729 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("VariantSetAddVariantContextText", "Add Variant"), LOCTEXT("VariantSetAddVariantContextToolTip", "Creates and adds a new variant to this variant set"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this] { TSharedPtr<FVariantManager> VariantManagerPtr = GetVariantManager().Pin(); if (VariantManagerPtr.IsValid()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("VariantSetNodeAddVariantTransaction", "Create a new variant for variant set '{0}'"), GetDisplayName())); VariantManagerPtr->CreateVariant(&GetVariantSet()); if (TSharedPtr<SVariantManager> VariantManagerWidget = VariantManagerPtr->GetVariantManagerWidget()) { VariantManagerWidget->RefreshVariantTree(); } } })))
749 Вызывает MenuBuilder.EndSection()
751 Вызывает MenuBuilder.BeginSection(TEXT("Thumbnail"), LOCTEXT("ThumbnailSectionText", "Thumbnail"))
752 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().CreateThumbnailCommand)
753 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().SelectThumbnailAssetCommand)
754 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().LoadThumbnailCommand)
755 Вызывает MenuBuilder.AddMenuEntry(FVariantManagerEditorCommands::Get().ClearThumbnailCommand)
756 Вызывает MenuBuilder.EndSection()
```

<a id="sym-201940"></a>

## FVariantManagerVariantSetNode::BuildContextMenu::__anonee4928540202

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 734 · function

```
FVariantManagerVariantSetNode::BuildContextMenu::__anonee4928540202
```

Лямбда AST · строки 734–748

```
733 Захват лямбды — [this]
735 Объявляет — TSharedPtr<FVariantManager> VariantManagerPtr = GetVariantManager().Pin();
736 Если (VariantManagerPtr.IsValid())
738   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("VariantSetNodeAddVariantTransaction", "Create a new variant for variant set '{0}'"), GetDisplayName()));
742   Вызывает VariantManagerPtr->CreateVariant(&GetVariantSet())
743   Если (TSharedPtr<SVariantManager> VariantManagerWidget = VariantManagerPtr->GetVariantManagerWidget())
745     Вызывает VariantManagerWidget->RefreshVariantTree()
```

<a id="sym-201941"></a>

## FVariantManagerVariantSetNode::GetVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 759 · function

```
UVariantSet & FVariantManagerVariantSetNode::GetVariantSet() const
```

Границы Ctags · строки 759–762

```
761 Возвращает VariantSet
```

<a id="sym-201942"></a>

## FVariantManagerVariantSetNode::AreAssetsAcceptableForDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 764 · function

```
bool FVariantManagerVariantSetNode::AreAssetsAcceptableForDrop(TArrayView<FAssetData> AssetDatas) const
```

AST · строки 764–789

```
766 Если (AssetDatas.Num() == 1)
768   Объявляет — const FAssetData& AssetData = AssetDatas[0];
769   Если (UObject* Object = AssetData.GetAsset())
771     Если (Cast<ULevelVariantSets>(Object))
773       Возвращает false
777     Объявляет — FName ObjectName = *Object->GetFullName();
778     Объявляет — FThumbnailMap Map;
779     Вызывает ThumbnailTools::ConditionallyLoadThumbnailsForObjects({ObjectName}, Map)
781     Если (FObjectThumbnail* OldThumbnail = Map.Find(ObjectName))
783       Возвращает true
788 Возвращает false
```

<a id="sym-201943"></a>

## FVariantManagerVariantSetNode::HandleAssetsDropped

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 791 · function

```
void FVariantManagerVariantSetNode::HandleAssetsDropped(const FDragDropEvent & DragDropEvent,TArrayView<FAssetData> AssetDatas)
```

AST · строки 791–810

```
793 Если (AssetDatas.Num() == 1)
795   Объявляет — const FAssetData& AssetData = AssetDatas[0];
796   Если (UObject* Asset = AssetData.GetAsset())
798     Объявляет — FScopedTransaction Transaction(LOCTEXT("VariantSetNodeSetThumbnailTransaction", "Set thumbnail for variant set"));
799     Вызывает VariantSet.Modify()
800     Вызывает VariantSet.SetThumbnailFromObject(Asset)
801     Если (TSharedPtr<FVariantManager> VariantManager = GetVariantManager().Pin())
803       Если (TSharedPtr<SVariantManager> VariantManagerWidget = VariantManager->GetVariantManagerWidget())
805         Вызывает VariantManagerWidget->RefreshVariantTree()
```

<a id="sym-201944"></a>

## FVariantManagerVariantSetNode::GetNodeBorderImage

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.cpp, строка 812 · function

```
const FSlateBrush * FVariantManagerVariantSetNode::GetNodeBorderImage() const
```

AST · строки 812–815

```
814 Возвращает IsExpanded() ? ExpandedBackgroundBrush : CollapsedBackgroundBrush
```

<a id="sym-201945"></a>

## FVariantManagerVariantSetNode::FVariantManagerVariantSetNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 20 · prototype

```
FVariantManagerVariantSetNode::FVariantManagerVariantSetNode(UVariantSet & InVariantSet,TSharedPtr<FVariantManagerDisplayNode> InParentNode,TWeakPtr<FVariantManagerNodeTree> InParentTree)
```

[Разбор связанной реализации](symbols-0202.md#sym-201924)

<a id="sym-201946"></a>

## FVariantManagerVariantSetNode::GetRowStyle

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 23 · prototype

```
const FTableRowStyle * FVariantManagerVariantSetNode::GetRowStyle() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201925)

Комментарий исходника

```
FVariantManagerDisplayNode interface
```

<a id="sym-201947"></a>

## FVariantManagerVariantSetNode::GetType

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 24 · prototype

```
EVariantManagerNodeType FVariantManagerVariantSetNode::GetType() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201930)

<a id="sym-201948"></a>

## FVariantManagerVariantSetNode::IsReadOnly

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 25 · prototype

```
bool FVariantManagerVariantSetNode::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201931)

<a id="sym-201949"></a>

## FVariantManagerVariantSetNode::GetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 26 · prototype

```
FText FVariantManagerVariantSetNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201932)

<a id="sym-201950"></a>

## FVariantManagerVariantSetNode::SetDisplayName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 27 · prototype

```
void FVariantManagerVariantSetNode::SetDisplayName(const FText & NewDisplayName)
```

[Разбор связанной реализации](symbols-0202.md#sym-201933)

<a id="sym-201951"></a>

## FVariantManagerVariantSetNode::HandleNodeLabelTextChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 28 · prototype

```
void FVariantManagerVariantSetNode::HandleNodeLabelTextChanged(const FText & NewLabel,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0202.md#sym-201934)

<a id="sym-201952"></a>

## FVariantManagerVariantSetNode::IsSelectable

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 29 · prototype

```
bool FVariantManagerVariantSetNode::IsSelectable() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201935)

<a id="sym-201953"></a>

## FVariantManagerVariantSetNode::CanDrag

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 30 · prototype

```
bool FVariantManagerVariantSetNode::CanDrag() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201936)

<a id="sym-201954"></a>

## FVariantManagerVariantSetNode::CanDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 31 · prototype

```
TOptional<EItemDropZone> FVariantManagerVariantSetNode::CanDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201937)

<a id="sym-201955"></a>

## FVariantManagerVariantSetNode::Drop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 32 · prototype

```
void FVariantManagerVariantSetNode::Drop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-0202.md#sym-201938)

<a id="sym-201956"></a>

## FVariantManagerVariantSetNode::BuildContextMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 33 · prototype

```
void FVariantManagerVariantSetNode::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0202.md#sym-201939)

<a id="sym-201957"></a>

## FVariantManagerVariantSetNode::GetNodeBorderImage

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 34 · prototype

```
const FSlateBrush * FVariantManagerVariantSetNode::GetNodeBorderImage() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201944)

<a id="sym-201958"></a>

## FVariantManagerVariantSetNode::GetCustomOutlinerContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 35 · prototype

```
TSharedRef<SWidget> FVariantManagerVariantSetNode::GetCustomOutlinerContent(TSharedPtr<SVariantManagerTableRow> InTableRow)
```

[Разбор связанной реализации](symbols-0202.md#sym-201926)

<a id="sym-201959"></a>

## FVariantManagerVariantSetNode::GetThumbnailWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 36 · prototype

```
TSharedRef<SWidget> FVariantManagerVariantSetNode::GetThumbnailWidget()
```

[Разбор связанной реализации](symbols-0202.md#sym-201928)

<a id="sym-201960"></a>

## FVariantManagerVariantSetNode::SetExpansionState

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 37 · prototype

```
void FVariantManagerVariantSetNode::SetExpansionState(bool bInExpanded)
```

[Разбор связанной реализации](symbols-0202.md#sym-201929)

<a id="sym-201961"></a>

## FVariantManagerVariantSetNode::GetVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 40 · prototype

```
UVariantSet & FVariantManagerVariantSetNode::GetVariantSet() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201941)

Комментарий исходника

```
Gets the folder data for this display node.
```

<a id="sym-201962"></a>

## FVariantManagerVariantSetNode::AreAssetsAcceptableForDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 43 · prototype

```
bool FVariantManagerVariantSetNode::AreAssetsAcceptableForDrop(TArrayView<FAssetData> AssetDatas) const
```

[Разбор связанной реализации](symbols-0202.md#sym-201942)

<a id="sym-201963"></a>

## FVariantManagerVariantSetNode::HandleAssetsDropped

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/DisplayNodes/VariantManagerVariantSetNode.h, строка 44 · prototype

```
void FVariantManagerVariantSetNode::HandleAssetsDropped(const FDragDropEvent & DragDropEvent,TArrayView<FAssetData> AssetDatas)
```

[Разбор связанной реализации](symbols-0202.md#sym-201943)

<a id="sym-201964"></a>

## FLevelVariantSetsEditorToolkit::FLevelVariantSetsEditorToolkit

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 15 · function

```
FLevelVariantSetsEditorToolkit::FLevelVariantSetsEditorToolkit()
```

AST · строки 15–18

```
16 Инициализирует — : LevelVariantSets(nullptr)
17 Пустое тело функции.
```

<a id="sym-201965"></a>

## FLevelVariantSetsEditorToolkit::~FLevelVariantSetsEditorToolkit

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 20 · function

```
FLevelVariantSetsEditorToolkit::~FLevelVariantSetsEditorToolkit()
```

AST · строки 20–28

```
22 Вызывает VariantManager->Close()
24 Если (CreatedTab.IsValid())
26   Вызывает CreatedTab.Pin()->RequestCloseTab()
```

<a id="sym-201966"></a>

## FLevelVariantSetsEditorToolkit::Initialize

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 30 · function

```
void FLevelVariantSetsEditorToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,ULevelVariantSets * InLevelVariantSets)
```

AST · строки 30–87

```
32 Объявляет — FName TabID = GetVariantManagerTabID();
34 Операция — struct Local { static void OnVariantManagerClosed(TSharedRef<SDockTab> DockTab, TWeakPtr<IAssetEditorInstance> InLevelVariantSetsAssetEditor) { TSharedPtr<IAssetEditorInstance> AssetEditorInstance = InLevelVariantSetsAssetEditor.Pin(); if (AssetEditorInstance.IsValid()) { InLevelVariantSetsAssetEditor.Pin()->CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed); } } }
48 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_LevelVariantSetsEditor") ->AddArea ( FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->AddTab(TabID, ETabState::OpenedTab) ) );
59 Записывает в LevelVariantSets значение InLevelVariantSets
61 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
62 Объявляет — const bool bCreateDefaultToolbar = false;
64 Записывает в VariantManager значение FModuleManager::LoadModuleChecked<IVariantManagerModule>("VariantManager").CreateVariantManager(LevelVariantSets)
67 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
68 Объявляет — TSharedPtr<FTabManager> EditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
73 Если (EditorTabManager->FindExistingLiveTab(TabID).IsValid())
75   Вызывает EditorTabManager->TryInvokeTab(TabID)->RequestCloseTab()
78 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, TEXT("VariantManagerApp"), StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, LevelVariantSets)
80 Объявляет — TSharedPtr<SDockTab> Tab = EditorTabManager->TryInvokeTab(TabID);
81 Если (Tab.IsValid())
83   Вызывает Tab->SetContent(VariantManager->GetVariantManagerWidget().ToSharedRef())
84   Вызывает Tab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateStatic(&Local::OnVariantManagerClosed, TWeakPtr<IAssetEditorInstance>(SharedThis(this))))
86 Записывает в CreatedTab значение Tab
```

<a id="sym-201967"></a>

## FLevelVariantSetsEditorToolkit::Initialize::Local::OnVariantManagerClosed

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 36 · function

```
void FLevelVariantSetsEditorToolkit::Initialize::Local::OnVariantManagerClosed(TSharedRef<SDockTab> DockTab,TWeakPtr<IAssetEditorInstance> InLevelVariantSetsAssetEditor)
```

AST · строки 36–44

```
38 Объявляет — TSharedPtr<IAssetEditorInstance> AssetEditorInstance = InLevelVariantSetsAssetEditor.Pin();
40 Если (AssetEditorInstance.IsValid())
42   Вызывает InLevelVariantSetsAssetEditor.Pin()->CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed)
```

<a id="sym-201968"></a>

## FLevelVariantSetsEditorToolkit::GetBaseToolkitName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 89 · function

```
FText FLevelVariantSetsEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Level Variant Sets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает LOCTEXT("AppLabel", "Level Variant Sets")
```

<a id="sym-201969"></a>

## FLevelVariantSetsEditorToolkit::GetToolkitFName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 94 · function

```
FName FLevelVariantSetsEditorToolkit::GetToolkitFName() const
```

AST · строки 94–97

```
96 Возвращает FName(TEXT("LevelVariantSetsEditor"))
```

<a id="sym-201970"></a>

## FLevelVariantSetsEditorToolkit::GetWorldCentricTabColorScale

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 99 · function

```
FLinearColor FLevelVariantSetsEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат GetWorldCentricTabColorScaleStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает GetWorldCentricTabColorScaleStatic()
```

<a id="sym-201971"></a>

## FLevelVariantSetsEditorToolkit::GetWorldCentricTabPrefix

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 104 · function

```
FString FLevelVariantSetsEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 104–107

```
106 Возвращает LOCTEXT("WorldCentricTabPrefix", "VariantManager ").ToString()
```

<a id="sym-201972"></a>

## FLevelVariantSetsEditorToolkit::GetVariantManagerTabID

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 109 · function

```
FName FLevelVariantSetsEditorToolkit::GetVariantManagerTabID()
```

AST · строки 109–112

```
111 Возвращает FName(TEXT("VariantManager_VariantManagerMain"))
```

<a id="sym-201973"></a>

## FLevelVariantSetsEditorToolkit::GetWorldCentricTabColorScaleStatic

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 114 · function

```
FLinearColor FLevelVariantSetsEditorToolkit::GetWorldCentricTabColorScaleStatic()
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.0f, 0.0f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FLinearColor(0.7f, 0.0f, 0.0f, 0.5f)
```

<a id="sym-201974"></a>

## FLevelVariantSetsEditorToolkit::HandleTabManagerSpawnTab

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 119 · function

```
TSharedRef<SDockTab> FLevelVariantSetsEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 119–125

```
121 Возвращает SNew(SDockTab) .Label(LOCTEXT("VariantManagerMainTitle", "VariantManager")) .TabColorScale(GetWorldCentricTabColorScaleStatic()) .TabRole(ETabRole::PanelTab)
```

<a id="sym-201975"></a>

## FLevelVariantSetsEditorToolkit::OnRequestClose

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 127 · function

```
bool FLevelVariantSetsEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 127–130

```
129 Возвращает true
```

<a id="sym-201976"></a>

## FLevelVariantSetsEditorToolkit::CanFindInContentBrowser

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 132 · function

```
bool FLevelVariantSetsEditorToolkit::CanFindInContentBrowser() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 132–135

```
134 Возвращает false
```

<a id="sym-201977"></a>

## FLevelVariantSetsEditorToolkit::FocusWindow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.cpp, строка 137 · function

```
void FLevelVariantSetsEditorToolkit::FocusWindow(UObject * ObjectToFocusOn)
```

AST · строки 137–145

```
139 Вызывает FAssetEditorToolkit::FocusWindow(ObjectToFocusOn)
141 Если (CreatedTab.IsValid())
143   Вызывает CreatedTab.Pin()->DrawAttention()
```

<a id="sym-201978"></a>

## FLevelVariantSetsEditorToolkit::FLevelVariantSetsEditorToolkit

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 22 · prototype

```
FLevelVariantSetsEditorToolkit::FLevelVariantSetsEditorToolkit()
```

[Разбор связанной реализации](symbols-0202.md#sym-201964)

<a id="sym-201979"></a>

## FLevelVariantSetsEditorToolkit::~FLevelVariantSetsEditorToolkit

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 23 · prototype

```
FLevelVariantSetsEditorToolkit::~FLevelVariantSetsEditorToolkit()
```

[Разбор связанной реализации](symbols-0202.md#sym-201965)

<a id="sym-201980"></a>

## FLevelVariantSetsEditorToolkit::Initialize

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 25 · prototype

```
void FLevelVariantSetsEditorToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,ULevelVariantSets * LevelVariantSets)
```

[Разбор связанной реализации](symbols-0202.md#sym-201966)

<a id="sym-201981"></a>

## FLevelVariantSetsEditorToolkit::AddReferencedObjects

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 28 · function

```
void FLevelVariantSetsEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами LevelVariantSets. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Collector.AddReferencedObject(LevelVariantSets)
```

<a id="sym-201982"></a>

## FLevelVariantSetsEditorToolkit::GetReferencerName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 32 · function

```
FString FLevelVariantSetsEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FLevelVariantSetsEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает TEXT("FLevelVariantSetsEditorToolkit")
```

<a id="sym-201983"></a>

## FLevelVariantSetsEditorToolkit::OnRequestClose

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 36 · prototype

```
bool FLevelVariantSetsEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0202.md#sym-201975)

<a id="sym-201984"></a>

## FLevelVariantSetsEditorToolkit::CanFindInContentBrowser

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 37 · prototype

```
bool FLevelVariantSetsEditorToolkit::CanFindInContentBrowser() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201976)

<a id="sym-201985"></a>

## FLevelVariantSetsEditorToolkit::FocusWindow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 38 · prototype

```
void FLevelVariantSetsEditorToolkit::FocusWindow(UObject * ObjectToFocusOn=nullptr)
```

[Разбор связанной реализации](symbols-0202.md#sym-201977)

<a id="sym-201986"></a>

## FLevelVariantSetsEditorToolkit::GetBaseToolkitName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 41 · prototype

```
FText FLevelVariantSetsEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201968)

Комментарий исходника

```
~ IToolkit interface
```

<a id="sym-201987"></a>

## FLevelVariantSetsEditorToolkit::GetToolkitFName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 42 · prototype

```
FName FLevelVariantSetsEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201969)

<a id="sym-201988"></a>

## FLevelVariantSetsEditorToolkit::GetWorldCentricTabColorScale

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 43 · prototype

```
FLinearColor FLevelVariantSetsEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201970)

<a id="sym-201989"></a>

## FLevelVariantSetsEditorToolkit::GetWorldCentricTabPrefix

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 44 · prototype

```
FString FLevelVariantSetsEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0202.md#sym-201971)

<a id="sym-201990"></a>

## FLevelVariantSetsEditorToolkit::GetVariantManagerTabID

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 48 · prototype

```
FName FLevelVariantSetsEditorToolkit::GetVariantManagerTabID()
```

[Разбор связанной реализации](symbols-0202.md#sym-201972)

Комментарий исходника

```
Static methods that can be used by the VariantManagerModule to spawn an empty tab when
doing Window > Variant Manager. Our regular methods also end up calling these
```

<a id="sym-201991"></a>

## FLevelVariantSetsEditorToolkit::GetWorldCentricTabColorScaleStatic

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 49 · prototype

```
FLinearColor FLevelVariantSetsEditorToolkit::GetWorldCentricTabColorScaleStatic()
```

[Разбор связанной реализации](symbols-0202.md#sym-201973)

<a id="sym-201992"></a>

## FLevelVariantSetsEditorToolkit::HandleTabManagerSpawnTab

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/LevelVariantSetsEditorToolkit.h, строка 53 · prototype

```
TSharedRef<SDockTab> FLevelVariantSetsEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0202.md#sym-201974)

Комментарий исходника

```
Callback for spawning tabs.
```

<a id="sym-201993"></a>

## UPropertyTemplateObject::UPropertyTemplateObject

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/PropertyTemplateObject.cpp, строка 8 · function

```
UPropertyTemplateObject::UPropertyTemplateObject(const FObjectInitializer & Init)
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-201994"></a>

## UPropertyTemplateObject::GetPropertyNameFromClass

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/PropertyTemplateObject.h, строка 33 · function

```
FName UPropertyTemplateObject::GetPropertyNameFromClass(const FFieldClass * PropertyType)
```

AST · строки 33–50

```
35 Объявляет — FString PropName;
36 Если (PropertyType == FBoolProperty::StaticClass())
38   Записывает в PropName значение TEXT("bCapturedBoolProperty")
40 Иначе
40   Если (PropertyType == FClassProperty::StaticClass())
42     Записывает в PropName значение TEXT("CapturedObjectProperty")
44   Иначе
46     Записывает в PropName значение TEXT("Captured") + PropertyType->GetName()
49 Возвращает FName(*PropName)
```

<a id="sym-201995"></a>

## SDependencyRow::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 23 · function

```
void SDependencyRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,FVariantDependencyModelPtr InDependencyModel,bool bInteractionEnabled)
```

AST · строки 23–44

```
25 Если (InDependencyModel.IsValid())
27   Записывает в bIsDivider значение InDependencyModel->bIsDivider
28   Записывает в bIsDependent значение InDependencyModel->bIsDependent
29   Записывает в ParentVariantPtr значение InDependencyModel->ParentVariant
30   Записывает в Dependency значение InDependencyModel->Dependency
32 Иначе
34   Вызывает ParentVariantPtr.Reset()
35   Записывает в Dependency значение nullptr
38 Вызывает RebuildVariantSetOptions()
39 Вызывает RebuildVariantOptions()
41 Вызывает SMultiColumnTableRow<FVariantDependencyModelPtr>::Construct(FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow")), InOwnerTableView)
```

<a id="sym-201996"></a>

## SDependencyRow::GenerateWidgetForColumn

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 46 · function

```
TSharedRef<SWidget> SDependencyRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 46–166

```
48 Если (bIsDivider)
50   Если (InColumnName == VariantSetColumn || InColumnName == VariantColumn)
52     Возвращает SNew(SBox) .Padding(0, 15, 0, 15) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Horizontal) .Thickness(1) .SeparatorImage(FAppStyle::GetBrush("WhiteBrush")) ] ]
68 Иначе
68   Если (ParentVariantPtr.IsValid())
70     Если (InColumnName == VisibilityColumn)
72       Возвращает SNew(SBox) .HeightOverride(21) .WidthOverride(21) [ SNew(SButton) .IsFocusable(false) .ToolTipText(LOCTEXT("ToggleDependency", "Enable or disable this dependency")) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility_Raw(this, &SDependencyRow::OnGetEyeIconVisibility) .OnClicked(this, &SDependencyRow::OnEnableRowToggled) [ SNew(SImage) .Image_Lambda([this]() { if (Dependency && Dependency->bEnabled) { return FAppStyle::GetBrush("Level.VisibleIcon16x"); } return FAppStyle::GetBrush("Level.NotVisibleIcon16x"); }) ] ]
98     Иначе
98       Если (InColumnName == VariantSetColumn)
100         Возвращает SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .HeightOverride(21) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.7f) [ SNew(SComboBox<TSharedPtr<FText>>) .ComboBoxStyle(&FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>(TEXT("SimpleComboBox"))) .OptionsSource(&VariantSetOptions) .OnGenerateWidget_Lambda([](TSharedPtr<FText> Item) { return SNew(STextBlock).Text(*Item); }) .Content() [ SNew(STextBlock) .Text(this, bIsDependent ? &SDependencyRow::GetDependentVariantSetText : &SDependencyRow::GetSelectedVariantSetOption) ] .OnSelectionChanged(this, &SDependencyRow::OnSelectedVariantSetChanged) ] + SHorizontalBox::Slot() .FillWidth(0.3f) [ SNew(SSpacer) ] ]
131       Иначе
133         Возвращает SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .HeightOverride(21) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.7f) [ SNew(SComboBox<TSharedPtr<FText>>) .ComboBoxStyle(&FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>(TEXT("SimpleComboBox"))) .OptionsSource(&VariantOptions) .OnGenerateWidget_Lambda([](TSharedPtr<FText> Item) { return SNew(STextBlock).Text(*Item); }) .Content() [ SNew(STextBlock) .Text(this, bIsDependent ? &SDependencyRow::GetDependentVariantText : &SDependencyRow::GetSelectedVariantOption) ] .OnSelectionChanged(this, &SDependencyRow::OnSelectedVariantChanged) ] + SHorizontalBox::Slot() .FillWidth(0.3f) [ SNew(SSpacer) ] ]
165 Возвращает SNew(SBox)
```

<a id="sym-201997"></a>

## SDependencyRow::GenerateWidgetForColumn::__anon95fab2c90102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 88 · function

```
SDependencyRow::GenerateWidgetForColumn::__anon95fab2c90102()
```

Лямбда AST · строки 88–94

```
87 Захват лямбды — [this]
89 Если (Dependency && Dependency->bEnabled)
91   Возвращает FAppStyle::GetBrush("Level.VisibleIcon16x")
93 Возвращает FAppStyle::GetBrush("Level.NotVisibleIcon16x")
```

<a id="sym-201998"></a>

## SDependencyRow::GenerateWidgetForColumn::__anon95fab2c90202

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 113 · function

```
SDependencyRow::GenerateWidgetForColumn::__anon95fab2c90202(TSharedPtr<FText> Item)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — []
114 Возвращает SNew(STextBlock).Text(*Item)
```

<a id="sym-201999"></a>

## SDependencyRow::GenerateWidgetForColumn::__anon95fab2c90302

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 146 · function

```
SDependencyRow::GenerateWidgetForColumn::__anon95fab2c90302(TSharedPtr<FText> Item)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — []
147 Возвращает SNew(STextBlock).Text(*Item)
```

<a id="sym-202000"></a>

## SDependencyRow::OnGetEyeIconVisibility

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 168 · function

```
EVisibility SDependencyRow::OnGetEyeIconVisibility() const
```

AST · строки 168–175

```
170 Если (bIsDependent)
172   Возвращает EVisibility::Collapsed
174 Возвращает (Dependency && !Dependency->bEnabled) || IsHovered() || IsSelected() ? EVisibility::Visible : EVisibility::Hidden
```

