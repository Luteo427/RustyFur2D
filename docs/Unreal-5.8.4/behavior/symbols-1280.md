# Записи 1279001–1280000

[По модулям](README.md) · [Предыдущий том](symbols-1279.md) · [Следующий том](symbols-1281.md)

<a id="sym-1279001"></a>

## FDatasmithSceneImpl::RemoveTextureAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1681 · prototype

```
UE_API void FDatasmithSceneImpl::RemoveTextureAt(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278465)

<a id="sym-1279002"></a>

## FDatasmithSceneImpl::EmptyTextures

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1682 · function

```
void FDatasmithSceneImpl::EmptyTextures()
```

Передаёт управление Textures.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1682–1682

```
1682 Вызывает Textures.Empty()
```

<a id="sym-1279003"></a>

## FDatasmithSceneImpl::SetPostProcess

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1684 · function

```
void FDatasmithSceneImpl::SetPostProcess(const TSharedPtr<IDatasmithPostProcessElement> & InPostProcess)
```

Выполняет присваивание PostProcess.Inner из InPostProcess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1684–1684

```
1684 Записывает в PostProcess.Inner значение InPostProcess
```

<a id="sym-1279004"></a>

## FDatasmithSceneImpl::GetPostProcess

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1685 · function

```
TSharedPtr<IDatasmithPostProcessElement> FDatasmithSceneImpl::GetPostProcess()
```

AST · строки 1685–1685

```
1685 Возвращает PostProcess.Inner
```

<a id="sym-1279005"></a>

## FDatasmithSceneImpl::GetPostProcess

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1686 · function

```
const TSharedPtr<IDatasmithPostProcessElement> & FDatasmithSceneImpl::GetPostProcess() const
```

Границы Ctags · строки 1686–1686

```
1686 Возвращает PostProcess.Inner
```

<a id="sym-1279006"></a>

## FDatasmithSceneImpl::SetUsePhysicalSky

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1688 · function

```
void FDatasmithSceneImpl::SetUsePhysicalSky(bool bInUsePhysicalSky)
```

Выполняет присваивание bUseSky из bInUsePhysicalSky. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1688–1688

```
1688 Записывает в bUseSky значение bInUsePhysicalSky
```

<a id="sym-1279007"></a>

## FDatasmithSceneImpl::GetUsePhysicalSky

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1689 · function

```
bool FDatasmithSceneImpl::GetUsePhysicalSky() const
```

AST · строки 1689–1689

```
1689 Возвращает bUseSky
```

<a id="sym-1279008"></a>

## FDatasmithSceneImpl::AddMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1691 · function

```
void FDatasmithSceneImpl::AddMetaData(const TSharedPtr<IDatasmithMetaDataElement> & InMetaData)
```

AST · строки 1691–1691

```
1691 Вызывает MetaData.Add(InMetaData)
1691 Вызывает GetElementToMetaDataCache().Add(InMetaData->GetAssociatedElement(), InMetaData)
```

<a id="sym-1279009"></a>

## FDatasmithSceneImpl::GetMetaDataCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1692 · function

```
int32 FDatasmithSceneImpl::GetMetaDataCount() const
```

Возвращает результат MetaData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1692–1692

```
1692 Возвращает MetaData.Num()
```

<a id="sym-1279010"></a>

## FDatasmithSceneImpl::GetMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1693 · prototype

```
UE_API TSharedPtr<IDatasmithMetaDataElement> FDatasmithSceneImpl::GetMetaData(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278442)

<a id="sym-1279011"></a>

## FDatasmithSceneImpl::GetMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1694 · prototype

```
UE_API const TSharedPtr<IDatasmithMetaDataElement> & FDatasmithSceneImpl::GetMetaData(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278443)

<a id="sym-1279012"></a>

## FDatasmithSceneImpl::GetMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1695 · prototype

```
UE_API TSharedPtr<IDatasmithMetaDataElement> FDatasmithSceneImpl::GetMetaData(const TSharedPtr<IDatasmithElement> & Element)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278444)

<a id="sym-1279013"></a>

## FDatasmithSceneImpl::GetMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1696 · prototype

```
UE_API const TSharedPtr<IDatasmithMetaDataElement> & FDatasmithSceneImpl::GetMetaData(const TSharedPtr<IDatasmithElement> & Element) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278445)

<a id="sym-1279014"></a>

## FDatasmithSceneImpl::RemoveMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1697 · prototype

```
UE_API void FDatasmithSceneImpl::RemoveMetaData(const TSharedPtr<IDatasmithMetaDataElement> & Element)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278446)

<a id="sym-1279015"></a>

## FDatasmithSceneImpl::RemoveMetaDataAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1698 · prototype

```
UE_API void FDatasmithSceneImpl::RemoveMetaDataAt(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278447)

<a id="sym-1279016"></a>

## FDatasmithSceneImpl::AddLevelSequence

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1700 · function

```
void FDatasmithSceneImpl::AddLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> & InSequence)
```

Передаёт управление LevelSequences.Add с аргументами InSequence. Сам вызов записан как отдельная инструкция.

AST · строки 1700–1700

```
1700 Вызывает LevelSequences.Add(InSequence)
```

<a id="sym-1279017"></a>

## FDatasmithSceneImpl::GetLevelSequencesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1701 · function

```
int32 FDatasmithSceneImpl::GetLevelSequencesCount() const
```

Возвращает результат LevelSequences.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1701–1701

```
1701 Возвращает LevelSequences.Num()
```

<a id="sym-1279018"></a>

## FDatasmithSceneImpl::GetLevelSequence

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1702 · prototype

```
UE_API TSharedPtr<IDatasmithLevelSequenceElement> FDatasmithSceneImpl::GetLevelSequence(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278449)

<a id="sym-1279019"></a>

## FDatasmithSceneImpl::GetLevelSequence

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1703 · prototype

```
UE_API const TSharedPtr<IDatasmithLevelSequenceElement> & FDatasmithSceneImpl::GetLevelSequence(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278450)

<a id="sym-1279020"></a>

## FDatasmithSceneImpl::RemoveLevelSequence

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1704 · function

```
void FDatasmithSceneImpl::RemoveLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> & InSequence)
```

Передаёт управление LevelSequences.Remove с аргументами InSequence. Сам вызов записан как отдельная инструкция.

AST · строки 1704–1704

```
1704 Вызывает LevelSequences.Remove(InSequence)
```

<a id="sym-1279021"></a>

## FDatasmithSceneImpl::RemoveLevelSequenceAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1705 · prototype

```
UE_API void FDatasmithSceneImpl::RemoveLevelSequenceAt(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278451)

<a id="sym-1279022"></a>

## FDatasmithSceneImpl::AddLevelVariantSets

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1707 · function

```
void FDatasmithSceneImpl::AddLevelVariantSets(const TSharedPtr<IDatasmithLevelVariantSetsElement> & InLevelVariantSets)
```

Передаёт управление LevelVariantSets.Add с аргументами InLevelVariantSets. Сам вызов записан как отдельная инструкция.

AST · строки 1707–1707

```
1707 Вызывает LevelVariantSets.Add(InLevelVariantSets)
```

<a id="sym-1279023"></a>

## FDatasmithSceneImpl::GetLevelVariantSetsCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1708 · function

```
int32 FDatasmithSceneImpl::GetLevelVariantSetsCount() const
```

Возвращает результат LevelVariantSets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1708–1708

```
1708 Возвращает LevelVariantSets.Num()
```

<a id="sym-1279024"></a>

## FDatasmithSceneImpl::GetLevelVariantSets

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1709 · prototype

```
UE_API TSharedPtr<IDatasmithLevelVariantSetsElement> FDatasmithSceneImpl::GetLevelVariantSets(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278452)

<a id="sym-1279025"></a>

## FDatasmithSceneImpl::GetLevelVariantSets

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1710 · prototype

```
UE_API const TSharedPtr<IDatasmithLevelVariantSetsElement> & FDatasmithSceneImpl::GetLevelVariantSets(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278453)

<a id="sym-1279026"></a>

## FDatasmithSceneImpl::RemoveLevelVariantSets

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1711 · function

```
void FDatasmithSceneImpl::RemoveLevelVariantSets(const TSharedPtr<IDatasmithLevelVariantSetsElement> & InLevelVariantSets)
```

Передаёт управление LevelVariantSets.Remove с аргументами InLevelVariantSets. Сам вызов записан как отдельная инструкция.

AST · строки 1711–1711

```
1711 Вызывает LevelVariantSets.Remove(InLevelVariantSets)
```

<a id="sym-1279027"></a>

## FDatasmithSceneImpl::RemoveLevelVariantSetsAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1712 · prototype

```
UE_API void FDatasmithSceneImpl::RemoveLevelVariantSetsAt(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278454)

<a id="sym-1279028"></a>

## FDatasmithSceneImpl::AttachActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1714 · prototype

```
UE_API void FDatasmithSceneImpl::AttachActor(const TSharedPtr<IDatasmithActorElement> & NewParent,const TSharedPtr<IDatasmithActorElement> & Child,EDatasmithActorAttachmentRule AttachmentRule)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278467)

<a id="sym-1279029"></a>

## FDatasmithSceneImpl::AttachActorToSceneRoot

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1715 · prototype

```
UE_API void FDatasmithSceneImpl::AttachActorToSceneRoot(const TSharedPtr<IDatasmithActorElement> & Child,EDatasmithActorAttachmentRule AttachmentRule)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278468)

<a id="sym-1279030"></a>

## FDatasmithSceneImpl::GetElementToMetaDataCache

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1749 · prototype

```
UE_API TMap<TSharedPtr<IDatasmithElement>,TSharedPtr<IDatasmithMetaDataElement>> & FDatasmithSceneImpl::GetElementToMetaDataCache() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278448)

<a id="sym-1279031"></a>

## FDatasmithSceneFactory::CreateElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 15 · function

```
TSharedPtr<IDatasmithElement> FDatasmithSceneFactory::CreateElement(EDatasmithElementType InType,const TCHAR * InName)
```

AST · строки 15–19

```
17 Объявляет — constexpr uint64 DefaultSubType = 0;
18 Возвращает CreateElement( InType, DefaultSubType, InName )
```

<a id="sym-1279032"></a>

## FDatasmithSceneFactory::CreateElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 21 · function

```
TSharedPtr<IDatasmithElement> FDatasmithSceneFactory::CreateElement(EDatasmithElementType InType,uint64 InSubType,const TCHAR * InName)
```

AST с фрагментами · строки 21–132

```
23 Выбор ветви — switch ( InType )
26   Ветка EDatasmithElementType::None
27   Ветка EDatasmithElementType::Light
28   Ветка EDatasmithElementType::BaseMaterial
29     Вызывает ensure( false )
30     Выходит из ближайшего цикла или switch — break;
31   Ветка EDatasmithElementType::Actor
32     Возвращает CreateActor( InName )
33   Ветка EDatasmithElementType::Animation
34     Выбор ветви — switch ( static_cast< EDatasmithElementAnimationSubType >( InSubType ) )
36       Ветка EDatasmithElementAnimationSubType::SubsequenceAnimation
37         Возвращает CreateSubsequenceAnimation( InName )
38       Ветка EDatasmithElementAnimationSubType::TransformAnimation
39         Возвращает CreateTransformAnimation( InName )
40       Ветка EDatasmithElementAnimationSubType::VisibilityAnimation
41         Возвращает CreateVisibilityAnimation( InName )
42       Ветка EDatasmithElementAnimationSubType::BaseAnimation
43         Вызывает ensure( false )
44         Выходит из ближайшего цикла или switch — break;
46   Ветка EDatasmithElementType::StaticMesh
47     Возвращает CreateMesh( InName )
48     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS case EDatasmithElementType::Cloth: // UE_DEPRECATED(5.5, "The experimental Cloth importer is no longer supported.") return CreateCloth( InName );
51   Ветка EDatasmithElementType::ClothActor
52     Возвращает CreateClothActor( InName )
53     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS case EDatasmithElementType::StaticMeshActor: return CreateMeshActor( InName );
56   Ветка EDatasmithElementType::PointLight
57     Возвращает CreatePointLight( InName )
58   Ветка EDatasmithElementType::SpotLight
59     Возвращает CreateSpotLight( InName )
60   Ветка EDatasmithElementType::DirectionalLight
61     Возвращает CreateDirectionalLight( InName )
62   Ветка EDatasmithElementType::AreaLight
63     Возвращает CreateAreaLight( InName )
64   Ветка EDatasmithElementType::LightmassPortal
65     Возвращает CreateLightmassPortal( InName )
66   Ветка EDatasmithElementType::EnvironmentLight
67     Возвращает CreateEnvironment( InName )
68   Ветка EDatasmithElementType::Camera
69     Возвращает CreateCameraActor( InName )
70   Ветка EDatasmithElementType::Shader
71     Возвращает CreateShader( InName )
72   Ветка EDatasmithElementType::Material
73     Возвращает CreateMaterial( InName )
74   Ветка EDatasmithElementType::MaterialInstance
75     Возвращает CreateMaterialInstance( InName )
76   Ветка EDatasmithElementType::UEPbrMaterial
77     Возвращает CreateUEPbrMaterial( InName )
78   Ветка EDatasmithElementType::MaterialExpression
79     Возвращает CreateMaterialExpression( static_cast< EDatasmithMaterialExpressionType >( InSubType ) )
80   Ветка EDatasmithElementType::MaterialExpressionInput
81     Возвращает CreateExpressionInput( InName )
82   Ветка EDatasmithElementType::MaterialExpressionOutput
83     Возвращает CreateExpressionOutput( InName )
84   Ветка EDatasmithElementType::KeyValueProperty
85     Возвращает CreateKeyValueProperty( InName )
86   Ветка EDatasmithElementType::Texture
87     Возвращает CreateTexture( InName )
88   Ветка EDatasmithElementType::MaterialId
89     Возвращает CreateMaterialId( InName )
90   Ветка EDatasmithElementType::PostProcess
91     Возвращает CreatePostProcess()
92   Ветка EDatasmithElementType::PostProcessVolume
93     Возвращает CreatePostProcessVolume( InName )
94   Ветка EDatasmithElementType::Scene
95     Возвращает CreateScene( InName )
96   Ветка EDatasmithElementType::MetaData
97     Возвращает CreateMetaData( InName )
98   Ветка EDatasmithElementType::CustomActor
99     Возвращает CreateCustomActor( InName )
100   Ветка EDatasmithElementType::HierarchicalInstanceStaticMesh
101     Возвращает CreateHierarchicalInstanceStaticMeshActor( InName )
102   Ветка EDatasmithElementType::Decal
103     Возвращает CreateDecalActor( InName )
104   Ветка EDatasmithElementType::DecalMaterial
105     Возвращает CreateDecalMaterial( InName )
106   Ветка EDatasmithElementType::LevelSequence
107     Возвращает FDatasmithSceneFactory::CreateLevelSequence( InName )
108   Ветка EDatasmithElementType::Landscape
109     Возвращает FDatasmithSceneFactory::CreateLandscape( InName )
110   Ветка EDatasmithElementType::Variant
111     Выбор ветви — switch( static_cast< EDatasmithElementVariantSubType > ( InSubType ) )
113       Ветка EDatasmithElementVariantSubType::ActorBinding
114         Возвращает CreateActorBinding()
115       Ветка EDatasmithElementVariantSubType::LevelVariantSets
116         Возвращает CreateLevelVariantSets( InName )
117       Ветка EDatasmithElementVariantSubType::ObjectPropertyCapture
118         Возвращает CreateObjectPropertyCapture()
119       Ветка EDatasmithElementVariantSubType::PropertyCapture
120         Возвращает CreatePropertyCapture()
121       Ветка EDatasmithElementVariantSubType::Variant
122         Возвращает CreateVariant( InName )
123       Ветка EDatasmithElementVariantSubType::VariantSet
124         Возвращает CreateVariantSet( InName )
125       Ветка EDatasmithElementVariantSubType::None
126         Вызывает ensure( false )
127         Выходит из ближайшего цикла или switch — break;
131 Возвращает TSharedPtr< IDatasmithElement >()
```

<a id="sym-1279033"></a>

## FDatasmithSceneFactory::CreateActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 134 · function

```
TSharedRef<IDatasmithActorElement> FDatasmithSceneFactory::CreateActor(const TCHAR * InName)
```

AST · строки 134–137

```
136 Возвращает MakeShared< FDatasmithActorElementImpl< IDatasmithActorElement > >( InName, EDatasmithElementType::None )
```

<a id="sym-1279034"></a>

## FDatasmithSceneFactory::CreateCameraActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 139 · function

```
TSharedRef<IDatasmithCameraActorElement> FDatasmithSceneFactory::CreateCameraActor(const TCHAR * InName)
```

AST · строки 139–142

```
141 Возвращает MakeShared< FDatasmithCameraActorElementImpl >( InName )
```

<a id="sym-1279035"></a>

## FDatasmithSceneFactory::CreateCompositeTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 144 · function

```
TSharedRef<IDatasmithCompositeTexture> FDatasmithSceneFactory::CreateCompositeTexture()
```

AST · строки 144–147

```
146 Возвращает MakeShared< FDatasmithCompositeTextureImpl >()
```

<a id="sym-1279036"></a>

## FDatasmithSceneFactory::CreateCustomActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 149 · function

```
TSharedRef<IDatasmithCustomActorElement> FDatasmithSceneFactory::CreateCustomActor(const TCHAR * InName)
```

AST · строки 149–152

```
151 Возвращает MakeShared< FDatasmithCustomActorElementImpl<IDatasmithCustomActorElement> >( InName )
```

<a id="sym-1279037"></a>

## FDatasmithSceneFactory::CreateLandscape

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 154 · function

```
TSharedRef<IDatasmithLandscapeElement> FDatasmithSceneFactory::CreateLandscape(const TCHAR * InName)
```

AST · строки 154–157

```
156 Возвращает MakeShared< FDatasmithLandscapeElementImpl >( InName )
```

<a id="sym-1279038"></a>

## FDatasmithSceneFactory::CreatePostProcessVolume

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 159 · function

```
TSharedRef<IDatasmithPostProcessVolumeElement> FDatasmithSceneFactory::CreatePostProcessVolume(const TCHAR * InName)
```

AST · строки 159–162

```
161 Возвращает MakeShared< FDatasmithPostProcessVolumeElementImpl >( InName )
```

<a id="sym-1279039"></a>

## FDatasmithSceneFactory::CreateEnvironment

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 164 · function

```
TSharedRef<IDatasmithEnvironmentElement> FDatasmithSceneFactory::CreateEnvironment(const TCHAR * InName)
```

AST · строки 164–167

```
166 Возвращает MakeShared< FDatasmithEnvironmentElementImpl >( InName )
```

<a id="sym-1279040"></a>

## FDatasmithSceneFactory::CreatePointLight

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 169 · function

```
TSharedRef<IDatasmithPointLightElement> FDatasmithSceneFactory::CreatePointLight(const TCHAR * InName)
```

AST · строки 169–172

```
171 Возвращает MakeShared< FDatasmithPointLightElementImpl<> >( InName )
```

<a id="sym-1279041"></a>

## FDatasmithSceneFactory::CreateSpotLight

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 174 · function

```
TSharedRef<IDatasmithSpotLightElement> FDatasmithSceneFactory::CreateSpotLight(const TCHAR * InName)
```

AST · строки 174–177

```
176 Возвращает MakeShared< FDatasmithSpotLightElementImpl<> >( InName )
```

<a id="sym-1279042"></a>

## FDatasmithSceneFactory::CreateDirectionalLight

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 179 · function

```
TSharedRef<IDatasmithDirectionalLightElement> FDatasmithSceneFactory::CreateDirectionalLight(const TCHAR * InName)
```

AST · строки 179–182

```
181 Возвращает MakeShared< FDatasmithDirectionalLightElementImpl >( InName )
```

<a id="sym-1279043"></a>

## FDatasmithSceneFactory::CreateAreaLight

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 184 · function

```
TSharedRef<IDatasmithAreaLightElement> FDatasmithSceneFactory::CreateAreaLight(const TCHAR * InName)
```

AST · строки 184–187

```
186 Возвращает MakeShared< FDatasmithAreaLightElementImpl >( InName )
```

<a id="sym-1279044"></a>

## FDatasmithSceneFactory::CreateLightmassPortal

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 189 · function

```
TSharedRef<IDatasmithLightmassPortalElement> FDatasmithSceneFactory::CreateLightmassPortal(const TCHAR * InName)
```

AST · строки 189–192

```
191 Возвращает MakeShared< FDatasmithLightmassPortalElementImpl >( InName )
```

<a id="sym-1279045"></a>

## FDatasmithSceneFactory::CreateKeyValueProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 194 · function

```
TSharedRef<IDatasmithKeyValueProperty> FDatasmithSceneFactory::CreateKeyValueProperty(const TCHAR * InName)
```

AST · строки 194–197

```
196 Возвращает MakeShared< FDatasmithKeyValuePropertyImpl >( InName )
```

<a id="sym-1279046"></a>

## FDatasmithSceneFactory::CreateMesh

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 199 · function

```
TSharedRef<IDatasmithMeshElement> FDatasmithSceneFactory::CreateMesh(const TCHAR * InName)
```

AST · строки 199–202

```
201 Возвращает MakeShared< FDatasmithMeshElementImpl >( InName )
```

<a id="sym-1279047"></a>

## FDatasmithSceneFactory::CreateMeshActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 204 · function

```
TSharedRef<IDatasmithMeshActorElement> FDatasmithSceneFactory::CreateMeshActor(const TCHAR * InName)
```

AST · строки 204–207

```
206 Возвращает MakeShared< FDatasmithMeshActorElementImpl<> >( InName )
```

<a id="sym-1279048"></a>

## FDatasmithSceneFactory::CreateCloth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 210 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedRef<IDatasmithClothElement> FDatasmithSceneFactory::CreateCloth(const TCHAR * InName)
```

AST · строки 210–213

```
212 Возвращает MakeShared< FDatasmithClothElementImpl >( InName )
```

<a id="sym-1279049"></a>

## FDatasmithSceneFactory::CreateClothActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 215 · function

```
TSharedRef<IDatasmithClothActorElement> FDatasmithSceneFactory::CreateClothActor(const TCHAR * InName)
```

AST · строки 215–218

```
217 Возвращает MakeShared< FDatasmithClothActorElementImpl >( InName )
```

<a id="sym-1279050"></a>

## FDatasmithSceneFactory::CreateHierarchicalInstanceStaticMeshActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 221 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedRef<IDatasmithHierarchicalInstancedStaticMeshActorElement> FDatasmithSceneFactory::CreateHierarchicalInstanceStaticMeshActor(const TCHAR * InName)
```

AST · строки 221–224

```
223 Возвращает MakeShared< FDatasmithHierarchicalInstancedStaticMeshActorElementImpl >( InName )
```

<a id="sym-1279051"></a>

## FDatasmithSceneFactory::CreateMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 226 · function

```
TSharedRef<IDatasmithMaterialElement> FDatasmithSceneFactory::CreateMaterial(const TCHAR * InName)
```

AST · строки 226–229

```
228 Возвращает MakeShared< FDatasmithMaterialElementImpl >( InName )
```

<a id="sym-1279052"></a>

## FDatasmithSceneFactory::CreateMaterialInstance

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 231 · function

```
TSharedRef<IDatasmithMaterialInstanceElement> FDatasmithSceneFactory::CreateMaterialInstance(const TCHAR * InName)
```

AST · строки 231–234

```
233 Возвращает MakeShared< FDatasmithMaterialIntanceElementImpl >( InName )
```

<a id="sym-1279053"></a>

## FDatasmithSceneFactory::CreateUEPbrMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 236 · function

```
TSharedRef<IDatasmithUEPbrMaterialElement> FDatasmithSceneFactory::CreateUEPbrMaterial(const TCHAR * InName)
```

AST · строки 236–239

```
238 Возвращает MakeShared< FDatasmithUEPbrMaterialElementImpl >( InName )
```

<a id="sym-1279054"></a>

## FDatasmithSceneFactory::CreateMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 241 · function

```
TSharedPtr<IDatasmithMaterialExpression> FDatasmithSceneFactory::CreateMaterialExpression(EDatasmithMaterialExpressionType MaterialExpression)
```

AST · строки 241–280

```
243 Объявляет — TSharedPtr<IDatasmithMaterialExpression> Expression;
245 Выбор ветви — switch ( MaterialExpression )
247   Ветка EDatasmithMaterialExpressionType::ConstantBool
248     Записывает в Expression значение MakeShared<FDatasmithMaterialExpressionBoolImpl>()
249     Выходит из ближайшего цикла или switch — break;
250   Ветка EDatasmithMaterialExpressionType::ConstantColor
251     Записывает в Expression значение MakeShared<FDatasmithMaterialExpressionColorImpl>()
252     Выходит из ближайшего цикла или switch — break;
253   Ветка EDatasmithMaterialExpressionType::ConstantScalar
254     Записывает в Expression значение MakeShared<FDatasmithMaterialExpressionScalarImpl>()
255     Выходит из ближайшего цикла или switch — break;
256   Ветка EDatasmithMaterialExpressionType::FlattenNormal
257     Записывает в Expression значение MakeShared<FDatasmithMaterialExpressionFlattenNormalImpl>()
258     Выходит из ближайшего цикла или switch — break;
259   Ветка EDatasmithMaterialExpressionType::FunctionCall
260     Записывает в Expression значение MakeShared<FDatasmithMaterialExpressionFunctionCallImpl>()
261     Выходит из ближайшего цикла или switch — break;
262   Ветка EDatasmithMaterialExpressionType::Generic
263     Записывает в Expression значение MakeShared<FDatasmithMaterialExpressionGenericImpl>()
264     Выходит из ближайшего цикла или switch — break;
265   Ветка EDatasmithMaterialExpressionType::Texture
266     Записывает в Expression значение MakeShared<FDatasmithMaterialExpressionTextureImpl>()
267     Выходит из ближайшего цикла или switch — break;
268   Ветка EDatasmithMaterialExpressionType::TextureCoordinate
269     Записывает в Expression значение MakeShared<FDatasmithMaterialExpressionTextureCoordinateImpl>()
270     Выходит из ближайшего цикла или switch — break;
271   Ветка EDatasmithMaterialExpressionType::Custom
272     Записывает в Expression значение MakeShared<FDatasmithMaterialExpressionCustomImpl>()
273     Выходит из ближайшего цикла или switch — break;
274   Ветка EDatasmithMaterialExpressionType::None
275     Вызывает check( false )
276     Выходит из ближайшего цикла или switch — break;
279 Возвращает Expression
```

<a id="sym-1279055"></a>

## FDatasmithSceneFactory::CreateExpressionInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 282 · function

```
TSharedRef<IDatasmithExpressionInput> FDatasmithSceneFactory::CreateExpressionInput(const TCHAR * InName)
```

AST · строки 282–285

```
284 Возвращает MakeShared< FDatasmithExpressionInputImpl >( InName )
```

<a id="sym-1279056"></a>

## FDatasmithSceneFactory::CreateExpressionOutput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 287 · function

```
TSharedRef<IDatasmithExpressionOutput> FDatasmithSceneFactory::CreateExpressionOutput(const TCHAR * InName)
```

AST · строки 287–290

```
289 Возвращает MakeShared< FDatasmithExpressionOutputImpl >( InName )
```

<a id="sym-1279057"></a>

## FDatasmithSceneFactory::CreateMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 292 · function

```
TSharedRef<IDatasmithMetaDataElement> FDatasmithSceneFactory::CreateMetaData(const TCHAR * InName)
```

AST · строки 292–295

```
294 Возвращает MakeShared< FDatasmithMetaDataElementImpl >( InName )
```

<a id="sym-1279058"></a>

## FDatasmithSceneFactory::CreateMaterialId

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 297 · function

```
TSharedRef<IDatasmithMaterialIDElement> FDatasmithSceneFactory::CreateMaterialId(const TCHAR * InName)
```

AST · строки 297–300

```
299 Возвращает MakeShared< FDatasmithMaterialIDElementImpl >( InName )
```

<a id="sym-1279059"></a>

## FDatasmithSceneFactory::CreatePostProcess

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 302 · function

```
TSharedRef<IDatasmithPostProcessElement> FDatasmithSceneFactory::CreatePostProcess()
```

AST · строки 302–305

```
304 Возвращает MakeShared< FDatasmithPostProcessElementImpl >()
```

<a id="sym-1279060"></a>

## FDatasmithSceneFactory::CreateShader

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 307 · function

```
TSharedRef<IDatasmithShaderElement> FDatasmithSceneFactory::CreateShader(const TCHAR * InName)
```

AST · строки 307–310

```
309 Возвращает MakeShared< FDatasmithShaderElementImpl >( InName )
```

<a id="sym-1279061"></a>

## FDatasmithSceneFactory::CreateTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 312 · function

```
TSharedRef<IDatasmithTextureElement> FDatasmithSceneFactory::CreateTexture(const TCHAR * InName)
```

AST · строки 312–315

```
314 Возвращает MakeShared< FDatasmithTextureElementImpl >( InName )
```

<a id="sym-1279062"></a>

## FDatasmithSceneFactory::CreateLevelSequence

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 317 · function

```
TSharedRef<IDatasmithLevelSequenceElement> FDatasmithSceneFactory::CreateLevelSequence(const TCHAR * InName)
```

AST · строки 317–320

```
319 Возвращает MakeShared< FDatasmithLevelSequenceElementImpl >( InName )
```

<a id="sym-1279063"></a>

## FDatasmithSceneFactory::CreateTransformAnimation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 322 · function

```
TSharedRef<IDatasmithTransformAnimationElement> FDatasmithSceneFactory::CreateTransformAnimation(const TCHAR * InName)
```

AST · строки 322–325

```
324 Возвращает MakeShared< FDatasmithTransformAnimationElementImpl >( InName )
```

<a id="sym-1279064"></a>

## FDatasmithSceneFactory::CreateVisibilityAnimation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 327 · function

```
TSharedRef<IDatasmithVisibilityAnimationElement> FDatasmithSceneFactory::CreateVisibilityAnimation(const TCHAR * InName)
```

AST · строки 327–330

```
329 Возвращает MakeShared< FDatasmithVisibilityAnimationElementImpl >( InName )
```

<a id="sym-1279065"></a>

## FDatasmithSceneFactory::CreateSubsequenceAnimation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 332 · function

```
TSharedRef<IDatasmithSubsequenceAnimationElement> FDatasmithSceneFactory::CreateSubsequenceAnimation(const TCHAR * InName)
```

AST · строки 332–335

```
334 Возвращает MakeShared< FDatasmithSubsequenceAnimationElementImpl >( InName )
```

<a id="sym-1279066"></a>

## FDatasmithSceneFactory::CreateLevelVariantSets

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 337 · function

```
TSharedRef<IDatasmithLevelVariantSetsElement> FDatasmithSceneFactory::CreateLevelVariantSets(const TCHAR * InName)
```

AST · строки 337–340

```
339 Возвращает MakeShared< FDatasmithLevelVariantSetsElementImpl >( InName )
```

<a id="sym-1279067"></a>

## FDatasmithSceneFactory::CreateVariantSet

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 342 · function

```
TSharedRef<IDatasmithVariantSetElement> FDatasmithSceneFactory::CreateVariantSet(const TCHAR * InName)
```

AST · строки 342–345

```
344 Возвращает MakeShared< FDatasmithVariantSetElementImpl >( InName )
```

<a id="sym-1279068"></a>

## FDatasmithSceneFactory::CreateVariant

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 347 · function

```
TSharedRef<IDatasmithVariantElement> FDatasmithSceneFactory::CreateVariant(const TCHAR * InName)
```

AST · строки 347–350

```
349 Возвращает MakeShared< FDatasmithVariantElementImpl >( InName )
```

<a id="sym-1279069"></a>

## FDatasmithSceneFactory::CreateActorBinding

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 352 · function

```
TSharedRef<IDatasmithActorBindingElement> FDatasmithSceneFactory::CreateActorBinding()
```

AST · строки 352–355

```
354 Возвращает MakeShared< FDatasmithActorBindingElementImpl >()
```

<a id="sym-1279070"></a>

## FDatasmithSceneFactory::CreatePropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 357 · function

```
TSharedRef<IDatasmithPropertyCaptureElement> FDatasmithSceneFactory::CreatePropertyCapture()
```

AST · строки 357–360

```
359 Возвращает MakeShared< FDatasmithPropertyCaptureElementImpl >()
```

<a id="sym-1279071"></a>

## FDatasmithSceneFactory::CreateObjectPropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 362 · function

```
TSharedRef<IDatasmithObjectPropertyCaptureElement> FDatasmithSceneFactory::CreateObjectPropertyCapture()
```

AST · строки 362–365

```
364 Возвращает MakeShared< FDatasmithObjectPropertyCaptureElementImpl >()
```

<a id="sym-1279072"></a>

## FDatasmithSceneFactory::CreateDecalActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 367 · function

```
TSharedRef<IDatasmithDecalActorElement> FDatasmithSceneFactory::CreateDecalActor(const TCHAR * InName)
```

AST · строки 367–370

```
369 Возвращает MakeShared< FDatasmithDecalActorElementImpl >( InName )
```

<a id="sym-1279073"></a>

## FDatasmithSceneFactory::CreateDecalMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 372 · function

```
TSharedRef<IDatasmithDecalMaterialElement> FDatasmithSceneFactory::CreateDecalMaterial(const TCHAR * InName)
```

AST · строки 372–375

```
374 Возвращает MakeShared< FDatasmithDecalMaterialElementImpl >( InName )
```

<a id="sym-1279074"></a>

## FDatasmithSceneFactory::CreateScene

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 377 · function

```
TSharedRef<IDatasmithScene> FDatasmithSceneFactory::CreateScene(const TCHAR * InName)
```

AST · строки 377–380

```
379 Возвращает MakeShared< FDatasmithSceneImpl >( InName )
```

<a id="sym-1279075"></a>

## FDatasmithSceneFactory::DuplicateScene

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneFactory.cpp, строка 382 · function

```
TSharedRef<IDatasmithScene> FDatasmithSceneFactory::DuplicateScene(const TSharedRef<IDatasmithScene> & InScene)
```

AST · строки 382–385

```
384 Возвращает MakeShared< FDatasmithSceneImpl >( StaticCastSharedRef< FDatasmithSceneImpl >( InScene ).Get() )
```

<a id="sym-1279076"></a>

## FDatasmithSceneGraphSharedState::FDatasmithSceneGraphSharedState

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 15 · prototype

```
FDatasmithSceneGraphSharedState::FDatasmithSceneGraphSharedState()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279077"></a>

## FDatasmithSceneGraphSharedState::FDatasmithSceneGraphSharedState

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 17 · function

```
FDatasmithSceneGraphSharedState::FDatasmithSceneGraphSharedState(const DirectLink::FSceneIdentifier & InSceneId)
```

Выполняет присваивание SceneId из InSceneId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в SceneId значение InSceneId
```

<a id="sym-1279078"></a>

## TDatasmithReferenceProxy::TDatasmithReferenceProxy

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 29 · function

```
TDatasmithReferenceProxy::TDatasmithReferenceProxy(const TSharedPtr<T> & Reference=nullptr)
```

AST · строки 29–31

```
30 Инициализирует — : Inner(Reference)
31 Пустое тело функции.
```

<a id="sym-1279079"></a>

## TDatasmithReferenceProxy::Num

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 33 · function

```
int32 TDatasmithReferenceProxy::Num() const
```

AST · строки 33–33

```
33 Возвращает 1
```

<a id="sym-1279080"></a>

## TDatasmithReferenceProxy::GetNode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 35 · function

```
DirectLink::ISceneGraphNode * TDatasmithReferenceProxy::GetNode(int32 Index) const
```

Возвращает результат Inner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает Inner.Get()
```

<a id="sym-1279081"></a>

## TDatasmithReferenceProxy::SetNodes

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 40 · function

```
void TDatasmithReferenceProxy::SetNodes(DirectLink::IReferenceResolutionProvider & ResolutionProvider,const TArray<DirectLink::FSceneGraphId> & NodeIds)
```

AST · строки 40–55

```
42 Записывает в Inner значение nullptr
43 Если (NodeIds.Num() >= 1)
45   Если (NodeIds.Num() > 1)
47     Вызывает UE_LOGF(LogDirectLink, Error, "Bad argument type: several references provided in a simple ref")
48     Завершает вызов без значения
51   Объявляет — TSharedPtr<DirectLink::ISceneGraphNode> Node = ResolutionProvider.AsSharedPtr(NodeIds[0]);
52   Вызывает check(Node.IsValid())
53   Записывает в Inner значение StaticCastSharedPtr<T>(Node)
```

<a id="sym-1279082"></a>

## TDatasmithReferenceProxy::View

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 57 · function

```
const TSharedPtr<T> & TDatasmithReferenceProxy::View() const
```

Границы Ctags · строки 57–57

```
57 Возвращает Inner
```

<a id="sym-1279083"></a>

## TDatasmithReferenceProxy::Edit

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 58 · function

```
TSharedPtr<T> & TDatasmithReferenceProxy::Edit()
```

Границы Ctags · строки 58–58

```
58 Возвращает Inner
```

<a id="sym-1279084"></a>

## TDatasmithReferenceArrayProxy::Num

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 71 · function

```
int32 TDatasmithReferenceArrayProxy::Num() const
```

Возвращает результат Inner.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает Inner.Num()
```

<a id="sym-1279085"></a>

## TDatasmithReferenceArrayProxy::GetNode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 76 · function

```
DirectLink::ISceneGraphNode * TDatasmithReferenceArrayProxy::GetNode(int32 Index) const
```

AST · строки 76–79

```
78 Возвращает Inner[Index].Get()
```

<a id="sym-1279086"></a>

## TDatasmithReferenceArrayProxy::SetNodes

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 81 · function

```
void TDatasmithReferenceArrayProxy::SetNodes(DirectLink::IReferenceResolutionProvider & ResolutionProvider,const TArray<DirectLink::FSceneGraphId> & NodeIds)
```

AST · строки 81–91

```
83 Вызывает Inner.Reset(NodeIds.Num())
84 Вызывает Algo::Transform(NodeIds, Inner, [&](DirectLink::FSceneGraphId NodeId) { // #ue_directlink_quality validate type through property "type" ? TSharedPtr<DirectLink::ISceneGraphNode> Node = ResolutionProvider.AsSharedPtr(NodeId); check(Node.IsValid()); return StaticCastSharedPtr<T>(Node); })
```

<a id="sym-1279087"></a>

## TDatasmithReferenceArrayProxy::SetNodes::__anonaaa97db40102

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 85 · function

```
TDatasmithReferenceArrayProxy::SetNodes::__anonaaa97db40102(DirectLink::FSceneGraphId NodeId)
```

Лямбда AST · строки 85–90

```
84 Захват лямбды — [&]
87 Объявляет — TSharedPtr<DirectLink::ISceneGraphNode> Node = ResolutionProvider.AsSharedPtr(NodeId);
88 Вызывает check(Node.IsValid())
89 Возвращает StaticCastSharedPtr<T>(Node)
```

<a id="sym-1279088"></a>

## TDatasmithReferenceArrayProxy::operator []

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 95 · function

```
const TSharedPtr<T> & TDatasmithReferenceArrayProxy::operator [](int32 Index) const
```

Возвращает результат индексирования Inner значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Inner.

Границы Ctags · строки 95–95

```
95 Возвращает Inner[Index]
```

<a id="sym-1279089"></a>

## TDatasmithReferenceArrayProxy::operator []

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 96 · function

```
TSharedPtr<T> & TDatasmithReferenceArrayProxy::operator [](int32 Index)
```

Возвращает результат индексирования Inner значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Inner.

Границы Ctags · строки 96–96

```
96 Возвращает Inner[Index]
```

<a id="sym-1279090"></a>

## TDatasmithReferenceArrayProxy::IsValidIndex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 97 · function

```
bool TDatasmithReferenceArrayProxy::IsValidIndex(SizeType Index) const
```

Возвращает результат Inner.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает Inner.IsValidIndex(Index)
```

<a id="sym-1279091"></a>

## TDatasmithReferenceArrayProxy::Add

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 98 · function

```
SizeType TDatasmithReferenceArrayProxy::Add(const TSharedPtr<T> & Element)
```

Возвращает результат Inner.Add с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает Inner.Add(Element)
```

<a id="sym-1279092"></a>

## TDatasmithReferenceArrayProxy::Add

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 99 · function

```
SizeType TDatasmithReferenceArrayProxy::Add(TSharedPtr<T> && Element)
```

AST · строки 99–99

```
99 Возвращает Inner.Add(MoveTemp(Element))
```

<a id="sym-1279093"></a>

## TDatasmithReferenceArrayProxy::Remove

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 100 · function

```
SizeType TDatasmithReferenceArrayProxy::Remove(const TSharedPtr<T> & Item)
```

Возвращает результат Inner.Remove с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает Inner.Remove(Item)
```

<a id="sym-1279094"></a>

## TDatasmithReferenceArrayProxy::RemoveAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 101 · function

```
void TDatasmithReferenceArrayProxy::RemoveAt(int32 Index)
```

Передаёт управление Inner.RemoveAt с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает Inner.RemoveAt(Index)
```

<a id="sym-1279095"></a>

## TDatasmithReferenceArrayProxy::Empty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 102 · function

```
void TDatasmithReferenceArrayProxy::Empty()
```

Возвращает результат Inner.Empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает Inner.Empty()
```

<a id="sym-1279096"></a>

## TDatasmithReferenceArrayProxy::View

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 104 · function

```
const TArray<TSharedPtr<T>> & TDatasmithReferenceArrayProxy::View() const
```

Границы Ctags · строки 104–104

```
104 Возвращает Inner
```

<a id="sym-1279097"></a>

## TDatasmithReferenceArrayProxy::Edit

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneGraphSharedState.h, строка 105 · function

```
TArray<TSharedPtr<T>> & TDatasmithReferenceArrayProxy::Edit()
```

Границы Ctags · строки 105–105

```
105 Возвращает Inner
```

<a id="sym-1279098"></a>

## FDatasmithSceneXmlReader::FDatasmithSceneXmlReader

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 20 · prototype

```
FDatasmithSceneXmlReader::FDatasmithSceneXmlReader()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279099"></a>

## FDatasmithSceneXmlReader::~FDatasmithSceneXmlReader

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 21 · prototype

```
FDatasmithSceneXmlReader::~FDatasmithSceneXmlReader()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279100"></a>

## FDatasmithSceneXmlReader::ValueFromString

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 38 · function

```
float FDatasmithSceneXmlReader::ValueFromString(const FString & InString) const
```

Возвращает результат FCString::Atof с аргументами  *InString . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–41

```
40 Возвращает FCString::Atof( *InString )
```

<a id="sym-1279101"></a>

## FDatasmithSceneXmlReader::ValueFromString

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 44 · function

```
double FDatasmithSceneXmlReader::ValueFromString(const FString & InString) const
```

Возвращает результат FCString::Atod с аргументами  *InString . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 44–47

```
46 Возвращает FCString::Atod( *InString )
```

<a id="sym-1279102"></a>

## FDatasmithSceneXmlReader::ValueFromString

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 50 · function

```
FVector FDatasmithSceneXmlReader::ValueFromString(const FString & InString) const
```

Границы Ctags · строки 50–56

```
52 Объявляет — FVector Value;
53 Вызывает Value.InitFromString( InString )
55 Возвращает Value
```

<a id="sym-1279103"></a>

## FDatasmithSceneXmlReader::ValueFromString

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 59 · function

```
FColor FDatasmithSceneXmlReader::ValueFromString(const FString & InString) const
```

Границы Ctags · строки 59–65

```
61 Объявляет — FColor Value;
62 Вызывает Value.InitFromString( InString )
64 Возвращает Value
```

<a id="sym-1279104"></a>

## FDatasmithSceneXmlReader::ValueFromString

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 68 · function

```
FLinearColor FDatasmithSceneXmlReader::ValueFromString(const FString & InString) const
```

Границы Ctags · строки 68–74

```
70 Объявляет — FLinearColor Value;
71 Вызывает Value.InitFromString( InString )
73 Возвращает Value
```

<a id="sym-1279105"></a>

## FDatasmithSceneXmlReader::ValueFromString

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 77 · function

```
int32 FDatasmithSceneXmlReader::ValueFromString(const FString & InString) const
```

Возвращает результат FCString::Atoi с аргументами  *InString . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–80

```
79 Возвращает FCString::Atoi( *InString )
```

<a id="sym-1279106"></a>

## FDatasmithSceneXmlReader::ValueFromString

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 83 · function

```
bool FDatasmithSceneXmlReader::ValueFromString(const FString & InString) const
```

Возвращает результат InString.ToBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–86

```
85 Возвращает InString.ToBool()
```

<a id="sym-1279107"></a>

## FDatasmithSceneXmlReader::PatchUpVersion

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 89 · function

```
void FDatasmithSceneXmlReader::PatchUpVersion(TSharedRef<IDatasmithScene> & OutScene) const
```

AST · строки 89–118

```
94 Если (ValueFromString<float>(OutScene->GetExporterVersion()) < 0.19f)
96   Объявляет — TArray<TSharedPtr< IDatasmithMeshActorElement>> MeshActors = FDatasmithSceneUtils::GetAllMeshActorsFromScene(OutScene);
97   Объявляет — TMap<FString, TSharedPtr< IDatasmithMeshActorElement>> ActorUsingMeshMap;
98   Перебор — for (const TSharedPtr< IDatasmithMeshActorElement >& MeshActor : MeshActors)
100     Если (MeshActor.IsValid() && !ActorUsingMeshMap.Contains(MeshActor->GetStaticMeshPathName()))
102       Вызывает ActorUsingMeshMap.Add(MeshActor->GetStaticMeshPathName(), MeshActor)
106   Цикл — for (int32 MeshIndex = 0; MeshIndex < OutScene->GetMeshesCount(); ++MeshIndex)
108     Если (OutScene->GetMesh(MeshIndex)->GetMaterialSlotCount() == 0 && ActorUsingMeshMap.Contains(OutScene->GetMesh(MeshIndex)->GetName()))
110       Объявляет — TSharedPtr< IDatasmithMeshActorElement> MeshActor = ActorUsingMeshMap[OutScene->GetMesh(MeshIndex)->GetName()];
111       Цикл — for (int i = 0; i < MeshActor->GetMaterialOverridesCount(); ++i)
113         Вызывает OutScene->GetMesh(MeshIndex)->SetMaterial(MeshActor->GetMaterialOverride(i)->GetName(), MeshActor->GetMaterialOverride(i)->GetId() == -1 ? 0 : MeshActor->GetMaterialOverride(i)->GetId())
```

<a id="sym-1279108"></a>

## FDatasmithSceneXmlReader::UnsanitizeXMLText

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 120 · function

```
FString FDatasmithSceneXmlReader::UnsanitizeXMLText(const FString & InString) const
```

AST · строки 120–129

```
122 Объявляет — FString OutString = InString;
123 Вызывает OutString.ReplaceInline( TEXT("&apos;"), TEXT("'") )
124 Вызывает OutString.ReplaceInline( TEXT("&quot;"), TEXT("\"") )
125 Вызывает OutString.ReplaceInline( TEXT("&gt;"), TEXT(">") )
126 Вызывает OutString.ReplaceInline( TEXT("&lt;"), TEXT("<") )
127 Вызывает OutString.ReplaceInline( TEXT("&amp;"), TEXT("&") )
128 Возвращает OutString
```

<a id="sym-1279109"></a>

## FDatasmithSceneXmlReader::VectorFromNode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 131 · function

```
FVector FDatasmithSceneXmlReader::VectorFromNode(FXmlNode * InNode,const TCHAR * XName,const TCHAR * YName,const TCHAR * ZName) const
```

AST · строки 131–138

```
133 Возвращает { ValueFromString<double>(InNode->GetAttribute(XName)), ValueFromString<double>(InNode->GetAttribute(YName)), ValueFromString<double>(InNode->GetAttribute(ZName)) }
```

<a id="sym-1279110"></a>

## FDatasmithSceneXmlReader::QuatFromHexString

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 140 · function

```
FQuat FDatasmithSceneXmlReader::QuatFromHexString(const FString & HexString) const
```

AST · строки 140–156

```
142 Если (HexString.Len() / 2 >= 4 * sizeof(double))
144   Объявляет — double Double[4];
145   Вызывает FString::ToHexBlob( HexString, (uint8*)Double, sizeof(Double) )
146   Возвращает FQuat( Double[0], Double[1], Double[2], Double[3] )
148 Иначе
148   Если (HexString.Len() / 2 >= 4 * sizeof(float))
150     Объявляет — float Floats[4];
151     Вызывает FString::ToHexBlob( HexString, (uint8*)Floats, sizeof(Floats) )
152     Возвращает FQuat( Floats[0], Floats[1], Floats[2], Floats[3] )
155 Возвращает FQuat::Identity
```

<a id="sym-1279111"></a>

## FDatasmithSceneXmlReader::QuatFromNode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 158 · function

```
FQuat FDatasmithSceneXmlReader::QuatFromNode(FXmlNode * InNode) const
```

AST · строки 158–177

```
160 Объявляет — FString RotationBlob = InNode->GetAttribute(TEXT("qhex64"));
161 Если (RotationBlob.IsEmpty())
163   Записывает в RotationBlob значение InNode->GetAttribute(TEXT("qhex"))
166 Если (!RotationBlob.IsEmpty())
168   Возвращает QuatFromHexString(RotationBlob)
171 Возвращает FQuat( ValueFromString<double>(InNode->GetAttribute(TEXT("qx"))), ValueFromString<double>(InNode->GetAttribute(TEXT("qy"))), ValueFromString<double>(InNode->GetAttribute(TEXT("qz"))), ValueFromString<double>(InNode->GetAttribute(TEXT("qw"))) )
```

<a id="sym-1279112"></a>

## FDatasmithSceneXmlReader::ParseTransform

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 179 · function

```
FTransform FDatasmithSceneXmlReader::ParseTransform(FXmlNode * InNode) const
```

AST · строки 179–186

```
181 Возвращает { QuatFromNode(InNode), VectorFromNode(InNode, TEXT("tx"), TEXT("ty"), TEXT("tz")), VectorFromNode(InNode, TEXT("sx"), TEXT("sy"), TEXT("sz")) }
```

<a id="sym-1279113"></a>

## FDatasmithSceneXmlReader::ParseTransform

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 188 · function

```
void FDatasmithSceneXmlReader::ParseTransform(FXmlNode * InNode,TSharedPtr<IDatasmithActorElement> & OutElement) const
```

AST · строки 188–194

```
190 Объявляет — FTransform Tmp = ParseTransform(InNode);
191 Вызывает OutElement->SetTranslation(Tmp.GetTranslation())
192 Вызывает OutElement->SetRotation(Tmp.GetRotation())
193 Вызывает OutElement->SetScale(Tmp.GetScale3D())
```

<a id="sym-1279114"></a>

## FDatasmithSceneXmlReader::ParseElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 196 · function

```
void FDatasmithSceneXmlReader::ParseElement(FXmlNode * InNode,TSharedRef<IDatasmithElement> OutElement) const
```

AST · строки 196–199

```
198 Вызывает OutElement->SetLabel( *InNode->GetAttribute( TEXT("label") ) )
```

<a id="sym-1279115"></a>

## FDatasmithSceneXmlReader::ParseLevelSequence

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 201 · function

```
void FDatasmithSceneXmlReader::ParseLevelSequence(FXmlNode * InNode,const TSharedRef<IDatasmithLevelSequenceElement> & OutElement) const
```

AST · строки 201–217

```
203 Объявляет — const TArray<FXmlNode*>& ChildrenNodes = InNode->GetChildrenNodes();
204 Цикл — for (int j = 0; j < ChildrenNodes.Num(); ++j)
206   Если (ChildrenNodes[j]->GetTag() == TEXT("file"))
208     Вызывает OutElement->SetFile( *ChildrenNodes[j]->GetAttribute(TEXT("path")) )
210   Иначе
210     Если (ChildrenNodes[j]->GetTag() == DATASMITH_HASH)
212       Объявляет — FMD5Hash Hash;
213       Вызывает LexFromString(Hash, *ChildrenNodes[j]->GetAttribute(TEXT("value")))
214       Вызывает OutElement->SetFileHash(Hash)
```

<a id="sym-1279116"></a>

## FDatasmithSceneXmlReader::ParseLevelVariantSets

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 219 · function

```
void FDatasmithSceneXmlReader::ParseLevelVariantSets(FXmlNode * InNode,const TSharedRef<IDatasmithLevelVariantSetsElement> & OutElement,const TMap<FString,TSharedPtr<IDatasmithActorElement>> & Actors,const TMap<FString,TSharedPtr<IDatasmithElement>> & Objects) const
```

AST · строки 219–237

```
221 Перебор — for ( FXmlNode* ChildNode : InNode->GetChildrenNodes() )
223   Если ( !ChildNode )
225     Переходит к следующей итерации — continue;
228   Если ( ChildNode->GetTag() == DATASMITH_VARIANTSETNAME )
230     Объявляет — FString ElementName = ChildNode->GetAttribute( TEXT( "name" ) );
231     Объявляет — TSharedRef< IDatasmithVariantSetElement > VarSetElement = FDatasmithSceneFactory::CreateVariantSet( *ElementName );
233     Вызывает ParseVariantSet( ChildNode, VarSetElement, Actors, Objects )
234     Вызывает OutElement->AddVariantSet( VarSetElement )
```

<a id="sym-1279117"></a>

## FDatasmithSceneXmlReader::ParseVariantSet

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 239 · function

```
void FDatasmithSceneXmlReader::ParseVariantSet(FXmlNode * InNode,const TSharedRef<IDatasmithVariantSetElement> & OutElement,const TMap<FString,TSharedPtr<IDatasmithActorElement>> & Actors,const TMap<FString,TSharedPtr<IDatasmithElement>> & Objects) const
```

AST · строки 239–262

```
241 Если ( !InNode )
243   Завершает вызов без значения
246 Перебор — for ( FXmlNode* ChildNode : InNode->GetChildrenNodes() )
248   Если ( !ChildNode )
250     Переходит к следующей итерации — continue;
253   Если ( ChildNode->GetTag() == DATASMITH_VARIANTNAME )
255     Объявляет — FString ElementName = ChildNode->GetAttribute( TEXT( "name" ) );
256     Объявляет — TSharedRef< IDatasmithVariantElement > VarElement = FDatasmithSceneFactory::CreateVariant( *ElementName );
258     Вызывает ParseVariant( ChildNode, VarElement, Actors, Objects )
259     Вызывает OutElement->AddVariant( VarElement )
```

<a id="sym-1279118"></a>

## FDatasmithSceneXmlReader::ParseVariant

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 264 · function

```
void FDatasmithSceneXmlReader::ParseVariant(FXmlNode * InNode,const TSharedRef<IDatasmithVariantElement> & OutElement,const TMap<FString,TSharedPtr<IDatasmithActorElement>> & Actors,const TMap<FString,TSharedPtr<IDatasmithElement>> & Objects) const
```

AST · строки 264–297

```
266 Если ( !InNode )
268   Завершает вызов без значения
271 Перебор — for ( FXmlNode* ChildNode : InNode->GetChildrenNodes() )
273   Если ( !ChildNode )
275     Переходит к следующей итерации — continue;
278   Если ( ChildNode->GetTag() == DATASMITH_ACTORBINDINGNAME )
280     Объявляет — TSharedRef< IDatasmithActorBindingElement > BindingElement = FDatasmithSceneFactory::CreateActorBinding();
282     Объявляет — FString ActorName = ChildNode->GetAttribute( TEXT( "actor" ) );
283     Объявляет — const TSharedPtr<IDatasmithActorElement>* FoundBoundActor = Actors.Find( ActorName );
284     Если ( FoundBoundActor && ( *FoundBoundActor ).IsValid() )
286       Вызывает BindingElement->SetActor( *FoundBoundActor )
288     Иначе
290       Вызывает UE_LOGF( LogDatasmith, Warning, "Missing actor referenced in variant %ls", OutElement->GetName() )
293     Вызывает ParseActorBinding( ChildNode, BindingElement, Objects )
294     Вызывает OutElement->AddActorBinding( BindingElement )
```

<a id="sym-1279119"></a>

## FDatasmithSceneXmlReader::ParseActorBinding

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 299 · function

```
void FDatasmithSceneXmlReader::ParseActorBinding(FXmlNode * InNode,const TSharedRef<IDatasmithActorBindingElement> & OutElement,const TMap<FString,TSharedPtr<IDatasmithElement>> & Objects) const
```

AST · строки 299–328

```
301 Если ( !InNode )
303   Завершает вызов без значения
306 Перебор — for ( FXmlNode* ChildNode : InNode->GetChildrenNodes() )
308   Если ( !ChildNode )
310     Переходит к следующей итерации — continue;
313   Если ( ChildNode->GetTag() == DATASMITH_PROPERTYCAPTURENAME )
315     Объявляет — TSharedRef< IDatasmithPropertyCaptureElement > PropertyElement = FDatasmithSceneFactory::CreatePropertyCapture();
317     Вызывает ParsePropertyCapture( ChildNode, PropertyElement )
318     Вызывает OutElement->AddPropertyCapture( PropertyElement )
320   Иначе
320     Если ( ChildNode->GetTag() == DATASMITH_OBJECTPROPERTYCAPTURENAME )
322       Объявляет — TSharedRef< IDatasmithObjectPropertyCaptureElement > ObjectPropertyElement = FDatasmithSceneFactory::CreateObjectPropertyCapture();
324       Вызывает ParseObjectPropertyCapture( ChildNode, ObjectPropertyElement, Objects )
325       Вызывает OutElement->AddPropertyCapture( ObjectPropertyElement )
```

<a id="sym-1279120"></a>

## FDatasmithSceneXmlReader::ParsePropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 330 · function

```
void FDatasmithSceneXmlReader::ParsePropertyCapture(FXmlNode * InNode,const TSharedRef<IDatasmithPropertyCaptureElement> & OutElement) const
```

AST · строки 330–371

```
332 Если ( !InNode )
334   Завершает вызов без значения
337 Объявляет — FString PropertyPath = InNode->GetAttribute( TEXT( "path" ) );
338 Объявляет — EDatasmithPropertyCategory Category = static_cast< EDatasmithPropertyCategory >( ValueFromString<int32>( InNode->GetAttribute( TEXT( "category" ) ) ) );
339 Объявляет — FString RecordedDataHex = InNode->GetAttribute( TEXT( "data" ) );
341 Перебор — for ( TCHAR Char : RecordedDataHex )
343   Если ( !CheckTCharIsHex( Char ) )
345     Вызывает UE_LOGF( LogDatasmith, Warning, "Invalid recorded data '%ls' for captured property with path '%ls' and category '%d'", *RecordedDataHex, *PropertyPath, int(Category) )
346     Записывает в RecordedDataHex значение FString()
347     Выходит из ближайшего цикла или switch — break;
350 Если ( RecordedDataHex.Len() % 2 != 0 )
352   Вызывает UE_LOGF( LogDatasmith, Warning, "Invalid recorded data '%ls' for captured property with path '%ls' and category '%d'", *RecordedDataHex, *PropertyPath, int(Category) )
353   Записывает в RecordedDataHex значение FString()
356 Объявляет — int32 NumBytes = RecordedDataHex.Len() / 2;
357 Объявляет — TArray<uint8> RecordedBytes;
358 Вызывает RecordedBytes.SetNumZeroed( NumBytes )
360 Объявляет — int32 NumRead = HexToBytes( RecordedDataHex, RecordedBytes.GetData() );
361 Если ( NumRead != NumBytes )
363   Вызывает UE_LOGF( LogDatasmith, Warning, "Invalid recorded data '%ls' for captured property with path '%ls' and category '%d'", *RecordedDataHex, *PropertyPath, int(Category) )
364   Вызывает RecordedBytes.SetNum( 0, EAllowShrinking::No )
365   Вызывает RecordedBytes.SetNumZeroed( NumBytes )
368 Вызывает OutElement->SetPropertyPath( PropertyPath )
369 Вызывает OutElement->SetCategory( Category )
370 Вызывает OutElement->SetRecordedData( RecordedBytes.GetData(), NumBytes )
```

<a id="sym-1279121"></a>

## FDatasmithSceneXmlReader::ParseObjectPropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 373 · function

```
void FDatasmithSceneXmlReader::ParseObjectPropertyCapture(FXmlNode * InNode,const TSharedRef<IDatasmithObjectPropertyCaptureElement> & OutElement,const TMap<FString,TSharedPtr<IDatasmithElement>> & Objects) const
```

AST · строки 373–396

```
375 Если ( !InNode )
377   Завершает вызов без значения
380 Объявляет — FString PropertyPath = InNode->GetAttribute( TEXT( "path" ) );
381 Объявляет — EDatasmithPropertyCategory Category = static_cast< EDatasmithPropertyCategory >( ValueFromString<int32>( InNode->GetAttribute( TEXT( "category" ) ) ) );
382 Объявляет — FString ObjectName = InNode->GetAttribute( TEXT( "object" ) );
384 Вызывает OutElement->SetPropertyPath( PropertyPath )
385 Вызывает OutElement->SetCategory( Category )
387 Объявляет — const TSharedPtr<IDatasmithElement>* FoundObject = Objects.Find( ObjectName );
388 Если ( FoundObject && ( *FoundObject ).IsValid() )
390   Вызывает OutElement->SetRecordedObject( *FoundObject )
392 Иначе
394   Вызывает UE_LOGF( LogDatasmith, Warning, "Missing object '%ls' referenced by captured property with path '%ls' and category '%d'", OutElement->GetName(), *PropertyPath, int(Category) )
```

<a id="sym-1279122"></a>

## FDatasmithSceneXmlReader::ParseMesh

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 398 · function

```
void FDatasmithSceneXmlReader::ParseMesh(FXmlNode * InNode,TSharedPtr<IDatasmithMeshElement> & OutElement) const
```

AST · строки 398–437

```
400 Вызывает ParseElement( InNode, OutElement.ToSharedRef() )
402 Объявляет — const TArray<FXmlNode*>& MeshNodes = InNode->GetChildrenNodes();
403 Цикл — for (int j = 0; j < MeshNodes.Num(); j++)
405   Если (MeshNodes[j]->GetTag() == TEXT("file"))
407     Вызывает OutElement->SetFile(*UnsanitizeXMLText(MeshNodes[j]->GetAttribute(TEXT("path"))))
409   Иначе
409     Если (MeshNodes[j]->GetTag() == TEXT("Size"))
411       Объявляет — float Area = ValueFromString<float>(MeshNodes[j]->GetAttribute(TEXT("a")));
412       Объявляет — float Width = ValueFromString<float>(MeshNodes[j]->GetAttribute(TEXT("x")));
413       Объявляет — float Depth = ValueFromString<float>(MeshNodes[j]->GetAttribute(TEXT("y")));
414       Объявляет — float Height = ValueFromString<float>(MeshNodes[j]->GetAttribute(TEXT("z")));
415       Вызывает OutElement->SetDimensions(Area, Width, Height, Depth)
417     Иначе
417       Если (MeshNodes[j]->GetTag() == DATASMITH_LIGHTMAPCOORDINATEINDEX)
419         Вызывает OutElement->SetLightmapCoordinateIndex(ValueFromString<int32>(MeshNodes[j]->GetAttribute(TEXT("value"))))
421       Иначе
421         Если (MeshNodes[j]->GetTag() == DATASMITH_LIGHTMAPUVSOURCE)
423           Вызывает OutElement->SetLightmapSourceUV(ValueFromString<int32>(MeshNodes[j]->GetAttribute(TEXT("value"))))
425         Иначе
425           Если (MeshNodes[j]->GetTag() == DATASMITH_HASH)
427             Объявляет — FMD5Hash Hash;
428             Вызывает LexFromString(Hash, *MeshNodes[j]->GetAttribute(TEXT("value")))
429             Вызывает OutElement->SetFileHash(Hash)
431           Иначе
431             Если (MeshNodes[j]->GetTag() == DATASMITH_MATERIAL)
433               Вызывает OutElement->SetMaterial(*MeshNodes[j]->GetAttribute(TEXT("name")), ValueFromString<int32>(MeshNodes[j]->GetAttribute(TEXT("id"))))
```

<a id="sym-1279123"></a>

## FDatasmithSceneXmlReader::ParseCloth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 440 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlReader::ParseCloth(FXmlNode * InNode,TSharedPtr<IDatasmithClothElement> & OutElement) const
```

AST · строки 440–451

```
442 Вызывает ParseElement( InNode, OutElement.ToSharedRef() )
444 Перебор — for (const FXmlNode* Node : InNode->GetChildrenNodes())
446   Если (Node->GetTag() == TEXT("file"))
448     Вызывает OutElement->SetFile(*UnsanitizeXMLText(Node->GetAttribute(TEXT("path"))))
```

<a id="sym-1279124"></a>

## FDatasmithSceneXmlReader::ParseTextureElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 454 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlReader::ParseTextureElement(FXmlNode * InNode,TSharedPtr<IDatasmithTextureElement> & OutElement) const
```

AST · строки 454–506

```
456 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithSceneXmlReader::ParseTextureElement)
457 Вызывает ParseElement( InNode, OutElement.ToSharedRef() )
459 Объявляет — FString StrValue = InNode->GetAttribute(TEXT("rgbcurve"));
460 Если (!StrValue.IsEmpty())
462   Вызывает OutElement->SetRGBCurve(ValueFromString<float>(StrValue))
465 Записывает в StrValue значение InNode->GetAttribute(TEXT("srgb"))
466 Если (!StrValue.IsEmpty())
468   Вызывает OutElement->SetSRGB((EDatasmithColorSpace)ValueFromString<int32>(StrValue))
471 Записывает в StrValue значение InNode->GetAttribute(TEXT("texturemode"))
472 Если (!StrValue.IsEmpty())
474   Вызывает OutElement->SetTextureMode((EDatasmithTextureMode)ValueFromString<int32>(StrValue))
477 Записывает в StrValue значение InNode->GetAttribute(TEXT("texturefilter"))
478 Если (!StrValue.IsEmpty())
480   Вызывает OutElement->SetTextureFilter((EDatasmithTextureFilter)ValueFromString<int32>(StrValue))
483 Записывает в StrValue значение InNode->GetAttribute(TEXT("textureaddressx"))
484 Если (!StrValue.IsEmpty())
486   Вызывает OutElement->SetTextureAddressX((EDatasmithTextureAddress)ValueFromString<int32>(StrValue))
489 Записывает в StrValue значение InNode->GetAttribute(TEXT("textureaddressy"))
490 Если (!StrValue.IsEmpty())
492   Вызывает OutElement->SetTextureAddressY((EDatasmithTextureAddress)ValueFromString<int32>(StrValue))
494 Вызывает OutElement->SetFile(*InNode->GetAttribute(TEXT("file")))
496 Объявляет — const TArray<FXmlNode*>& TexNode = InNode->GetChildrenNodes();
497 Цикл — for (int i = 0; i < TexNode.Num(); ++i)
499   Если (TexNode[i]->GetTag() == DATASMITH_HASH)
501     Объявляет — FMD5Hash Hash;
502     Вызывает LexFromString(Hash, *TexNode[i]->GetAttribute(TEXT("value")))
503     Вызывает OutElement->SetFileHash(Hash)
```

<a id="sym-1279125"></a>

## FDatasmithSceneXmlReader::ParseTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 508 · function

```
void FDatasmithSceneXmlReader::ParseTexture(FXmlNode * InNode,FString & OutTextureFilename,FDatasmithTextureSampler & OutTextureSampler) const
```

AST · строки 508–531

```
510 Записывает в OutTextureFilename значение InNode->GetAttribute(TEXT("tex"))
511 Записывает в OutTextureSampler.ScaleX значение ValueFromString<float>(InNode->GetAttribute(TEXT("sx")))
512 Записывает в OutTextureSampler.ScaleY значение ValueFromString<float>(InNode->GetAttribute(TEXT("sy")))
513 Записывает в OutTextureSampler.OffsetX значение ValueFromString<float>(InNode->GetAttribute(TEXT("ox")))
514 Записывает в OutTextureSampler.OffsetY значение ValueFromString<float>(InNode->GetAttribute(TEXT("oy")))
515 Записывает в OutTextureSampler.MirrorX значение ValueFromString<int32>(InNode->GetAttribute(TEXT("mx")))
516 Записывает в OutTextureSampler.MirrorY значение ValueFromString<int32>(InNode->GetAttribute(TEXT("my")))
517 Записывает в OutTextureSampler.Rotation значение ValueFromString<float>(InNode->GetAttribute(TEXT("rot")))
518 Записывает в OutTextureSampler.Multiplier значение ValueFromString<float>(InNode->GetAttribute(TEXT("mul")))
519 Записывает в OutTextureSampler.OutputChannel значение ValueFromString<int32>(InNode->GetAttribute(TEXT("channel")))
520 Записывает в OutTextureSampler.CoordinateIndex значение ValueFromString<int32>(InNode->GetAttribute(TEXT("coordinate")))
522 Если (ValueFromString<int32>(InNode->GetAttribute(TEXT("inv"))) == 1)
524   Записывает в OutTextureSampler.bInvert значение true
527 Если (ValueFromString<int32>(InNode->GetAttribute(TEXT("cropped"))) == 1)
529   Записывает в OutTextureSampler.bCroppedTexture значение true
```

<a id="sym-1279126"></a>

## FDatasmithSceneXmlReader::ParsePostProcess

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 534 · function

```
void FDatasmithSceneXmlReader::ParsePostProcess(FXmlNode * InNode,const TSharedPtr<IDatasmithPostProcessElement> & Element) const
```

AST · строки 534–573

```
536 Вызывает ParseElement( InNode, Element.ToSharedRef() )
538 Объявляет — const TArray<FXmlNode*>& CompNodes = InNode->GetChildrenNodes();
540 Цикл — for (int j = 0; j < CompNodes.Num(); j++)
542   Если (CompNodes[j]->GetTag() == DATASMITH_POSTPRODUCTIONTEMP)
544     Вызывает Element->SetTemperature(ValueFromString<float>(CompNodes[j]->GetAttribute(TEXT("value"))))
546   Иначе
546     Если (CompNodes[j]->GetTag() == DATASMITH_POSTPRODUCTIONVIGNETTE)
548       Вызывает Element->SetVignette(ValueFromString<float>(CompNodes[j]->GetAttribute(TEXT("value"))))
550     Иначе
550       Если (CompNodes[j]->GetTag() == DATASMITH_POSTPRODUCTIONCOLOR)
552         Объявляет — FLinearColor Color;
553         Вызывает ParseColor(CompNodes[j], Color)
554         Вызывает Element->SetColorFilter(Color)
556       Иначе
556         Если (CompNodes[j]->GetTag() == DATASMITH_POSTPRODUCTIONSATURATION)
558           Вызывает Element->SetSaturation(ValueFromString<float>(CompNodes[j]->GetAttribute(TEXT("value"))))
560         Иначе
560           Если (CompNodes[j]->GetTag() == DATASMITH_POSTPRODUCTIONCAMERAISO)
562             Вызывает Element->SetCameraISO(ValueFromString<float>(CompNodes[j]->GetAttribute(TEXT("value"))))
564           Иначе
564             Если (CompNodes[j]->GetTag() == DATASMITH_POSTPRODUCTIONSHUTTERSPEED)
566               Вызывает Element->SetCameraShutterSpeed(ValueFromString<float>(CompNodes[j]->GetAttribute(TEXT("value"))))
568             Иначе
568               Если ( CompNodes[j]->GetTag() == DATASMITH_FSTOP )
570                 Вызывает Element->SetDepthOfFieldFstop( ValueFromString<float>( CompNodes[j]->GetAttribute( TEXT("value") ) ) )
```

<a id="sym-1279127"></a>

## FDatasmithSceneXmlReader::ParsePostProcessVolume

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 575 · function

```
void FDatasmithSceneXmlReader::ParsePostProcessVolume(FXmlNode * InNode,const TSharedRef<IDatasmithPostProcessVolumeElement> & Element) const
```

AST · строки 575–594

```
577 Вызывает ParseElement( InNode, Element )
579 Перебор — for ( FXmlNode* ChildNode : InNode->GetChildrenNodes() )
581   Если ( ChildNode->GetTag() == DATASMITH_POSTPRODUCTIONNAME )
583     Вызывает ParsePostProcess(ChildNode, Element->GetSettings())
585   Иначе
585     Если ( ChildNode->GetTag() == DATASMITH_ENABLED )
587       Вызывает Element->SetEnabled( ValueFromString< bool >( ChildNode->GetAttribute( TEXT("value") ) ) )
589     Иначе
589       Если ( ChildNode->GetTag() == DATASMITH_POSTPROCESSVOLUME_UNBOUND )
591         Вызывает Element->SetUnbound( ValueFromString< bool >( ChildNode->GetAttribute( TEXT("value") ) ) )
```

<a id="sym-1279128"></a>

## FDatasmithSceneXmlReader::ParseColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 596 · function

```
void FDatasmithSceneXmlReader::ParseColor(FXmlNode * InNode,FLinearColor & OutColor) const
```

AST · строки 596–603

```
598 Записывает в OutColor значение FLinearColor( ValueFromString<float>(InNode->GetAttribute(TEXT("R"))), ValueFromString<float>(InNode->GetAttribute(TEXT("G"))), ValueFromString<float>(InNode->GetAttribute(TEXT("B"))) )
```

<a id="sym-1279129"></a>

## FDatasmithSceneXmlReader::ParseComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 605 · function

```
void FDatasmithSceneXmlReader::ParseComp(FXmlNode * InNode,TSharedPtr<IDatasmithCompositeTexture> & OutCompTexture,bool bInIsNormal) const
```

AST · строки 605–658

```
607 Вызывает OutCompTexture->SetMode( (EDatasmithCompMode) ValueFromString<int32>(InNode->GetAttribute(TEXT("mode"))) )
609 Объявляет — const TArray<FXmlNode*>& CompNodes = InNode->GetChildrenNodes();
611 Объявляет — FString FileName;
612 Объявляет — FDatasmithTextureSampler TextureSampler;
613 Объявляет — FLinearColor Color;
615 Цикл — for (int j = 0; j < CompNodes.Num(); j++)
617   Если (CompNodes[j]->GetTag() == DATASMITH_TEXTURENAME)
619     Вызывает ParseTexture(CompNodes[j], FileName, TextureSampler)
620     Вызывает OutCompTexture->AddSurface( *FileName, TextureSampler )
622   Иначе
622     Если (CompNodes[j]->GetTag() == DATASMITH_COLORNAME)
624       Вызывает ParseColor(CompNodes[j], Color)
625       Вызывает OutCompTexture->AddSurface( Color )
627     Иначе
627       Если (CompNodes[j]->GetTag() == DATASMITH_TEXTURECOMPNAME)
629         Объявляет — TSharedPtr< IDatasmithCompositeTexture > SubCompTex = FDatasmithSceneFactory::CreateCompositeTexture();
630         Вызывает ParseComp(CompNodes[j], SubCompTex, bInIsNormal)
631         Вызывает OutCompTexture->AddSurface( SubCompTex )
633       Иначе
633         Если (CompNodes[j]->GetTag() == DATASMITH_MASKNAME)
635           Вызывает ParseTexture(CompNodes[j], FileName, TextureSampler)
636           Вызывает OutCompTexture->AddMaskSurface( *FileName, TextureSampler )
638         Иначе
638           Если (CompNodes[j]->GetTag() == DATASMITH_MASKCOLOR)
640             Вызывает ParseColor(CompNodes[j], Color)
641             Вызывает OutCompTexture->AddMaskSurface( Color )
643           Иначе
643             Если (CompNodes[j]->GetTag() == DATASMITH_MASKCOMPNAME)
645               Объявляет — TSharedPtr< IDatasmithCompositeTexture > SubCompTex = FDatasmithSceneFactory::CreateCompositeTexture();
646               Вызывает ParseComp(CompNodes[j], SubCompTex, bInIsNormal)
647               Вызывает OutCompTexture->AddMaskSurface( SubCompTex )
649             Иначе
649               Если (CompNodes[j]->GetTag() == DATASMITH_VALUE1NAME)
651                 Вызывает OutCompTexture->AddParamVal1( IDatasmithCompositeTexture::ParamVal( ValueFromString<float>(CompNodes[j]->GetAttribute(TEXT("value"))), TEXT("") ) )
653               Иначе
653                 Если (CompNodes[j]->GetTag() == DATASMITH_VALUE2NAME)
655                   Вызывает OutCompTexture->AddParamVal2( IDatasmithCompositeTexture::ParamVal( ValueFromString<float>(CompNodes[j]->GetAttribute(TEXT("value"))), TEXT("") ) )
```

<a id="sym-1279130"></a>

## FDatasmithSceneXmlReader::ParseActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 660 · function

```
void FDatasmithSceneXmlReader::ParseActor(FXmlNode * InNode,TSharedPtr<IDatasmithActorElement> & InOutElement,TSharedRef<IDatasmithScene> Scene,TMap<FString,TSharedPtr<IDatasmithActorElement>> & Actors) const
```

AST с фрагментами · строки 660–805

```
662 Если (InNode->GetTag() == DATASMITH_ACTORMESHNAME)
664   Объявляет — TSharedPtr< IDatasmithMeshActorElement> MeshElement = FDatasmithSceneFactory::CreateMeshActor(*InNode->GetAttribute(TEXT("name")));
665   Вызывает ParseMeshActor(InNode, MeshElement, Scene)
666   Записывает в InOutElement значение MeshElement
668 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS else if (InNode->GetTag() == DATASMITH_CLOTHACTORNAME) // UE_DEPRECATED(5.5, "The experimental Cloth importer is no longer supported.")
671 Объявляет — TSharedPtr< IDatasmithClothActorElement> Element = FDatasmithSceneFactory::CreateClothActor(*InNode->GetAttribute(TEXT("name")));
672 Вызывает ParseClothActor(InNode, Element, Scene)
673 Записывает в InOutElement значение Element
675 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS else if (InNode->GetTag() == DATASMITH_LIGHTNAME)
678 Объявляет — TSharedPtr< IDatasmithLightActorElement > LightElement;
679 Вызывает ParseLight(InNode, LightElement)
680 Записывает в InOutElement значение LightElement
682 Объявляет — else if (InNode->GetTag() == DATASMITH_CAMERANAME)
684 Объявляет — TSharedPtr< IDatasmithCameraActorElement > CameraElement = FDatasmithSceneFactory::CreateCameraActor(*InNode->GetAttribute(TEXT("name")));
685 Вызывает ParseCamera(InNode, CameraElement)
686 Записывает в InOutElement значение CameraElement
688 Объявляет — else if (InNode->GetTag() == DATASMITH_DECALACTORNAME)
690 Объявляет — TSharedPtr< IDatasmithDecalActorElement > DecalActorElement = FDatasmithSceneFactory::CreateDecalActor(*InNode->GetAttribute(TEXT("name")));
691 Объявляет — TSharedPtr< IDatasmithCustomActorElement > CustomActorElement = StaticCastSharedPtr< IDatasmithCustomActorElement >( DecalActorElement );
692 Вызывает ParseCustomActor(InNode, CustomActorElement)
693 Записывает в InOutElement значение DecalActorElement
695 Объявляет — else if (InNode->GetTag() == DATASMITH_CUSTOMACTORNAME)
697 Объявляет — TSharedPtr< IDatasmithCustomActorElement > CustomActorElement = FDatasmithSceneFactory::CreateCustomActor(*InNode->GetAttribute(TEXT("name")));
698 Вызывает ParseCustomActor(InNode, CustomActorElement)
699 Записывает в InOutElement значение CustomActorElement
701 Объявляет — else if (InNode->GetTag() == DATASMITH_LANDSCAPENAME)
703 Объявляет — TSharedRef< IDatasmithLandscapeElement > LandscapeElement = FDatasmithSceneFactory::CreateLandscape(*InNode->GetAttribute(TEXT("name")));
704 Вызывает ParseLandscape(InNode, LandscapeElement)
705 Записывает в InOutElement значение LandscapeElement
707 Объявляет — else if (InNode->GetTag() == DATASMITH_POSTPROCESSVOLUME)
709 Объявляет — TSharedRef< IDatasmithPostProcessVolumeElement > PostElement = FDatasmithSceneFactory::CreatePostProcessVolume(*InNode->GetAttribute(TEXT("name")));
710 Вызывает ParsePostProcessVolume(InNode, PostElement)
711 Записывает в InOutElement значение PostElement
713 Объявляет — else if (InNode->GetTag() == DATASMITH_ACTORNAME)
715 Объявляет — TSharedPtr< IDatasmithActorElement > ActorElement = FDatasmithSceneFactory::CreateActor(*InNode->GetAttribute(TEXT("name")));
716 Вызывает ParseElement( InNode, ActorElement.ToSharedRef() )
717 Записывает в InOutElement значение ActorElement
719 Объявляет — else if (InNode->GetTag() == DATASMITH_ACTORHIERARCHICALINSTANCEDMESHNAME)
721 Объявляет — TSharedPtr< IDatasmithHierarchicalInstancedStaticMeshActorElement > HierarchicalInstancesStaticMeshElement = FDatasmithSceneFactory::CreateHierarchicalInstanceStaticMeshActor(*InNode->GetAttribute(TEXT("name")));
722 Вызывает ParseHierarchicalInstancedStaticMeshActor(InNode, HierarchicalInstancesStaticMeshElement, Scene)
723 Записывает в InOutElement значение HierarchicalInstancesStaticMeshElement
726 Если (!InOutElement.IsValid())
728   Завершает вызов без значения
732 Объявляет — FString ActorName = InOutElement->GetName();
734 Если ( Actors.Contains( ActorName ) )
736   Объявляет — FString Prefix = ActorName;
737   Объявляет — int32 NameIdx = 1;
740   Цикл с условием — while ( Actors.Contains( ActorName ) )
742     Операция — ++NameIdx
743     Записывает в ActorName значение FString::Printf( TEXT("%s%d"), *Prefix, NameIdx )
746   Вызывает InOutElement->SetName( *ActorName )
749 Вызывает Actors.Add( ActorName, InOutElement )
751 Вызывает InOutElement->SetLayer(*InNode->GetAttribute(TEXT("layer")))
753 Вызывает InOutElement->SetIsAComponent( ValueFromString<bool>( InNode->GetAttribute(TEXT("component"))) )
755 Объявляет — FString VisibleAtribute = InNode->GetAttribute(TEXT("visible"));
756 Вызывает InOutElement->SetVisibility(VisibleAtribute.IsEmpty() ? true : ValueFromString<bool>(VisibleAtribute))
758 Объявляет — FString CastShadowAtribute = InNode->GetAttribute(TEXT("castshadow"));
759 Вызывает InOutElement->SetCastShadow(CastShadowAtribute.IsEmpty() ? true : ValueFromString<bool>(CastShadowAtribute))
761 Объявляет — FString MobilityString = InNode->GetAttribute(TEXT("mobility"));
762 Объявляет — TArrayView< const TCHAR* > MobilityEnumStrings(DatasmithActorMobilityTypeStrings);
763 Объявляет — int32 MobilityIndexOfEnumValue = MobilityEnumStrings.IndexOfByPredicate([&MobilityString](const TCHAR* Value) { return MobilityString == Value; });
768 Если (MobilityIndexOfEnumValue != INDEX_NONE)
770   Вызывает InOutElement->SetMobility((EDatasmithActorMobilityType)MobilityIndexOfEnumValue)
773 Перебор — for (FXmlNode* ChildNode : InNode->GetChildrenNodes())
775   Если (ChildNode->GetTag() == TEXT("transform"))
777     Вызывает ParseTransform(ChildNode, InOutElement)
779   Иначе
779     Если (ChildNode->GetTag() == TEXT("tag"))
781       Вызывает InOutElement->AddTag(*ChildNode->GetAttribute(TEXT("value")))
783     Иначе
783       Если (ChildNode->GetTag() == TEXT("children"))
786         Перебор — for (FXmlNode* ChildActorNode : ChildNode->GetChildrenNodes())
788           Перебор — for ( const TCHAR* ActorTag : ActorTagsView )
790             Если ( ChildActorNode->GetTag() == ActorTag )
792               Объявляет — TSharedPtr< IDatasmithActorElement > ChildActorElement;
793               Вызывает ParseActor(ChildActorNode, ChildActorElement, Scene, Actors )
794               Если (ChildActorElement.IsValid())
796                 Вызывает InOutElement->AddChild(ChildActorElement)
799               Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1279131"></a>

## FDatasmithSceneXmlReader::ParseActor::__anonb6ccb4690102

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 764 · function

```
FDatasmithSceneXmlReader::ParseActor::__anonb6ccb4690102(const TCHAR* Value)
```

Лямбда AST · строки 764–766

```
763 Захват лямбды — [&MobilityString]
765 Возвращает MobilityString == Value
```

<a id="sym-1279132"></a>

## FDatasmithSceneXmlReader::ParseMeshActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 807 · function

```
void FDatasmithSceneXmlReader::ParseMeshActor(FXmlNode * InNode,TSharedPtr<IDatasmithMeshActorElement> & OutElement,TSharedRef<IDatasmithScene> Scene) const
```

AST · строки 807–843

```
809 Вызывает ParseElement( InNode, OutElement.ToSharedRef() )
811 Перебор — for (FXmlNode* ChildNode : InNode->GetChildrenNodes())
813   Если (ChildNode->GetTag() == TEXT("mesh"))
815     Объявляет — int32 StaticMeshIndex = -1;
817     Если ( !ChildNode->GetAttribute(TEXT("index")).IsEmpty() )
819       Записывает в StaticMeshIndex значение ValueFromString<int32>(ChildNode->GetAttribute(TEXT("index")))
822     Если ( StaticMeshIndex < 0 )
824       Вызывает OutElement->SetStaticMeshPathName( *ChildNode->GetAttribute(TEXT("name")) )
826     Иначе
828       Объявляет — TSharedPtr< IDatasmithMeshElement > MeshElement = Scene->GetMesh( StaticMeshIndex );
830       Если ( MeshElement.IsValid() )
832         Вызывает OutElement->SetStaticMeshPathName( MeshElement->GetName() )
836   Иначе
836     Если (ChildNode->GetTag() == DATASMITH_MATERIAL)
838       Объявляет — TSharedPtr< IDatasmithMaterialIDElement > MatElement = FDatasmithSceneFactory::CreateMaterialId(*ChildNode->GetAttribute(TEXT("name")));
839       Вызывает MatElement->SetId(ValueFromString<int32>(ChildNode->GetAttribute(TEXT("id"))))
840       Вызывает OutElement->AddMaterialOverride(MatElement)
```

<a id="sym-1279133"></a>

## FDatasmithSceneXmlReader::ParseClothActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 846 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlReader::ParseClothActor(FXmlNode * InNode,TSharedPtr<IDatasmithClothActorElement> & OutElement,TSharedRef<IDatasmithScene> Scene) const
```

AST · строки 846–857

```
848 Вызывает ParseElement(InNode, OutElement.ToSharedRef())
850 Перебор — for (FXmlNode* ChildNode : InNode->GetChildrenNodes())
852   Если (ChildNode->GetTag() == TEXT("Cloth"))
854     Вызывает OutElement->SetCloth(*ChildNode->GetAttribute(TEXT("name")))
```

<a id="sym-1279134"></a>

## FDatasmithSceneXmlReader::ParseHierarchicalInstancedStaticMeshActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 860 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlReader::ParseHierarchicalInstancedStaticMeshActor(FXmlNode * InNode,TSharedPtr<IDatasmithHierarchicalInstancedStaticMeshActorElement> & OutElement,TSharedRef<IDatasmithScene> Scene) const
```

AST · строки 860–878

```
862 Объявляет — TSharedPtr<IDatasmithMeshActorElement> OutElementAsMeshActor = OutElement;
863 Вызывает ParseMeshActor(InNode, OutElementAsMeshActor, Scene)
865 Перебор — for (FXmlNode* ChildNode : InNode->GetChildrenNodes())
867   Если (ChildNode->GetTag() == TEXT("Instances"))
869     Вызывает OutElement->ReserveSpaceForInstances( ValueFromString<int32>( ChildNode->GetAttribute( TEXT("count") ) ) )
871     Перебор — for (FXmlNode* InstanceTransformNode : ChildNode->GetChildrenNodes())
873       Вызывает OutElement->AddInstance(ParseTransform(InstanceTransformNode))
875     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1279135"></a>

## FDatasmithSceneXmlReader::ParseLight

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 880 · function

```
void FDatasmithSceneXmlReader::ParseLight(FXmlNode * InNode,TSharedPtr<IDatasmithLightActorElement> & OutElement) const
```

AST · строки 880–1061

```
882 Объявляет — FString LightTypeValue = InNode->GetAttribute( TEXT("type") );
884 Объявляет — EDatasmithElementType LightType = EDatasmithElementType::SpotLight;
886 Если ( LightTypeValue == DATASMITH_POINTLIGHTNAME )
888   Записывает в LightType значение EDatasmithElementType::PointLight
890 Иначе
890   Если ( LightTypeValue == DATASMITH_SPOTLIGHTNAME )
892     Записывает в LightType значение EDatasmithElementType::SpotLight
894   Иначе
894     Если ( LightTypeValue == DATASMITH_DIRECTLIGHTNAME )
896       Записывает в LightType значение EDatasmithElementType::DirectionalLight
898     Иначе
898       Если ( LightTypeValue == DATASMITH_AREALIGHTNAME )
900         Записывает в LightType значение EDatasmithElementType::AreaLight
902       Иначе
902         Если ( LightTypeValue == DATASMITH_PORTALLIGHTNAME )
904           Записывает в LightType значение EDatasmithElementType::LightmassPortal
907 Объявляет — TSharedPtr< IDatasmithElement > Element = FDatasmithSceneFactory::CreateElement( LightType, *InNode->GetAttribute( TEXT( "name" ) ));
909 Если ( !Element.IsValid() || !Element->IsA( EDatasmithElementType::Light ) )
911   Завершает вызов без значения
914 Записывает в OutElement значение StaticCastSharedPtr< IDatasmithLightActorElement >( Element )
915 Вызывает ParseElement( InNode, OutElement.ToSharedRef() )
917 Вызывает OutElement->SetEnabled( ValueFromString<bool>( InNode->GetAttribute(TEXT("enabled")) ) )
919 Перебор — for ( FXmlNode* ChildNode : InNode->GetChildrenNodes() )
921   Если (ChildNode->GetTag() == DATASMITH_LIGHTCOLORNAME)
923     Вызывает OutElement->SetUseTemperature(ValueFromString<bool>(ChildNode->GetAttribute(DATASMITH_LIGHTUSETEMPNAME)))
924     Вызывает OutElement->SetTemperature(ValueFromString<double>(ChildNode->GetAttribute(DATASMITH_LIGHTTEMPNAME)))
927     Если ( !ChildNode->GetAttribute(TEXT("R")).IsEmpty() )
929       Объявляет — FLinearColor Color;
930       Вызывает ParseColor(ChildNode, Color)
931       Вызывает OutElement->SetColor(Color)
934   Иначе
934     Если (ChildNode->GetTag() == DATASMITH_LIGHTIESNAME)
936       Вызывает OutElement->SetUseIes(true)
937       Вызывает OutElement->SetIesFile( *ChildNode->GetAttribute(TEXT("file")) )
939     Иначе
939       Если (ChildNode->GetTag() == DATASMITH_LIGHTIESTEXTURENAME)
941         Вызывает OutElement->SetUseIes(true)
942         Вызывает OutElement->SetIesTexturePathName( *ChildNode->GetAttribute(TEXT("name")) )
944       Иначе
944         Если (ChildNode->GetTag() == DATASMITH_LIGHTIESBRIGHTNAME)
946           Вызывает OutElement->SetIesBrightnessScale(ValueFromString<double>(ChildNode->GetAttribute(TEXT("scale"))))
947           Если (OutElement->GetIesBrightnessScale() > 0.0)
949             Вызывает OutElement->SetUseIesBrightness(true)
951           Иначе
953             Вызывает OutElement->SetUseIesBrightness(false)
954             Вызывает OutElement->SetIesBrightnessScale(1.0)
957         Иначе
957           Если (ChildNode->GetTag() == DATASMITH_LIGHTIESROTATION)
959             Вызывает OutElement->SetIesRotation( QuatFromNode( ChildNode ) )
961           Иначе
961             Если (ChildNode->GetTag() == DATASMITH_LIGHTINTENSITYNAME)
963               Вызывает OutElement->SetIntensity( ValueFromString<double>(ChildNode->GetAttribute(TEXT("value"))) )
965             Иначе
965               Если (ChildNode->GetTag() == DATASMITH_LIGHTMATERIAL)
967                 Вызывает OutElement->SetLightFunctionMaterial(*ChildNode->GetAttribute(TEXT("name")))
970   Если ( OutElement->IsA( EDatasmithElementType::PointLight ) )
972     Объявляет — TSharedRef< IDatasmithPointLightElement > PointLightElement = StaticCastSharedRef< IDatasmithPointLightElement >( OutElement.ToSharedRef() );
974     Если (ChildNode->GetTag() == DATASMITH_LIGHTATTENUATIONRADIUSNAME)
976       Вызывает PointLightElement->SetAttenuationRadius( ValueFromString<float>(ChildNode->GetAttribute(TEXT("value"))) )
978     Иначе
978       Если (ChildNode->GetTag() == DATASMITH_LIGHTSOURCESIZENAME)
980         Вызывает PointLightElement->SetSourceRadius( ValueFromString<float>(ChildNode->GetAttribute(TEXT("value"))) )
982       Иначе
982         Если (ChildNode->GetTag() == DATASMITH_LIGHTSOURCELENGTHNAME)
984           Вызывает PointLightElement->SetSourceLength( ValueFromString<float>(ChildNode->GetAttribute(TEXT("value"))) )
986         Иначе
986           Если (ChildNode->GetTag() == DATASMITH_LIGHTINTENSITYUNITSNAME)
988             Объявляет — FString LightUnitsValue = ChildNode->GetAttribute( TEXT("value") );
990             Если ( LightUnitsValue == TEXT("Candelas") )
992               Вызывает PointLightElement->SetIntensityUnits( EDatasmithLightUnits::Candelas )
994             Иначе
994               Если ( LightUnitsValue == TEXT("Lumens") )
996                 Вызывает PointLightElement->SetIntensityUnits( EDatasmithLightUnits::Lumens )
998               Иначе
1000                 Вызывает PointLightElement->SetIntensityUnits( EDatasmithLightUnits::Unitless )
1005   Если ( OutElement->IsA( EDatasmithElementType::SpotLight ) )
1007     Объявляет — TSharedRef< IDatasmithSpotLightElement > SpotLightElement = StaticCastSharedRef< IDatasmithSpotLightElement >( OutElement.ToSharedRef() );
1009     Если (ChildNode->GetTag() == DATASMITH_LIGHTINNERRADIUSNAME)
1011       Вызывает SpotLightElement->SetInnerConeAngle( ValueFromString<float>(ChildNode->GetAttribute(TEXT("value"))) )
1013     Иначе
1013       Если (ChildNode->GetTag() == DATASMITH_LIGHTOUTERRADIUSNAME)
1015         Вызывает SpotLightElement->SetOuterConeAngle( ValueFromString<float>(ChildNode->GetAttribute(TEXT("value"))) )
1019   Если ( OutElement->IsA( EDatasmithElementType::AreaLight ) )
1021     Объявляет — TSharedRef< IDatasmithAreaLightElement > AreaLightElement = StaticCastSharedRef< IDatasmithAreaLightElement >( OutElement.ToSharedRef() );
1023     Если ( ChildNode->GetTag() == DATASMITH_AREALIGHTSHAPE )
1025       Объявляет — FString ShapeType = *ChildNode->GetAttribute( TEXT("type") );
1027       Объявляет — TArrayView< const TCHAR* > ShapeTypeEnumStrings( DatasmithAreaLightShapeStrings );
1028       Объявляет — int32 ShapeTypeIndexOfEnumValue = ShapeTypeEnumStrings.IndexOfByPredicate( [ TypeString = ShapeType ]( const TCHAR* Value ) { return TypeString == Value; } );
1033       Если ( ShapeTypeIndexOfEnumValue != INDEX_NONE )
1035         Вызывает AreaLightElement->SetLightShape( (EDatasmithLightShape)ShapeTypeIndexOfEnumValue )
1038       Вызывает AreaLightElement->SetWidth( ValueFromString<float>(ChildNode->GetAttribute(TEXT("width"))) )
1039       Вызывает AreaLightElement->SetLength( ValueFromString<float>(ChildNode->GetAttribute(TEXT("length"))) )
1041       Объявляет — FString AreaLightType = ChildNode->GetAttribute( DATASMITH_AREALIGHTTYPE );
1043       Если ( AreaLightType.IsEmpty() )
1045         Записывает в AreaLightType значение ChildNode->GetAttribute( DATASMITH_AREALIGHTDISTRIBUTION )
1048       Объявляет — TArrayView< const TCHAR* > LightTypeEnumStrings( DatasmithAreaLightTypeStrings );
1049       Объявляет — int32 LightTypeIndexOfEnumValue = LightTypeEnumStrings.IndexOfByPredicate( [ TypeString = AreaLightType ]( const TCHAR* Value ) { return TypeString == Value; } );
1054       Если ( LightTypeIndexOfEnumValue != INDEX_NONE )
1056         Вызывает AreaLightElement->SetLightType( (EDatasmithAreaLightType)LightTypeIndexOfEnumValue )
```

<a id="sym-1279136"></a>

## FDatasmithSceneXmlReader::ParseLight::__anonb6ccb4690202

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1029 · function

```
FDatasmithSceneXmlReader::ParseLight::__anonb6ccb4690202( const TCHAR* Value )
```

Лямбда AST · строки 1029–1031

```
1028 Захват лямбды — [ TypeString = ShapeType ]
1030 Возвращает TypeString == Value
```

<a id="sym-1279137"></a>

## FDatasmithSceneXmlReader::ParseLight::__anonb6ccb4690302

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1050 · function

```
FDatasmithSceneXmlReader::ParseLight::__anonb6ccb4690302( const TCHAR* Value )
```

Лямбда AST · строки 1050–1052

```
1049 Захват лямбды — [ TypeString = AreaLightType ]
1051 Возвращает TypeString == Value
```

<a id="sym-1279138"></a>

## FDatasmithSceneXmlReader::ParseCamera

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1063 · function

```
void FDatasmithSceneXmlReader::ParseCamera(FXmlNode * InNode,TSharedPtr<IDatasmithCameraActorElement> & OutElement) const
```

AST · строки 1063–1106

```
1065 Вызывает ParseElement( InNode, OutElement.ToSharedRef() )
1067 Перебор — for (FXmlNode* ChildNode : InNode->GetChildrenNodes())
1069   Если (ChildNode->GetTag() == DATASMITH_SENSORWIDTH)
1071     Вызывает OutElement->SetSensorWidth(ValueFromString<float>(ChildNode->GetAttribute(TEXT("value"))))
1073   Иначе
1073     Если (ChildNode->GetTag() == DATASMITH_SENSORASPECT)
1075       Вызывает OutElement->SetSensorAspectRatio(ValueFromString<float>(ChildNode->GetAttribute(TEXT("value"))))
1077     Иначе
1077       Если (ChildNode->GetTag() == DATASMITH_DEPTHOFFIELD)
1079         Вызывает OutElement->SetEnableDepthOfField( ValueFromString< bool >( ChildNode->GetAttribute(TEXT("enabled")) ) )
1081       Иначе
1081         Если (ChildNode->GetTag() == DATASMITH_FOCUSDISTANCE)
1083           Вызывает OutElement->SetFocusDistance(ValueFromString<float>(ChildNode->GetAttribute(TEXT("value"))))
1085         Иначе
1085           Если (ChildNode->GetTag() == DATASMITH_FSTOP)
1087             Вызывает OutElement->SetFStop(ValueFromString<float>(ChildNode->GetAttribute(TEXT("value"))))
1089           Иначе
1089             Если (ChildNode->GetTag() == DATASMITH_FOCALLENGTH)
1091               Вызывает OutElement->SetFocalLength(ValueFromString<float>(ChildNode->GetAttribute(TEXT("value"))))
1093             Иначе
1093               Если (ChildNode->GetTag() == DATASMITH_POSTPRODUCTIONNAME)
1095                 Вызывает ParsePostProcess(ChildNode, OutElement->GetPostProcess())
1097               Иначе
1097                 Если (ChildNode->GetTag() == DATASMITH_LOOKAT)
1099                   Вызывает OutElement->SetLookAtActor( *ChildNode->GetAttribute(DATASMITH_ACTORNAME) )
1101                 Иначе
1101                   Если (ChildNode->GetTag() == DATASMITH_LOOKATROLL)
1103                     Вызывает OutElement->SetLookAtAllowRoll( ValueFromString< bool >( ChildNode->GetAttribute(TEXT("enabled")) ) )
```

<a id="sym-1279139"></a>

## FDatasmithSceneXmlReader::LoadFromFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1108 · function

```
bool FDatasmithSceneXmlReader::LoadFromFile(const FString & InFilename)
```

AST · строки 1108–1119

```
1110 Объявляет — FString FileBuffer;
1111 Если ( !FFileHelper::LoadFileToString( FileBuffer, *InFilename ) )
1113   Возвращает false
1116 Записывает в ProjectPath значение FPaths::GetPath(InFilename)
1118 Возвращает LoadFromBuffer( FileBuffer )
```

<a id="sym-1279140"></a>

## FDatasmithSceneXmlReader::LoadFromBuffer

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1121 · function

```
bool FDatasmithSceneXmlReader::LoadFromBuffer(const FString & XmlBuffer)
```

AST · строки 1121–1141

```
1123 Записывает в XmlFile значение MakeUnique< FXmlFile >(XmlBuffer, EConstructMethod::ConstructFromBuffer)
1125 Объявляет — const FXmlNode* SceneNode = XmlFile->GetRootNode();
1126 Если (SceneNode == NULL)
1128   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString( TEXT("Invalid Datasmith File") ))
1129   Вызывает XmlFile.Reset()
1130   Возвращает false
1133 Если (SceneNode->GetTag() != TEXT("DatasmithUnrealScene"))
1135   Объявляет — FText DialogTitle = FText::FromString( TEXT("Error parsing file") );
1136   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString( SceneNode->GetTag() ), DialogTitle)
1137   Вызывает XmlFile.Reset()
1140 Возвращает true
```

<a id="sym-1279141"></a>

## FDatasmithSceneXmlReader::ParseFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1143 · function

```
bool FDatasmithSceneXmlReader::ParseFile(const FString & InFilename,TSharedRef<IDatasmithScene> & OutScene,bool bInAppend)
```

AST · строки 1143–1151

```
1145 Если ( !LoadFromFile(InFilename) )
1147   Возвращает false
1150 Возвращает ParseXmlFile(OutScene, bInAppend)
```

<a id="sym-1279142"></a>

## FDatasmithSceneXmlReader::ParseBuffer

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1153 · function

```
bool FDatasmithSceneXmlReader::ParseBuffer(const FString & XmlBuffer,TSharedRef<IDatasmithScene> & OutScene,bool bInAppend)
```

AST · строки 1153–1161

```
1155 Если ( !LoadFromBuffer(XmlBuffer) )
1157   Возвращает false
1160 Возвращает ParseXmlFile( OutScene, bInAppend )
```

<a id="sym-1279143"></a>

## FDatasmithSceneXmlReader::ParseXmlFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1163 · function

```
bool FDatasmithSceneXmlReader::ParseXmlFile(TSharedRef<IDatasmithScene> & OutScene,bool bInAppend)
```

AST с фрагментами · строки 1163–1436

```
1165 Если (!XmlFile.IsValid())
1167   Возвращает false
1170 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithSceneXmlReader::ParseXmlFile)
1172 Объявляет — FDatasmithLocaleScope CLocaleScope;
1174 Если (bInAppend == false)
1176   Вызывает OutScene->Reset()
1179 Вызывает OutScene->SetExporterSDKVersion( TEXT("N/A") )
1181 Объявляет — TMap< FString, TSharedPtr<IDatasmithActorElement> > Actors;
1182 Объявляет — TMap< FString, TSharedPtr<IDatasmithElement> > Objects;
1184 Объявляет — const TArray<FXmlNode*>& Nodes = XmlFile->GetRootNode()->GetChildrenNodes();
1186 Цикл — for (int i = 0; i < Nodes.Num(); i++)
1189   Если (Nodes[i]->GetTag() == DATASMITH_HOSTNAME)
1191     Вызывает OutScene->SetHost(*UnsanitizeXMLText(Nodes[i]->GetContent()))
1194   Иначе
1194     Если (Nodes[i]->GetTag() == DATASMITH_EXPORTERVERSION)
1196       Вызывает OutScene->SetExporterVersion(*Nodes[i]->GetContent())
1199     Иначе
1199       Если (Nodes[i]->GetTag() == DATASMITH_EXPORTERSDKVERSION)
1201         Вызывает OutScene->SetExporterSDKVersion(*Nodes[i]->GetContent())
1204       Иначе
1204         Если (Nodes[i]->GetTag() == DATASMITH_RESOURCEPATH)
1206           Вызывает OutScene->SetResourcePath(*Nodes[i]->GetContent())
1209         Иначе
1209           Если (Nodes[i]->GetTag() == DATASMITH_APPLICATION)
1211             Вызывает OutScene->SetVendor(*UnsanitizeXMLText(Nodes[i]->GetAttribute(DATASMITH_VENDOR)))
1212             Вызывает OutScene->SetProductName(*UnsanitizeXMLText(Nodes[i]->GetAttribute(DATASMITH_PRODUCTNAME)))
1213             Вызывает OutScene->SetProductVersion(*UnsanitizeXMLText(Nodes[i]->GetAttribute(DATASMITH_PRODUCTVERSION)))
1216           Иначе
1216             Если (Nodes[i]->GetTag() == DATASMITH_USER)
1218               Вызывает OutScene->SetUserID(*Nodes[i]->GetAttribute(DATASMITH_USERID))
1219               Вызывает OutScene->SetUserOS(*Nodes[i]->GetAttribute(DATASMITH_USEROS))
1221             Иначе
1221               Если (Nodes[i]->GetTag() == DATASMITH_GEOLOCATION)
1223                 Объявляет — FString LatitudeStr = Nodes[i]->GetAttribute(DATASMITH_GEOLOCATION_LATITUDE);
1224                 Если (!LatitudeStr.IsEmpty())
1226                   Вызывает OutScene->SetGeolocationLatitude(ValueFromString<double>(LatitudeStr))
1229                 Объявляет — FString LongitudeStr = Nodes[i]->GetAttribute(DATASMITH_GEOLOCATION_LONGITUDE);
1230                 Если (!LongitudeStr.IsEmpty())
1232                   Вызывает OutScene->SetGeolocationLongitude(ValueFromString<double>(LongitudeStr))
1235                 Объявляет — FString ElevationStr = Nodes[i]->GetAttribute(DATASMITH_GEOLOCATION_ELEVATION);
1236                 Если (!ElevationStr.IsEmpty())
1238                   Вызывает OutScene->SetGeolocationElevation(ValueFromString<double>(ElevationStr))
1242               Иначе
1242                 Если (Nodes[i]->GetTag() == DATASMITH_STATICMESHNAME)
1244                   Объявляет — FString ElementName = Nodes[i]->GetAttribute(TEXT("name"));
1245                   Объявляет — TSharedPtr< IDatasmithMeshElement > Element = FDatasmithSceneFactory::CreateMesh(*ElementName);
1247                   Вызывает ParseMesh( Nodes[i], Element )
1249                   Вызывает OutScene->AddMesh(Element)
1251                   Вызывает Objects.Add( Element->GetName(), Element )
1253   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // CLOTHES else if (Nodes[i]->GetTag() == DATASMITH_CLOTH) // UE_DEPRECATED(5.5, "The experimental Cloth importer is no longer supported.")
1257   Объявляет — FString ElementName = Nodes[i]->GetAttribute(TEXT("name"));
1258   Объявляет — TSharedPtr< IDatasmithClothElement > Element = FDatasmithSceneFactory::CreateCloth(*ElementName);
1260   Вызывает ParseCloth( Nodes[i], Element )
1262   Вызывает OutScene->AddCloth(Element)
1266   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // LEVEL SEQUENCES else if (Nodes[i]->GetTag() == DATASMITH_LEVELSEQUENCENAME)
1270   Объявляет — FString ElementName = Nodes[i]->GetAttribute(TEXT("name"));
1271   Объявляет — TSharedRef< IDatasmithLevelSequenceElement > Element = FDatasmithSceneFactory::CreateLevelSequence(*ElementName);
1273   Вызывает ParseLevelSequence( Nodes[i], Element )
1275   Вызывает OutScene->AddLevelSequence(Element)
1278   Объявляет — else if (Nodes[i]->GetTag() == DATASMITH_LEVELVARIANTSETSNAME)
1280   Объявляет — FString ElementName = Nodes[i]->GetAttribute(TEXT("name"));
1281   Объявляет — TSharedRef< IDatasmithLevelVariantSetsElement > Element = FDatasmithSceneFactory::CreateLevelVariantSets(*ElementName);
1283   Вызывает ParseLevelVariantSets( Nodes[i], Element, Actors, Objects )
1285   Вызывает OutScene->AddLevelVariantSets(Element)
1288   Объявляет — else if (Nodes[i]->GetTag() == DATASMITH_TEXTURENAME)
1290   Объявляет — TSharedPtr< IDatasmithTextureElement > Element = FDatasmithSceneFactory::CreateTexture(*Nodes[i]->GetAttribute(TEXT("name")));
1291   Вызывает ParseTextureElement(Nodes[i], Element)
1293   Объявляет — FString TextureName(Element->GetName());
1294   Объявляет — int32 TexturesCount = OutScene->GetTexturesCount();
1295   Объявляет — bool bIsDuplicate = false;
1296   Цикл — for (int32 t = 0; t < TexturesCount; t++)
1298     Объявляет — const TSharedPtr< IDatasmithTextureElement >& TextureElement = OutScene->GetTexture(t);
1299     Если (TextureName == TextureElement->GetName())
1301       Записывает в bIsDuplicate значение true
1302       Выходит из ближайшего цикла или switch — break;
1306   Если (bIsDuplicate == false)
1308     Вызывает OutScene->AddTexture(Element)
1310     Вызывает Objects.Add(Element->GetName(), Element)
1314   Объявляет — else if (Nodes[i]->GetTag() == DATASMITH_ENVIRONMENTNAME)
1316   Объявляет — TSharedPtr< IDatasmithEnvironmentElement > Element = FDatasmithSceneFactory::CreateEnvironment(*Nodes[i]->GetAttribute(TEXT("name")));
1318   Вызывает ParseElement( Nodes[i], Element.ToSharedRef() )
1320   Объявляет — const TArray<FXmlNode*>& EleNodes = Nodes[i]->GetChildrenNodes();
1321   Цикл — for (int j = 0; j < EleNodes.Num(); j++)
1323     Если (EleNodes[j]->GetTag() == DATASMITH_TEXTURENAME)
1325       Объявляет — FString TextureFile;
1326       Объявляет — FDatasmithTextureSampler TextureSampler;
1327       Вызывает ParseTexture(EleNodes[j], TextureFile, TextureSampler)
1329       Вызывает Element->GetEnvironmentComp()->AddSurface( *TextureFile, TextureSampler )
1331     Иначе
1331       Если (EleNodes[j]->GetTag() == DATASMITH_ENVILLUMINATIONMAP)
1333         Вызывает Element->SetIsIlluminationMap(ValueFromString<bool>(EleNodes[j]->GetAttribute(TEXT("enabled"))))
1337   Если ( Element->GetEnvironmentComp()->GetParamSurfacesCount() != 0 && !FString(Element->GetEnvironmentComp()->GetParamTexture(0)).IsEmpty() )
1339     Вызывает OutScene->AddActor(Element)
1341     Вызывает Objects.Add( Element->GetName(), Element )
1345   Объявляет — else if (Nodes[i]->GetTag() == DATASMITH_PHYSICALSKYNAME)
1347   Вызывает OutScene->SetUsePhysicalSky( ValueFromString<bool>(Nodes[i]->GetAttribute(TEXT("enabled"))))
1350   Объявляет — else if (Nodes[i]->GetTag() == DATASMITH_POSTPRODUCTIONNAME)
1352   Объявляет — TSharedPtr< IDatasmithPostProcessElement > PostProcess = FDatasmithSceneFactory::CreatePostProcess();
1353   Вызывает ParsePostProcess(Nodes[i], PostProcess)
1354   Вызывает OutScene->SetPostProcess(PostProcess)
1357   Объявляет — else if (Nodes[i]->GetTag() == DATASMITH_MATERIALNAME)
1359   Объявляет — TSharedPtr< IDatasmithMaterialElement > Material = FDatasmithSceneFactory::CreateMaterial(*Nodes[i]->GetAttribute(TEXT("name")));
1361   Вызывает ParseMaterial(Nodes[i], Material)
1362   Вызывает OutScene->AddMaterial(Material)
1364   Вызывает Objects.Add( Material->GetName(), Material )
1368   Объявляет — else if (Nodes[i]->GetTag().Equals(TEXT("Mas" "terMaterial")) || Nodes[i]->GetTag() == DATASMITH_MATERIALINSTANCENAME)
1370   Объявляет — TSharedPtr< IDatasmithMaterialInstanceElement > ReferenceMaterial = FDatasmithSceneFactory::CreateMaterialInstance(*Nodes[i]->GetAttribute(TEXT("name")));
1372   Вызывает ParseMaterialInstance(Nodes[i], ReferenceMaterial)
1373   Вызывает OutScene->AddMaterial(ReferenceMaterial)
1375   Вызывает Objects.Add( ReferenceMaterial->GetName(), ReferenceMaterial )
1378   Объявляет — else if (Nodes[i]->GetTag() == DATASMITH_DECALMATERIALNAME)
1380   Объявляет — TSharedPtr< IDatasmithDecalMaterialElement > DecalMaterial = FDatasmithSceneFactory::CreateDecalMaterial(*Nodes[i]->GetAttribute(TEXT("name")));
1382   Вызывает ParseDecalMaterial(Nodes[i], DecalMaterial)
1383   Вызывает OutScene->AddMaterial(DecalMaterial)
1385   Вызывает Objects.Add( DecalMaterial->GetName(), DecalMaterial )
1388   Объявляет — else if (Nodes[i]->GetTag() == DATASMITH_UEPBRMATERIALNAME)
1390   Объявляет — TSharedPtr< IDatasmithUEPbrMaterialElement > Material = FDatasmithSceneFactory::CreateUEPbrMaterial(*Nodes[i]->GetAttribute(TEXT("name")));
1392   Вызывает ParseUEPbrMaterial(Nodes[i], Material)
1393   Вызывает OutScene->AddMaterial(Material)
1395   Вызывает Objects.Add( Material->GetName(), Material )
1398   Объявляет — else if (Nodes[i]->GetTag() == DATASMITH_METADATANAME)
1400   Объявляет — TSharedPtr< IDatasmithMetaDataElement > MetaData = FDatasmithSceneFactory::CreateMetaData(*Nodes[i]->GetAttribute(TEXT("name")));
1401   Вызывает ParseMetaData(Nodes[i], MetaData, OutScene, Actors )
1402   Вызывает OutScene->AddMetaData(MetaData)
1405   Объявляет — else if (Nodes[i]->GetTag() == DATASMITH_EXPORT)
1407   Вызывает OutScene->SetExportDuration(ValueFromString<int32>(Nodes[i]->GetAttribute(DATASMITH_EXPORTDURATION)))
1410   Операция — else { for ( const TCHAR* ActorTag : ActorTagsView ) { if ( Nodes[i]->GetTag() == ActorTag ) { TSharedPtr< IDatasmithActorElement > ActorElement; ParseActor(Nodes[i], ActorElement, OutScene, Actors ); if ( ActorElement.IsValid() ) { OutScene->AddActor(ActorElement); Objects.Add( ActorElement->GetName(), ActorElement ); } break; } } }
1431 Вызывает PatchUpVersion(OutScene)
1433 Вызывает FDatasmithSceneUtils::CleanUpScene(OutScene)
1435 Возвращает true
```

<a id="sym-1279144"></a>

## FDatasmithSceneXmlReader::ParseMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1438 · function

```
void FDatasmithSceneXmlReader::ParseMaterial(FXmlNode * InNode,TSharedPtr<IDatasmithMaterialElement> & OutElement) const
```

AST · строки 1438–1648

```
1440 Вызывает ParseElement( InNode, OutElement.ToSharedRef() )
1442 Объявляет — const TArray<FXmlNode*>& MaterialNodes = InNode->GetChildrenNodes();
1443 Цикл — for (int m = 0; m < MaterialNodes.Num(); m++)
1445   Если (MaterialNodes[m]->GetTag() == DATASMITH_SHADERNAME)
1447     Объявляет — TSharedPtr< IDatasmithShaderElement > ShaderElement = FDatasmithSceneFactory::CreateShader(*MaterialNodes[m]->GetAttribute(TEXT("name")));
1449     Объявляет — const TArray<FXmlNode*>& ShaderNodes = MaterialNodes[m]->GetChildrenNodes();
1450     Цикл — for (int j = 0; j < ShaderNodes.Num(); j++)
1452       Объявляет — FString Texture;
1453       Объявляет — FDatasmithTextureSampler TextureSampler;
1454       Объявляет — FLinearColor Color;
1455       Объявляет — const FString& NodeTag = ShaderNodes[j]->GetTag();
1456       Если (NodeTag == DATASMITH_DIFFUSETEXNAME)
1458         Вызывает ParseTexture(ShaderNodes[j], Texture, TextureSampler)
1459         Вызывает ShaderElement->SetDiffuseTexture(*Texture)
1460         Вызывает ShaderElement->SetDiffTextureSampler(TextureSampler)
1462       Иначе
1462         Если (NodeTag == DATASMITH_DIFFUSECOLNAME)
1464           Вызывает ParseColor(ShaderNodes[j], Color)
1465           Вызывает ShaderElement->SetDiffuseColor(Color)
1467         Иначе
1467           Если (NodeTag == DATASMITH_DIFFUSECOMPNAME)
1469             Вызывает ParseComp(ShaderNodes[j], ShaderElement->GetDiffuseComp())
1471           Иначе
1471             Если (NodeTag == DATASMITH_REFLETEXNAME)
1473               Вызывает ParseTexture(ShaderNodes[j], Texture, TextureSampler)
1474               Вызывает ShaderElement->SetReflectanceTexture(*Texture)
1475               Вызывает ShaderElement->SetRefleTextureSampler(TextureSampler)
1477             Иначе
1477               Если (NodeTag == DATASMITH_REFLECOLNAME)
1479                 Вызывает ParseColor(ShaderNodes[j], Color)
1480                 Вызывает ShaderElement->SetReflectanceColor(Color)
1482               Иначе
1482                 Если (NodeTag == DATASMITH_REFLECOMPNAME)
1484                   Вызывает ParseComp(ShaderNodes[j], ShaderElement->GetRefleComp())
1486                 Иначе
1486                   Если (NodeTag == DATASMITH_ROUGHNESSTEXNAME)
1488                     Вызывает ParseTexture(ShaderNodes[j], Texture, TextureSampler)
1489                     Вызывает ShaderElement->SetRoughnessTexture(*Texture)
1490                     Вызывает ShaderElement->SetRoughTextureSampler(TextureSampler)
1492                   Иначе
1492                     Если (NodeTag == DATASMITH_ROUGHNESSVALUENAME)
1494                       Вызывает ShaderElement->SetRoughness(fmax(0.02, ValueFromString<double>(ShaderNodes[j]->GetAttribute(TEXT("value")))))
1496                     Иначе
1496                       Если (NodeTag == DATASMITH_ROUGHNESSCOMPNAME)
1498                         Вызывает ParseComp(ShaderNodes[j], ShaderElement->GetRoughnessComp())
1500                       Иначе
1500                         Если (NodeTag == DATASMITH_BUMPVALUENAME)
1502                           Вызывает ShaderElement->SetBumpAmount(ValueFromString<double>(ShaderNodes[j]->GetAttribute(TEXT("value"))))
1504                         Иначе
1504                           Если (NodeTag == DATASMITH_BUMPTEXNAME)
1506                             Вызывает ParseTexture(ShaderNodes[j], Texture, TextureSampler)
1507                             Вызывает ShaderElement->SetBumpTexture(*Texture)
1508                             Вызывает ShaderElement->SetBumpTextureSampler(TextureSampler)
1510                           Иначе
1510                             Если (NodeTag == DATASMITH_NORMALTEXNAME)
1512                               Вызывает ParseTexture(ShaderNodes[j], Texture, TextureSampler)
1513                               Вызывает ShaderElement->SetNormalTexture(*Texture)
1514                               Вызывает ShaderElement->SetNormalTextureSampler(TextureSampler)
1516                             Иначе
1516                               Если (NodeTag == DATASMITH_NORMALCOMPNAME)
1518                                 Вызывает ParseComp(ShaderNodes[j], ShaderElement->GetNormalComp())
1520                               Иначе
1520                                 Если (NodeTag == DATASMITH_TRANSPTEXNAME)
1522                                   Вызывает ParseTexture(ShaderNodes[j], Texture, TextureSampler)
1523                                   Вызывает ShaderElement->SetTransparencyTexture(*Texture)
1524                                   Вызывает ShaderElement->SetTransTextureSampler(TextureSampler)
1526                                 Иначе
1526                                   Если (NodeTag == DATASMITH_TRANSPCOMPNAME)
1528                                     Вызывает ParseComp(ShaderNodes[j], ShaderElement->GetTransComp())
1530                                   Иначе
1530                                     Если (NodeTag == DATASMITH_CLIPTEXNAME)
1532                                       Вызывает ParseTexture(ShaderNodes[j], Texture, TextureSampler)
1533                                       Вызывает ShaderElement->SetMaskTexture(*Texture)
1534                                       Вызывает ShaderElement->SetMaskTextureSampler(TextureSampler)
1536                                     Иначе
1536                                       Если (NodeTag == DATASMITH_CLIPCOMPNAME)
1538                                         Вызывает ParseComp(ShaderNodes[j], ShaderElement->GetMaskComp())
1540                                       Иначе
1540                                         Если (NodeTag == DATASMITH_TRANSPCOLNAME)
1542                                           Вызывает ParseColor(ShaderNodes[j], Color)
1543                                           Вызывает ShaderElement->SetTransparencyColor(Color)
1545                                         Иначе
1545                                           Если (NodeTag == DATASMITH_IORVALUENAME)
1547                                             Вызывает ShaderElement->SetIOR(ValueFromString<double>(ShaderNodes[j]->GetAttribute(TEXT("value"))))
1549                                           Иначе
1549                                             Если (NodeTag == DATASMITH_IORKVALUENAME)
1551                                               Вызывает ShaderElement->SetIORk(ValueFromString<double>(ShaderNodes[j]->GetAttribute(TEXT("value"))))
1553                                             Иначе
1553                                               Если (NodeTag == DATASMITH_REFRAIORVALUENAME)
1555                                                 Вызывает ShaderElement->SetIORRefra(ValueFromString<double>(ShaderNodes[j]->GetAttribute(TEXT("value"))))
1557                                               Иначе
1557                                                 Если (NodeTag == DATASMITH_TWOSIDEDVALUENAME)
1559                                                   Вызывает ShaderElement->SetTwoSided(ValueFromString<bool>(ShaderNodes[j]->GetAttribute(TEXT("enabled"))))
1561                                                 Иначе
1561                                                   Если (NodeTag == DATASMITH_METALTEXNAME)
1563                                                     Вызывает ParseTexture(ShaderNodes[j], Texture, TextureSampler)
1564                                                     Вызывает ShaderElement->SetMetalTexture(*Texture)
1565                                                     Вызывает ShaderElement->SetMetalTextureSampler(TextureSampler)
1567                                                   Иначе
1567                                                     Если (NodeTag == DATASMITH_METALVALUENAME)
1569                                                       Вызывает ShaderElement->SetMetal(ValueFromString<double>(ShaderNodes[j]->GetAttribute(TEXT("value"))))
1571                                                     Иначе
1571                                                       Если (NodeTag == DATASMITH_METALCOMPNAME)
1573                                                         Вызывает ParseComp(ShaderNodes[j], ShaderElement->GetMetalComp())
1575                                                       Иначе
1575                                                         Если (NodeTag == DATASMITH_EMITTEXNAME)
1577                                                           Вызывает ParseTexture(ShaderNodes[j], Texture, TextureSampler)
1578                                                           Вызывает ShaderElement->SetEmitTexture(*Texture)
1579                                                           Вызывает ShaderElement->SetEmitTextureSampler(TextureSampler)
1581                                                         Иначе
1581                                                           Если (NodeTag == DATASMITH_EMITVALUENAME)
1583                                                             Вызывает ShaderElement->SetEmitPower(ValueFromString<double>(ShaderNodes[j]->GetAttribute(TEXT("value"))))
1585                                                           Иначе
1585                                                             Если (NodeTag == DATASMITH_EMITCOMPNAME)
1587                                                               Вызывает ParseComp(ShaderNodes[j], ShaderElement->GetEmitComp())
1589                                                             Иначе
1589                                                               Если (NodeTag == DATASMITH_EMITTEMPNAME)
1591                                                                 Вызывает ShaderElement->SetEmitTemperature(ValueFromString<double>(ShaderNodes[j]->GetAttribute(TEXT("value"))))
1593                                                               Иначе
1593                                                                 Если (NodeTag == DATASMITH_EMITCOLNAME)
1595                                                                   Вызывает ParseColor(ShaderNodes[j], Color)
1596                                                                   Вызывает ShaderElement->SetEmitColor(Color)
1598                                                                 Иначе
1598                                                                   Если (NodeTag == DATASMITH_EMITONLYVALUENAME)
1600                                                                     Вызывает ShaderElement->SetLightOnly(ValueFromString<bool>(ShaderNodes[j]->GetAttribute(TEXT("enabled"))))
1602                                                                   Иначе
1602                                                                     Если (NodeTag == DATASMITH_WEIGHTTEXNAME)
1604                                                                       Вызывает ParseTexture(ShaderNodes[j], Texture, TextureSampler)
1605                                                                       Вызывает ShaderElement->SetWeightTexture(*Texture)
1606                                                                       Вызывает ShaderElement->SetWeightTextureSampler(TextureSampler)
1608                                                                     Иначе
1608                                                                       Если (NodeTag == DATASMITH_WEIGHTCOLNAME)
1610                                                                         Вызывает ParseColor(ShaderNodes[j], Color)
1611                                                                         Вызывает ShaderElement->SetWeightColor(Color)
1613                                                                       Иначе
1613                                                                         Если (NodeTag == DATASMITH_WEIGHTCOMPNAME)
1615                                                                           Вызывает ParseComp(ShaderNodes[j], ShaderElement->GetWeightComp())
1617                                                                         Иначе
1617                                                                           Если (NodeTag == DATASMITH_WEIGHTVALUENAME)
1619                                                                             Вызывает ShaderElement->SetWeightValue(ValueFromString<double>(ShaderNodes[j]->GetAttribute(TEXT("value"))))
1621                                                                           Иначе
1621                                                                             Если (NodeTag == DATASMITH_BLENDMODE)
1623                                                                               Вызывает ShaderElement->SetBlendMode((EDatasmithBlendMode)ValueFromString<int32>(ShaderNodes[j]->GetAttribute(TEXT("value"))))
1625                                                                             Иначе
1625                                                                               Если (NodeTag == DATASMITH_STACKLAYER)
1627                                                                                 Вызывает ShaderElement->SetIsStackedLayer(ValueFromString<bool>(ShaderNodes[j]->GetAttribute(TEXT("enabled"))))
1629                                                                               Иначе
1629                                                                                 Если (NodeTag == DATASMITH_DYNAMICEMISSIVE)
1631                                                                                   Вызывает ShaderElement->SetUseEmissiveForDynamicAreaLighting(ValueFromString<bool>(ShaderNodes[j]->GetAttribute(TEXT("enabled"))))
1633                                                                                 Иначе
1633                                                                                   Если (NodeTag == DATASMITH_SHADERUSAGE)
1635                                                                                     Вызывает ShaderElement->SetShaderUsage((EDatasmithShaderUsage)ValueFromString<int32>(ShaderNodes[j]->GetAttribute(TEXT("value"))))
1639     Если (FCString::Strlen(ShaderElement->GetReflectanceTexture()) == 0 && ShaderElement->GetReflectanceColor().IsAlmostBlack() && ShaderElement->GetRefleComp().IsValid() == false && FCString::Strlen(ShaderElement->GetMetalTexture()) == 0 && ShaderElement->GetMetal() <= 0.0 && ShaderElement->GetMetalComp().IsValid() == false)
1642       Вызывает ShaderElement->SetReflectanceColor(FLinearColor(0.07f, 0.07f, 0.07f))
1643       Вызывает ShaderElement->SetRoughness(0.7)
1645     Вызывает OutElement->AddShader(ShaderElement)
```

<a id="sym-1279145"></a>

## FDatasmithSceneXmlReader::ParseMaterialInstance

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1650 · function

```
void FDatasmithSceneXmlReader::ParseMaterialInstance(FXmlNode * InNode,TSharedPtr<IDatasmithMaterialInstanceElement> & OutElement) const
```

AST · строки 1650–1674

```
1652 Вызывает ParseElement( InNode, OutElement.ToSharedRef() )
1654 Перебор — for ( const FXmlAttribute& Attribute : InNode->GetAttributes() )
1656   Если (Attribute.GetTag() == DATASMITH_MATERIALINSTANCETYPE)
1658     Объявляет — EDatasmithReferenceMaterialType MaterialType = (EDatasmithReferenceMaterialType)FMath::Clamp( ValueFromString<int32>( Attribute.GetValue() ), 0, (int32)EDatasmithReferenceMaterialType::Count - 1 );
1660     Вызывает OutElement->SetMaterialType( MaterialType )
1662   Иначе
1662     Если (Attribute.GetTag() == DATASMITH_MATERIALINSTANCEQUALITY)
1664       Объявляет — EDatasmithReferenceMaterialQuality Quality = (EDatasmithReferenceMaterialQuality)FMath::Clamp( ValueFromString<int32>( Attribute.GetValue() ), 0, (int32)EDatasmithReferenceMaterialQuality::Count - 1 );
1665       Вызывает OutElement->SetQuality( Quality )
1667     Иначе
1667       Если (Attribute.GetTag() == DATASMITH_MATERIALINSTANCEPATHNAME)
1669         Вызывает OutElement->SetCustomMaterialPathName( *Attribute.GetValue() )
1673 Вызывает ParseKeyValueProperties( InNode, *OutElement )
```

<a id="sym-1279146"></a>

## FDatasmithSceneXmlReader::ParseDecalMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1676 · function

```
void FDatasmithSceneXmlReader::ParseDecalMaterial(FXmlNode * InNode,TSharedPtr<IDatasmithDecalMaterialElement> & OutElement) const
```

AST · строки 1676–1693

```
1678 Вызывает ParseElement( InNode, OutElement.ToSharedRef() )
1680 Перебор — for ( const FXmlNode* PropNode : InNode->GetChildrenNodes() )
1682   Если (PropNode->GetTag() == DATASMITH_DIFFUSETEXNAME)
1684     Объявляет — FString PathName = PropNode->GetAttribute( TEXT("PathName") );
1685     Вызывает OutElement->SetDiffuseTexturePathName( *PathName )
1687   Иначе
1687     Если (PropNode->GetTag() == DATASMITH_NORMALTEXNAME)
1689       Объявляет — FString PathName = PropNode->GetAttribute( TEXT("PathName") );
1690       Вызывает OutElement->SetNormalTexturePathName( *PathName )
```

<a id="sym-1279147"></a>

## FDatasmithSceneXmlReader::ParseExpressionInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1697 · function

```
void FDatasmithSceneXmlReader::ParseExpressionInput(const FXmlNode * InNode,TSharedPtr<IDatasmithUEPbrMaterialElement> & OutElement,ExpressionInputType & ExpressionInput) const
```

AST · строки 1697–1723

```
1699 Если ( !InNode )
1701   Завершает вызов без значения
1704 Объявляет — FString ExpressionIndexAttribute = InNode->GetAttribute( TEXT("expression") );
1706 Если ( !ExpressionIndexAttribute.IsEmpty() )
1712   Объявляет — int32 ExpressionIndex = ValueFromString<int32>( ExpressionIndexAttribute );
1714   Объявляет — int32 OutputIndex = ValueFromString<int32>( InNode->GetAttribute( TEXT("OutputIndex") ) );
1716   Объявляет — IDatasmithMaterialExpression* Expression = OutElement->GetExpression( ExpressionIndex );
1718   Если ( Expression )
1720     Вызывает Expression->ConnectExpression( ExpressionInput, OutputIndex )
```

<a id="sym-1279148"></a>

## FDatasmithSceneXmlReader::ParseUEPbrMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1725 · function

```
void FDatasmithSceneXmlReader::ParseUEPbrMaterial(FXmlNode * InNode,TSharedPtr<IDatasmithUEPbrMaterialElement> & OutElement) const
```

AST · строки 1725–2002

```
1727 Вызывает ParseElement( InNode, OutElement.ToSharedRef() )
1729 Вызывает OutElement->SetParentLabel( *InNode->GetAttribute( DATASMITH_PARENTMATERIALLABEL ) )
1731 Объявляет — FString ExpressionsTag = "Expressions";
1733 Объявляет — FXmlNode* const* ExpressionsNode = Algo::FindByPredicate( InNode->GetChildrenNodes(), [ ExpressionsTag ]( const FXmlNode* Node ) -> bool { return Node->GetTag() == ExpressionsTag; });
1738 Если ( ExpressionsNode )
1741   Перебор — for ( const FXmlNode* ChildNode : (*ExpressionsNode)->GetChildrenNodes() )
1743     Если ( ChildNode->GetTag() == TEXT("Texture") )
1745       Объявляет — IDatasmithMaterialExpression* Expression = OutElement->AddMaterialExpression( EDatasmithMaterialExpressionType::Texture );
1747       Если ( Expression )
1749         Вызывает Expression->SetName( *ChildNode->GetAttribute( TEXT("Name") ) )
1750         Объявляет — IDatasmithMaterialExpressionTexture* TextureExpression = static_cast< IDatasmithMaterialExpressionTexture* >( Expression );
1751         Вызывает TextureExpression->SetTexturePathName( *ChildNode->GetAttribute( TEXT("PathName") ) )
1754     Иначе
1754       Если ( ChildNode->GetTag() == TEXT("TextureCoordinate") )
1756         Объявляет — IDatasmithMaterialExpression* Expression = OutElement->AddMaterialExpression( EDatasmithMaterialExpressionType::TextureCoordinate );
1758         Если ( Expression )
1760           Объявляет — IDatasmithMaterialExpressionTextureCoordinate* TextureCoordinateExpression = static_cast< IDatasmithMaterialExpressionTextureCoordinate* >( Expression );
1761           Вызывает TextureCoordinateExpression->SetCoordinateIndex( ValueFromString< int32 >( ChildNode->GetAttribute( TEXT("Index") ) ) )
1762           Вызывает TextureCoordinateExpression->SetUTiling( ValueFromString< float >( ChildNode->GetAttribute( TEXT("UTiling") ) ) )
1763           Вызывает TextureCoordinateExpression->SetVTiling( ValueFromString< float >( ChildNode->GetAttribute( TEXT("VTiling") ) ) )
1766       Иначе
1766         Если ( ChildNode->GetTag() == TEXT("FlattenNormal") )
1768           Объявляет — IDatasmithMaterialExpression* Expression = OutElement->AddMaterialExpression( EDatasmithMaterialExpressionType::FlattenNormal );
1770           Если ( Expression )
1772             Объявляет — IDatasmithMaterialExpressionFlattenNormal* FlattenNormal = static_cast< IDatasmithMaterialExpressionFlattenNormal* >( Expression );
1775         Иначе
1775           Если ( ChildNode->GetTag() == TEXT("Bool") )
1777             Объявляет — IDatasmithMaterialExpression* Expression = OutElement->AddMaterialExpression( EDatasmithMaterialExpressionType::ConstantBool );
1779             Если ( Expression )
1781               Вызывает Expression->SetName( *ChildNode->GetAttribute( TEXT("Name") ) )
1783               Объявляет — IDatasmithMaterialExpressionBool* ConstantBool = static_cast< IDatasmithMaterialExpressionBool* >( Expression );
1785               Записывает в ConstantBool->GetBool() значение ValueFromString< bool >( ChildNode->GetAttribute( TEXT("Constant") ) )
1788           Иначе
1788             Если ( ChildNode->GetTag() == TEXT("Color") )
1790               Объявляет — IDatasmithMaterialExpression* Expression = OutElement->AddMaterialExpression( EDatasmithMaterialExpressionType::ConstantColor );
1792               Если ( Expression )
1794                 Вызывает Expression->SetName( *ChildNode->GetAttribute( TEXT("Name") ) )
1796                 Объявляет — IDatasmithMaterialExpressionColor* ConstantColor = static_cast< IDatasmithMaterialExpressionColor* >( Expression );
1798                 Записывает в ConstantColor->GetColor() значение ValueFromString< FLinearColor >( ChildNode->GetAttribute( TEXT("Constant") ) )
1801             Иначе
1801               Если ( ChildNode->GetTag() == TEXT("Scalar") )
1803                 Объявляет — IDatasmithMaterialExpression* Expression = OutElement->AddMaterialExpression( EDatasmithMaterialExpressionType::ConstantScalar );
1805                 Если ( Expression )
1807                   Вызывает Expression->SetName( *ChildNode->GetAttribute( TEXT("Name") ) )
1809                   Объявляет — IDatasmithMaterialExpressionScalar* ConstantScalar = static_cast< IDatasmithMaterialExpressionScalar* >( Expression );
1811                   Записывает в ConstantScalar->GetScalar() значение ValueFromString< float >( ChildNode->GetAttribute( TEXT("Constant") ) )
1814               Иначе
1814                 Если ( ChildNode->GetTag() == TEXT("FunctionCall") )
1816                   Объявляет — IDatasmithMaterialExpression* Expression = OutElement->AddMaterialExpression( EDatasmithMaterialExpressionType::FunctionCall );
1818                   Если ( Expression )
1820                     Объявляет — IDatasmithMaterialExpressionFunctionCall* FunctionCall = static_cast< IDatasmithMaterialExpressionFunctionCall* >( Expression );
1821                     Вызывает FunctionCall->SetFunctionPathName( *ChildNode->GetAttribute( TEXT("Function") ) )
1824                 Иначе
1824                   Если ( ChildNode->GetTag() == TEXT("Custom") )
1826                     Если ( IDatasmithMaterialExpressionCustom* Expression = OutElement->AddMaterialExpression<IDatasmithMaterialExpressionCustom>() )
1828                       Перебор — for (const FXmlNode* CustomChildNode : ChildNode->GetChildrenNodes())
1830                         Если (CustomChildNode == nullptr)
1832                           Переходит к следующей итерации — continue;
1835                         Если (CustomChildNode->GetTag() == TEXT("Code"))
1837                           Объявляет — const FString& SanitizedContent = CustomChildNode->GetContent();
1838                           Объявляет — const FString& Content = UnsanitizeXMLText(SanitizedContent);
1839                           Вызывает Expression->SetCode(*Content)
1841                         Иначе
1841                           Если (CustomChildNode->GetTag() == TEXT("Include"))
1843                             Объявляет — const FString& Path = UnsanitizeXMLText(CustomChildNode->GetAttribute(TEXT("path")));
1844                             Вызывает Expression->AddIncludeFilePath(*Path)
1846                           Иначе
1846                             Если (CustomChildNode->GetTag() == TEXT("Define"))
1848                               Объявляет — const FString& Value = UnsanitizeXMLText(CustomChildNode->GetAttribute(TEXT("value")));
1849                               Вызывает Expression->AddAdditionalDefine(*Value)
1851                             Иначе
1851                               Если (CustomChildNode->GetTag() == TEXT("Arg"))
1853                                 Объявляет — int32 Index = ValueFromString<int32>(CustomChildNode->GetAttribute(TEXT("index")));
1854                                 Объявляет — const FString& Value = UnsanitizeXMLText(CustomChildNode->GetAttribute(TEXT("name")));
1855                                 Вызывает Expression->SetArgumentName(Index, *Value)
1859                       Объявляет — const FString& Description = ChildNode->GetAttribute( TEXT("Description") );
1860                       Вызывает Expression->SetDescription( *Description )
1862                       Объявляет — int32 OutputType = ValueFromString< int32 >( ChildNode->GetAttribute( TEXT("OutputType") ) );
1862                       Операция — ;
1863                       Вызывает Expression->SetOutputType(EDatasmithShaderDataType(OutputType))
1866                   Иначе
1868                     Объявляет — IDatasmithMaterialExpression* Expression = OutElement->AddMaterialExpression( EDatasmithMaterialExpressionType::Generic );
1870                     Если ( Expression )
1872                       Объявляет — IDatasmithMaterialExpressionGeneric* GenericExpression = static_cast< IDatasmithMaterialExpressionGeneric* >( Expression );
1873                       Вызывает GenericExpression->SetName( *ChildNode->GetAttribute( TEXT("Name") ) )
1875                       Вызывает GenericExpression->SetExpressionName( *ChildNode->GetTag() )
1876                       Вызывает ParseKeyValueProperties( ChildNode, *GenericExpression )
1882   Объявляет — int32 ExpressionIndex = 0;
1883   Перебор — for ( const FXmlNode* ChildNode : (*ExpressionsNode)->GetChildrenNodes() )
1885     Если ( ChildNode->GetTag() == TEXT("FlattenNormal") )
1887       Объявляет — IDatasmithMaterialExpression* Expression = OutElement->GetExpression( ExpressionIndex );
1889       Если ( Expression )
1891         Объявляет — IDatasmithMaterialExpressionFlattenNormal* FlattenNormal = static_cast< IDatasmithMaterialExpressionFlattenNormal* >( Expression );
1894         Объявляет — FXmlNode* const* NormalNode = Algo::FindByPredicate( ChildNode->GetChildrenNodes(), [InputName = FlattenNormal->GetNormal().GetName()]( FXmlNode* Node ) -> bool { return Node->GetTag() == InputName; } );
1898         Объявляет — FXmlNode* const* FlatnessNode = Algo::FindByPredicate( ChildNode->GetChildrenNodes(), [InputName = FlattenNormal->GetFlatness().GetName()]( FXmlNode* Node ) -> bool { return Node->GetTag() == InputName; } );
1903         Вызывает ParseExpressionInput( *NormalNode, OutElement, FlattenNormal->GetNormal() )
1904         Вызывает ParseExpressionInput( *NormalNode, OutElement, FlattenNormal->GetFlatness() )
1908     Иначе
1910       Объявляет — IDatasmithMaterialExpression* Expression = OutElement->GetExpression( ExpressionIndex );
1912       Если ( Expression )
1914         Объявляет — IDatasmithMaterialExpressionGeneric* GenericExpression = static_cast< IDatasmithMaterialExpressionGeneric* >( Expression );
1916         Перебор — for ( const FXmlNode* InputChildNode : ChildNode->GetChildrenNodes() )
1918           Объявляет — const FString& NameAttribute = InputChildNode->GetAttribute(TEXT("Name"));
1919           Объявляет — int32 InputIndex = ValueFromString< int32 >( NameAttribute.IsEmpty() ? InputChildNode->GetTag() : NameAttribute );
1921           Если (IDatasmithExpressionInput* Input = GenericExpression->GetInput( InputIndex ))
1923             Вызывает ParseExpressionInput( InputChildNode, OutElement, *Input )
1929     Операция — ++ExpressionIndex
1933 Объявляет — const TArray<FXmlNode*>& ChildrenNodes = InNode->GetChildrenNodes();
1935 Объявляет — auto TryConnectMaterialInput = [&](IDatasmithExpressionInput& Input) { const TCHAR* InputName = Input.GetName(); for (FXmlNode* XmlNode : ChildrenNodes) { if (XmlNode && (XmlNode->GetAttribute(TEXT("Name")) == InputName || XmlNode->GetTag() == InputName )) { ParseExpressionInput( XmlNode, OutElement, Input ); return; } } };
1948 Вызывает TryConnectMaterialInput(OutElement->GetBaseColor())
1949 Вызывает TryConnectMaterialInput(OutElement->GetMetallic())
1950 Вызывает TryConnectMaterialInput(OutElement->GetSpecular())
1951 Вызывает TryConnectMaterialInput(OutElement->GetRoughness())
1952 Вызывает TryConnectMaterialInput(OutElement->GetEmissiveColor())
1953 Вызывает TryConnectMaterialInput(OutElement->GetOpacity())
1954 Вызывает TryConnectMaterialInput(OutElement->GetNormal())
1955 Вызывает TryConnectMaterialInput(OutElement->GetRefraction())
1956 Вызывает TryConnectMaterialInput(OutElement->GetAmbientOcclusion())
1957 Вызывает TryConnectMaterialInput(OutElement->GetClearCoat())
1958 Вызывает TryConnectMaterialInput(OutElement->GetClearCoatRoughness())
1959 Вызывает TryConnectMaterialInput(OutElement->GetWorldPositionOffset())
1960 Вызывает TryConnectMaterialInput(OutElement->GetMaterialAttributes())
1962 Перебор — for ( const FXmlNode* ChildNode : InNode->GetChildrenNodes() )
1964   Если ( ChildNode->GetTag() == DATASMITH_USEMATERIALATTRIBUTESNAME )
1966     Вызывает OutElement->SetUseMaterialAttributes( ValueFromString< bool >( ChildNode->GetAttribute( TEXT("enabled") ) ) )
1968   Иначе
1968     Если ( ChildNode->GetTag() == DATASMITH_TWOSIDEDVALUENAME )
1970       Вызывает OutElement->SetTwoSided( ValueFromString< bool >( ChildNode->GetAttribute( TEXT("enabled") ) ) )
1972     Иначе
1972       Если ( ChildNode->GetTag() == DATASMITH_BLENDMODE )
1974         Вызывает OutElement->SetBlendMode( ValueFromString< int >( ChildNode->GetAttribute( TEXT("value") ) ) )
1976       Иначе
1976         Если ( ChildNode->GetTag() == DATASMITH_OPACITYMASKCLIPVALUE )
1978           Вызывает OutElement->SetOpacityMaskClipValue( ValueFromString< float >( ChildNode->GetAttribute( TEXT("value") ) ) )
1980         Иначе
1980           Если (ChildNode->GetTag() == DATASMITH_TRANSLUCENCYLIGHTINGMODE)
1982             Вызывает OutElement->SetTranslucencyLightingMode(ValueFromString< int >(ChildNode->GetAttribute(TEXT("value"))))
1984           Иначе
1984             Если ( ChildNode->GetTag() == DATASMITH_FUNCTIONLYVALUENAME )
1986               Вызывает OutElement->SetMaterialFunctionOnly( ValueFromString< bool >( ChildNode->GetAttribute( TEXT("enabled") ) ) )
1988             Иначе
1988               Если ( ChildNode->GetTag() == DATASMITH_SHADINGMODEL )
1990                 Объявляет — TArrayView< const TCHAR* > EnumStrings( DatasmithShadingModelStrings );
1991                 Объявляет — int32 IndexOfEnumValue = EnumStrings.IndexOfByPredicate( [ TypeString = ChildNode->GetAttribute(TEXT("value")) ]( const TCHAR* Value ) { return TypeString == Value; } );
1996                 Если ( IndexOfEnumValue != INDEX_NONE )
1998                   Вызывает OutElement->SetShadingModel( (EDatasmithShadingModel)IndexOfEnumValue )
```

<a id="sym-1279149"></a>

## FDatasmithSceneXmlReader::ParseUEPbrMaterial::__anonb6ccb4690402

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1734 · function

```
bool FDatasmithSceneXmlReader::ParseUEPbrMaterial::__anonb6ccb4690402( const FXmlNode* Node )
```

Лямбда AST · строки 1734–1736

```
1733 Захват лямбды — [ ExpressionsTag ]
1735 Возвращает Node->GetTag() == ExpressionsTag
```

<a id="sym-1279150"></a>

## FDatasmithSceneXmlReader::ParseUEPbrMaterial::__anonb6ccb4690502

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1895 · function

```
bool FDatasmithSceneXmlReader::ParseUEPbrMaterial::__anonb6ccb4690502( FXmlNode* Node )
```

Лямбда AST · строки 1895–1897

```
1894 Захват лямбды — [InputName = FlattenNormal->GetNormal().GetName()]
1896 Возвращает Node->GetTag() == InputName
```

<a id="sym-1279151"></a>

## FDatasmithSceneXmlReader::ParseUEPbrMaterial::__anonb6ccb4690602

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1899 · function

```
bool FDatasmithSceneXmlReader::ParseUEPbrMaterial::__anonb6ccb4690602( FXmlNode* Node )
```

Лямбда AST · строки 1899–1901

```
1898 Захват лямбды — [InputName = FlattenNormal->GetFlatness().GetName()]
1900 Возвращает Node->GetTag() == InputName
```

<a id="sym-1279152"></a>

## FDatasmithSceneXmlReader::ParseUEPbrMaterial::__anonb6ccb4690702

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1936 · function

```
FDatasmithSceneXmlReader::ParseUEPbrMaterial::__anonb6ccb4690702(IDatasmithExpressionInput& Input)
```

Лямбда AST · строки 1936–1946

```
1935 Захват лямбды — [&]
1937 Объявляет — const TCHAR* InputName = Input.GetName();
1938 Перебор — for (FXmlNode* XmlNode : ChildrenNodes)
1940   Если (XmlNode && (XmlNode->GetAttribute(TEXT("Name")) == InputName || XmlNode->GetTag() == InputName ))
1942     Вызывает ParseExpressionInput( XmlNode, OutElement, Input )
1943     Завершает вызов без значения
```

<a id="sym-1279153"></a>

## FDatasmithSceneXmlReader::ParseUEPbrMaterial::__anonb6ccb4690802

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 1992 · function

```
FDatasmithSceneXmlReader::ParseUEPbrMaterial::__anonb6ccb4690802( const TCHAR* Value )
```

Лямбда AST · строки 1992–1994

```
1991 Захват лямбды — [ TypeString = ChildNode->GetAttribute(TEXT("value")) ]
1993 Возвращает TypeString == Value
```

<a id="sym-1279154"></a>

## FDatasmithSceneXmlReader::ParseCustomActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 2004 · function

```
void FDatasmithSceneXmlReader::ParseCustomActor(FXmlNode * InNode,TSharedPtr<IDatasmithCustomActorElement> & OutElement) const
```

AST · строки 2004–2017

```
2006 Вызывает ParseElement( InNode, OutElement.ToSharedRef() )
2008 Перебор — for ( const FXmlAttribute& Attribute : InNode->GetAttributes() )
2010   Если (Attribute.GetTag() == DATASMITH_CUSTOMACTORPATHNAME)
2012     Вызывает OutElement->SetClassOrPathName( *Attribute.GetValue() )
2016 Вызывает ParseKeyValueProperties( InNode, *OutElement )
```

<a id="sym-1279155"></a>

## MetaDataElementUtils::FinalizeMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 2021 · function

```
void MetaDataElementUtils::FinalizeMetaData(const TSharedRef<IDatasmithScene> & InScene,TSharedPtr<IDatasmithMetaDataElement> & OutElement,const FString & ReferenceString,TMap<FString,TSharedPtr<IDatasmithActorElement>> & Actors)
```

AST · строки 2021–2086

```
2024 Объявляет — FString ReferenceType;
2025 Объявляет — FString ReferenceName;
2026 Вызывает ReferenceString.Split(TEXT("."), &ReferenceType, &ReferenceName)
2028 Объявляет — TSharedPtr<IDatasmithElement> AssociatedElement;
2029 Если (ReferenceType == TEXT("Actor"))
2031   Объявляет — TSharedPtr<IDatasmithActorElement> * Actor = Actors.Find(ReferenceName);
2032   Если (Actor != nullptr)
2034     Записывает в AssociatedElement значение *Actor
2036   Иначе
2038     Вызывает UE_LOGF(LogDatasmith, Warning, "Missing actor referenced in metadata %ls", *ReferenceName)
2041 Иначе
2041   Если (ReferenceType == TEXT("Texture"))
2043     Объявляет — int32 NumElements = InScene->GetTexturesCount();
2044     Цикл — for (int32 i = 0; i < NumElements; ++i)
2046       Объявляет — const TSharedPtr<IDatasmithElement>& CurrentElement = InScene->GetTexture(i);
2047       Если (FCString::Strcmp(CurrentElement->GetName(), *ReferenceName) == 0)
2049         Записывает в AssociatedElement значение CurrentElement
2050         Выходит из ближайшего цикла или switch — break;
2054   Иначе
2054     Если (ReferenceType == TEXT("Material"))
2056       Объявляет — int32 NumElements = InScene->GetMaterialsCount();
2057       Цикл — for (int32 i = 0; i < NumElements; ++i)
2059         Объявляет — const TSharedPtr<IDatasmithElement>& CurrentElement = InScene->GetMaterial(i);
2060         Если (FCString::Strcmp(CurrentElement->GetName(), *ReferenceName) == 0)
2062           Записывает в AssociatedElement значение CurrentElement
2063           Выходит из ближайшего цикла или switch — break;
2067     Иначе
2067       Если (ReferenceType == TEXT("StaticMesh"))
2069         Объявляет — int32 NumElements = InScene->GetMeshesCount();
2070         Цикл — for (int32 i = 0; i < NumElements; ++i)
2072           Объявляет — const TSharedPtr<IDatasmithElement>& CurrentElement = InScene->GetMesh(i);
2073           Если (FCString::Strcmp(CurrentElement->GetName(), *ReferenceName) == 0)
2075             Записывает в AssociatedElement значение CurrentElement
2076             Выходит из ближайшего цикла или switch — break;
2080       Иначе
2082         Вызывает ensure(false)
2085 Вызывает OutElement->SetAssociatedElement(AssociatedElement)
```

<a id="sym-1279156"></a>

## FDatasmithSceneXmlReader::ParseMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 2089 · function

```
void FDatasmithSceneXmlReader::ParseMetaData(FXmlNode * InNode,TSharedPtr<IDatasmithMetaDataElement> & OutElement,const TSharedRef<IDatasmithScene> & InScene,TMap<FString,TSharedPtr<IDatasmithActorElement>> & Actors) const
```

AST · строки 2089–2097

```
2091 Вызывает ParseElement( InNode, OutElement.ToSharedRef() )
2093 Вызывает ParseKeyValueProperties(InNode, *OutElement)
2095 Объявляет — FString ReferenceString = InNode->GetAttribute(DATASMITH_REFERENCENAME);
2096 Вызывает MetaDataElementUtils::FinalizeMetaData(InScene, OutElement, ReferenceString, Actors )
```

<a id="sym-1279157"></a>

## FDatasmithSceneXmlReader::ParseLandscape

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 2099 · function

```
void FDatasmithSceneXmlReader::ParseLandscape(FXmlNode * InNode,TSharedRef<IDatasmithLandscapeElement> & OutElement) const
```

AST · строки 2099–2114

```
2101 Вызывает ParseElement( InNode, OutElement )
2103 Перебор — for ( const FXmlNode* ChildNode : InNode->GetChildrenNodes() )
2105   Если ( ChildNode->GetTag() == DATASMITH_HEIGHTMAPNAME )
2107     Вызывает OutElement->SetHeightmap( *ChildNode->GetAttribute( TEXT("value") ) )
2109   Иначе
2109     Если ( ChildNode->GetTag() == DATASMITH_MATERIAL )
2111       Вызывает OutElement->SetMaterial( *ChildNode->GetAttribute( DATASMITH_PATHNAME ) )
```

<a id="sym-1279158"></a>

## FDatasmithSceneXmlReader::ParseKeyValueProperties

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 2117 · function

```
void FDatasmithSceneXmlReader::ParseKeyValueProperties(const FXmlNode * InNode,ElementType & OutElement) const
```

AST · строки 2117–2147

```
2119 Перебор — for ( const FXmlNode* PropNode : InNode->GetChildrenNodes() )
2121   Объявляет — bool bAddProperty = false;
2122   Объявляет — const FString& PropertyName = PropNode->GetAttribute( TEXT("name") );
2123   Объявляет — TSharedPtr< IDatasmithKeyValueProperty > KeyValueProperty = OutElement.GetPropertyByName( *PropertyName );
2124   Если (!KeyValueProperty.IsValid())
2126     Записывает в KeyValueProperty значение FDatasmithSceneFactory::CreateKeyValueProperty( *PropertyName )
2127     Записывает в bAddProperty значение true
2130   Объявляет — TArrayView< const TCHAR* > EnumStrings( KeyValuePropertyTypeStrings );
2131   Объявляет — int32 IndexOfEnumValue = EnumStrings.IndexOfByPredicate( [ TypeString = PropNode->GetAttribute(TEXT("type")) ]( const TCHAR* Value ) { return TypeString == Value; } );
2136   Если ( IndexOfEnumValue != INDEX_NONE )
2138     Вызывает KeyValueProperty->SetPropertyType( (EDatasmithKeyValuePropertyType)IndexOfEnumValue )
2140     Вызывает KeyValueProperty->SetValue( *PropNode->GetAttribute(TEXT("val")) )
2141     Если (bAddProperty)
2143       Вызывает OutElement.AddProperty( KeyValueProperty )
```

<a id="sym-1279159"></a>

## FDatasmithSceneXmlReader::ParseKeyValueProperties::__anonb6ccb4690902

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlReader.cpp, строка 2132 · function

```
FDatasmithSceneXmlReader::ParseKeyValueProperties::__anonb6ccb4690902( const TCHAR* Value )
```

Лямбда AST · строки 2132–2134

```
2131 Захват лямбды — [ TypeString = PropNode->GetAttribute(TEXT("type")) ]
2133 Возвращает TypeString == Value
```

<a id="sym-1279160"></a>

## FDatasmithSceneXmlWriterImpl::GetLabelAndLayer

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 19 · prototype

```
FString FDatasmithSceneXmlWriterImpl::GetLabelAndLayer(const TSharedPtr<IDatasmithActorElement> & ActorElement)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279225)

<a id="sym-1279161"></a>

## FDatasmithSceneXmlWriterImpl::WriteTransform

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 21 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteTransform(const TSharedPtr<IDatasmithActorElement> & ActorElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279233)

<a id="sym-1279162"></a>

## FDatasmithSceneXmlWriterImpl::WriteTransform

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 22 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteTransform(const FTransform & Transform,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279234)

<a id="sym-1279163"></a>

## FDatasmithSceneXmlWriterImpl::QuatToHexString

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 23 · prototype

```
FString FDatasmithSceneXmlWriterImpl::QuatToHexString(FQuat Value)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279235)

<a id="sym-1279164"></a>

## FDatasmithSceneXmlWriterImpl::AppendIndent

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 25 · prototype

```
void FDatasmithSceneXmlWriterImpl::AppendIndent(FString & XmlString,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279226)

<a id="sym-1279165"></a>

## FDatasmithSceneXmlWriterImpl::WriteIndent

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 26 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteIndent(FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279227)

<a id="sym-1279166"></a>

## FDatasmithSceneXmlWriterImpl::WriteBool

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 27 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteBool(FArchive & Archive,int32 Indent,const TCHAR * Prefix,bool bValue)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279228)

<a id="sym-1279167"></a>

## FDatasmithSceneXmlWriterImpl::WriteRGB

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 28 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteRGB(FArchive & Archive,int32 Indent,const TCHAR * Prefix,FLinearColor Color)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279229)

<a id="sym-1279168"></a>

## FDatasmithSceneXmlWriterImpl::WriteValue

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 29 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteValue(FArchive & Archive,int32 Indent,const TCHAR * Prefix,float Value,bool bForceWriteAlways=false,FString Desc=FString ())
```

[Разбор связанной реализации](symbols-1280.md#sym-1279230)

<a id="sym-1279169"></a>

## FDatasmithSceneXmlWriterImpl::WriteValue

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 30 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteValue(FArchive & Archive,int32 Indent,const TCHAR * Prefix,double Value,bool bForceWriteAlways,FString Desc=FString ())
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1279170"></a>

## FDatasmithSceneXmlWriterImpl::AppendXMLChild

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 31 · prototype

```
void FDatasmithSceneXmlWriterImpl::AppendXMLChild(FString & XmlString,int32 Indent,const TCHAR * Tag,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279231)

<a id="sym-1279171"></a>

## FDatasmithSceneXmlWriterImpl::WriteTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 33 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteTexture(FArchive & Archive,int32 Indent,const TCHAR * Prefix,const TCHAR * Name,FDatasmithTextureSampler UV)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279232)

<a id="sym-1279172"></a>

## FDatasmithSceneXmlWriterImpl::WriteMeshElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 34 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMeshElement(const TSharedPtr<IDatasmithMeshElement> & MeshElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279236)

<a id="sym-1279173"></a>

## FDatasmithSceneXmlWriterImpl::WriteClothElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 37 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlWriterImpl::WriteClothElement(const TSharedPtr<IDatasmithClothElement> & ClothElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279237)

<a id="sym-1279174"></a>

## FDatasmithSceneXmlWriterImpl::WriteLevelSequenceElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 39 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlWriterImpl::WriteLevelSequenceElement(const TSharedRef<IDatasmithLevelSequenceElement> & SequenceElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279238)

<a id="sym-1279175"></a>

## FDatasmithSceneXmlWriterImpl::WriteLevelVariantSetsElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 41 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteLevelVariantSetsElement(const TSharedRef<IDatasmithLevelVariantSetsElement> & LevelVariantSetsElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279239)

<a id="sym-1279176"></a>

## FDatasmithSceneXmlWriterImpl::WriteVariantSetElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 42 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteVariantSetElement(const TSharedRef<IDatasmithVariantSetElement> & VariantSetElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279240)

<a id="sym-1279177"></a>

## FDatasmithSceneXmlWriterImpl::WriteVariantElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 43 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteVariantElement(const TSharedRef<IDatasmithVariantElement> & VariantElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279241)

<a id="sym-1279178"></a>

## FDatasmithSceneXmlWriterImpl::WriteActorBindingElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 44 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteActorBindingElement(const TSharedRef<IDatasmithActorBindingElement> & ActorBindingElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279242)

<a id="sym-1279179"></a>

## FDatasmithSceneXmlWriterImpl::WritePropertyCaptureElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 45 · prototype

```
void FDatasmithSceneXmlWriterImpl::WritePropertyCaptureElement(const TSharedRef<IDatasmithPropertyCaptureElement> & PropertyCaptureElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279243)

<a id="sym-1279180"></a>

## FDatasmithSceneXmlWriterImpl::WriteObjectPropertyCaptureElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 46 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteObjectPropertyCaptureElement(const TSharedRef<IDatasmithObjectPropertyCaptureElement> & PropertyCaptureElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279244)

<a id="sym-1279181"></a>

## FDatasmithSceneXmlWriterImpl::WriteActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 48 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteActorElement(const TSharedPtr<IDatasmithActorElement> & ActorElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279245)

<a id="sym-1279182"></a>

## FDatasmithSceneXmlWriterImpl::WriteBaseActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 49 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteBaseActorElement(const TSharedPtr<IDatasmithActorElement> & ActorElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279246)

<a id="sym-1279183"></a>

## FDatasmithSceneXmlWriterImpl::WriteActorTags

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 50 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteActorTags(const TSharedPtr<IDatasmithActorElement> & ActorElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279247)

<a id="sym-1279184"></a>

## FDatasmithSceneXmlWriterImpl::WriteActorChildren

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 51 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteActorChildren(const TSharedPtr<IDatasmithActorElement> & ActorElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279248)

<a id="sym-1279185"></a>

## FDatasmithSceneXmlWriterImpl::WriteMeshActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 52 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMeshActorElement(const TSharedPtr<IDatasmithMeshActorElement> & MeshActorElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279249)

<a id="sym-1279186"></a>

## FDatasmithSceneXmlWriterImpl::WriteClothActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 55 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlWriterImpl::WriteClothActorElement(const TSharedPtr<IDatasmithClothActorElement> & ClothActorElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279250)

<a id="sym-1279187"></a>

## FDatasmithSceneXmlWriterImpl::WriteBeginOfMeshActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 59 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlWriterImpl::WriteBeginOfMeshActorElement(const TSharedPtr<IDatasmithMeshActorElement> & MeshActorElement,const FString & ElementTypeString,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279251)

Комментарий исходника

```
Write the start of the actor element (Open the xml element and add the essential child elements for the mesh actor)
```

<a id="sym-1279188"></a>

## FDatasmithSceneXmlWriterImpl::WriteEndOfMeshActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 61 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteEndOfMeshActorElement(const FString & ElementTypeString,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279252)

Комментарий исходника

```
Write the end of an actor element (Close the xml element)
```

<a id="sym-1279189"></a>

## FDatasmithSceneXmlWriterImpl::WriteHierarchicalInstancedMeshElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 63 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteHierarchicalInstancedMeshElement(const TSharedPtr<IDatasmithHierarchicalInstancedStaticMeshActorElement> & HierarchicalInstancedMeshElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279253)

<a id="sym-1279190"></a>

## FDatasmithSceneXmlWriterImpl::WriteCustomActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 64 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteCustomActorElement(const TSharedPtr<IDatasmithCustomActorElement> & CustomActorElement,FArchive & Archive,int32 Indent,const TCHAR * =DATASMITH_CUSTOMACTORNAME)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279254)

<a id="sym-1279191"></a>

## FDatasmithSceneXmlWriterImpl::WriteLandscapeActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 65 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteLandscapeActorElement(const TSharedPtr<IDatasmithLandscapeElement> & LandscapeActorElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279255)

<a id="sym-1279192"></a>

## FDatasmithSceneXmlWriterImpl::WriteMetaDataElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 67 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMetaDataElement(const TSharedPtr<IDatasmithMetaDataElement> & MetaDataElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279284)

<a id="sym-1279193"></a>

## FDatasmithSceneXmlWriterImpl::WriteLightActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 69 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteLightActorElement(const TSharedPtr<IDatasmithLightActorElement> & LightActorElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279256)

<a id="sym-1279194"></a>

## FDatasmithSceneXmlWriterImpl::WriteSpotLightElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 70 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteSpotLightElement(const TSharedRef<IDatasmithSpotLightElement> & SpotLightElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279259)

<a id="sym-1279195"></a>

## FDatasmithSceneXmlWriterImpl::WritePointLightElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 71 · prototype

```
void FDatasmithSceneXmlWriterImpl::WritePointLightElement(const TSharedRef<IDatasmithPointLightElement> & PointLightElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279258)

<a id="sym-1279196"></a>

## FDatasmithSceneXmlWriterImpl::WriteAreaLightElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 72 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteAreaLightElement(const TSharedRef<IDatasmithAreaLightElement> & AreaLightElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279260)

<a id="sym-1279197"></a>

## FDatasmithSceneXmlWriterImpl::WritePostProcessElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 74 · prototype

```
void FDatasmithSceneXmlWriterImpl::WritePostProcessElement(const TSharedPtr<IDatasmithPostProcessElement> & PostElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279261)

<a id="sym-1279198"></a>

## FDatasmithSceneXmlWriterImpl::WritePostProcessVolumeElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 75 · prototype

```
void FDatasmithSceneXmlWriterImpl::WritePostProcessVolumeElement(const TSharedPtr<IDatasmithPostProcessVolumeElement> & PostElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279262)

<a id="sym-1279199"></a>

## FDatasmithSceneXmlWriterImpl::WriteCameraActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 76 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteCameraActorElement(const TSharedPtr<IDatasmithCameraActorElement> & CameraActorElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279263)

<a id="sym-1279200"></a>

## FDatasmithSceneXmlWriterImpl::WriteShaderElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 77 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteShaderElement(const TSharedPtr<IDatasmithShaderElement> & ShaderElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279265)

<a id="sym-1279201"></a>

## FDatasmithSceneXmlWriterImpl::WriteCompTex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 78 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteCompTex(const TSharedPtr<IDatasmithCompositeTexture> & Comp,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279266)

<a id="sym-1279202"></a>

## FDatasmithSceneXmlWriterImpl::WriteEnvironmentElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 79 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteEnvironmentElement(const TSharedPtr<IDatasmithEnvironmentElement> & EnvironmentElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279264)

<a id="sym-1279203"></a>

## FDatasmithSceneXmlWriterImpl::WriteTextureElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 80 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteTextureElement(const TSharedPtr<IDatasmithTextureElement> & TextureElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279283)

<a id="sym-1279204"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 82 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialElement(TSharedPtr<IDatasmithMaterialElement> & MaterialElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279267)

<a id="sym-1279205"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialInstanceElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 83 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialInstanceElement(TSharedPtr<IDatasmithMaterialInstanceElement> & MaterialInstanceElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279268)

<a id="sym-1279206"></a>

## FDatasmithSceneXmlWriterImpl::WriteDecalMaterialElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 84 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteDecalMaterialElement(TSharedPtr<IDatasmithDecalMaterialElement> & DecalMaterialElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279269)

<a id="sym-1279207"></a>

## FDatasmithSceneXmlWriterImpl::WriteUEPbrMaterialElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 86 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteUEPbrMaterialElement(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279270)

<a id="sym-1279208"></a>

## FDatasmithSceneXmlWriterImpl::WriteUEPbrMaterialExpressions

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 87 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteUEPbrMaterialExpressions(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279271)

<a id="sym-1279209"></a>

## FDatasmithSceneXmlWriterImpl::WriteUEPbrMaterialExpressionInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 89 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteUEPbrMaterialExpressionInput(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithExpressionInput & ExpressionInput,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279272)

<a id="sym-1279210"></a>

## FDatasmithSceneXmlWriterImpl::AppendMaterialExpressionAttributes

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 91 · prototype

```
void FDatasmithSceneXmlWriterImpl::AppendMaterialExpressionAttributes(const IDatasmithMaterialExpression & Expression,FString & XmlString)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279273)

<a id="sym-1279211"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionFlattenNormal

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 92 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionFlattenNormal(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionFlattenNormal & FlattenNormal,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279274)

<a id="sym-1279212"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 93 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionTexture(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionTexture & TextureExpression,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279275)

<a id="sym-1279213"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionTextureCoordinate

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 94 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionTextureCoordinate(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionTextureCoordinate & TextureCoordinateExpression,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279276)

<a id="sym-1279214"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionBool

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 95 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionBool(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionBool & BoolExpression,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279277)

<a id="sym-1279215"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 96 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionColor(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionColor & ColorExpression,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279278)

<a id="sym-1279216"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionScalar

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 97 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionScalar(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionScalar & ScalarExpression,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279279)

<a id="sym-1279217"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionGeneric

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 98 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionGeneric(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionGeneric & GenericExpression,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279280)

<a id="sym-1279218"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionFunctionCall

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 99 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionFunctionCall(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionFunctionCall & FunctionCall,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279281)

<a id="sym-1279219"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionCustom

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 100 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionCustom(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionCustom & CustomExpression,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279282)

<a id="sym-1279220"></a>

## FDatasmithSceneXmlWriterImpl::WriteKeyValueProperties

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 103 · prototype

```
void FDatasmithSceneXmlWriterImpl::WriteKeyValueProperties(const ElementType & Element,FArchive & Archive,int32 Indent)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279285)

<a id="sym-1279221"></a>

## FDatasmithSceneXmlWriterImpl::SerializeToArchive

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 105 · function

```
void FDatasmithSceneXmlWriterImpl::SerializeToArchive(FArchive & Archive,const TCHAR * Value)
```

AST · строки 105–109

```
107 Объявляет — FTCHARToUTF8 UTF8String( Value );
108 Вызывает Archive.Serialize( (ANSICHAR*)UTF8String.Get(), UTF8String.Length() )
```

<a id="sym-1279222"></a>

## FDatasmithSceneXmlWriterImpl::SerializeToArchive

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 111 · function

```
void FDatasmithSceneXmlWriterImpl::SerializeToArchive(FArchive & Archive,const FString & Value)
```

Передаёт управление SerializeToArchive с аргументами  Archive, *Value . Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает SerializeToArchive( Archive, *Value )
```

<a id="sym-1279223"></a>

## FDatasmithSceneXmlWriterImpl::SanitizeXMLText

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 116 · prototype

```
FString FDatasmithSceneXmlWriterImpl::SanitizeXMLText(FString InString)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279286)

<a id="sym-1279224"></a>

## FDatasmithSceneXmlWriterImpl::CompModeToText

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 117 · prototype

```
FString FDatasmithSceneXmlWriterImpl::CompModeToText(EDatasmithCompMode Mode)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279287)

<a id="sym-1279225"></a>

## FDatasmithSceneXmlWriterImpl::GetLabelAndLayer

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 120 · function

```
FString FDatasmithSceneXmlWriterImpl::GetLabelAndLayer(const TSharedPtr<IDatasmithActorElement> & ActorElement)
```

AST · строки 120–155

```
122 Объявляет — FString LabelAndLayer;
124 Если (!FString(ActorElement->GetLabel()).IsEmpty())
126   Обновляет LabelAndLayer операцией += с TEXT(" label=\"") + SanitizeXMLText(ActorElement->GetLabel()) + TEXT("\"")
129 Если (!FString(ActorElement->GetLayer()).IsEmpty())
131   Обновляет LabelAndLayer операцией += с TEXT(" layer=\"") + SanitizeXMLText(ActorElement->GetLayer()) + TEXT("\"")
134 Если (!ActorElement->GetVisibility())
136   Обновляет LabelAndLayer операцией += с TEXT(" visible=\"false\"")
139 Если (!ActorElement->GetCastShadow())
141   Обновляет LabelAndLayer операцией += с TEXT(" castshadow=\"false\"")
144 Если (ActorElement->IsAComponent())
146   Обновляет LabelAndLayer операцией += с TEXT(" component=\"true\"")
149 Вызывает ensure((int32)ActorElement->GetMobility() < UE_ARRAY_COUNT(DatasmithActorMobilityTypeStrings))
150 Объявляет — FString MobilityString = DatasmithActorMobilityTypeStrings[(int32)ActorElement->GetMobility()];
152 Обновляет LabelAndLayer операцией += с TEXT(" mobility=\"") + MobilityString + TEXT("\"")
154 Возвращает LabelAndLayer
```

<a id="sym-1279226"></a>

## FDatasmithSceneXmlWriterImpl::AppendIndent

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 157 · function

```
void FDatasmithSceneXmlWriterImpl::AppendIndent(FString & XmlString,int32 Indent)
```

AST · строки 157–163

```
159 Цикл — for (int32 i = 0; i < Indent; i++)
161   Обновляет XmlString операцией += с TEXT("\t")
```

<a id="sym-1279227"></a>

## FDatasmithSceneXmlWriterImpl::WriteIndent

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 165 · function

```
void FDatasmithSceneXmlWriterImpl::WriteIndent(FArchive & Archive,int32 Indent)
```

AST · строки 165–170

```
167 Объявляет — FString XmlString;
168 Вызывает AppendIndent( XmlString, Indent )
169 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279228"></a>

## FDatasmithSceneXmlWriterImpl::WriteBool

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 172 · function

```
void FDatasmithSceneXmlWriterImpl::WriteBool(FArchive & Archive,int32 Indent,const TCHAR * Prefix,bool bValue)
```

AST · строки 172–179

```
174 Вызывает WriteIndent(Archive, Indent)
176 Объявляет — FString XmlString = TEXT("<") + FString(Prefix) + FString::Printf( TEXT(" enabled=\"%u\"/>"), bValue ? 1 : 0 ) + LINE_TERMINATOR;
178 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279229"></a>

## FDatasmithSceneXmlWriterImpl::WriteRGB

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 181 · function

```
void FDatasmithSceneXmlWriterImpl::WriteRGB(FArchive & Archive,int32 Indent,const TCHAR * Prefix,FLinearColor Color)
```

AST · строки 181–210

```
183 Если (Color.R >= 0.f || Color.G >= 0.f || Color.B >= 0.f)
185   Вызывает WriteIndent(Archive, Indent)
186   Записывает в Color.R значение FMath::Pow(Color.R, 2.2f)
187   Записывает в Color.G значение FMath::Pow(Color.G, 2.2f)
188   Записывает в Color.B значение FMath::Pow(Color.B, 2.2f)
190   Если (Color.R > 0.0f && Color.R < 0.001f)
192     Записывает в Color.R значение 0.001f
195   Если (Color.G > 0.0f && Color.G < 0.001f)
197     Записывает в Color.G значение 0.001f
200   Если (Color.B > 0.0f && Color.B < 0.001f)
202     Записывает в Color.B значение 0.001f
205   Объявляет — FString XmlString = TEXT("<") + FString(Prefix) + TEXT(" R=\"") + FString::SanitizeFloat( Color.R ) + TEXT("\" G=\"") + FString::SanitizeFloat( Color.G ) + TEXT("\" B=\"") + FString::SanitizeFloat( Color.B ) + TEXT("\"/>") + LINE_TERMINATOR;
208   Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279230"></a>

## FDatasmithSceneXmlWriterImpl::WriteValue

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 212 · function

```
void FDatasmithSceneXmlWriterImpl::WriteValue(FArchive & Archive,int32 Indent,const TCHAR * Prefix,float Value,bool bForceWriteAlways,FString Desc)
```

AST · строки 212–228

```
214 Если (Value != 0 || bForceWriteAlways == true)
216   Вызывает WriteIndent(Archive, Indent)
218   Объявляет — FString XmlString = TEXT("<") + FString(Prefix) + TEXT(" value=\"") + FString::SanitizeFloat( Value );
220   Если ( !Desc.IsEmpty() )
222     Обновляет XmlString операцией += с TEXT("\" desc=\"") + Desc
225   Обновляет XmlString операцией += с FString( "\"/>" ) + LINE_TERMINATOR
226   Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279231"></a>

## FDatasmithSceneXmlWriterImpl::AppendXMLChild

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 230 · function

```
void FDatasmithSceneXmlWriterImpl::AppendXMLChild(FString & XmlString,int32 Indent,const TCHAR * Tag,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 230–235

```
232 Вызывает AppendIndent(XmlString, Indent)
233 Обновляет XmlString операцией += с FString::Printf( TEXT("<%s %s=\"%s\""), Tag, AttributeName, AttributeValue )
234 Обновляет XmlString операцией += с FString( "/>" ) + LINE_TERMINATOR
```

<a id="sym-1279232"></a>

## FDatasmithSceneXmlWriterImpl::WriteTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 237 · function

```
void FDatasmithSceneXmlWriterImpl::WriteTexture(FArchive & Archive,int32 Indent,const TCHAR * Prefix,const TCHAR * Name,FDatasmithTextureSampler UV)
```

AST · строки 237–265

```
239 Вызывает WriteIndent(Archive, Indent)
241 Объявляет — FString BaseName(Name);
242 Если ( !BaseName.EndsWith( TEXT("_Tex") ) && !BaseName.EndsWith( TEXT("_Norm") ) )
244   Обновляет BaseName операцией += с TEXT("_Tex")
247 Объявляет — FString XmlString = TEXT("<") + FString(Prefix) + TEXT(" tex=\"") + SanitizeXMLText( FDatasmithUtils::SanitizeFileName( *BaseName ) ) + FString( "\" " );
248 Вызывает SerializeToArchive( Archive, XmlString )
250 Записывает в XmlString значение TEXT("coordinate=\"") + FString::FromInt( UV.CoordinateIndex ) + TEXT("\" ")
251 Обновляет XmlString операцией += с TEXT("sx=\"") + FString::SanitizeFloat( UV.ScaleX ) + TEXT("\" ")
252 Обновляет XmlString операцией += с TEXT("sy=\"") + FString::SanitizeFloat( UV.ScaleY ) + TEXT("\" ")
253 Обновляет XmlString операцией += с TEXT("ox=\"") + FString::SanitizeFloat( UV.OffsetX ) + TEXT("\" ")
254 Обновляет XmlString операцией += с TEXT("oy=\"") + FString::SanitizeFloat( UV.OffsetY ) + TEXT("\" ")
255 Обновляет XmlString операцией += с TEXT("mx=\"") + FString::FromInt( UV.MirrorX ) + TEXT("\" ")
256 Обновляет XmlString операцией += с TEXT("my=\"") + FString::FromInt( UV.MirrorY ) + TEXT("\" ")
257 Обновляет XmlString операцией += с TEXT("rot=\"") + FString::SanitizeFloat( UV.Rotation ) + TEXT("\" ")
258 Обновляет XmlString операцией += с TEXT("mul=\"") + FString::SanitizeFloat( UV.Multiplier ) + TEXT("\" ")
259 Обновляет XmlString операцией += с TEXT("channel=\"") + FString::FromInt( UV.OutputChannel ) + TEXT("\" ")
260 Обновляет XmlString операцией += с FString::Printf( TEXT("inv=\"%u\" "), UV.bInvert ? 1 : 0 )
261 Обновляет XmlString операцией += с FString::Printf(TEXT("cropped=\"%u\""), UV.bCroppedTexture ? 1 : 0)
262 Обновляет XmlString операцией += с FString( "/>" ) + LINE_TERMINATOR
264 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279233"></a>

## FDatasmithSceneXmlWriterImpl::WriteTransform

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 267 · function

```
void FDatasmithSceneXmlWriterImpl::WriteTransform(const TSharedPtr<IDatasmithActorElement> & ActorElement,FArchive & Archive,int32 Indent)
```

AST · строки 267–288

```
269 Вызывает WriteIndent(Archive, Indent)
271 Объявляет — FString XmlString = FString( "<Transform " ) + TEXT("tx=\"") + FString::SanitizeFloat( ActorElement->GetTranslation().X ) + TEXT("\" ty=\"") + FString::SanitizeFloat( ActorElement->GetTranslation().Y ) + TEXT("\" tz=\"") + FString::SanitizeFloat( ActorElement->GetTranslation().Z ) + TEXT("\" ");
276 Обновляет XmlString операцией += с TEXT("sx=\"") + FString::SanitizeFloat( ActorElement->GetScale().X ) + TEXT("\" sy=\"") + FString::SanitizeFloat( ActorElement->GetScale().Y ) + TEXT("\" sz=\"") + FString::SanitizeFloat( ActorElement->GetScale().Z ) + TEXT("\" ")
280 Обновляет XmlString операцией += с TEXT("qx=\"") + FString::SanitizeFloat(ActorElement->GetRotation().X) + TEXT("\" qy=\"") + FString::SanitizeFloat(ActorElement->GetRotation().Y) + TEXT("\" qz=\"") + FString::SanitizeFloat(ActorElement->GetRotation().Z) + TEXT("\" qw=\"") + FString::SanitizeFloat(ActorElement->GetRotation().W) + TEXT("\" ")
285 Обновляет XmlString операцией += с QuatToHexString(ActorElement->GetRotation()) + TEXT("/>") + LINE_TERMINATOR
287 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279234"></a>

## FDatasmithSceneXmlWriterImpl::WriteTransform

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 290 · function

```
void FDatasmithSceneXmlWriterImpl::WriteTransform(const FTransform & Transform,FArchive & Archive,int32 Indent)
```

AST · строки 290–317

```
292 Вызывает WriteIndent(Archive, Indent)
294 Объявляет — FVector Location = Transform.GetLocation();
296 Объявляет — FString XmlString = FString("<Transform ") + TEXT("tx=\"") + FString::SanitizeFloat(Location.X) + TEXT("\" ty=\"") + FString::SanitizeFloat(Location.Y) + TEXT("\" tz=\"") + FString::SanitizeFloat(Location.Z) + TEXT("\" ");
301 Объявляет — FVector Scale = Transform.GetScale3D();
303 Обновляет XmlString операцией += с TEXT("sx=\"") + FString::SanitizeFloat(Scale.X) + TEXT("\" sy=\"") + FString::SanitizeFloat(Scale.Y) + TEXT("\" sz=\"") + FString::SanitizeFloat(Scale.Z) + TEXT("\" ")
307 Объявляет — FQuat Quaternion = Transform.GetRotation();
309 Обновляет XmlString операцией += с TEXT("qx=\"") + FString::SanitizeFloat(Quaternion.X) + TEXT("\" qy=\"") + FString::SanitizeFloat(Quaternion.Y) + TEXT("\" qz=\"") + FString::SanitizeFloat(Quaternion.Z) + TEXT("\" qw=\"") + FString::SanitizeFloat(Quaternion.W) + TEXT("\" ")
314 Обновляет XmlString операцией += с QuatToHexString(Quaternion) + TEXT("/>") + LINE_TERMINATOR
316 Вызывает SerializeToArchive(Archive, XmlString)
```

<a id="sym-1279235"></a>

## FDatasmithSceneXmlWriterImpl::QuatToHexString

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 319 · function

```
FString FDatasmithSceneXmlWriterImpl::QuatToHexString(FQuat Value)
```

AST · строки 319–324

```
321 Объявляет — double Tmp[4] = {Value.X, Value.Y, Value.Z, Value.W};
322 Объявляет — FString Result = TEXT("qhex64=\"") + FString::FromHexBlob((uint8*)Tmp, sizeof(Tmp)) + TEXT("\"");
323 Возвращает Result
```

<a id="sym-1279236"></a>

## FDatasmithSceneXmlWriterImpl::WriteMeshElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 326 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMeshElement(const TSharedPtr<IDatasmithMeshElement> & MeshElement,FArchive & Archive,int32 Indent)
```

AST · строки 326–372

```
328 Вызывает WriteIndent(Archive, Indent)
330 Объявляет — FString XmlString = TEXT("<") + FString(DATASMITH_STATICMESHNAME) + TEXT(" name=\"") + SanitizeXMLText( MeshElement->GetName() ) + TEXT("\"");
331 Обновляет XmlString операцией += с TEXT(" label=\"") + SanitizeXMLText( MeshElement->GetLabel() ) + TEXT("\"")
332 Обновляет XmlString операцией += с FString( ">" ) + LINE_TERMINATOR
333 Вызывает SerializeToArchive(Archive, XmlString)
335 Вызывает WriteIndent(Archive, Indent + 1)
336 Записывает в XmlString значение TEXT("<file path=\"") + SanitizeXMLText(MeshElement->GetFile()) + TEXT("\"/>") + LINE_TERMINATOR
337 Вызывает SerializeToArchive(Archive, XmlString)
339 Если (MeshElement->GetArea() > 0)
341   Вызывает WriteIndent(Archive, Indent+1)
342   Записывает в XmlString значение FString("<Size ") + TEXT("a=\"") + FString::SanitizeFloat(MeshElement->GetArea()) + TEXT("\" x=\"") + FString::SanitizeFloat(MeshElement->GetWidth()) + TEXT("\" y=\"") + FString::SanitizeFloat(MeshElement->GetDepth()) + TEXT("\" z=\"") + FString::SanitizeFloat(MeshElement->GetHeight()) + TEXT("\"/>") + LINE_TERMINATOR
347   Вызывает SerializeToArchive(Archive, XmlString)
350 Вызывает WriteIndent(Archive, Indent + 1)
351 Записывает в XmlString значение TEXT("<") + FString(DATASMITH_LIGHTMAPCOORDINATEINDEX) + TEXT(" value=\"") + FString::FromInt(MeshElement->GetLightmapCoordinateIndex()) + TEXT("\"/>") + LINE_TERMINATOR
352 Вызывает SerializeToArchive(Archive, XmlString)
354 Вызывает WriteIndent(Archive, Indent + 1)
355 Записывает в XmlString значение TEXT("<") + FString(DATASMITH_LIGHTMAPUVSOURCE) + TEXT(" value=\"") + FString::FromInt( MeshElement->GetLightmapSourceUV() ) + TEXT("\"/>") + LINE_TERMINATOR
356 Вызывает SerializeToArchive(Archive, XmlString)
358 Вызывает WriteIndent(Archive, Indent + 1)
359 Записывает в XmlString значение TEXT("<") + FString(DATASMITH_HASH) + TEXT(" value=\"") + LexToString(MeshElement->GetFileHash()) + TEXT("\"/>") + LINE_TERMINATOR
360 Вызывает SerializeToArchive(Archive, XmlString)
362 Цикл — for (int i = 0; i < MeshElement->GetMaterialSlotCount(); ++i)
364   Вызывает WriteIndent(Archive, Indent + 1)
365   Записывает в XmlString значение TEXT("<") + FString(DATASMITH_MATERIAL) + FString::Printf(TEXT(" id=\"%d\" name=\""), MeshElement->GetMaterialSlotAt(i)->GetId()) + SanitizeXMLText(FDatasmithUtils::SanitizeFileName(MeshElement->GetMaterialSlotAt(i)->GetName())) + TEXT("\"/>") + LINE_TERMINATOR
366   Вызывает SerializeToArchive(Archive, XmlString)
369 Вызывает WriteIndent(Archive, Indent)
370 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_STATICMESHNAME) + TEXT(">") + LINE_TERMINATOR
371 Вызывает SerializeToArchive(Archive, XmlString)
```

<a id="sym-1279237"></a>

## FDatasmithSceneXmlWriterImpl::WriteClothElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 375 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlWriterImpl::WriteClothElement(const TSharedPtr<IDatasmithClothElement> & Element,FArchive & Archive,int32 Indent)
```

AST с фрагментами · строки 375–389

```
377 Вызывает WriteIndent(Archive, Indent)
378 Объявляет — FString XmlString = TEXT("<") DATASMITH_CLOTH;
379 Обновляет XmlString операцией += с TEXT(" name=\"") + SanitizeXMLText( Element->GetName() ) + TEXT("\"")
380 Обновляет XmlString операцией += с TEXT(" label=\"") + SanitizeXMLText( Element->GetLabel() ) + TEXT("\"")
381 Обновляет XmlString операцией += TEXT(">") с LINE_TERMINATOR
382 Вызывает SerializeToArchive(Archive, XmlString)
384 Вызывает WriteIndent(Archive, Indent + 1)
385 Вызывает SerializeToArchive(Archive, TEXT("<file path=\"") + SanitizeXMLText(Element->GetFile()) + TEXT("\"/>") LINE_TERMINATOR)
387 Вызывает WriteIndent(Archive, Indent)
388 Вызывает SerializeToArchive(Archive, TEXT("</") DATASMITH_CLOTH TEXT(">") LINE_TERMINATOR)
```

<a id="sym-1279238"></a>

## FDatasmithSceneXmlWriterImpl::WriteLevelSequenceElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 392 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlWriterImpl::WriteLevelSequenceElement(const TSharedRef<IDatasmithLevelSequenceElement> & SequenceElement,FArchive & Archive,int32 Indent)
```

AST · строки 392–415

```
394 Вызывает WriteIndent(Archive, Indent)
396 Объявляет — FString XmlString = TEXT("<") + FString(DATASMITH_LEVELSEQUENCENAME) + TEXT(" name=\"") + SanitizeXMLText( SequenceElement->GetName() ) + TEXT("\"");
397 Обновляет XmlString операцией += с FString( ">" ) + LINE_TERMINATOR
399 Вызывает SerializeToArchive(Archive, XmlString)
401 Вызывает WriteIndent(Archive, Indent + 1)
403 Записывает в XmlString значение TEXT("<file path=\"") + SanitizeXMLText(SequenceElement->GetFile()) + TEXT("\"/>") + LINE_TERMINATOR
404 Вызывает SerializeToArchive(Archive, XmlString)
406 Вызывает WriteIndent(Archive, Indent + 1)
408 Записывает в XmlString значение TEXT("<") + FString(DATASMITH_HASH) + TEXT(" value=\"") + LexToString(SequenceElement->GetFileHash()) + TEXT("\"/>") + LINE_TERMINATOR
409 Вызывает SerializeToArchive(Archive, XmlString)
411 Вызывает WriteIndent(Archive, Indent)
413 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_LEVELSEQUENCENAME) + TEXT(">") + LINE_TERMINATOR
414 Вызывает SerializeToArchive(Archive, XmlString)
```

<a id="sym-1279239"></a>

## FDatasmithSceneXmlWriterImpl::WriteLevelVariantSetsElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 417 · function

```
void FDatasmithSceneXmlWriterImpl::WriteLevelVariantSetsElement(const TSharedRef<IDatasmithLevelVariantSetsElement> & LevelVariantSetsElement,FArchive & Archive,int32 Indent)
```

AST · строки 417–439

```
419 Вызывает WriteIndent( Archive, Indent )
421 Объявляет — FString XmlString = TEXT( "<" ) + FString( DATASMITH_LEVELVARIANTSETSNAME ) + TEXT( " name=\"" ) + SanitizeXMLText( LevelVariantSetsElement->GetName() ) + TEXT( "\"" );
422 Обновляет XmlString операцией += с FString( ">" ) + LINE_TERMINATOR
424 Вызывает SerializeToArchive( Archive, XmlString )
426 Цикл — for ( int32 VariantSetIndex = 0; VariantSetIndex < LevelVariantSetsElement->GetVariantSetsCount(); ++VariantSetIndex )
428   Объявляет — TSharedPtr<IDatasmithVariantSetElement> VariantSetElement = LevelVariantSetsElement->GetVariantSet( VariantSetIndex );
429   Если ( VariantSetElement.IsValid() )
431     Вызывает WriteVariantSetElement(VariantSetElement.ToSharedRef(), Archive, Indent + 1)
435 Вызывает WriteIndent( Archive, Indent )
437 Записывает в XmlString значение TEXT( "</" ) + FString( DATASMITH_LEVELVARIANTSETSNAME ) + TEXT( ">" ) + LINE_TERMINATOR
438 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279240"></a>

## FDatasmithSceneXmlWriterImpl::WriteVariantSetElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 441 · function

```
void FDatasmithSceneXmlWriterImpl::WriteVariantSetElement(const TSharedRef<IDatasmithVariantSetElement> & VariantSetElement,FArchive & Archive,int32 Indent)
```

AST · строки 441–463

```
443 Вызывает WriteIndent( Archive, Indent )
445 Объявляет — FString XmlString = TEXT( "<" ) + FString( DATASMITH_VARIANTSETNAME ) + TEXT( " name=\"" ) + SanitizeXMLText( VariantSetElement->GetName() ) + TEXT( "\"" );
446 Обновляет XmlString операцией += с FString( ">" ) + LINE_TERMINATOR
448 Вызывает SerializeToArchive( Archive, XmlString )
450 Цикл — for ( int32 VariantIndex = 0; VariantIndex < VariantSetElement->GetVariantsCount(); ++VariantIndex )
452   Объявляет — TSharedPtr<IDatasmithVariantElement> VariantElement = VariantSetElement->GetVariant( VariantIndex );
453   Если ( VariantElement.IsValid() )
455     Вызывает WriteVariantElement( VariantElement.ToSharedRef(), Archive, Indent + 1 )
459 Вызывает WriteIndent( Archive, Indent )
461 Записывает в XmlString значение TEXT( "</" ) + FString( DATASMITH_VARIANTSETNAME ) + TEXT( ">" ) + LINE_TERMINATOR
462 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279241"></a>

## FDatasmithSceneXmlWriterImpl::WriteVariantElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 465 · function

```
void FDatasmithSceneXmlWriterImpl::WriteVariantElement(const TSharedRef<IDatasmithVariantElement> & VariantElement,FArchive & Archive,int32 Indent)
```

AST · строки 465–487

```
467 Вызывает WriteIndent( Archive, Indent )
469 Объявляет — FString XmlString = TEXT( "<" ) + FString( DATASMITH_VARIANTNAME ) + TEXT( " name=\"" ) + SanitizeXMLText( VariantElement->GetName() ) + TEXT( "\"" );
470 Обновляет XmlString операцией += с FString( ">" ) + LINE_TERMINATOR
472 Вызывает SerializeToArchive( Archive, XmlString )
474 Цикл — for ( int32 BindingIndex = 0; BindingIndex < VariantElement->GetActorBindingsCount(); ++BindingIndex )
476   Объявляет — TSharedPtr<IDatasmithActorBindingElement> BindingElement = VariantElement->GetActorBinding( BindingIndex );
477   Если ( BindingElement.IsValid() )
479     Вызывает WriteActorBindingElement( BindingElement.ToSharedRef(), Archive, Indent + 1 )
483 Вызывает WriteIndent( Archive, Indent )
485 Записывает в XmlString значение TEXT( "</" ) + FString( DATASMITH_VARIANTNAME ) + TEXT( ">" ) + LINE_TERMINATOR
486 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279242"></a>

## FDatasmithSceneXmlWriterImpl::WriteActorBindingElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 489 · function

```
void FDatasmithSceneXmlWriterImpl::WriteActorBindingElement(const TSharedRef<IDatasmithActorBindingElement> & ActorBindingElement,FArchive & Archive,int32 Indent)
```

AST · строки 489–531

```
491 Вызывает WriteIndent( Archive, Indent )
493 Объявляет — FString ActorName;
494 Объявляет — TSharedPtr<IDatasmithActorElement> Actor = ActorBindingElement->GetActor();
495 Если ( Actor.IsValid() )
497   Записывает в ActorName значение Actor->GetName()
500 Объявляет — FString XmlString = TEXT( "<" ) + FString( DATASMITH_ACTORBINDINGNAME ) + TEXT( " actor=\"" ) + SanitizeXMLText( ActorName ) + TEXT( "\"" );
501 Обновляет XmlString операцией += с FString( ">" ) + LINE_TERMINATOR
503 Вызывает SerializeToArchive( Archive, XmlString )
505 Цикл — for ( int32 PropertyIndex = 0; PropertyIndex < ActorBindingElement->GetPropertyCapturesCount(); ++PropertyIndex )
507   Объявляет — TSharedPtr<IDatasmithBasePropertyCaptureElement> BasePropertyElement = ActorBindingElement->GetPropertyCapture( PropertyIndex );
509   Если ( BasePropertyElement->IsSubType( EDatasmithElementVariantSubType::PropertyCapture ) )
511     Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> PropertyElement = StaticCastSharedPtr< IDatasmithPropertyCaptureElement >( BasePropertyElement );
512     Если ( PropertyElement.IsValid() )
514       Вызывает WritePropertyCaptureElement( PropertyElement.ToSharedRef(), Archive, Indent + 1 )
517   Иначе
517     Если ( BasePropertyElement->IsSubType( EDatasmithElementVariantSubType::ObjectPropertyCapture ) )
519       Объявляет — TSharedPtr<IDatasmithObjectPropertyCaptureElement> ObjectPropertyElement = StaticCastSharedPtr< IDatasmithObjectPropertyCaptureElement >( BasePropertyElement );
520       Если ( ObjectPropertyElement.IsValid() )
522         Вызывает WriteObjectPropertyCaptureElement( ObjectPropertyElement.ToSharedRef(), Archive, Indent + 1 )
527 Вызывает WriteIndent( Archive, Indent )
529 Записывает в XmlString значение TEXT( "</" ) + FString( DATASMITH_ACTORBINDINGNAME ) + TEXT( ">" ) + LINE_TERMINATOR
530 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279243"></a>

## FDatasmithSceneXmlWriterImpl::WritePropertyCaptureElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 533 · function

```
void FDatasmithSceneXmlWriterImpl::WritePropertyCaptureElement(const TSharedRef<IDatasmithPropertyCaptureElement> & PropertyCaptureElement,FArchive & Archive,int32 Indent)
```

AST · строки 533–551

```
535 Вызывает WriteIndent( Archive, Indent )
537 Объявляет — const FString& PropertyPath = PropertyCaptureElement->GetPropertyPath();
538 Объявляет — FString PropertyCategory = LexToString( static_cast< uint8 >( PropertyCaptureElement->GetCategory() ) );
540 Объявляет — const TArray<uint8>& DataBytes = PropertyCaptureElement->GetRecordedData();
541 Объявляет — FString RecordedData = BytesToHex( DataBytes.GetData(), DataBytes.Num() );
543 Объявляет — FString XmlString = TEXT( "<" ) + FString( DATASMITH_PROPERTYCAPTURENAME ) + TEXT( " path=\"" ) + SanitizeXMLText( PropertyPath ) + TEXT( "\"" ) + TEXT( " category=\"" ) + SanitizeXMLText( PropertyCategory ) + TEXT( "\"" ) + TEXT( " data=\"" ) + SanitizeXMLText( RecordedData ) + TEXT( "\"" ) + TEXT( "/>" ) + LINE_TERMINATOR;
550 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279244"></a>

## FDatasmithSceneXmlWriterImpl::WriteObjectPropertyCaptureElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 553 · function

```
void FDatasmithSceneXmlWriterImpl::WriteObjectPropertyCaptureElement(const TSharedRef<IDatasmithObjectPropertyCaptureElement> & PropertyCaptureElement,FArchive & Archive,int32 Indent)
```

AST · строки 553–574

```
555 Вызывает WriteIndent( Archive, Indent )
557 Объявляет — const FString& PropertyPath = PropertyCaptureElement->GetPropertyPath();
558 Объявляет — FString PropertyCategory = LexToString( static_cast< uint8 >( PropertyCaptureElement->GetCategory() ) );
560 Объявляет — FString Object;
561 Если ( TSharedPtr<IDatasmithElement> PinnedElement = PropertyCaptureElement->GetRecordedObject().Pin() )
563   Записывает в Object значение PinnedElement->GetName()
566 Объявляет — FString XmlString = TEXT( "<" ) + FString( DATASMITH_OBJECTPROPERTYCAPTURENAME ) + TEXT( " path=\"" ) + SanitizeXMLText( PropertyPath ) + TEXT( "\"" ) + TEXT( " category=\"" ) + SanitizeXMLText( PropertyCategory ) + TEXT( "\"" ) + TEXT( " object=\"" ) + SanitizeXMLText( Object ) + TEXT( "\"" ) + TEXT( "/>" ) + LINE_TERMINATOR;
573 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279245"></a>

## FDatasmithSceneXmlWriterImpl::WriteActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 576 · function

```
void FDatasmithSceneXmlWriterImpl::WriteActorElement(const TSharedPtr<IDatasmithActorElement> & ActorElement,FArchive & Archive,int32 Indent)
```

AST с фрагментами · строки 576–620

```
578 Если (ActorElement->IsA(EDatasmithElementType::HierarchicalInstanceStaticMesh))
580   Вызывает WriteHierarchicalInstancedMeshElement(StaticCastSharedPtr< IDatasmithHierarchicalInstancedStaticMeshActorElement >(ActorElement), Archive, Indent)
582 Иначе
582   Если ( ActorElement->IsA( EDatasmithElementType::StaticMeshActor ) )
584     Вызывает WriteMeshActorElement(StaticCastSharedPtr< IDatasmithMeshActorElement >(ActorElement), Archive, Indent)
586 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS else if ( ActorElement->IsA( EDatasmithElementType::ClothActor ) ) // UE_DEPRECATED(5.5, "The experimental Cloth importer is no longer supported.")
589 Вызывает WriteClothActorElement(StaticCastSharedPtr< IDatasmithClothActorElement >(ActorElement), Archive, Indent)
591 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS else if ( ActorElement->IsA( EDatasmithElementType::Camera ) )
594 Вызывает WriteCameraActorElement(StaticCastSharedPtr< IDatasmithCameraActorElement >(ActorElement), Archive, Indent)
596 Объявляет — else if ( ActorElement->IsA( EDatasmithElementType::Light ) )
598 Вызывает WriteLightActorElement(StaticCastSharedPtr< IDatasmithLightActorElement >(ActorElement), Archive, Indent)
600 Объявляет — else if ( ActorElement->IsA( EDatasmithElementType::Decal ) )
602 Вызывает WriteCustomActorElement(StaticCastSharedPtr< IDatasmithCustomActorElement >(ActorElement), Archive, Indent, DATASMITH_DECALACTORNAME)
604 Объявляет — else if ( ActorElement->IsA( EDatasmithElementType::CustomActor ) )
606 Вызывает WriteCustomActorElement(StaticCastSharedPtr< IDatasmithCustomActorElement >(ActorElement), Archive, Indent)
608 Объявляет — else if ( ActorElement->IsA( EDatasmithElementType::Landscape ) )
610 Вызывает WriteLandscapeActorElement(StaticCastSharedPtr< IDatasmithLandscapeElement >(ActorElement), Archive, Indent)
612 Объявляет — else if ( ActorElement->IsA( EDatasmithElementType::PostProcessVolume ) )
614 Вызывает WritePostProcessVolumeElement(StaticCastSharedPtr< IDatasmithPostProcessVolumeElement >(ActorElement), Archive, Indent)
616 Операция — else { WriteBaseActorElement(ActorElement, Archive, Indent); }
```

<a id="sym-1279246"></a>

## FDatasmithSceneXmlWriterImpl::WriteBaseActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 622 · function

```
void FDatasmithSceneXmlWriterImpl::WriteBaseActorElement(const TSharedPtr<IDatasmithActorElement> & ActorElement,FArchive & Archive,int32 Indent)
```

AST · строки 622–642

```
624 Вызывает WriteIndent(Archive, Indent)
626 Объявляет — FString XmlString = TEXT("<") + FString(DATASMITH_ACTORNAME) + TEXT(" name=\"") + SanitizeXMLText(FDatasmithUtils::SanitizeFileName(ActorElement->GetName())) + TEXT("\"");
628 Обновляет XmlString операцией += с GetLabelAndLayer(ActorElement) + FString(">") + LINE_TERMINATOR
630 Вызывает SerializeToArchive(Archive, XmlString)
632 Вызывает WriteTransform(ActorElement, Archive, Indent + 1)
634 Вызывает WriteActorTags(ActorElement, Archive, Indent)
636 Вызывает WriteActorChildren(ActorElement, Archive, Indent)
638 Вызывает WriteIndent(Archive, Indent)
640 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_ACTORNAME) + TEXT(">") + LINE_TERMINATOR
641 Вызывает SerializeToArchive(Archive, XmlString)
```

<a id="sym-1279247"></a>

## FDatasmithSceneXmlWriterImpl::WriteActorTags

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 644 · function

```
void FDatasmithSceneXmlWriterImpl::WriteActorTags(const TSharedPtr<IDatasmithActorElement> & ActorElement,FArchive & Archive,int32 Indent)
```

AST · строки 644–655

```
646 Объявляет — int32 TagCount = ActorElement->GetTagsCount();
647 Объявляет — FString XmlString;
649 Цикл — for (int32 i = 0; i < TagCount; i++)
651   Вызывает WriteIndent(Archive, Indent + 1)
652   Записывает в XmlString значение FString::Printf(TEXT("<tag value=\"%s\" />"), *SanitizeXMLText(ActorElement->GetTag(i))) + LINE_TERMINATOR
653   Вызывает SerializeToArchive(Archive, XmlString)
```

<a id="sym-1279248"></a>

## FDatasmithSceneXmlWriterImpl::WriteActorChildren

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 657 · function

```
void FDatasmithSceneXmlWriterImpl::WriteActorChildren(const TSharedPtr<IDatasmithActorElement> & ActorElement,FArchive & Archive,int32 Indent)
```

AST · строки 657–688

```
659 Объявляет — FString XmlString;
660 Если (ActorElement->GetChildrenCount() > 0)
664   Если (!ActorElement->GetVisibility())
666     Записывает в XmlString значение TEXT("<children visible=\"false\">")
668   Иначе
670     Записывает в XmlString значение TEXT("<children visible=\"true\">")
672   Обновляет XmlString операцией += с LINE_TERMINATOR
674   Вызывает WriteIndent(Archive, Indent + 1)
675   Вызывает SerializeToArchive(Archive, XmlString)
677   Объявляет — int32 ChildrenCount = ActorElement->GetChildrenCount();
678   Цикл — for (int32 i = 0; i < ChildrenCount; i++)
680     Вызывает WriteActorElement(ActorElement->GetChild(i), Archive, Indent + 2)
683   Записывает в XmlString значение FString("</children>") + LINE_TERMINATOR
685   Вызывает WriteIndent(Archive, Indent + 1)
686   Вызывает SerializeToArchive(Archive, XmlString)
```

<a id="sym-1279249"></a>

## FDatasmithSceneXmlWriterImpl::WriteMeshActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 690 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMeshActorElement(const TSharedPtr<IDatasmithMeshActorElement> & MeshActorElement,FArchive & Archive,int32 Indent)
```

AST · строки 690–697

```
692 Объявляет — const FString ElementTypeString(DATASMITH_ACTORMESHNAME);
694 Вызывает WriteBeginOfMeshActorElement(MeshActorElement, ElementTypeString, Archive, Indent)
695 Вызывает WriteActorChildren(MeshActorElement, Archive, Indent)
696 Вызывает WriteEndOfMeshActorElement(ElementTypeString, Archive, Indent)
```

<a id="sym-1279250"></a>

## FDatasmithSceneXmlWriterImpl::WriteClothActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 700 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlWriterImpl::WriteClothActorElement(const TSharedPtr<IDatasmithClothActorElement> & Element,FArchive & Archive,int32 Indent)
```

AST с фрагментами · строки 700–711

```
702 Вызывает WriteIndent(Archive, Indent)
703 Вызывает SerializeToArchive(Archive, FString(TEXT("<") DATASMITH_CLOTHACTORNAME TEXT(" name=\"")) + SanitizeXMLText(Element->GetName()) + TEXT("\""))
704 Вызывает SerializeToArchive(Archive, GetLabelAndLayer(Element) + TEXT(">") LINE_TERMINATOR)
706 Вызывает WriteIndent(Archive, Indent + 1)
707 Вызывает SerializeToArchive(Archive, TEXT("<Cloth name=\"") + SanitizeXMLText(Element->GetCloth()) + TEXT("\"/>") LINE_TERMINATOR)
709 Вызывает WriteIndent(Archive, Indent)
710 Вызывает SerializeToArchive(Archive, TEXT("</") DATASMITH_CLOTHACTORNAME TEXT(">") LINE_TERMINATOR)
```

<a id="sym-1279251"></a>

## FDatasmithSceneXmlWriterImpl::WriteBeginOfMeshActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 714 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlWriterImpl::WriteBeginOfMeshActorElement(const TSharedPtr<IDatasmithMeshActorElement> & MeshActorElement,const FString & ElementTypeString,FArchive & Archive,int32 Indent)
```

AST · строки 714–752

```
716 Вызывает WriteIndent(Archive, Indent)
718 Объявляет — FString XmlString = TEXT("<") + ElementTypeString + TEXT(" name=\"") + SanitizeXMLText(FDatasmithUtils::SanitizeFileName(MeshActorElement->GetName())) + TEXT("\"");
720 Обновляет XmlString операцией += с GetLabelAndLayer(MeshActorElement)
722 Обновляет XmlString операцией += с FString(">") + LINE_TERMINATOR
724 Вызывает SerializeToArchive(Archive, XmlString)
726 Вызывает WriteIndent(Archive, Indent + 1)
728 Записывает в XmlString значение FString::Printf(TEXT("<mesh"))
730 Если (!FString(MeshActorElement->GetStaticMeshPathName()).IsEmpty())
732   Обновляет XmlString операцией += с TEXT(" name=\"") + SanitizeXMLText(MeshActorElement->GetStaticMeshPathName()) + TEXT("\"")
734 Обновляет XmlString операцией += с FString("/>") + LINE_TERMINATOR
736 Вызывает SerializeToArchive(Archive, XmlString)
738 Цикл — for (int32 i = 0; i < MeshActorElement->GetMaterialOverridesCount(); ++i)
740   Объявляет — const TSharedPtr< IDatasmithMaterialIDElement >& Material = MeshActorElement->GetMaterialOverride(i);
742   Вызывает WriteIndent(Archive, Indent + 1)
744   Записывает в XmlString значение FString::Printf(TEXT("<material id=\"%d\" name=\""), Material->GetId()) + SanitizeXMLText(FDatasmithUtils::SanitizeFileName(Material->GetName())) + TEXT("\"/>") + LINE_TERMINATOR
746   Вызывает SerializeToArchive(Archive, XmlString)
749 Вызывает WriteTransform(MeshActorElement, Archive, Indent + 1)
751 Вызывает WriteActorTags(MeshActorElement, Archive, Indent)
```

<a id="sym-1279252"></a>

## FDatasmithSceneXmlWriterImpl::WriteEndOfMeshActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 754 · function

```
void FDatasmithSceneXmlWriterImpl::WriteEndOfMeshActorElement(const FString & ElementTypeString,FArchive & Archive,int32 Indent)
```

AST · строки 754–760

```
756 Вызывает WriteIndent(Archive, Indent)
758 Объявляет — FString XmlString = TEXT("</") + ElementTypeString + TEXT(">") + LINE_TERMINATOR;
759 Вызывает SerializeToArchive(Archive, XmlString)
```

<a id="sym-1279253"></a>

## FDatasmithSceneXmlWriterImpl::WriteHierarchicalInstancedMeshElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 762 · function

```
void FDatasmithSceneXmlWriterImpl::WriteHierarchicalInstancedMeshElement(const TSharedPtr<IDatasmithHierarchicalInstancedStaticMeshActorElement> & HierarchicalInstancedMeshElement,FArchive & Archive,int32 Indent)
```

AST с фрагментами · строки 762–790

```
764 Объявляет — const FString& ElementTypeString(DATASMITH_ACTORHIERARCHICALINSTANCEDMESHNAME);
766 Вызывает WriteBeginOfMeshActorElement(HierarchicalInstancedMeshElement, ElementTypeString, Archive, Indent)
768 Операция — Indent++
769 Вызывает WriteIndent(Archive, Indent)
770 Объявляет — int32 InstancesCount = HierarchicalInstancedMeshElement->GetInstancesCount();
771 Объявляет — FString XmlString = TEXT("<Instances count=\"") + FString::FromInt(InstancesCount) + TEXT("\">") + LINE_TERMINATOR;
772 Вызывает SerializeToArchive(Archive, XmlString)
774 Операция — Indent++
775 Цикл — for (int32 i = 0; i < InstancesCount; i++)
777   Вызывает WriteTransform(HierarchicalInstancedMeshElement->GetInstance(i), Archive, Indent)
779 Операция — Indent--
781 Вызывает WriteIndent(Archive, Indent)
782 Записывает в XmlString значение TEXT("</Instances>")
782 Операция — LINE_TERMINATOR
783 Вызывает SerializeToArchive(Archive, XmlString)
785 Операция — Indent--
787 Вызывает WriteActorChildren(HierarchicalInstancedMeshElement, Archive, Indent)
789 Вызывает WriteEndOfMeshActorElement(ElementTypeString, Archive, Indent)
```

<a id="sym-1279254"></a>

## FDatasmithSceneXmlWriterImpl::WriteCustomActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 792 · function

```
void FDatasmithSceneXmlWriterImpl::WriteCustomActorElement(const TSharedPtr<IDatasmithCustomActorElement> & CustomActorElement,FArchive & Archive,int32 Indent,const TCHAR * XmlNodeName)
```

AST · строки 792–816

```
794 Вызывает WriteIndent(Archive, Indent)
796 Объявляет — FString XmlString = "<";
797 Обновляет XmlString операцией += с FString(XmlNodeName) + TEXT(" name=\"") + SanitizeXMLText(FDatasmithUtils::SanitizeFileName(CustomActorElement->GetName())) + TEXT("\" ")
798 Обновляет XmlString операцией += с FString(DATASMITH_CUSTOMACTORPATHNAME) + TEXT("=\"") + SanitizeXMLText( CustomActorElement->GetClassOrPathName() ) + TEXT("\" ")
800 Обновляет XmlString операцией += с GetLabelAndLayer( CustomActorElement )
802 Обновляет XmlString операцией += с FString(">") + LINE_TERMINATOR
803 Вызывает SerializeToArchive( Archive, XmlString )
805 Вызывает WriteTransform( CustomActorElement, Archive, Indent + 1 )
807 Вызывает WriteKeyValueProperties( *CustomActorElement, Archive, Indent )
809 Вызывает WriteActorTags(CustomActorElement, Archive, Indent)
811 Вызывает WriteActorChildren(CustomActorElement, Archive, Indent)
813 Вызывает WriteIndent(Archive, Indent)
814 Записывает в XmlString значение TEXT("</") + FString(XmlNodeName) + TEXT(">") + LINE_TERMINATOR
815 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279255"></a>

## FDatasmithSceneXmlWriterImpl::WriteLandscapeActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 818 · function

```
void FDatasmithSceneXmlWriterImpl::WriteLandscapeActorElement(const TSharedPtr<IDatasmithLandscapeElement> & LandscapeActorElement,FArchive & Archive,int32 Indent)
```

AST · строки 818–843

```
820 Вызывает WriteIndent(Archive, Indent)
822 Объявляет — FString XmlString = "<";
823 Обновляет XmlString операцией += с FString(DATASMITH_LANDSCAPENAME) + TEXT(" name=\"") + SanitizeXMLText( LandscapeActorElement->GetName() ) + TEXT("\" ")
825 Обновляет XmlString операцией += с GetLabelAndLayer( LandscapeActorElement )
827 Обновляет XmlString операцией += с FString(">") + LINE_TERMINATOR
828 Вызывает SerializeToArchive(Archive, XmlString)
830 Вызывает WriteTransform( LandscapeActorElement, Archive, Indent + 1 )
832 Вызывает XmlString.Reset()
833 Вызывает AppendXMLChild( XmlString, Indent + 1, DATASMITH_HEIGHTMAPNAME, TEXT("value"), LandscapeActorElement->GetHeightmap() )
834 Вызывает AppendXMLChild( XmlString, Indent + 1, DATASMITH_MATERIAL, DATASMITH_PATHNAME, LandscapeActorElement->GetMaterial() )
836 Вызывает SerializeToArchive( Archive, XmlString )
838 Вызывает WriteActorTags(LandscapeActorElement, Archive, Indent)
840 Вызывает WriteIndent(Archive, Indent)
841 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_LANDSCAPENAME) + TEXT(">") + LINE_TERMINATOR
842 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279256"></a>

## FDatasmithSceneXmlWriterImpl::WriteLightActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 845 · function

```
void FDatasmithSceneXmlWriterImpl::WriteLightActorElement(const TSharedPtr<IDatasmithLightActorElement> & LightActorElement,FArchive & Archive,int32 Indent)
```

AST с фрагментами · строки 845–991

```
847 Если ( LightActorElement->IsA( EDatasmithElementType::EnvironmentLight ) )
849   Объявляет — TSharedRef< IDatasmithEnvironmentElement > EnvironmentElement = StaticCastSharedRef< IDatasmithEnvironmentElement >( LightActorElement.ToSharedRef() );
850   Вызывает WriteEnvironmentElement( EnvironmentElement, Archive, Indent )
852   Завершает вызов без значения
855 Объявляет — FString TypeString;
856 Если ( LightActorElement->IsA( EDatasmithElementType::DirectionalLight ) )
858   Записывает в TypeString значение DATASMITH_DIRECTLIGHTNAME
860 Иначе
860   Если ( LightActorElement->IsA( EDatasmithElementType::AreaLight ) )
862     Записывает в TypeString значение DATASMITH_AREALIGHTNAME
864   Иначе
864     Если ( LightActorElement->IsA( EDatasmithElementType::LightmassPortal ) )
866       Записывает в TypeString значение DATASMITH_PORTALLIGHTNAME
868     Иначе
868       Если ( LightActorElement->IsA( EDatasmithElementType::SpotLight ) )
870         Записывает в TypeString значение DATASMITH_SPOTLIGHTNAME
872       Иначе
872         Если ( LightActorElement->IsA( EDatasmithElementType::PointLight ) )
874           Записывает в TypeString значение DATASMITH_POINTLIGHTNAME
877 Вызывает WriteIndent(Archive, Indent)
879 Объявляет — FString XmlString = TEXT("<") + FString(DATASMITH_LIGHTNAME) + TEXT(" name=\"") + SanitizeXMLText( LightActorElement->GetName() );
880 Обновляет XmlString операцией += с TEXT("\" type=\"") + TypeString + FString::Printf(TEXT("\" enabled=\"%d\""), LightActorElement->IsEnabled() ? 1 : 0)
882 Обновляет XmlString операцией += с GetLabelAndLayer(LightActorElement) + TEXT(">") + LINE_TERMINATOR
884 Вызывает SerializeToArchive( Archive, XmlString )
886 Вызывает WriteTransform(LightActorElement, Archive, Indent + 1)
888 Вызывает WriteIndent(Archive, Indent + 1)
890 Записывает в XmlString значение TEXT("<") + FString(DATASMITH_LIGHTCOLORNAME)
892 Обновляет XmlString операцией += с TEXT(" ") + FString(DATASMITH_LIGHTUSETEMPNAME) + FString::Printf( TEXT("=\"%d\""), LightActorElement->GetUseTemperature() ? 1 : 0) + TEXT(" ")
893 Обновляет XmlString операцией += с FString(DATASMITH_LIGHTTEMPNAME) + TEXT("=\"") + FString::SanitizeFloat( LightActorElement->GetTemperature() ) + TEXT("\"")
895 Обновляет XmlString операцией += с TEXT(" R=\"") + FString::SanitizeFloat( LightActorElement->GetColor().R ) + TEXT("\" G=\"") + FString::SanitizeFloat( LightActorElement->GetColor().G ) + TEXT("\" B=\"") + FString::SanitizeFloat( LightActorElement->GetColor().B )
899 Обновляет XmlString операцией += с FString("\"/>") + LINE_TERMINATOR
901 Вызывает SerializeToArchive( Archive, XmlString )
903 Если (LightActorElement->GetUseIes())
905   Если (FCString::Strlen(LightActorElement->GetIesFile()) > 0)
907     Вызывает WriteIndent(Archive, Indent + 1)
909     Записывает в XmlString значение TEXT("<") + FString(DATASMITH_LIGHTIESNAME) + TEXT(" file=\"") + SanitizeXMLText(LightActorElement->GetIesFile()) + TEXT("\"/>") + LINE_TERMINATOR
910     Вызывает SerializeToArchive( Archive, XmlString )
913   Если (FCString::Strlen(LightActorElement->GetIesTexturePathName()) > 0)
915     Вызывает WriteIndent(Archive, Indent + 1)
917     Записывает в XmlString значение TEXT("<") + FString(DATASMITH_LIGHTIESTEXTURENAME) + TEXT(" name=\"") + SanitizeXMLText(LightActorElement->GetIesTexturePathName()) + TEXT("\"/>") + LINE_TERMINATOR
918     Вызывает SerializeToArchive( Archive, XmlString )
921   Если (LightActorElement->GetUseIesBrightness())
923     Вызывает WriteIndent(Archive, Indent + 1)
925     Записывает в XmlString значение TEXT("<") + FString(DATASMITH_LIGHTIESBRIGHTNAME) + TEXT(" scale=\"") + FString::SanitizeFloat( LightActorElement->GetIesBrightnessScale() ) + TEXT("\"/>") + LINE_TERMINATOR
926     Вызывает SerializeToArchive( Archive, XmlString )
928   Иначе
930     Вызывает WriteIndent(Archive, Indent + 1)
932     Записывает в XmlString значение TEXT("<") + FString(DATASMITH_LIGHTIESBRIGHTNAME) + TEXT(" scale=\"-1\"/>") + LINE_TERMINATOR
933     Вызывает SerializeToArchive( Archive, XmlString )
937 Если ( LightActorElement->GetIesRotation() != FQuat::Identity )
939   Объявляет — auto QuatToHexStringFloat = [](const FQuat& Value) -> FString { float Tmp[4] = {(float)Value.X, (float)Value.Y, (float)Value.Z, (float)Value.W}; FString Result = TEXT(" qhex=\"") + FString::FromHexBlob((uint8*)Tmp, sizeof(Tmp)) + TEXT("\""); return Result; };
946   Вызывает WriteIndent(Archive, Indent + 1)
947   Обновляет XmlString операцией = TEXT("<") DATASMITH_LIGHTIESROTATION с TEXT(" ") + QuatToHexString( LightActorElement->GetIesRotation() ) + QuatToHexStringFloat( LightActorElement->GetIesRotation() ) // required for 5.1 -> 5.0.0 flow, as 5.0.0 cannot parse a qhex64 attribute. Should be fixed for 5.0.1. + TEXT("/>") + LINE_TERMINATOR
951   Вызывает SerializeToArchive( Archive, XmlString )
954 Вызывает WriteIndent(Archive, Indent + 1)
956 Записывает в XmlString значение TEXT("<") + FString(DATASMITH_LIGHTINTENSITYNAME) + TEXT(" value=\"") + FString::SanitizeFloat( LightActorElement->GetIntensity() ) + TEXT("\"/>") + LINE_TERMINATOR
957 Вызывает SerializeToArchive( Archive, XmlString )
959 Если (LightActorElement->GetLightFunctionMaterial().IsValid())
961   Вызывает WriteIndent(Archive, Indent + 1)
962   Записывает в XmlString значение TEXT("<") + FString(DATASMITH_LIGHTMATERIAL) + TEXT(" name=\"") + SanitizeXMLText( LightActorElement->GetLightFunctionMaterial()->GetName() ) + TEXT("\"/>") + LINE_TERMINATOR
965   Вызывает SerializeToArchive( Archive, XmlString )
968 Если ( LightActorElement->IsA( EDatasmithElementType::PointLight ) )
970   Вызывает WritePointLightElement( StaticCastSharedRef< IDatasmithPointLightElement >( LightActorElement.ToSharedRef() ), Archive, Indent )
973 Если ( LightActorElement->IsA( EDatasmithElementType::SpotLight ) )
975   Вызывает WriteSpotLightElement( StaticCastSharedRef< IDatasmithSpotLightElement >( LightActorElement.ToSharedRef() ), Archive, Indent )
978 Если ( LightActorElement->IsA( EDatasmithElementType::AreaLight ) )
980   Вызывает WriteAreaLightElement( StaticCastSharedRef< IDatasmithAreaLightElement >( LightActorElement.ToSharedRef() ), Archive, Indent )
983 Вызывает WriteActorTags(LightActorElement, Archive, Indent)
985 Вызывает WriteActorChildren(LightActorElement, Archive, Indent)
987 Вызывает WriteIndent(Archive, Indent)
989 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_LIGHTNAME) + TEXT(">") + LINE_TERMINATOR
990 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279257"></a>

## FDatasmithSceneXmlWriterImpl::WriteLightActorElement::__anone705ba330102

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 940 · function

```
FString FDatasmithSceneXmlWriterImpl::WriteLightActorElement::__anone705ba330102(const FQuat& Value)
```

Лямбда AST · строки 940–944

```
939 Захват лямбды — []
941 Объявляет — float Tmp[4] = {(float)Value.X, (float)Value.Y, (float)Value.Z, (float)Value.W};
942 Объявляет — FString Result = TEXT(" qhex=\"") + FString::FromHexBlob((uint8*)Tmp, sizeof(Tmp)) + TEXT("\"");
943 Возвращает Result
```

<a id="sym-1279258"></a>

## FDatasmithSceneXmlWriterImpl::WritePointLightElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 993 · function

```
void FDatasmithSceneXmlWriterImpl::WritePointLightElement(const TSharedRef<IDatasmithPointLightElement> & PointLightElement,FArchive & Archive,int32 Indent)
```

AST · строки 993–1028

```
995 Если (PointLightElement->GetSourceRadius() >= 0.f)
997   Вызывает WriteValue( Archive, Indent + 1, DATASMITH_LIGHTSOURCESIZENAME, PointLightElement->GetSourceRadius() )
1000 Если (PointLightElement->GetSourceLength() >= 0.f)
1002   Вызывает WriteValue( Archive, Indent + 1, DATASMITH_LIGHTSOURCELENGTHNAME, PointLightElement->GetSourceLength() )
1005 Если (PointLightElement->GetAttenuationRadius() >= 0.f)
1007   Вызывает WriteValue( Archive, Indent + 1, DATASMITH_LIGHTATTENUATIONRADIUSNAME, PointLightElement->GetAttenuationRadius() )
1010 Объявляет — FString UnitsString;
1011 Выбор ветви — switch ( PointLightElement->GetIntensityUnits() )
1013   Ветка EDatasmithLightUnits::Candelas
1014     Записывает в UnitsString значение TEXT("Candelas")
1015     Выходит из ближайшего цикла или switch — break;
1016   Ветка EDatasmithLightUnits::Lumens
1017     Записывает в UnitsString значение TEXT("Lumens")
1018     Выходит из ближайшего цикла или switch — break;
1019   Ветка default
1020     Записывает в UnitsString значение TEXT("Unitless")
1021     Выходит из ближайшего цикла или switch — break;
1024 Вызывает WriteIndent(Archive, Indent + 1)
1026 Объявляет — FString XmlString = TEXT("<") + FString(DATASMITH_LIGHTINTENSITYUNITSNAME) + TEXT(" value=\"") + UnitsString + TEXT("\"/>") + LINE_TERMINATOR;
1027 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279259"></a>

## FDatasmithSceneXmlWriterImpl::WriteSpotLightElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1030 · function

```
void FDatasmithSceneXmlWriterImpl::WriteSpotLightElement(const TSharedRef<IDatasmithSpotLightElement> & SpotLightElement,FArchive & Archive,int32 Indent)
```

AST · строки 1030–1034

```
1032 Вызывает WriteValue(Archive, Indent + 1, DATASMITH_LIGHTINNERRADIUSNAME, SpotLightElement->GetInnerConeAngle())
1033 Вызывает WriteValue(Archive, Indent + 1, DATASMITH_LIGHTOUTERRADIUSNAME, SpotLightElement->GetOuterConeAngle())
```

<a id="sym-1279260"></a>

## FDatasmithSceneXmlWriterImpl::WriteAreaLightElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1036 · function

```
void FDatasmithSceneXmlWriterImpl::WriteAreaLightElement(const TSharedRef<IDatasmithAreaLightElement> & AreaLightElement,FArchive & Archive,int32 Indent)
```

AST · строки 1036–1056

```
1038 Вызывает WriteIndent(Archive, Indent + 1)
1040 Вызывает check( (int32)AreaLightElement->GetLightShape() < UE_ARRAY_COUNT( DatasmithAreaLightShapeStrings ) )
1041 Объявляет — FString ShapeTypeString = DatasmithAreaLightShapeStrings[ (int32)AreaLightElement->GetLightShape() ];
1044 Объявляет — FString XmlString = TEXT("<") + FString(DATASMITH_AREALIGHTSHAPE) + TEXT(" type=\"") + ShapeTypeString + TEXT("\"");
1045 Обновляет XmlString операцией += с TEXT(" width=\"") + FString::SanitizeFloat( AreaLightElement->GetWidth() ) + TEXT("\"")
1046 Обновляет XmlString операцией += с TEXT(" length=\"") + FString::SanitizeFloat( AreaLightElement->GetLength() ) + TEXT("\"")
1048 Вызывает check( (int32)AreaLightElement->GetLightType() < UE_ARRAY_COUNT( DatasmithAreaLightTypeStrings ) )
1049 Объявляет — FString LightTypeString = DatasmithAreaLightTypeStrings[ (int32)AreaLightElement->GetLightType() ];
1051 Обновляет XmlString операцией += с TEXT(" ") + FString(DATASMITH_AREALIGHTTYPE) + TEXT("=\"") + LightTypeString + TEXT("\"")
1053 Обновляет XmlString операцией += с TEXT("/>") + FString( LINE_TERMINATOR )
1055 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279261"></a>

## FDatasmithSceneXmlWriterImpl::WritePostProcessElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1058 · function

```
void FDatasmithSceneXmlWriterImpl::WritePostProcessElement(const TSharedPtr<IDatasmithPostProcessElement> & PostProcessElement,FArchive & Archive,int32 Indent)
```

AST с фрагментами · строки 1058–1109

```
1060 Если ( !PostProcessElement.IsValid() )
1062   Завершает вызов без значения
1065 Вызывает WriteIndent(Archive, Indent)
1067 Объявляет — FString XmlString = TEXT("<")
1067 Объявляет — DATASMITH_POSTPRODUCTIONNAME TEXT(">") LINE_TERMINATOR;
1068 Вызывает SerializeToArchive( Archive, XmlString )
1070 Если (PostProcessElement->GetTemperature() != 6500.0f)
1072   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_POSTPRODUCTIONTEMP, PostProcessElement->GetTemperature())
1075 Если (PostProcessElement->GetVignette() != 0.f)
1077   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_POSTPRODUCTIONVIGNETTE, PostProcessElement->GetVignette())
1080 Если (PostProcessElement->GetColorFilter().R != 0.f || PostProcessElement->GetColorFilter().G != 0.f || PostProcessElement->GetColorFilter().B != 0.f)
1082   Вызывает WriteRGB(Archive, Indent + 1, DATASMITH_POSTPRODUCTIONCOLOR, PostProcessElement->GetColorFilter())
1085 Если (PostProcessElement->GetSaturation() != 1.f)
1087   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_POSTPRODUCTIONSATURATION, PostProcessElement->GetSaturation())
1090 Если (PostProcessElement->GetCameraISO() > 0.f)
1092   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_POSTPRODUCTIONCAMERAISO, PostProcessElement->GetCameraISO())
1095 Если (PostProcessElement->GetCameraShutterSpeed() > 0.f)
1097   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_POSTPRODUCTIONSHUTTERSPEED, PostProcessElement->GetCameraShutterSpeed())
1100 Если (PostProcessElement->GetDepthOfFieldFstop() > 0.f)
1102   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_FSTOP, PostProcessElement->GetDepthOfFieldFstop())
1105 Вызывает WriteIndent(Archive, Indent)
1107 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_POSTPRODUCTIONNAME) + TEXT(">") + LINE_TERMINATOR
1108 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279262"></a>

## FDatasmithSceneXmlWriterImpl::WritePostProcessVolumeElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1111 · function

```
void FDatasmithSceneXmlWriterImpl::WritePostProcessVolumeElement(const TSharedPtr<IDatasmithPostProcessVolumeElement> & PostElement,FArchive & Archive,int32 Indent)
```

AST · строки 1111–1136

```
1113 Вызывает WriteIndent(Archive, Indent)
1115 Объявляет — FString XmlString = TEXT("<") + FString(DATASMITH_POSTPROCESSVOLUME) + TEXT(" name=\"") + SanitizeXMLText( PostElement->GetName() ) + ("\"");
1117 Обновляет XmlString операцией += с GetLabelAndLayer(PostElement) + TEXT(">") + LINE_TERMINATOR
1119 Вызывает SerializeToArchive( Archive, XmlString )
1121 Вызывает WriteTransform(PostElement, Archive, Indent + 1)
1123 Вызывает WriteValue(Archive, Indent + 1, DATASMITH_ENABLED, PostElement->GetEnabled())
1124 Вызывает WriteValue(Archive, Indent + 1, DATASMITH_POSTPROCESSVOLUME_UNBOUND, PostElement->GetUnbound())
1126 Вызывает WritePostProcessElement(PostElement->GetSettings(), Archive, Indent + 1)
1128 Вызывает WriteActorTags(PostElement, Archive, Indent)
1130 Вызывает WriteActorChildren(PostElement, Archive, Indent)
1132 Вызывает WriteIndent(Archive, Indent)
1134 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_POSTPROCESSVOLUME) + TEXT(">") + LINE_TERMINATOR
1135 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279263"></a>

## FDatasmithSceneXmlWriterImpl::WriteCameraActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1138 · function

```
void FDatasmithSceneXmlWriterImpl::WriteCameraActorElement(const TSharedPtr<IDatasmithCameraActorElement> & CameraElement,FArchive & Archive,int32 Indent)
```

AST · строки 1138–1173

```
1140 Вызывает WriteIndent(Archive, Indent)
1142 Объявляет — FString XmlString = TEXT("<") + FString(DATASMITH_CAMERANAME) + TEXT(" name=\"") + SanitizeXMLText( CameraElement->GetName() ) + TEXT("\"");
1144 Обновляет XmlString операцией += с GetLabelAndLayer(CameraElement) + TEXT(">") + LINE_TERMINATOR
1146 Если ( FCString::Strlen( CameraElement->GetLookAtActor() ) > 0 )
1148   Вызывает AppendXMLChild( XmlString, Indent + 1, DATASMITH_LOOKAT, DATASMITH_ACTORNAME, CameraElement->GetLookAtActor() )
1151 Вызывает SerializeToArchive( Archive, XmlString )
1153 Вызывает WriteTransform(CameraElement, Archive, Indent + 1)
1155 Вызывает WriteValue(Archive, Indent + 1, DATASMITH_SENSORWIDTH, CameraElement->GetSensorWidth())
1156 Вызывает WriteValue(Archive, Indent + 1, DATASMITH_SENSORASPECT, CameraElement->GetSensorAspectRatio())
1157 Вызывает WriteBool(Archive, Indent + 1, DATASMITH_DEPTHOFFIELD, CameraElement->GetEnableDepthOfField())
1158 Вызывает WriteValue(Archive, Indent + 1, DATASMITH_FOCUSDISTANCE, CameraElement->GetFocusDistance())
1159 Вызывает WriteValue(Archive, Indent + 1, DATASMITH_FSTOP, CameraElement->GetFStop())
1160 Вызывает WriteValue(Archive, Indent + 1, DATASMITH_FOCALLENGTH, CameraElement->GetFocalLength())
1161 Вызывает WriteBool(Archive, Indent + 1, DATASMITH_LOOKATROLL, CameraElement->GetLookAtAllowRoll())
1163 Вызывает WritePostProcessElement(CameraElement->GetPostProcess(), Archive, Indent + 1)
1165 Вызывает WriteActorTags(CameraElement, Archive, Indent)
1167 Вызывает WriteActorChildren(CameraElement, Archive, Indent)
1169 Вызывает WriteIndent(Archive, Indent)
1171 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_CAMERANAME) + TEXT(">") + LINE_TERMINATOR
1172 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279264"></a>

## FDatasmithSceneXmlWriterImpl::WriteEnvironmentElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1175 · function

```
void FDatasmithSceneXmlWriterImpl::WriteEnvironmentElement(const TSharedPtr<IDatasmithEnvironmentElement> & EnvironmentElement,FArchive & Archive,int32 Indent)
```

AST · строки 1175–1190

```
1177 Вызывает WriteIndent(Archive, Indent)
1179 Объявляет — FString XmlString = TEXT("<") + FString(DATASMITH_ENVIRONMENTNAME) + TEXT(" name=\"") + SanitizeXMLText( EnvironmentElement->GetName() ) + ("\"");
1180 Обновляет XmlString операцией += с GetLabelAndLayer(EnvironmentElement) + TEXT(">") + LINE_TERMINATOR
1181 Вызывает SerializeToArchive( Archive, XmlString )
1183 Вызывает WriteCompTex(EnvironmentElement->GetEnvironmentComp(), Archive, Indent + 1)
1184 Вызывает WriteBool(Archive, Indent + 1, DATASMITH_ENVILLUMINATIONMAP, EnvironmentElement->GetIsIlluminationMap())
1186 Вызывает WriteIndent(Archive, Indent)
1188 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_ENVIRONMENTNAME) + TEXT(">") + LINE_TERMINATOR
1189 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279265"></a>

## FDatasmithSceneXmlWriterImpl::WriteShaderElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1192 · function

```
void FDatasmithSceneXmlWriterImpl::WriteShaderElement(const TSharedPtr<IDatasmithShaderElement> & ShaderElement,FArchive & Archive,int32 Indent)
```

AST · строки 1192–1279

```
1194 Вызывает WriteIndent(Archive, Indent)
1196 Объявляет — FString XmlString = TEXT("<") + FString(DATASMITH_SHADERNAME) + TEXT(" name=\"") + SanitizeXMLText( FDatasmithUtils::SanitizeFileName(ShaderElement->GetName()) ) + TEXT("\">") + LINE_TERMINATOR;
1197 Вызывает SerializeToArchive( Archive, XmlString )
1199 Если (ShaderElement->GetIsStackedLayer())
1201   Вызывает WriteBool(Archive, Indent + 1, DATASMITH_STACKLAYER, true)
1204 Если (ShaderElement->GetBlendMode() != EDatasmithBlendMode::Alpha)
1206   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_BLENDMODE, (float)ShaderElement->GetBlendMode())
1209 Если (ShaderElement->GetIOR() > 0)
1211   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_IORVALUENAME, (float)ShaderElement->GetIOR())
1214 Если (ShaderElement->GetIORk() > 0)
1216   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_IORKVALUENAME, (float)ShaderElement->GetIORk())
1219 Если (ShaderElement->GetIORRefra() > 0)
1221   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_REFRAIORVALUENAME, (float)ShaderElement->GetIORRefra())
1224 Если (ShaderElement->GetBumpAmount() > 0)
1226   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_BUMPVALUENAME, (float)ShaderElement->GetBumpAmount())
1229 Если (ShaderElement->GetEmitTemperature() > 0)
1231   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_EMITTEMPNAME, (float)ShaderElement->GetEmitTemperature())
1234 Если (ShaderElement->GetEmitPower() > 0)
1236   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_EMITVALUENAME, (float)ShaderElement->GetEmitPower())
1239 Если (ShaderElement->GetLightOnly())
1241   Вызывает WriteBool(Archive, Indent + 1, DATASMITH_EMITONLYVALUENAME, ShaderElement->GetLightOnly())
1244 Если (ShaderElement->GetTwoSided())
1246   Вызывает WriteBool(Archive, Indent + 1, DATASMITH_TWOSIDEDVALUENAME, ShaderElement->GetTwoSided())
1249 Если (ShaderElement->GetMetal() > 0)
1251   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_METALVALUENAME, (float)ShaderElement->GetMetal())
1254 Если (ShaderElement->GetUseEmissiveForDynamicAreaLighting())
1256   Вызывает WriteBool(Archive, Indent + 1, DATASMITH_DYNAMICEMISSIVE, ShaderElement->GetUseEmissiveForDynamicAreaLighting())
1259 Если (ShaderElement->GetShaderUsage() != EDatasmithShaderUsage::Surface)
1261   Вызывает WriteValue(Archive, Indent + 1, DATASMITH_SHADERUSAGE, (float)ShaderElement->GetShaderUsage())
1264 Вызывает WriteCompTex(ShaderElement->GetDiffuseComp(), Archive, Indent + 1)
1265 Вызывает WriteCompTex(ShaderElement->GetRefleComp(), Archive, Indent + 1)
1266 Вызывает WriteCompTex(ShaderElement->GetRoughnessComp(), Archive, Indent + 1)
1267 Вызывает WriteCompTex(ShaderElement->GetNormalComp(), Archive, Indent + 1)
1268 Вызывает WriteCompTex(ShaderElement->GetBumpComp(), Archive, Indent + 1)
1269 Вызывает WriteCompTex(ShaderElement->GetTransComp(), Archive, Indent + 1)
1270 Вызывает WriteCompTex(ShaderElement->GetMaskComp(), Archive, Indent + 1)
1271 Вызывает WriteCompTex(ShaderElement->GetMetalComp(), Archive, Indent + 1)
1272 Вызывает WriteCompTex(ShaderElement->GetEmitComp(), Archive, Indent + 1)
1273 Вызывает WriteCompTex(ShaderElement->GetWeightComp(), Archive, Indent + 1)
1275 Вызывает WriteIndent(Archive, Indent)
1277 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_SHADERNAME) + TEXT(">") + LINE_TERMINATOR
1278 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279266"></a>

## FDatasmithSceneXmlWriterImpl::WriteCompTex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1281 · function

```
void FDatasmithSceneXmlWriterImpl::WriteCompTex(const TSharedPtr<IDatasmithCompositeTexture> & Comp,FArchive & Archive,int32 Indent)
```

AST · строки 1281–1350

```
1283 Если (Comp->GetMode() == EDatasmithCompMode::Regular)
1285   Если (Comp->GetParamSurfacesCount() > 0)
1287     Объявляет — int32 j = Comp->GetParamSurfacesCount() - 1;
1288     Если (Comp->GetUseTexture(j))
1290       Вызывает WriteTexture(Archive, Indent, Comp->GetBaseTextureName(), Comp->GetParamTexture(j), Comp->GetParamTextureSampler(j))
1292     Если (Comp->GetUseColor(j))
1294       Вызывает WriteRGB(Archive, Indent, Comp->GetBaseColName(), Comp->GetParamColor(j))
1297   Если (Comp->GetParamVal1Count() > 0)
1299     Объявляет — int32 i = Comp->GetParamVal1Count() - 1;
1300     Вызывает WriteValue(Archive, Indent, Comp->GetBaseValName(), Comp->GetParamVal1(i).Key, true, Comp->GetParamVal1(i).Value)
1303 Иначе
1305   Вызывает WriteIndent(Archive, Indent)
1307   Объявляет — FString XmlString = TEXT("<") + FString( Comp->GetBaseCompName() ) + FString::Printf( TEXT(" mode=\"%d\" "), (int32)Comp->GetMode() ) + CompModeToText(Comp->GetMode()) + TEXT(">") + LINE_TERMINATOR;
1308   Вызывает SerializeToArchive( Archive, XmlString )
1310   Цикл — for (int32 j = 0; j < Comp->GetParamSurfacesCount(); j++)
1312     Если (Comp->GetUseTexture(j))
1314       Вызывает WriteTexture(Archive, Indent + 1, DATASMITH_TEXTURENAME, Comp->GetParamTexture(j), Comp->GetParamTextureSampler(j))
1317     Если (Comp->GetUseColor(j))
1319       Вызывает WriteRGB(Archive, Indent + 1, DATASMITH_COLORNAME, Comp->GetParamColor(j))
1322     Если (Comp->GetUseComposite(j))
1324       Вызывает WriteCompTex(Comp->GetParamSubComposite(j), Archive, Indent + 1)
1328   Цикл — for (int32 i = 0; i < Comp->GetParamMaskSurfacesCount(); i++)
1330     Объявляет — TSharedPtr<IDatasmithCompositeTexture>& SubComp = const_cast< TSharedPtr<IDatasmithCompositeTexture>& >( Comp->GetParamMaskSubComposite(i) );
1331     Вызывает SubComp->SetBaseNames(DATASMITH_MASKNAME, DATASMITH_MASKCOLOR, DATASMITH_VALUE1NAME, DATASMITH_MASKCOMPNAME)
1332     Вызывает WriteCompTex(Comp->GetParamMaskSubComposite(i), Archive, Indent + 1)
1335   Цикл — for (int32 i = 0; i < Comp->GetParamVal1Count(); i++)
1337     Вызывает WriteValue(Archive, Indent + 1, DATASMITH_VALUE1NAME, Comp->GetParamVal1(i).Key, true, Comp->GetParamVal1(i).Value)
1340   Цикл — for (int32 i = 0; i < Comp->GetParamVal2Count(); i++)
1342     Вызывает WriteValue(Archive, Indent + 1, DATASMITH_VALUE2NAME, Comp->GetParamVal2(i).Key, true, Comp->GetParamVal2(i).Value)
1345   Вызывает WriteIndent(Archive, Indent)
1347   Записывает в XmlString значение TEXT("</") + FString( Comp->GetBaseCompName() ) + TEXT(">") + LINE_TERMINATOR
1348   Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279267"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1352 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialElement(TSharedPtr<IDatasmithMaterialElement> & MaterialElement,FArchive & Archive,int32 Indent)
```

AST · строки 1352–1395

```
1354 Если (MaterialElement->GetShadersCount() < 1)
1356   Завершает вызов без значения
1359 Вызывает WriteIndent(Archive, Indent)
1361 Объявляет — FString XmlString = "<";
1362 Обновляет XmlString операцией += с FString(DATASMITH_MATERIALNAME) + TEXT(" name=\"") + SanitizeXMLText(MaterialElement->GetName()) + TEXT("\"")
1363 Обновляет XmlString операцией += с TEXT(" label=\"") + SanitizeXMLText(MaterialElement->GetLabel()) + TEXT("\"")
1364 Обновляет XmlString операцией += с FString(">") + LINE_TERMINATOR
1366 Вызывает SerializeToArchive( Archive, XmlString )
1368 Цикл — for (int32 i = MaterialElement->GetShadersCount() - 1; i > 0; i--)
1370   Объявляет — int32 DupeNames = 0;
1371   Цикл — for (int32 j = i - 1; j >= 0; j--)
1373     Если (FString(MaterialElement->GetShader(j)->GetName()) == MaterialElement->GetShader(i)->GetName())
1375       Операция — DupeNames++
1379   Если (DupeNames > 0)
1381     Объявляет — FString ss = MaterialElement->GetShader(i)->GetName() + FString::Printf( TEXT("_%d"), DupeNames );
1382     Вызывает MaterialElement->GetShader(i)->SetName( *ss )
1386 Цикл — for (int32 i = MaterialElement->GetShadersCount() - 1; i >= 0; i--)
1388   Вызывает WriteShaderElement(MaterialElement->GetShader(i), Archive, Indent + 1)
1391 Вызывает WriteIndent(Archive, Indent)
1393 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_MATERIALNAME) + TEXT(">") + LINE_TERMINATOR
1394 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279268"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialInstanceElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1397 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialInstanceElement(TSharedPtr<IDatasmithMaterialInstanceElement> & MaterialInstanceElement,FArchive & Archive,int32 Indent)
```

AST · строки 1397–1420

```
1399 Вызывает WriteIndent(Archive, Indent)
1401 Объявляет — FString XmlString = "<";
1402 Обновляет XmlString операцией += с FString(DATASMITH_MATERIALINSTANCENAME) + TEXT(" name=\"") + SanitizeXMLText(FDatasmithUtils::SanitizeFileName(MaterialInstanceElement->GetName())) + TEXT("\" ")
1403 Обновляет XmlString операцией += с TEXT(" label=\"") + SanitizeXMLText(MaterialInstanceElement->GetLabel()) + TEXT("\" ")
1404 Обновляет XmlString операцией += с FString(DATASMITH_MATERIALINSTANCETYPE) + TEXT("=\"") + FString::FromInt( (int32)MaterialInstanceElement->GetMaterialType() ) + TEXT("\" ")
1405 Обновляет XmlString операцией += с FString(DATASMITH_MATERIALINSTANCEQUALITY) + TEXT("=\"") + FString::FromInt( (int32)MaterialInstanceElement->GetQuality() ) + TEXT("\" ")
1407 Если ( MaterialInstanceElement->GetMaterialType() == EDatasmithReferenceMaterialType::Custom )
1409   Обновляет XmlString операцией += с FString(DATASMITH_MATERIALINSTANCEPATHNAME) + TEXT("=\"") + SanitizeXMLText( MaterialInstanceElement->GetCustomMaterialPathName() ) + TEXT("\" ")
1412 Обновляет XmlString операцией += с FString(">") + LINE_TERMINATOR
1413 Вызывает SerializeToArchive( Archive, XmlString )
1415 Вызывает WriteKeyValueProperties( *MaterialInstanceElement, Archive, Indent )
1417 Вызывает WriteIndent(Archive, Indent)
1418 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_MATERIALINSTANCENAME) + TEXT(">") + LINE_TERMINATOR
1419 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279269"></a>

## FDatasmithSceneXmlWriterImpl::WriteDecalMaterialElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1422 · function

```
void FDatasmithSceneXmlWriterImpl::WriteDecalMaterialElement(TSharedPtr<IDatasmithDecalMaterialElement> & DecalMaterialElement,FArchive & Archive,int32 Indent)
```

AST · строки 1422–1444

```
1424 Вызывает WriteIndent(Archive, Indent)
1426 Объявляет — FString XmlString = "<";
1427 Обновляет XmlString операцией += с FString(DATASMITH_DECALMATERIALNAME) + TEXT(" name=\"") + SanitizeXMLText(FDatasmithUtils::SanitizeFileName(DecalMaterialElement->GetName())) + TEXT("\" ")
1428 Обновляет XmlString операцией += с TEXT(" label=\"") + SanitizeXMLText(DecalMaterialElement->GetLabel()) + TEXT("\" ")
1430 Обновляет XmlString операцией += с FString(">") + LINE_TERMINATOR
1431 Вызывает SerializeToArchive( Archive, XmlString )
1433 Вызывает WriteIndent(Archive, Indent + 1)
1434 Записывает в XmlString значение TEXT("<") + FString(DATASMITH_DIFFUSETEXNAME) + TEXT(" PathName=\"") + SanitizeXMLText(DecalMaterialElement->GetDiffuseTexturePathName()) + TEXT("\"/>") + LINE_TERMINATOR
1435 Вызывает SerializeToArchive( Archive, XmlString )
1437 Вызывает WriteIndent(Archive, Indent + 1)
1438 Записывает в XmlString значение TEXT("<") + FString(DATASMITH_NORMALTEXNAME) + TEXT(" PathName=\"") + SanitizeXMLText(DecalMaterialElement->GetNormalTexturePathName()) + TEXT("\"/>") + LINE_TERMINATOR
1439 Вызывает SerializeToArchive( Archive, XmlString )
1441 Вызывает WriteIndent(Archive, Indent)
1442 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_DECALMATERIALNAME) + TEXT(">") + LINE_TERMINATOR
1443 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279270"></a>

## FDatasmithSceneXmlWriterImpl::WriteUEPbrMaterialElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1446 · function

```
void FDatasmithSceneXmlWriterImpl::WriteUEPbrMaterialElement(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,FArchive & Archive,int32 Indent)
```

AST · строки 1446–1508

```
1448 Вызывает WriteIndent( Archive, Indent )
1450 Объявляет — FString XmlString = "<";
1451 Обновляет XmlString операцией += с FString(DATASMITH_UEPBRMATERIALNAME) + TEXT(" name=\"") + SanitizeXMLText( MaterialElement->GetName() ) + TEXT("\"")
1453 Если ( FCString::Strcmp( MaterialElement->GetLabel(), MaterialElement->GetName() ) != 0 )
1455   Обновляет XmlString операцией += с TEXT(" label=\"") + SanitizeXMLText( MaterialElement->GetLabel() ) + TEXT("\"")
1458 Если ( FCString::Strcmp( MaterialElement->GetParentLabel(), MaterialElement->GetLabel() ) != 0 )
1460   Обновляет XmlString операцией += с TEXT(" ") + FString( DATASMITH_PARENTMATERIALLABEL ) + TEXT("=\"") + SanitizeXMLText( MaterialElement->GetParentLabel() ) + TEXT("\"")
1463 Обновляет XmlString операцией += с FString( ">" ) + LINE_TERMINATOR
1464 Вызывает SerializeToArchive( Archive, XmlString )
1466 Вызывает WriteUEPbrMaterialExpressions( MaterialElement, Archive, Indent + 1 )
1468 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, MaterialElement->GetBaseColor(), Archive, Indent + 1 )
1469 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, MaterialElement->GetMetallic(), Archive, Indent + 1 )
1470 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, MaterialElement->GetRoughness(), Archive, Indent + 1 )
1471 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, MaterialElement->GetSpecular(), Archive, Indent + 1 )
1472 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, MaterialElement->GetEmissiveColor(), Archive, Indent + 1 )
1473 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, MaterialElement->GetOpacity(), Archive, Indent + 1 )
1474 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, MaterialElement->GetNormal(), Archive, Indent + 1 )
1475 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, MaterialElement->GetRefraction(), Archive, Indent + 1 )
1476 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, MaterialElement->GetAmbientOcclusion(), Archive, Indent + 1 )
1477 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, MaterialElement->GetClearCoat(), Archive, Indent + 1 )
1478 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, MaterialElement->GetClearCoatRoughness(), Archive, Indent + 1 )
1479 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, MaterialElement->GetWorldPositionOffset(), Archive, Indent + 1 )
1480 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, MaterialElement->GetMaterialAttributes(), Archive, Indent + 1 )
1482 Если ( MaterialElement->GetUseMaterialAttributes() )
1484   Вызывает WriteBool( Archive, Indent + 1, DATASMITH_USEMATERIALATTRIBUTESNAME, MaterialElement->GetUseMaterialAttributes() )
1486 Если ( MaterialElement->GetTwoSided() )
1488   Вызывает WriteBool( Archive, Indent + 1, DATASMITH_TWOSIDEDVALUENAME, MaterialElement->GetTwoSided() )
1490 Если ( MaterialElement->GetMaterialFunctionOnly() )
1492   Вызывает WriteBool( Archive, Indent + 1, DATASMITH_FUNCTIONLYVALUENAME, MaterialElement->GetMaterialFunctionOnly() )
1494 Вызывает WriteValue( Archive, Indent + 1, DATASMITH_BLENDMODE, MaterialElement->GetBlendMode() )
1495 Вызывает WriteValue( Archive, Indent + 1, DATASMITH_OPACITYMASKCLIPVALUE, MaterialElement->GetOpacityMaskClipValue() )
1496 Вызывает WriteValue( Archive, Indent + 1, DATASMITH_TRANSLUCENCYLIGHTINGMODE, MaterialElement->GetTranslucencyLightingMode() )
1498 Если ( MaterialElement->GetShadingModel() != EDatasmithShadingModel::DefaultLit && (int32)MaterialElement->GetShadingModel() < UE_ARRAY_COUNT( DatasmithShadingModelStrings ) )
1500   Вызывает XmlString.Empty()
1501   Вызывает AppendXMLChild( XmlString, Indent + 1, DATASMITH_SHADINGMODEL, TEXT("value"), DatasmithShadingModelStrings[ (int32)MaterialElement->GetShadingModel() ] )
1502   Вызывает SerializeToArchive( Archive, XmlString )
1505 Вызывает WriteIndent( Archive, Indent )
1506 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_UEPBRMATERIALNAME) + TEXT(">") + LINE_TERMINATOR
1507 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279271"></a>

## FDatasmithSceneXmlWriterImpl::WriteUEPbrMaterialExpressions

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1510 · function

```
void FDatasmithSceneXmlWriterImpl::WriteUEPbrMaterialExpressions(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,FArchive & Archive,int32 Indent)
```

AST · строки 1510–1576

```
1512 Вызывает WriteIndent( Archive, Indent )
1513 Объявляет — FString XmlString = FString( "<Expressions>" ) + LINE_TERMINATOR;
1514 Вызывает SerializeToArchive( Archive, XmlString )
1516 Цикл — for ( int32 ExpressionIndex = 0; ExpressionIndex < MaterialElement->GetExpressionsCount(); ++ExpressionIndex )
1518   Объявляет — const IDatasmithMaterialExpression* MaterialExpression = MaterialElement->GetExpression( ExpressionIndex );
1520   Если ( MaterialExpression )
1522     Если ( MaterialExpression->IsSubType( EDatasmithMaterialExpressionType::Texture ) )
1524       Объявляет — const IDatasmithMaterialExpressionTexture* ExpressionTexture = static_cast< const IDatasmithMaterialExpressionTexture* >( MaterialExpression );
1526       Вызывает WriteMaterialExpressionTexture( MaterialElement, *ExpressionTexture, Archive, Indent + 1 )
1528     Иначе
1528       Если ( MaterialExpression->IsSubType( EDatasmithMaterialExpressionType::TextureCoordinate ) )
1530         Объявляет — const IDatasmithMaterialExpressionTextureCoordinate* ExpressionTextureCoordinate = static_cast< const IDatasmithMaterialExpressionTextureCoordinate* >( MaterialExpression );
1532         Вызывает WriteMaterialExpressionTextureCoordinate( MaterialElement, *ExpressionTextureCoordinate, Archive, Indent + 1 )
1534       Иначе
1534         Если ( MaterialExpression->IsSubType( EDatasmithMaterialExpressionType::FlattenNormal ) )
1536           Объявляет — const IDatasmithMaterialExpressionFlattenNormal* FlattenNormal = static_cast< const IDatasmithMaterialExpressionFlattenNormal* >( MaterialExpression );
1538           Вызывает WriteMaterialExpressionFlattenNormal( MaterialElement, *FlattenNormal, Archive, Indent + 1 )
1540         Иначе
1540           Если ( MaterialExpression->IsSubType( EDatasmithMaterialExpressionType::ConstantBool ) )
1542             Объявляет — const IDatasmithMaterialExpressionBool* ConstantBool = static_cast< const IDatasmithMaterialExpressionBool* >( MaterialExpression );
1543             Вызывает WriteMaterialExpressionBool( MaterialElement, *ConstantBool, Archive, Indent + 1 )
1545           Иначе
1545             Если ( MaterialExpression->IsSubType( EDatasmithMaterialExpressionType::ConstantColor ) )
1547               Объявляет — const IDatasmithMaterialExpressionColor* ConstantColor = static_cast< const IDatasmithMaterialExpressionColor* >( MaterialExpression );
1548               Вызывает WriteMaterialExpressionColor( MaterialElement, *ConstantColor, Archive, Indent + 1 )
1550             Иначе
1550               Если ( MaterialExpression->IsSubType( EDatasmithMaterialExpressionType::ConstantScalar ) )
1552                 Объявляет — const IDatasmithMaterialExpressionScalar* ConstantScalar = static_cast< const IDatasmithMaterialExpressionScalar* >( MaterialExpression );
1553                 Вызывает WriteMaterialExpressionScalar( MaterialElement, *ConstantScalar, Archive, Indent + 1 )
1555               Иначе
1555                 Если ( MaterialExpression->IsSubType( EDatasmithMaterialExpressionType::Generic ) )
1557                   Объявляет — const IDatasmithMaterialExpressionGeneric* GenericExpression = static_cast< const IDatasmithMaterialExpressionGeneric* >( MaterialExpression );
1558                   Вызывает WriteMaterialExpressionGeneric( MaterialElement, *GenericExpression, Archive, Indent + 1 )
1560                 Иначе
1560                   Если ( MaterialExpression->IsSubType( EDatasmithMaterialExpressionType::FunctionCall ) )
1562                     Объявляет — const IDatasmithMaterialExpressionFunctionCall* FunctionCall = static_cast< const IDatasmithMaterialExpressionFunctionCall* >( MaterialExpression );
1563                     Вызывает WriteMaterialExpressionFunctionCall( MaterialElement, *FunctionCall, Archive, Indent + 1 )
1565                   Иначе
1565                     Если ( MaterialExpression->IsSubType( EDatasmithMaterialExpressionType::Custom ) )
1567                       Объявляет — const IDatasmithMaterialExpressionCustom* Expression = static_cast< const IDatasmithMaterialExpressionCustom* >( MaterialExpression );
1568                       Вызывает WriteMaterialExpressionCustom( MaterialElement, *Expression, Archive, Indent + 1 )
1573 Вызывает WriteIndent( Archive, Indent )
1574 Записывает в XmlString значение TEXT("</") + FString( "Expressions" ) + TEXT(">") + LINE_TERMINATOR
1575 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279272"></a>

## FDatasmithSceneXmlWriterImpl::WriteUEPbrMaterialExpressionInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1578 · function

```
void FDatasmithSceneXmlWriterImpl::WriteUEPbrMaterialExpressionInput(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithExpressionInput & ExpressionInput,FArchive & Archive,int32 Indent)
```

AST · строки 1578–1591

```
1581 Если ( const IDatasmithMaterialExpression* Expression = ExpressionInput.GetExpression() )
1583   Вызывает WriteIndent( Archive, Indent )
1585   Объявляет — FString XmlString = TEXT("<Input Name=\"") + FString( ExpressionInput.GetName() ) + TEXT("\" ");
1586   Обновляет XmlString операцией += с TEXT("expression=\"") + FString::FromInt( MaterialElement->GetExpressionIndex( Expression ) ) + TEXT("\" OutputIndex=\"") + FString::FromInt( ExpressionInput.GetOutputIndex() ) + TEXT("\"/>") + LINE_TERMINATOR
1589   Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279273"></a>

## FDatasmithSceneXmlWriterImpl::AppendMaterialExpressionAttributes

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1593 · function

```
void FDatasmithSceneXmlWriterImpl::AppendMaterialExpressionAttributes(const IDatasmithMaterialExpression & Expression,FString & XmlString)
```

AST · строки 1593–1596

```
1595 Обновляет XmlString операцией += с FString( "Name=\"" ) + Expression.GetName() + FString( "\"" )
```

<a id="sym-1279274"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionFlattenNormal

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1598 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionFlattenNormal(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionFlattenNormal & FlattenNormal,FArchive & Archive,int32 Indent)
```

AST · строки 1598–1612

```
1600 Вызывает WriteIndent( Archive, Indent )
1602 Объявляет — FString XmlString = FString( "<FlattenNormal>" ) + LINE_TERMINATOR;
1603 Вызывает SerializeToArchive( Archive, XmlString )
1605 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, FlattenNormal.GetNormal(), Archive, Indent + 1 )
1606 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, FlattenNormal.GetFlatness(), Archive, Indent + 1 )
1608 Вызывает WriteIndent( Archive, Indent )
1609 Записывает в XmlString значение TEXT("</") + FString( "FlattenNormal" ) + TEXT(">") + LINE_TERMINATOR
1611 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279275"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1614 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionTexture(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionTexture & TextureExpression,FArchive & Archive,int32 Indent)
```

AST · строки 1614–1630

```
1616 Вызывает WriteIndent( Archive, Indent )
1618 Объявляет — FString XmlString = "<Texture ";
1619 Вызывает AppendMaterialExpressionAttributes( TextureExpression, XmlString )
1620 Обновляет XmlString операцией += с FString( " PathName=\"" ) + TextureExpression.GetTexturePathName() + FString( "\">" ) + LINE_TERMINATOR
1622 Вызывает SerializeToArchive( Archive, XmlString )
1624 Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, TextureExpression.GetInputCoordinate(), Archive, Indent + 1 )
1626 Вызывает WriteIndent( Archive, Indent )
1627 Записывает в XmlString значение TEXT("</") + FString( "Texture" ) + TEXT(">") + LINE_TERMINATOR
1629 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279276"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionTextureCoordinate

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1632 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionTextureCoordinate(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionTextureCoordinate & TextureCoordinateExpression,FArchive & Archive,int32 Indent)
```

AST · строки 1632–1642

```
1634 Вызывает WriteIndent( Archive, Indent )
1636 Объявляет — FString XmlString = TEXT("<TextureCoordinate Index=\"") + FString::FromInt( TextureCoordinateExpression.GetCoordinateIndex() ) + TEXT("\" UTiling=\"") + FString::SanitizeFloat( TextureCoordinateExpression.GetUTiling() ) + TEXT("\" VTiling=\"") + FString::SanitizeFloat( TextureCoordinateExpression.GetVTiling() ) + TEXT("\"/>") + LINE_TERMINATOR;
1641 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279277"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionBool

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1644 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionBool(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionBool & BoolExpression,FArchive & Archive,int32 Indent)
```

AST · строки 1644–1654

```
1646 Вызывает WriteIndent( Archive, Indent )
1648 Объявляет — FString XmlString = "<Bool ";
1649 Вызывает AppendMaterialExpressionAttributes( BoolExpression, XmlString )
1650 Обновляет XmlString операцией += с TEXT(" constant=\"" ) + LexToString( BoolExpression.GetBool() ) + TEXT("\"")
1651 Обновляет XmlString операцией += с FString( "/>" ) + LINE_TERMINATOR
1653 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279278"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1656 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionColor(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionColor & ColorExpression,FArchive & Archive,int32 Indent)
```

AST · строки 1656–1666

```
1658 Вызывает WriteIndent( Archive, Indent )
1660 Объявляет — FString XmlString = "<Color ";
1661 Вызывает AppendMaterialExpressionAttributes( ColorExpression, XmlString )
1662 Обновляет XmlString операцией += с TEXT(" constant=\"" ) + ColorExpression.GetColor().ToString() + TEXT("\"")
1663 Обновляет XmlString операцией += с FString( "/>" ) + LINE_TERMINATOR
1665 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279279"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionScalar

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1668 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionScalar(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionScalar & ScalarExpression,FArchive & Archive,int32 Indent)
```

AST · строки 1668–1678

```
1670 Вызывает WriteIndent( Archive, Indent )
1672 Объявляет — FString XmlString = "<Scalar ";
1673 Вызывает AppendMaterialExpressionAttributes( ScalarExpression, XmlString )
1674 Обновляет XmlString операцией += с TEXT(" constant=\"" ) + FString::SanitizeFloat( ScalarExpression.GetScalar() ) + TEXT("\"")
1675 Обновляет XmlString операцией += с FString( "/>" ) + LINE_TERMINATOR
1677 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279280"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionGeneric

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1680 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionGeneric(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionGeneric & GenericExpression,FArchive & Archive,int32 Indent)
```

AST · строки 1680–1700

```
1682 Вызывает WriteIndent( Archive, Indent )
1684 Объявляет — FString XmlString = TEXT("<") + FString( GenericExpression.GetExpressionName() ) + FString( " " );
1685 Вызывает AppendMaterialExpressionAttributes( GenericExpression, XmlString )
1686 Обновляет XmlString операцией += с FString( ">" ) + LINE_TERMINATOR
1687 Вызывает SerializeToArchive( Archive, XmlString )
1689 Вызывает WriteKeyValueProperties( GenericExpression, Archive, Indent )
1691 Цикл — for ( int32 InputIndex = 0 ; InputIndex < GenericExpression.GetInputCount(); ++InputIndex )
1693   Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, *GenericExpression.GetInput( InputIndex ), Archive, Indent + 1 )
1696 Вызывает WriteIndent( Archive, Indent )
1697 Записывает в XmlString значение TEXT("</") + FString( GenericExpression.GetExpressionName() ) + TEXT(">") + LINE_TERMINATOR
1699 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279281"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionFunctionCall

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1702 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionFunctionCall(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionFunctionCall & FunctionCall,FArchive & Archive,int32 Indent)
```

AST · строки 1702–1719

```
1704 Вызывает WriteIndent( Archive, Indent )
1706 Объявляет — FString XmlString = TEXT("<FunctionCall Function=\"") + FString( FunctionCall.GetFunctionPathName() ) + TEXT("\"");
1707 Обновляет XmlString операцией += с FString( ">" ) + LINE_TERMINATOR
1708 Вызывает SerializeToArchive( Archive, XmlString )
1710 Цикл — for ( int32 InputIndex = 0 ; InputIndex < FunctionCall.GetInputCount(); ++InputIndex )
1712   Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, *FunctionCall.GetInput( InputIndex ), Archive, Indent + 1 )
1715 Вызывает WriteIndent( Archive, Indent )
1716 Записывает в XmlString значение FString( "</FunctionCall>" ) + LINE_TERMINATOR
1718 Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279282"></a>

## FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionCustom

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1721 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMaterialExpressionCustom(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const IDatasmithMaterialExpressionCustom & CustomExpression,FArchive & Archive,int32 Indent)
```

AST с фрагментами · строки 1721–1766

```
1723 Вызывает WriteIndent( Archive, Indent )
1725 Вызывает SerializeToArchive( Archive, TEXT("<Custom ") )
1726 Объявляет — FString XmlString;
1727 Вызывает AppendMaterialExpressionAttributes( CustomExpression, XmlString )
1728 Обновляет XmlString операцией += с FString::Printf( TEXT(" OutputType=\"%d\""), (uint32)CustomExpression.GetOutputType())
1729 Обновляет XmlString операцией += с FString::Printf( TEXT(" Description=\"%s\""), *SanitizeXMLText(CustomExpression.GetDescription()))
1730 Вызывает SerializeToArchive( Archive, XmlString )
1731 Вызывает SerializeToArchive( Archive, TEXT(">") LINE_TERMINATOR )
1733 Вызывает WriteIndent( Archive, Indent + 1 )
1734 Вызывает SerializeToArchive( Archive, TEXT("<Code>") )
1735 Вызывает SerializeToArchive( Archive, SanitizeXMLText(CustomExpression.GetCode()) )
1736 Вызывает SerializeToArchive( Archive, TEXT("</Code>") LINE_TERMINATOR )
1738 Цикл — for ( int32 PathIndex = 0 ; PathIndex < CustomExpression.GetIncludeFilePathCount(); ++PathIndex )
1740   Вызывает WriteIndent( Archive, Indent + 1 )
1741   Объявляет — FString Path = SanitizeXMLText(CustomExpression.GetIncludeFilePath(PathIndex));
1742   Вызывает SerializeToArchive( Archive, FString::Printf( TEXT("<Include path=\"%s\"/>") LINE_TERMINATOR, *Path))
1745 Цикл — for ( int32 Index = 0 ; Index < CustomExpression.GetAdditionalDefineCount(); ++Index )
1747   Вызывает WriteIndent( Archive, Indent + 1 )
1748   Объявляет — FString Define = SanitizeXMLText(CustomExpression.GetAdditionalDefine(Index));
1749   Вызывает SerializeToArchive( Archive, FString::Printf( TEXT("<Define value=\"%s\"/>") LINE_TERMINATOR, *Define))
1752 Цикл — for ( int32 Index = 0 ; Index < CustomExpression.GetArgumentNameCount(); ++Index )
1754   Вызывает WriteIndent( Archive, Indent + 1 )
1755   Объявляет — FString ArgName = SanitizeXMLText(CustomExpression.GetArgumentName(Index));
1756   Вызывает SerializeToArchive( Archive, FString::Printf( TEXT("<Arg index=\"%d\" name=\"%s\" />") LINE_TERMINATOR, Index, *ArgName))
1759 Цикл — for ( int32 InputIndex = 0 ; InputIndex < CustomExpression.GetInputCount(); ++InputIndex )
1761   Вызывает WriteUEPbrMaterialExpressionInput( MaterialElement, *CustomExpression.GetInput( InputIndex ), Archive, Indent + 1 )
1764 Вызывает WriteIndent( Archive, Indent )
1765 Вызывает SerializeToArchive( Archive, TEXT("</Custom>") LINE_TERMINATOR )
```

<a id="sym-1279283"></a>

## FDatasmithSceneXmlWriterImpl::WriteTextureElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1768 · function

```
void FDatasmithSceneXmlWriterImpl::WriteTextureElement(const TSharedPtr<IDatasmithTextureElement> & TextureElement,FArchive & Archive,int32 Indent)
```

AST · строки 1768–1798

```
1770 Вызывает WriteIndent(Archive, Indent)
1772 Объявляет — FString XmlString = TEXT("<Texture name=\"") + SanitizeXMLText( FDatasmithUtils::SanitizeFileName( TextureElement->GetName() ) );
1774 Если ( !FString( TextureElement->GetLabel() ).IsEmpty() )
1776   Обновляет XmlString операцией += с TEXT("\" label=\"") + SanitizeXMLText( TextureElement->GetLabel() )
1779 Обновляет XmlString операцией += с FString::Printf( TEXT("\" texturemode=\"%i"), (int)TextureElement->GetTextureMode() ) + FString::Printf( TEXT("\" texturefilter=\"%i"), (int)TextureElement->GetTextureFilter() ) + FString::Printf( TEXT("\" textureaddressx=\"%i"), (int)TextureElement->GetTextureAddressX() ) + FString::Printf( TEXT("\" textureaddressy=\"%i"), (int)TextureElement->GetTextureAddressY() ) + FString::Printf( TEXT("\" rgbcurve=\"%f"), TextureElement->GetRGBCurve() ) + FString::Printf( TEXT("\" srgb=\"%i"), (int)TextureElement->GetSRGB() ) + TEXT("\" file=\"") + FString( TextureElement->GetFile() ) + TEXT("\">") + LINE_TERMINATOR
1787 Вызывает SerializeToArchive( Archive, XmlString )
1789 Вызывает WriteIndent(Archive, Indent + 1)
1791 Записывает в XmlString значение TEXT("<") + FString(DATASMITH_HASH) + TEXT(" value=\"") + LexToString(TextureElement->GetFileHash()) + TEXT("\"/>") + LINE_TERMINATOR
1792 Вызывает SerializeToArchive(Archive, XmlString)
1794 Вызывает WriteIndent(Archive, Indent)
1796 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_TEXTURENAME) + TEXT(">") + LINE_TERMINATOR
1797 Вызывает SerializeToArchive(Archive, XmlString)
```

<a id="sym-1279284"></a>

## FDatasmithSceneXmlWriterImpl::WriteMetaDataElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1800 · function

```
void FDatasmithSceneXmlWriterImpl::WriteMetaDataElement(const TSharedPtr<IDatasmithMetaDataElement> & MetaDataElement,FArchive & Archive,int32 Indent)
```

AST · строки 1800–1846

```
1802 Вызывает WriteIndent(Archive, Indent)
1805 Объявляет — FString ElementName = SanitizeXMLText(MetaDataElement->GetName());
1806 Объявляет — FString ReferenceName = ElementName;
1808 Объявляет — FString TypeString;
1809 Объявляет — const TSharedPtr<IDatasmithElement>& AssociatedElement = MetaDataElement->GetAssociatedElement();
1810 Объявляет — EDatasmithElementType ElementType = EDatasmithElementType::None;
1811 Если (AssociatedElement.IsValid())
1813   Записывает в ReferenceName значение AssociatedElement->GetName()
1814   Если (AssociatedElement->IsA(EDatasmithElementType::Actor))
1816     Записывает в TypeString значение TEXT("Actor")
1818   Иначе
1818     Если (AssociatedElement->IsA(EDatasmithElementType::Texture))
1820       Записывает в TypeString значение TEXT("Texture")
1822     Иначе
1822       Если (AssociatedElement->IsA(EDatasmithElementType::BaseMaterial))
1824         Записывает в TypeString значение TEXT("Material")
1826       Иначе
1826         Если (AssociatedElement->IsA(EDatasmithElementType::StaticMesh))
1828           Записывает в TypeString значение TEXT("StaticMesh")
1830         Иначе
1832           Вызывает ensure(false)
1836 Объявляет — FString XmlString = "<";
1837 Обновляет XmlString операцией += с FString(DATASMITH_METADATANAME) + TEXT(" name=\"") + ElementName + TEXT("\" ")
1838 Обновляет XmlString операцией += с FString(DATASMITH_REFERENCENAME) + TEXT("=\"") + TypeString + TEXT(".") + ReferenceName + TEXT("\">") + LINE_TERMINATOR
1839 Вызывает SerializeToArchive(Archive, XmlString)
1841 Вызывает WriteKeyValueProperties(*MetaDataElement, Archive, Indent)
1843 Вызывает WriteIndent(Archive, Indent)
1844 Записывает в XmlString значение TEXT("</") + FString(DATASMITH_METADATANAME) + TEXT(">") + LINE_TERMINATOR
1845 Вызывает SerializeToArchive(Archive, XmlString)
```

<a id="sym-1279285"></a>

## FDatasmithSceneXmlWriterImpl::WriteKeyValueProperties

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1849 · function

```
void FDatasmithSceneXmlWriterImpl::WriteKeyValueProperties(const ElementType & Element,FArchive & Archive,int32 Indent)
```

AST · строки 1849–1862

```
1851 Цикл — for ( int32 i = 0; i < Element.GetPropertiesCount(); ++i )
1853   Объявляет — const TSharedPtr< IDatasmithKeyValueProperty >& Property = Element.GetProperty(i);
1855   Вызывает WriteIndent(Archive, Indent + 1)
1856   Объявляет — FString XmlString = TEXT("<") + FString(DATASMITH_KEYVALUEPROPERTYNAME) + TEXT(" name=\"") + SanitizeXMLText((Property->GetName())) + TEXT("\"") + TEXT(" type=\"") + KeyValuePropertyTypeStrings[ (int32)Property->GetPropertyType() ] + TEXT("\"") + TEXT(" val=\"") + SanitizeXMLText(Property->GetValue()) + TEXT("\"/>") + LINE_TERMINATOR;
1860   Вызывает SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279286"></a>

## FDatasmithSceneXmlWriterImpl::SanitizeXMLText

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1864 · function

```
FString FDatasmithSceneXmlWriterImpl::SanitizeXMLText(FString InString)
```

AST · строки 1864–1873

```
1866 Вызывает InString.ReplaceInline( TEXT("&"), TEXT("&amp;"), ESearchCase::CaseSensitive )
1867 Вызывает InString.ReplaceInline( TEXT("<"), TEXT("&lt;"), ESearchCase::CaseSensitive )
1868 Вызывает InString.ReplaceInline( TEXT(">"), TEXT("&gt;"), ESearchCase::CaseSensitive )
1869 Вызывает InString.ReplaceInline( TEXT("\""), TEXT("&quot;"), ESearchCase::CaseSensitive )
1870 Вызывает InString.ReplaceInline( TEXT("'"), TEXT("&apos;"), ESearchCase::CaseSensitive )
1872 Возвращает InString
```

<a id="sym-1279287"></a>

## FDatasmithSceneXmlWriterImpl::CompModeToText

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1875 · function

```
FString FDatasmithSceneXmlWriterImpl::CompModeToText(EDatasmithCompMode Mode)
```

AST · строки 1875–1898

```
1877 Выбор ветви — switch (Mode)
1879   Ветка EDatasmithCompMode::Regular
1880     Возвращает TEXT("compMode=\"Regular\" ")
1881   Ветка EDatasmithCompMode::Mix
1882     Возвращает TEXT("compMode=\"Mix\" ")
1883   Ветка EDatasmithCompMode::Fresnel
1884     Возвращает TEXT("compMode=\"Fresnel\" ")
1885   Ветка EDatasmithCompMode::Ior
1886     Возвращает TEXT("compMode=\"IOR\" ")
1887   Ветка EDatasmithCompMode::ColorCorrectGamma
1888     Возвращает TEXT("compMode=\"CCGamma\" ")
1889   Ветка EDatasmithCompMode::ColorCorrectContrast
1890     Возвращает TEXT("compMode=\"CCContrast\" ")
1891   Ветка EDatasmithCompMode::Multiply
1892     Возвращает TEXT("compMode=\"Multiply\" ")
1893   Ветка EDatasmithCompMode::Composite
1894     Возвращает TEXT("compMode=\"Composite\" ")
1895   Ветка default
1896     Возвращает TEXT("compMode=\"Undefined\" ")
```

<a id="sym-1279288"></a>

## FDatasmithSceneXmlWriter::Serialize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1900 · function

```
void FDatasmithSceneXmlWriter::Serialize(TSharedRef<IDatasmithScene> DatasmithScene,FArchive & Archive)
```

AST с фрагментами · строки 1900–2074

```
1903 Объявляет — FDatasmithLocaleScope CLocaleScope;
1905 Объявляет — FString XmlString = FString( "<DatasmithUnrealScene>" ) + LINE_TERMINATOR;
1906 Вызывает FDatasmithSceneXmlWriterImpl::SerializeToArchive( Archive, XmlString )
1908 Вызывает FDatasmithSceneXmlWriterImpl::WriteIndent(Archive, 1)
1910 Записывает в XmlString значение FString::Printf( TEXT("<%s>%s</%s>"), DATASMITH_EXPORTERVERSION, *FDatasmithUtils::GetDatasmithFormatVersionAsString(), DATASMITH_EXPORTERVERSION ) + LINE_TERMINATOR
1911 Вызывает FDatasmithSceneXmlWriterImpl::AppendIndent( XmlString, 1 )
1912 Обновляет XmlString операцией += с FString::Printf( TEXT("<%s>%s</%s>"), DATASMITH_EXPORTERSDKVERSION, *FDatasmithUtils::GetEnterpriseVersionAsString(true), DATASMITH_EXPORTERSDKVERSION ) + LINE_TERMINATOR
1913 Вызывает FDatasmithSceneXmlWriterImpl::SerializeToArchive( Archive, XmlString )
1915 Вызывает FDatasmithSceneXmlWriterImpl::WriteIndent(Archive, 1)
1917 Записывает в XmlString значение TEXT("<Host>") + FDatasmithSceneXmlWriterImpl::SanitizeXMLText( DatasmithScene->GetHost() ) + TEXT("</Host>") + LINE_TERMINATOR
1918 Вызывает FDatasmithSceneXmlWriterImpl::SerializeToArchive( Archive, XmlString )
1920 Вызывает FDatasmithSceneXmlWriterImpl::WriteIndent(Archive, 1)
1923 Записывает в XmlString значение TEXT("<Application Vendor=\"") + FDatasmithSceneXmlWriterImpl::SanitizeXMLText( DatasmithScene->GetVendor() ) + TEXT("\" ProductName=\"") + FDatasmithSceneXmlWriterImpl::SanitizeXMLText( DatasmithScene->GetProductName() ) + TEXT("\" ProductVersion=\"") + FDatasmithSceneXmlWriterImpl::SanitizeXMLText( DatasmithScene->GetProductVersion() ) + TEXT("\"/>") + LINE_TERMINATOR
1926 Вызывает FDatasmithSceneXmlWriterImpl::SerializeToArchive(Archive, XmlString)
1928 Вызывает FDatasmithSceneXmlWriterImpl::WriteIndent(Archive, 1)
1930 Записывает в XmlString значение TEXT("<ResourcePath>") + FString( DatasmithScene->GetResourcePath() ) + TEXT("</ResourcePath>") + LINE_TERMINATOR
1931 Вызывает FDatasmithSceneXmlWriterImpl::SerializeToArchive( Archive, XmlString )
1933 Вызывает FDatasmithSceneXmlWriterImpl::WriteIndent(Archive, 1)
1936 Объявляет — FString OSVersion;
1937 Объявляет — FString OSSubVersion;
1938 Вызывает FPlatformMisc::GetOSVersions(OSVersion, OSSubVersion)
1940 Записывает в XmlString значение TEXT("<User ID=\"") + FPlatformMisc::GetLoginId() + TEXT("\" OS=\"") + OSVersion + TEXT("\"/>") + LINE_TERMINATOR
1941 Вызывает FDatasmithSceneXmlWriterImpl::SerializeToArchive(Archive, XmlString)
1943 Вызывает FDatasmithSceneXmlWriterImpl::WriteIndent(Archive, 1)
1947 Объявляет — FVector Geolocation = DatasmithScene->GetGeolocation();
1949 Записывает в XmlString значение FString::Printf( TEXT("<%s"), DATASMITH_GEOLOCATION)
1951 Объявляет — auto WriteGeolocationComponent = [&XmlString](const TCHAR* AttrName, double Value) { if (Value != TNumericLimits<double>::Max()) { XmlString += FString::Printf( TEXT(" %s=\"%s\""), AttrName, *FString::SanitizeFloat(Value)); } };
1958 Вызывает WriteGeolocationComponent(DATASMITH_GEOLOCATION_LATITUDE, Geolocation.X)
1959 Вызывает WriteGeolocationComponent(DATASMITH_GEOLOCATION_LONGITUDE, Geolocation.Y)
1960 Вызывает WriteGeolocationComponent(DATASMITH_GEOLOCATION_ELEVATION, Geolocation.Z)
1961 Обновляет XmlString операцией += с TEXT("/>")
1962 Обновляет XmlString операцией += с LINE_TERMINATOR
1964 Вызывает FDatasmithSceneXmlWriterImpl::SerializeToArchive(Archive, XmlString)
1967 Вызывает FDatasmithSceneXmlWriterImpl::WritePostProcessElement( DatasmithScene->GetPostProcess(), Archive, 1 )
1969 Объявляет — bool bHasIlluminationEnvironment = false;
1970 Цикл — for ( int32 i = DatasmithScene->GetActorsCount() - 1; i >= 0; i-- )
1972   Если ( DatasmithScene->GetActor(i)->IsA( EDatasmithElementType::EnvironmentLight ) )
1974     Объявляет — TSharedPtr< IDatasmithEnvironmentElement > EnvironmentElement = StaticCastSharedPtr< IDatasmithEnvironmentElement >( DatasmithScene->GetActor(i) );
1976     Объявляет — bool bIsIlluminationMap = EnvironmentElement->GetIsIlluminationMap();
1977     Если ( bIsIlluminationMap )
1979       Записывает в bHasIlluminationEnvironment значение true
1980       Выходит из ближайшего цикла или switch — break;
1985 Если (!bHasIlluminationEnvironment && DatasmithScene->GetUsePhysicalSky())
1987   Вызывает FDatasmithSceneXmlWriterImpl::WriteIndent(Archive, 1)
1988   Записывает в XmlString значение TEXT("<") + FString(DATASMITH_PHYSICALSKYNAME) + TEXT(" enabled=\"1\"/>") + LINE_TERMINATOR
1989   Вызывает FDatasmithSceneXmlWriterImpl::SerializeToArchive( Archive, XmlString )
1992 Цикл — for ( int32 MeshIndex = 0; MeshIndex < DatasmithScene->GetMeshesCount(); ++MeshIndex )
1994   Объявляет — TSharedPtr< IDatasmithMeshElement > Mesh = DatasmithScene->GetMesh( MeshIndex );
1995   Вызывает FDatasmithSceneXmlWriterImpl::WriteMeshElement( Mesh, Archive, 1 )
1998 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for ( int32 Index = 0;
1999 Операция — Index < DatasmithScene->GetClothesCount()
1999 Фрагмент с неоднозначным синтаксисом — ++Index )
2001 Объявляет — const TSharedPtr< IDatasmithClothElement >& Cloth = DatasmithScene->GetCloth( Index );
2002 Вызывает FDatasmithSceneXmlWriterImpl::WriteClothElement( Cloth, Archive, 1 )
2004 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for ( int32 ActorIndex = 0;
2006 Операция — ActorIndex < DatasmithScene->GetActorsCount()
2006 Фрагмент с неоднозначным синтаксисом — ++ActorIndex )
2008 Объявляет — TSharedPtr< IDatasmithActorElement > Actor = DatasmithScene->GetActor( ActorIndex );
2009 Вызывает FDatasmithSceneXmlWriterImpl::WriteActorElement(Actor, Archive, 1)
2012 Цикл — for ( int32 TextureIndex = 0; TextureIndex < DatasmithScene->GetTexturesCount(); ++TextureIndex )
2014   Объявляет — TSharedPtr< IDatasmithTextureElement > Texture = DatasmithScene->GetTexture( TextureIndex );
2015   Вызывает FDatasmithSceneXmlWriterImpl::WriteTextureElement(Texture, Archive, 1)
2018 Цикл — for ( int32 MaterialIndex = 0; MaterialIndex < DatasmithScene->GetMaterialsCount(); ++MaterialIndex )
2020   Объявляет — TSharedPtr< IDatasmithBaseMaterialElement > BaseMaterialElement = DatasmithScene->GetMaterial( MaterialIndex );
2022   Если ( BaseMaterialElement->IsA( EDatasmithElementType::Material ) )
2024     Объявляет — TSharedPtr< IDatasmithMaterialElement > MaterialElement = StaticCastSharedPtr< IDatasmithMaterialElement >( BaseMaterialElement );
2025     Вызывает FDatasmithSceneXmlWriterImpl::WriteMaterialElement( MaterialElement, Archive, 1 )
2027   Иначе
2027     Если ( BaseMaterialElement->IsA( EDatasmithElementType::MaterialInstance ) )
2029       Объявляет — TSharedPtr< IDatasmithMaterialInstanceElement > MaterialInstanceElement = StaticCastSharedPtr< IDatasmithMaterialInstanceElement >( BaseMaterialElement );
2030       Вызывает FDatasmithSceneXmlWriterImpl::WriteMaterialInstanceElement( MaterialInstanceElement, Archive, 1 )
2032     Иначе
2032       Если ( BaseMaterialElement->IsA( EDatasmithElementType::DecalMaterial ) )
2034         Объявляет — TSharedPtr< IDatasmithDecalMaterialElement > DecalMaterialElement = StaticCastSharedPtr< IDatasmithDecalMaterialElement >( BaseMaterialElement );
2035         Вызывает FDatasmithSceneXmlWriterImpl::WriteDecalMaterialElement( DecalMaterialElement, Archive, 1 )
2037       Иначе
2037         Если ( BaseMaterialElement->IsA( EDatasmithElementType::UEPbrMaterial ) )
2039           Объявляет — TSharedRef< IDatasmithUEPbrMaterialElement > UEPbrMaterialElement = StaticCastSharedRef< IDatasmithUEPbrMaterialElement >( BaseMaterialElement.ToSharedRef() );
2040           Вызывает FDatasmithSceneXmlWriterImpl::WriteUEPbrMaterialElement( UEPbrMaterialElement, Archive, 1 )
2044 Цикл — for ( int32 SequenceIndex = 0; SequenceIndex < DatasmithScene->GetLevelSequencesCount(); ++SequenceIndex )
2046   Объявляет — TSharedPtr< IDatasmithLevelSequenceElement > Sequence = DatasmithScene->GetLevelSequence( SequenceIndex );
2047   Если (Sequence.IsValid())
2049     Вызывает FDatasmithSceneXmlWriterImpl::WriteLevelSequenceElement(Sequence.ToSharedRef(), Archive, 1)
2053 Цикл — for ( int32 LevelVariantSetsIndex = 0; LevelVariantSetsIndex < DatasmithScene->GetLevelVariantSetsCount(); ++LevelVariantSetsIndex )
2055   Объявляет — TSharedPtr< IDatasmithLevelVariantSetsElement > LevelVariantSets = DatasmithScene->GetLevelVariantSets( LevelVariantSetsIndex );
2056   Если ( LevelVariantSets.IsValid() )
2058     Вызывает FDatasmithSceneXmlWriterImpl::WriteLevelVariantSetsElement( LevelVariantSets.ToSharedRef(), Archive, 1 )
2062 Цикл — for ( int32 MetaDataIndex = 0; MetaDataIndex < DatasmithScene->GetMetaDataCount(); ++MetaDataIndex )
2064   Объявляет — TSharedPtr< IDatasmithMetaDataElement > MetaDataElement = DatasmithScene->GetMetaData( MetaDataIndex );
2065   Вызывает FDatasmithSceneXmlWriterImpl::WriteMetaDataElement(MetaDataElement, Archive, 1)
2068 Вызывает FDatasmithSceneXmlWriterImpl::WriteIndent(Archive, 1)
2069 Записывает в XmlString значение TEXT("<") + FString(DATASMITH_EXPORT) + TEXT(" ") + FString(DATASMITH_EXPORTDURATION) + FString::Printf(TEXT("=\"%d\"/>"), DatasmithScene->GetExportDuration()) + LINE_TERMINATOR
2070 Вызывает FDatasmithSceneXmlWriterImpl::SerializeToArchive( Archive, XmlString )
2072 Записывает в XmlString значение TEXT("</DatasmithUnrealScene>")
2073 Вызывает FDatasmithSceneXmlWriterImpl::SerializeToArchive( Archive, XmlString )
```

<a id="sym-1279289"></a>

## FDatasmithSceneXmlWriter::Serialize::__anone705ba330202

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneXmlWriter.cpp, строка 1952 · function

```
FDatasmithSceneXmlWriter::Serialize::__anone705ba330202(const TCHAR* AttrName, double Value)
```

Лямбда AST · строки 1952–1957

```
1951 Захват лямбды — [&XmlString]
1953 Если (Value != TNumericLimits<double>::Max())
1955   Обновляет XmlString операцией += с FString::Printf( TEXT(" %s=\"%s\""), AttrName, *FString::SanitizeFloat(Value))
```

<a id="sym-1279290"></a>

## FDatasmithTransformFrameInfo::IsValid

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithTypes.cpp, строка 9 · function

```
bool FDatasmithTransformFrameInfo::IsValid() const
```

Результат определяет оператор != для левого операнда FrameNumber и правого операнда MIN_int32.

AST · строки 9–12

```
11 Возвращает FrameNumber != MIN_int32
```

<a id="sym-1279291"></a>

## FDatasmithTransformFrameInfo::operator ==

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithTypes.cpp, строка 14 · function

```
bool FDatasmithTransformFrameInfo::operator ==(const FDatasmithTransformFrameInfo & Other) const
```

AST · строки 14–19

```
16 Возвращает FMath::IsNearlyEqual(X, Other.X, DOUBLE_KINDA_SMALL_NUMBER) && FMath::IsNearlyEqual(Y, Other.Y, DOUBLE_KINDA_SMALL_NUMBER) && FMath::IsNearlyEqual(Z, Other.Z, DOUBLE_KINDA_SMALL_NUMBER)
```

<a id="sym-1279292"></a>

## FDatasmithVisibilityFrameInfo::InvalidFrameInfo

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithTypes.cpp, строка 21 · prototype

```
FDatasmithVisibilityFrameInfo FDatasmithVisibilityFrameInfo::InvalidFrameInfo(MIN_int32,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1279293"></a>

## FDatasmithVisibilityFrameInfo::IsValid

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithTypes.cpp, строка 23 · function

```
bool FDatasmithVisibilityFrameInfo::IsValid() const
```

Результат определяет оператор != для левого операнда FrameNumber и правого операнда MIN_int32.

AST · строки 23–26

```
25 Возвращает FrameNumber != MIN_int32
```

<a id="sym-1279294"></a>

## FDatasmithVisibilityFrameInfo::operator ==

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithTypes.cpp, строка 28 · function

```
bool FDatasmithVisibilityFrameInfo::operator ==(const FDatasmithVisibilityFrameInfo & Other) const
```

Результат определяет оператор == для левого операнда bVisible и правого операнда Other.bVisible.

AST · строки 28–31

```
30 Возвращает bVisible == Other.bVisible
```

<a id="sym-1279295"></a>

## GetArrayLength

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 37 · function

```
int GetArrayLength(T (&)[Size])
```

AST · строки 37–37

```
37 Возвращает Size
```

<a id="sym-1279296"></a>

## FDatasmithUtils::SanitizeNameInplace

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 39 · function

```
void FDatasmithUtils::SanitizeNameInplace(FString & InString)
```

AST · строки 39–55

```
41 Объявляет — static const TCHAR Original[] = TEXT("ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖ×ØÙÚÛÜÝÞßàáâãäåæçèéêëìíîïðñòóôõö÷øùúûüýþÿБбВвГгДдЁёЖжЗзИиЙйКкЛлМмНнОоПпРрСсТтУуФфХхЦцЧчШшЩщЪъЫыЬьЭэЮюЯя'\"");
42 Объявляет — static const TCHAR Modified[] = TEXT("AAAAAAECEEEEIIIIDNOOOOOx0UUUUYPsaaaaaaeceeeeiiiiOnoooood0uuuuypyBbVvGgDdEeJjZzIiYyKkLlMmNnOoPpRrSsTtUuFfJjTtCcSsSs__ii__EeYyYy__");
43 Операция — static_assert(!PLATFORM_DESKTOP || GetArrayLength(Original) == GetArrayLength(Modified), "array size mismatch");
45 Цикл — for (int32 i = 0; i < GetArrayLength(Original); i++)
47   Вызывает InString.ReplaceCharInline(Original[i], Modified[i], ESearchCase::CaseSensitive)
51 Перебор — for (TCHAR& InChar : InString)
53   Записывает в InChar значение FChar::IsPrint(InChar) ? InChar : TEXT('_')
```

<a id="sym-1279297"></a>

## FDatasmithUtils::SanitizeStringInplace

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 57 · function

```
void FDatasmithUtils::SanitizeStringInplace(FString & InString)
```

AST · строки 57–66

```
59 Перебор — for (TCHAR& Char : InString)
61   Если (!FChar::IsPrint(Char) && !FChar::IsWhitespace(Char))
63     Записывает в Char значение TEXT('_')
```

<a id="sym-1279298"></a>

## FDatasmithUtils::SanitizeName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 68 · function

```
FString FDatasmithUtils::SanitizeName(FString InString)
```

AST · строки 68–72

```
70 Вызывает SanitizeNameInplace(InString)
71 Возвращает InString
```

<a id="sym-1279299"></a>

## FDatasmithUtils::SanitizeObjectName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 74 · function

```
FString FDatasmithUtils::SanitizeObjectName(FString InString)
```

AST с фрагментами · строки 74–134

```
78 Объявляет — const FString Invalid = INVALID_OBJECTNAME_CHARACTERS TEXT("*<>?\\·");
80 Если ( InString.IsEmpty() )
82   Возвращает InString
85 Цикл — for (int32 i = 0; i < Invalid.Len(); i++)
87   Вызывает InString.ReplaceCharInline(Invalid[i], TCHAR('_'), ESearchCase::CaseSensitive)
90 Вызывает SanitizeNameInplace(InString)
93 Если (InString[0] == TEXT('_'))
95   Вызывает InString.InsertAt(0, TEXT("Object"))
101 Перебор — for (const FString& InvalidName : InvalidNames)
103   Если (InString.StartsWith(InvalidName, ESearchCase::IgnoreCase))
105     Объявляет — const int32 InvalidNameLen = InvalidName.Len();
106     Если (InString.Len() == InvalidNameLen)
108       Обновляет InString операцией += с TEXT("_SAFE")
110     Иначе
112       Объявляет — const int32 InStringLen = InString.Len();
113       Объявляет — int32 Index = InString[InvalidNameLen] == TEXT('_') ? InvalidNameLen + 1 : InvalidNameLen;
114       Цикл — for (; Index < InStringLen; ++Index)
116         Если (!FChar::IsDigit(InString[Index]))
118           Выходит из ближайшего цикла или switch — break;
123       Если (Index == InStringLen)
125         Обновляет InString операцией += с TEXT("_SAFE")
129     Выходит из ближайшего цикла или switch — break;
133 Возвращает InString
```

<a id="sym-1279300"></a>

## FDatasmithUtils::SanitizeFileName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 136 · function

```
FString FDatasmithUtils::SanitizeFileName(FString InString)
```

AST · строки 136–145

```
138 Объявляет — const FString Invalid = TEXT(" \"'*:.,;<>?/\\|&$·#");
139 Цикл — for (int32 i = 0; i < Invalid.Len(); i++)
141   Вызывает InString.ReplaceCharInline(Invalid[i], TCHAR('_'), ESearchCase::CaseSensitive)
143 Вызывает SanitizeNameInplace(InString)
144 Возвращает InString
```

<a id="sym-1279301"></a>

## FDatasmithUtils::GetCleanFilenameAndExtension

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 147 · function

```
void FDatasmithUtils::GetCleanFilenameAndExtension(const FString & InFilePath,FString & OutFilename,FString & OutExtension)
```

AST · строки 147–164

```
149 Объявляет — FString BaseFile = FPaths::GetCleanFilename(InFilePath);
150 Вызывает BaseFile.Split(TEXT("."), &OutFilename, &OutExtension, ESearchCase::CaseSensitive, ESearchDir::FromEnd)
152 Если (!OutExtension.IsEmpty() && FCString::IsNumeric(*OutExtension))
154   Записывает в BaseFile значение OutFilename
155   Вызывает BaseFile.Split(TEXT("."), &OutFilename, &OutExtension, ESearchCase::CaseSensitive, ESearchDir::FromEnd)
156   Записывает в OutExtension значение OutExtension + TEXT(".*")
157   Завершает вызов без значения
160 Если (OutExtension.IsEmpty())
162   Записывает в OutFilename значение BaseFile
```

<a id="sym-1279302"></a>

## FDatasmithUtils::GetEnterpriseVersionAsInt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 166 · function

```
int32 FDatasmithUtils::GetEnterpriseVersionAsInt()
```

AST · строки 166–176

```
168 Объявляет — const int32 PatchVersion = FEngineVersion::Current().GetPatch();
169 Объявляет — const int32 MinorVersion = FEngineVersion::Current().GetMinor() * 10;
170 Объявляет — int32 MinorNumberOfDigits = 1;
171 Цикл — for (int32 Version = MinorVersion; Version /= 10; MinorNumberOfDigits++)
171   Операция — ;
173 Объявляет — const int32 MajorVersion = FEngineVersion::Current().GetMajor() * FMath::Pow(10.f, MinorNumberOfDigits);
175 Возвращает MajorVersion + MinorVersion + PatchVersion
```

<a id="sym-1279303"></a>

## FDatasmithUtils::GetEnterpriseVersionAsString

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 178 · function

```
FString FDatasmithUtils::GetEnterpriseVersionAsString(bool bWithChangelist)
```

AST · строки 178–182

```
180 Объявляет — EVersionComponent Format = (bWithChangelist && FEngineVersion::Current().HasChangelist()) ? EVersionComponent::Changelist : EVersionComponent::Patch;
181 Возвращает FEngineVersion::Current().ToString(Format)
```

<a id="sym-1279304"></a>

## FDatasmithUtils::GetDatasmithFormatVersionAsFloat

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 184 · function

```
float FDatasmithUtils::GetDatasmithFormatVersionAsFloat()
```

AST · строки 184–187

```
186 Возвращает DATASMITH_FORMAT_VERSION
```

<a id="sym-1279305"></a>

## FDatasmithUtils::GetDatasmithFormatVersionAsInt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 189 · function

```
int32 FDatasmithUtils::GetDatasmithFormatVersionAsInt()
```

AST · строки 189–192

```
191 Возвращает (int32)DATASMITH_FORMAT_VERSION * 100
```

<a id="sym-1279306"></a>

## FDatasmithUtils::GetDatasmithFormatVersionAsString

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 194 · function

```
FString FDatasmithUtils::GetDatasmithFormatVersionAsString()
```

Возвращает результат FString::SanitizeFloat с аргументами DATASMITH_FORMAT_VERSION, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает FString::SanitizeFloat(DATASMITH_FORMAT_VERSION, 2)
```

<a id="sym-1279307"></a>

## FDatasmithUtils::GetFileExtension

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 199 · function

```
const TCHAR * FDatasmithUtils::GetFileExtension()
```

Возвращает результат TEXT с аргументами "udatasmith". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает TEXT("udatasmith")
```

<a id="sym-1279308"></a>

## FDatasmithUtils::GetLongAppName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 204 · function

```
const TCHAR * FDatasmithUtils::GetLongAppName()
```

Возвращает результат TEXT с аргументами "Unreal Datasmith". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает TEXT("Unreal Datasmith")
```

<a id="sym-1279309"></a>

## FDatasmithUtils::GetShortAppName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 209 · function

```
const TCHAR * FDatasmithUtils::GetShortAppName()
```

Возвращает результат TEXT с аргументами "Datasmith". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает TEXT("Datasmith")
```

<a id="sym-1279310"></a>

## FDatasmithUtils::AreaTriangle3D

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 214 · function

```
float FDatasmithUtils::AreaTriangle3D(const FVector3f & v0,const FVector3f & v1,const FVector3f & v2)
```

AST · строки 214–218

```
216 Объявляет — FVector3f TriangleNormal = (v1 - v2) ^ (v0 - v2);
217 Возвращает TriangleNormal.Size() * 0.5f
```

<a id="sym-1279311"></a>

## FDatasmithMeshUtils::ToRawMesh

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 220 · function

```
bool FDatasmithMeshUtils::ToRawMesh(const FDatasmithMesh & Mesh,FRawMesh & RawMesh,bool bValidateRawMesh)
```

AST · строки 220–296

```
222 Вызывает RawMesh.Empty()
224 Если (Mesh.GetVerticesCount() == 0 || Mesh.GetFacesCount() == 0)
226   Возвращает false
229 Вызывает RawMesh.VertexPositions.Reserve( Mesh.GetVerticesCount() )
231 Цикл — for ( int32 i = 0; i < Mesh.GetVerticesCount(); ++i )
233   Вызывает RawMesh.VertexPositions.Add( Mesh.GetVertex( i ) )
236 Вызывает RawMesh.FaceMaterialIndices.Reserve( Mesh.GetFacesCount() )
237 Вызывает RawMesh.FaceSmoothingMasks.Reserve( Mesh.GetFacesCount() )
238 Вызывает RawMesh.WedgeIndices.Reserve( Mesh.GetFacesCount() * 3 )
239 Вызывает RawMesh.WedgeTangentZ.Reserve( Mesh.GetFacesCount() * 3 )
241 Цикл — for ( int32 FaceIndex = 0; FaceIndex < Mesh.GetFacesCount(); ++FaceIndex )
243   Объявляет — int32 Vertex1;
244   Объявляет — int32 Vertex2;
245   Объявляет — int32 Vertex3;
246   Объявляет — int32 MaterialId;
248   Вызывает Mesh.GetFace( FaceIndex, Vertex1, Vertex2, Vertex3, MaterialId )
250   Вызывает RawMesh.FaceMaterialIndices.Add( MaterialId )
251   Вызывает RawMesh.FaceSmoothingMasks.Add( Mesh.GetFaceSmoothingMask( FaceIndex ) )
253   Вызывает RawMesh.WedgeIndices.Add( Vertex1 )
254   Вызывает RawMesh.WedgeIndices.Add( Vertex2 )
255   Вызывает RawMesh.WedgeIndices.Add( Vertex3 )
257   Цикл — for ( int32 j = 0; j < 3; ++j )
259     Вызывает RawMesh.WedgeTangentZ.Add( Mesh.GetNormal( FaceIndex * 3 + j ) )
263 Цикл — for ( int32 UVChannel = 0; UVChannel < FMath::Min( Mesh.GetUVChannelsCount(), (int32)MAX_MESH_TEXTURE_COORDS ) ; ++UVChannel )
265   Вызывает RawMesh.WedgeTexCoords[ UVChannel ].Reserve( Mesh.GetFacesCount() * 3 )
267   Цикл — for ( int32 FaceIndex = 0; FaceIndex < Mesh.GetFacesCount(); ++FaceIndex )
269     Объявляет — int32 UVIndex1;
270     Объявляет — int32 UVIndex2;
271     Объявляет — int32 UVIndex3;
273     Вызывает Mesh.GetFaceUV( FaceIndex, UVChannel, UVIndex1, UVIndex2, UVIndex3 )
275     Вызывает RawMesh.WedgeTexCoords[ UVChannel ].Add( FVector2f(Mesh.GetUV( UVChannel, UVIndex1 )) )
276     Вызывает RawMesh.WedgeTexCoords[ UVChannel ].Add( FVector2f(Mesh.GetUV( UVChannel, UVIndex2 )) )
277     Вызывает RawMesh.WedgeTexCoords[ UVChannel ].Add( FVector2f(Mesh.GetUV( UVChannel, UVIndex3 )) )
282 Вызывает RawMesh.WedgeColors.Reserve( Mesh.GetVertexColorCount() )
283 Цикл — for ( int32 i = 0; i < Mesh.GetVertexColorCount(); i++ )
285   Вызывает RawMesh.WedgeColors.Add( Mesh.GetVertexColor( i ) )
289 Если (bValidateRawMesh && !RawMesh.IsValid())
291   Вызывает RawMesh.Empty()
292   Возвращает false
295 Возвращает true
```

<a id="sym-1279312"></a>

## FDatasmithMeshUtils::ToMeshDescription

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 298 · function

```
bool FDatasmithMeshUtils::ToMeshDescription(FDatasmithMesh & DsMesh,FMeshDescription & MeshDescription,EUvGenerationPolicy UvGen)
```

AST · строки 298–367

```
300 Объявляет — FRawMesh RawMesh;
301 Объявляет — bool bGenerateDefaultUvs = DsMesh.GetUVChannelsCount() == 0 && UvGen != EUvGenerationPolicy::Ignore;
302 Если (bGenerateDefaultUvs)
304   Вызывает DsMesh.AddUVChannel()
305   Вызывает DsMesh.SetUVCount(0, 1)
308 Если (!ToRawMesh(DsMesh, RawMesh))
310   Возвращает false
319 Объявляет — TMap<int32, FName> MaterialMap;
320 Объявляет — TSet<int32> MaterialIds{RawMesh.FaceMaterialIndices};
322 Объявляет — int32* Min = Algo::MinElement(MaterialIds);
323 Объявляет — int32* Max = Algo::MaxElement(MaterialIds);
324 Объявляет — bool bCanUseIdsDirectly = Min && Max && *Min == 0 && *Max == MaterialIds.Num()-1;
326 Если (bCanUseIdsDirectly)
328   Перебор — for (int32 MaterialId : MaterialIds)
330     Вызывает MaterialMap.Add(MaterialId, *FString::FromInt(MaterialId))
333 Иначе
335   Объявляет — TMap<int32, int32> IDsToIndices;
336   Перебор — for (int32 MaterialId : MaterialIds)
338     Объявляет — int32 MaterialIndex = MaterialMap.Num();
339     Вызывает IDsToIndices.Add(MaterialId, MaterialIndex)
341     Вызывает MaterialMap.Add(MaterialIndex, *FString::FromInt(MaterialId))
343   Перебор — for (auto& OldId : RawMesh.FaceMaterialIndices)
345     Записывает в OldId значение IDsToIndices[OldId]
349 Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
350 Вызывает Attributes.Register()
351 Вызывает FStaticMeshOperations::ConvertFromRawMesh(RawMesh, MeshDescription, MaterialMap)
353 Если (bGenerateDefaultUvs)
355   Объявляет — FBox MeshBoundingBox = MeshDescription.ComputeBoundingBox();
356   Объявляет — FUVMapParameters UVParameters(MeshBoundingBox.GetCenter(), FQuat::Identity, MeshBoundingBox.GetSize(), FVector::OneVector, FVector2D::UnitVector);
357   Объявляет — TMap<FVertexInstanceID, FVector2D> TexCoords;
358   Вызывает FStaticMeshOperations::GenerateBoxUV(MeshDescription, UVParameters, TexCoords)
360   Объявляет — TVertexInstanceAttributesRef<FVector2f> UVs = FStaticMeshAttributes(MeshDescription).GetVertexInstanceUVs();
361   Перебор — for (const auto& Pair : TexCoords)
363     Вызывает UVs.Set(Pair.Key, 0, (FVector2f)Pair.Value)
366 Возвращает true
```

<a id="sym-1279313"></a>

## FDatasmithMeshUtils::IsUVChannelValid

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 369 · function

```
bool FDatasmithMeshUtils::IsUVChannelValid(const FDatasmithMesh & DsMesh,const int32 Channel)
```

AST · строки 369–392

```
371 Цикл — for (int32 FaceIndex = 0, FacesCount = DsMesh.GetFacesCount(); FaceIndex < FacesCount; ++FaceIndex)
373   Объявляет — int32 UV[3];
374   Вызывает DsMesh.GetFaceUV(FaceIndex, Channel, UV[0], UV[1], UV[2])
376   Объявляет — FVector2D UVCoords[3] = { DsMesh.GetUV(Channel, UV[0]), DsMesh.GetUV(Channel, UV[1]), DsMesh.GetUV(Channel, UV[2]) };
381   Объявляет — float TriangleArea = FMath::Abs(((UVCoords[0].X * (UVCoords[1].Y - UVCoords[2].Y)) + (UVCoords[1].X * (UVCoords[2].Y - UVCoords[0].Y)) + (UVCoords[2].X * (UVCoords[0].Y - UVCoords[1].Y))) * 0.5f);
385   Если (TriangleArea <= SMALL_NUMBER)
387     Возвращает false
391 Возвращает true
```

<a id="sym-1279314"></a>

## CreateDefaultUVs

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 394 · function

```
void CreateDefaultUVs(FDatasmithMesh & Mesh)
```

AST · строки 394–446

```
396 Если ( Mesh.GetUVChannelsCount() > 0 )
398   Завершает вызов без значения
402 Объявляет — FMeshDescription MeshDescription;
403 Вызывает FStaticMeshAttributes(MeshDescription).Register()
404 Вызывает FDatasmithMeshUtils::ToMeshDescription(Mesh, MeshDescription, FDatasmithMeshUtils::Ignore)
405 Объявляет — FUVMapParameters UVParameters( FVector(Mesh.GetExtents().GetCenter()), FQuat::Identity, FVector(Mesh.GetExtents().GetSize()), FVector::OneVector, FVector2D::UnitVector );
412 Объявляет — TMap<FVertexInstanceID, FVector2D> TexCoords;
413 Вызывает FStaticMeshOperations::GenerateBoxUV(MeshDescription, UVParameters, TexCoords)
416 Объявляет — TMap<FVector2D, TArray<int32>> UniqueTexCoordMap;
417 Перебор — for (const TPair<FVertexInstanceID, FVector2D>& Pair : TexCoords)
419   Объявляет — TArray<int32>& MappedIndices = UniqueTexCoordMap.FindOrAdd(Pair.Value);
420   Вызывает MappedIndices.Add(Pair.Key.GetValue())
424 Вызывает Mesh.AddUVChannel()
425 Вызывает Mesh.SetUVCount(0, UniqueTexCoordMap.Num())
426 Объявляет — int32 UVIndex = 0;
427 Объявляет — TArray<int32> IndicesMapping;
428 Вызывает IndicesMapping.AddZeroed(TexCoords.Num())
429 Перебор — for (const TPair<FVector2D, TArray<int32>>& UniqueCoordPair : UniqueTexCoordMap)
431   Вызывает Mesh.SetUV(0, UVIndex, UniqueCoordPair.Key.X, UniqueCoordPair.Key.Y)
432   Перебор — for (int32 IndicesIndex : UniqueCoordPair.Value)
434     Записывает в IndicesMapping[IndicesIndex] значение UVIndex
436   Операция — UVIndex++
440 Цикл — for (int32 FaceIndex = 0; FaceIndex < Mesh.GetFacesCount(); ++FaceIndex)
442   Объявляет — const int32 IndicesOffset = FaceIndex * 3;
443   Вызывает check(IndicesOffset + 2 < IndicesMapping.Num())
444   Вызывает Mesh.SetFaceUV(FaceIndex, 0, IndicesMapping[IndicesOffset + 0], IndicesMapping[IndicesOffset + 1], IndicesMapping[IndicesOffset + 2])
```

<a id="sym-1279315"></a>

## FDatasmithMeshUtils::CreateDefaultUVsWithLOD

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 448 · function

```
void FDatasmithMeshUtils::CreateDefaultUVsWithLOD(FDatasmithMesh & Mesh)
```

AST · строки 448–459

```
450 Вызывает CreateDefaultUVs( Mesh )
452 Цикл — for ( int32 LODIndex = 0; LODIndex < Mesh.GetLODsCount(); ++LODIndex )
454   Если ( FDatasmithMesh* LODMesh = Mesh.GetLOD( LODIndex ) )
456     Вызывает CreateDefaultUVs( *LODMesh )
```

<a id="sym-1279316"></a>

## FDatasmithMeshUtils::ExtractVertexPositions

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 461 · function

```
void FDatasmithMeshUtils::ExtractVertexPositions(const FMeshDescription & Mesh,TArray<FVector3f> & OutPositions)
```

AST · строки 461–473

```
463 Объявляет — FStaticMeshConstAttributes Attributes(Mesh);
464 Объявляет — const TVertexAttributesConstRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
465 Если (VertexPositions.IsValid())
467   Вызывает OutPositions.Reserve(VertexPositions.GetNumElements())
468   Перебор — for (const FVertexID VertexID : Mesh.Vertices().GetElementIDs())
470     Вызывает OutPositions.Add(VertexPositions[VertexID])
```

<a id="sym-1279317"></a>

## FDatasmithTextureUtils::CalculateTextureHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 475 · function

```
bool FDatasmithTextureUtils::CalculateTextureHash(const TSharedPtr<class IDatasmithTextureElement> & TextureElement)
```

AST · строки 475–487

```
477 Если (TextureElement)
479   Объявляет — TUniquePtr<FArchive> Archive(IFileManager::Get().CreateFileReader(TextureElement->GetFile()));
480   Если (Archive)
482     Вызывает TextureElement->SetFileHash(FMD5Hash::HashFileFromArchive(Archive.Get()))
483     Возвращает true
486 Возвращает false
```

<a id="sym-1279318"></a>

## FDatasmithTextureUtils::CalculateTextureHashes

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 489 · function

```
void FDatasmithTextureUtils::CalculateTextureHashes(const TSharedPtr<IDatasmithScene> & Scene)
```

AST · строки 489–498

```
491 Если (Scene)
493   Цикл — for (int i = 0; i < Scene->GetTexturesCount(); ++i)
495     Вызывает CalculateTextureHash(Scene->GetTexture(i))
```

<a id="sym-1279319"></a>

## FDatasmithAnimationUtils::GetChannelTypeComponents

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 500 · function

```
ETransformChannelComponents FDatasmithAnimationUtils::GetChannelTypeComponents(EDatasmithTransformChannels Channels,EDatasmithTransformType TransformType)
```

AST · строки 500–530

```
502 Операция — static_assert((uint16)EDatasmithTransformChannels::TranslationX == 0x001, "INVALID_ENUM_VALUE");
503 Операция — static_assert((uint16)EDatasmithTransformChannels::TranslationY == 0x002, "INVALID_ENUM_VALUE");
504 Операция — static_assert((uint16)EDatasmithTransformChannels::TranslationZ == 0x004, "INVALID_ENUM_VALUE");
505 Операция — static_assert((uint16)EDatasmithTransformChannels::RotationX == 0x008, "INVALID_ENUM_VALUE");
506 Операция — static_assert((uint16)EDatasmithTransformChannels::RotationY == 0x010, "INVALID_ENUM_VALUE");
507 Операция — static_assert((uint16)EDatasmithTransformChannels::RotationZ == 0x020, "INVALID_ENUM_VALUE");
508 Операция — static_assert((uint16)EDatasmithTransformChannels::ScaleX == 0x040, "INVALID_ENUM_VALUE");
509 Операция — static_assert((uint16)EDatasmithTransformChannels::ScaleY == 0x080, "INVALID_ENUM_VALUE");
510 Операция — static_assert((uint16)EDatasmithTransformChannels::ScaleZ == 0x100, "INVALID_ENUM_VALUE");
512 Объявляет — ETransformChannelComponents Result = ETransformChannelComponents::None;
514 Выбор ветви — switch (TransformType)
516   Ветка EDatasmithTransformType::Translation
517     Обновляет Result операцией |= с (ETransformChannelComponents) (((uint16)Channels) & 0xFF)
518     Выходит из ближайшего цикла или switch — break;
519   Ветка EDatasmithTransformType::Rotation
520     Обновляет Result операцией |= с (ETransformChannelComponents) (((uint16)Channels >> 3) & 0xFF)
521     Выходит из ближайшего цикла или switch — break;
522   Ветка EDatasmithTransformType::Scale
523     Обновляет Result операцией |= с (ETransformChannelComponents) (((uint16)Channels >> 6) & 0xFF)
524     Выходит из ближайшего цикла или switch — break;
525   Ветка default
526     Выходит из ближайшего цикла или switch — break;
529 Возвращает Result
```

<a id="sym-1279320"></a>

## FDatasmithAnimationUtils::SetChannelTypeComponents

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 532 · function

```
EDatasmithTransformChannels FDatasmithAnimationUtils::SetChannelTypeComponents(ETransformChannelComponents Components,EDatasmithTransformType TransformType)
```

AST · строки 532–552

```
534 Объявляет — EDatasmithTransformChannels Result = EDatasmithTransformChannels::None;
536 Выбор ветви — switch (TransformType)
538   Ветка EDatasmithTransformType::Translation
539     Обновляет Result операцией |= с (EDatasmithTransformChannels) ((uint16)Components)
540     Выходит из ближайшего цикла или switch — break;
541   Ветка EDatasmithTransformType::Rotation
542     Обновляет Result операцией |= с (EDatasmithTransformChannels) ((uint16)Components << 3)
543     Выходит из ближайшего цикла или switch — break;
544   Ветка EDatasmithTransformType::Scale
545     Обновляет Result операцией |= с (EDatasmithTransformChannels) ((uint16)Components << 6)
546     Выходит из ближайшего цикла или switch — break;
547   Ветка default
548     Выходит из ближайшего цикла или switch — break;
551 Возвращает Result
```

<a id="sym-1279321"></a>

## DatasmithSceneUtilsImpl::GetAllActorsChildRecursive

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 557 · function

```
void DatasmithSceneUtilsImpl::GetAllActorsChildRecursive(const TSharedPtr<IDatasmithActorElement> & ActorElement,EDatasmithElementType ElementType,TArray<TSharedPtr<IElementType>> & OutResult)
```

AST · строки 557–569

```
559 Если (ActorElement->IsA(ElementType))
561   Вызывает OutResult.Add(StaticCastSharedPtr<IElementType>(ActorElement))
564 Объявляет — const int32 ChildrenCount = ActorElement->GetChildrenCount();
565 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildrenCount; ++ChildIndex)
567   Вызывает DatasmithSceneUtilsImpl::GetAllActorsChildRecursive(ActorElement->GetChild(ChildIndex), ElementType, OutResult)
```

<a id="sym-1279322"></a>

## DatasmithSceneUtilsImpl::GetAllActorsChildRecursive

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 572 · function

```
void DatasmithSceneUtilsImpl::GetAllActorsChildRecursive(const TSharedPtr<IDatasmithScene> & Scene,EDatasmithElementType ElementType,TArray<TSharedPtr<IElementType>> & OutResult)
```

AST · строки 572–579

```
574 Объявляет — const int32 ActorsCount = Scene->GetActorsCount();
575 Цикл — for (int32 ActorIndex = 0; ActorIndex < ActorsCount; ++ActorIndex)
577   Вызывает DatasmithSceneUtilsImpl::GetAllActorsChildRecursive(Scene->GetActor(ActorIndex), ElementType, OutResult)
```

<a id="sym-1279323"></a>

## FDatasmithSceneUtils::GetAllCameraActorsFromScene

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 582 · function

```
TArray<TSharedPtr<IDatasmithCameraActorElement>> FDatasmithSceneUtils::GetAllCameraActorsFromScene(const TSharedPtr<IDatasmithScene> & Scene)
```

AST · строки 582–592

```
584 Объявляет — TArray<TSharedPtr<IDatasmithCameraActorElement>> Result;
585 Если (Scene)
587   Вызывает Result.Reserve(Scene->GetActorsCount())
588   Вызывает DatasmithSceneUtilsImpl::GetAllActorsChildRecursive(Scene, EDatasmithElementType::Camera, Result)
591 Возвращает Result
```

<a id="sym-1279324"></a>

## FDatasmithSceneUtils::GetAllLightActorsFromScene

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 594 · function

```
TArray<TSharedPtr<IDatasmithLightActorElement>> FDatasmithSceneUtils::GetAllLightActorsFromScene(const TSharedPtr<IDatasmithScene> & Scene)
```

AST · строки 594–604

```
596 Объявляет — TArray<TSharedPtr<IDatasmithLightActorElement>> Result;
597 Если (Scene)
599   Вызывает Result.Reserve(Scene->GetActorsCount())
600   Вызывает DatasmithSceneUtilsImpl::GetAllActorsChildRecursive(Scene, EDatasmithElementType::Light, Result)
603 Возвращает Result
```

<a id="sym-1279325"></a>

## FDatasmithSceneUtils::GetAllMeshActorsFromScene

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 606 · function

```
TArray<TSharedPtr<IDatasmithMeshActorElement>> FDatasmithSceneUtils::GetAllMeshActorsFromScene(const TSharedPtr<IDatasmithScene> & Scene)
```

AST · строки 606–616

```
608 Объявляет — TArray<TSharedPtr<IDatasmithMeshActorElement>> Result;
609 Если (Scene)
611   Вызывает Result.Reserve(Scene->GetActorsCount())
612   Вызывает DatasmithSceneUtilsImpl::GetAllActorsChildRecursive(Scene, EDatasmithElementType::StaticMeshActor, Result)
615 Возвращает Result
```

<a id="sym-1279326"></a>

## FDatasmithSceneUtils::GetAllCustomActorsFromScene

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 618 · function

```
TArray<TSharedPtr<IDatasmithCustomActorElement>> FDatasmithSceneUtils::GetAllCustomActorsFromScene(const TSharedPtr<IDatasmithScene> & Scene)
```

AST · строки 618–627

```
620 Объявляет — TArray<TSharedPtr<IDatasmithCustomActorElement>> Result;
621 Если (Scene)
623   Вызывает Result.Reserve(Scene->GetActorsCount())
624   Вызывает DatasmithSceneUtilsImpl::GetAllActorsChildRecursive(Scene, EDatasmithElementType::CustomActor, Result)
626 Возвращает Result
```

<a id="sym-1279327"></a>

## DatasmithSceneUtilsImpl::FindActorHierarchy

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 631 · function

```
bool DatasmithSceneUtilsImpl::FindActorHierarchy(const TSharedPtr<IDatasmithActorElement> & ActorElement,const TSharedPtr<IDatasmithActorElement> & ToFind,FDatasmithSceneUtils::TActorHierarchy & OutHierarchy)
```

AST · строки 631–651

```
633 Если (ActorElement == ToFind)
635   Возвращает true
638 Объявляет — int32 ChildrenCount = ActorElement->GetChildrenCount();
639 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildrenCount; ++ChildIndex)
641   Объявляет — const TSharedPtr< IDatasmithActorElement > Child = ActorElement->GetChild(ChildIndex);
643   Объявляет — bool bFound = FindActorHierarchy(Child, ToFind, OutHierarchy);
644   Если (bFound)
646     Вызывает OutHierarchy.Add(ActorElement)
647     Возвращает true
650 Возвращает false
```

<a id="sym-1279328"></a>

## FDatasmithSceneUtils::FindActorHierarchy

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 654 · function

```
bool FDatasmithSceneUtils::FindActorHierarchy(const IDatasmithScene * Scene,const TSharedPtr<IDatasmithActorElement> & ToFind,TActorHierarchy & OutHierarchy)
```

AST · строки 654–678

```
656 Объявляет — bool bResult = false;
657 Вызывает OutHierarchy.Reset()
658 Если (Scene != nullptr && ToFind.IsValid())
660   Объявляет — const int32 ActorsCount = Scene->GetActorsCount();
661   Цикл — for (int32 ActorIndex = 0; ActorIndex < ActorsCount; ++ActorIndex)
663     Объявляет — const TSharedPtr< IDatasmithActorElement>& ActorElement = Scene->GetActor(ActorIndex);
664     Записывает в bResult значение DatasmithSceneUtilsImpl::FindActorHierarchy(ActorElement, ToFind, OutHierarchy)
665     Если (bResult)
667       Вызывает OutHierarchy.Add(ActorElement)
668       Выходит из ближайшего цикла или switch — break;
673 Если (bResult)
675   Вызывает Algo::Reverse(OutHierarchy)
677 Возвращает bResult
```

<a id="sym-1279329"></a>

## FDatasmithSceneUtils::IsMaterialIDUsedInScene

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 680 · function

```
bool FDatasmithSceneUtils::IsMaterialIDUsedInScene(const TSharedPtr<IDatasmithScene> & Scene,const TSharedPtr<IDatasmithMaterialIDElement> & MaterialElement)
```

AST · строки 680–709

```
682 Если (!Scene)
684   Возвращает false
687 Объявляет — TArray<TSharedPtr<IDatasmithMeshActorElement>> AllMeshActors = FDatasmithSceneUtils::GetAllMeshActorsFromScene(Scene);
688 Перебор — for (const TSharedPtr<IDatasmithMeshActorElement>& MeshActor : AllMeshActors)
690   Объявляет — const int32 MaterialCount = MeshActor->GetMaterialOverridesCount();
691   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialCount; ++MaterialIndex)
693     Если (MeshActor->GetMaterialOverride(MaterialIndex) == MaterialElement)
695       Возвращает true
700 Объявляет — TArray<TSharedPtr<IDatasmithLightActorElement>> AllLightActors = FDatasmithSceneUtils::GetAllLightActorsFromScene(Scene);
701 Перебор — for (const TSharedPtr<IDatasmithLightActorElement>& LightActor : AllLightActors)
703   Если (LightActor->GetLightFunctionMaterial() == MaterialElement)
705     Возвращает true
708 Возвращает false
```

<a id="sym-1279330"></a>

## FDatasmithSceneUtils::IsPostProcessUsedInScene

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 711 · function

```
bool FDatasmithSceneUtils::IsPostProcessUsedInScene(const TSharedPtr<IDatasmithScene> & Scene,const TSharedPtr<IDatasmithPostProcessElement> & PostProcessElement)
```

AST · строки 711–732

```
713 Если (!Scene)
715   Возвращает false
718 Если (Scene->GetPostProcess() == PostProcessElement)
720   Возвращает true
723 Объявляет — TArray<TSharedPtr<IDatasmithCameraActorElement>> AllCameraActors = GetAllCameraActorsFromScene(Scene);
724 Перебор — for (const TSharedPtr<IDatasmithCameraActorElement>& CameraActor : AllCameraActors)
726   Если (CameraActor->GetPostProcess() == PostProcessElement)
728     Возвращает true
731 Возвращает false
```

<a id="sym-1279331"></a>

## DatasmithSceneUtilsImpl::FixIesTextures

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 736 · function

```
void DatasmithSceneUtilsImpl::FixIesTextures(IDatasmithScene & Scene,const TSharedPtr<IDatasmithActorElement> & InActor)
```

AST · строки 736–790

```
738 Если (InActor->IsA(EDatasmithElementType::Light))
740   Объявляет — TSharedPtr<IDatasmithLightActorElement> LightActor = StaticCastSharedPtr< IDatasmithLightActorElement >(InActor);
742   Объявляет — FString IESFilePath(LightActor->GetIesFile());
744   Если (!IESFilePath.IsEmpty() && FCString::Strlen(LightActor->GetIesTexturePathName()) == 0)
746     Объявляет — FString TextureName = FDatasmithUtils::SanitizeObjectName(FPaths::GetBaseFilename(IESFilePath) + TEXT("_IES"));
747     Объявляет — TSharedPtr<IDatasmithTextureElement> TexturePtr;
749     Цикл — for (int32 Index = 0; Index < Scene.GetTexturesCount(); ++Index)
751       Если (TextureName.Equals(Scene.GetTexture(Index)->GetName()))
753         Записывает в TexturePtr значение Scene.GetTexture(Index)
754         Выходит из ближайшего цикла или switch — break;
758     Если (!TexturePtr.IsValid())
761       Записывает в TexturePtr значение FDatasmithSceneFactory::CreateTexture(*TextureName)
764       Вызывает TexturePtr->SetLabel(*TextureName)
767       Вызывает TexturePtr->SetTextureMode(EDatasmithTextureMode::Ies)
770       Вызывает TexturePtr->SetFile(*IESFilePath)
773       Вызывает Scene.AddTexture(TexturePtr)
777     Вызывает LightActor->SetUseIes(true)
780     Вызывает LightActor->SetIesTexturePathName(TexturePtr->GetName())
781     Вызывает LightActor->SetIesFile(TEXT(""))
785 Объявляет — int32 ChildrenCount = InActor->GetChildrenCount();
786 Цикл — for (int32 i = 0; i < ChildrenCount; ++i)
788   Вызывает FixIesTextures(Scene, InActor->GetChild(i))
```

<a id="sym-1279332"></a>

## DatasmithSceneUtilsImpl::GetTextureModeFromPropertyName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 792 · function

```
EDatasmithTextureMode DatasmithSceneUtilsImpl::GetTextureModeFromPropertyName(const FString & PropertyName)
```

AST · строки 792–808

```
794 Если (PropertyName.Find(TEXT("BUMP")) != INDEX_NONE)
796   Возвращает EDatasmithTextureMode::Bump
798 Иначе
798   Если (PropertyName.Find(TEXT("SPECULAR")) != INDEX_NONE)
800     Возвращает EDatasmithTextureMode::Specular
802   Иначе
802     Если (PropertyName.Find(TEXT("NORMAL")) != INDEX_NONE)
804       Возвращает EDatasmithTextureMode::Normal
807 Возвращает EDatasmithTextureMode::Diffuse
```

<a id="sym-1279333"></a>

## DatasmithSceneUtilsImpl::CheckMaterialInstanceTextures

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 810 · function

```
void DatasmithSceneUtilsImpl::CheckMaterialInstanceTextures(IDatasmithScene & Scene)
```

AST · строки 810–856

```
812 Объявляет — TSet<FString> ProcessedTextures;
814 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
817 Цикл — for( int32 MaterialIndex = 0; MaterialIndex < Scene.GetMaterialsCount(); ++MaterialIndex )
819   Объявляет — const TSharedPtr< IDatasmithBaseMaterialElement >& BaseMaterial = Scene.GetMaterial( MaterialIndex );
821   Если ( BaseMaterial->IsA( EDatasmithElementType::MaterialInstance ) )
823     Объявляет — const TSharedPtr< IDatasmithMaterialInstanceElement >& Material = StaticCastSharedPtr< IDatasmithMaterialInstanceElement >( BaseMaterial );
825     Цикл — for ( int32 i = 0; i < Material->GetPropertiesCount(); ++i )
827       Объявляет — TSharedPtr< IDatasmithKeyValueProperty > Property = Material->GetProperty(i);
829       Если (Property->GetPropertyType() == EDatasmithKeyValuePropertyType::Texture && FCString::Strlen(Property->GetValue()) > 0)
831         Объявляет — FString TexturePathName = Property->GetValue();
834         Если (TexturePathName[0] != '/' && PlatformFile.FileExists( *TexturePathName ))
837           Если (ProcessedTextures.Find(TexturePathName) == nullptr)
840             Объявляет — TSharedPtr< IDatasmithTextureElement > TextureElement = FDatasmithSceneFactory::CreateTexture(*FPaths::GetBaseFilename(TexturePathName));
842             Вызывает TextureElement->SetTextureMode( GetTextureModeFromPropertyName(Property->GetName()) )
843             Вызывает TextureElement->SetFile( *TexturePathName )
845             Вызывает Scene.AddTexture( TextureElement )
847             Вызывает ProcessedTextures.Add(TexturePathName)
850           Вызывает Property->SetValue( *FPaths::GetBaseFilename(TexturePathName) )
```

<a id="sym-1279334"></a>

## DatasmithSceneUtilsImpl::CleanUpEnvironments

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 858 · function

```
void DatasmithSceneUtilsImpl::CleanUpEnvironments(TSharedPtr<IDatasmithScene> Scene)
```

AST · строки 858–915

```
860 Если (!Scene)
862   Завершает вызов без значения
866 Цикл — for (int32 Index = Scene->GetActorsCount() - 1; Index >= 0; --Index)
868   Если ( Scene->GetActor(Index)->IsA( EDatasmithElementType::EnvironmentLight ) )
870     Объявляет — TSharedPtr< IDatasmithEnvironmentElement > EnvironmentElement = StaticCastSharedPtr< IDatasmithEnvironmentElement >( Scene->GetActor(Index) );
872     Если ( EnvironmentElement->GetEnvironmentComp()->GetMode() != EDatasmithCompMode::Regular || EnvironmentElement->GetEnvironmentComp()->GetParamSurfacesCount() != 1 )
874       Вызывает UE_LOGF(LogDatasmith, Warning, "Environment %ls removed because it is not supported yet", EnvironmentElement->GetName())
875       Вызывает Scene->RemoveActor( EnvironmentElement, EDatasmithActorRemovalRule::RemoveChildren )
877     Иначе
877       Если ( !EnvironmentElement->GetEnvironmentComp()->GetUseTexture(0) )
879         Вызывает UE_LOGF(LogDatasmith, Warning, "Environment %ls removed because it is not supported yet", EnvironmentElement->GetName())
880         Вызывает Scene->RemoveActor( EnvironmentElement, EDatasmithActorRemovalRule::RemoveChildren )
886 Цикл — for ( int32 Index = Scene->GetActorsCount() - 1; Index >= 0; --Index )
888   Если ( Scene->GetActor(Index)->IsA( EDatasmithElementType::EnvironmentLight ) )
890     Объявляет — TSharedPtr< IDatasmithEnvironmentElement > EnvironmentElement = StaticCastSharedPtr< IDatasmithEnvironmentElement >( Scene->GetActor(Index) );
892     Объявляет — bool bIsIlluminationMap = EnvironmentElement->GetIsIlluminationMap();
894     Объявляет — bool bIsADuplicate = false;
895     Цикл — for ( int32 PastIndex = 0; PastIndex < Index; ++PastIndex )
897       Если (Scene->GetActor(PastIndex)->IsA(EDatasmithElementType::EnvironmentLight))
899         Объявляет — TSharedPtr< IDatasmithEnvironmentElement > PreviousEnvElement = StaticCastSharedPtr< IDatasmithEnvironmentElement >( Scene->GetActor(PastIndex) );
900         Если (PreviousEnvElement->GetIsIlluminationMap() == bIsIlluminationMap)
902           Записывает в bIsADuplicate значение true
903           Выходит из ближайшего цикла или switch — break;
908     Если ( bIsADuplicate )
910       Вызывает UE_LOGF(LogDatasmith, Warning, "Environment %ls removed because only one environment of its type is supported", EnvironmentElement->GetName())
911       Вызывает Scene->RemoveActor( EnvironmentElement, EDatasmithActorRemovalRule::RemoveChildren )
```

<a id="sym-1279335"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::FDatasmithSceneCleaner

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 933 · function

```
DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::FDatasmithSceneCleaner(TSharedPtr<IDatasmithScene> InScene)
```

AST · строки 933–936

```
934 Инициализирует — : Scene(InScene)
935 Пустое тело функции.
```

<a id="sym-1279336"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanMaterialIDElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 938 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanMaterialIDElement(const IDatasmithMaterialIDElement * MaterialIDElement)
```

AST · строки 938–949

```
940 Если (MaterialIDElement)
942   Если (TSharedPtr<IDatasmithElement>* MaterialElementPtr = AssetElementMapping.Find(MaterialPrefix + MaterialIDElement->GetName()))
944     Объявляет — TSharedPtr<IDatasmithBaseMaterialElement> MaterialElement = StaticCastSharedPtr<IDatasmithBaseMaterialElement>(*MaterialElementPtr);
946     Вызывает ReferencedMaterials.Add(MaterialElement)
```

<a id="sym-1279337"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanMeshActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 951 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanMeshActorElement(IDatasmithMeshActorElement * MeshActorElement)
```

AST · строки 951–977

```
953 Если (FCString::Strlen(MeshActorElement->GetStaticMeshPathName()) == 0)
955   Завершает вызов без значения
958 Объявляет — FString StaticMeshPathName(MeshActorElement->GetStaticMeshPathName());
961 Если (StaticMeshPathName[0] == '/')
963   Завершает вызов без значения
966 Если (TSharedPtr<IDatasmithElement>* MeshElementPtr = AssetElementMapping.Find(MeshPrefix + StaticMeshPathName))
968   Объявляет — TSharedPtr<IDatasmithMeshElement> MeshElement = StaticCastSharedPtr<IDatasmithMeshElement>(*MeshElementPtr);
970   Вызывает ReferencedMeshes.Add(MeshElement)
972   Цикл — for (int32 Index = 0; Index < MeshActorElement->GetMaterialOverridesCount(); ++Index)
974     Вызывает ScanMaterialIDElement( MeshActorElement->GetMaterialOverride(Index).Get() )
```

<a id="sym-1279338"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanLightActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 979 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanLightActorElement(IDatasmithLightActorElement * LightActorElement)
```

AST · строки 979–995

```
981 Если (LightActorElement->GetUseIes() && FCString::Strlen(LightActorElement->GetIesTexturePathName()) > 0)
983   Объявляет — FString TexturePathName(LightActorElement->GetIesTexturePathName());
985   Если (TexturePathName[0] != '/')
987     Если (TSharedPtr<IDatasmithElement>* TextureElementPtr = AssetElementMapping.Find(TexturePrefix + TexturePathName))
989       Вызывает ReferencedTextures.Add((*TextureElementPtr)->GetName())
994 Вызывает ScanMaterialIDElement( LightActorElement->GetLightFunctionMaterial().Get() )
```

<a id="sym-1279339"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanDecalActorElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 997 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanDecalActorElement(IDatasmithDecalActorElement * DecalActorElement)
```

AST · строки 997–1007

```
999 Если (const TCHAR* DecalMaterialName = DecalActorElement->GetDecalMaterialPathName())
1001   Если (TSharedPtr<IDatasmithElement>* MaterialElementPtr = AssetElementMapping.Find(MaterialPrefix + DecalMaterialName))
1003     Объявляет — TSharedPtr<IDatasmithBaseMaterialElement> MaterialElement = StaticCastSharedPtr<IDatasmithBaseMaterialElement>(*MaterialElementPtr);
1004     Вызывает ReferencedMaterials.Add(MaterialElement)
```

<a id="sym-1279340"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ParseSceneActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1009 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ParseSceneActor(const TSharedPtr<IDatasmithActorElement> & ActorElement)
```

AST · строки 1009–1035

```
1011 Если (!ActorElement.IsValid())
1013   Завершает вызов без значения
1016 Вызывает ActorsInScene.Add(ActorElement->GetName())
1018 Если (ActorElement->IsA(EDatasmithElementType::StaticMeshActor))
1020   Вызывает ScanMeshActorElement(static_cast<IDatasmithMeshActorElement*>(ActorElement.Get()))
1022 Иначе
1022   Если (ActorElement->IsA(EDatasmithElementType::Light))
1024     Вызывает ScanLightActorElement(static_cast<IDatasmithLightActorElement*>(ActorElement.Get()))
1026   Иначе
1026     Если (ActorElement->IsA(EDatasmithElementType::Decal))
1028       Вызывает ScanDecalActorElement(static_cast<IDatasmithDecalActorElement*>(ActorElement.Get()))
1031 Цикл — for (int32 Index = 0; Index < ActorElement->GetChildrenCount(); ++Index)
1033   Вызывает ParseSceneActor( ActorElement->GetChild(Index) )
```

<a id="sym-1279341"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanMeshElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1037 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanMeshElement(TSharedPtr<IDatasmithMeshElement> & MeshElement)
```

AST · строки 1037–1043

```
1039 Цикл — for (int32 Index = 0; Index < MeshElement->GetMaterialSlotCount(); Index++)
1041   Вызывает ScanMaterialIDElement( MeshElement->GetMaterialSlotAt(Index).Get() )
```

<a id="sym-1279342"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanMaterialInstanceElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1045 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanMaterialInstanceElement(IDatasmithMaterialInstanceElement * MaterialElement)
```

AST · строки 1045–1061

```
1047 Цикл — for ( int32 Index = 0; Index < MaterialElement->GetPropertiesCount(); ++Index )
1049   Объявляет — TSharedPtr< IDatasmithKeyValueProperty > Property = MaterialElement->GetProperty(Index);
1051   Если (Property->GetPropertyType() == EDatasmithKeyValuePropertyType::Texture && FCString::Strlen(Property->GetValue()) > 0)
1053     Объявляет — FString TexturePathName = Property->GetValue();
1055     Если (TexturePathName[0] != '/')
1057       Вызывает ReferencedTextures.Add(TexturePathName)
```

<a id="sym-1279343"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanDecalMaterialElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1063 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanDecalMaterialElement(IDatasmithDecalMaterialElement * MaterialElement)
```

AST · строки 1063–1079

```
1065 Если (const TCHAR* DiffuseTextureName = MaterialElement->GetDiffuseTexturePathName())
1067   Если (DiffuseTextureName[0] != '/')
1069     Вызывает ReferencedTextures.Add(DiffuseTextureName)
1072 Если (const TCHAR* NormalTextureName = MaterialElement->GetNormalTexturePathName())
1074   Если (NormalTextureName[0] != '/')
1076     Вызывает ReferencedTextures.Add(NormalTextureName)
```

<a id="sym-1279344"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanPbrMaterialElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1081 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanPbrMaterialElement(IDatasmithUEPbrMaterialElement * MaterialElement)
```

AST · строки 1081–1155

```
1083 Объявляет — TFunction<void(IDatasmithMaterialExpression*)> ParseExpressionElement;
1084 Записывает в ParseExpressionElement значение [this, &ParseExpressionElement](IDatasmithMaterialExpression* ExpressionElement) -> void { if (ExpressionElement) { if (ExpressionElement->IsSubType(EDatasmithMaterialExpressionType::Texture)) { const IDatasmithMaterialExpressionTexture* TextureExpression = static_cast<IDatasmithMaterialExpressionTexture*>(ExpressionElement); if (FCString::Strlen(TextureExpression->GetTexturePathName()) > 0) { FString TexturePathName(TextureExpression->GetTexturePathName()); if (TexturePathName[0] != '/') { this->ReferencedTextures.Add(TexturePathName); } } } else if (ExpressionElement->IsSubType(EDatasmithMaterialExpressionType::Generic)) { const IDatasmithMaterialExpressionGeneric* GenericExpression = static_cast<IDatasmithMaterialExpressionGeneric*>(ExpressionElement); for ( int32 PropertyIndex = 0; PropertyIndex < GenericExpression->GetPropertiesCount(); ++PropertyIndex ) { if ( const TSharedPtr< IDatasmithKeyValueProperty >& Property = GenericExpression->GetProperty( PropertyIndex ) ) { if ( Property->GetPropertyType() == EDatasmithKeyValuePropertyType::Texture ) { this->ReferencedTextures.Add( Property->GetValue() ); } } } } else if (ExpressionElement->IsSubType(EDatasmithMaterialExpressionType::FunctionCall)) { const IDatasmithMaterialExpressionFunctionCall* FunctionExpression = static_cast<IDatasmithMaterialExpressionFunctionCall*>(ExpressionElement); if (FCString::Strlen(FunctionExpression->GetFunctionPathName()) > 0) { FString FunctionPathName(FunctionExpression->GetFunctionPathName()); if (FunctionPathName[0] != '/') { if (TSharedPtr<IDatasmithElement>* MaterialElementPtr = this->AssetElementMapping.Find(MaterialPrefix + FunctionPathName)) { TSharedPtr<IDatasmithBaseMaterialElement> MaterialElement = StaticCastSharedPtr<IDatasmithBaseMaterialElement>(*MaterialElementPtr); this->ReferencedMaterials.Add(MaterialElement); this->ScanPbrMaterialElement(static_cast< IDatasmithUEPbrMaterialElement* >( MaterialElement.Get() )); } } } } for (int32 InputIndex = 0; InputIndex < ExpressionElement->GetInputCount(); ++InputIndex) { ParseExpressionElement(ExpressionElement->GetInput(InputIndex)->GetExpression()); } } }
1141 Вызывает ParseExpressionElement(MaterialElement->GetBaseColor().GetExpression())
1142 Вызывает ParseExpressionElement(MaterialElement->GetSpecular().GetExpression())
1143 Вызывает ParseExpressionElement(MaterialElement->GetNormal().GetExpression())
1144 Вызывает ParseExpressionElement(MaterialElement->GetMetallic().GetExpression())
1145 Вызывает ParseExpressionElement(MaterialElement->GetRoughness().GetExpression())
1146 Вызывает ParseExpressionElement(MaterialElement->GetEmissiveColor().GetExpression())
1147 Вызывает ParseExpressionElement(MaterialElement->GetRefraction().GetExpression())
1148 Вызывает ParseExpressionElement(MaterialElement->GetAmbientOcclusion().GetExpression())
1149 Вызывает ParseExpressionElement(MaterialElement->GetOpacity().GetExpression())
1151 Если ( MaterialElement->GetUseMaterialAttributes() )
1153   Вызывает ParseExpressionElement(MaterialElement->GetMaterialAttributes().GetExpression())
```

<a id="sym-1279345"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanPbrMaterialElement::__anon44055e080102

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1085 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanPbrMaterialElement::__anon44055e080102(IDatasmithMaterialExpression* ExpressionElement)
```

Лямбда AST · строки 1085–1139

```
1084 Захват лямбды — [this, &ParseExpressionElement]
1086 Если (ExpressionElement)
1088   Если (ExpressionElement->IsSubType(EDatasmithMaterialExpressionType::Texture))
1090     Объявляет — const IDatasmithMaterialExpressionTexture* TextureExpression = static_cast<IDatasmithMaterialExpressionTexture*>(ExpressionElement);
1091     Если (FCString::Strlen(TextureExpression->GetTexturePathName()) > 0)
1093       Объявляет — FString TexturePathName(TextureExpression->GetTexturePathName());
1094       Если (TexturePathName[0] != '/')
1096         Вызывает this->ReferencedTextures.Add(TexturePathName)
1100   Иначе
1100     Если (ExpressionElement->IsSubType(EDatasmithMaterialExpressionType::Generic))
1102       Объявляет — const IDatasmithMaterialExpressionGeneric* GenericExpression = static_cast<IDatasmithMaterialExpressionGeneric*>(ExpressionElement);
1104       Цикл — for ( int32 PropertyIndex = 0; PropertyIndex < GenericExpression->GetPropertiesCount(); ++PropertyIndex )
1106         Если ( const TSharedPtr< IDatasmithKeyValueProperty >& Property = GenericExpression->GetProperty( PropertyIndex ) )
1108           Если ( Property->GetPropertyType() == EDatasmithKeyValuePropertyType::Texture )
1110             Вызывает this->ReferencedTextures.Add( Property->GetValue() )
1115     Иначе
1115       Если (ExpressionElement->IsSubType(EDatasmithMaterialExpressionType::FunctionCall))
1117         Объявляет — const IDatasmithMaterialExpressionFunctionCall* FunctionExpression = static_cast<IDatasmithMaterialExpressionFunctionCall*>(ExpressionElement);
1118         Если (FCString::Strlen(FunctionExpression->GetFunctionPathName()) > 0)
1120           Объявляет — FString FunctionPathName(FunctionExpression->GetFunctionPathName());
1121           Если (FunctionPathName[0] != '/')
1123             Если (TSharedPtr<IDatasmithElement>* MaterialElementPtr = this->AssetElementMapping.Find(MaterialPrefix + FunctionPathName))
1125               Объявляет — TSharedPtr<IDatasmithBaseMaterialElement> MaterialElement = StaticCastSharedPtr<IDatasmithBaseMaterialElement>(*MaterialElementPtr);
1127               Вызывает this->ReferencedMaterials.Add(MaterialElement)
1128               Вызывает this->ScanPbrMaterialElement(static_cast< IDatasmithUEPbrMaterialElement* >( MaterialElement.Get() ))
1134   Цикл — for (int32 InputIndex = 0; InputIndex < ExpressionElement->GetInputCount(); ++InputIndex)
1136     Вызывает ParseExpressionElement(ExpressionElement->GetInput(InputIndex)->GetExpression())
```

<a id="sym-1279346"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanCompositeTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1157 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanCompositeTexture(IDatasmithCompositeTexture * CompositeTexture)
```

AST · строки 1157–1184

```
1159 Если ( !CompositeTexture )
1161   Завершает вызов без значения
1164 Цикл — for (int32 i = 0; i < CompositeTexture->GetParamSurfacesCount(); ++i)
1166   Объявляет — const FString Texture = CompositeTexture->GetParamTexture(i);
1168   Если ( !Texture.IsEmpty() && Algo::Find( ReferencedTextures, Texture ) == nullptr )
1170     Вызывает this->ReferencedTextures.Add( Texture )
1171     Вызывает this->ReferencedTextures.Add( Texture + TEXT("_Tex") )
1175 Цикл — for (int32 i = 0; i < CompositeTexture->GetParamMaskSurfacesCount(); i++)
1177   Вызывает ScanCompositeTexture( CompositeTexture->GetParamMaskSubComposite(i).Get() )
1180 Цикл — for (int32 i = 0; i < CompositeTexture->GetParamSurfacesCount(); i++)
1182   Вызывает ScanCompositeTexture( CompositeTexture->GetParamSubComposite(i).Get() )
```

<a id="sym-1279347"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanLegacyMaterialElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1186 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanLegacyMaterialElement(IDatasmithMaterialElement * MaterialElement)
```

AST · строки 1186–1209

```
1188 Если ( !MaterialElement )
1190   Завершает вызов без значения
1193 Цикл — for (int32 j = 0; j < MaterialElement->GetShadersCount(); ++j )
1195   Если ( const TSharedPtr< IDatasmithShaderElement >& Shader = MaterialElement->GetShader(j) )
1197     Вызывает ScanCompositeTexture( Shader->GetDiffuseComp().Get() )
1198     Вызывает ScanCompositeTexture( Shader->GetRefleComp().Get() )
1199     Вызывает ScanCompositeTexture( Shader->GetRoughnessComp().Get() )
1200     Вызывает ScanCompositeTexture( Shader->GetNormalComp().Get() )
1201     Вызывает ScanCompositeTexture( Shader->GetBumpComp().Get() )
1202     Вызывает ScanCompositeTexture( Shader->GetTransComp().Get() )
1203     Вызывает ScanCompositeTexture( Shader->GetMaskComp().Get() )
1204     Вызывает ScanCompositeTexture( Shader->GetMetalComp().Get() )
1205     Вызывает ScanCompositeTexture( Shader->GetEmitComp().Get() )
1206     Вызывает ScanCompositeTexture( Shader->GetWeightComp().Get() )
```

<a id="sym-1279348"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanVariant

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1211 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanVariant(TSharedPtr<IDatasmithVariantElement> Variant)
```

AST · строки 1211–1236

```
1213 Цикл — for (int32 BindingIndex = 0; BindingIndex < Variant->GetActorBindingsCount(); ++BindingIndex)
1215   Объявляет — TSharedPtr<IDatasmithActorBindingElement> ActorBinding = Variant->GetActorBinding(BindingIndex);
1217   Цикл — for (int32 PropertyIndex = 0; PropertyIndex < ActorBinding->GetPropertyCapturesCount(); ++PropertyIndex)
1219     Объявляет — TSharedPtr<IDatasmithBasePropertyCaptureElement> BasePropCaptureElement = ActorBinding->GetPropertyCapture(PropertyIndex);
1220     Если (BasePropCaptureElement->IsSubType(EDatasmithElementVariantSubType::ObjectPropertyCapture))
1223       Объявляет — TSharedPtr<IDatasmithObjectPropertyCaptureElement> PropCaptureElement = StaticCastSharedPtr<IDatasmithObjectPropertyCaptureElement>(BasePropCaptureElement);
1224       Объявляет — TSharedPtr<IDatasmithElement> TargetElement = PropCaptureElement->GetRecordedObject().Pin();
1225       Если (TargetElement.IsValid() && TargetElement->IsA(EDatasmithElementType::BaseMaterial))
1227         Объявляет — TSharedPtr<IDatasmithBaseMaterialElement> TargetMaterialElement = StaticCastSharedPtr<IDatasmithBaseMaterialElement>(TargetElement);
1228         Если (TargetMaterialElement.IsValid())
1230           Вызывает ReferencedMaterials.Add(TargetMaterialElement)
```

<a id="sym-1279349"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanLevelVariantSet

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1238 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::ScanLevelVariantSet(TSharedPtr<IDatasmithLevelVariantSetsElement> LevelVariantSets)
```

AST · строки 1238–1250

```
1240 Цикл — for (int32 VariantSetIndex = 0; VariantSetIndex < LevelVariantSets->GetVariantSetsCount(); ++VariantSetIndex)
1242   Объявляет — TSharedPtr<IDatasmithVariantSetElement> VariantSet = LevelVariantSets->GetVariantSet(VariantSetIndex);
1244   Цикл — for (int32 VariantIndex = 0; VariantIndex < VariantSet->GetVariantsCount(); ++VariantIndex)
1246     Объявляет — TSharedPtr<IDatasmithVariantElement> Variant = VariantSet->GetVariant(VariantIndex);
1247     Вызывает ScanVariant(Variant)
```

<a id="sym-1279350"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::Initialize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1252 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::Initialize()
```

AST · строки 1252–1282

```
1254 Объявляет — int32 AssetElementCount = Scene->GetTexturesCount() + Scene->GetMaterialsCount() + Scene->GetMeshesCount() + Scene->GetLevelSequencesCount();
1257 Вызывает AssetElementMapping.Reserve( AssetElementCount )
1259 Объявляет — TFunction<void(TSharedPtr<IDatasmithElement>&&, const FString&)> AddAsset;
1260 Записывает в AddAsset значение [this](TSharedPtr<IDatasmithElement>&& InElementPtr, const FString& AssetPrefix) -> void { if (InElementPtr) { AssetElementMapping.Add(AssetPrefix + InElementPtr->GetName(), MoveTemp(InElementPtr)); } }
1268 Цикл — for (int32 Index = 0; Index < Scene->GetTexturesCount(); ++Index)
1270   Вызывает AddAsset(Scene->GetTexture(Index), TexturePrefix)
1273 Цикл — for (int32 Index = 0; Index < Scene->GetMaterialsCount(); ++Index)
1275   Вызывает AddAsset(Scene->GetMaterial(Index), MaterialPrefix)
1278 Цикл — for (int32 Index = 0; Index < Scene->GetMeshesCount(); ++Index)
1280   Вызывает AddAsset(Scene->GetMesh(Index), MeshPrefix)
```

<a id="sym-1279351"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::Initialize::__anon44055e080202

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1261 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::Initialize::__anon44055e080202(TSharedPtr<IDatasmithElement>&& InElementPtr, const FString& AssetPrefix)
```

Лямбда AST · строки 1261–1266

```
1260 Захват лямбды — [this]
1262 Если (InElementPtr)
1264   Вызывает AssetElementMapping.Add(AssetPrefix + InElementPtr->GetName(), MoveTemp(InElementPtr))
```

<a id="sym-1279352"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::Clean

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1284 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::Clean()
```

AST · строки 1284–1414

```
1286 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithSceneCleaner::Clean)
1288 Вызывает Initialize()
1290 Цикл — for (int32 Index = 0; Index < Scene->GetActorsCount(); ++Index)
1292   Вызывает ParseSceneActor( Scene->GetActor(Index) )
1295 Цикл — for (int32 Index = 0; Index < Scene->GetLevelVariantSetsCount(); ++Index)
1297   Вызывает ScanLevelVariantSet( Scene->GetLevelVariantSets(Index) )
1300 Перебор — for (TSharedPtr<IDatasmithMeshElement >& MeshElement : ReferencedMeshes)
1302   Вызывает ScanMeshElement(MeshElement)
1305 Объявляет — TSet< TSharedPtr<IDatasmithBaseMaterialElement > > CopyOfReferencedMaterials = ReferencedMaterials;
1306 Перебор — for (TSharedPtr<IDatasmithBaseMaterialElement >& MaterialElement : CopyOfReferencedMaterials)
1308   Если ( MaterialElement->IsA( EDatasmithElementType::UEPbrMaterial ) )
1310     Вызывает ScanPbrMaterialElement(static_cast< IDatasmithUEPbrMaterialElement* >( MaterialElement.Get() ))
1312   Иначе
1312     Если ( MaterialElement->IsA( EDatasmithElementType::MaterialInstance ) )
1314       Вызывает ScanMaterialInstanceElement(static_cast< IDatasmithMaterialInstanceElement* >( MaterialElement.Get() ))
1316     Иначе
1316       Если (MaterialElement->IsA(EDatasmithElementType::DecalMaterial))
1318         Вызывает ScanDecalMaterialElement(static_cast<IDatasmithDecalMaterialElement*>(MaterialElement.Get()))
1320       Иначе
1320         Если ( MaterialElement->IsA( EDatasmithElementType::Material ) )
1322           Вызывает ScanLegacyMaterialElement(static_cast< IDatasmithMaterialElement* >( MaterialElement.Get() ))
1326 Цикл — for ( int32 ActorIndex = 0; ActorIndex < Scene->GetActorsCount(); ++ActorIndex )
1328   Объявляет — const TSharedPtr< IDatasmithActorElement >& Actor = Scene->GetActor( ActorIndex );
1330   Если ( Actor->IsA( EDatasmithElementType::EnvironmentLight ) )
1332     Если ( TSharedPtr< IDatasmithEnvironmentElement > EnvironmentElement = StaticCastSharedPtr< IDatasmithEnvironmentElement >( Actor ) )
1334       Вызывает ScanCompositeTexture( EnvironmentElement->GetEnvironmentComp().Get() )
1339 Цикл — for (int32 Index = Scene->GetMeshesCount() - 1; Index >= 0; --Index)
1341   Объявляет — const TSharedPtr< IDatasmithMeshElement >& MeshElement = Scene->GetMesh(Index);
1342   Если ( !ReferencedMeshes.Contains(MeshElement) )
1344     Вызывает UE_LOGF(LogDatasmith, Warning, "Mesh element %ls removed because it is unused", MeshElement->GetName())
1345     Вызывает Scene->RemoveMesh(MeshElement)
1349 Цикл — for (int32 Index = Scene->GetMaterialsCount() - 1; Index >= 0; --Index)
1351   Объявляет — const TSharedPtr< IDatasmithBaseMaterialElement >& MaterialElement = Scene->GetMaterial(Index);
1352   Если ( !ReferencedMaterials.Contains(MaterialElement) )
1354     Вызывает UE_LOGF(LogDatasmith, Warning, "Material element %ls removed because it is unused", MaterialElement->GetName())
1355     Вызывает Scene->RemoveMaterial(MaterialElement)
1359 Цикл — for (int32 Index = Scene->GetTexturesCount() - 1; Index >= 0; --Index)
1361   Объявляет — const TSharedPtr< IDatasmithTextureElement >& TextureElement = Scene->GetTexture(Index);
1362   Если ( !ReferencedTextures.Contains(TextureElement->GetName()) )
1364     Вызывает UE_LOGF(LogDatasmith, Warning, "Texture element %ls removed because it is unused", TextureElement->GetName())
1365     Вызывает Scene->RemoveTexture(TextureElement)
1369 Вызывает CleanUpLevelSequences()
1373 Цикл — for (int32 Index = Scene->GetLevelVariantSetsCount() - 1; Index >= 0; --Index)
1375   Объявляет — TSharedPtr< IDatasmithLevelVariantSetsElement > VariantSetsElement = Scene->GetLevelVariantSets(Index);
1377   Объявляет — bool bValidVariantSets = false;
1379   Цикл — for (int32 VariantSetIndex = 0; VariantSetIndex < VariantSetsElement->GetVariantSetsCount() && !bValidVariantSets; ++VariantSetIndex)
1381     Объявляет — TSharedPtr<IDatasmithVariantSetElement> VariantSetElement = VariantSetsElement->GetVariantSet(VariantSetIndex);
1382     Если (!VariantSetElement)
1384       Переходит к следующей итерации — continue;
1387     Цикл — for (int32 VariantIndex = 0; VariantIndex < VariantSetElement->GetVariantsCount() && !bValidVariantSets; ++VariantIndex)
1389       Объявляет — TSharedPtr<IDatasmithVariantElement> Variant = VariantSetElement->GetVariant(VariantIndex);
1390       Если (!Variant)
1392         Переходит к следующей итерации — continue;
1395       Цикл — for (int32 BindingIndex = 0; BindingIndex < Variant->GetActorBindingsCount() && !bValidVariantSets; ++BindingIndex)
1397         Объявляет — TSharedPtr<IDatasmithActorBindingElement> Binding = Variant->GetActorBinding(BindingIndex);
1398         Если (!Binding || !Binding->GetActor())
1400           Переходит к следующей итерации — continue;
1403         Записывает в bValidVariantSets значение ActorsInScene.Contains(Binding->GetActor()->GetName())
1408   Если (!bValidVariantSets)
1410     Вызывает UE_LOGF(LogDatasmith, Warning, "VariantSets element %ls removed because it references no actor part of the scene", VariantSetsElement->GetName())
1411     Вызывает Scene->RemoveLevelVariantSets(VariantSetsElement)
```

<a id="sym-1279353"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::OptimizeTransformFrames

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1416 · function

```
int32 DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::OptimizeTransformFrames(const TSharedRef<IDatasmithTransformAnimationElement> & Animation,EDatasmithTransformType TransformType)
```

AST · строки 1416–1444

```
1418 Объявляет — int32 NumFrames = Animation->GetFramesCount(TransformType);
1419 Если (NumFrames > 3)
1422   Объявляет — TArray<int32> FramesToDelete;
1423   Цикл — for (int32 FrameIndex = 1; FrameIndex < NumFrames - 2; ++FrameIndex)
1425     Объявляет — const FDatasmithTransformFrameInfo& PreviousFrameInfo = Animation->GetFrame(TransformType, FrameIndex - 1);
1426     Объявляет — const FDatasmithTransformFrameInfo& CurrentFrameInfo = Animation->GetFrame(TransformType, FrameIndex);
1427     Объявляет — const FDatasmithTransformFrameInfo& NextFrameInfo = Animation->GetFrame(TransformType, FrameIndex + 1);
1431     Если (CurrentFrameInfo.IsValid() && PreviousFrameInfo.IsValid() && NextFrameInfo.IsValid() && CurrentFrameInfo == PreviousFrameInfo && CurrentFrameInfo == NextFrameInfo)
1433       Вызывает FramesToDelete.Add(FrameIndex)
1437   Цикл — for (int32 FrameIndex = FramesToDelete.Num() - 1; FrameIndex > 0; --FrameIndex)
1439     Вызывает Animation->RemoveFrame(TransformType, FramesToDelete[FrameIndex])
1443 Возвращает Animation->GetFramesCount(TransformType)
```

<a id="sym-1279354"></a>

## DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::CleanUpLevelSequences

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1446 · function

```
void DatasmithSceneUtilsImpl::FDatasmithSceneCleaner::CleanUpLevelSequences()
```

AST · строки 1446–1566

```
1448 Объявляет — int32 LevelSequencesLastIndex = Scene->GetLevelSequencesCount() - 1;
1451 Цикл — for (int32 SequenceIndex = LevelSequencesLastIndex; SequenceIndex >= 0; --SequenceIndex)
1453   Объявляет — TSharedPtr< IDatasmithLevelSequenceElement > LevelSequence = Scene->GetLevelSequence(SequenceIndex);
1455   Если (!LevelSequence.IsValid())
1457     Переходит к следующей итерации — continue;
1460   Объявляет — int32 NumAnims = LevelSequence->GetAnimationsCount();
1461   Цикл — for (int32 AnimIndex = NumAnims - 1; AnimIndex >= 0; --AnimIndex)
1463     Объявляет — TSharedPtr< IDatasmithBaseAnimationElement > Animation = LevelSequence->GetAnimation(AnimIndex);
1464     Если (Animation.IsValid() && Animation->IsA(EDatasmithElementType::Animation) && Animation->IsSubType(EDatasmithElementAnimationSubType::TransformAnimation))
1466       Объявляет — const TSharedRef< IDatasmithTransformAnimationElement > TransformAnimation = StaticCastSharedRef< IDatasmithTransformAnimationElement >(Animation.ToSharedRef());
1469       Объявляет — int32 NumFrames = OptimizeTransformFrames(TransformAnimation, EDatasmithTransformType::Translation);
1470       Обновляет NumFrames операцией += с OptimizeTransformFrames(TransformAnimation, EDatasmithTransformType::Rotation)
1471       Обновляет NumFrames операцией += с OptimizeTransformFrames(TransformAnimation, EDatasmithTransformType::Scale)
1474       Если (NumFrames == 0)
1476         Вызывает LevelSequence->RemoveAnimation(TransformAnimation)
1481   Если (LevelSequence->GetAnimationsCount() == 0)
1483     Вызывает Scene->RemoveLevelSequence(LevelSequence.ToSharedRef())
1488 Записывает в LevelSequencesLastIndex значение Scene->GetLevelSequencesCount() - 1
1491 Объявляет — TSet<TSharedPtr< IDatasmithLevelSequenceElement >> ValidSequences;
1492 Цикл — for (int32 Index = LevelSequencesLastIndex; Index >= 0; --Index)
1494   Объявляет — TSharedPtr< IDatasmithLevelSequenceElement > SequenceElement = Scene->GetLevelSequence(Index);
1495   Объявляет — bool bValidSequence = false;
1497   Объявляет — const int32 NumAnimations = SequenceElement->GetAnimationsCount();
1498   Цикл — for (int32 AnimIndex = 0; AnimIndex < NumAnimations && !bValidSequence; ++AnimIndex)
1500     Объявляет — TSharedPtr<IDatasmithBaseAnimationElement> AnimationElement = SequenceElement->GetAnimation(AnimIndex);
1501     Если (!AnimationElement)
1503       Переходит к следующей итерации — continue;
1506     Если (AnimationElement->IsSubType(EDatasmithElementAnimationSubType::TransformAnimation))
1508       Объявляет — const IDatasmithTransformAnimationElement* TransformAnimation = static_cast<IDatasmithTransformAnimationElement*>(AnimationElement.Get());
1509       Записывает в bValidSequence значение ActorsInScene.Contains(TransformAnimation->GetName())
1511     Иначе
1511       Если (AnimationElement->IsSubType(EDatasmithElementAnimationSubType::VisibilityAnimation))
1513         Объявляет — const IDatasmithVisibilityAnimationElement* VisibilityAnimation = static_cast<IDatasmithVisibilityAnimationElement*>(AnimationElement.Get());
1514         Записывает в bValidSequence значение ActorsInScene.Contains(VisibilityAnimation->GetName())
1518   Если (bValidSequence)
1520     Вызывает ValidSequences.Add(SequenceElement)
1524 Цикл — for (int32 Index = LevelSequencesLastIndex; Index >= 0; --Index)
1526   Объявляет — TSharedPtr< IDatasmithLevelSequenceElement > SequenceElement = Scene->GetLevelSequence(Index);
1527   Если (ValidSequences.Contains(SequenceElement))
1529     Переходит к следующей итерации — continue;
1532   Объявляет — bool bValidSequence = false;
1534   Объявляет — const int32 NumAnimations = SequenceElement->GetAnimationsCount();
1535   Цикл — for (int32 AnimIndex = 0; AnimIndex < NumAnimations && !bValidSequence; ++AnimIndex)
1537     Объявляет — TSharedPtr<IDatasmithBaseAnimationElement> AnimationElement = SequenceElement->GetAnimation(AnimIndex);
1538     Если (!AnimationElement)
1540       Переходит к следующей итерации — continue;
1543     Если (AnimationElement->IsSubType(EDatasmithElementAnimationSubType::TransformAnimation))
1545       Объявляет — const IDatasmithTransformAnimationElement* TransformAnimation = static_cast<IDatasmithTransformAnimationElement*>(AnimationElement.Get());
1546       Записывает в bValidSequence значение ActorsInScene.Contains(TransformAnimation->GetName())
1548     Иначе
1548       Если (AnimationElement->IsSubType(EDatasmithElementAnimationSubType::VisibilityAnimation))
1550         Объявляет — const IDatasmithVisibilityAnimationElement* VisibilityAnimation = static_cast<IDatasmithVisibilityAnimationElement*>(AnimationElement.Get());
1551         Записывает в bValidSequence значение ActorsInScene.Contains(VisibilityAnimation->GetName())
1553       Иначе
1553         Если (AnimationElement->IsSubType(EDatasmithElementAnimationSubType::SubsequenceAnimation))
1555           Объявляет — TSharedRef<IDatasmithSubsequenceAnimationElement> SubsequenceAnimation = StaticCastSharedRef<IDatasmithSubsequenceAnimationElement>(AnimationElement.ToSharedRef());
1556           Записывает в bValidSequence значение ValidSequences.Contains(SubsequenceAnimation->GetSubsequence().Pin())
1560   Если (!bValidSequence)
1562     Вызывает UE_LOGF(LogDatasmith, Warning, "LevelSequence element %ls removed because it references no actor part of the scene", SequenceElement->GetName())
1563     Вызывает Scene->RemoveLevelSequence(SequenceElement.ToSharedRef())
```

<a id="sym-1279355"></a>

## FDatasmithSceneUtils::CleanUpScene

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1570 · function

```
void FDatasmithSceneUtils::CleanUpScene(TSharedRef<IDatasmithScene> Scene,bool bRemoveUnused)
```

AST · строки 1570–1590

```
1572 Объявляет — using namespace DatasmithSceneUtilsImpl;
1574 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithSceneUtils::CleanUpScene)
1576 Цикл — for (int32 Index = 0; Index < Scene->GetActorsCount(); ++Index)
1578   Вызывает FixIesTextures(*Scene, Scene->GetActor(Index))
1581 Вызывает CheckMaterialInstanceTextures(*Scene)
1583 Вызывает CleanUpEnvironments(Scene)
1585 Если (bRemoveUnused)
1587   Объявляет — FDatasmithSceneCleaner SceneCleaner(Scene);
1588   Вызывает SceneCleaner.Clean()
```

<a id="sym-1279356"></a>

## FDatasmithUniqueNameProviderBase::FDatasmithUniqueNameProviderBase

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1592 · function

```
FDatasmithUniqueNameProviderBase::FDatasmithUniqueNameProviderBase(const FDatasmithUniqueNameProviderBase & Other)
```

AST · строки 1592–1597

```
1594 Объявляет — FScopeLock LockOther(&Other.CriticalSection);
1596 Записывает в FrequentlyUsedNames значение Other.FrequentlyUsedNames
```

<a id="sym-1279357"></a>

## FDatasmithUniqueNameProviderBase::FDatasmithUniqueNameProviderBase

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1599 · function

```
FDatasmithUniqueNameProviderBase::FDatasmithUniqueNameProviderBase(FDatasmithUniqueNameProviderBase && Other)
```

AST · строки 1599–1604

```
1601 Объявляет — FScopeLock LockOther(&Other.CriticalSection);
1603 Записывает в FrequentlyUsedNames значение MoveTemp(Other.FrequentlyUsedNames)
```

<a id="sym-1279358"></a>

## FDatasmithUniqueNameProviderBase::operator =

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1606 · function

```
FDatasmithUniqueNameProviderBase * FDatasmithUniqueNameProviderBase::operator =(const FDatasmithUniqueNameProviderBase & Other)
```

AST · строки 1606–1621

```
1609 Объявляет — TArray< FCriticalSection*, TInlineAllocator<2> > OrderedCriticalSections;
1610 Вызывает OrderedCriticalSections.Add( &CriticalSection )
1611 Вызывает OrderedCriticalSections.Add( &Other.CriticalSection )
1613 Вызывает Algo::Sort( OrderedCriticalSections )
1615 Объявляет — FScopeLock LockFirst( OrderedCriticalSections[0] );
1616 Объявляет — FScopeLock LockSecond( OrderedCriticalSections[1] );
1618 Записывает в FrequentlyUsedNames значение Other.FrequentlyUsedNames
1620 Возвращает this
```

<a id="sym-1279359"></a>

## FDatasmithUniqueNameProviderBase::operator =

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1623 · function

```
FDatasmithUniqueNameProviderBase * FDatasmithUniqueNameProviderBase::operator =(FDatasmithUniqueNameProviderBase && Other)
```

AST · строки 1623–1638

```
1626 Объявляет — TArray< FCriticalSection*, TInlineAllocator<2> > OrderedCriticalSections;
1627 Вызывает OrderedCriticalSections.Add( &CriticalSection )
1628 Вызывает OrderedCriticalSections.Add( &Other.CriticalSection )
1630 Вызывает Algo::Sort( OrderedCriticalSections )
1632 Объявляет — FScopeLock LockFirst( OrderedCriticalSections[0] );
1633 Объявляет — FScopeLock LockSecond( OrderedCriticalSections[1] );
1635 Записывает в FrequentlyUsedNames значение MoveTemp(Other.FrequentlyUsedNames)
1637 Возвращает this
```

<a id="sym-1279360"></a>

## FDatasmithUniqueNameProviderBase::GenerateUniqueName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1640 · function

```
FString FDatasmithUniqueNameProviderBase::GenerateUniqueName(const FString & InBaseName,int32 CharBudget)
```

AST · строки 1640–1693

```
1642 Объявляет — FScopeLock Lock( &CriticalSection );
1644 Объявляет — const int32 FrequentlyUsedThreshold = 5;
1646 Цикл — for (int32 CurrentBaseNameCharBudget = CharBudget; CurrentBaseNameCharBudget >= 1; --CurrentBaseNameCharBudget)
1648   Объявляет — FString ShortName = InBaseName.Left(CurrentBaseNameCharBudget);
1650   Если (!Contains(ShortName))
1652     Вызывает AddExistingName(ShortName)
1653     Возвращает ShortName
1657   Объявляет — int32 LastKnownIndex = 1;
1658   Объявляет — int32* FreqIndexPtr = FrequentlyUsedNames.Find(ShortName);
1659   Если (FreqIndexPtr != nullptr && *FreqIndexPtr > LastKnownIndex)
1661     Записывает в LastKnownIndex значение *FreqIndexPtr
1665   Объявляет — FString NumberedName;
1666   Тело цикла — do
1668     Операция — ++LastKnownIndex
1669     Записывает в NumberedName значение FString::Printf(TEXT("%s_%d"), *ShortName, LastKnownIndex)
1666   Условие продолжения — (NumberedName.Len() <= CharBudget && Contains(NumberedName))
1672   Если (NumberedName.Len() > CharBudget)
1674     Переходит к следующей итерации — continue;
1678   Если (FreqIndexPtr != nullptr)
1680     Записывает в *FreqIndexPtr значение LastKnownIndex
1682   Иначе
1682     Если (LastKnownIndex > FrequentlyUsedThreshold)
1684       Вызывает FrequentlyUsedNames.Add(ShortName, LastKnownIndex)
1687   Вызывает AddExistingName(NumberedName)
1688   Возвращает NumberedName
1691 Вызывает UE_LOGF(LogDatasmith, Warning, "Cannot generate a unique name from '%ls'.", *InBaseName)
1692 Возвращает {}
```

<a id="sym-1279361"></a>

## FDatasmithUniqueNameProviderBase::Clear

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1695 · function

```
void FDatasmithUniqueNameProviderBase::Clear()
```

AST · строки 1695–1699

```
1697 Объявляет — FScopeLock Lock( &CriticalSection );
1698 Вызывает FrequentlyUsedNames.Empty()
```

<a id="sym-1279362"></a>

## FDatasmithUtils::ConvertTransform

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithUtils.cpp, строка 1701 · function

```
FTransform FDatasmithUtils::ConvertTransform(EModelCoordSystem SourceCoordSystem,const FTransform & LocalTransform)
```

AST · строки 1701–1732

```
1704 Объявляет — static const FTransform RightHanded(FRotator(0.0f, 0.0f, 0.0f), FVector(0.0f, 0.0f, 0.0f), FVector(-1.0f, 1.0f, 1.0f));
1705 Объявляет — static const FTransform RightHandedLegacy(FRotator(0.0f, 0.0f, 0.0f), FVector(0.0f, 0.0f, 0.0f), FVector(1.0f, -1.0f, 1.0f));
1706 Объявляет — static const FTransform YUpMatrix(FMatrix(FVector(0.0f, 0.0f, 1.0f), FVector(1.0f, 0.0f, 0.0f), FVector(0.0f, 1.0f, 0.0f), FVector(0.0f, 0.0f, 0.0f)));
1707 Объявляет — static const FTransform YUpMatrixInv(YUpMatrix.Inverse());
1709 Выбор ветви — switch (SourceCoordSystem)
1711   Ветка EModelCoordSystem::ZUp_RightHanded
1713     Возвращает RightHanded * LocalTransform * RightHanded
1715   Ветка EModelCoordSystem::YUp_LeftHanded
1717     Возвращает YUpMatrix * LocalTransform * YUpMatrixInv
1719   Ветка EModelCoordSystem::YUp_RightHanded
1721     Возвращает RightHanded * YUpMatrix * LocalTransform * YUpMatrixInv * RightHanded
1723   Ветка EModelCoordSystem::ZUp_RightHanded_FBXLegacy
1725     Возвращает RightHandedLegacy * LocalTransform * RightHandedLegacy
1727   Ветка default
1729     Возвращает LocalTransform
```

<a id="sym-1279363"></a>

## FDatasmithBaseVariantElementImpl::IsSubType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 17 · function

```
bool FDatasmithBaseVariantElementImpl::IsSubType(const EDatasmithElementVariantSubType VariantSubType) const
```

AST · строки 17–20

```
19 Возвращает FDatasmithElementImpl< InterfaceType >::IsSubTypeInternal( (uint64)VariantSubType )
```

<a id="sym-1279364"></a>

## FDatasmithBasePropertyCaptureElementImpl::FDatasmithBasePropertyCaptureElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 27 · function

```
FDatasmithBasePropertyCaptureElementImpl::FDatasmithBasePropertyCaptureElementImpl(EDatasmithElementVariantSubType InSubType=EDatasmithElementVariantSubType::PropertyCapture)
```

AST · строки 27–31

```
28 Инициализирует — : FDatasmithBaseVariantElementImpl< InterfaceType >(nullptr, EDatasmithElementType::Variant, (uint64)InSubType) , Category(EDatasmithPropertyCategory::Undefined)
30 Пустое тело функции.
```

<a id="sym-1279365"></a>

## FDatasmithBasePropertyCaptureElementImpl::SetPropertyPath

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 33 · function

```
void FDatasmithBasePropertyCaptureElementImpl::SetPropertyPath(const FString & Path)
```

Выполняет присваивание PropertyPath из Path. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в PropertyPath значение Path
```

<a id="sym-1279366"></a>

## FDatasmithBasePropertyCaptureElementImpl::GetPropertyPath

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 38 · function

```
const FString & FDatasmithBasePropertyCaptureElementImpl::GetPropertyPath() const
```

Границы Ctags · строки 38–41

```
40 Возвращает PropertyPath
```

<a id="sym-1279367"></a>

## FDatasmithBasePropertyCaptureElementImpl::SetCategory

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 43 · function

```
void FDatasmithBasePropertyCaptureElementImpl::SetCategory(EDatasmithPropertyCategory InCategory)
```

Выполняет присваивание Category из InCategory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в Category значение InCategory
```

<a id="sym-1279368"></a>

## FDatasmithBasePropertyCaptureElementImpl::GetCategory

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 48 · function

```
EDatasmithPropertyCategory FDatasmithBasePropertyCaptureElementImpl::GetCategory() const
```

AST · строки 48–51

```
50 Возвращает Category
```

<a id="sym-1279369"></a>

## FDatasmithPropertyCaptureElementImpl::FDatasmithPropertyCaptureElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 61 · function

```
FDatasmithPropertyCaptureElementImpl::FDatasmithPropertyCaptureElementImpl()
```

AST · строки 61–64

```
62 Инициализирует — : FDatasmithBasePropertyCaptureElementImpl(EDatasmithElementVariantSubType::PropertyCapture)
63 Пустое тело функции.
```

<a id="sym-1279370"></a>

## FDatasmithPropertyCaptureElementImpl::SetRecordedData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 66 · function

```
void FDatasmithPropertyCaptureElementImpl::SetRecordedData(const uint8 * InData,int32 InNumBytes)
```

AST · строки 66–70

```
68 Вызывает Data.SetNumUninitialized(InNumBytes)
69 Вызывает FMemory::Memcpy(Data.GetData(), InData, InNumBytes)
```

<a id="sym-1279371"></a>

## FDatasmithPropertyCaptureElementImpl::GetRecordedData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 72 · function

```
const TArray<uint8> & FDatasmithPropertyCaptureElementImpl::GetRecordedData() const
```

Границы Ctags · строки 72–75

```
74 Возвращает Data
```

<a id="sym-1279372"></a>

## FDatasmithObjectPropertyCaptureElementImpl::FDatasmithObjectPropertyCaptureElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 84 · function

```
FDatasmithObjectPropertyCaptureElementImpl::FDatasmithObjectPropertyCaptureElementImpl()
```

AST · строки 84–87

```
85 Инициализирует — : FDatasmithBasePropertyCaptureElementImpl(EDatasmithElementVariantSubType::ObjectPropertyCapture)
86 Пустое тело функции.
```

<a id="sym-1279373"></a>

## FDatasmithObjectPropertyCaptureElementImpl::SetRecordedObject

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 89 · function

```
void FDatasmithObjectPropertyCaptureElementImpl::SetRecordedObject(TWeakPtr<IDatasmithElement> InObject)
```

Выполняет присваивание Object из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в Object значение InObject
```

<a id="sym-1279374"></a>

## FDatasmithObjectPropertyCaptureElementImpl::GetRecordedObject

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 94 · function

```
TWeakPtr<IDatasmithElement> FDatasmithObjectPropertyCaptureElementImpl::GetRecordedObject() const
```

AST · строки 94–97

```
96 Возвращает Object
```

<a id="sym-1279375"></a>

## FDatasmithActorBindingElementImpl::FDatasmithActorBindingElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 106 · function

```
FDatasmithActorBindingElementImpl::FDatasmithActorBindingElementImpl()
```

AST · строки 106–109

```
107 Инициализирует — : FDatasmithBaseVariantElementImpl(nullptr, EDatasmithElementType::Variant, (uint64)EDatasmithElementVariantSubType::ActorBinding)
108 Пустое тело функции.
```

<a id="sym-1279376"></a>

## FDatasmithActorBindingElementImpl::SetActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 111 · function

```
void FDatasmithActorBindingElementImpl::SetActor(TSharedPtr<IDatasmithActorElement> InActor)
```

Выполняет присваивание Actor из InActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в Actor значение InActor
```

<a id="sym-1279377"></a>

## FDatasmithActorBindingElementImpl::GetActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 116 · function

```
TSharedPtr<IDatasmithActorElement> FDatasmithActorBindingElementImpl::GetActor() const
```

AST · строки 116–119

```
118 Возвращает Actor
```

<a id="sym-1279378"></a>

## FDatasmithActorBindingElementImpl::AddPropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 121 · function

```
void FDatasmithActorBindingElementImpl::AddPropertyCapture(const TSharedRef<IDatasmithBasePropertyCaptureElement> & Prop)
```

Передаёт управление PropertyCaptures.Add с аргументами Prop. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает PropertyCaptures.Add(Prop)
```

<a id="sym-1279379"></a>

## FDatasmithActorBindingElementImpl::GetPropertyCapturesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 126 · function

```
int32 FDatasmithActorBindingElementImpl::GetPropertyCapturesCount() const
```

Возвращает результат PropertyCaptures.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает PropertyCaptures.Num()
```

<a id="sym-1279380"></a>

## FDatasmithActorBindingElementImpl::GetPropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 131 · function

```
TSharedPtr<IDatasmithBasePropertyCaptureElement> FDatasmithActorBindingElementImpl::GetPropertyCapture(int32 InIndex)
```

AST · строки 131–134

```
133 Возвращает PropertyCaptures.IsValidIndex(InIndex) ? PropertyCaptures[InIndex] : TSharedPtr< IDatasmithBasePropertyCaptureElement >()
```

<a id="sym-1279381"></a>

## FDatasmithActorBindingElementImpl::RemovePropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 136 · function

```
void FDatasmithActorBindingElementImpl::RemovePropertyCapture(const TSharedRef<IDatasmithBasePropertyCaptureElement> & Prop)
```

Передаёт управление PropertyCaptures.Remove с аргументами Prop. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает PropertyCaptures.Remove(Prop)
```

<a id="sym-1279382"></a>

## FDatasmithVariantElementImpl::FDatasmithVariantElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 149 · function

```
FDatasmithVariantElementImpl::FDatasmithVariantElementImpl(const TCHAR * InName)
```

AST · строки 149–152

```
150 Инициализирует — : FDatasmithBaseVariantElementImpl(InName, EDatasmithElementType::Variant, (uint64)EDatasmithElementVariantSubType::Variant)
151 Пустое тело функции.
```

<a id="sym-1279383"></a>

## FDatasmithVariantElementImpl::AddActorBinding

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 154 · function

```
void FDatasmithVariantElementImpl::AddActorBinding(const TSharedRef<IDatasmithActorBindingElement> & Binding)
```

Передаёт управление Bindings.Add с аргументами Binding. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает Bindings.Add(Binding)
```

<a id="sym-1279384"></a>

## FDatasmithVariantElementImpl::GetActorBindingsCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 159 · function

```
int32 FDatasmithVariantElementImpl::GetActorBindingsCount() const
```

Возвращает результат Bindings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает Bindings.Num()
```

<a id="sym-1279385"></a>

## FDatasmithVariantElementImpl::GetActorBinding

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 164 · function

```
TSharedPtr<IDatasmithActorBindingElement> FDatasmithVariantElementImpl::GetActorBinding(int32 InIndex)
```

AST · строки 164–167

```
166 Возвращает Bindings.IsValidIndex(InIndex) ? Bindings[InIndex] : TSharedPtr< IDatasmithActorBindingElement >()
```

<a id="sym-1279386"></a>

## FDatasmithVariantElementImpl::RemoveActorBinding

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 169 · function

```
void FDatasmithVariantElementImpl::RemoveActorBinding(const TSharedRef<IDatasmithActorBindingElement> & Binding)
```

Передаёт управление Bindings.Remove с аргументами Binding. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает Bindings.Remove(Binding)
```

<a id="sym-1279387"></a>

## FDatasmithVariantSetElementImpl::FDatasmithVariantSetElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 181 · function

```
FDatasmithVariantSetElementImpl::FDatasmithVariantSetElementImpl(const TCHAR * InName)
```

AST · строки 181–184

```
182 Инициализирует — : FDatasmithBaseVariantElementImpl(InName, EDatasmithElementType::Variant, (uint64)EDatasmithElementVariantSubType::VariantSet)
183 Пустое тело функции.
```

<a id="sym-1279388"></a>

## FDatasmithVariantSetElementImpl::AddVariant

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 186 · function

```
void FDatasmithVariantSetElementImpl::AddVariant(const TSharedRef<IDatasmithVariantElement> & Variant)
```

Передаёт управление Variants.Add с аргументами Variant. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает Variants.Add(Variant)
```

<a id="sym-1279389"></a>

## FDatasmithVariantSetElementImpl::GetVariantsCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 191 · function

```
int32 FDatasmithVariantSetElementImpl::GetVariantsCount() const
```

Возвращает результат Variants.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает Variants.Num()
```

<a id="sym-1279390"></a>

## FDatasmithVariantSetElementImpl::GetVariant

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 196 · function

```
TSharedPtr<IDatasmithVariantElement> FDatasmithVariantSetElementImpl::GetVariant(int32 InIndex)
```

AST · строки 196–199

```
198 Возвращает Variants.IsValidIndex(InIndex) ? Variants[InIndex] : TSharedPtr< IDatasmithVariantElement >()
```

<a id="sym-1279391"></a>

## FDatasmithVariantSetElementImpl::RemoveVariant

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 201 · function

```
void FDatasmithVariantSetElementImpl::RemoveVariant(const TSharedRef<IDatasmithVariantElement> & Variant)
```

Передаёт управление Variants.Remove с аргументами Variant. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает Variants.Remove(Variant)
```

<a id="sym-1279392"></a>

## FDatasmithLevelVariantSetsElementImpl::FDatasmithLevelVariantSetsElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 213 · function

```
FDatasmithLevelVariantSetsElementImpl::FDatasmithLevelVariantSetsElementImpl(const TCHAR * InName)
```

AST · строки 213–216

```
214 Инициализирует — : FDatasmithBaseVariantElementImpl(InName, EDatasmithElementType::Variant, (uint64)EDatasmithElementVariantSubType::LevelVariantSets)
215 Пустое тело функции.
```

<a id="sym-1279393"></a>

## FDatasmithLevelVariantSetsElementImpl::AddVariantSet

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 218 · function

```
void FDatasmithLevelVariantSetsElementImpl::AddVariantSet(const TSharedRef<IDatasmithVariantSetElement> & VariantSet)
```

Передаёт управление VariantSets.Add с аргументами VariantSet. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает VariantSets.Add(VariantSet)
```

<a id="sym-1279394"></a>

## FDatasmithLevelVariantSetsElementImpl::GetVariantSetsCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 223 · function

```
int32 FDatasmithLevelVariantSetsElementImpl::GetVariantSetsCount() const
```

Возвращает результат VariantSets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает VariantSets.Num()
```

<a id="sym-1279395"></a>

## FDatasmithLevelVariantSetsElementImpl::GetVariantSet

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 228 · function

```
TSharedPtr<IDatasmithVariantSetElement> FDatasmithLevelVariantSetsElementImpl::GetVariantSet(int32 InIndex)
```

AST · строки 228–231

```
230 Возвращает VariantSets.IsValidIndex(InIndex) ? VariantSets[InIndex] : TSharedPtr< IDatasmithVariantSetElement >()
```

<a id="sym-1279396"></a>

## FDatasmithLevelVariantSetsElementImpl::RemoveVariantSet

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithVariantElementsImpl.h, строка 233 · function

```
void FDatasmithLevelVariantSetsElementImpl::RemoveVariantSet(const TSharedRef<IDatasmithVariantSetElement> & VariantSet)
```

Передаёт управление VariantSets.Remove с аргументами VariantSet. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает VariantSets.Remove(VariantSet)
```

<a id="sym-1279397"></a>

## GetElementTypeName

Source/Runtime/Datasmith/DatasmithCore/Private/DirectLink/DatasmithDirectLinkTools.cpp, строка 12 · function

```
const TCHAR * GetElementTypeName(const IDatasmithElement * Element)
```

AST с фрагментами · строки 12–55

```
14 Если (Element == nullptr)
16   Возвращает TEXT("<nullptr>")
18 Операция — #define DS_ELEMENT_TYPE(x) \ if (Element->IsA(x)) \ { \ return TEXT(#x); \ }
23 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::Variant)
24 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::Animation)
25 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::LevelSequence)
26 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::PostProcessVolume)
27 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::UEPbrMaterial)
28 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::Landscape)
29 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::Material)
30 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::CustomActor)
31 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::MetaData)
32 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::Scene)
33 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::PostProcess)
34 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::MaterialId)
35 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::Texture)
36 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::KeyValueProperty)
37 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::MaterialInstance)
38 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::BaseMaterial)
39 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::Shader)
40 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::Camera)
41 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::EnvironmentLight)
42 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::LightmassPortal)
43 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::AreaLight)
44 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::DirectionalLight)
45 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::SpotLight)
46 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::PointLight)
47 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::Light)
48 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::StaticMeshActor)
49 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::Actor)
50 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::HierarchicalInstanceStaticMesh)
51 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::StaticMesh)
52 Вызывает DS_ELEMENT_TYPE(EDatasmithElementType::None)
53 Операция — #undef DS_ELEMENT_TYPE
54 Возвращает TEXT("<unknown>")
```

<a id="sym-1279398"></a>

## DumpDatasmithScene

Source/Runtime/Datasmith/DatasmithCore/Private/DirectLink/DatasmithDirectLinkTools.cpp, строка 58 · function

```
void DumpDatasmithScene(const TSharedRef<IDatasmithScene> & Scene,const TCHAR * BaseName)
```

AST · строки 58–80

```
60 Объявляет — const FString& DumpPath = DirectLink::GetDumpPath();
61 Если (DumpPath.IsEmpty())
63   Завершает вызов без значения
66 Объявляет — FString SceneIdStr;
67 Если (Scene->GetSharedState())
69   Записывает в SceneIdStr значение FString::Printf(TEXT(".%08X"), Scene->GetSharedState()->GetGuid().A)
71 Объявляет — FString FileName = DumpPath / BaseName + SceneIdStr + TEXT(".directlink.udatasmith");
72 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*FileName));
73 Если (!Ar.IsValid())
75   Завершает вызов без значения
78 Объявляет — FDatasmithSceneXmlWriter Writer;
79 Вызывает Writer.Serialize(Scene, *Ar)
```

<a id="sym-1279399"></a>

## FDatasmithSceneReceiver::FDatasmithElementPointers::AsSharedPtr

Source/Runtime/Datasmith/DatasmithCore/Private/DirectLink/DatasmithSceneReceiver.cpp, строка 27 · function

```
TSharedPtr<DirectLink::ISceneGraphNode> FDatasmithSceneReceiver::FDatasmithElementPointers::AsSharedPtr(DirectLink::FSceneGraphId NodeId)
```

Границы Ctags · строки 27–34

```
29 Если (TSharedPtr<IDatasmithElement>* ElementPtr = ElementsSharedPtrs.Find(NodeId))
31   Возвращает *ElementPtr
33 Возвращает nullptr
```

<a id="sym-1279400"></a>

## FDatasmithSceneReceiver::FDatasmithSceneReceiver

Source/Runtime/Datasmith/DatasmithCore/Private/DirectLink/DatasmithSceneReceiver.cpp, строка 37 · function

```
FDatasmithSceneReceiver::FDatasmithSceneReceiver()
```

AST · строки 37–40

```
39 Записывает в Current значение MakeUnique<FSceneState>()
```

<a id="sym-1279401"></a>

## FDatasmithSceneReceiver::GetScene

Source/Runtime/Datasmith/DatasmithCore/Private/DirectLink/DatasmithSceneReceiver.cpp, строка 43 · function

```
TSharedPtr<IDatasmithScene> FDatasmithSceneReceiver::GetScene() const
```

AST · строки 43–46

```
45 Возвращает Current->Scene
```

<a id="sym-1279402"></a>

## FDatasmithSceneReceiver::FinalSnapshot

Source/Runtime/Datasmith/DatasmithCore/Private/DirectLink/DatasmithSceneReceiver.cpp, строка 49 · function

```
void FDatasmithSceneReceiver::FinalSnapshot(const DirectLink::FSceneSnapshot & SceneSnapshot)
```

AST · строки 49–149

```
51 Объявляет — FSceneHashTable OldHashTable = MoveTemp(Current->HashTable);
52 Объявляет — DirectLink::FSceneIdentifier OldSceneId = Current->SceneId;
53 Записывает в Current значение ParseSnapshot(SceneSnapshot)
55 Если (!Current->Scene)
57   Завершает вызов без значения
60 Ветка препроцессора — #if 1
61   Если (ChangeListener)
64     Вызывает ChangeListener->OnOpenDelta()
66     Если (OldSceneId.SceneGuid != Current->SceneId.SceneGuid || !OldSceneId.SceneGuid.IsValid())
68       Вызывает ChangeListener->OnNewScene(Current->SceneId)
71     Объявляет — auto OldItr = OldHashTable.ElementHashes.CreateConstIterator();
72     Объявляет — auto NewItr = Current->HashTable.ElementHashes.CreateConstIterator();
74     Объявляет — auto AddedElement = [this](const auto& Itr) { ChangeListener->OnAddElement(Itr.Key(), Current->Elements.ElementsSharedPtrs[Itr.Key()]); };
79     Объявляет — auto RemovedElement = [this](const auto& Itr) { ChangeListener->OnRemovedElement(Itr.Key()); };
84     Объявляет — auto ChangedElement = [this](const auto& Itr) { ChangeListener->OnChangedElement(Itr.Key(), Current->Elements.ElementsSharedPtrs[Itr.Key()]); };
89     Цикл с условием — while (true)
91       Если (!OldItr)
93         Цикл с условием — while(NewItr)
95           Вызывает AddedElement(NewItr)
96           Операция — ++NewItr
98         Выходит из ближайшего цикла или switch — break;
101       Если (!NewItr)
103         Цикл с условием — while (OldItr)
105           Вызывает RemovedElement(OldItr)
106           Операция — ++OldItr
108         Выходит из ближайшего цикла или switch — break;
111       Если (OldItr.Key() < NewItr.Key())
113         Вызывает RemovedElement(OldItr)
114         Операция — ++OldItr
115         Переходит к следующей итерации — continue;
118       Если (OldItr.Key() > NewItr.Key())
120         Вызывает AddedElement(NewItr)
121         Операция — ++NewItr
122         Переходит к следующей итерации — continue;
125       Если (OldItr.Value() != NewItr.Value())
127         Вызывает ChangedElement(NewItr)
129       Операция — ++OldItr
130       Операция — ++NewItr
133     Вызывает ChangeListener->OnCloseDelta()
135   Ветка препроцессора — #else
136     Если (ChangeListener)
138       Вызывает ChangeListener->OnOpenDelta()
140       Вызывает ChangeListener->OnNewScene(Current->SceneId)
141       Перебор — for (const auto& Pair : Current->Elements.ElementsSharedPtrs)
143         Вызывает ChangeListener->OnAddElement(Pair.Value)
146       Вызывает ChangeListener->OnCloseDelta()
```

<a id="sym-1279403"></a>

## FDatasmithSceneReceiver::FinalSnapshot::__anon8bfa5d920102

Source/Runtime/Datasmith/DatasmithCore/Private/DirectLink/DatasmithSceneReceiver.cpp, строка 75 · function

```
FDatasmithSceneReceiver::FinalSnapshot::__anon8bfa5d920102(const auto& Itr)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [this]
76 Вызывает ChangeListener->OnAddElement(Itr.Key(), Current->Elements.ElementsSharedPtrs[Itr.Key()])
```

<a id="sym-1279404"></a>

## FDatasmithSceneReceiver::FinalSnapshot::__anon8bfa5d920202

Source/Runtime/Datasmith/DatasmithCore/Private/DirectLink/DatasmithSceneReceiver.cpp, строка 80 · function

```
FDatasmithSceneReceiver::FinalSnapshot::__anon8bfa5d920202(const auto& Itr)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [this]
81 Вызывает ChangeListener->OnRemovedElement(Itr.Key())
```

<a id="sym-1279405"></a>

## FDatasmithSceneReceiver::FinalSnapshot::__anon8bfa5d920302

Source/Runtime/Datasmith/DatasmithCore/Private/DirectLink/DatasmithSceneReceiver.cpp, строка 85 · function

```
FDatasmithSceneReceiver::FinalSnapshot::__anon8bfa5d920302(const auto& Itr)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [this]
86 Вызывает ChangeListener->OnChangedElement(Itr.Key(), Current->Elements.ElementsSharedPtrs[Itr.Key()])
```

<a id="sym-1279406"></a>

## FDatasmithSceneReceiver::ParseSnapshot

Source/Runtime/Datasmith/DatasmithCore/Private/DirectLink/DatasmithSceneReceiver.cpp, строка 151 · function

```
TUniquePtr<FDatasmithSceneReceiver::FSceneState> FDatasmithSceneReceiver::ParseSnapshot(const DirectLink::FSceneSnapshot & SceneSnapshot)
```

AST с фрагментами · строки 151–275

```
153 Объявляет — TUniquePtr<FSceneState> NewSceneState = MakeUnique<FSceneState>();
154 Записывает в NewSceneState->HashTable значение FSceneHashTable::FromSceneSnapshot(SceneSnapshot)
155 Записывает в NewSceneState->SceneId значение SceneSnapshot.SceneId
157 Объявляет — TArray<FFinalizableNode> Nodes;
158 Вызывает Nodes.Reserve(SceneSnapshot.Elements.Num())
160 Объявляет — TSharedPtr<FDatasmithSceneGraphSharedState> SceneSharedState = MakeShared<FDatasmithSceneGraphSharedState>(SceneSnapshot.SceneId);
162 Объявляет — const EDatasmithElementType UnsupportedTypes = EDatasmithElementType::Material;
163 Объявляет — EDatasmithElementType FoundUnsupportedTypes = EDatasmithElementType::None;
165 Перебор — for (const auto& KV : SceneSnapshot.Elements)
167   Объявляет — const DirectLink::FElementSnapshot& ElementSnapshot = KV.Value.Get();
168   Объявляет — DirectLink::FSceneGraphId NodeId = ElementSnapshot.GetNodeId();
170   Объявляет — FString Name;
171   Если (!ElementSnapshot.GetValueAs("Name", Name))
173     Вызывает UE_LOGF(LogDatasmith, Error, "Directlink snapshot parsing failed: missing element name for node #%d.", NodeId)
174     Возвращает NewSceneState
177   Объявляет — uint64 Type = 0;
178   Если (!ElementSnapshot.GetValueAs("Type", Type))
180     Вызывает UE_LOGF(LogDatasmith, Error, "Directlink snapshot parsing failed: missing element type info for node '%ls'", *Name)
181     Возвращает NewSceneState
184   Объявляет — uint64 Subtype = 0;
185   Если (!ElementSnapshot.GetValueAs("Subtype", Subtype))
187     Вызывает UE_LOGF(LogDatasmith, Error, "Directlink snapshot parsing failed: missing element subtype info for node '%ls'", *Name)
188     Возвращает NewSceneState
196   Объявляет — EDatasmithElementType PureType = EDatasmithElementType(uint64(1) << FPlatformMath::FloorLog2_64(Type));
198   Если (EnumHasAnyFlags(PureType, UnsupportedTypes))
202     Обновляет FoundUnsupportedTypes операцией |= с PureType
205   Объявляет — TSharedPtr<IDatasmithElement> Element = FDatasmithSceneFactory::CreateElement(PureType, Subtype, *Name);
206   Если (!Element)
208     Вызывает UE_LOG(LogDatasmith, Error, TEXT("Directlink snapshot parsing failed: cannot create element '%s' of type %" UINT64_FMT), *Name, Type)
209     Возвращает NewSceneState
212   Вызывает Element->SetSharedState(SceneSharedState)
213   Вызывает Element->SetNodeId(NodeId)
214   Вызывает NewSceneState->Elements.Add(NodeId, Element)
216   Объявляет — const TCHAR* ElementTypeName = GetElementTypeName(Element.Get());
218   Объявляет — FFinalizableNode& Node = Nodes.AddDefaulted_GetRef();
219   Записывает в Node.Element значение Element
220   Записывает в Node.Snapshot значение &ElementSnapshot
224 Перебор — for (FFinalizableNode& Node : Nodes)
226   Вызывает Node.Snapshot->UpdateNodeReferences(NewSceneState->Elements, *Node.Element)
230 Перебор — for (FFinalizableNode& Node : Nodes)
232   Вызывает Node.Snapshot->UpdateNodeData(*Node.Element)
236 Перебор — for (FFinalizableNode& Node : Nodes)
238   Если (Node.Element->IsA(EDatasmithElementType::Scene))
240     Записывает в NewSceneState->Scene значение StaticCastSharedPtr<IDatasmithScene>(Node.Element)
242     Если (ensure(NewSceneState->Scene))
244       Вызывает DumpDatasmithScene(NewSceneState->Scene.ToSharedRef(), TEXT("received"))
246     Выходит из ближайшего цикла или switch — break;
250 Если (!NewSceneState->Scene)
252   Вызывает UE_LOGF(LogDatasmith, Error, "Directlink snapshot parsing failed: cannot find the scene root element.")
253   Возвращает NewSceneState
256 Если (FoundUnsupportedTypes != EDatasmithElementType::None && NewSceneState->Scene)
258   Объявляет — IDatasmithScene& Scene = *NewSceneState->Scene;
260   Если (EnumHasAllFlags(FoundUnsupportedTypes, EDatasmithElementType::Material))
262     Вызывает UE_LOGF(LogDatasmith, Warning, "Datasmith scene \"%ls\" imported with DirectLink contains deprecated IDatasmithMaterialElement, they will be ignored.", Scene.GetName())
263     Цикл — for (int MaterialIndex = Scene.GetMaterialsCount() - 1; 0 <= MaterialIndex; --MaterialIndex)
265       Объявляет — TSharedPtr<IDatasmithBaseMaterialElement> CurrentMaterial = Scene.GetMaterial(MaterialIndex);
266       Если (CurrentMaterial && CurrentMaterial->IsA(UnsupportedTypes))
268         Вызывает Scene.RemoveMaterialAt(MaterialIndex)
274 Возвращает NewSceneState
```

<a id="sym-1279407"></a>

## FDatasmithSceneReceiver::FSceneHashTable::FromSceneSnapshot

Source/Runtime/Datasmith/DatasmithCore/Private/DirectLink/DatasmithSceneReceiver.cpp, строка 278 · function

```
FDatasmithSceneReceiver::FSceneHashTable FDatasmithSceneReceiver::FSceneHashTable::FromSceneSnapshot(const DirectLink::FSceneSnapshot & SceneSnapshot)
```

Границы Ctags · строки 278–291

```
280 Объявляет — FSceneHashTable Out;
281 Перебор — for (const auto& Pair : SceneSnapshot.Elements)
283   Объявляет — const DirectLink::FSceneGraphId& Id = Pair.Key;
284   Объявляет — const TSharedRef<DirectLink::FElementSnapshot> ElementSnapshot = Pair.Value;
286   Вызывает Out.ElementHashes.Emplace(Id, ElementSnapshot->GetHash())
289 Вызывает Out.ElementHashes.KeySort(TLess<>())
290 Возвращает Out
```

<a id="sym-1279408"></a>

## IDatasmithBaseAnimationElement::IsSubType

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 16 · prototype

```
bool IDatasmithBaseAnimationElement::IsSubType(const EDatasmithElementAnimationSubType AnimSubType) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279409"></a>

## IDatasmithBaseAnimationElement::SetCompletionMode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 19 · prototype

```
void IDatasmithBaseAnimationElement::SetCompletionMode(EDatasmithCompletionMode CompletionMode)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279410"></a>

## IDatasmithBaseAnimationElement::GetCompletionMode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 22 · prototype

```
EDatasmithCompletionMode IDatasmithBaseAnimationElement::GetCompletionMode() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279411"></a>

## IDatasmithTransformAnimationElement::~IDatasmithTransformAnimationElement

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 29 · prototype

```
IDatasmithTransformAnimationElement::~IDatasmithTransformAnimationElement()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279412"></a>

## IDatasmithTransformAnimationElement::AddFrame

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 32 · prototype

```
void IDatasmithTransformAnimationElement::AddFrame(EDatasmithTransformType TransformType,const FDatasmithTransformFrameInfo & FrameInfo)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279413"></a>

## IDatasmithTransformAnimationElement::GetFramesCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 35 · prototype

```
int32 IDatasmithTransformAnimationElement::GetFramesCount(EDatasmithTransformType TransformType) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279414"></a>

## IDatasmithTransformAnimationElement::SetCurveInterpMode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 38 · prototype

```
void IDatasmithTransformAnimationElement::SetCurveInterpMode(EDatasmithTransformType TransformType,EDatasmithCurveInterpMode CurveInterpMode)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279415"></a>

## IDatasmithTransformAnimationElement::GetCurveInterpMode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 41 · prototype

```
EDatasmithCurveInterpMode IDatasmithTransformAnimationElement::GetCurveInterpMode(EDatasmithTransformType TransformType) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279416"></a>

## IDatasmithTransformAnimationElement::GetFrame

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 44 · prototype

```
const FDatasmithTransformFrameInfo & IDatasmithTransformAnimationElement::GetFrame(EDatasmithTransformType TransformType,int32 Index) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279417"></a>

## IDatasmithTransformAnimationElement::RemoveFrame

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 47 · prototype

```
void IDatasmithTransformAnimationElement::RemoveFrame(EDatasmithTransformType TransformType,int32 Index)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279418"></a>

## IDatasmithTransformAnimationElement::GetEnabledTransformChannels

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 50 · prototype

```
EDatasmithTransformChannels IDatasmithTransformAnimationElement::GetEnabledTransformChannels() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279419"></a>

## IDatasmithTransformAnimationElement::SetEnabledTransformChannels

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 53 · prototype

```
void IDatasmithTransformAnimationElement::SetEnabledTransformChannels(EDatasmithTransformChannels Channels)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279420"></a>

## IDatasmithVisibilityAnimationElement::~IDatasmithVisibilityAnimationElement

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 60 · prototype

```
IDatasmithVisibilityAnimationElement::~IDatasmithVisibilityAnimationElement()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279421"></a>

## IDatasmithVisibilityAnimationElement::AddFrame

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 63 · prototype

```
void IDatasmithVisibilityAnimationElement::AddFrame(const FDatasmithVisibilityFrameInfo & FrameInfo)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279422"></a>

## IDatasmithVisibilityAnimationElement::GetFramesCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 66 · prototype

```
int32 IDatasmithVisibilityAnimationElement::GetFramesCount() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279423"></a>

## IDatasmithVisibilityAnimationElement::SetCurveInterpMode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 69 · prototype

```
void IDatasmithVisibilityAnimationElement::SetCurveInterpMode(EDatasmithCurveInterpMode CurveInterpMode)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279424"></a>

## IDatasmithVisibilityAnimationElement::GetCurveInterpMode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 72 · prototype

```
EDatasmithCurveInterpMode IDatasmithVisibilityAnimationElement::GetCurveInterpMode() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279425"></a>

## IDatasmithVisibilityAnimationElement::GetFrame

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 75 · prototype

```
const FDatasmithVisibilityFrameInfo & IDatasmithVisibilityAnimationElement::GetFrame(int32 Index) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279426"></a>

## IDatasmithVisibilityAnimationElement::RemoveFrame

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 78 · prototype

```
void IDatasmithVisibilityAnimationElement::RemoveFrame(int32 Index)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279427"></a>

## IDatasmithVisibilityAnimationElement::SetPropagateToChildren

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 81 · prototype

```
void IDatasmithVisibilityAnimationElement::SetPropagateToChildren(bool bPropagate)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279428"></a>

## IDatasmithVisibilityAnimationElement::GetPropagateToChildren

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 84 · prototype

```
bool IDatasmithVisibilityAnimationElement::GetPropagateToChildren() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279429"></a>

## IDatasmithSubsequenceAnimationElement::~IDatasmithSubsequenceAnimationElement

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 91 · prototype

```
IDatasmithSubsequenceAnimationElement::~IDatasmithSubsequenceAnimationElement()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279430"></a>

## IDatasmithSubsequenceAnimationElement::GetStartTime

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 94 · prototype

```
FFrameNumber IDatasmithSubsequenceAnimationElement::GetStartTime() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279431"></a>

## IDatasmithSubsequenceAnimationElement::SetStartTime

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 97 · prototype

```
void IDatasmithSubsequenceAnimationElement::SetStartTime(FFrameNumber InStartTime)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279432"></a>

## IDatasmithSubsequenceAnimationElement::GetDuration

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 100 · prototype

```
int32 IDatasmithSubsequenceAnimationElement::GetDuration() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279433"></a>

## IDatasmithSubsequenceAnimationElement::SetDuration

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 103 · prototype

```
void IDatasmithSubsequenceAnimationElement::SetDuration(int32 InDuration)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279434"></a>

## IDatasmithSubsequenceAnimationElement::GetTimeScale

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 106 · prototype

```
float IDatasmithSubsequenceAnimationElement::GetTimeScale() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279435"></a>

## IDatasmithSubsequenceAnimationElement::SetTimeScale

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 109 · prototype

```
void IDatasmithSubsequenceAnimationElement::SetTimeScale(float InTimeScale)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279436"></a>

## IDatasmithSubsequenceAnimationElement::GetSubsequence

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 112 · prototype

```
TWeakPtr<IDatasmithLevelSequenceElement> IDatasmithSubsequenceAnimationElement::GetSubsequence() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279437"></a>

## IDatasmithSubsequenceAnimationElement::SetSubsequence

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 115 · prototype

```
void IDatasmithSubsequenceAnimationElement::SetSubsequence(TWeakPtr<IDatasmithLevelSequenceElement> InSubsequence)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279438"></a>

## IDatasmithLevelSequenceElement::~IDatasmithLevelSequenceElement

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 122 · prototype

```
IDatasmithLevelSequenceElement::~IDatasmithLevelSequenceElement()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279439"></a>

## IDatasmithLevelSequenceElement::GetFile

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 125 · prototype

```
const TCHAR * IDatasmithLevelSequenceElement::GetFile() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279440"></a>

## IDatasmithLevelSequenceElement::SetFile

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 128 · prototype

```
void IDatasmithLevelSequenceElement::SetFile(const TCHAR * InFile)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279441"></a>

## IDatasmithLevelSequenceElement::GetFileHash

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 131 · prototype

```
FMD5Hash IDatasmithLevelSequenceElement::GetFileHash() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279442"></a>

## IDatasmithLevelSequenceElement::SetFileHash

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 134 · prototype

```
void IDatasmithLevelSequenceElement::SetFileHash(FMD5Hash Hash)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279443"></a>

## IDatasmithLevelSequenceElement::GetFrameRate

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 137 · prototype

```
float IDatasmithLevelSequenceElement::GetFrameRate() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279444"></a>

## IDatasmithLevelSequenceElement::SetFrameRate

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 140 · prototype

```
void IDatasmithLevelSequenceElement::SetFrameRate(float FramePerSecs)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279445"></a>

## IDatasmithLevelSequenceElement::AddAnimation

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 147 · prototype

```
void IDatasmithLevelSequenceElement::AddAnimation(const TSharedRef<IDatasmithBaseAnimationElement> & InAnimation)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279446"></a>

## IDatasmithLevelSequenceElement::GetAnimationsCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 150 · prototype

```
int32 IDatasmithLevelSequenceElement::GetAnimationsCount() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279447"></a>

## IDatasmithLevelSequenceElement::GetAnimation

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 153 · prototype

```
TSharedPtr<IDatasmithBaseAnimationElement> IDatasmithLevelSequenceElement::GetAnimation(int32 InIndex)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279448"></a>

## IDatasmithLevelSequenceElement::RemoveAnimation

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationElements.h, строка 160 · prototype

```
void IDatasmithLevelSequenceElement::RemoveAnimation(const TSharedRef<IDatasmithBaseAnimationElement> & InAnimation)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279449"></a>

## FDatasmithAnimationSerializer::Serialize

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationSerializer.h, строка 18 · prototype

```
UE_API bool FDatasmithAnimationSerializer::Serialize(const TSharedRef<IDatasmithLevelSequenceElement> & LevelSequence,const TCHAR * FilePath,bool bDebugFormat=false)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278027)

<a id="sym-1279450"></a>

## FDatasmithAnimationSerializer::Deserialize

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithAnimationSerializer.h, строка 19 · prototype

```
UE_API bool FDatasmithAnimationSerializer::Deserialize(const TSharedRef<IDatasmithLevelSequenceElement> & LevelSequence,const TCHAR * FilePath)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278028)

<a id="sym-1279451"></a>

## FDatasmithClothPattern::IsValid

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 46 · function

```
bool FDatasmithClothPattern::IsValid() const
```

AST · строки 46–46

```
46 Возвращает SimRestPosition.Num() == SimPosition.Num() && SimTriangleIndices.Num() % 3 == 0 && SimTriangleIndices.Num()
```

<a id="sym-1279452"></a>

## UDatasmithClothAssetFactory::UDatasmithClothAssetFactory

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 108 · prototype

```
UDatasmithClothAssetFactory::UDatasmithClothAssetFactory()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279453"></a>

## UDatasmithClothAssetFactory::~UDatasmithClothAssetFactory

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 110 · prototype

```
UDatasmithClothAssetFactory::~UDatasmithClothAssetFactory()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279454"></a>

## UDatasmithClothAssetFactory::CreateClothAsset

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 113 · prototype

```
UObject * UDatasmithClothAssetFactory::CreateClothAsset(UObject * Outer,const FName & Name,EObjectFlags Flags) const
```

Явное объявление · строки 113–113

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1279455"></a>

## UDatasmithClothAssetFactory::DuplicateClothAsset

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 117 · prototype

```
UObject * UDatasmithClothAssetFactory::DuplicateClothAsset(UObject * ClothAsset,UObject * Outer,const FName & Name) const
```

Явное объявление · строки 117–117

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1279456"></a>

## UDatasmithClothAssetFactory::InitializeClothAsset

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 122 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDatasmithClothAssetFactory::InitializeClothAsset(UObject * ClothAsset,const FDatasmithCloth & DatasmithCloth) const
```

Явное объявление · строки 122–122

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1279457"></a>

## UDatasmithClothComponentFactory::UDatasmithClothComponentFactory

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 136 · prototype

```
UDatasmithClothComponentFactory::UDatasmithClothComponentFactory()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279458"></a>

## UDatasmithClothComponentFactory::~UDatasmithClothComponentFactory

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 138 · prototype

```
UDatasmithClothComponentFactory::~UDatasmithClothComponentFactory()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279459"></a>

## UDatasmithClothComponentFactory::CreateClothComponent

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 141 · prototype

```
USceneComponent * UDatasmithClothComponentFactory::CreateClothComponent(UObject * Outer) const
```

Явное объявление · строки 141–141

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1279460"></a>

## UDatasmithClothComponentFactory::InitializeClothComponent

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 145 · prototype

```
void UDatasmithClothComponentFactory::InitializeClothComponent(USceneComponent * ClothComponent,UObject * ClothAsset,USceneComponent * RootComponent) const
```

Явное объявление · строки 145–145

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1279461"></a>

## IDatasmithClothFactoryClassesProvider::IDatasmithClothFactoryClassesProvider

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 156 · prototype

```
IDatasmithClothFactoryClassesProvider::IDatasmithClothFactoryClassesProvider()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279462"></a>

## IDatasmithClothFactoryClassesProvider::~IDatasmithClothFactoryClassesProvider

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 157 · prototype

```
IDatasmithClothFactoryClassesProvider::~IDatasmithClothFactoryClassesProvider()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279463"></a>

## IDatasmithClothFactoryClassesProvider::GetName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 159 · prototype

```
FName IDatasmithClothFactoryClassesProvider::GetName() const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279464"></a>

## IDatasmithClothFactoryClassesProvider::GetClothAssetFactoryClass

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 161 · prototype

```
TSubclassOf<UDatasmithClothAssetFactory> IDatasmithClothFactoryClassesProvider::GetClothAssetFactoryClass() const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279465"></a>

## IDatasmithClothFactoryClassesProvider::GetClothComponentFactoryClass

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCloth.h, строка 162 · prototype

```
TSubclassOf<UDatasmithClothComponentFactory> IDatasmithClothFactoryClassesProvider::GetClothComponentFactoryClass() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279466"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithCore.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDatasmith,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1279467"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithDefinitions.h, строка 61 · prototype

```
ENUM_CLASS_FLAGS(EDatasmithElementType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1279468"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithDefinitions.h, строка 72 · prototype

```
ENUM_CLASS_FLAGS(EDatasmithElementAnimationSubType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1279469"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithDefinitions.h, строка 86 · prototype

```
ENUM_CLASS_FLAGS(EDatasmithElementVariantSubType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1279470"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithDefinitions.h, строка 131 · prototype

```
ENUM_CLASS_FLAGS(EDatasmithTransformChannels)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1279471"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithDefinitions.h, строка 427 · prototype

```
ENUM_CLASS_FLAGS(EDatasmithPropertyCategory) const
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1279472"></a>

## IDatasmithExpressionInput::GetInputName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 12 · function

```
const TCHAR * IDatasmithExpressionInput::GetInputName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает GetName()
```

<a id="sym-1279473"></a>

## IDatasmithExpressionInput::GetExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 14 · prototype

```
IDatasmithMaterialExpression * IDatasmithExpressionInput::GetExpression()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279474"></a>

## IDatasmithExpressionInput::GetExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 15 · prototype

```
const IDatasmithMaterialExpression * IDatasmithExpressionInput::GetExpression() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279475"></a>

## IDatasmithExpressionInput::SetExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 16 · prototype

```
void IDatasmithExpressionInput::SetExpression(IDatasmithMaterialExpression * InExpression)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279476"></a>

## IDatasmithExpressionInput::GetOutputIndex

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 18 · prototype

```
int32 IDatasmithExpressionInput::GetOutputIndex() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279477"></a>

## IDatasmithExpressionInput::SetOutputIndex

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 19 · prototype

```
void IDatasmithExpressionInput::SetOutputIndex(int32 InOutputIndex)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279478"></a>

## IDatasmithExpressionOutput::~IDatasmithExpressionOutput

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 25 · prototype

```
IDatasmithExpressionOutput::~IDatasmithExpressionOutput()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279479"></a>

## IDatasmithExpressionOutput::GetOutputName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 28 · function

```
const TCHAR * IDatasmithExpressionOutput::GetOutputName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает GetName()
```

<a id="sym-1279480"></a>

## IDatasmithExpressionOutput::SetOutputName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 30 · function

```
void IDatasmithExpressionOutput::SetOutputName(const TCHAR * InOutputName)
```

Передаёт управление SetName с аргументами  InOutputName . Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает SetName( InOutputName )
```

<a id="sym-1279481"></a>

## IDatasmithMaterialExpression::~IDatasmithMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 40 · prototype

```
IDatasmithMaterialExpression::~IDatasmithMaterialExpression()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279482"></a>

## IDatasmithMaterialExpression::GetType

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 46 · function

```
EDatasmithMaterialExpressionType IDatasmithMaterialExpression::GetType() const
```

Возвращает результат GetExpressionType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает GetExpressionType()
```

<a id="sym-1279483"></a>

## IDatasmithMaterialExpression::GetExpressionType

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 47 · prototype

```
EDatasmithMaterialExpressionType IDatasmithMaterialExpression::GetExpressionType() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279484"></a>

## IDatasmithMaterialExpression::IsA

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 49 · function

```
bool IDatasmithMaterialExpression::IsA(const EDatasmithMaterialExpressionType ExpressionType) const
```

Возвращает результат IsSubType с аргументами ExpressionType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает IsSubType(ExpressionType)
```

<a id="sym-1279485"></a>

## IDatasmithMaterialExpression::IsSubType

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 51 · prototype

```
bool IDatasmithMaterialExpression::IsSubType(const EDatasmithMaterialExpressionType ExpressionType) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279486"></a>

## IDatasmithMaterialExpression::ConnectExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 54 · prototype

```
void IDatasmithMaterialExpression::ConnectExpression(IDatasmithExpressionInput & ExpressionInput)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279487"></a>

## IDatasmithMaterialExpression::ConnectExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 57 · prototype

```
void IDatasmithMaterialExpression::ConnectExpression(IDatasmithExpressionInput & ExpressionInput,int32 OutputIndex)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279488"></a>

## IDatasmithMaterialExpression::GetInputCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 59 · prototype

```
int32 IDatasmithMaterialExpression::GetInputCount() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279489"></a>

## IDatasmithMaterialExpression::GetInput

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 60 · prototype

```
IDatasmithExpressionInput * IDatasmithMaterialExpression::GetInput(int32 Index)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279490"></a>

## IDatasmithMaterialExpression::GetInput

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 61 · prototype

```
const IDatasmithExpressionInput * IDatasmithMaterialExpression::GetInput(int32 Index) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279491"></a>

## IDatasmithMaterialExpression::GetDefaultOutputIndex

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 64 · prototype

```
int32 IDatasmithMaterialExpression::GetDefaultOutputIndex() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279492"></a>

## IDatasmithMaterialExpression::SetDefaultOutputIndex

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 65 · prototype

```
void IDatasmithMaterialExpression::SetDefaultOutputIndex(int32 OutputIndex)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279493"></a>

## IDatasmithMaterialExpression::ResetExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 68 · prototype

```
void IDatasmithMaterialExpression::ResetExpression()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279494"></a>

## IDatasmithExpressionParameter::~IDatasmithExpressionParameter

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 74 · prototype

```
IDatasmithExpressionParameter::~IDatasmithExpressionParameter()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279495"></a>

## IDatasmithExpressionParameter::GetGroupName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 76 · prototype

```
const TCHAR * IDatasmithExpressionParameter::GetGroupName() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279496"></a>

## IDatasmithExpressionParameter::SetGroupName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 77 · prototype

```
void IDatasmithExpressionParameter::SetGroupName(const TCHAR * InGroupName)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279497"></a>

## IDatasmithMaterialExpressionBool::GetBool

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 86 · prototype

```
bool & IDatasmithMaterialExpressionBool::GetBool()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279498"></a>

## IDatasmithMaterialExpressionBool::GetBool

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 87 · prototype

```
const bool & IDatasmithMaterialExpressionBool::GetBool() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279499"></a>

## IDatasmithMaterialExpressionColor::GetColor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 93 · prototype

```
FLinearColor & IDatasmithMaterialExpressionColor::GetColor()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279500"></a>

## IDatasmithMaterialExpressionColor::GetColor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 94 · prototype

```
const FLinearColor & IDatasmithMaterialExpressionColor::GetColor() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279501"></a>

## IDatasmithMaterialExpressionScalar::GetScalar

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 100 · prototype

```
float & IDatasmithMaterialExpressionScalar::GetScalar()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279502"></a>

## IDatasmithMaterialExpressionScalar::GetScalar

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 101 · prototype

```
const float & IDatasmithMaterialExpressionScalar::GetScalar() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279503"></a>

## IDatasmithMaterialExpressionTexture::GetTexturePathName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 107 · prototype

```
const TCHAR * IDatasmithMaterialExpressionTexture::GetTexturePathName() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279504"></a>

## IDatasmithMaterialExpressionTexture::SetTexturePathName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 108 · prototype

```
void IDatasmithMaterialExpressionTexture::SetTexturePathName(const TCHAR * InTexturePathName)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279505"></a>

## IDatasmithMaterialExpressionTexture::GetInputCoordinate

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 113 · prototype

```
IDatasmithExpressionInput & IDatasmithMaterialExpressionTexture::GetInputCoordinate()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279506"></a>

## IDatasmithMaterialExpressionTexture::GetInputCoordinate

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 114 · prototype

```
const IDatasmithExpressionInput & IDatasmithMaterialExpressionTexture::GetInputCoordinate() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279507"></a>

## IDatasmithMaterialExpressionTextureCoordinate::GetCoordinateIndex

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 129 · prototype

```
int32 IDatasmithMaterialExpressionTextureCoordinate::GetCoordinateIndex() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279508"></a>

## IDatasmithMaterialExpressionTextureCoordinate::SetCoordinateIndex

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 130 · prototype

```
void IDatasmithMaterialExpressionTextureCoordinate::SetCoordinateIndex(int32 InCoordinateIndex)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279509"></a>

## IDatasmithMaterialExpressionTextureCoordinate::GetUTiling

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 132 · prototype

```
float IDatasmithMaterialExpressionTextureCoordinate::GetUTiling() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279510"></a>

## IDatasmithMaterialExpressionTextureCoordinate::SetUTiling

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 133 · prototype

```
void IDatasmithMaterialExpressionTextureCoordinate::SetUTiling(float InUTiling)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279511"></a>

## IDatasmithMaterialExpressionTextureCoordinate::GetVTiling

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 135 · prototype

```
float IDatasmithMaterialExpressionTextureCoordinate::GetVTiling() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279512"></a>

## IDatasmithMaterialExpressionTextureCoordinate::SetVTiling

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 136 · prototype

```
void IDatasmithMaterialExpressionTextureCoordinate::SetVTiling(float InVTiling)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279513"></a>

## IDatasmithMaterialExpressionFlattenNormal::GetNormal

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 145 · prototype

```
IDatasmithExpressionInput & IDatasmithMaterialExpressionFlattenNormal::GetNormal()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279514"></a>

## IDatasmithMaterialExpressionFlattenNormal::GetNormal

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 146 · prototype

```
const IDatasmithExpressionInput & IDatasmithMaterialExpressionFlattenNormal::GetNormal() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279515"></a>

## IDatasmithMaterialExpressionFlattenNormal::GetFlatness

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 148 · prototype

```
IDatasmithExpressionInput & IDatasmithMaterialExpressionFlattenNormal::GetFlatness()
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279516"></a>

## IDatasmithMaterialExpressionFlattenNormal::GetFlatness

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 149 · prototype

```
const IDatasmithExpressionInput & IDatasmithMaterialExpressionFlattenNormal::GetFlatness() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279517"></a>

## IDatasmithMaterialExpressionCustom::SetCode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 161 · prototype

```
void IDatasmithMaterialExpressionCustom::SetCode(const TCHAR * InCode)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279518"></a>

## IDatasmithMaterialExpressionCustom::GetCode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 162 · prototype

```
const TCHAR * IDatasmithMaterialExpressionCustom::GetCode() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279519"></a>

## IDatasmithMaterialExpressionCustom::SetOutputType

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 164 · prototype

```
void IDatasmithMaterialExpressionCustom::SetOutputType(EDatasmithShaderDataType InOutputType)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279520"></a>

## IDatasmithMaterialExpressionCustom::GetOutputType

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 165 · prototype

```
EDatasmithShaderDataType IDatasmithMaterialExpressionCustom::GetOutputType() const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279521"></a>

## IDatasmithMaterialExpressionCustom::SetDescription

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 167 · prototype

```
void IDatasmithMaterialExpressionCustom::SetDescription(const TCHAR * InDescription)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279522"></a>

## IDatasmithMaterialExpressionCustom::GetDescription

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 168 · prototype

```
const TCHAR * IDatasmithMaterialExpressionCustom::GetDescription() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279523"></a>

## IDatasmithMaterialExpressionCustom::GetIncludeFilePathCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 170 · prototype

```
int32 IDatasmithMaterialExpressionCustom::GetIncludeFilePathCount() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279524"></a>

## IDatasmithMaterialExpressionCustom::AddIncludeFilePath

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 171 · prototype

```
void IDatasmithMaterialExpressionCustom::AddIncludeFilePath(const TCHAR * Path)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279525"></a>

## IDatasmithMaterialExpressionCustom::GetIncludeFilePath

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 172 · prototype

```
const TCHAR * IDatasmithMaterialExpressionCustom::GetIncludeFilePath(int32 Index) const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279526"></a>

## IDatasmithMaterialExpressionCustom::GetAdditionalDefineCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 174 · prototype

```
int32 IDatasmithMaterialExpressionCustom::GetAdditionalDefineCount() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279527"></a>

## IDatasmithMaterialExpressionCustom::AddAdditionalDefine

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 175 · prototype

```
void IDatasmithMaterialExpressionCustom::AddAdditionalDefine(const TCHAR * Define)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279528"></a>

## IDatasmithMaterialExpressionCustom::GetAdditionalDefine

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 176 · prototype

```
const TCHAR * IDatasmithMaterialExpressionCustom::GetAdditionalDefine(int32 Index) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279529"></a>

## IDatasmithMaterialExpressionCustom::GetArgumentNameCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 178 · prototype

```
int32 IDatasmithMaterialExpressionCustom::GetArgumentNameCount() const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279530"></a>

## IDatasmithMaterialExpressionCustom::SetArgumentName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 179 · prototype

```
void IDatasmithMaterialExpressionCustom::SetArgumentName(int32 ArgIndex,const TCHAR * ArgName)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279531"></a>

## IDatasmithMaterialExpressionCustom::GetArgumentName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 180 · prototype

```
const TCHAR * IDatasmithMaterialExpressionCustom::GetArgumentName(int32 ArgIndex) const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279532"></a>

## IDatasmithMaterialExpressionGeneric::SetExpressionName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 186 · prototype

```
void IDatasmithMaterialExpressionGeneric::SetExpressionName(const TCHAR * InExpressionName)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279533"></a>

## IDatasmithMaterialExpressionGeneric::GetExpressionName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 187 · prototype

```
const TCHAR * IDatasmithMaterialExpressionGeneric::GetExpressionName() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279534"></a>

## IDatasmithMaterialExpressionGeneric::GetPropertiesCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 190 · prototype

```
int32 IDatasmithMaterialExpressionGeneric::GetPropertiesCount() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279535"></a>

## IDatasmithMaterialExpressionGeneric::GetProperty

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 193 · prototype

```
const TSharedPtr<IDatasmithKeyValueProperty> & IDatasmithMaterialExpressionGeneric::GetProperty(int32 i) const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279536"></a>

## IDatasmithMaterialExpressionGeneric::GetProperty

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 194 · prototype

```
TSharedPtr<IDatasmithKeyValueProperty> & IDatasmithMaterialExpressionGeneric::GetProperty(int32 i)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279537"></a>

## IDatasmithMaterialExpressionGeneric::GetPropertyByName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 197 · prototype

```
const TSharedPtr<IDatasmithKeyValueProperty> & IDatasmithMaterialExpressionGeneric::GetPropertyByName(const TCHAR * Name) const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279538"></a>

## IDatasmithMaterialExpressionGeneric::GetPropertyByName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 198 · prototype

```
TSharedPtr<IDatasmithKeyValueProperty> & IDatasmithMaterialExpressionGeneric::GetPropertyByName(const TCHAR * Name)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279539"></a>

## IDatasmithMaterialExpressionGeneric::AddProperty

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 201 · prototype

```
void IDatasmithMaterialExpressionGeneric::AddProperty(const TSharedPtr<IDatasmithKeyValueProperty> & Property)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279540"></a>

## IDatasmithMaterialExpressionFunctionCall::SetFunctionPathName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 207 · prototype

```
void IDatasmithMaterialExpressionFunctionCall::SetFunctionPathName(const TCHAR * InFunctionPathName)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279541"></a>

## IDatasmithMaterialExpressionFunctionCall::GetFunctionPathName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 208 · prototype

```
const TCHAR * IDatasmithMaterialExpressionFunctionCall::GetFunctionPathName() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279542"></a>

## IDatasmithUEPbrMaterialElement::GetBaseColor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 215 · prototype

```
IDatasmithExpressionInput & IDatasmithUEPbrMaterialElement::GetBaseColor()
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279543"></a>

## IDatasmithUEPbrMaterialElement::GetMetallic

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 216 · prototype

```
IDatasmithExpressionInput & IDatasmithUEPbrMaterialElement::GetMetallic()
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279544"></a>

## IDatasmithUEPbrMaterialElement::GetSpecular

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 217 · prototype

```
IDatasmithExpressionInput & IDatasmithUEPbrMaterialElement::GetSpecular()
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279545"></a>

## IDatasmithUEPbrMaterialElement::GetRoughness

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 218 · prototype

```
IDatasmithExpressionInput & IDatasmithUEPbrMaterialElement::GetRoughness()
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279546"></a>

## IDatasmithUEPbrMaterialElement::GetEmissiveColor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 219 · prototype

```
IDatasmithExpressionInput & IDatasmithUEPbrMaterialElement::GetEmissiveColor()
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279547"></a>

## IDatasmithUEPbrMaterialElement::GetOpacity

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 220 · prototype

```
IDatasmithExpressionInput & IDatasmithUEPbrMaterialElement::GetOpacity()
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279548"></a>

## IDatasmithUEPbrMaterialElement::GetNormal

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 221 · prototype

```
IDatasmithExpressionInput & IDatasmithUEPbrMaterialElement::GetNormal()
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279549"></a>

## IDatasmithUEPbrMaterialElement::GetRefraction

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 222 · prototype

```
IDatasmithExpressionInput & IDatasmithUEPbrMaterialElement::GetRefraction()
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279550"></a>

## IDatasmithUEPbrMaterialElement::GetAmbientOcclusion

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 223 · prototype

```
IDatasmithExpressionInput & IDatasmithUEPbrMaterialElement::GetAmbientOcclusion()
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279551"></a>

## IDatasmithUEPbrMaterialElement::GetClearCoat

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 224 · prototype

```
IDatasmithExpressionInput & IDatasmithUEPbrMaterialElement::GetClearCoat()
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279552"></a>

## IDatasmithUEPbrMaterialElement::GetClearCoatRoughness

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 225 · prototype

```
IDatasmithExpressionInput & IDatasmithUEPbrMaterialElement::GetClearCoatRoughness()
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279553"></a>

## IDatasmithUEPbrMaterialElement::GetWorldPositionOffset

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 226 · prototype

```
IDatasmithExpressionInput & IDatasmithUEPbrMaterialElement::GetWorldPositionOffset()
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279554"></a>

## IDatasmithUEPbrMaterialElement::GetMaterialAttributes

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 227 · prototype

```
IDatasmithExpressionInput & IDatasmithUEPbrMaterialElement::GetMaterialAttributes()
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279555"></a>

## IDatasmithUEPbrMaterialElement::GetBlendMode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 230 · prototype

```
int IDatasmithUEPbrMaterialElement::GetBlendMode() const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279556"></a>

## IDatasmithUEPbrMaterialElement::SetBlendMode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 231 · prototype

```
void IDatasmithUEPbrMaterialElement::SetBlendMode(int InBlendMode)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279557"></a>

## IDatasmithUEPbrMaterialElement::GetTwoSided

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 233 · prototype

```
bool IDatasmithUEPbrMaterialElement::GetTwoSided() const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279558"></a>

## IDatasmithUEPbrMaterialElement::SetTwoSided

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 234 · prototype

```
void IDatasmithUEPbrMaterialElement::SetTwoSided(bool bTwoSided)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279559"></a>

## IDatasmithUEPbrMaterialElement::GetIsThinSurface

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 236 · prototype

```
bool IDatasmithUEPbrMaterialElement::GetIsThinSurface() const
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279560"></a>

## IDatasmithUEPbrMaterialElement::SetIsThinSurface

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 237 · prototype

```
void IDatasmithUEPbrMaterialElement::SetIsThinSurface(bool bIsThinSurface)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279561"></a>

## IDatasmithUEPbrMaterialElement::GetUseMaterialAttributes

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 239 · prototype

```
bool IDatasmithUEPbrMaterialElement::GetUseMaterialAttributes() const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279562"></a>

## IDatasmithUEPbrMaterialElement::SetUseMaterialAttributes

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 240 · prototype

```
void IDatasmithUEPbrMaterialElement::SetUseMaterialAttributes(bool bInUseMaterialAttributes)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279563"></a>

## IDatasmithUEPbrMaterialElement::GetMaterialFunctionOnly

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 243 · prototype

```
bool IDatasmithUEPbrMaterialElement::GetMaterialFunctionOnly() const
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279564"></a>

## IDatasmithUEPbrMaterialElement::SetMaterialFunctionOnly

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 244 · prototype

```
void IDatasmithUEPbrMaterialElement::SetMaterialFunctionOnly(bool bInMaterialFunctionOnly)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279565"></a>

## IDatasmithUEPbrMaterialElement::GetOpacityMaskClipValue

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 246 · prototype

```
float IDatasmithUEPbrMaterialElement::GetOpacityMaskClipValue() const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279566"></a>

## IDatasmithUEPbrMaterialElement::SetOpacityMaskClipValue

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 247 · prototype

```
void IDatasmithUEPbrMaterialElement::SetOpacityMaskClipValue(float InClipValue)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279567"></a>

## IDatasmithUEPbrMaterialElement::GetTranslucencyLightingMode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 249 · prototype

```
int IDatasmithUEPbrMaterialElement::GetTranslucencyLightingMode() const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279568"></a>

## IDatasmithUEPbrMaterialElement::SetTranslucencyLightingMode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 251 · prototype

```
void IDatasmithUEPbrMaterialElement::SetTranslucencyLightingMode(int InMode)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279569"></a>

## IDatasmithUEPbrMaterialElement::GetExpressionsCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 253 · prototype

```
int32 IDatasmithUEPbrMaterialElement::GetExpressionsCount() const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279570"></a>

## IDatasmithUEPbrMaterialElement::GetExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 254 · prototype

```
IDatasmithMaterialExpression * IDatasmithUEPbrMaterialElement::GetExpression(int32 Index)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279571"></a>

## IDatasmithUEPbrMaterialElement::GetExpressionIndex

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 255 · prototype

```
int32 IDatasmithUEPbrMaterialElement::GetExpressionIndex(const IDatasmithMaterialExpression * Expression) const
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279572"></a>

## IDatasmithUEPbrMaterialElement::AddMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 257 · prototype

```
IDatasmithMaterialExpression * IDatasmithUEPbrMaterialElement::AddMaterialExpression(const EDatasmithMaterialExpressionType ExpressionType)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279573"></a>

## IDatasmithUEPbrMaterialElement::AddMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 260 · function

```
T * IDatasmithUEPbrMaterialElement::AddMaterialExpression()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 260–263

```
262 Возвращает nullptr
```

<a id="sym-1279574"></a>

## IDatasmithUEPbrMaterialElement::ResetExpressionGraph

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 266 · prototype

```
void IDatasmithUEPbrMaterialElement::ResetExpressionGraph(bool bRemoveAllExpressions)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279575"></a>

## IDatasmithUEPbrMaterialElement::SetParentLabel

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 269 · prototype

```
void IDatasmithUEPbrMaterialElement::SetParentLabel(const TCHAR * InParentLabel)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279576"></a>

## IDatasmithUEPbrMaterialElement::GetParentLabel

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 270 · prototype

```
const TCHAR * IDatasmithUEPbrMaterialElement::GetParentLabel() const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279577"></a>

## IDatasmithUEPbrMaterialElement::SetShadingModel

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 272 · prototype

```
void IDatasmithUEPbrMaterialElement::SetShadingModel(const EDatasmithShadingModel InShadingModel)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279578"></a>

## IDatasmithUEPbrMaterialElement::GetShadingModel

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 273 · prototype

```
EDatasmithShadingModel IDatasmithUEPbrMaterialElement::GetShadingModel() const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279579"></a>

## IDatasmithUEPbrMaterialElement::AddMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 277 · function

```
IDatasmithMaterialExpressionBool * IDatasmithUEPbrMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 277–280

```
279 Возвращает static_cast< IDatasmithMaterialExpressionBool* >( AddMaterialExpression( EDatasmithMaterialExpressionType::ConstantBool ) )
```

<a id="sym-1279580"></a>

## IDatasmithUEPbrMaterialElement::AddMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 283 · function

```
IDatasmithMaterialExpressionColor * IDatasmithUEPbrMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 283–286

```
285 Возвращает static_cast< IDatasmithMaterialExpressionColor* >( AddMaterialExpression( EDatasmithMaterialExpressionType::ConstantColor ) )
```

<a id="sym-1279581"></a>

## IDatasmithUEPbrMaterialElement::AddMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 289 · function

```
IDatasmithMaterialExpressionFlattenNormal * IDatasmithUEPbrMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 289–292

```
291 Возвращает static_cast< IDatasmithMaterialExpressionFlattenNormal* >( AddMaterialExpression( EDatasmithMaterialExpressionType::FlattenNormal ) )
```

<a id="sym-1279582"></a>

## IDatasmithUEPbrMaterialElement::AddMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 295 · function

```
IDatasmithMaterialExpressionFunctionCall * IDatasmithUEPbrMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 295–298

```
297 Возвращает static_cast< IDatasmithMaterialExpressionFunctionCall* >( AddMaterialExpression( EDatasmithMaterialExpressionType::FunctionCall ) )
```

<a id="sym-1279583"></a>

## IDatasmithUEPbrMaterialElement::AddMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 301 · function

```
IDatasmithMaterialExpressionGeneric * IDatasmithUEPbrMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 301–304

```
303 Возвращает static_cast< IDatasmithMaterialExpressionGeneric* >( AddMaterialExpression( EDatasmithMaterialExpressionType::Generic ) )
```

<a id="sym-1279584"></a>

## IDatasmithUEPbrMaterialElement::AddMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 307 · function

```
IDatasmithMaterialExpressionScalar * IDatasmithUEPbrMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 307–310

```
309 Возвращает static_cast< IDatasmithMaterialExpressionScalar* >( AddMaterialExpression( EDatasmithMaterialExpressionType::ConstantScalar ) )
```

<a id="sym-1279585"></a>

## IDatasmithUEPbrMaterialElement::AddMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 313 · function

```
IDatasmithMaterialExpressionTexture * IDatasmithUEPbrMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 313–316

```
315 Возвращает static_cast< IDatasmithMaterialExpressionTexture* >( AddMaterialExpression( EDatasmithMaterialExpressionType::Texture ) )
```

<a id="sym-1279586"></a>

## IDatasmithUEPbrMaterialElement::AddMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 319 · function

```
IDatasmithMaterialExpressionTextureCoordinate * IDatasmithUEPbrMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 319–322

```
321 Возвращает static_cast< IDatasmithMaterialExpressionTextureCoordinate* >( AddMaterialExpression( EDatasmithMaterialExpressionType::TextureCoordinate ) )
```

<a id="sym-1279587"></a>

## IDatasmithUEPbrMaterialElement::AddMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialElements.h, строка 325 · function

```
IDatasmithMaterialExpressionCustom * IDatasmithUEPbrMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 325–328

```
327 Возвращает static_cast< IDatasmithMaterialExpressionCustom* >( AddMaterialExpression( EDatasmithMaterialExpressionType::Custom ) )
```

<a id="sym-1279588"></a>

## DatasmithMaterialsUtils::FUVEditParameters::FUVEditParameters

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialsUtils.h, строка 22 · function

```
DatasmithMaterialsUtils::FUVEditParameters::FUVEditParameters()
```

AST · строки 22–32

```
23 Инициализирует — : UVOffset( FVector2D::ZeroVector ) , UVTiling( FVector2D::UnitVector ) , RotationPivot( 0.f, 1.f, 0.f ) , RotationAngle( 0.f ) , ChannelIndex( 0 ) , bIsUsingRealWorldScale( false ) , bMirrorU( false ) , bMirrorV( false )
31 Пустое тело функции.
```

<a id="sym-1279589"></a>

## DatasmithMaterialsUtils::CreateTextureExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialsUtils.h, строка 63 · prototype

```
IDatasmithMaterialExpressionTexture * DatasmithMaterialsUtils::CreateTextureExpression(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const TCHAR * ParameterName,const TCHAR * TextureMapPath,const FUVEditParameters & UVParameters)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278234)

Комментарий исходника

```
Generate material expressions on a given DatasmithUEPbrMaterialElement to output a texture with UV settings applied to it
@param MaterialElement		The UEPbrMaterialElement on which to create the material expressions
@param ParameterName			The display name for the Texture expression
@param TextureMapPath		The texture to use for the Texture expression
@param UVParameters			The UVEditParameters to apply
@return						Texture expression with UVEdit applied to it; nullptr if no TextureMapPath is specified
```

<a id="sym-1279590"></a>

## DatasmithMaterialsUtils::CreateWeightedMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialsUtils.h, строка 76 · prototype

```
IDatasmithMaterialExpression * DatasmithMaterialsUtils::CreateWeightedMaterialExpression(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const TCHAR * ParameterName,TOptional<FLinearColor> Color,TOptional<float> Scalar,IDatasmithMaterialExpression * Expression,float Weight,EDatasmithTextureMode TextureMode=EDatasmithTextureMode::Diffuse)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278235)

Комментарий исходника

```
Generate material expressions on a given DatasmithUEPbrMaterialElement that output a color or scalar interpolated with a MaterialExpression
@param MaterialElement		The UEPbrMaterialElement on which to create the material expressions
@param ParameterName			The display name for the Color or Scalar input
@param Color					The color to interpolate the Expression with. If no color is given, use the scalar
@param Scalar				The scalar to interpolate the Expression with. If no color or scalar are given, use the Expression only
@param Expression			The MaterialExpression to interpolate the Color or Scalar with
@param Weight				The weight of the Expression in the interpolation
@param TextureMode			The TextureMode of the Expression to determine if it requires normal flattening (bump and normal mode) or interpolation
@return						Material expression that outputs a Color or Scalar interpolated with Expression; nullptr if no Color, Scalar or Expression are given
```

<a id="sym-1279591"></a>

## DatasmithMaterialsUtils::TemperatureToColor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMaterialsUtils.h, строка 78 · prototype

```
FLinearColor DatasmithMaterialsUtils::TemperatureToColor(float Kelvin)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278236)

<a id="sym-1279592"></a>

## FDatasmithMesh::FDatasmithMesh

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 16 · prototype

```
UE_API FDatasmithMesh::FDatasmithMesh()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278248)

<a id="sym-1279593"></a>

## FDatasmithMesh::~FDatasmithMesh

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 17 · prototype

```
UE_API FDatasmithMesh::~FDatasmithMesh()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278249)

<a id="sym-1279594"></a>

## FDatasmithMesh::FDatasmithMesh

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 19 · prototype

```
UE_API FDatasmithMesh::FDatasmithMesh(const FDatasmithMesh & Other)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278250)

<a id="sym-1279595"></a>

## FDatasmithMesh::FDatasmithMesh

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 20 · prototype

```
UE_API FDatasmithMesh::FDatasmithMesh(FDatasmithMesh && Other)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278251)

<a id="sym-1279596"></a>

## FDatasmithMesh::operator =

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 22 · prototype

```
UE_API FDatasmithMesh & FDatasmithMesh::operator =(const FDatasmithMesh & Other)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278252)

<a id="sym-1279597"></a>

## FDatasmithMesh::operator =

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 23 · prototype

```
UE_API FDatasmithMesh & FDatasmithMesh::operator =(FDatasmithMesh && Other)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278253)

<a id="sym-1279598"></a>

## FDatasmithMesh::CalculateHash

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 26 · prototype

```
UE_API FMD5Hash FDatasmithMesh::CalculateHash() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278254)

Комментарий исходника

```
Calculate mesh data hash(doesn't include name)
```

<a id="sym-1279599"></a>

## FDatasmithMesh::SetName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 28 · prototype

```
UE_API void FDatasmithMesh::SetName(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278255)

<a id="sym-1279600"></a>

## FDatasmithMesh::GetName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 29 · prototype

```
UE_API const TCHAR * FDatasmithMesh::GetName() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278256)

<a id="sym-1279601"></a>

## FDatasmithMesh::SetFacesCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 35 · prototype

```
UE_API void FDatasmithMesh::SetFacesCount(int32 NumFaces)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278257)

Комментарий исходника

```
Setting the amount of faces is mandatory before filling the array
```

<a id="sym-1279602"></a>

## FDatasmithMesh::GetFacesCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 38 · prototype

```
UE_API int32 FDatasmithMesh::GetFacesCount() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278258)

Комментарий исходника

```
Retrieves the amount of faces
```

<a id="sym-1279603"></a>

## FDatasmithMesh::SetFace

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 48 · prototype

```
UE_API void FDatasmithMesh::SetFace(int32 Index,int32 Vertex1,int32 Vertex2,int32 Vertex3,int32 MaterialId=0)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278259)

Комментарий исходника

```
Sets the geometry of the face

@param Index		value to choose the face that will be affected
@param Vertex1	Index of the first geometric vertex that defines this face
@param Vertex2	Index of the second geometric vertex that defines this face
@param Vertex3	Index of the third geometric vertex that defines this face
```

<a id="sym-1279604"></a>

## FDatasmithMesh::GetFace

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 49 · prototype

```
UE_API void FDatasmithMesh::GetFace(int32 Index,int32 & Vertex1,int32 & Vertex2,int32 & Vertex3,int32 & MaterialId) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278260)

<a id="sym-1279605"></a>

## FDatasmithMesh::SetFaceSmoothingMask

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 57 · prototype

```
UE_API void FDatasmithMesh::SetFaceSmoothingMask(int32 Index,uint32 SmoothingMask)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278283)

Комментарий исходника

```
Sets the smoothing mask of the face

@param Index			Index of the face that will be affected
@param SmoothingMask	32 bits mask, 0 means no smoothing
```

<a id="sym-1279606"></a>

## FDatasmithMesh::GetFaceSmoothingMask

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 64 · prototype

```
UE_API uint32 FDatasmithMesh::GetFaceSmoothingMask(int32 Index) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278284)

Комментарий исходника

```
Gets the smoothing mask of a face

@param Index		Index of the face to retrieve the smoothing mask from
```

<a id="sym-1279607"></a>

## FDatasmithMesh::GetMaterialsCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 66 · prototype

```
UE_API int32 FDatasmithMesh::GetMaterialsCount() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278261)

<a id="sym-1279608"></a>

## FDatasmithMesh::IsMaterialIdUsed

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 67 · prototype

```
UE_API bool FDatasmithMesh::IsMaterialIdUsed(int32 MaterialId) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278262)

<a id="sym-1279609"></a>

## FDatasmithMesh::SetVerticesCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 73 · prototype

```
UE_API void FDatasmithMesh::SetVerticesCount(int32 NumVerts)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278263)

Комментарий исходника

```
Setting the amount of geometric vertices is mandatory before filling the array
```

<a id="sym-1279610"></a>

## FDatasmithMesh::GetVerticesCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 76 · prototype

```
UE_API int32 FDatasmithMesh::GetVerticesCount() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278264)

Комментарий исходника

```
Retrieves the amount of geometric vertices. The validity of the vertex data is not guaranteed
```

<a id="sym-1279611"></a>

## FDatasmithMesh::SetVertex

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 86 · prototype

```
UE_API void FDatasmithMesh::SetVertex(int32 Index,float X,float Y,float Z)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278265)

Комментарий исходника

```
Sets the 3d position of the vertex

@param Index value to choose the vertex that will be affected
@x position on the x axis
@y position on the y axis
@z position on the z axis
```

<a id="sym-1279612"></a>

## FDatasmithMesh::GetVertex

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 87 · prototype

```
UE_API FVector3f FDatasmithMesh::GetVertex(int32 Index) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278266)

<a id="sym-1279613"></a>

## FDatasmithMesh::SetNormal

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 100 · prototype

```
UE_API void FDatasmithMesh::SetNormal(int32 Index,float X,float Y,float Z)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278267)

Комментарий исходника

```
Sets the 3d normal

@param Index value to choose the normal that will be affected
@x direction on the x axis
@y direction on the y axis
@z direction on the z axis
```

<a id="sym-1279614"></a>

## FDatasmithMesh::GetNormal

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 101 · prototype

```
UE_API FVector3f FDatasmithMesh::GetNormal(int32 Index) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278268)

<a id="sym-1279615"></a>

## FDatasmithMesh::SetUVChannelsCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 111 · prototype

```
UE_API void FDatasmithMesh::SetUVChannelsCount(int32 ChannelCount)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278269)

Комментарий исходника

```
Sets the amount of UV channels on this mesh

@param ChannelCount	The number of UV channels
```

<a id="sym-1279616"></a>

## FDatasmithMesh::AddUVChannel

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 116 · prototype

```
UE_API void FDatasmithMesh::AddUVChannel()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278270)

Комментарий исходника

```
Add a UV channel at the end
```

<a id="sym-1279617"></a>

## FDatasmithMesh::RemoveUVChannel

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 121 · prototype

```
UE_API void FDatasmithMesh::RemoveUVChannel()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278271)

Комментарий исходника

```
Remove the last UV channel
```

<a id="sym-1279618"></a>

## FDatasmithMesh::GetUVChannelsCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 124 · prototype

```
UE_API int32 FDatasmithMesh::GetUVChannelsCount() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278272)

Комментарий исходника

```
Gets the amount of UV channels on this mesh
```

<a id="sym-1279619"></a>

## FDatasmithMesh::SetUVCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 132 · prototype

```
UE_API void FDatasmithMesh::SetUVCount(int32 Channel,int32 NumVerts)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278273)

Комментарий исходника

```
Setting the amount of UV coordinates on the channel is mandatory before filling the array

@param Channel	The channel to set the numbers of UVs
@param NumVerts	The number of UVs in the channel
```

<a id="sym-1279620"></a>

## FDatasmithMesh::GetUVCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 135 · prototype

```
UE_API int32 FDatasmithMesh::GetUVCount(int32 Channel) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278274)

Комментарий исходника

```
Retrieves the amount of UV coordinates on the channel. The validity of the vertex data is not guaranteed
```

<a id="sym-1279621"></a>

## FDatasmithMesh::SetUV

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 144 · prototype

```
UE_API void FDatasmithMesh::SetUV(int32 Channel,int32 Index,double U,double V)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278275)

Комментарий исходника

```
Sets the 2d position of the UV vertex for the first uv mapping

@param Index	Value to choose the vertex that will be affected
@param U		Horizontal coordinate
@param V		Vertical coordinate
```

<a id="sym-1279622"></a>

## FDatasmithMesh::GetHashForUVChannel

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 149 · prototype

```
UE_API uint32 FDatasmithMesh::GetHashForUVChannel(int32 Channel) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278276)

Комментарий исходника

```
Get the hash for a uv channel
```

<a id="sym-1279623"></a>

## FDatasmithMesh::GetUV

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 157 · prototype

```
UE_API FVector2D FDatasmithMesh::GetUV(int32 Channel,int32 Index) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278277)

Комментарий исходника

```
Gets the UV coordinates for a channel

@param Channel	The channel we want to retrieve the UVs from
@param Index		The UV coordinates to retrieve
```

<a id="sym-1279624"></a>

## FDatasmithMesh::SetFaceUV

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 168 · prototype

```
UE_API void FDatasmithMesh::SetFaceUV(int32 Index,int32 Channel,int32 Vertex1,int32 Vertex2,int32 Vertex3)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278278)

Комментарий исходника

```
Sets the channel UV coordinates of the face

@param Index		Index of the face that will be affected
@param Channel	UV channel, starting at 0
@param Vertex1	Index of the first uv vertex that defines this face
@param Vertex2	Index of the second uv vertex that defines this face
@param Vertex3	Index of the third uv vertex that defines this face
```

<a id="sym-1279625"></a>

## FDatasmithMesh::GetFaceUV

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 179 · prototype

```
UE_API void FDatasmithMesh::GetFaceUV(int32 Index,int32 Channel,int32 & Vertex1,int32 & Vertex2,int32 & Vertex3) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278279)

Комментарий исходника

```
Gets the UV coordinates of the vertices of a face

@param Index		Index of the face to retrieve the UVs from
@param Channel	UV channel, starting at 0
@param Vertex1	Index of the first uv vertex that defines this face
@param Vertex2	Index of the second uv vertex that defines this face
@param Vertex3	Index of the third uv vertex that defines this face
```

<a id="sym-1279626"></a>

## FDatasmithMesh::GetVertexColorCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 182 · prototype

```
UE_API int32 FDatasmithMesh::GetVertexColorCount() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278280)

Комментарий исходника

```
Get the number of vertex color
```

<a id="sym-1279627"></a>

## FDatasmithMesh::SetVertexColor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 190 · prototype

```
UE_API void FDatasmithMesh::SetVertexColor(int32 Index,const FColor & Color)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278281)

Комментарий исходника

```
Set a vertex color

@param Index		Index of the vertex color that will be affected
@param Color		The color for the vertex
```

<a id="sym-1279628"></a>

## FDatasmithMesh::GetVertexColor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 197 · prototype

```
UE_API FColor FDatasmithMesh::GetVertexColor(int32 Index) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278282)

Комментарий исходника

```
Get the color for a vertex

@param Index		Index of the vertex color to retrieve
```

<a id="sym-1279629"></a>

## FDatasmithMesh::SetLightmapSourceUVChannel

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 203 · prototype

```
UE_API void FDatasmithMesh::SetLightmapSourceUVChannel(int32 Channel)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278290)

Комментарий исходника

```
Sets the UV channel that will be used as the source UVs for lightmap UVs generation at import, defaults to channel 0.
Will be overwritten during Mesh export if we choose to generate the lightmap source UVs.
```

<a id="sym-1279630"></a>

## FDatasmithMesh::GetLightmapSourceUVChannel

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 206 · prototype

```
UE_API int32 FDatasmithMesh::GetLightmapSourceUVChannel() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278291)

Комментарий исходника

```
Gets the UV channel that will be used for lightmap UVs generation at import
```

<a id="sym-1279631"></a>

## FDatasmithMesh::AddLOD

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 213 · prototype

```
UE_API void FDatasmithMesh::AddLOD(const FDatasmithMesh & InLODMesh)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278285)

Комментарий исходника

```
Adds a LOD mesh to this base LOD mesh
```

<a id="sym-1279632"></a>

## FDatasmithMesh::AddLOD

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 214 · prototype

```
UE_API void FDatasmithMesh::AddLOD(FDatasmithMesh && InLODMesh)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278286)

<a id="sym-1279633"></a>

## FDatasmithMesh::GetLODsCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 215 · prototype

```
UE_API int32 FDatasmithMesh::GetLODsCount() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278287)

<a id="sym-1279634"></a>

## FDatasmithMesh::GetLOD

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 218 · prototype

```
UE_API FDatasmithMesh * FDatasmithMesh::GetLOD(int32 Index)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278288)

Комментарий исходника

```
Gets the FDatasmithMesh LOD at the given index, if the index is invalid returns nullptr
```

<a id="sym-1279635"></a>

## FDatasmithMesh::GetLOD

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 219 · prototype

```
UE_API const FDatasmithMesh * FDatasmithMesh::GetLOD(int32 Index) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278289)

<a id="sym-1279636"></a>

## FDatasmithMesh::ComputeArea

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 225 · prototype

```
UE_API float FDatasmithMesh::ComputeArea() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278292)

Комментарий исходника

```
Returns the total surface area
```

<a id="sym-1279637"></a>

## FDatasmithMesh::GetExtents

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMesh.h, строка 228 · prototype

```
UE_API FBox3f FDatasmithMesh::GetExtents() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278293)

Комментарий исходника

```
Returns the bounding box containing all vertices of this mesh
```

<a id="sym-1279638"></a>

## FDatasmithPackedMeshes::Serialize

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMeshSerialization.h, строка 31 · prototype

```
UE_API FMD5Hash FDatasmithPackedMeshes::Serialize(FArchive & Ar,bool bSaveCompressed=true)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278299)

<a id="sym-1279639"></a>

## GetDatasmithMeshFromFile

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMeshSerialization.h, строка 34 · prototype

```
FDatasmithPackedMeshes GetDatasmithMeshFromFile(const FString & MeshPath)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278302)

<a id="sym-1279640"></a>

## FDatasmithPackedCloths::Serialize

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMeshSerialization.h, строка 49 · prototype

```
FMD5Hash FDatasmithPackedCloths::Serialize(FArchive & Ar,bool bSaveCompressed=true)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278303)

<a id="sym-1279641"></a>

## GetDatasmithClothFromFile

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMeshSerialization.h, строка 53 · prototype

```
FDatasmithPackedCloths GetDatasmithClothFromFile(const FString & Path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1279642"></a>

## FDatasmithMeshSourceModel::SerializeBulkData

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMeshUObject.h, строка 27 · prototype

```
void FDatasmithMeshSourceModel::SerializeBulkData(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278305)

<a id="sym-1279643"></a>

## UDatasmithMesh::GetFileExtension

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMeshUObject.h, строка 38 · function

```
const TCHAR * UDatasmithMesh::GetFileExtension()
```

Возвращает результат TEXT с аргументами "udsmesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает TEXT("udsmesh")
```

<a id="sym-1279644"></a>

## UDatasmithMesh::Serialize

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithMeshUObject.h, строка 40 · prototype

```
UE_API void UDatasmithMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278306)

<a id="sym-1279645"></a>

## FDatasmithSceneFactory::CreateElement

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 23 · prototype

```
UE_API TSharedPtr<IDatasmithElement> FDatasmithSceneFactory::CreateElement(EDatasmithElementType InType,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279031)

<a id="sym-1279646"></a>

## FDatasmithSceneFactory::CreateElement

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 25 · prototype

```
UE_API TSharedPtr<IDatasmithElement> FDatasmithSceneFactory::CreateElement(EDatasmithElementType InType,uint64 InSubType,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279032)

<a id="sym-1279647"></a>

## FDatasmithSceneFactory::CreateActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 27 · prototype

```
UE_API TSharedRef<IDatasmithActorElement> FDatasmithSceneFactory::CreateActor(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279033)

<a id="sym-1279648"></a>

## FDatasmithSceneFactory::CreateCameraActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 29 · prototype

```
UE_API TSharedRef<IDatasmithCameraActorElement> FDatasmithSceneFactory::CreateCameraActor(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279034)

<a id="sym-1279649"></a>

## FDatasmithSceneFactory::CreateCompositeTexture

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 31 · prototype

```
UE_API TSharedRef<IDatasmithCompositeTexture> FDatasmithSceneFactory::CreateCompositeTexture()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279035)

<a id="sym-1279650"></a>

## FDatasmithSceneFactory::CreateCustomActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 33 · prototype

```
UE_API TSharedRef<IDatasmithCustomActorElement> FDatasmithSceneFactory::CreateCustomActor(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279036)

<a id="sym-1279651"></a>

## FDatasmithSceneFactory::CreateLandscape

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 35 · prototype

```
UE_API TSharedRef<IDatasmithLandscapeElement> FDatasmithSceneFactory::CreateLandscape(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279037)

<a id="sym-1279652"></a>

## FDatasmithSceneFactory::CreatePostProcessVolume

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 37 · prototype

```
UE_API TSharedRef<IDatasmithPostProcessVolumeElement> FDatasmithSceneFactory::CreatePostProcessVolume(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279038)

<a id="sym-1279653"></a>

## FDatasmithSceneFactory::CreateEnvironment

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 39 · prototype

```
UE_API TSharedRef<IDatasmithEnvironmentElement> FDatasmithSceneFactory::CreateEnvironment(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279039)

<a id="sym-1279654"></a>

## FDatasmithSceneFactory::CreatePointLight

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 41 · prototype

```
UE_API TSharedRef<IDatasmithPointLightElement> FDatasmithSceneFactory::CreatePointLight(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279040)

<a id="sym-1279655"></a>

## FDatasmithSceneFactory::CreateSpotLight

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 42 · prototype

```
UE_API TSharedRef<IDatasmithSpotLightElement> FDatasmithSceneFactory::CreateSpotLight(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279041)

<a id="sym-1279656"></a>

## FDatasmithSceneFactory::CreateDirectionalLight

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 43 · prototype

```
UE_API TSharedRef<IDatasmithDirectionalLightElement> FDatasmithSceneFactory::CreateDirectionalLight(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279042)

<a id="sym-1279657"></a>

## FDatasmithSceneFactory::CreateAreaLight

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 44 · prototype

```
UE_API TSharedRef<IDatasmithAreaLightElement> FDatasmithSceneFactory::CreateAreaLight(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279043)

<a id="sym-1279658"></a>

## FDatasmithSceneFactory::CreateLightmassPortal

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 45 · prototype

```
UE_API TSharedRef<IDatasmithLightmassPortalElement> FDatasmithSceneFactory::CreateLightmassPortal(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279044)

<a id="sym-1279659"></a>

## FDatasmithSceneFactory::CreateKeyValueProperty

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 47 · prototype

```
UE_API TSharedRef<IDatasmithKeyValueProperty> FDatasmithSceneFactory::CreateKeyValueProperty(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279045)

<a id="sym-1279660"></a>

## FDatasmithSceneFactory::CreateMesh

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 49 · prototype

```
UE_API TSharedRef<IDatasmithMeshElement> FDatasmithSceneFactory::CreateMesh(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279046)

<a id="sym-1279661"></a>

## FDatasmithSceneFactory::CreateMeshActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 51 · prototype

```
UE_API TSharedRef<IDatasmithMeshActorElement> FDatasmithSceneFactory::CreateMeshActor(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279047)

<a id="sym-1279662"></a>

## FDatasmithSceneFactory::CreateCloth

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 55 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API TSharedRef<IDatasmithClothElement> FDatasmithSceneFactory::CreateCloth(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279048)

<a id="sym-1279663"></a>

## FDatasmithSceneFactory::CreateClothActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 58 · prototype

```
UE_API TSharedRef<IDatasmithClothActorElement> FDatasmithSceneFactory::CreateClothActor(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279049)

<a id="sym-1279664"></a>

## FDatasmithSceneFactory::CreateHierarchicalInstanceStaticMeshActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 61 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedRef<IDatasmithHierarchicalInstancedStaticMeshActorElement> FDatasmithSceneFactory::CreateHierarchicalInstanceStaticMeshActor(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279050)

<a id="sym-1279665"></a>

## FDatasmithSceneFactory::CreateMaterial

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 63 · prototype

```
UE_API TSharedRef<IDatasmithMaterialElement> FDatasmithSceneFactory::CreateMaterial(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279051)

<a id="sym-1279666"></a>

## FDatasmithSceneFactory::CreateMasterMaterial

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 67 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedRef<IDatasmithMasterMaterialElement> FDatasmithSceneFactory::CreateMasterMaterial(const TCHAR * InName)
```

Возвращает результат CreateMaterialInstance с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает CreateMaterialInstance(InName)
```

<a id="sym-1279667"></a>

## FDatasmithSceneFactory::CreateMaterialInstance

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 73 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedRef<IDatasmithMaterialInstanceElement> FDatasmithSceneFactory::CreateMaterialInstance(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279052)

<a id="sym-1279668"></a>

## FDatasmithSceneFactory::CreateUEPbrMaterial

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 75 · prototype

```
UE_API TSharedRef<IDatasmithUEPbrMaterialElement> FDatasmithSceneFactory::CreateUEPbrMaterial(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279053)

<a id="sym-1279669"></a>

## FDatasmithSceneFactory::CreateMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 82 · prototype

```
UE_API TSharedPtr<IDatasmithMaterialExpression> FDatasmithSceneFactory::CreateMaterialExpression(EDatasmithMaterialExpressionType MaterialExpression)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279054)

Комментарий исходника

```
Creates a MaterialExpression from the given type.
Warning: This function's main purpose is to allow the creation of serialized material expressions.
         Creating and adding new expressions to a UEPbrMaterial should be done with the IDatasmithUEPbrMaterialElement::AddMaterialExpression() function.
```

<a id="sym-1279670"></a>

## FDatasmithSceneFactory::CreateExpressionInput

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 88 · prototype

```
UE_API TSharedRef<IDatasmithExpressionInput> FDatasmithSceneFactory::CreateExpressionInput(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279055)

Комментарий исходника

```
Creates an ExpressionInput from the given type.
Warning: This function's main purpose is to allow the creation of serialized expression inputs. It should not be used to add inputs to a material expression.
```

<a id="sym-1279671"></a>

## FDatasmithSceneFactory::CreateExpressionOutput

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 94 · prototype

```
UE_API TSharedRef<IDatasmithExpressionOutput> FDatasmithSceneFactory::CreateExpressionOutput(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279056)

Комментарий исходника

```
Creates an ExpressionOutput from the given type.
Warning: This function's main purpose is to allow the creation of serialized expression outputs. It should not be used to add outputs to a material expression.
```

<a id="sym-1279672"></a>

## FDatasmithSceneFactory::CreateMetaData

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 96 · prototype

```
UE_API TSharedRef<IDatasmithMetaDataElement> FDatasmithSceneFactory::CreateMetaData(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279057)

<a id="sym-1279673"></a>

## FDatasmithSceneFactory::CreateMaterialId

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 98 · prototype

```
UE_API TSharedRef<IDatasmithMaterialIDElement> FDatasmithSceneFactory::CreateMaterialId(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279058)

<a id="sym-1279674"></a>

## FDatasmithSceneFactory::CreatePostProcess

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 100 · prototype

```
UE_API TSharedRef<IDatasmithPostProcessElement> FDatasmithSceneFactory::CreatePostProcess()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279059)

<a id="sym-1279675"></a>

## FDatasmithSceneFactory::CreateShader

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 102 · prototype

```
UE_API TSharedRef<IDatasmithShaderElement> FDatasmithSceneFactory::CreateShader(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279060)

<a id="sym-1279676"></a>

## FDatasmithSceneFactory::CreateTexture

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 104 · prototype

```
UE_API TSharedRef<IDatasmithTextureElement> FDatasmithSceneFactory::CreateTexture(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279061)

<a id="sym-1279677"></a>

## FDatasmithSceneFactory::CreateLevelSequence

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 106 · prototype

```
UE_API TSharedRef<IDatasmithLevelSequenceElement> FDatasmithSceneFactory::CreateLevelSequence(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279062)

<a id="sym-1279678"></a>

## FDatasmithSceneFactory::CreateTransformAnimation

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 107 · prototype

```
UE_API TSharedRef<IDatasmithTransformAnimationElement> FDatasmithSceneFactory::CreateTransformAnimation(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279063)

<a id="sym-1279679"></a>

## FDatasmithSceneFactory::CreateVisibilityAnimation

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 108 · prototype

```
UE_API TSharedRef<IDatasmithVisibilityAnimationElement> FDatasmithSceneFactory::CreateVisibilityAnimation(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279064)

<a id="sym-1279680"></a>

## FDatasmithSceneFactory::CreateSubsequenceAnimation

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 109 · prototype

```
UE_API TSharedRef<IDatasmithSubsequenceAnimationElement> FDatasmithSceneFactory::CreateSubsequenceAnimation(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279065)

<a id="sym-1279681"></a>

## FDatasmithSceneFactory::CreateLevelVariantSets

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 111 · prototype

```
UE_API TSharedRef<IDatasmithLevelVariantSetsElement> FDatasmithSceneFactory::CreateLevelVariantSets(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279066)

<a id="sym-1279682"></a>

## FDatasmithSceneFactory::CreateVariantSet

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 112 · prototype

```
UE_API TSharedRef<IDatasmithVariantSetElement> FDatasmithSceneFactory::CreateVariantSet(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279067)

<a id="sym-1279683"></a>

## FDatasmithSceneFactory::CreateVariant

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 113 · prototype

```
UE_API TSharedRef<IDatasmithVariantElement> FDatasmithSceneFactory::CreateVariant(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279068)

<a id="sym-1279684"></a>

## FDatasmithSceneFactory::CreateActorBinding

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 114 · prototype

```
UE_API TSharedRef<IDatasmithActorBindingElement> FDatasmithSceneFactory::CreateActorBinding()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279069)

<a id="sym-1279685"></a>

## FDatasmithSceneFactory::CreatePropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 115 · prototype

```
UE_API TSharedRef<IDatasmithPropertyCaptureElement> FDatasmithSceneFactory::CreatePropertyCapture()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279070)

<a id="sym-1279686"></a>

## FDatasmithSceneFactory::CreateObjectPropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 116 · prototype

```
UE_API TSharedRef<IDatasmithObjectPropertyCaptureElement> FDatasmithSceneFactory::CreateObjectPropertyCapture()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279071)

<a id="sym-1279687"></a>

## FDatasmithSceneFactory::CreateDecalActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 118 · prototype

```
UE_API TSharedRef<IDatasmithDecalActorElement> FDatasmithSceneFactory::CreateDecalActor(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279072)

<a id="sym-1279688"></a>

## FDatasmithSceneFactory::CreateDecalMaterial

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 119 · prototype

```
UE_API TSharedRef<IDatasmithDecalMaterialElement> FDatasmithSceneFactory::CreateDecalMaterial(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279073)

<a id="sym-1279689"></a>

## FDatasmithSceneFactory::CreateScene

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 121 · prototype

```
UE_API TSharedRef<IDatasmithScene> FDatasmithSceneFactory::CreateScene(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279074)

<a id="sym-1279690"></a>

## FDatasmithSceneFactory::DuplicateScene

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneFactory.h, строка 122 · prototype

```
UE_API TSharedRef<IDatasmithScene> FDatasmithSceneFactory::DuplicateScene(const TSharedRef<IDatasmithScene> & InScene)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279075)

<a id="sym-1279691"></a>

## FDatasmithSceneXmlReader::FDatasmithSceneXmlReader

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 28 · prototype

```
UE_API FDatasmithSceneXmlReader::FDatasmithSceneXmlReader()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279098)

Комментарий исходника

```
Force non-inline constructor and destructor to prevent instantiating TUniquePtr< FXmlFile > with an incomplete FXmlFile type (forward declared)
```

<a id="sym-1279692"></a>

## FDatasmithSceneXmlReader::~FDatasmithSceneXmlReader

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 29 · prototype

```
UE_API FDatasmithSceneXmlReader::~FDatasmithSceneXmlReader()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279099)

<a id="sym-1279693"></a>

## FDatasmithSceneXmlReader::ParseFile

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 31 · prototype

```
UE_API bool FDatasmithSceneXmlReader::ParseFile(const FString & InFilename,TSharedRef<IDatasmithScene> & OutScene,bool bInAppend=false)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279141)

<a id="sym-1279694"></a>

## FDatasmithSceneXmlReader::ParseBuffer

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 32 · prototype

```
UE_API bool FDatasmithSceneXmlReader::ParseBuffer(const FString & XmlBuffer,TSharedRef<IDatasmithScene> & OutScene,bool bInAppend=false)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279142)

<a id="sym-1279695"></a>

## FDatasmithSceneXmlReader::ParseXmlFile

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 35 · prototype

```
bool FDatasmithSceneXmlReader::ParseXmlFile(TSharedRef<IDatasmithScene> & OutScene,bool bInAppend=false)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279143)

<a id="sym-1279696"></a>

## FDatasmithSceneXmlReader::PatchUpVersion

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 36 · prototype

```
void FDatasmithSceneXmlReader::PatchUpVersion(TSharedRef<IDatasmithScene> & OutScene) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279107)

<a id="sym-1279697"></a>

## FDatasmithSceneXmlReader::UnsanitizeXMLText

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 38 · prototype

```
FString FDatasmithSceneXmlReader::UnsanitizeXMLText(const FString & InString) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279108)

<a id="sym-1279698"></a>

## FDatasmithSceneXmlReader::ValueFromString

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 40 · prototype

```
T FDatasmithSceneXmlReader::ValueFromString(const FString & InString) const
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1279699"></a>

## FDatasmithSceneXmlReader::VectorFromNode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 41 · prototype

```
FVector FDatasmithSceneXmlReader::VectorFromNode(FXmlNode * InNode,const TCHAR * XName,const TCHAR * YName,const TCHAR * ZName) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279109)

<a id="sym-1279700"></a>

## FDatasmithSceneXmlReader::QuatFromHexString

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 42 · prototype

```
FQuat FDatasmithSceneXmlReader::QuatFromHexString(const FString & HexString) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279110)

<a id="sym-1279701"></a>

## FDatasmithSceneXmlReader::QuatFromNode

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 43 · prototype

```
FQuat FDatasmithSceneXmlReader::QuatFromNode(FXmlNode * InNode) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279111)

<a id="sym-1279702"></a>

## FDatasmithSceneXmlReader::ParseTransform

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 44 · prototype

```
FTransform FDatasmithSceneXmlReader::ParseTransform(FXmlNode * InNode) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279112)

<a id="sym-1279703"></a>

## FDatasmithSceneXmlReader::ParseTransform

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 45 · prototype

```
void FDatasmithSceneXmlReader::ParseTransform(FXmlNode * InNode,TSharedPtr<IDatasmithActorElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279113)

<a id="sym-1279704"></a>

## FDatasmithSceneXmlReader::ParseElement

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 47 · prototype

```
void FDatasmithSceneXmlReader::ParseElement(FXmlNode * InNode,TSharedRef<IDatasmithElement> OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279114)

<a id="sym-1279705"></a>

## FDatasmithSceneXmlReader::ParseLevelSequence

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 48 · prototype

```
void FDatasmithSceneXmlReader::ParseLevelSequence(FXmlNode * InNode,const TSharedRef<IDatasmithLevelSequenceElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279115)

<a id="sym-1279706"></a>

## FDatasmithSceneXmlReader::ParseLevelVariantSets

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 49 · prototype

```
void FDatasmithSceneXmlReader::ParseLevelVariantSets(FXmlNode * InNode,const TSharedRef<IDatasmithLevelVariantSetsElement> & OutElement,const TMap<FString,TSharedPtr<IDatasmithActorElement>> & Actors,const TMap<FString,TSharedPtr<IDatasmithElement>> & Objects) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279116)

<a id="sym-1279707"></a>

## FDatasmithSceneXmlReader::ParseVariantSet

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 50 · prototype

```
void FDatasmithSceneXmlReader::ParseVariantSet(FXmlNode * InNode,const TSharedRef<IDatasmithVariantSetElement> & OutElement,const TMap<FString,TSharedPtr<IDatasmithActorElement>> & Actors,const TMap<FString,TSharedPtr<IDatasmithElement>> & Objects) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279117)

<a id="sym-1279708"></a>

## FDatasmithSceneXmlReader::ParseVariant

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 51 · prototype

```
void FDatasmithSceneXmlReader::ParseVariant(FXmlNode * InNode,const TSharedRef<IDatasmithVariantElement> & OutElement,const TMap<FString,TSharedPtr<IDatasmithActorElement>> & Actors,const TMap<FString,TSharedPtr<IDatasmithElement>> & Objects) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279118)

<a id="sym-1279709"></a>

## FDatasmithSceneXmlReader::ParseActorBinding

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 52 · prototype

```
void FDatasmithSceneXmlReader::ParseActorBinding(FXmlNode * InNode,const TSharedRef<IDatasmithActorBindingElement> & OutElement,const TMap<FString,TSharedPtr<IDatasmithElement>> & Objects) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279119)

<a id="sym-1279710"></a>

## FDatasmithSceneXmlReader::ParsePropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 53 · prototype

```
void FDatasmithSceneXmlReader::ParsePropertyCapture(FXmlNode * InNode,const TSharedRef<IDatasmithPropertyCaptureElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279120)

<a id="sym-1279711"></a>

## FDatasmithSceneXmlReader::ParseObjectPropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 54 · prototype

```
void FDatasmithSceneXmlReader::ParseObjectPropertyCapture(FXmlNode * InNode,const TSharedRef<IDatasmithObjectPropertyCaptureElement> & OutElement,const TMap<FString,TSharedPtr<IDatasmithElement>> & Objects) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279121)

<a id="sym-1279712"></a>

## FDatasmithSceneXmlReader::ParseMesh

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 55 · prototype

```
void FDatasmithSceneXmlReader::ParseMesh(FXmlNode * InNode,TSharedPtr<IDatasmithMeshElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279122)

<a id="sym-1279713"></a>

## FDatasmithSceneXmlReader::ParseCloth

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 58 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlReader::ParseCloth(FXmlNode * InNode,TSharedPtr<IDatasmithClothElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279123)

<a id="sym-1279714"></a>

## FDatasmithSceneXmlReader::ParseTextureElement

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 60 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlReader::ParseTextureElement(FXmlNode * InNode,TSharedPtr<IDatasmithTextureElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279124)

<a id="sym-1279715"></a>

## FDatasmithSceneXmlReader::ParseTexture

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 61 · prototype

```
void FDatasmithSceneXmlReader::ParseTexture(FXmlNode * InNode,FString & OutTextureFilename,FDatasmithTextureSampler & OutTextureUV) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279125)

<a id="sym-1279716"></a>

## FDatasmithSceneXmlReader::ParseActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 62 · prototype

```
void FDatasmithSceneXmlReader::ParseActor(FXmlNode * InNode,TSharedPtr<IDatasmithActorElement> & InOutElement,TSharedRef<IDatasmithScene> Scene,TMap<FString,TSharedPtr<IDatasmithActorElement>> & Actors) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279130)

<a id="sym-1279717"></a>

## FDatasmithSceneXmlReader::ParseMeshActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 63 · prototype

```
void FDatasmithSceneXmlReader::ParseMeshActor(FXmlNode * InNode,TSharedPtr<IDatasmithMeshActorElement> & OutElement,TSharedRef<IDatasmithScene> Scene) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279132)

<a id="sym-1279718"></a>

## FDatasmithSceneXmlReader::ParseClothActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 66 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlReader::ParseClothActor(FXmlNode * InNode,TSharedPtr<IDatasmithClothActorElement> & OutElement,TSharedRef<IDatasmithScene> Scene) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279133)

<a id="sym-1279719"></a>

## FDatasmithSceneXmlReader::ParseHierarchicalInstancedStaticMeshActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 68 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDatasmithSceneXmlReader::ParseHierarchicalInstancedStaticMeshActor(FXmlNode * InNode,TSharedPtr<IDatasmithHierarchicalInstancedStaticMeshActorElement> & OutElement,TSharedRef<IDatasmithScene> Scene) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279134)

<a id="sym-1279720"></a>

## FDatasmithSceneXmlReader::ParseLight

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 69 · prototype

```
void FDatasmithSceneXmlReader::ParseLight(FXmlNode * InNode,TSharedPtr<IDatasmithLightActorElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279135)

<a id="sym-1279721"></a>

## FDatasmithSceneXmlReader::ParseCamera

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 70 · prototype

```
void FDatasmithSceneXmlReader::ParseCamera(FXmlNode * InNode,TSharedPtr<IDatasmithCameraActorElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279138)

<a id="sym-1279722"></a>

## FDatasmithSceneXmlReader::ParsePostProcess

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 71 · prototype

```
void FDatasmithSceneXmlReader::ParsePostProcess(FXmlNode * InNode,const TSharedPtr<IDatasmithPostProcessElement> & Element) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279126)

<a id="sym-1279723"></a>

## FDatasmithSceneXmlReader::ParsePostProcessVolume

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 72 · prototype

```
void FDatasmithSceneXmlReader::ParsePostProcessVolume(FXmlNode * InNode,const TSharedRef<IDatasmithPostProcessVolumeElement> & Element) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279127)

<a id="sym-1279724"></a>

## FDatasmithSceneXmlReader::ParseColor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 73 · prototype

```
void FDatasmithSceneXmlReader::ParseColor(FXmlNode * InNode,FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279128)

<a id="sym-1279725"></a>

## FDatasmithSceneXmlReader::ParseComp

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 74 · prototype

```
void FDatasmithSceneXmlReader::ParseComp(FXmlNode * InNode,TSharedPtr<IDatasmithCompositeTexture> & OutCompTexture,bool bInIsNormal=false) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279129)

<a id="sym-1279726"></a>

## FDatasmithSceneXmlReader::ParseMaterial

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 75 · prototype

```
void FDatasmithSceneXmlReader::ParseMaterial(FXmlNode * InNode,TSharedPtr<IDatasmithMaterialElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279144)

<a id="sym-1279727"></a>

## FDatasmithSceneXmlReader::ParseMaterialInstance

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 76 · prototype

```
void FDatasmithSceneXmlReader::ParseMaterialInstance(FXmlNode * InNode,TSharedPtr<IDatasmithMaterialInstanceElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279145)

<a id="sym-1279728"></a>

## FDatasmithSceneXmlReader::ParseDecalMaterial

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 77 · prototype

```
void FDatasmithSceneXmlReader::ParseDecalMaterial(FXmlNode * InNode,TSharedPtr<IDatasmithDecalMaterialElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279146)

<a id="sym-1279729"></a>

## FDatasmithSceneXmlReader::ParseUEPbrMaterial

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 78 · prototype

```
void FDatasmithSceneXmlReader::ParseUEPbrMaterial(FXmlNode * InNode,TSharedPtr<IDatasmithUEPbrMaterialElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279148)

<a id="sym-1279730"></a>

## FDatasmithSceneXmlReader::ParseCustomActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 79 · prototype

```
void FDatasmithSceneXmlReader::ParseCustomActor(FXmlNode * InNode,TSharedPtr<IDatasmithCustomActorElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279154)

<a id="sym-1279731"></a>

## FDatasmithSceneXmlReader::ParseMetaData

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 80 · prototype

```
void FDatasmithSceneXmlReader::ParseMetaData(FXmlNode * InNode,TSharedPtr<IDatasmithMetaDataElement> & OutElement,const TSharedRef<IDatasmithScene> & InScene,TMap<FString,TSharedPtr<IDatasmithActorElement>> & Actors) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279156)

<a id="sym-1279732"></a>

## FDatasmithSceneXmlReader::ParseLandscape

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 81 · prototype

```
void FDatasmithSceneXmlReader::ParseLandscape(FXmlNode * InNode,TSharedRef<IDatasmithLandscapeElement> & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279157)

<a id="sym-1279733"></a>

## FDatasmithSceneXmlReader::ParseKeyValueProperties

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 84 · prototype

```
void FDatasmithSceneXmlReader::ParseKeyValueProperties(const FXmlNode * InNode,ElementType & OutElement) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279158)

<a id="sym-1279734"></a>

## FDatasmithSceneXmlReader::LoadFromFile

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 86 · prototype

```
bool FDatasmithSceneXmlReader::LoadFromFile(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279139)

<a id="sym-1279735"></a>

## FDatasmithSceneXmlReader::LoadFromBuffer

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 87 · prototype

```
bool FDatasmithSceneXmlReader::LoadFromBuffer(const FString & XmlBuffer)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279140)

<a id="sym-1279736"></a>

## FDatasmithSceneXmlReader::ParseExpressionInput

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlReader.h, строка 90 · prototype

```
void FDatasmithSceneXmlReader::ParseExpressionInput(const FXmlNode * InNode,TSharedPtr<IDatasmithUEPbrMaterialElement> & OutElement,ExpressionInputType & ExpressionInput) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279147)

<a id="sym-1279737"></a>

## FDatasmithSceneXmlWriter::Serialize

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithSceneXmlWriter.h, строка 15 · prototype

```
UE_API void FDatasmithSceneXmlWriter::Serialize(TSharedRef<IDatasmithScene> DatasmithScene,FArchive & Archive)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279288)

<a id="sym-1279738"></a>

## FDatasmithTextureSampler::FDatasmithTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithTypes.h, строка 22 · function

```
FDatasmithTextureSampler::FDatasmithTextureSampler()
```

AST · строки 22–36

```
24 Записывает в CoordinateIndex значение 0
25 Записывает в ScaleX значение 1.0f
26 Записывает в ScaleY значение 1.0f
27 Записывает в OffsetX значение 0.0f
28 Записывает в OffsetY значение 0.0f
29 Записывает в Rotation значение 0.0f
30 Записывает в bInvert значение false
31 Записывает в Multiplier значение 1.0f
32 Записывает в OutputChannel значение 0
33 Записывает в bCroppedTexture значение false
34 Записывает в MirrorX значение 0
35 Записывает в MirrorY значение 0
```

<a id="sym-1279739"></a>

## FDatasmithTextureSampler::FDatasmithTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithTypes.h, строка 38 · function

```
FDatasmithTextureSampler::FDatasmithTextureSampler(int InCoordinateIndex,float InSx,float InSy,float InOx,float InOy,float InRotation,float InMultiplier,bool bInInvert,int InOutputChannel,bool InCroppedTexture,int InMirrorX,int InMirrorY)
```

AST · строки 38–52

```
40 Записывает в CoordinateIndex значение InCoordinateIndex
41 Записывает в ScaleX значение InSx
42 Записывает в ScaleY значение InSy
43 Записывает в OffsetX значение InOx
44 Записывает в OffsetY значение InOy
45 Записывает в Rotation значение InRotation
46 Записывает в Multiplier значение InMultiplier
47 Записывает в bInvert значение bInInvert
48 Записывает в OutputChannel значение InOutputChannel
49 Записывает в bCroppedTexture значение InCroppedTexture
50 Записывает в MirrorX значение InMirrorX
51 Записывает в MirrorY значение InMirrorY
```

<a id="sym-1279740"></a>

## FDatasmithTransformFrameInfo::FDatasmithTransformFrameInfo

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithTypes.h, строка 95 · function

```
FDatasmithTransformFrameInfo::FDatasmithTransformFrameInfo(int32 InFrameNumber,const FVector & InVec)
```

AST · строки 95–100

```
96 Инициализирует — : FrameNumber(InFrameNumber) , X(InVec.X) , Y(InVec.Y) , Z(InVec.Z)
100 Пустое тело функции.
```

<a id="sym-1279741"></a>

## FDatasmithTransformFrameInfo::FDatasmithTransformFrameInfo

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithTypes.h, строка 102 · function

```
FDatasmithTransformFrameInfo::FDatasmithTransformFrameInfo(int32 InFrameNumber,const FQuat & InQuat)
```

AST · строки 102–109

```
103 Инициализирует — : FrameNumber(InFrameNumber)
105 Объявляет — const FVector EulerAngles = InQuat.Euler();
106 Записывает в X значение EulerAngles.X
107 Записывает в Y значение EulerAngles.Y
108 Записывает в Z значение EulerAngles.Z
```

<a id="sym-1279742"></a>

## FDatasmithTransformFrameInfo::FDatasmithTransformFrameInfo

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithTypes.h, строка 111 · function

```
FDatasmithTransformFrameInfo::FDatasmithTransformFrameInfo(int32 InFrameNumber,double InX,double InY,double InZ)
```

AST · строки 111–116

```
112 Инициализирует — : FrameNumber(InFrameNumber) , X(InX) , Y(InY) , Z(InZ)
116 Пустое тело функции.
```

<a id="sym-1279743"></a>

## FDatasmithTransformFrameInfo::operator ==

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithTypes.h, строка 118 · prototype

```
UE_API bool FDatasmithTransformFrameInfo::operator ==(const FDatasmithTransformFrameInfo & Other) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279291)

<a id="sym-1279744"></a>

## FDatasmithTransformFrameInfo::IsValid

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithTypes.h, строка 119 · prototype

```
UE_API bool FDatasmithTransformFrameInfo::IsValid() const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279290)

<a id="sym-1279745"></a>

## FDatasmithVisibilityFrameInfo::FDatasmithVisibilityFrameInfo

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithTypes.h, строка 137 · function

```
FDatasmithVisibilityFrameInfo::FDatasmithVisibilityFrameInfo(int32 InFrameNumber,bool bInVisible)
```

AST · строки 137–140

```
138 Инициализирует — : FrameNumber(InFrameNumber) , bVisible(bInVisible)
140 Пустое тело функции.
```

<a id="sym-1279746"></a>

## FDatasmithVisibilityFrameInfo::operator ==

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithTypes.h, строка 142 · prototype

```
UE_API bool FDatasmithVisibilityFrameInfo::operator ==(const FDatasmithVisibilityFrameInfo & Other) const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279294)

<a id="sym-1279747"></a>

## FDatasmithVisibilityFrameInfo::IsValid

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithTypes.h, строка 143 · prototype

```
UE_API bool FDatasmithVisibilityFrameInfo::IsValid() const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279293)

<a id="sym-1279748"></a>

## FDatasmithUtils::SanitizeNameInplace

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 32 · prototype

```
UE_API void FDatasmithUtils::SanitizeNameInplace(FString & InString)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279296)

<a id="sym-1279749"></a>

## FDatasmithUtils::SanitizeName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 33 · prototype

```
UE_API FString FDatasmithUtils::SanitizeName(FString InString)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279298)

<a id="sym-1279750"></a>

## FDatasmithUtils::SanitizeObjectName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 34 · prototype

```
UE_API FString FDatasmithUtils::SanitizeObjectName(FString InString)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279299)

<a id="sym-1279751"></a>

## FDatasmithUtils::SanitizeFileName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 35 · prototype

```
UE_API FString FDatasmithUtils::SanitizeFileName(FString InString)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279300)

<a id="sym-1279752"></a>

## FDatasmithUtils::SanitizeStringInplace

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 38 · prototype

```
UE_API void FDatasmithUtils::SanitizeStringInplace(FString & InString)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279297)

Комментарий исходника

```
Remove all non-printable characters from the string
```

<a id="sym-1279753"></a>

## FDatasmithUtils::GetEnterpriseVersionAsInt

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 40 · prototype

```
UE_API int32 FDatasmithUtils::GetEnterpriseVersionAsInt()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279302)

<a id="sym-1279754"></a>

## FDatasmithUtils::GetEnterpriseVersionAsString

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 41 · prototype

```
UE_API FString FDatasmithUtils::GetEnterpriseVersionAsString(bool bWithChangelist=false)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279303)

<a id="sym-1279755"></a>

## FDatasmithUtils::GetDatasmithFormatVersionAsFloat

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 44 · prototype

```
UE_API float FDatasmithUtils::GetDatasmithFormatVersionAsFloat()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279304)

Комментарий исходника

```
Returns the Datasmith data format version
```

<a id="sym-1279756"></a>

## FDatasmithUtils::GetDatasmithFormatVersionAsInt

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 45 · prototype

```
UE_API int32 FDatasmithUtils::GetDatasmithFormatVersionAsInt()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279305)

<a id="sym-1279757"></a>

## FDatasmithUtils::GetDatasmithFormatVersionAsString

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 46 · prototype

```
UE_API FString FDatasmithUtils::GetDatasmithFormatVersionAsString()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279306)

<a id="sym-1279758"></a>

## FDatasmithUtils::GetFileExtension

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 49 · prototype

```
UE_API const TCHAR * FDatasmithUtils::GetFileExtension()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279307)

Комментарий исходника

```
Returns the file extension without the dot, of the DatasmithScene. Currently udatasmith
```

<a id="sym-1279759"></a>

## FDatasmithUtils::GetCleanFilenameAndExtension

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 60 · prototype

```
UE_API void FDatasmithUtils::GetCleanFilenameAndExtension(const FString & InFilePath,FString & OutFilename,FString & OutExtension)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279301)

Комментарий исходника

```
Gets the file name and its extension.
In case of extension like asm.1, the return name is the part before the full extension (asm.1)
The right part of extension must to be a numeric value

@param	InFilePath the path of the file
@param	OutFilename the filename (without extension), minus any path information.
@param	OutExtension the extension
```

<a id="sym-1279760"></a>

## FDatasmithUtils::GetLongAppName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 63 · prototype

```
UE_API const TCHAR * FDatasmithUtils::GetLongAppName()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279308)

Комментарий исходника

```
Returns the long name of Datasmith
```

<a id="sym-1279761"></a>

## FDatasmithUtils::GetShortAppName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 65 · prototype

```
UE_API const TCHAR * FDatasmithUtils::GetShortAppName()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279309)

Комментарий исходника

```
Returns the abbreviated name of Datasmith
```

<a id="sym-1279762"></a>

## FDatasmithUtils::AreaTriangle3D

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 68 · prototype

```
UE_API float FDatasmithUtils::AreaTriangle3D(const FVector3f & v0,const FVector3f & v1,const FVector3f & v2)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279310)

Комментарий исходника

```
Computes the area of a triangle
```

<a id="sym-1279763"></a>

## FDatasmithUtils::ConvertVectorArray

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 80 · function

```
void FDatasmithUtils::ConvertVectorArray(EModelCoordSystem ModelCoordSys,TArray<VecType> & Array)
```

AST · строки 80–116

```
82 Выбор ветви — switch (ModelCoordSys)
84   Ветка EModelCoordSystem::YUp_LeftHanded
85     Перебор — for (VecType& Vector : Array)
87       Вызывает Vector.Set(Vector[2], Vector[0], Vector[1])
89     Выходит из ближайшего цикла или switch — break;
91   Ветка EModelCoordSystem::YUp_RightHanded
92     Перебор — for (VecType& Vector : Array)
94       Вызывает Vector.Set(-Vector[2], Vector[0], Vector[1])
96     Выходит из ближайшего цикла или switch — break;
98   Ветка EModelCoordSystem::ZUp_RightHanded
99     Перебор — for (VecType& Vector : Array)
101       Вызывает Vector.Set(-Vector[0], Vector[1], Vector[2])
103     Выходит из ближайшего цикла или switch — break;
105   Ветка EModelCoordSystem::ZUp_RightHanded_FBXLegacy
106     Перебор — for (VecType& Vector : Array)
108       Вызывает Vector.Set(Vector[0], -Vector[1], Vector[2])
110     Выходит из ближайшего цикла или switch — break;
112   Ветка EModelCoordSystem::ZUp_LeftHanded
113   Ветка default
114     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1279764"></a>

## FDatasmithUtils::ConvertVector

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 119 · function

```
VecType FDatasmithUtils::ConvertVector(EModelCoordSystem ModelCoordSys,const VecType & V)
```

AST · строки 119–139

```
121 Выбор ветви — switch (ModelCoordSys)
123   Ветка EModelCoordSystem::YUp_LeftHanded
124     Возвращает VecType(V[2], V[0], V[1])
126   Ветка EModelCoordSystem::YUp_RightHanded
127     Возвращает VecType(-V[2], V[0], V[1])
129   Ветка EModelCoordSystem::ZUp_RightHanded
130     Возвращает VecType(-V[0], V[1], V[2])
132   Ветка EModelCoordSystem::ZUp_RightHanded_FBXLegacy
133     Возвращает VecType(V[0], -V[1], V[2])
135   Ветка EModelCoordSystem::ZUp_LeftHanded
136   Ветка default
137     Возвращает VecType(V[0], V[1], V[2])
```

<a id="sym-1279765"></a>

## FDatasmithUtils::ConvertTransform

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 141 · prototype

```
UE_API FTransform FDatasmithUtils::ConvertTransform(EModelCoordSystem SourceCoordSystem,const FTransform & LocalTransform)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279362)

<a id="sym-1279766"></a>

## FDatasmithUtils::GetSymmetricMatrix

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 144 · function

```
UE::Math::TMatrix<Type> FDatasmithUtils::GetSymmetricMatrix(const UE::Math::TVector<Type> & Origin,const UE::Math::TVector<Type> & Normal)
```

AST · строки 144–184

```
146 Объявляет — using namespace UE::Math;
153 Объявляет — TVector<Type> LocOrigin = Origin;
155 Объявляет — Type NormalXSqr = Normal.X * Normal.X;
156 Объявляет — Type NormalYSqr = Normal.Y * Normal.Y;
157 Объявляет — Type NormalZSqr = Normal.Z * Normal.Z;
159 Объявляет — TMatrix<Type> OSymmetricMatrix;
160 Вызывает OSymmetricMatrix.SetIdentity()
161 Объявляет — TVector<Type> Axis0(-NormalXSqr + NormalZSqr + NormalYSqr, -2 * Normal.X * Normal.Y, -2 * Normal.X * Normal.Z);
162 Объявляет — TVector<Type> Axis1(-2 * Normal.Y * Normal.X, -NormalYSqr + NormalXSqr + NormalZSqr, -2 * Normal.Y * Normal.Z);
163 Объявляет — TVector<Type> Axis2(-2 * Normal.Z * Normal.X, -2 * Normal.Z * Normal.Y, -NormalZSqr + NormalYSqr + NormalXSqr);
164 Вызывает OSymmetricMatrix.SetAxes(&Axis0, &Axis1, &Axis2)
166 Объявляет — TMatrix<Type> SymmetricMatrix;
167 Вызывает SymmetricMatrix.SetIdentity()
170 Обновляет LocOrigin операцией *= с -1.
171 Вызывает SymmetricMatrix.SetOrigin(LocOrigin)
174 Обновляет SymmetricMatrix операцией *= с OSymmetricMatrix
177 Обновляет LocOrigin операцией *= с -1.
178 Объявляет — TMatrix<Type> OrigTranslation;
179 Вызывает OrigTranslation.SetIdentity()
180 Вызывает OrigTranslation.SetOrigin(LocOrigin)
181 Обновляет SymmetricMatrix операцией *= с OrigTranslation
183 Возвращает SymmetricMatrix
```

<a id="sym-1279767"></a>

## FDatasmithMeshUtils::ToRawMesh

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 193 · prototype

```
bool FDatasmithMeshUtils::ToRawMesh(const FDatasmithMesh & Mesh,FRawMesh & RawMesh,bool bValidateRawMesh=true)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279311)

Комментарий исходника

```
@param bValidateRawMesh this boolean indicate if the raw must be valid.
For example a collision mesh don't need to have a valid raw mesh
```

<a id="sym-1279768"></a>

## FDatasmithMeshUtils::ToMeshDescription

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 201 · prototype

```
UE_API bool FDatasmithMeshUtils::ToMeshDescription(FDatasmithMesh & DsMesh,FMeshDescription & MeshDescription,EUvGenerationPolicy UvGen=EUvGenerationPolicy::Ignore)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279312)

<a id="sym-1279769"></a>

## FDatasmithMeshUtils::IsUVChannelValid

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 209 · prototype

```
UE_API bool FDatasmithMeshUtils::IsUVChannelValid(const FDatasmithMesh & DsMesh,const int32 Channel)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279313)

Комментарий исходника

```
Validates that the given UV Channel does not contain a degenerated triangle.

@param DsMesh	The DatasmithMesh to validate.
@param Channel	The UV channel to validate, starting at 0
```

<a id="sym-1279770"></a>

## FDatasmithMeshUtils::CreateDefaultUVsWithLOD

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 216 · prototype

```
UE_API void FDatasmithMeshUtils::CreateDefaultUVsWithLOD(FDatasmithMesh & Mesh)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279315)

Комментарий исходника

```
Generate simple UV data at channel 0 for the base mesh and it's various LOD variants.

@param Mesh    The DatasmithMesh in which the UV data will be created.
```

<a id="sym-1279771"></a>

## FDatasmithMeshUtils::ExtractVertexPositions

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 221 · prototype

```
UE_API void FDatasmithMeshUtils::ExtractVertexPositions(const FMeshDescription & Mesh,TArray<FVector3f> & OutPositions)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279316)

Комментарий исходника

```
Build an array of point from a MeshDescription
```

<a id="sym-1279772"></a>

## FDatasmithTextureUtils::CalculateTextureHash

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 253 · prototype

```
UE_API bool FDatasmithTextureUtils::CalculateTextureHash(const TSharedPtr<class IDatasmithTextureElement> & TextureElement)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279317)

<a id="sym-1279773"></a>

## FDatasmithTextureUtils::CalculateTextureHashes

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 254 · prototype

```
UE_API void FDatasmithTextureUtils::CalculateTextureHashes(const TSharedPtr<class IDatasmithScene> & Scene)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279318)

<a id="sym-1279774"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 269 · prototype

```
ENUM_CLASS_FLAGS(ETransformChannelComponents)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1279775"></a>

## FDatasmithAnimationUtils::GetChannelTypeComponents

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 275 · prototype

```
UE_API ETransformChannelComponents FDatasmithAnimationUtils::GetChannelTypeComponents(EDatasmithTransformChannels Channels,EDatasmithTransformType TransformType)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279319)

Комментарий исходника

```
Utility to help handling the components of a channel independently of the transform type *
```

<a id="sym-1279776"></a>

## FDatasmithAnimationUtils::SetChannelTypeComponents

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 278 · prototype

```
UE_API EDatasmithTransformChannels FDatasmithAnimationUtils::SetChannelTypeComponents(ETransformChannelComponents Components,EDatasmithTransformType TransformType)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279320)

Комментарий исходника

```
Utility to help assembling a transform type's components into a EDatasmithTransformChannels enum *
```

<a id="sym-1279777"></a>

## FDatasmithSceneUtils::GetAllCameraActorsFromScene

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 284 · prototype

```
UE_API TArray<TSharedPtr<class IDatasmithCameraActorElement>> FDatasmithSceneUtils::GetAllCameraActorsFromScene(const TSharedPtr<class IDatasmithScene> & Scene)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279323)

<a id="sym-1279778"></a>

## FDatasmithSceneUtils::GetAllLightActorsFromScene

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 285 · prototype

```
UE_API TArray<TSharedPtr<class IDatasmithLightActorElement>> FDatasmithSceneUtils::GetAllLightActorsFromScene(const TSharedPtr<class IDatasmithScene> & Scene)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279324)

<a id="sym-1279779"></a>

## FDatasmithSceneUtils::GetAllMeshActorsFromScene

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 286 · prototype

```
UE_API TArray<TSharedPtr<class IDatasmithMeshActorElement>> FDatasmithSceneUtils::GetAllMeshActorsFromScene(const TSharedPtr<class IDatasmithScene> & Scene)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279325)

<a id="sym-1279780"></a>

## FDatasmithSceneUtils::GetAllCustomActorsFromScene

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 287 · prototype

```
UE_API TArray<TSharedPtr<class IDatasmithCustomActorElement>> FDatasmithSceneUtils::GetAllCustomActorsFromScene(const TSharedPtr<class IDatasmithScene> & Scene)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279326)

<a id="sym-1279781"></a>

## FDatasmithSceneUtils::FindActorHierarchy

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 290 · prototype

```
UE_API bool FDatasmithSceneUtils::FindActorHierarchy(const IDatasmithScene * Scene,const TSharedPtr<IDatasmithActorElement> & ToFind,TActorHierarchy & OutHierarchy)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279328)

<a id="sym-1279782"></a>

## FDatasmithSceneUtils::IsMaterialIDUsedInScene

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 292 · prototype

```
UE_API bool FDatasmithSceneUtils::IsMaterialIDUsedInScene(const TSharedPtr<class IDatasmithScene> & Scene,const TSharedPtr<class IDatasmithMaterialIDElement> & MaterialElement)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279329)

<a id="sym-1279783"></a>

## FDatasmithSceneUtils::IsPostProcessUsedInScene

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 293 · prototype

```
UE_API bool FDatasmithSceneUtils::IsPostProcessUsedInScene(const TSharedPtr<class IDatasmithScene> & Scene,const TSharedPtr<class IDatasmithPostProcessElement> & PostProcessElement)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279330)

<a id="sym-1279784"></a>

## FDatasmithSceneUtils::CleanUpScene

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 300 · prototype

```
UE_API void FDatasmithSceneUtils::CleanUpScene(TSharedRef<class IDatasmithScene> Scene,bool bRemoveUnused=false)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279355)

Комментарий исходника

```
Fixes all missing references, remove all unused meshes, materials, textures, etc
@param Scene Scene to perform the cleanup on
@param bRemoveUnused Indicates if the cleanup includes the removal of unused assets
```

<a id="sym-1279785"></a>

## FDatasmithUniqueNameProviderBase::FDatasmithUniqueNameProviderBase

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 312 · prototype

```
FDatasmithUniqueNameProviderBase::FDatasmithUniqueNameProviderBase()
```

Явное объявление · строки 312–312

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279786"></a>

## FDatasmithUniqueNameProviderBase::FDatasmithUniqueNameProviderBase

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 313 · prototype

```
UE_API FDatasmithUniqueNameProviderBase::FDatasmithUniqueNameProviderBase(const FDatasmithUniqueNameProviderBase & Other)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279356)

<a id="sym-1279787"></a>

## FDatasmithUniqueNameProviderBase::FDatasmithUniqueNameProviderBase

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 314 · prototype

```
UE_API FDatasmithUniqueNameProviderBase::FDatasmithUniqueNameProviderBase(FDatasmithUniqueNameProviderBase && Other)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279357)

<a id="sym-1279788"></a>

## FDatasmithUniqueNameProviderBase::~FDatasmithUniqueNameProviderBase

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 316 · prototype

```
FDatasmithUniqueNameProviderBase::~FDatasmithUniqueNameProviderBase()
```

Явное объявление · строки 316–316

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279789"></a>

## FDatasmithUniqueNameProviderBase::operator =

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 318 · prototype

```
UE_API FDatasmithUniqueNameProviderBase * FDatasmithUniqueNameProviderBase::operator =(const FDatasmithUniqueNameProviderBase & Other)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279358)

<a id="sym-1279790"></a>

## FDatasmithUniqueNameProviderBase::operator =

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 319 · prototype

```
UE_API FDatasmithUniqueNameProviderBase * FDatasmithUniqueNameProviderBase::operator =(FDatasmithUniqueNameProviderBase && Other)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279359)

<a id="sym-1279791"></a>

## FDatasmithUniqueNameProviderBase::GenerateUniqueName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 327 · prototype

```
UE_API FString FDatasmithUniqueNameProviderBase::GenerateUniqueName(const FString & BaseName,int32 CharBudget=INT32_MAX)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279360)

Комментарий исходника

```
Generates a unique name
@param BaseName Name that will be suffixed with an index to be unique
@param CharBudget Max character allowed in the name.
@return FString unique name. Calling "Contains()" with this name will be false
```

<a id="sym-1279792"></a>

## FDatasmithUniqueNameProviderBase::AddExistingName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 333 · prototype

```
void FDatasmithUniqueNameProviderBase::AddExistingName(const FString & Name)
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279793"></a>

## FDatasmithUniqueNameProviderBase::RemoveExistingName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 339 · prototype

```
void FDatasmithUniqueNameProviderBase::RemoveExistingName(const FString & Name)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279794"></a>

## FDatasmithUniqueNameProviderBase::Clear

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 344 · prototype

```
UE_API void FDatasmithUniqueNameProviderBase::Clear()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279361)

Комментарий исходника

```
Flushes all known names
```

<a id="sym-1279795"></a>

## FDatasmithUniqueNameProviderBase::Contains

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 354 · prototype

```
bool FDatasmithUniqueNameProviderBase::Contains(const FString & Name)
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279796"></a>

## FDatasmithUniqueNameProvider::Reserve

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 369 · function

```
void FDatasmithUniqueNameProvider::Reserve(int32 NumberOfName)
```

Передаёт управление KnownNames.Reserve с аргументами NumberOfName. Сам вызов записан как отдельная инструкция.

AST · строки 369–369

```
369 Вызывает KnownNames.Reserve(NumberOfName)
```

<a id="sym-1279797"></a>

## FDatasmithUniqueNameProvider::AddExistingName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 371 · function

```
void FDatasmithUniqueNameProvider::AddExistingName(const FString & Name)
```

Передаёт управление KnownNames.Add с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 371–371

```
371 Вызывает KnownNames.Add(Name)
```

<a id="sym-1279798"></a>

## FDatasmithUniqueNameProvider::RemoveExistingName

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 372 · function

```
void FDatasmithUniqueNameProvider::RemoveExistingName(const FString & Name)
```

Передаёт управление KnownNames.Remove с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 372–372

```
372 Вызывает KnownNames.Remove(Name)
```

<a id="sym-1279799"></a>

## FDatasmithUniqueNameProvider::Clear

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 374 · function

```
void FDatasmithUniqueNameProvider::Clear()
```

AST · строки 374–374

```
374 Вызывает Super::Clear()
374 Вызывает KnownNames.Empty()
```

<a id="sym-1279800"></a>

## FDatasmithUniqueNameProvider::Contains

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithUtils.h, строка 377 · function

```
bool FDatasmithUniqueNameProvider::Contains(const FString & Name)
```

Возвращает результат KnownNames.Contains с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–377

```
377 Возвращает KnownNames.Contains(Name)
```

<a id="sym-1279801"></a>

## IDatasmithBaseVariantElement::IsSubType

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 13 · prototype

```
bool IDatasmithBaseVariantElement::IsSubType(const EDatasmithElementVariantSubType VariantSubType) const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279802"></a>

## IDatasmithBasePropertyCaptureElement::SetPropertyPath

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 19 · prototype

```
void IDatasmithBasePropertyCaptureElement::SetPropertyPath(const FString & Path)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279803"></a>

## IDatasmithBasePropertyCaptureElement::GetPropertyPath

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 20 · prototype

```
const FString & IDatasmithBasePropertyCaptureElement::GetPropertyPath() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279804"></a>

## IDatasmithBasePropertyCaptureElement::SetCategory

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 22 · prototype

```
void IDatasmithBasePropertyCaptureElement::SetCategory(EDatasmithPropertyCategory Category)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279805"></a>

## IDatasmithBasePropertyCaptureElement::GetCategory

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 23 · prototype

```
EDatasmithPropertyCategory IDatasmithBasePropertyCaptureElement::GetCategory() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279806"></a>

## IDatasmithPropertyCaptureElement::SetRecordedData

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 29 · prototype

```
void IDatasmithPropertyCaptureElement::SetRecordedData(const uint8 * Data,int32 NumBytes)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279807"></a>

## IDatasmithPropertyCaptureElement::GetRecordedData

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 30 · prototype

```
const TArray<uint8> & IDatasmithPropertyCaptureElement::GetRecordedData() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279808"></a>

## IDatasmithObjectPropertyCaptureElement::SetRecordedObject

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 36 · prototype

```
void IDatasmithObjectPropertyCaptureElement::SetRecordedObject(TWeakPtr<IDatasmithElement> Object)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279809"></a>

## IDatasmithObjectPropertyCaptureElement::GetRecordedObject

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 37 · prototype

```
TWeakPtr<IDatasmithElement> IDatasmithObjectPropertyCaptureElement::GetRecordedObject() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279810"></a>

## IDatasmithActorBindingElement::SetActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 43 · prototype

```
void IDatasmithActorBindingElement::SetActor(TSharedPtr<IDatasmithActorElement> Actor)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279811"></a>

## IDatasmithActorBindingElement::GetActor

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 44 · prototype

```
TSharedPtr<IDatasmithActorElement> IDatasmithActorBindingElement::GetActor() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279812"></a>

## IDatasmithActorBindingElement::AddPropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 46 · prototype

```
void IDatasmithActorBindingElement::AddPropertyCapture(const TSharedRef<IDatasmithBasePropertyCaptureElement> & Prop)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279813"></a>

## IDatasmithActorBindingElement::GetPropertyCapturesCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 47 · prototype

```
int32 IDatasmithActorBindingElement::GetPropertyCapturesCount() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279814"></a>

## IDatasmithActorBindingElement::GetPropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 48 · prototype

```
TSharedPtr<IDatasmithBasePropertyCaptureElement> IDatasmithActorBindingElement::GetPropertyCapture(int32 Index)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279815"></a>

## IDatasmithActorBindingElement::RemovePropertyCapture

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 49 · prototype

```
void IDatasmithActorBindingElement::RemovePropertyCapture(const TSharedRef<IDatasmithBasePropertyCaptureElement> & Prop)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279816"></a>

## IDatasmithVariantElement::AddActorBinding

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 55 · prototype

```
void IDatasmithVariantElement::AddActorBinding(const TSharedRef<IDatasmithActorBindingElement> & Binding)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279817"></a>

## IDatasmithVariantElement::GetActorBindingsCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 56 · prototype

```
int32 IDatasmithVariantElement::GetActorBindingsCount() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279818"></a>

## IDatasmithVariantElement::GetActorBinding

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 57 · prototype

```
TSharedPtr<IDatasmithActorBindingElement> IDatasmithVariantElement::GetActorBinding(int32 Index)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279819"></a>

## IDatasmithVariantElement::RemoveActorBinding

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 58 · prototype

```
void IDatasmithVariantElement::RemoveActorBinding(const TSharedRef<IDatasmithActorBindingElement> & Binding)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279820"></a>

## IDatasmithVariantSetElement::AddVariant

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 64 · prototype

```
void IDatasmithVariantSetElement::AddVariant(const TSharedRef<IDatasmithVariantElement> & Variant)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279821"></a>

## IDatasmithVariantSetElement::GetVariantsCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 65 · prototype

```
int32 IDatasmithVariantSetElement::GetVariantsCount() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279822"></a>

## IDatasmithVariantSetElement::GetVariant

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 66 · prototype

```
TSharedPtr<IDatasmithVariantElement> IDatasmithVariantSetElement::GetVariant(int32 Index)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279823"></a>

## IDatasmithVariantSetElement::RemoveVariant

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 67 · prototype

```
void IDatasmithVariantSetElement::RemoveVariant(const TSharedRef<IDatasmithVariantElement> & Variant)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279824"></a>

## IDatasmithLevelVariantSetsElement::AddVariantSet

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 73 · prototype

```
void IDatasmithLevelVariantSetsElement::AddVariantSet(const TSharedRef<IDatasmithVariantSetElement> & VariantSet)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279825"></a>

## IDatasmithLevelVariantSetsElement::GetVariantSetsCount

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 74 · prototype

```
int32 IDatasmithLevelVariantSetsElement::GetVariantSetsCount() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279826"></a>

## IDatasmithLevelVariantSetsElement::GetVariantSet

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 75 · prototype

```
TSharedPtr<IDatasmithVariantSetElement> IDatasmithLevelVariantSetsElement::GetVariantSet(int32 Index)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279827"></a>

## IDatasmithLevelVariantSetsElement::RemoveVariantSet

Source/Runtime/Datasmith/DatasmithCore/Public/DatasmithVariantElements.h, строка 76 · prototype

```
void IDatasmithLevelVariantSetsElement::RemoveVariantSet(const TSharedRef<IDatasmithVariantSetElement> & VariantSet)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279828"></a>

## GetElementTypeName

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithDirectLinkTools.h, строка 13 · prototype

```
const TCHAR * GetElementTypeName(const IDatasmithElement * Element)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279397)

<a id="sym-1279829"></a>

## DumpDatasmithScene

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithDirectLinkTools.h, строка 15 · prototype

```
void DumpDatasmithScene(const TSharedRef<IDatasmithScene> & Scene,const TCHAR * BaseName)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279398)

<a id="sym-1279830"></a>

## FDatasmithSceneReceiver::ISceneChangeListener::OnOpenDelta

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 31 · prototype

```
void FDatasmithSceneReceiver::ISceneChangeListener::OnOpenDelta()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279831"></a>

## FDatasmithSceneReceiver::ISceneChangeListener::OnNewScene

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 32 · prototype

```
void FDatasmithSceneReceiver::ISceneChangeListener::OnNewScene(const DirectLink::FSceneIdentifier & SceneId)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279832"></a>

## FDatasmithSceneReceiver::ISceneChangeListener::OnAddElement

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 33 · prototype

```
void FDatasmithSceneReceiver::ISceneChangeListener::OnAddElement(DirectLink::FSceneGraphId,TSharedPtr<IDatasmithElement> Element)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279833"></a>

## FDatasmithSceneReceiver::ISceneChangeListener::OnChangedElement

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 34 · prototype

```
void FDatasmithSceneReceiver::ISceneChangeListener::OnChangedElement(DirectLink::FSceneGraphId,TSharedPtr<IDatasmithElement> Element)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279834"></a>

## FDatasmithSceneReceiver::ISceneChangeListener::OnRemovedElement

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 35 · prototype

```
void FDatasmithSceneReceiver::ISceneChangeListener::OnRemovedElement(DirectLink::FSceneGraphId ElementId)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279835"></a>

## FDatasmithSceneReceiver::ISceneChangeListener::OnCloseDelta

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 36 · prototype

```
void FDatasmithSceneReceiver::ISceneChangeListener::OnCloseDelta()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279836"></a>

## FDatasmithSceneReceiver::FDatasmithSceneReceiver

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 40 · prototype

```
UE_API FDatasmithSceneReceiver::FDatasmithSceneReceiver()
```

[Разбор связанной реализации](symbols-1280.md#sym-1279400)

<a id="sym-1279837"></a>

## FDatasmithSceneReceiver::SetChangeListener

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 43 · function

```
void FDatasmithSceneReceiver::SetChangeListener(ISceneChangeListener * Listener)
```

Выполняет присваивание ChangeListener из Listener. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в ChangeListener значение Listener
```

<a id="sym-1279838"></a>

## FDatasmithSceneReceiver::GetScene

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 46 · prototype

```
UE_API TSharedPtr<IDatasmithScene> FDatasmithSceneReceiver::GetScene() const
```

[Разбор связанной реализации](symbols-1280.md#sym-1279401)

Комментарий исходника

```
Get the reconstructed DatasmithScene. Can be null.
```

<a id="sym-1279839"></a>

## FDatasmithSceneReceiver::FinalSnapshot

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 49 · prototype

```
UE_API void FDatasmithSceneReceiver::FinalSnapshot(const DirectLink::FSceneSnapshot & SceneSnapshot)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279402)

<a id="sym-1279840"></a>

## FDatasmithSceneReceiver::ParseSnapshot

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 53 · prototype

```
UE_API TUniquePtr<FSceneState> FDatasmithSceneReceiver::ParseSnapshot(const DirectLink::FSceneSnapshot & SceneSnapshot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1279841"></a>

## FDatasmithSceneReceiver::FDatasmithElementPointers::AsSharedPtr

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 59 · prototype

```
UE_API TSharedPtr<DirectLink::ISceneGraphNode> FDatasmithSceneReceiver::FDatasmithElementPointers::AsSharedPtr(DirectLink::FSceneGraphId NodeId)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279399)

Комментарий исходника

```
IReferenceResolutionProvider API
```

<a id="sym-1279842"></a>

## FDatasmithSceneReceiver::FDatasmithElementPointers::Reset

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 60 · function

```
void FDatasmithSceneReceiver::FDatasmithElementPointers::Reset()
```

Передаёт управление ElementsSharedPtrs.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает ElementsSharedPtrs.Reset()
```

<a id="sym-1279843"></a>

## FDatasmithSceneReceiver::FDatasmithElementPointers::Remove

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 61 · function

```
void FDatasmithSceneReceiver::FDatasmithElementPointers::Remove(DirectLink::FSceneGraphId NodeId)
```

Передаёт управление ElementsSharedPtrs.Remove с аргументами NodeId. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает ElementsSharedPtrs.Remove(NodeId)
```

<a id="sym-1279844"></a>

## FDatasmithSceneReceiver::FDatasmithElementPointers::Add

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 62 · function

```
void FDatasmithSceneReceiver::FDatasmithElementPointers::Add(DirectLink::FSceneGraphId Id,TSharedPtr<IDatasmithElement> Element)
```

Передаёт управление ElementsSharedPtrs.Add с аргументами Id, Element. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает ElementsSharedPtrs.Add(Id, Element)
```

<a id="sym-1279845"></a>

## FDatasmithSceneReceiver::FSceneHashTable::FromSceneSnapshot

Source/Runtime/Datasmith/DatasmithCore/Public/DirectLink/DatasmithSceneReceiver.h, строка 77 · prototype

```
FSceneHashTable FDatasmithSceneReceiver::FSceneHashTable::FromSceneSnapshot(const DirectLink::FSceneSnapshot & SceneSnapshot)
```

[Разбор связанной реализации](symbols-1280.md#sym-1279407)

<a id="sym-1279846"></a>

## IDatasmithElement::IsA

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 31 · prototype

```
bool IDatasmithElement::IsA(EDatasmithElementType Type) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279847"></a>

## IDatasmithElement::GetName

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 34 · prototype

```
const TCHAR * IDatasmithElement::GetName() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279848"></a>

## IDatasmithElement::SetName

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 37 · prototype

```
void IDatasmithElement::SetName(const TCHAR * InName)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279849"></a>

## IDatasmithElement::GetLabel

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 40 · prototype

```
const TCHAR * IDatasmithElement::GetLabel() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279850"></a>

## IDatasmithElement::SetLabel

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 43 · prototype

```
void IDatasmithElement::SetLabel(const TCHAR * InLabel)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279851"></a>

## IDatasmithElement::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 50 · prototype

```
FMD5Hash IDatasmithElement::CalculateElementHash(bool bForce)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279852"></a>

## IDatasmithKeyValueProperty::~IDatasmithKeyValueProperty

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 56 · prototype

```
IDatasmithKeyValueProperty::~IDatasmithKeyValueProperty()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279853"></a>

## IDatasmithKeyValueProperty::GetPropertyType

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 59 · prototype

```
EDatasmithKeyValuePropertyType IDatasmithKeyValueProperty::GetPropertyType() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279854"></a>

## IDatasmithKeyValueProperty::SetPropertyType

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 62 · prototype

```
void IDatasmithKeyValueProperty::SetPropertyType(EDatasmithKeyValuePropertyType InType)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279855"></a>

## IDatasmithKeyValueProperty::GetValue

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 65 · prototype

```
const TCHAR * IDatasmithKeyValueProperty::GetValue() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279856"></a>

## IDatasmithKeyValueProperty::SetValue

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 68 · prototype

```
void IDatasmithKeyValueProperty::SetValue(const TCHAR * Value)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279857"></a>

## IDatasmithActorElement::~IDatasmithActorElement

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 75 · prototype

```
IDatasmithActorElement::~IDatasmithActorElement()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279858"></a>

## IDatasmithActorElement::GetTranslation

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 78 · prototype

```
FVector IDatasmithActorElement::GetTranslation() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279859"></a>

## IDatasmithActorElement::SetTranslation

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 81 · prototype

```
void IDatasmithActorElement::SetTranslation(double InX,double InY,double InZ,bool bKeepChildrenRelative=true)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279860"></a>

## IDatasmithActorElement::SetTranslation

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 84 · prototype

```
void IDatasmithActorElement::SetTranslation(const FVector & Value,bool bKeepChildrenRelative=true)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279861"></a>

## IDatasmithActorElement::GetScale

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 87 · prototype

```
FVector IDatasmithActorElement::GetScale() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279862"></a>

## IDatasmithActorElement::SetScale

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 90 · prototype

```
void IDatasmithActorElement::SetScale(double InX,double InY,double InZ,bool bKeepChildrenRelative=true)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279863"></a>

## IDatasmithActorElement::SetScale

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 93 · prototype

```
void IDatasmithActorElement::SetScale(const FVector & Value,bool bKeepChildrenRelative=true)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279864"></a>

## IDatasmithActorElement::GetRotation

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 96 · prototype

```
FQuat IDatasmithActorElement::GetRotation() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279865"></a>

## IDatasmithActorElement::SetRotation

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 99 · prototype

```
void IDatasmithActorElement::SetRotation(double InX,double InY,double InZ,double InW,bool bKeepChildrenRelative=true)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279866"></a>

## IDatasmithActorElement::SetRotation

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 102 · prototype

```
void IDatasmithActorElement::SetRotation(const FQuat & Value,bool bKeepChildrenRelative=true)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279867"></a>

## IDatasmithActorElement::GetRelativeTransform

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 105 · prototype

```
FTransform IDatasmithActorElement::GetRelativeTransform() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279868"></a>

## IDatasmithActorElement::GetLayer

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 108 · prototype

```
const TCHAR * IDatasmithActorElement::GetLayer() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279869"></a>

## IDatasmithActorElement::SetLayer

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 111 · prototype

```
void IDatasmithActorElement::SetLayer(const TCHAR * InLayer)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279870"></a>

## IDatasmithActorElement::AddTag

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 114 · prototype

```
void IDatasmithActorElement::AddTag(const TCHAR * InTag)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279871"></a>

## IDatasmithActorElement::ResetTags

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 117 · prototype

```
void IDatasmithActorElement::ResetTags()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279872"></a>

## IDatasmithActorElement::GetTagsCount

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 120 · prototype

```
int32 IDatasmithActorElement::GetTagsCount() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279873"></a>

## IDatasmithActorElement::GetTag

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 123 · prototype

```
const TCHAR * IDatasmithActorElement::GetTag(int32 TagIndex) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279874"></a>

## IDatasmithActorElement::AddChild

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 126 · prototype

```
void IDatasmithActorElement::AddChild(const TSharedPtr<IDatasmithActorElement> & InChild,EDatasmithActorAttachmentRule AttachementRule=EDatasmithActorAttachmentRule::KeepWorldTransform)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279875"></a>

## IDatasmithActorElement::GetChildrenCount

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 129 · prototype

```
int32 IDatasmithActorElement::GetChildrenCount() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279876"></a>

## IDatasmithActorElement::GetChild

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 132 · prototype

```
TSharedPtr<IDatasmithActorElement> IDatasmithActorElement::GetChild(int32 InIndex)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279877"></a>

## IDatasmithActorElement::GetChild

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 133 · prototype

```
const TSharedPtr<IDatasmithActorElement> & IDatasmithActorElement::GetChild(int32 InIndex) const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279878"></a>

## IDatasmithActorElement::RemoveChild

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 135 · prototype

```
void IDatasmithActorElement::RemoveChild(const TSharedPtr<IDatasmithActorElement> & InChild)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279879"></a>

## IDatasmithActorElement::GetParentActor

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 138 · prototype

```
const TSharedPtr<IDatasmithActorElement> & IDatasmithActorElement::GetParentActor() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279880"></a>

## IDatasmithActorElement::SetIsAComponent

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 141 · prototype

```
void IDatasmithActorElement::SetIsAComponent(bool Value)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279881"></a>

## IDatasmithActorElement::IsAComponent

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 142 · prototype

```
bool IDatasmithActorElement::IsAComponent() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279882"></a>

## IDatasmithActorElement::SetVisibility

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 145 · prototype

```
void IDatasmithActorElement::SetVisibility(bool bInVisibility)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279883"></a>

## IDatasmithActorElement::GetVisibility

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 148 · prototype

```
bool IDatasmithActorElement::GetVisibility() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279884"></a>

## IDatasmithActorElement::SetCastShadow

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 151 · prototype

```
void IDatasmithActorElement::SetCastShadow(bool bInCastShadow)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279885"></a>

## IDatasmithActorElement::GetCastShadow

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 154 · prototype

```
bool IDatasmithActorElement::GetCastShadow() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279886"></a>

## IDatasmithActorElement::SetMobility

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 157 · prototype

```
void IDatasmithActorElement::SetMobility(EDatasmithActorMobilityType Mobility)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279887"></a>

## IDatasmithActorElement::GetMobility

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 160 · prototype

```
EDatasmithActorMobilityType IDatasmithActorElement::GetMobility() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279888"></a>

## IDatasmithMeshElement::~IDatasmithMeshElement

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 171 · prototype

```
IDatasmithMeshElement::~IDatasmithMeshElement()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279889"></a>

## IDatasmithMeshElement::GetFile

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 174 · prototype

```
const TCHAR * IDatasmithMeshElement::GetFile() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279890"></a>

## IDatasmithMeshElement::SetFile

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 177 · prototype

```
void IDatasmithMeshElement::SetFile(const TCHAR * InFile)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279891"></a>

## IDatasmithMeshElement::GetFileHash

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 180 · prototype

```
FMD5Hash IDatasmithMeshElement::GetFileHash() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279892"></a>

## IDatasmithMeshElement::SetFileHash

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 183 · prototype

```
void IDatasmithMeshElement::SetFileHash(FMD5Hash Hash)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279893"></a>

## IDatasmithMeshElement::SetDimensions

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 193 · prototype

```
void IDatasmithMeshElement::SetDimensions(float InArea,float InWidth,float InHeight,float InDepth)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279894"></a>

## IDatasmithMeshElement::GetDimensions

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 196 · prototype

```
FVector3f IDatasmithMeshElement::GetDimensions() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279895"></a>

## IDatasmithMeshElement::GetArea

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 199 · prototype

```
float IDatasmithMeshElement::GetArea() const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279896"></a>

## IDatasmithMeshElement::GetWidth

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 202 · prototype

```
float IDatasmithMeshElement::GetWidth() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279897"></a>

## IDatasmithMeshElement::GetHeight

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 205 · prototype

```
float IDatasmithMeshElement::GetHeight() const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279898"></a>

## IDatasmithMeshElement::GetDepth

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 208 · prototype

```
float IDatasmithMeshElement::GetDepth() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279899"></a>

## IDatasmithMeshElement::GetLightmapCoordinateIndex

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 211 · prototype

```
int32 IDatasmithMeshElement::GetLightmapCoordinateIndex() const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279900"></a>

## IDatasmithMeshElement::SetLightmapCoordinateIndex

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 217 · prototype

```
void IDatasmithMeshElement::SetLightmapCoordinateIndex(int32 UVChannel)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279901"></a>

## IDatasmithMeshElement::GetLightmapSourceUV

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 220 · prototype

```
int32 IDatasmithMeshElement::GetLightmapSourceUV() const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279902"></a>

## IDatasmithMeshElement::SetLightmapSourceUV

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 223 · prototype

```
void IDatasmithMeshElement::SetLightmapSourceUV(int32 UVChannel)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279903"></a>

## IDatasmithMeshElement::SetMaterial

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 226 · prototype

```
void IDatasmithMeshElement::SetMaterial(const TCHAR * MaterialPathName,int32 SlotId)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279904"></a>

## IDatasmithMeshElement::GetMaterial

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 229 · prototype

```
const TCHAR * IDatasmithMeshElement::GetMaterial(int32 SlotId) const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279905"></a>

## IDatasmithMeshElement::GetMaterialSlotCount

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 232 · prototype

```
int32 IDatasmithMeshElement::GetMaterialSlotCount() const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279906"></a>

## IDatasmithMeshElement::GetMaterialSlotAt

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 235 · prototype

```
TSharedPtr<const IDatasmithMaterialIDElement> IDatasmithMeshElement::GetMaterialSlotAt(int32 Index) const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279907"></a>

## IDatasmithMeshElement::GetMaterialSlotAt

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 236 · prototype

```
TSharedPtr<IDatasmithMaterialIDElement> IDatasmithMeshElement::GetMaterialSlotAt(int32 Index)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279908"></a>

## IDatasmithMeshElement::GetLODCount

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 240 · prototype

```
int32 IDatasmithMeshElement::GetLODCount() const
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279909"></a>

## IDatasmithMeshElement::SetLODCount

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 243 · prototype

```
void IDatasmithMeshElement::SetLODCount(int32 Count)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279910"></a>

## IDatasmithClothElement::GetFile

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 255 · prototype

```
const TCHAR * IDatasmithClothElement::GetFile() const
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279911"></a>

## IDatasmithClothElement::SetFile

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 258 · prototype

```
void IDatasmithClothElement::SetFile(const TCHAR * InFile)
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279912"></a>

## IDatasmithMeshActorElement::~IDatasmithMeshActorElement

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 271 · prototype

```
IDatasmithMeshActorElement::~IDatasmithMeshActorElement()
```

Явное объявление · строки 271–271

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279913"></a>

## IDatasmithMeshActorElement::AddMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 279 · prototype

```
void IDatasmithMeshActorElement::AddMaterialOverride(const TCHAR * MaterialName,int32 Id)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279914"></a>

## IDatasmithMeshActorElement::AddMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 282 · prototype

```
void IDatasmithMeshActorElement::AddMaterialOverride(const TSharedPtr<IDatasmithMaterialIDElement> & Material)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279915"></a>

## IDatasmithMeshActorElement::GetMaterialOverridesCount

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 285 · prototype

```
int32 IDatasmithMeshActorElement::GetMaterialOverridesCount() const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279916"></a>

## IDatasmithMeshActorElement::GetMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 288 · prototype

```
TSharedPtr<IDatasmithMaterialIDElement> IDatasmithMeshActorElement::GetMaterialOverride(int32 i)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279917"></a>

## IDatasmithMeshActorElement::GetMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 291 · prototype

```
TSharedPtr<const IDatasmithMaterialIDElement> IDatasmithMeshActorElement::GetMaterialOverride(int32 i) const
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279918"></a>

## IDatasmithMeshActorElement::RemoveMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 294 · prototype

```
void IDatasmithMeshActorElement::RemoveMaterialOverride(const TSharedPtr<IDatasmithMaterialIDElement> & Material)
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279919"></a>

## IDatasmithMeshActorElement::ResetMaterialOverrides

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 297 · prototype

```
void IDatasmithMeshActorElement::ResetMaterialOverrides()
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279920"></a>

## IDatasmithMeshActorElement::GetStaticMeshPathName

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 300 · prototype

```
const TCHAR * IDatasmithMeshActorElement::GetStaticMeshPathName() const
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279921"></a>

## IDatasmithMeshActorElement::SetStaticMeshPathName

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 306 · prototype

```
void IDatasmithMeshActorElement::SetStaticMeshPathName(const TCHAR * InStaticMeshPathName)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279922"></a>

## IDatasmithClothActorElement::SetCloth

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 312 · prototype

```
void IDatasmithClothActorElement::SetCloth(const TCHAR * Cloth)
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279923"></a>

## IDatasmithClothActorElement::GetCloth

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 313 · prototype

```
const TCHAR * IDatasmithClothActorElement::GetCloth() const
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279924"></a>

## IDatasmithHierarchicalInstancedStaticMeshActorElement::GetInstancesCount

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 323 · prototype

```
int32 IDatasmithHierarchicalInstancedStaticMeshActorElement::GetInstancesCount() const
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279925"></a>

## IDatasmithHierarchicalInstancedStaticMeshActorElement::ReserveSpaceForInstances

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 330 · prototype

```
void IDatasmithHierarchicalInstancedStaticMeshActorElement::ReserveSpaceForInstances(int32 NumIntances)
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279926"></a>

## IDatasmithHierarchicalInstancedStaticMeshActorElement::AddInstance

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 337 · prototype

```
int32 IDatasmithHierarchicalInstancedStaticMeshActorElement::AddInstance(const FTransform & Transform)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279927"></a>

## IDatasmithHierarchicalInstancedStaticMeshActorElement::GetInstance

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 344 · prototype

```
FTransform IDatasmithHierarchicalInstancedStaticMeshActorElement::GetInstance(int32 InstanceIndex) const
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279928"></a>

## IDatasmithHierarchicalInstancedStaticMeshActorElement::RemoveInstance

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 351 · prototype

```
void IDatasmithHierarchicalInstancedStaticMeshActorElement::RemoveInstance(int32 InstanceIndex)
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279929"></a>

## IDatasmithLightActorElement::~IDatasmithLightActorElement

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 357 · prototype

```
IDatasmithLightActorElement::~IDatasmithLightActorElement()
```

Явное объявление · строки 357–357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279930"></a>

## IDatasmithLightActorElement::IsEnabled

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 360 · prototype

```
bool IDatasmithLightActorElement::IsEnabled() const
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279931"></a>

## IDatasmithLightActorElement::SetEnabled

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 363 · prototype

```
void IDatasmithLightActorElement::SetEnabled(bool bIsEnabled)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279932"></a>

## IDatasmithLightActorElement::GetIntensity

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 366 · prototype

```
double IDatasmithLightActorElement::GetIntensity() const
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279933"></a>

## IDatasmithLightActorElement::SetIntensity

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 369 · prototype

```
void IDatasmithLightActorElement::SetIntensity(double Intensity)
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279934"></a>

## IDatasmithLightActorElement::GetColor

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 372 · prototype

```
FLinearColor IDatasmithLightActorElement::GetColor() const
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279935"></a>

## IDatasmithLightActorElement::SetColor

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 375 · prototype

```
void IDatasmithLightActorElement::SetColor(FLinearColor Color)
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279936"></a>

## IDatasmithLightActorElement::GetTemperature

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 378 · prototype

```
double IDatasmithLightActorElement::GetTemperature() const
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279937"></a>

## IDatasmithLightActorElement::SetTemperature

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 381 · prototype

```
void IDatasmithLightActorElement::SetTemperature(double Temperature)
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279938"></a>

## IDatasmithLightActorElement::GetUseTemperature

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 384 · prototype

```
bool IDatasmithLightActorElement::GetUseTemperature() const
```

Явное объявление · строки 384–384

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279939"></a>

## IDatasmithLightActorElement::SetUseTemperature

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 387 · prototype

```
void IDatasmithLightActorElement::SetUseTemperature(bool bUseTemperature)
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279940"></a>

## IDatasmithLightActorElement::GetIesFile

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 390 · prototype

```
const TCHAR * IDatasmithLightActorElement::GetIesFile() const
```

Явное объявление · строки 390–390

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279941"></a>

## IDatasmithLightActorElement::GetIesTexturePathName

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 393 · prototype

```
const TCHAR * IDatasmithLightActorElement::GetIesTexturePathName() const
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279942"></a>

## IDatasmithLightActorElement::SetIesFile

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 396 · prototype

```
void IDatasmithLightActorElement::SetIesFile(const TCHAR * IesFile)
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279943"></a>

## IDatasmithLightActorElement::SetIesTexturePathName

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 403 · prototype

```
void IDatasmithLightActorElement::SetIesTexturePathName(const TCHAR * TextureName)
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279944"></a>

## IDatasmithLightActorElement::GetUseIes

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 406 · prototype

```
bool IDatasmithLightActorElement::GetUseIes() const
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279945"></a>

## IDatasmithLightActorElement::SetUseIes

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 409 · prototype

```
void IDatasmithLightActorElement::SetUseIes(bool bUseIes)
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279946"></a>

## IDatasmithLightActorElement::GetIesBrightnessScale

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 412 · prototype

```
double IDatasmithLightActorElement::GetIesBrightnessScale() const
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279947"></a>

## IDatasmithLightActorElement::SetIesBrightnessScale

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 415 · prototype

```
void IDatasmithLightActorElement::SetIesBrightnessScale(double IesBrightnessScale)
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279948"></a>

## IDatasmithLightActorElement::GetUseIesBrightness

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 418 · prototype

```
bool IDatasmithLightActorElement::GetUseIesBrightness() const
```

Явное объявление · строки 418–418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279949"></a>

## IDatasmithLightActorElement::SetUseIesBrightness

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 421 · prototype

```
void IDatasmithLightActorElement::SetUseIesBrightness(bool bUseIesBrightness)
```

Явное объявление · строки 421–421

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279950"></a>

## IDatasmithLightActorElement::GetIesRotation

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 424 · prototype

```
FQuat IDatasmithLightActorElement::GetIesRotation() const
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279951"></a>

## IDatasmithLightActorElement::SetIesRotation

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 427 · prototype

```
void IDatasmithLightActorElement::SetIesRotation(const FQuat & IesRotation)
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279952"></a>

## IDatasmithLightActorElement::GetLightFunctionMaterial

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 430 · prototype

```
TSharedPtr<IDatasmithMaterialIDElement> & IDatasmithLightActorElement::GetLightFunctionMaterial()
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279953"></a>

## IDatasmithLightActorElement::SetLightFunctionMaterial

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 433 · prototype

```
void IDatasmithLightActorElement::SetLightFunctionMaterial(const TSharedPtr<IDatasmithMaterialIDElement> & InMaterial)
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279954"></a>

## IDatasmithLightActorElement::SetLightFunctionMaterial

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 436 · prototype

```
void IDatasmithLightActorElement::SetLightFunctionMaterial(const TCHAR * InMaterialName)
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279955"></a>

## IDatasmithPointLightElement::SetIntensityUnits

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 442 · prototype

```
void IDatasmithPointLightElement::SetIntensityUnits(EDatasmithLightUnits InUnits)
```

Явное объявление · строки 442–442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279956"></a>

## IDatasmithPointLightElement::GetIntensityUnits

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 443 · prototype

```
EDatasmithLightUnits IDatasmithPointLightElement::GetIntensityUnits() const
```

Явное объявление · строки 443–443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279957"></a>

## IDatasmithPointLightElement::GetSourceRadius

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 446 · prototype

```
float IDatasmithPointLightElement::GetSourceRadius() const
```

Явное объявление · строки 446–446

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279958"></a>

## IDatasmithPointLightElement::SetSourceRadius

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 449 · prototype

```
void IDatasmithPointLightElement::SetSourceRadius(float SourceRadius)
```

Явное объявление · строки 449–449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279959"></a>

## IDatasmithPointLightElement::GetSourceLength

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 452 · prototype

```
float IDatasmithPointLightElement::GetSourceLength() const
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279960"></a>

## IDatasmithPointLightElement::SetSourceLength

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 455 · prototype

```
void IDatasmithPointLightElement::SetSourceLength(float SourceLength)
```

Явное объявление · строки 455–455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279961"></a>

## IDatasmithPointLightElement::GetAttenuationRadius

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 458 · prototype

```
float IDatasmithPointLightElement::GetAttenuationRadius() const
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279962"></a>

## IDatasmithPointLightElement::SetAttenuationRadius

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 461 · prototype

```
void IDatasmithPointLightElement::SetAttenuationRadius(float AttenuationRadius)
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279963"></a>

## IDatasmithSpotLightElement::GetInnerConeAngle

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 468 · prototype

```
float IDatasmithSpotLightElement::GetInnerConeAngle() const
```

Явное объявление · строки 468–468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279964"></a>

## IDatasmithSpotLightElement::SetInnerConeAngle

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 471 · prototype

```
void IDatasmithSpotLightElement::SetInnerConeAngle(float InnerConeAngle)
```

Явное объявление · строки 471–471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279965"></a>

## IDatasmithSpotLightElement::GetOuterConeAngle

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 474 · prototype

```
float IDatasmithSpotLightElement::GetOuterConeAngle() const
```

Явное объявление · строки 474–474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279966"></a>

## IDatasmithSpotLightElement::SetOuterConeAngle

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 477 · prototype

```
void IDatasmithSpotLightElement::SetOuterConeAngle(float OuterConeAngle)
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279967"></a>

## IDatasmithAreaLightElement::GetLightShape

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 491 · prototype

```
EDatasmithLightShape IDatasmithAreaLightElement::GetLightShape() const
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279968"></a>

## IDatasmithAreaLightElement::SetLightShape

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 494 · prototype

```
void IDatasmithAreaLightElement::SetLightShape(EDatasmithLightShape Shape)
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279969"></a>

## IDatasmithAreaLightElement::SetLightType

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 497 · prototype

```
void IDatasmithAreaLightElement::SetLightType(EDatasmithAreaLightType LightType)
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279970"></a>

## IDatasmithAreaLightElement::GetLightType

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 498 · prototype

```
EDatasmithAreaLightType IDatasmithAreaLightElement::GetLightType() const
```

Явное объявление · строки 498–498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279971"></a>

## IDatasmithAreaLightElement::SetWidth

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 501 · prototype

```
void IDatasmithAreaLightElement::SetWidth(float InWidth)
```

Явное объявление · строки 501–501

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279972"></a>

## IDatasmithAreaLightElement::GetWidth

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 502 · prototype

```
float IDatasmithAreaLightElement::GetWidth() const
```

Явное объявление · строки 502–502

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279973"></a>

## IDatasmithAreaLightElement::SetLength

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 505 · prototype

```
void IDatasmithAreaLightElement::SetLength(float InLength)
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279974"></a>

## IDatasmithAreaLightElement::GetLength

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 506 · prototype

```
float IDatasmithAreaLightElement::GetLength() const
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279975"></a>

## IDatasmithCameraActorElement::~IDatasmithCameraActorElement

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 521 · prototype

```
IDatasmithCameraActorElement::~IDatasmithCameraActorElement()
```

Явное объявление · строки 521–521

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1279976"></a>

## IDatasmithCameraActorElement::GetSensorWidth

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 524 · prototype

```
float IDatasmithCameraActorElement::GetSensorWidth() const
```

Явное объявление · строки 524–524

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279977"></a>

## IDatasmithCameraActorElement::SetSensorWidth

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 527 · prototype

```
void IDatasmithCameraActorElement::SetSensorWidth(float SensorWidth)
```

Явное объявление · строки 527–527

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279978"></a>

## IDatasmithCameraActorElement::GetSensorAspectRatio

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 530 · prototype

```
float IDatasmithCameraActorElement::GetSensorAspectRatio() const
```

Явное объявление · строки 530–530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279979"></a>

## IDatasmithCameraActorElement::SetSensorAspectRatio

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 533 · prototype

```
void IDatasmithCameraActorElement::SetSensorAspectRatio(float SensorAspectRatio)
```

Явное объявление · строки 533–533

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279980"></a>

## IDatasmithCameraActorElement::GetEnableDepthOfField

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 536 · prototype

```
bool IDatasmithCameraActorElement::GetEnableDepthOfField() const
```

Явное объявление · строки 536–536

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279981"></a>

## IDatasmithCameraActorElement::SetEnableDepthOfField

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 539 · prototype

```
void IDatasmithCameraActorElement::SetEnableDepthOfField(bool bEnableDepthOfField)
```

Явное объявление · строки 539–539

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279982"></a>

## IDatasmithCameraActorElement::GetFocusDistance

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 542 · prototype

```
float IDatasmithCameraActorElement::GetFocusDistance() const
```

Явное объявление · строки 542–542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279983"></a>

## IDatasmithCameraActorElement::SetFocusDistance

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 545 · prototype

```
void IDatasmithCameraActorElement::SetFocusDistance(float FocusDistance)
```

Явное объявление · строки 545–545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279984"></a>

## IDatasmithCameraActorElement::GetFStop

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 548 · prototype

```
float IDatasmithCameraActorElement::GetFStop() const
```

Явное объявление · строки 548–548

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279985"></a>

## IDatasmithCameraActorElement::SetFStop

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 551 · prototype

```
void IDatasmithCameraActorElement::SetFStop(float FStop)
```

Явное объявление · строки 551–551

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279986"></a>

## IDatasmithCameraActorElement::GetFocalLength

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 554 · prototype

```
float IDatasmithCameraActorElement::GetFocalLength() const
```

Явное объявление · строки 554–554

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279987"></a>

## IDatasmithCameraActorElement::SetFocalLength

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 557 · prototype

```
void IDatasmithCameraActorElement::SetFocalLength(float FocalLength)
```

Явное объявление · строки 557–557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279988"></a>

## IDatasmithCameraActorElement::GetPostProcess

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 560 · prototype

```
TSharedPtr<IDatasmithPostProcessElement> & IDatasmithCameraActorElement::GetPostProcess()
```

Явное объявление · строки 560–560

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279989"></a>

## IDatasmithCameraActorElement::GetPostProcess

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 563 · prototype

```
const TSharedPtr<IDatasmithPostProcessElement> & IDatasmithCameraActorElement::GetPostProcess() const
```

Явное объявление · строки 563–563

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279990"></a>

## IDatasmithCameraActorElement::SetPostProcess

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 566 · prototype

```
void IDatasmithCameraActorElement::SetPostProcess(const TSharedPtr<IDatasmithPostProcessElement> & PostProcess)
```

Явное объявление · строки 566–566

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279991"></a>

## IDatasmithCameraActorElement::GetLookAtActor

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 569 · prototype

```
const TCHAR * IDatasmithCameraActorElement::GetLookAtActor() const
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279992"></a>

## IDatasmithCameraActorElement::SetLookAtActor

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 572 · prototype

```
void IDatasmithCameraActorElement::SetLookAtActor(const TCHAR * ActorName)
```

Явное объявление · строки 572–572

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279993"></a>

## IDatasmithCameraActorElement::GetLookAtAllowRoll

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 575 · prototype

```
bool IDatasmithCameraActorElement::GetLookAtAllowRoll() const
```

Явное объявление · строки 575–575

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279994"></a>

## IDatasmithCameraActorElement::SetLookAtAllowRoll

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 578 · prototype

```
void IDatasmithCameraActorElement::SetLookAtAllowRoll(bool bAllow)
```

Явное объявление · строки 578–578

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279995"></a>

## IDatasmithCustomActorElement::GetClassOrPathName

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 585 · prototype

```
const TCHAR * IDatasmithCustomActorElement::GetClassOrPathName() const
```

Явное объявление · строки 585–585

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279996"></a>

## IDatasmithCustomActorElement::SetClassOrPathName

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 586 · prototype

```
void IDatasmithCustomActorElement::SetClassOrPathName(const TCHAR * InClassOrPathName)
```

Явное объявление · строки 586–586

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279997"></a>

## IDatasmithCustomActorElement::GetPropertiesCount

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 589 · prototype

```
int32 IDatasmithCustomActorElement::GetPropertiesCount() const
```

Явное объявление · строки 589–589

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279998"></a>

## IDatasmithCustomActorElement::GetProperty

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 592 · prototype

```
const TSharedPtr<IDatasmithKeyValueProperty> & IDatasmithCustomActorElement::GetProperty(int32 i) const
```

Явное объявление · строки 592–592

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1279999"></a>

## IDatasmithCustomActorElement::GetPropertyByName

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 595 · prototype

```
const TSharedPtr<IDatasmithKeyValueProperty> & IDatasmithCustomActorElement::GetPropertyByName(const TCHAR * Name) const
```

Явное объявление · строки 595–595

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1280000"></a>

## IDatasmithCustomActorElement::AddProperty

Source/Runtime/Datasmith/DatasmithCore/Public/IDatasmithSceneElements.h, строка 598 · prototype

```
void IDatasmithCustomActorElement::AddProperty(const TSharedPtr<IDatasmithKeyValueProperty> & Property)
```

Явное объявление · строки 598–598

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

