# Записи 940001–941000

[По модулям](README.md) · [Предыдущий том](symbols-0940.md) · [Следующий том](symbols-0942.md)

<a id="sym-940001"></a>

## FDatasmithFacadeElement::ConvertBackDirection

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 106 · function

```
FVector3f FDatasmithFacadeElement::ConvertBackDirection(const FVector3f & In)
```

AST · строки 106–106

```
106 Возвращает Convert<kBackward, kDir>(In)
```

<a id="sym-940002"></a>

## FDatasmithFacadeElement::ConvertPosition

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 107 · function

```
FVector3f FDatasmithFacadeElement::ConvertPosition(const FVector3f & In)
```

AST · строки 107–107

```
107 Возвращает Convert<kForward, kPos>(In)
```

<a id="sym-940003"></a>

## FDatasmithFacadeElement::ConvertBackPosition

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 108 · function

```
FVector3f FDatasmithFacadeElement::ConvertBackPosition(const FVector3f & In)
```

AST · строки 108–108

```
108 Возвращает Convert<kBackward, kPos>(In)
```

<a id="sym-940004"></a>

## FDatasmithFacadeElement::ConvertDirection

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 110 · function

```
FVector3f FDatasmithFacadeElement::ConvertDirection(float InX,float InY,float InZ)
```

AST · строки 110–110

```
110 Возвращает Convert<kForward, kDir>(FVector3f{InX, InY, InZ})
```

<a id="sym-940005"></a>

## FDatasmithFacadeElement::ConvertBackDirection

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 111 · function

```
FVector3f FDatasmithFacadeElement::ConvertBackDirection(float InX,float InY,float InZ)
```

AST · строки 111–111

```
111 Возвращает Convert<kBackward, kDir>(FVector3f{InX, InY, InZ})
```

<a id="sym-940006"></a>

## FDatasmithFacadeElement::ConvertPosition

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 112 · function

```
FVector3f FDatasmithFacadeElement::ConvertPosition(float InX,float InY,float InZ)
```

AST · строки 112–112

```
112 Возвращает Convert<kForward, kPos>(FVector3f{InX, InY, InZ})
```

<a id="sym-940007"></a>

## FDatasmithFacadeElement::ConvertBackPosition

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 113 · function

```
FVector3f FDatasmithFacadeElement::ConvertBackPosition(float InX,float InY,float InZ)
```

AST · строки 113–113

```
113 Возвращает Convert<kBackward, kPos>(FVector3f{InX, InY, InZ})
```

<a id="sym-940008"></a>

## FDatasmithFacadeElement::ExportAsset

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 116 · function

```
void FDatasmithFacadeElement::ExportAsset(FString const & InAssetFolder)
```

AST · строки 116–121

```
119 Пустое тело функции.
```

<a id="sym-940009"></a>

## FDatasmithFacadeKeyValueProperty::FDatasmithFacadeKeyValueProperty

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeKeyValueProperty.cpp, строка 5 · function

```
FDatasmithFacadeKeyValueProperty::FDatasmithFacadeKeyValueProperty(const TCHAR * InName)
```

AST · строки 5–7

```
6 Инициализирует — : FDatasmithFacadeElement(FDatasmithSceneFactory::CreateKeyValueProperty(InName))
7 Пустое тело функции.
```

<a id="sym-940010"></a>

## FDatasmithFacadeKeyValueProperty::FDatasmithFacadeKeyValueProperty

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeKeyValueProperty.cpp, строка 9 · function

```
FDatasmithFacadeKeyValueProperty::FDatasmithFacadeKeyValueProperty(const TSharedRef<IDatasmithKeyValueProperty> & InKeyValueProperty)
```

AST · строки 9–11

```
10 Инициализирует — : FDatasmithFacadeElement(InKeyValueProperty)
11 Пустое тело функции.
```

<a id="sym-940011"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeLog.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogDatasmithFacade)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-940012"></a>

## FDatasmithFacadeLog::FDatasmithFacadeLog

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeLog.cpp, строка 11 · function

```
FDatasmithFacadeLog::FDatasmithFacadeLog()
```

AST · строки 11–14

```
11 Инициализирует — : LineIndentation(0)
13 Пустое тело функции.
```

<a id="sym-940013"></a>

## FDatasmithFacadeLog::AddLine

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeLog.cpp, строка 16 · function

```
void FDatasmithFacadeLog::AddLine(const TCHAR * InLine)
```

AST · строки 16–25

```
20 Вызывает UE_LOGF(LogDatasmithFacade, Warning, "Facade: %ls", InLine)
22 Вызывает Log.Append(FString::ChrN(LineIndentation, TEXT('\t')))
23 Вызывает Log.Append(InLine)
24 Вызывает Log.AppendChar(TEXT('\n'))
```

<a id="sym-940014"></a>

## FDatasmithFacadeLog::MoreIndentation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeLog.cpp, строка 27 · function

```
void FDatasmithFacadeLog::MoreIndentation()
```

AST · строки 27–30

```
29 Обновляет LineIndentation операцией += с 1
```

<a id="sym-940015"></a>

## FDatasmithFacadeLog::LessIndentation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeLog.cpp, строка 32 · function

```
void FDatasmithFacadeLog::LessIndentation()
```

AST · строки 32–40

```
34 Обновляет LineIndentation операцией -= с 1
36 Если (LineIndentation < 0)
38   Записывает в LineIndentation значение 0
```

<a id="sym-940016"></a>

## FDatasmithFacadeLog::WriteFile

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeLog.cpp, строка 42 · function

```
void FDatasmithFacadeLog::WriteFile(const TCHAR * InFilePath) const
```

Передаёт управление FFileHelper::SaveStringToFile с аргументами Log, InFilePath. Сам вызов записан как отдельная инструкция.

AST · строки 42–47

```
46 Вызывает FFileHelper::SaveStringToFile(Log, InFilePath)
```

<a id="sym-940017"></a>

## FDatasmithFacadeBaseMaterial::FDatasmithFacadeBaseMaterial

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 14 · function

```
FDatasmithFacadeBaseMaterial::FDatasmithFacadeBaseMaterial(const TSharedRef<IDatasmithBaseMaterialElement> & BaseMaterialElement)
```

AST · строки 14–19

```
16 Инициализирует — : FDatasmithFacadeElement( BaseMaterialElement )
18 Пустое тело функции.
```

<a id="sym-940018"></a>

## FDatasmithFacadeBaseMaterial::GetDatasmithMaterialType

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 21 · function

```
FDatasmithFacadeBaseMaterial::EDatasmithMaterialType FDatasmithFacadeBaseMaterial::GetDatasmithMaterialType() const
```

AST · строки 21–24

```
23 Возвращает GetDatasmithMaterialType(GetDatasmithBaseMaterial())
```

<a id="sym-940019"></a>

## FDatasmithFacadeBaseMaterial::GetDatasmithMaterialType

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 26 · function

```
FDatasmithFacadeBaseMaterial::EDatasmithMaterialType FDatasmithFacadeBaseMaterial::GetDatasmithMaterialType(const TSharedRef<IDatasmithBaseMaterialElement> & InMaterial)
```

AST · строки 26–44

```
30 Если (InMaterial->IsA( EDatasmithElementType::UEPbrMaterial ))
32   Возвращает EDatasmithMaterialType::UEPbrMaterial
34 Иначе
34   Если (InMaterial->IsA(EDatasmithElementType::MaterialInstance))
36     Возвращает EDatasmithMaterialType::MaterialInstance
38   Иначе
38     Если (InMaterial->IsA(EDatasmithElementType::DecalMaterial))
40       Возвращает EDatasmithMaterialType::DecalMaterial
43 Возвращает EDatasmithMaterialType::Unsupported
```

<a id="sym-940020"></a>

## FDatasmithFacadeBaseMaterial::GetDatasmithBaseMaterial

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 46 · function

```
TSharedRef<IDatasmithBaseMaterialElement> FDatasmithFacadeBaseMaterial::GetDatasmithBaseMaterial() const
```

AST · строки 46–49

```
48 Возвращает StaticCastSharedRef<IDatasmithBaseMaterialElement>( InternalDatasmithElement )
```

<a id="sym-940021"></a>

## FDatasmithFacadeBaseMaterial::GetNewFacadeBaseMaterialFromSharedPtr

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 51 · function

```
FDatasmithFacadeBaseMaterial * FDatasmithFacadeBaseMaterial::GetNewFacadeBaseMaterialFromSharedPtr(const TSharedPtr<IDatasmithBaseMaterialElement> & InMaterial)
```

AST · строки 51–75

```
55 Если (InMaterial)
57   Объявляет — TSharedRef<IDatasmithBaseMaterialElement> MaterialRef = InMaterial.ToSharedRef();
58   Объявляет — EDatasmithMaterialType MaterialType = GetDatasmithMaterialType(MaterialRef);
60   Выбор ветви — switch (MaterialType)
62     Ветка EDatasmithMaterialType::UEPbrMaterial
63       Возвращает new FDatasmithFacadeUEPbrMaterial(StaticCastSharedRef<IDatasmithUEPbrMaterialElement>(MaterialRef))
64     Ветка EDatasmithMaterialType::MaterialInstance
65       Возвращает new FDatasmithFacadeMaterialInstance(StaticCastSharedRef<IDatasmithMaterialInstanceElement>(MaterialRef))
66     Ветка EDatasmithMaterialType::DecalMaterial
67       Возвращает new FDatasmithFacadeDecalMaterial(StaticCastSharedRef<IDatasmithDecalMaterialElement>(MaterialRef))
68     Ветка EDatasmithMaterialType::Unsupported
69     Ветка default
70       Возвращает nullptr
74 Возвращает nullptr
```

<a id="sym-940022"></a>

## FDatasmithFacadeMaterialInstance::FDatasmithFacadeMaterialInstance

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 77 · function

```
FDatasmithFacadeMaterialInstance::FDatasmithFacadeMaterialInstance(const TCHAR * InElementName)
```

AST · строки 77–82

```
78 Инициализирует — : FDatasmithFacadeBaseMaterial( FDatasmithSceneFactory::CreateMaterialInstance(InElementName))
80 Объявляет — TSharedPtr<IDatasmithMaterialInstanceElement> MaterialInstance = GetDatasmithMaterialInstance();
81 Вызывает MaterialInstance->SetMaterialType(EDatasmithReferenceMaterialType::Opaque)
```

<a id="sym-940023"></a>

## FDatasmithFacadeMaterialInstance::FDatasmithFacadeMaterialInstance

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 84 · function

```
FDatasmithFacadeMaterialInstance::FDatasmithFacadeMaterialInstance(const TSharedRef<IDatasmithMaterialInstanceElement> & InMaterialRef)
```

AST · строки 84–86

```
85 Инициализирует — : FDatasmithFacadeBaseMaterial(InMaterialRef)
86 Пустое тело функции.
```

<a id="sym-940024"></a>

## FDatasmithFacadeMaterialInstance::GetMaterialType

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 88 · function

```
FDatasmithFacadeMaterialInstance::EMaterialInstanceType FDatasmithFacadeMaterialInstance::GetMaterialType() const
```

AST · строки 88–91

```
90 Возвращает static_cast<EMaterialInstanceType>(GetDatasmithMaterialInstance()->GetMaterialType())
```

<a id="sym-940025"></a>

## FDatasmithFacadeMaterialInstance::SetMaterialType

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 93 · function

```
void FDatasmithFacadeMaterialInstance::SetMaterialType(EMaterialInstanceType InMaterialInstanceType)
```

AST · строки 93–98

```
97 Вызывает GetDatasmithMaterialInstance()->SetMaterialType(static_cast<EDatasmithReferenceMaterialType>(InMaterialInstanceType))
```

<a id="sym-940026"></a>

## FDatasmithFacadeMaterialInstance::GetQuality

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 100 · function

```
FDatasmithFacadeMaterialInstance::EMaterialInstanceQuality FDatasmithFacadeMaterialInstance::GetQuality() const
```

AST · строки 100–103

```
102 Возвращает static_cast<EMaterialInstanceQuality>(GetDatasmithMaterialInstance()->GetQuality())
```

<a id="sym-940027"></a>

## FDatasmithFacadeMaterialInstance::SetQuality

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 105 · function

```
void FDatasmithFacadeMaterialInstance::SetQuality(EMaterialInstanceQuality InQuality)
```

AST · строки 105–110

```
109 Вызывает GetDatasmithMaterialInstance()->SetQuality(static_cast<EDatasmithReferenceMaterialQuality>(InQuality))
```

<a id="sym-940028"></a>

## FDatasmithFacadeMaterialInstance::GetCustomMaterialPathName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 112 · function

```
const TCHAR * FDatasmithFacadeMaterialInstance::GetCustomMaterialPathName() const
```

AST · строки 112–115

```
114 Возвращает GetDatasmithMaterialInstance()->GetCustomMaterialPathName()
```

<a id="sym-940029"></a>

## FDatasmithFacadeMaterialInstance::SetCustomMaterialPathName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 117 · function

```
void FDatasmithFacadeMaterialInstance::SetCustomMaterialPathName(const TCHAR * InPathName)
```

AST · строки 117–122

```
121 Вызывает GetDatasmithMaterialInstance()->SetCustomMaterialPathName(InPathName)
```

<a id="sym-940030"></a>

## FDatasmithFacadeMaterialInstance::AddColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 124 · function

```
void FDatasmithFacadeMaterialInstance::AddColor(const TCHAR * InPropertyName,unsigned char InR,unsigned char InG,unsigned char InB,unsigned char InA)
```

AST · строки 124–137

```
133 Объявляет — FLinearColor LinearColor(FColor(InR, InG, InB, InA));
136 Вызывает AddColor(InPropertyName, LinearColor.R, LinearColor.G, LinearColor.B, LinearColor.A)
```

<a id="sym-940031"></a>

## FDatasmithFacadeMaterialInstance::AddColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 139 · function

```
void FDatasmithFacadeMaterialInstance::AddColor(const TCHAR * InPropertyName,float InR,float InG,float InB,float InA)
```

AST · строки 139–156

```
147 Объявляет — FLinearColor LinearColor(InR, InG, InB, InA);
150 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(InPropertyName);
151 Вызывает MaterialPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Color)
152 Вызывает MaterialPropertyPtr->SetValue(*LinearColor.ToString())
155 Вызывает GetDatasmithMaterialInstance()->AddProperty(MaterialPropertyPtr)
```

<a id="sym-940032"></a>

## FDatasmithFacadeMaterialInstance::AddTexture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 158 · function

```
void FDatasmithFacadeMaterialInstance::AddTexture(const TCHAR * InPropertyName,const FDatasmithFacadeTexture * InTexture)
```

AST · строки 158–173

```
163 Если (InTexture)
166   Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(InPropertyName);
167   Вызывает MaterialPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Texture)
168   Вызывает MaterialPropertyPtr->SetValue(InTexture->GetName())
171   Вызывает GetDatasmithMaterialInstance()->AddProperty(MaterialPropertyPtr)
```

<a id="sym-940033"></a>

## FDatasmithFacadeMaterialInstance::AddString

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 175 · function

```
void FDatasmithFacadeMaterialInstance::AddString(const TCHAR * InPropertyName,const TCHAR * InPropertyValue)
```

AST · строки 175–190

```
180 Если (!FString(InPropertyValue).IsEmpty())
183   Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(InPropertyName);
184   Вызывает MaterialPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::String)
185   Вызывает MaterialPropertyPtr->SetValue(InPropertyValue)
188   Вызывает GetDatasmithMaterialInstance()->AddProperty(MaterialPropertyPtr)
```

<a id="sym-940034"></a>

## FDatasmithFacadeMaterialInstance::AddFloat

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 192 · function

```
void FDatasmithFacadeMaterialInstance::AddFloat(const TCHAR * InPropertyName,float InPropertyValue)
```

AST · строки 192–204

```
198 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(InPropertyName);
199 Вызывает MaterialPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Float)
200 Вызывает MaterialPropertyPtr->SetValue(*FString::Printf(TEXT("%f"), InPropertyValue))
203 Вызывает GetDatasmithMaterialInstance()->AddProperty(MaterialPropertyPtr)
```

<a id="sym-940035"></a>

## FDatasmithFacadeMaterialInstance::AddBoolean

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 206 · function

```
void FDatasmithFacadeMaterialInstance::AddBoolean(const TCHAR * InPropertyName,bool bInPropertyValue)
```

AST · строки 206–218

```
212 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(InPropertyName);
213 Вызывает MaterialPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Bool)
214 Вызывает MaterialPropertyPtr->SetValue(bInPropertyValue ? TEXT("True") : TEXT("False"))
217 Вызывает GetDatasmithMaterialInstance()->AddProperty(MaterialPropertyPtr)
```

<a id="sym-940036"></a>

## FDatasmithFacadeMaterialInstance::GetPropertiesCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 220 · function

```
int32 FDatasmithFacadeMaterialInstance::GetPropertiesCount() const
```

AST · строки 220–223

```
222 Возвращает GetDatasmithMaterialInstance()->GetPropertiesCount()
```

<a id="sym-940037"></a>

## FDatasmithFacadeMaterialInstance::GetNewProperty

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 225 · function

```
FDatasmithFacadeKeyValueProperty * FDatasmithFacadeMaterialInstance::GetNewProperty(int32 PropertyIndex) const
```

AST · строки 225–237

```
229 Если (const TSharedPtr<IDatasmithKeyValueProperty>& Property = GetDatasmithMaterialInstance()->GetProperty(PropertyIndex))
231   Возвращает new FDatasmithFacadeKeyValueProperty(Property.ToSharedRef())
233 Иначе
235   Возвращает nullptr
```

<a id="sym-940038"></a>

## FDatasmithFacadeMaterialInstance::GetNewPropertyByName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 239 · function

```
FDatasmithFacadeKeyValueProperty * FDatasmithFacadeMaterialInstance::GetNewPropertyByName(const TCHAR * PropertyName) const
```

AST · строки 239–251

```
243 Если (const TSharedPtr<IDatasmithKeyValueProperty>& Property = GetDatasmithMaterialInstance()->GetPropertyByName(PropertyName))
245   Возвращает new FDatasmithFacadeKeyValueProperty(Property.ToSharedRef())
247 Иначе
249   Возвращает nullptr
```

<a id="sym-940039"></a>

## FDatasmithFacadeMaterialInstance::GetDatasmithMaterialInstance

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterial.cpp, строка 253 · function

```
TSharedRef<IDatasmithMaterialInstanceElement> FDatasmithFacadeMaterialInstance::GetDatasmithMaterialInstance() const
```

AST · строки 253–256

```
255 Возвращает StaticCastSharedRef<IDatasmithMaterialInstanceElement>( InternalDatasmithElement )
```

<a id="sym-940040"></a>

## FDatasmithFacadeMaterialID::FDatasmithFacadeMaterialID

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialID.cpp, строка 7 · function

```
FDatasmithFacadeMaterialID::FDatasmithFacadeMaterialID(const TCHAR * MaterialIDName)
```

AST · строки 7–11

```
10 Инициализирует — : FDatasmithFacadeElement(FDatasmithSceneFactory::CreateMaterialId(MaterialIDName))
11 Пустое тело функции.
```

<a id="sym-940041"></a>

## FDatasmithFacadeMaterialID::FDatasmithFacadeMaterialID

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialID.cpp, строка 13 · function

```
FDatasmithFacadeMaterialID::FDatasmithFacadeMaterialID(const TSharedRef<IDatasmithMaterialIDElement> & InMaterialElement)
```

AST · строки 13–17

```
16 Инициализирует — : FDatasmithFacadeElement(InMaterialElement)
17 Пустое тело функции.
```

<a id="sym-940042"></a>

## FDatasmithFacadeMaterialID::SetId

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialID.cpp, строка 19 · function

```
void FDatasmithFacadeMaterialID::SetId(int32 Id)
```

AST · строки 19–24

```
23 Вызывает GetMaterialIDElement()->SetId(Id)
```

<a id="sym-940043"></a>

## FDatasmithFacadeMaterialID::GetId

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialID.cpp, строка 26 · function

```
int32 FDatasmithFacadeMaterialID::GetId() const
```

AST · строки 26–29

```
28 Возвращает GetMaterialIDElement()->GetId()
```

<a id="sym-940044"></a>

## FDatasmithFacadeMaterialID::GetMaterialIDElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialID.cpp, строка 31 · function

```
TSharedRef<IDatasmithMaterialIDElement> FDatasmithFacadeMaterialID::GetMaterialIDElement() const
```

AST · строки 31–34

```
33 Возвращает StaticCastSharedRef<IDatasmithMaterialIDElement>(InternalDatasmithElement)
```

<a id="sym-940045"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetUVOffset

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 7 · function

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetUVOffset(float X,float Y)
```

Границы Ctags · строки 7–10

```
9 Записывает в UVEditParameters.UVOffset значение FVector2D( X, Y )
```

<a id="sym-940046"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetUVOffset

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 12 · function

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetUVOffset(float & OutX,float & OutY) const
```

Границы Ctags · строки 12–16

```
14 Записывает в OutX значение (float)UVEditParameters.UVOffset.X
15 Записывает в OutY значение (float)UVEditParameters.UVOffset.Y
```

<a id="sym-940047"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetUVTiling

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 18 · function

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetUVTiling(float X,float Y)
```

Границы Ctags · строки 18–21

```
20 Записывает в UVEditParameters.UVTiling значение FVector2D( X, Y )
```

<a id="sym-940048"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetUVTiling

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 23 · function

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetUVTiling(float & OutX,float & OutY) const
```

Границы Ctags · строки 23–27

```
25 Записывает в OutX значение (float)UVEditParameters.UVTiling.X
26 Записывает в OutY значение (float)UVEditParameters.UVTiling.Y
```

<a id="sym-940049"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetRotationPivot

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 29 · function

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetRotationPivot(float X,float Y,float Z)
```

Границы Ctags · строки 29–32

```
31 Записывает в UVEditParameters.RotationPivot значение FVector( X, Y, Z )
```

<a id="sym-940050"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetRotationPivot

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 34 · function

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetRotationPivot(float & OutX,float & OutY,float & OutZ) const
```

Границы Ctags · строки 34–39

```
36 Записывает в OutX значение (float)UVEditParameters.RotationPivot.X
37 Записывает в OutY значение (float)UVEditParameters.RotationPivot.Y
38 Записывает в OutZ значение (float)UVEditParameters.RotationPivot.Z
```

<a id="sym-940051"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetRotationAngle

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 41 · function

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetRotationAngle(float Angle)
```

Выполняет присваивание UVEditParameters.RotationAngle из Angle. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 41–44

```
43 Записывает в UVEditParameters.RotationAngle значение Angle
```

<a id="sym-940052"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetRotationAngle

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 46 · function

```
float FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetRotationAngle() const
```

Границы Ctags · строки 46–49

```
48 Возвращает UVEditParameters.RotationAngle
```

<a id="sym-940053"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetChannelIndex

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 51 · function

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetChannelIndex(uint8 ChannelIndex)
```

Выполняет присваивание UVEditParameters.ChannelIndex из ChannelIndex. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 51–54

```
53 Записывает в UVEditParameters.ChannelIndex значение ChannelIndex
```

<a id="sym-940054"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetChannelIndex

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 56 · function

```
uint8 FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetChannelIndex() const
```

Границы Ctags · строки 56–59

```
58 Возвращает UVEditParameters.ChannelIndex
```

<a id="sym-940055"></a>

## FDatasmithFacadeMaterialsUtils::FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetIsUsingRealWorldScale

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 61 · function

```
void FDatasmithFacadeMaterialsUtils::FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetIsUsingRealWorldScale(bool bIsUsingRealWorldScale)
```

Выполняет присваивание UVEditParameters.bIsUsingRealWorldScale из bIsUsingRealWorldScale. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 61–64

```
63 Записывает в UVEditParameters.bIsUsingRealWorldScale значение bIsUsingRealWorldScale
```

<a id="sym-940056"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetIsUsingRealWorldScale

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 66 · function

```
bool FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetIsUsingRealWorldScale() const
```

Границы Ctags · строки 66–69

```
68 Возвращает UVEditParameters.bIsUsingRealWorldScale
```

<a id="sym-940057"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetMirrorU

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 71 · function

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetMirrorU(bool bMirrorU)
```

Выполняет присваивание UVEditParameters.bMirrorU из bMirrorU. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 71–74

```
73 Записывает в UVEditParameters.bMirrorU значение bMirrorU
```

<a id="sym-940058"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetMirrorU

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 76 · function

```
bool FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetMirrorU() const
```

Границы Ctags · строки 76–79

```
78 Возвращает UVEditParameters.bMirrorU
```

<a id="sym-940059"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetMirrorV

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 81 · function

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetMirrorV(bool bMirrorV)
```

Выполняет присваивание UVEditParameters.bMirrorV из bMirrorV. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 81–84

```
83 Записывает в UVEditParameters.bMirrorV значение bMirrorV
```

<a id="sym-940060"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetMirrorV

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 86 · function

```
bool FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetMirrorV() const
```

Границы Ctags · строки 86–89

```
88 Возвращает UVEditParameters.bMirrorV
```

<a id="sym-940061"></a>

## FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 91 · function

```
void FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetColor(float R,float G,float B,float A)
```

Границы Ctags · строки 91–94

```
93 Записывает в Color значение FLinearColor( R, G, B, A )
```

<a id="sym-940062"></a>

## FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetColorsRGB

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 96 · function

```
void FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetColorsRGB(uint8 R,uint8 G,uint8 B,uint8 A)
```

Границы Ctags · строки 96–99

```
98 Записывает в Color значение FLinearColor::FromSRGBColor( FColor( R, G, B, A ) )
```

<a id="sym-940063"></a>

## FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetScalar

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 101 · function

```
void FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetScalar(float Value)
```

Выполняет присваивание Scalar из Value. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 101–104

```
103 Записывает в Scalar значение Value
```

<a id="sym-940064"></a>

## FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetTextureMode

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 106 · function

```
void FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetTextureMode(FDatasmithFacadeTexture::ETextureMode InTextureMode)
```

Выполняет присваивание TextureMode из InTextureMode. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 106–109

```
108 Записывает в TextureMode значение InTextureMode
```

<a id="sym-940065"></a>

## FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetExpression

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 111 · function

```
void FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetExpression(const FDatasmithFacadeMaterialExpression & InExpression)
```

Выполняет присваивание Expression из InExpression. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 111–114

```
113 Записывает в Expression значение InExpression
```

<a id="sym-940066"></a>

## FDatasmithFacadeMaterialsUtils::CreateNewFacadeTextureExpression

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 117 · function

```
FDatasmithFacadeMaterialExpressionTexture * FDatasmithFacadeMaterialsUtils::CreateNewFacadeTextureExpression(FDatasmithFacadeUEPbrMaterial & MaterialElement,const TCHAR * ParameterName,const TCHAR * TextureMapPath,const FUVEditParameters & UVParameters)
```

AST · строки 117–128

```
119 Объявляет — TSharedRef<IDatasmithUEPbrMaterialElement> MaterialElementRef = StaticCastSharedRef<IDatasmithUEPbrMaterialElement>( MaterialElement.GetDatasmithBaseMaterial() );
120 Объявляет — IDatasmithMaterialExpressionTexture* Expression = DatasmithMaterialsUtils::CreateTextureExpression( MaterialElementRef, ParameterName, TextureMapPath, UVParameters.UVEditParameters );
122 Если ( Expression )
124   Возвращает new FDatasmithFacadeMaterialExpressionTexture( Expression, MaterialElementRef )
127 Возвращает nullptr
```

<a id="sym-940067"></a>

## FDatasmithFacadeMaterialsUtils::CreateNewFacadeWeightedMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 130 · function

```
FDatasmithFacadeMaterialExpression * FDatasmithFacadeMaterialsUtils::CreateNewFacadeWeightedMaterialExpression(FDatasmithFacadeUEPbrMaterial & MaterialElement,const TCHAR * ParameterName,FWeightedMaterialExpressionParameters & WeightedExpressionParameter)
```

AST · строки 130–146

```
132 Объявляет — TSharedRef<IDatasmithUEPbrMaterialElement> MaterialElementRef = StaticCastSharedRef<IDatasmithUEPbrMaterialElement>( MaterialElement.GetDatasmithBaseMaterial() );
133 Объявляет — TOptional<FLinearColor>& ColorParam = WeightedExpressionParameter.Color;
134 Объявляет — TOptional<float>& ScalarParam = WeightedExpressionParameter.Scalar;
135 Объявляет — IDatasmithMaterialExpression* Expression = WeightedExpressionParameter.Expression.GetMaterialExpression();
136 Объявляет — float& Weight = WeightedExpressionParameter.Weight;
137 Объявляет — EDatasmithTextureMode TextureMode = static_cast<EDatasmithTextureMode>( WeightedExpressionParameter.TextureMode );
139 Объявляет — IDatasmithMaterialExpression* ResultExpression = DatasmithMaterialsUtils::CreateWeightedMaterialExpression( MaterialElementRef, ParameterName, ColorParam, ScalarParam, Expression, Weight, TextureMode );
140 Если ( ResultExpression )
142   Возвращает new FDatasmithFacadeMaterialExpression( ResultExpression, MaterialElementRef )
145 Возвращает nullptr
```

<a id="sym-940068"></a>

## FDatasmithFacadeMaterialsUtils::CreateSimpleTextureElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMaterialsUtils.cpp, строка 148 · function

```
FDatasmithFacadeTexture * FDatasmithFacadeMaterialsUtils::CreateSimpleTextureElement(const TCHAR * InTextureFilePath,FDatasmithFacadeTexture::ETextureMode InTextureMode)
```

AST · строки 148–181

```
150 Если (!FString( InTextureFilePath ).IsEmpty())
154   Ветка препроцессора — #if PLATFORM_WINDOWS
155     Объявляет — const FString ConvertedFilePath = FDatasmithUtils::SanitizeObjectName( FString( InTextureFilePath ).ToLower() );
156     Ветка препроцессора — #else
157       Объявляет — const FString ConvertedFilePath = FDatasmithUtils::SanitizeObjectName( FString( InTextureFilePath ) );
161   Объявляет — const FString HashedFilePath = FMD5::HashAnsiString( *ConvertedFilePath );
163   Объявляет — FString TextureName = FString::Printf( TEXT( "%ls_%d" ), *HashedFilePath, int( InTextureMode ) );
166   Объявляет — TSharedRef<IDatasmithTextureElement> TexturePtr = FDatasmithSceneFactory::CreateTexture( *TextureName );
169   Вызывает TexturePtr->SetLabel( *FPaths::GetBaseFilename( InTextureFilePath ) )
172   Вызывает TexturePtr->SetTextureMode( static_cast<EDatasmithTextureMode>( InTextureMode ) )
175   Вызывает TexturePtr->SetFile( InTextureFilePath )
177   Возвращает new FDatasmithFacadeTexture( TexturePtr )
180 Возвращает nullptr
```

<a id="sym-940069"></a>

## FDatasmithFacadeMesh::CalculateHash

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMesh.cpp, строка 12 · function

```
void FDatasmithFacadeMesh::CalculateHash(TCHAR OutBuffer[33],size_t BufferSize) const
```

AST · строки 12–16

```
14 Объявляет — FString HashString = LexToString(GetDatasmithMesh().CalculateHash());
15 Вызывает FCString::Strncpy(OutBuffer, *HashString, BufferSize)
```

<a id="sym-940070"></a>

## FDatasmithFacadeMesh::SetVertex

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMesh.cpp, строка 18 · function

```
void FDatasmithFacadeMesh::SetVertex(int32 Index,float X,float Y,float Z)
```

AST · строки 18–22

```
20 Объявляет — FVector3f Position(FDatasmithFacadeElement::ConvertPosition(X, Y, Z));
21 Вызывает GetDatasmithMesh().SetVertex(Index, Position.X, Position.Y, Position.Z)
```

<a id="sym-940071"></a>

## FDatasmithFacadeMesh::GetVertex

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMesh.cpp, строка 24 · function

```
void FDatasmithFacadeMesh::GetVertex(int32 Index,float & OutX,float & OutY,float & OutZ) const
```

AST · строки 24–30

```
26 Объявляет — FVector3f Position = FDatasmithFacadeElement::ConvertBackPosition(GetDatasmithMesh().GetVertex(Index));
27 Записывает в OutX значение Position.X
28 Записывает в OutY значение Position.Y
29 Записывает в OutZ значение Position.Z
```

<a id="sym-940072"></a>

## FDatasmithFacadeMesh::SetNormal

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMesh.cpp, строка 32 · function

```
void FDatasmithFacadeMesh::SetNormal(int32 Index,float X,float Y,float Z)
```

AST · строки 32–36

```
34 Объявляет — FVector3f Normal(FDatasmithFacadeElement::ConvertDirection(X, Y, Z));
35 Вызывает GetDatasmithMesh().SetNormal(Index, Normal.X, Normal.Y, Normal.Z)
```

<a id="sym-940073"></a>

## FDatasmithFacadeMesh::GetNormal

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMesh.cpp, строка 38 · function

```
void FDatasmithFacadeMesh::GetNormal(int32 Index,float & OutX,float & OutY,float & OutZ) const
```

AST · строки 38–44

```
40 Объявляет — FVector3f Normal(FDatasmithFacadeElement::ConvertBackDirection(GetDatasmithMesh().GetNormal(Index)));
41 Записывает в OutX значение Normal.X
42 Записывает в OutY значение Normal.Y
43 Записывает в OutZ значение Normal.Z
```

<a id="sym-940074"></a>

## FDatasmithFacadeMeshElement::FDatasmithFacadeMeshElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMesh.cpp, строка 46 · function

```
FDatasmithFacadeMeshElement::FDatasmithFacadeMeshElement(const TCHAR * InElementName)
```

AST · строки 46–50

```
49 Инициализирует — : FDatasmithFacadeElement(FDatasmithSceneFactory::CreateMesh(InElementName))
50 Пустое тело функции.
```

<a id="sym-940075"></a>

## FDatasmithFacadeMeshElement::FDatasmithFacadeMeshElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMesh.cpp, строка 52 · function

```
FDatasmithFacadeMeshElement::FDatasmithFacadeMeshElement(const TSharedRef<IDatasmithMeshElement> & InMeshElement)
```

AST · строки 52–56

```
55 Инициализирует — : FDatasmithFacadeElement(InMeshElement)
56 Пустое тело функции.
```

<a id="sym-940076"></a>

## FDatasmithFacadeMeshElement::GetFileHash

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMesh.cpp, строка 58 · function

```
void FDatasmithFacadeMeshElement::GetFileHash(TCHAR OutBuffer[33],size_t BufferSize) const
```

AST · строки 58–62

```
60 Объявляет — FString HashString = LexToString(GetDatasmithMeshElement()->GetFileHash());
61 Вызывает FCString::Strncpy(OutBuffer, *HashString, BufferSize)
```

<a id="sym-940077"></a>

## FDatasmithFacadeMeshElement::SetFileHash

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMesh.cpp, строка 64 · function

```
void FDatasmithFacadeMeshElement::SetFileHash(const TCHAR * Hash)
```

AST · строки 64–70

```
66 Объявляет — FMD5Hash Md5Hash;
67 Вызывает LexFromString(Md5Hash, Hash)
69 Вызывает GetDatasmithMeshElement()->SetFileHash(Md5Hash)
```

<a id="sym-940078"></a>

## FDatasmithFacadeMeshElement::GetMaterialSlotAt

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMesh.cpp, строка 72 · function

```
FDatasmithFacadeMaterialID * FDatasmithFacadeMeshElement::GetMaterialSlotAt(int32 Index)
```

AST · строки 72–76

```
74 Объявляет — TSharedPtr<IDatasmithMaterialIDElement> MaterialID = GetDatasmithMeshElement()->GetMaterialSlotAt(Index);
75 Возвращает MaterialID.IsValid() ? new FDatasmithFacadeMaterialID(MaterialID.ToSharedRef()) : nullptr
```

<a id="sym-940079"></a>

## FDatasmithFacadeMetaData::FDatasmithFacadeMetaData

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 8 · function

```
FDatasmithFacadeMetaData::FDatasmithFacadeMetaData(const TCHAR * InElementName)
```

AST · строки 8–13

```
11 Инициализирует — : FDatasmithFacadeElement(FDatasmithSceneFactory::CreateMetaData(InElementName))
12 Пустое тело функции.
```

<a id="sym-940080"></a>

## FDatasmithFacadeMetaData::FDatasmithFacadeMetaData

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 15 · function

```
FDatasmithFacadeMetaData::FDatasmithFacadeMetaData(const TSharedRef<IDatasmithMetaDataElement> & InMetaDataElement)
```

AST · строки 15–20

```
18 Инициализирует — : FDatasmithFacadeElement(InMetaDataElement)
19 Пустое тело функции.
```

<a id="sym-940081"></a>

## FDatasmithFacadeMetaData::AddPropertyBoolean

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 22 · function

```
void FDatasmithFacadeMetaData::AddPropertyBoolean(const TCHAR * InPropertyName,bool bInPropertyValue)
```

AST · строки 22–34

```
28 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MetadataPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(InPropertyName);
29 Вызывает MetadataPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Bool)
30 Вызывает MetadataPropertyPtr->SetValue(bInPropertyValue ? TEXT("True") : TEXT("False"))
33 Вызывает GetDatasmithMetaDataElement()->AddProperty(MetadataPropertyPtr)
```

<a id="sym-940082"></a>

## FDatasmithFacadeMetaData::AddPropertyColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 36 · function

```
void FDatasmithFacadeMetaData::AddPropertyColor(const TCHAR * InPropertyName,uint8 InR,uint8 InG,uint8 InB,uint8 InA)
```

AST · строки 36–55

```
45 Объявляет — FColor Color(InR, InG, InB, InA);
46 Объявляет — FLinearColor LinearColor(Color);
49 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MetadataPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(InPropertyName);
50 Вызывает MetadataPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Color)
51 Вызывает MetadataPropertyPtr->SetValue(*LinearColor.ToString())
54 Вызывает GetDatasmithMetaDataElement()->AddProperty(MetadataPropertyPtr)
```

<a id="sym-940083"></a>

## FDatasmithFacadeMetaData::AddPropertyFloat

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 57 · function

```
void FDatasmithFacadeMetaData::AddPropertyFloat(const TCHAR * InPropertyName,float InPropertyValue)
```

AST · строки 57–69

```
63 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MetadataPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(InPropertyName);
64 Вызывает MetadataPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Float)
65 Вызывает MetadataPropertyPtr->SetValue(*FString::Printf(TEXT("%f"), InPropertyValue))
68 Вызывает GetDatasmithMetaDataElement()->AddProperty(MetadataPropertyPtr)
```

<a id="sym-940084"></a>

## FDatasmithFacadeMetaData::AddPropertyString

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 71 · function

```
void FDatasmithFacadeMetaData::AddPropertyString(const TCHAR * InPropertyName,const TCHAR * InPropertyValue)
```

AST · строки 71–83

```
77 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MetadataPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(InPropertyName);
78 Вызывает MetadataPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::String)
79 Вызывает MetadataPropertyPtr->SetValue(InPropertyValue)
82 Вызывает GetDatasmithMetaDataElement()->AddProperty(MetadataPropertyPtr)
```

<a id="sym-940085"></a>

## FDatasmithFacadeMetaData::AddPropertyTexture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 85 · function

```
void FDatasmithFacadeMetaData::AddPropertyTexture(const TCHAR * InPropertyName,const TCHAR * InTextureFilePath)
```

AST · строки 85–97

```
91 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MetadataPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(InPropertyName);
92 Вызывает MetadataPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Texture)
93 Вызывает MetadataPropertyPtr->SetValue(InTextureFilePath)
96 Вызывает GetDatasmithMetaDataElement()->AddProperty(MetadataPropertyPtr)
```

<a id="sym-940086"></a>

## FDatasmithFacadeMetaData::AddPropertyVector

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 99 · function

```
void FDatasmithFacadeMetaData::AddPropertyVector(const TCHAR * InPropertyName,const TCHAR * InPropertyValue)
```

AST · строки 99–111

```
105 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MetadataPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(InPropertyName);
106 Вызывает MetadataPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Vector)
107 Вызывает MetadataPropertyPtr->SetValue(InPropertyValue)
110 Вызывает GetDatasmithMetaDataElement()->AddProperty(MetadataPropertyPtr)
```

<a id="sym-940087"></a>

## FDatasmithFacadeMetaData::AddProperty

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 113 · function

```
void FDatasmithFacadeMetaData::AddProperty(const FDatasmithFacadeKeyValueProperty * InProperty)
```

AST · строки 113–121

```
117 Если (InProperty)
119   Вызывает GetDatasmithMetaDataElement()->AddProperty(InProperty->GetDatasmithKeyValueProperty())
```

<a id="sym-940088"></a>

## FDatasmithFacadeMetaData::GetPropertiesCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 123 · function

```
int32 FDatasmithFacadeMetaData::GetPropertiesCount() const
```

AST · строки 123–126

```
125 Возвращает GetDatasmithMetaDataElement()->GetPropertiesCount()
```

<a id="sym-940089"></a>

## FDatasmithFacadeMetaData::GetNewProperty

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 128 · function

```
FDatasmithFacadeKeyValueProperty * FDatasmithFacadeMetaData::GetNewProperty(int32 PropertyIndex) const
```

AST · строки 128–138

```
132 Если (const TSharedPtr<IDatasmithKeyValueProperty>& Property = GetDatasmithMetaDataElement()->GetProperty(PropertyIndex))
134   Возвращает new FDatasmithFacadeKeyValueProperty(Property.ToSharedRef())
137 Возвращает nullptr
```

<a id="sym-940090"></a>

## FDatasmithFacadeMetaData::SetAssociatedElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 140 · function

```
void FDatasmithFacadeMetaData::SetAssociatedElement(const FDatasmithFacadeElement * Element)
```

AST · строки 140–153

```
144 Объявляет — TSharedRef<IDatasmithMetaDataElement> MetaDataElement = GetDatasmithMetaDataElement();
145 Если (Element)
147   Вызывает MetaDataElement->SetAssociatedElement(Element->GetDatasmithElement())
149 Иначе
151   Вызывает MetaDataElement->SetAssociatedElement(TSharedPtr<IDatasmithElement>())
```

<a id="sym-940091"></a>

## FDatasmithFacadeMetaData::RemoveProperty

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 155 · function

```
void FDatasmithFacadeMetaData::RemoveProperty(const FDatasmithFacadeKeyValueProperty * Property)
```

AST · строки 155–163

```
159 Если (Property)
161   Вызывает GetDatasmithMetaDataElement()->RemoveProperty( Property->GetDatasmithKeyValueProperty() )
```

<a id="sym-940092"></a>

## FDatasmithFacadeMetaData::GetDatasmithMetaDataElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeMetaData.cpp, строка 165 · function

```
TSharedRef<IDatasmithMetaDataElement> FDatasmithFacadeMetaData::GetDatasmithMetaDataElement() const
```

AST · строки 165–168

```
167 Возвращает StaticCastSharedRef<IDatasmithMetaDataElement>(GetDatasmithElement())
```

<a id="sym-940093"></a>

## FDatasmithFacadeScene::FDatasmithFacadeScene

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 24 · function

```
FDatasmithFacadeScene::FDatasmithFacadeScene(const TCHAR * InApplicationHostName,const TCHAR * InApplicationVendorName,const TCHAR * InApplicationProductName,const TCHAR * InApplicationProductVersion)
```

AST · строки 24–44

```
29 Инициализирует — : SceneRef(FDatasmithSceneFactory::CreateScene(TEXT(""))), SceneExporterRef(MakeShared<FDatasmithSceneExporter>())
34 Вызывает SceneRef->SetHost(InApplicationHostName)
37 Вызывает SceneRef->SetVendor(InApplicationVendorName)
40 Вызывает SceneRef->SetProductName(InApplicationProductName)
43 Вызывает SceneRef->SetProductVersion(InApplicationProductVersion)
```

<a id="sym-940094"></a>

## FDatasmithFacadeScene::AddActor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 46 · function

```
void FDatasmithFacadeScene::AddActor(FDatasmithFacadeActor * InActorPtr)
```

AST · строки 46–54

```
50 Если (InActorPtr)
52   Вызывает SceneRef->AddActor(InActorPtr->GetDatasmithActorElement())
```

<a id="sym-940095"></a>

## FDatasmithFacadeScene::GetActorsCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 56 · function

```
int32 FDatasmithFacadeScene::GetActorsCount() const
```

Возвращает результат SceneRef->GetActorsCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает SceneRef->GetActorsCount()
```

<a id="sym-940096"></a>

## FDatasmithFacadeScene::GetNewActor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 61 · function

```
FDatasmithFacadeActor * FDatasmithFacadeScene::GetNewActor(int32 ActorIndex)
```

AST · строки 61–71

```
65 Если (TSharedPtr<IDatasmithActorElement> ActorElement = SceneRef->GetActor(ActorIndex))
67   Возвращает FDatasmithFacadeActor::GetNewFacadeActorFromSharedPtr(ActorElement)
70 Возвращает nullptr
```

<a id="sym-940097"></a>

## FDatasmithFacadeScene::RemoveActor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 73 · function

```
void FDatasmithFacadeScene::RemoveActor(FDatasmithFacadeActor * InActorPtr,EActorRemovalRule RemovalRule)
```

AST · строки 73–79

```
78 Вызывает SceneRef->RemoveActor(InActorPtr->GetDatasmithActorElement(), static_cast<EDatasmithActorRemovalRule>( RemovalRule ))
```

<a id="sym-940098"></a>

## FDatasmithFacadeScene::AddMaterial

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 81 · function

```
void FDatasmithFacadeScene::AddMaterial(FDatasmithFacadeBaseMaterial * InMaterialPtr)
```

AST · строки 81–89

```
85 Если (InMaterialPtr)
87   Вызывает SceneRef->AddMaterial(InMaterialPtr->GetDatasmithBaseMaterial())
```

<a id="sym-940099"></a>

## FDatasmithFacadeScene::GetMaterialsCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 91 · function

```
int32 FDatasmithFacadeScene::GetMaterialsCount() const
```

Возвращает результат SceneRef->GetMaterialsCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает SceneRef->GetMaterialsCount()
```

<a id="sym-940100"></a>

## FDatasmithFacadeScene::GetNewMaterial

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 96 · function

```
FDatasmithFacadeBaseMaterial * FDatasmithFacadeScene::GetNewMaterial(int32 MaterialIndex)
```

AST · строки 96–106

```
100 Если (TSharedPtr<IDatasmithBaseMaterialElement> ActorElement = SceneRef->GetMaterial( MaterialIndex ))
102   Возвращает FDatasmithFacadeBaseMaterial::GetNewFacadeBaseMaterialFromSharedPtr( ActorElement )
105 Возвращает nullptr
```

<a id="sym-940101"></a>

## FDatasmithFacadeScene::RemoveMaterial

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 108 · function

```
void FDatasmithFacadeScene::RemoveMaterial(FDatasmithFacadeBaseMaterial * InMaterialPtr)
```

AST · строки 108–116

```
112 Если (InMaterialPtr)
114   Вызывает SceneRef->RemoveMaterial( InMaterialPtr->GetDatasmithBaseMaterial() )
```

<a id="sym-940102"></a>

## FDatasmithFacadeScene::ExportDatasmithMesh

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 118 · function

```
FDatasmithFacadeMeshElement * FDatasmithFacadeScene::ExportDatasmithMesh(FDatasmithFacadeMesh * Mesh,FDatasmithFacadeMesh * CollisionMesh)
```

AST · строки 118–133

```
123 Объявляет — TSharedPtr<IDatasmithMeshElement> ExportedMeshElement;
124 Объявляет — FString AssetOutputPath = SceneExporterRef->GetAssetsOutputPath();
126 Если (Mesh && !AssetOutputPath.IsEmpty())
128   Объявляет — FDatasmithMesh& MeshRef = Mesh->GetDatasmithMesh();
129   Объявляет — FDatasmithMesh* CollitionMeshPtr = CollisionMesh ? &CollisionMesh->GetDatasmithMesh() : nullptr;
130   Записывает в ExportedMeshElement значение FDatasmithMeshExporter().ExportToUObject( *AssetOutputPath, Mesh->GetName(), MeshRef, CollitionMeshPtr, FDatasmithExportOptions::LightmapUV )
132 Возвращает ExportedMeshElement.IsValid() ? new FDatasmithFacadeMeshElement(ExportedMeshElement.ToSharedRef()) : nullptr
```

<a id="sym-940103"></a>

## FDatasmithFacadeScene::ExportDatasmithMesh

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 135 · function

```
bool FDatasmithFacadeScene::ExportDatasmithMesh(FDatasmithFacadeMeshElement * MeshElement,FDatasmithFacadeMesh * Mesh,FDatasmithFacadeMesh * CollisionMesh)
```

AST · строки 135–152

```
141 Объявляет — TSharedPtr<IDatasmithMeshElement> ExportedMeshElement;
142 Объявляет — FString AssetOutputPath = SceneExporterRef->GetAssetsOutputPath();
144 Если (MeshElement && Mesh && !AssetOutputPath.IsEmpty())
146   Объявляет — TSharedPtr<IDatasmithMeshElement> MeshElementSharedPtr = MeshElement->GetDatasmithMeshElement();
147   Объявляет — FDatasmithMesh& MeshRef = Mesh->GetDatasmithMesh();
148   Объявляет — FDatasmithMesh* CollitionMeshPtr = CollisionMesh ? &CollisionMesh->GetDatasmithMesh() : nullptr;
149   Возвращает FDatasmithMeshExporter().ExportToUObject(MeshElementSharedPtr, *AssetOutputPath, MeshRef, CollitionMeshPtr, FDatasmithExportOptions::LightmapUV)
151 Возвращает false
```

<a id="sym-940104"></a>

## FDatasmithFacadeScene::AddMesh

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 154 · function

```
void FDatasmithFacadeScene::AddMesh(FDatasmithFacadeMeshElement * InMeshPtr)
```

AST · строки 154–162

```
158 Если (InMeshPtr)
160   Вызывает SceneRef->AddMesh(InMeshPtr->GetDatasmithMeshElement())
```

<a id="sym-940105"></a>

## FDatasmithFacadeScene::GetNewMesh

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 164 · function

```
FDatasmithFacadeMeshElement * FDatasmithFacadeScene::GetNewMesh(int32 MeshIndex)
```

AST · строки 164–174

```
168 Если (const TSharedPtr<IDatasmithMeshElement> DSMesh = SceneRef->GetMesh(MeshIndex))
170   Возвращает new FDatasmithFacadeMeshElement(DSMesh.ToSharedRef())
173 Возвращает nullptr
```

<a id="sym-940106"></a>

## FDatasmithFacadeScene::RemoveMesh

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 176 · function

```
void FDatasmithFacadeScene::RemoveMesh(FDatasmithFacadeMeshElement * InMeshElementPtr)
```

AST · строки 176–184

```
180 Если (InMeshElementPtr)
182   Вызывает SceneRef->RemoveMesh(InMeshElementPtr->GetDatasmithMeshElement())
```

<a id="sym-940107"></a>

## FDatasmithFacadeScene::AddTexture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 186 · function

```
void FDatasmithFacadeScene::AddTexture(FDatasmithFacadeTexture * InTexturePtr)
```

AST · строки 186–202

```
190 Если (InTexturePtr)
193   Объявляет — TSharedRef<IDatasmithTextureElement> TextureElement = InTexturePtr->GetDatasmithTextureElement();
195   Объявляет — FMD5Hash FileHash = FMD5Hash::HashFile(TextureElement->GetFile());
196   Вызывает TextureElement->SetFileHash(FileHash)
198   Вызывает TextureElement->CalculateElementHash(true)
200   Вызывает SceneRef->AddTexture(TextureElement)
```

<a id="sym-940108"></a>

## FDatasmithFacadeScene::GetTexturesCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 204 · function

```
int32 FDatasmithFacadeScene::GetTexturesCount() const
```

Возвращает результат SceneRef->GetTexturesCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает SceneRef->GetTexturesCount()
```

<a id="sym-940109"></a>

## FDatasmithFacadeScene::GetNewTexture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 209 · function

```
FDatasmithFacadeTexture * FDatasmithFacadeScene::GetNewTexture(int32 TextureIndex)
```

AST · строки 209–219

```
213 Если (TSharedPtr<IDatasmithTextureElement> TextureElement = SceneRef->GetTexture(TextureIndex))
215   Возвращает new FDatasmithFacadeTexture(TextureElement.ToSharedRef())
218 Возвращает nullptr
```

<a id="sym-940110"></a>

## FDatasmithFacadeScene::RemoveTexture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 221 · function

```
void FDatasmithFacadeScene::RemoveTexture(FDatasmithFacadeTexture * InTexturePtr)
```

AST · строки 221–226

```
225 Вызывает SceneRef->RemoveTexture(InTexturePtr->GetDatasmithTextureElement())
```

<a id="sym-940111"></a>

## FDatasmithFacadeScene::AddLevelSequence

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 228 · function

```
void FDatasmithFacadeScene::AddLevelSequence(FDatasmithFacadeLevelSequence * InLevelSequence)
```

AST · строки 228–236

```
232 Если (InLevelSequence)
234   Вызывает SceneRef->AddLevelSequence(InLevelSequence->GetDatasmithLevelSequence())
```

<a id="sym-940112"></a>

## FDatasmithFacadeScene::GetLevelSequencesCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 238 · function

```
int32 FDatasmithFacadeScene::GetLevelSequencesCount() const
```

Возвращает результат SceneRef->GetLevelSequencesCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает SceneRef->GetLevelSequencesCount()
```

<a id="sym-940113"></a>

## FDatasmithFacadeScene::GetNewLevelSequence

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 243 · function

```
FDatasmithFacadeLevelSequence * FDatasmithFacadeScene::GetNewLevelSequence(int32 LevelSequenceIndex)
```

AST · строки 243–253

```
247 Если (TSharedPtr<IDatasmithLevelSequenceElement> LevelSequenceElement = SceneRef->GetLevelSequence(LevelSequenceIndex))
249   Возвращает new FDatasmithFacadeLevelSequence(LevelSequenceElement.ToSharedRef())
252 Возвращает nullptr
```

<a id="sym-940114"></a>

## FDatasmithFacadeScene::RemoveLevelSequence

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 255 · function

```
void FDatasmithFacadeScene::RemoveLevelSequence(FDatasmithFacadeLevelSequence * InLevelSequence)
```

AST · строки 255–260

```
259 Вызывает SceneRef->RemoveLevelSequence(InLevelSequence->GetDatasmithLevelSequence())
```

<a id="sym-940115"></a>

## FDatasmithFacadeScene::AddLevelVariantSets

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 262 · function

```
void FDatasmithFacadeScene::AddLevelVariantSets(FDatasmithFacadeLevelVariantSets * InLevelVariantSetsPtr)
```

AST · строки 262–270

```
266 Если (InLevelVariantSetsPtr)
268   Вызывает SceneRef->AddLevelVariantSets(InLevelVariantSetsPtr->GetDatasmithLevelVariantSets())
```

<a id="sym-940116"></a>

## FDatasmithFacadeScene::GetLevelVariantSetsCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 272 · function

```
int32 FDatasmithFacadeScene::GetLevelVariantSetsCount() const
```

Возвращает результат SceneRef->GetLevelVariantSetsCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает SceneRef->GetLevelVariantSetsCount()
```

<a id="sym-940117"></a>

## FDatasmithFacadeScene::GetNewLevelVariantSets

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 277 · function

```
FDatasmithFacadeLevelVariantSets * FDatasmithFacadeScene::GetNewLevelVariantSets(int32 LevelVariantSetsIndex)
```

AST · строки 277–287

```
281 Если (TSharedPtr<IDatasmithLevelVariantSetsElement> LevelVariantSetsElement = SceneRef->GetLevelVariantSets(LevelVariantSetsIndex))
283   Возвращает new FDatasmithFacadeLevelVariantSets(LevelVariantSetsElement.ToSharedRef())
286 Возвращает nullptr
```

<a id="sym-940118"></a>

## FDatasmithFacadeScene::RemoveLevelVariantSets

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 289 · function

```
void FDatasmithFacadeScene::RemoveLevelVariantSets(FDatasmithFacadeLevelVariantSets * InLevelVariantSetsPtr)
```

AST · строки 289–294

```
293 Вызывает SceneRef->RemoveLevelVariantSets(InLevelVariantSetsPtr->GetDatasmithLevelVariantSets())
```

<a id="sym-940119"></a>

## FDatasmithFacadeScene::AddMetaData

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 296 · function

```
void FDatasmithFacadeScene::AddMetaData(FDatasmithFacadeMetaData * InMetaData)
```

AST · строки 296–304

```
300 Если (InMetaData)
302   Вызывает SceneRef->AddMetaData(InMetaData->GetDatasmithMetaDataElement())
```

<a id="sym-940120"></a>

## FDatasmithFacadeScene::GetMetaDataCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 306 · function

```
int32 FDatasmithFacadeScene::GetMetaDataCount() const
```

Возвращает результат SceneRef->GetMetaDataCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает SceneRef->GetMetaDataCount()
```

<a id="sym-940121"></a>

## FDatasmithFacadeScene::GetNewMetaData

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 311 · function

```
FDatasmithFacadeMetaData * FDatasmithFacadeScene::GetNewMetaData(int32 MetaDataIndex)
```

AST · строки 311–321

```
315 Если (TSharedPtr<IDatasmithMetaDataElement> MetaDataElement = SceneRef->GetMetaData(MetaDataIndex))
317   Возвращает new FDatasmithFacadeMetaData(MetaDataElement.ToSharedRef())
320 Возвращает nullptr
```

<a id="sym-940122"></a>

## FDatasmithFacadeScene::GetNewMetaData

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 323 · function

```
FDatasmithFacadeMetaData * FDatasmithFacadeScene::GetNewMetaData(FDatasmithFacadeElement * Element)
```

AST · строки 323–336

```
327 Если (Element)
329   Если (TSharedPtr<IDatasmithMetaDataElement> MetaDataElement = SceneRef->GetMetaData(Element->GetDatasmithElement()))
331     Возвращает new FDatasmithFacadeMetaData(MetaDataElement.ToSharedRef())
335 Возвращает nullptr
```

<a id="sym-940123"></a>

## FDatasmithFacadeScene::RemoveMetaData

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 338 · function

```
void FDatasmithFacadeScene::RemoveMetaData(FDatasmithFacadeMetaData * InMetaDataPtr)
```

AST · строки 338–343

```
342 Вызывает SceneRef->RemoveMetaData(InMetaDataPtr->GetDatasmithMetaDataElement())
```

<a id="sym-940124"></a>

## ResetBuiltFacadeElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 347 · function

```
void ResetBuiltFacadeElement(TSharedRef<IDatasmithScene> & SceneRef)
```

AST · строки 347–445

```
349 Объявляет — TArray<TSharedPtr<IDatasmithMeshElement>> MeshesArray;
350 Объявляет — TArray<TSharedPtr<IDatasmithBaseMaterialElement>> MaterialArray;
351 Объявляет — TArray<TSharedPtr<IDatasmithTextureElement>> TextureArray;
352 Объявляет — TArray<TSharedPtr<IDatasmithMetaDataElement>> MetaDataArray;
353 Объявляет — TArray<TSharedPtr<IDatasmithActorElement>> ActorArray;
354 Объявляет — TArray<TSharedPtr<IDatasmithLevelSequenceElement>> LevelSequences;
355 Объявляет — TArray<TSharedPtr<IDatasmithLevelVariantSetsElement>> LevelVariantSets;
357 Объявляет — const int32 MeshCount = SceneRef->GetMeshesCount();
358 Объявляет — const int32 MaterialCount = SceneRef->GetMaterialsCount();
359 Объявляет — const int32 TextureCount = SceneRef->GetTexturesCount();
360 Объявляет — const int32 MetaDataCount = SceneRef->GetMetaDataCount();
361 Объявляет — const int32 ActorCount = SceneRef->GetActorsCount();
362 Объявляет — const int32 LevelSequencesCount = SceneRef->GetLevelSequencesCount();
363 Объявляет — const int32 LevelVariantSetsCount = SceneRef->GetLevelVariantSetsCount();
365 Вызывает MeshesArray.Reserve( MeshCount )
366 Вызывает MaterialArray.Reserve( MaterialCount )
367 Вызывает TextureArray.Reserve( TextureCount )
368 Вызывает MetaDataArray.Reserve( MetaDataCount )
369 Вызывает ActorArray.Reserve( ActorCount )
370 Вызывает LevelSequences.Reserve( LevelSequencesCount )
371 Вызывает LevelVariantSets.Reserve( LevelVariantSetsCount )
374 Цикл — for ( int32 MeshIndex = 0; MeshIndex < MeshCount; ++MeshIndex )
376   Вызывает MeshesArray.Add( SceneRef->GetMesh( MeshIndex ) )
379 Цикл — for ( int32 MaterialIndex = 0; MaterialIndex < MaterialCount; ++MaterialIndex )
381   Вызывает MaterialArray.Add( SceneRef->GetMaterial( MaterialIndex ) )
384 Цикл — for ( int32 TextureIndex = 0; TextureIndex < TextureCount; ++TextureIndex )
386   Вызывает TextureArray.Add( SceneRef->GetTexture( TextureIndex ) )
389 Цикл — for ( int32 MetaDataIndex = 0; MetaDataIndex < MetaDataCount; ++MetaDataIndex )
391   Вызывает MetaDataArray.Add( SceneRef->GetMetaData( MetaDataIndex ) )
394 Цикл — for ( int32 ActorIndex = 0; ActorIndex < ActorCount; ++ActorIndex )
396   Вызывает ActorArray.Add( SceneRef->GetActor( ActorIndex ) )
399 Цикл — for ( int32 LevelSequenceIndex = 0; LevelSequenceIndex < LevelSequencesCount; ++LevelSequenceIndex )
401   Вызывает LevelSequences.Add( SceneRef->GetLevelSequence( LevelSequenceIndex ) )
404 Цикл — for ( int32 LevelVariantSetIndex = 0; LevelVariantSetIndex < LevelVariantSetsCount; ++LevelVariantSetIndex )
406   Вызывает LevelVariantSets.Add( SceneRef->GetLevelVariantSets( LevelVariantSetIndex ) )
409 Вызывает SceneRef->Reset()
411 Перебор — for ( TSharedPtr<IDatasmithMeshElement>& CurrentMesh : MeshesArray )
413   Вызывает SceneRef->AddMesh( CurrentMesh )
416 Перебор — for ( TSharedPtr<IDatasmithBaseMaterialElement>& CurrentMaterial : MaterialArray )
418   Вызывает SceneRef->AddMaterial( CurrentMaterial )
421 Перебор — for ( TSharedPtr<IDatasmithTextureElement>& CurrentTexture: TextureArray )
423   Вызывает SceneRef->AddTexture( CurrentTexture )
426 Перебор — for ( TSharedPtr<IDatasmithMetaDataElement>& CurrentMetaData : MetaDataArray )
428   Вызывает SceneRef->AddMetaData( CurrentMetaData )
431 Перебор — for ( TSharedPtr<IDatasmithLevelSequenceElement>& CurrentLevelSequence : LevelSequences )
433   Вызывает SceneRef->AddLevelSequence( CurrentLevelSequence.ToSharedRef() )
436 Перебор — for ( TSharedPtr<IDatasmithLevelVariantSetsElement>& CurrentLevelVariantSet : LevelVariantSets )
438   Вызывает SceneRef->AddLevelVariantSets( CurrentLevelVariantSet )
441 Перебор — for ( TSharedPtr<IDatasmithActorElement>& CurrentActor : ActorArray )
443   Вызывает SceneRef->AddActor( CurrentActor )
```

<a id="sym-940125"></a>

## FDatasmithFacadeScene::CleanUp

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 447 · function

```
void FDatasmithFacadeScene::CleanUp()
```

Передаёт управление FDatasmithSceneUtils::CleanUpScene с аргументами SceneRef, true. Сам вызов записан как отдельная инструкция.

AST · строки 447–450

```
449 Вызывает FDatasmithSceneUtils::CleanUpScene(SceneRef, true)
```

<a id="sym-940126"></a>

## FDatasmithFacadeScene::PreExport

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 452 · function

```
void FDatasmithFacadeScene::PreExport()
```

AST · строки 452–459

```
455 Вызывает FDatasmithExporterManager::Initialize()
458 Вызывает SceneExporterRef->PreExport()
```

<a id="sym-940127"></a>

## FDatasmithFacadeScene::SetName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 461 · function

```
void FDatasmithFacadeScene::SetName(const TCHAR * InName)
```

AST · строки 461–465

```
463 Вызывает SceneExporterRef->SetName(InName)
464 Вызывает SceneRef->SetName(SceneExporterRef->GetName())
```

<a id="sym-940128"></a>

## FDatasmithFacadeScene::GetName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 467 · function

```
const TCHAR * FDatasmithFacadeScene::GetName() const
```

Возвращает результат SceneExporterRef->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает SceneExporterRef->GetName()
```

<a id="sym-940129"></a>

## FDatasmithFacadeScene::SetOutputPath

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 472 · function

```
void FDatasmithFacadeScene::SetOutputPath(const TCHAR * InOutputPath)
```

AST · строки 472–476

```
474 Вызывает SceneExporterRef->SetOutputPath(InOutputPath)
475 Вызывает SceneRef->SetResourcePath(SceneExporterRef->GetOutputPath())
```

<a id="sym-940130"></a>

## FDatasmithFacadeScene::GetOutputPath

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 478 · function

```
const TCHAR * FDatasmithFacadeScene::GetOutputPath() const
```

Возвращает результат SceneExporterRef->GetOutputPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–481

```
480 Возвращает SceneExporterRef->GetOutputPath()
```

<a id="sym-940131"></a>

## FDatasmithFacadeScene::GetAssetsOutputPath

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 483 · function

```
const TCHAR * FDatasmithFacadeScene::GetAssetsOutputPath() const
```

Возвращает результат SceneExporterRef->GetAssetsOutputPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает SceneExporterRef->GetAssetsOutputPath()
```

<a id="sym-940132"></a>

## FDatasmithFacadeScene::SetGeolocationLatitude

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 488 · function

```
void FDatasmithFacadeScene::SetGeolocationLatitude(double Latitude)
```

Передаёт управление SceneRef->SetGeolocationLatitude с аргументами Latitude. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает SceneRef->SetGeolocationLatitude(Latitude)
```

<a id="sym-940133"></a>

## FDatasmithFacadeScene::SetGeolocationLongitude

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 493 · function

```
void FDatasmithFacadeScene::SetGeolocationLongitude(double Longitude)
```

Передаёт управление SceneRef->SetGeolocationLongitude с аргументами Longitude. Сам вызов записан как отдельная инструкция.

AST · строки 493–496

```
495 Вызывает SceneRef->SetGeolocationLongitude(Longitude)
```

<a id="sym-940134"></a>

## FDatasmithFacadeScene::SetGeolocationElevation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 498 · function

```
void FDatasmithFacadeScene::SetGeolocationElevation(double Elevation)
```

Передаёт управление SceneRef->SetGeolocationElevation с аргументами Elevation. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает SceneRef->SetGeolocationElevation(Elevation)
```

<a id="sym-940135"></a>

## FDatasmithFacadeScene::GetGeolocation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 503 · function

```
void FDatasmithFacadeScene::GetGeolocation(double & OutLatitude,double & OutLongitude,double & OutElevation) const
```

AST · строки 503–509

```
505 Объявляет — FVector Geolocation = SceneRef->GetGeolocation();
506 Записывает в OutLatitude значение Geolocation.X
507 Записывает в OutLongitude значение Geolocation.Y
508 Записывает в OutElevation значение Geolocation.Z
```

<a id="sym-940136"></a>

## FDatasmithFacadeScene::Shutdown

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 511 · function

```
void FDatasmithFacadeScene::Shutdown()
```

Передаёт управление FDatasmithExporterManager::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает FDatasmithExporterManager::Shutdown()
```

<a id="sym-940137"></a>

## FDatasmithFacadeScene::ExportScene

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 516 · function

```
bool FDatasmithFacadeScene::ExportScene(const TCHAR * InOutputPath,bool bCleanupUnusedElements)
```

AST · строки 516–532

```
521 Объявляет — FString OutputPath = InOutputPath;
524 Объявляет — FString SceneName = FPaths::GetBaseFilename(OutputPath);
525 Вызывает SetName(*SceneName)
528 Объявляет — FString SceneFolder = FPaths::GetPath(OutputPath);
529 Вызывает SetOutputPath(*SceneFolder)
531 Возвращает ExportScene(bCleanupUnusedElements)
```

<a id="sym-940138"></a>

## FDatasmithFacadeScene::ExportScene

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 534 · function

```
bool FDatasmithFacadeScene::ExportScene(bool bCleanupUnusedElements)
```

AST · строки 534–546

```
536 Если ( FCString::Strlen(SceneExporterRef->GetName()) == 0 || FCString::Strlen(SceneExporterRef->GetOutputPath()) == 0)
539   Возвращает false
543 Вызывает SceneExporterRef->Export(SceneRef, bCleanupUnusedElements)
545 Возвращает true
```

<a id="sym-940139"></a>

## FDatasmithFacadeScene::SerializeLevelSequences

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 548 · function

```
void FDatasmithFacadeScene::SerializeLevelSequences()
```

AST · строки 548–570

```
550 Объявляет — FDatasmithAnimationSerializer AnimSerializer;
551 Объявляет — int32 NumSequences = SceneRef->GetLevelSequencesCount();
552 Цикл — for (int32 SequenceIndex = 0; SequenceIndex < NumSequences; ++SequenceIndex)
554   Объявляет — const TSharedPtr<IDatasmithLevelSequenceElement>& LevelSequence = SceneRef->GetLevelSequence(SequenceIndex);
555   Если (LevelSequence.IsValid())
557     Объявляет — FString AnimFilePath = FPaths::Combine(SceneExporterRef->GetAssetsOutputPath(), LevelSequence->GetName()) + DATASMITH_ANIMATION_EXTENSION;
559     Если (AnimSerializer.Serialize(LevelSequence.ToSharedRef(), *AnimFilePath))
561       Объявляет — TUniquePtr<FArchive> AnimArchive(IFileManager::Get().CreateFileReader(*AnimFilePath));
562       Если (AnimArchive)
564         Вызывает LevelSequence->SetFileHash(FMD5Hash::HashFileFromArchive(AnimArchive.Get()))
566       Вызывает LevelSequence->SetFile(*AnimFilePath)
```

<a id="sym-940140"></a>

## FDatasmithFacadeScene::GetScene

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 572 · function

```
TSharedRef<IDatasmithScene> FDatasmithFacadeScene::GetScene() const
```

AST · строки 572–575

```
574 Возвращает SceneRef
```

<a id="sym-940141"></a>

## FDatasmithFacadeScene::SetLabel

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 577 · function

```
void FDatasmithFacadeScene::SetLabel(const TCHAR * InSceneLabel)
```

Передаёт управление SceneRef->SetLabel с аргументами InSceneLabel. Сам вызов записан как отдельная инструкция.

AST · строки 577–580

```
579 Вызывает SceneRef->SetLabel(InSceneLabel)
```

<a id="sym-940142"></a>

## FDatasmithFacadeScene::GetLabel

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeScene.cpp, строка 582 · function

```
const TCHAR * FDatasmithFacadeScene::GetLabel() const
```

Возвращает результат SceneRef->GetLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает SceneRef->GetLabel()
```

<a id="sym-940143"></a>

## FDatasmithFacadeTexture::FDatasmithFacadeTexture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 9 · function

```
FDatasmithFacadeTexture::FDatasmithFacadeTexture(const TCHAR * InElementName)
```

AST · строки 9–11

```
10 Инициализирует — : FDatasmithFacadeElement(FDatasmithSceneFactory::CreateTexture(InElementName))
11 Пустое тело функции.
```

<a id="sym-940144"></a>

## FDatasmithFacadeTexture::FDatasmithFacadeTexture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 13 · function

```
FDatasmithFacadeTexture::FDatasmithFacadeTexture(TSharedRef<IDatasmithTextureElement> InTextureElement)
```

AST · строки 13–15

```
14 Инициализирует — : FDatasmithFacadeElement(InTextureElement)
15 Пустое тело функции.
```

<a id="sym-940145"></a>

## FDatasmithFacadeTexture::GetFile

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 17 · function

```
const TCHAR * FDatasmithFacadeTexture::GetFile() const
```

AST · строки 17–20

```
19 Возвращает GetDatasmithTextureElement()->GetFile()
```

<a id="sym-940146"></a>

## FDatasmithFacadeTexture::SetFile

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 22 · function

```
void FDatasmithFacadeTexture::SetFile(const TCHAR * File)
```

AST · строки 22–25

```
24 Вызывает GetDatasmithTextureElement()->SetFile( File )
```

<a id="sym-940147"></a>

## FDatasmithFacadeTexture::SetData

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 27 · function

```
void FDatasmithFacadeTexture::SetData(const uint8 * InData,uint32 InDataSize,ETextureFormat InFormat)
```

AST · строки 27–30

```
29 Вызывает GetDatasmithTextureElement()->SetData( InData, InDataSize, static_cast<EDatasmithTextureFormat>( InFormat ) )
```

<a id="sym-940148"></a>

## FDatasmithFacadeTexture::GetData

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 32 · function

```
const uint8 * FDatasmithFacadeTexture::GetData(uint32 & OutDataSize,ETextureFormat & OutFormat) const
```

AST · строки 32–39

```
34 Объявляет — EDatasmithTextureFormat OutInternalFormat;
35 Объявляет — const uint8* Data = GetDatasmithTextureElement()->GetData( OutDataSize, OutInternalFormat );
36 Записывает в OutFormat значение static_cast<ETextureFormat>( OutInternalFormat )
38 Возвращает Data
```

<a id="sym-940149"></a>

## FDatasmithFacadeTexture::GetFileHash

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 41 · function

```
void FDatasmithFacadeTexture::GetFileHash(TCHAR OutBuffer[33],size_t BufferSize) const
```

AST · строки 41–45

```
43 Объявляет — FString HashString = LexToString( GetDatasmithTextureElement()->GetFileHash() );
44 Вызывает FCString::Strncpy( OutBuffer, *HashString, BufferSize )
```

<a id="sym-940150"></a>

## FDatasmithFacadeTexture::SetFileHash

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 47 · function

```
void FDatasmithFacadeTexture::SetFileHash(const TCHAR * Hash)
```

AST · строки 47–53

```
49 Объявляет — FMD5Hash Md5Hash;
50 Вызывает LexFromString( Md5Hash, Hash )
52 Вызывает GetDatasmithTextureElement()->SetFileHash( Md5Hash )
```

<a id="sym-940151"></a>

## FDatasmithFacadeTexture::GetTextureMode

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 55 · function

```
FDatasmithFacadeTexture::ETextureMode FDatasmithFacadeTexture::GetTextureMode() const
```

AST · строки 55–58

```
57 Возвращает static_cast<ETextureMode>( GetDatasmithTextureElement()->GetTextureMode())
```

<a id="sym-940152"></a>

## FDatasmithFacadeTexture::SetTextureMode

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 60 · function

```
void FDatasmithFacadeTexture::SetTextureMode(ETextureMode Mode)
```

AST · строки 60–63

```
62 Вызывает GetDatasmithTextureElement()->SetTextureMode( static_cast<EDatasmithTextureMode>( Mode ) )
```

<a id="sym-940153"></a>

## FDatasmithFacadeTexture::GetTextureFilter

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 65 · function

```
FDatasmithFacadeTexture::ETextureFilter FDatasmithFacadeTexture::GetTextureFilter() const
```

AST · строки 65–68

```
67 Возвращает static_cast<ETextureFilter>( GetDatasmithTextureElement()->GetTextureFilter() )
```

<a id="sym-940154"></a>

## FDatasmithFacadeTexture::SetTextureFilter

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 70 · function

```
void FDatasmithFacadeTexture::SetTextureFilter(ETextureFilter Filter)
```

AST · строки 70–73

```
72 Вызывает GetDatasmithTextureElement()->SetTextureFilter( static_cast<EDatasmithTextureFilter>( Filter ) )
```

<a id="sym-940155"></a>

## FDatasmithFacadeTexture::GetTextureAddressX

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 75 · function

```
FDatasmithFacadeTexture::ETextureAddress FDatasmithFacadeTexture::GetTextureAddressX() const
```

AST · строки 75–78

```
77 Возвращает static_cast<ETextureAddress>( GetDatasmithTextureElement()->GetTextureAddressX() )
```

<a id="sym-940156"></a>

## FDatasmithFacadeTexture::SetTextureAddressX

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 80 · function

```
void FDatasmithFacadeTexture::SetTextureAddressX(ETextureAddress Mode)
```

AST · строки 80–83

```
82 Вызывает GetDatasmithTextureElement()->SetTextureAddressX( static_cast<EDatasmithTextureAddress>( Mode ) )
```

<a id="sym-940157"></a>

## FDatasmithFacadeTexture::GetTextureAddressY

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 85 · function

```
FDatasmithFacadeTexture::ETextureAddress FDatasmithFacadeTexture::GetTextureAddressY() const
```

AST · строки 85–88

```
87 Возвращает static_cast<ETextureAddress>( GetDatasmithTextureElement()->GetTextureAddressY() )
```

<a id="sym-940158"></a>

## FDatasmithFacadeTexture::SetTextureAddressY

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 90 · function

```
void FDatasmithFacadeTexture::SetTextureAddressY(ETextureAddress Mode)
```

AST · строки 90–93

```
92 Вызывает GetDatasmithTextureElement()->SetTextureAddressY( static_cast<EDatasmithTextureAddress>( Mode ) )
```

<a id="sym-940159"></a>

## FDatasmithFacadeTexture::GetAllowResize

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 95 · function

```
bool FDatasmithFacadeTexture::GetAllowResize() const
```

AST · строки 95–98

```
97 Возвращает GetDatasmithTextureElement()->GetAllowResize()
```

<a id="sym-940160"></a>

## FDatasmithFacadeTexture::SetAllowResize

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 100 · function

```
void FDatasmithFacadeTexture::SetAllowResize(bool bAllowResize)
```

AST · строки 100–103

```
102 Вызывает GetDatasmithTextureElement()->SetAllowResize( bAllowResize )
```

<a id="sym-940161"></a>

## FDatasmithFacadeTexture::GetRGBCurve

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 105 · function

```
float FDatasmithFacadeTexture::GetRGBCurve() const
```

AST · строки 105–108

```
107 Возвращает GetDatasmithTextureElement()->GetRGBCurve()
```

<a id="sym-940162"></a>

## FDatasmithFacadeTexture::SetRGBCurve

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 110 · function

```
void FDatasmithFacadeTexture::SetRGBCurve(const float InRGBCurve)
```

AST · строки 110–113

```
112 Вызывает GetDatasmithTextureElement()->SetRGBCurve( InRGBCurve )
```

<a id="sym-940163"></a>

## FDatasmithFacadeTexture::GetSRGB

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 115 · function

```
FDatasmithFacadeTexture::EColorSpace FDatasmithFacadeTexture::GetSRGB() const
```

AST · строки 115–118

```
117 Возвращает static_cast<EColorSpace>( GetDatasmithTextureElement()->GetSRGB() )
```

<a id="sym-940164"></a>

## FDatasmithFacadeTexture::SetSRGB

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 120 · function

```
void FDatasmithFacadeTexture::SetSRGB(EColorSpace Option)
```

AST · строки 120–123

```
122 Вызывает GetDatasmithTextureElement()->SetSRGB( static_cast<EDatasmithColorSpace>( Option ) )
```

<a id="sym-940165"></a>

## FDatasmithFacadeTexture::GetDatasmithTextureElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeTexture.cpp, строка 125 · function

```
TSharedRef<IDatasmithTextureElement> FDatasmithFacadeTexture::GetDatasmithTextureElement() const
```

AST · строки 125–128

```
127 Возвращает StaticCastSharedRef<IDatasmithTextureElement>( InternalDatasmithElement )
```

<a id="sym-940166"></a>

## CreateFacadeExpression

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 11 · function

```
FDatasmithFacadeMaterialExpression * CreateFacadeExpression(IDatasmithMaterialExpression * MaterialExpression,const TSharedPtr<IDatasmithUEPbrMaterialElement> & ReferencedMaterial)
```

AST · строки 11–39

```
13 Если ( MaterialExpression )
15   Выбор ветви — switch ( MaterialExpression->GetExpressionType() )
17     Ветка EDatasmithMaterialExpressionType::ConstantBool
18       Возвращает new FDatasmithFacadeMaterialExpressionBool( MaterialExpression, ReferencedMaterial )
19     Ветка EDatasmithMaterialExpressionType::ConstantColor
20       Возвращает new FDatasmithFacadeMaterialExpressionColor( MaterialExpression, ReferencedMaterial )
21     Ветка EDatasmithMaterialExpressionType::ConstantScalar
22       Возвращает new FDatasmithFacadeMaterialExpressionScalar( MaterialExpression, ReferencedMaterial )
23     Ветка EDatasmithMaterialExpressionType::FlattenNormal
24       Возвращает new FDatasmithFacadeMaterialExpressionFlattenNormal( MaterialExpression, ReferencedMaterial )
25     Ветка EDatasmithMaterialExpressionType::FunctionCall
26       Возвращает new FDatasmithFacadeMaterialExpressionFunctionCall( MaterialExpression, ReferencedMaterial )
27     Ветка EDatasmithMaterialExpressionType::Generic
28       Возвращает new FDatasmithFacadeMaterialExpressionGeneric( MaterialExpression, ReferencedMaterial )
29     Ветка EDatasmithMaterialExpressionType::Texture
30       Возвращает new FDatasmithFacadeMaterialExpressionTexture( MaterialExpression, ReferencedMaterial )
31     Ветка EDatasmithMaterialExpressionType::TextureCoordinate
32       Возвращает new FDatasmithFacadeMaterialExpressionTextureCoordinate( MaterialExpression, ReferencedMaterial )
33     Ветка default
34       Выходит из ближайшего цикла или switch — break;
38 Возвращает nullptr
```

<a id="sym-940167"></a>

## FDatasmithFacadeExpressionInput::GetName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 41 · function

```
const TCHAR * FDatasmithFacadeExpressionInput::GetName() const
```

Возвращает результат InternalExpressionInput->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает InternalExpressionInput->GetName()
```

<a id="sym-940168"></a>

## FDatasmithFacadeExpressionInput::SetName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 46 · function

```
void FDatasmithFacadeExpressionInput::SetName(const TCHAR * InName)
```

Передаёт управление InternalExpressionInput->SetName с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает InternalExpressionInput->SetName(InName)
```

<a id="sym-940169"></a>

## FDatasmithFacadeExpressionInput::GetNewFacadeExpression

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 51 · function

```
FDatasmithFacadeMaterialExpression * FDatasmithFacadeExpressionInput::GetNewFacadeExpression()
```

AST · строки 51–54

```
53 Возвращает CreateFacadeExpression( InternalExpressionInput->GetExpression(), ReferencedMaterial )
```

<a id="sym-940170"></a>

## FDatasmithFacadeExpressionInput::SetExpression

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 56 · function

```
void FDatasmithFacadeExpressionInput::SetExpression(FDatasmithFacadeMaterialExpression * InExpression)
```

AST · строки 56–59

```
58 Вызывает InternalExpressionInput->SetExpression( InExpression->GetMaterialExpression() )
```

<a id="sym-940171"></a>

## FDatasmithFacadeExpressionInput::GetOutputIndex

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 61 · function

```
int32 FDatasmithFacadeExpressionInput::GetOutputIndex() const
```

Возвращает результат InternalExpressionInput->GetOutputIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает InternalExpressionInput->GetOutputIndex()
```

<a id="sym-940172"></a>

## FDatasmithFacadeExpressionInput::SetOutputIndex

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 66 · function

```
void FDatasmithFacadeExpressionInput::SetOutputIndex(int32 InOutputIndex)
```

Передаёт управление InternalExpressionInput->SetOutputIndex с аргументами  InOutputIndex . Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает InternalExpressionInput->SetOutputIndex( InOutputIndex )
```

<a id="sym-940173"></a>

## FDatasmithFacadeMaterialExpression::GetName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 71 · function

```
const TCHAR * FDatasmithFacadeMaterialExpression::GetName() const
```

Возвращает результат InternalMaterialExpression->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает InternalMaterialExpression->GetName()
```

<a id="sym-940174"></a>

## FDatasmithFacadeMaterialExpression::SetName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 76 · function

```
void FDatasmithFacadeMaterialExpression::SetName(const TCHAR * InName)
```

Передаёт управление InternalMaterialExpression->SetName с аргументами  InName . Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает InternalMaterialExpression->SetName( InName )
```

<a id="sym-940175"></a>

## FDatasmithFacadeMaterialExpression::GetExpressionType

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 81 · function

```
EDatasmithFacadeMaterialExpressionType FDatasmithFacadeMaterialExpression::GetExpressionType() const
```

AST · строки 81–84

```
83 Возвращает static_cast<EDatasmithFacadeMaterialExpressionType>(InternalMaterialExpression->GetExpressionType())
```

<a id="sym-940176"></a>

## FDatasmithFacadeMaterialExpression::ConnectExpression

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 86 · function

```
void FDatasmithFacadeMaterialExpression::ConnectExpression(FDatasmithFacadeExpressionInput & ExpressionInput)
```

AST · строки 86–89

```
88 Вызывает InternalMaterialExpression->ConnectExpression( ExpressionInput.GetExpressionInput() )
```

<a id="sym-940177"></a>

## FDatasmithFacadeMaterialExpression::ConnectExpression

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 91 · function

```
void FDatasmithFacadeMaterialExpression::ConnectExpression(FDatasmithFacadeExpressionInput & ExpressionInput,int32 OutputIndex)
```

AST · строки 91–94

```
93 Вызывает InternalMaterialExpression->ConnectExpression( ExpressionInput.GetExpressionInput(), OutputIndex )
```

<a id="sym-940178"></a>

## FDatasmithFacadeMaterialExpression::GetInputCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 96 · function

```
int32 FDatasmithFacadeMaterialExpression::GetInputCount() const
```

Возвращает результат InternalMaterialExpression->GetInputCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает InternalMaterialExpression->GetInputCount()
```

<a id="sym-940179"></a>

## FDatasmithFacadeMaterialExpression::GetNewFacadeInput

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 101 · function

```
FDatasmithFacadeExpressionInput * FDatasmithFacadeMaterialExpression::GetNewFacadeInput(int32 Index)
```

AST · строки 101–109

```
103 Если ( IDatasmithExpressionInput* ExpressionInput = InternalMaterialExpression->GetInput( Index ) )
105   Возвращает new FDatasmithFacadeExpressionInput( ExpressionInput, ReferencedMaterial )
108 Возвращает nullptr
```

<a id="sym-940180"></a>

## FDatasmithFacadeMaterialExpression::GetDefaultOutputIndex

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 111 · function

```
int32 FDatasmithFacadeMaterialExpression::GetDefaultOutputIndex() const
```

Возвращает результат InternalMaterialExpression->GetDefaultOutputIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает InternalMaterialExpression->GetDefaultOutputIndex()
```

<a id="sym-940181"></a>

## FDatasmithFacadeMaterialExpression::SetDefaultOutputIndex

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 116 · function

```
void FDatasmithFacadeMaterialExpression::SetDefaultOutputIndex(int32 OutputIndex)
```

Передаёт управление InternalMaterialExpression->SetDefaultOutputIndex с аргументами  OutputIndex . Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает InternalMaterialExpression->SetDefaultOutputIndex( OutputIndex )
```

<a id="sym-940182"></a>

## FDatasmithFacadeMaterialExpressionBool::GetBool

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 121 · function

```
bool FDatasmithFacadeMaterialExpressionBool::GetBool() const
```

AST · строки 121–124

```
123 Возвращает static_cast<IDatasmithMaterialExpressionBool*>( InternalMaterialExpression )->GetBool()
```

<a id="sym-940183"></a>

## FDatasmithFacadeMaterialExpressionBool::SetBool

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 126 · function

```
void FDatasmithFacadeMaterialExpressionBool::SetBool(bool InValue)
```

AST · строки 126–129

```
128 Записывает в static_cast<IDatasmithMaterialExpressionBool*>( InternalMaterialExpression )->GetBool() значение InValue
```

<a id="sym-940184"></a>

## FDatasmithFacadeMaterialExpressionBool::GetGroupName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 131 · function

```
const TCHAR * FDatasmithFacadeMaterialExpressionBool::GetGroupName() const
```

AST · строки 131–134

```
133 Возвращает static_cast<IDatasmithMaterialExpressionBool*>( InternalMaterialExpression )->GetGroupName()
```

<a id="sym-940185"></a>

## FDatasmithFacadeMaterialExpressionBool::SetGroupName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 136 · function

```
void FDatasmithFacadeMaterialExpressionBool::SetGroupName(const TCHAR * InGroupName)
```

AST · строки 136–139

```
138 Вызывает static_cast<IDatasmithMaterialExpressionBool*>( InternalMaterialExpression )->SetGroupName( InGroupName )
```

<a id="sym-940186"></a>

## FDatasmithFacadeMaterialExpressionColor::GetsRGBColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 141 · function

```
void FDatasmithFacadeMaterialExpressionColor::GetsRGBColor(uint8 & OutR,uint8 & OutG,uint8 & OutB,uint8 & OutA) const
```

AST · строки 141–149

```
143 Объявляет — const FLinearColor& ExpressionColor = static_cast<IDatasmithMaterialExpressionColor*>( InternalMaterialExpression )->GetColor();
144 Объявляет — FColor Color = ExpressionColor.ToFColor( /*bSRGB=*/true );
145 Записывает в OutR значение Color.R
146 Записывает в OutG значение Color.G
147 Записывает в OutB значение Color.B
148 Записывает в OutA значение Color.A
```

<a id="sym-940187"></a>

## FDatasmithFacadeMaterialExpressionColor::SetsRGBColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 151 · function

```
void FDatasmithFacadeMaterialExpressionColor::SetsRGBColor(uint8 R,uint8 G,uint8 B,uint8 A)
```

AST · строки 151–155

```
154 Записывает в static_cast<IDatasmithMaterialExpressionColor*>( InternalMaterialExpression )->GetColor() значение FLinearColor( FColor( R, G, B, A ) )
```

<a id="sym-940188"></a>

## FDatasmithFacadeMaterialExpressionColor::GetColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 157 · function

```
void FDatasmithFacadeMaterialExpressionColor::GetColor(float & OutR,float & OutG,float & OutB,float & OutA) const
```

AST · строки 157–164

```
159 Объявляет — const FLinearColor& ExpressionColor = static_cast<IDatasmithMaterialExpressionColor*>( InternalMaterialExpression )->GetColor();
160 Записывает в OutR значение ExpressionColor.R
161 Записывает в OutG значение ExpressionColor.G
162 Записывает в OutB значение ExpressionColor.B
163 Записывает в OutA значение ExpressionColor.A
```

<a id="sym-940189"></a>

## FDatasmithFacadeMaterialExpressionColor::SetColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 166 · function

```
void FDatasmithFacadeMaterialExpressionColor::SetColor(float R,float G,float B,float A)
```

AST · строки 166–169

```
168 Записывает в static_cast<IDatasmithMaterialExpressionColor*>( InternalMaterialExpression )->GetColor() значение FLinearColor( R, G, B, A )
```

<a id="sym-940190"></a>

## FDatasmithFacadeMaterialExpressionColor::GetGroupName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 171 · function

```
const TCHAR * FDatasmithFacadeMaterialExpressionColor::GetGroupName() const
```

AST · строки 171–174

```
173 Возвращает static_cast<IDatasmithMaterialExpressionColor*>( InternalMaterialExpression )->GetGroupName()
```

<a id="sym-940191"></a>

## FDatasmithFacadeMaterialExpressionColor::SetGroupName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 176 · function

```
void FDatasmithFacadeMaterialExpressionColor::SetGroupName(const TCHAR * InGroupName)
```

AST · строки 176–179

```
178 Вызывает static_cast<IDatasmithMaterialExpressionColor*>( InternalMaterialExpression )->SetGroupName( InGroupName )
```

<a id="sym-940192"></a>

## FDatasmithFacadeMaterialExpressionScalar::GetScalar

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 181 · function

```
float FDatasmithFacadeMaterialExpressionScalar::GetScalar() const
```

AST · строки 181–184

```
183 Возвращает static_cast<IDatasmithMaterialExpressionScalar*>( InternalMaterialExpression )->GetScalar()
```

<a id="sym-940193"></a>

## FDatasmithFacadeMaterialExpressionScalar::SetScalar

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 186 · function

```
void FDatasmithFacadeMaterialExpressionScalar::SetScalar(float InScalar)
```

AST · строки 186–189

```
188 Записывает в static_cast<IDatasmithMaterialExpressionScalar*>( InternalMaterialExpression )->GetScalar() значение InScalar
```

<a id="sym-940194"></a>

## FDatasmithFacadeMaterialExpressionScalar::GetGroupName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 191 · function

```
const TCHAR * FDatasmithFacadeMaterialExpressionScalar::GetGroupName() const
```

AST · строки 191–194

```
193 Возвращает static_cast<IDatasmithMaterialExpressionScalar*>( InternalMaterialExpression )->GetGroupName()
```

<a id="sym-940195"></a>

## FDatasmithFacadeMaterialExpressionScalar::SetGroupName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 196 · function

```
void FDatasmithFacadeMaterialExpressionScalar::SetGroupName(const TCHAR * InGroupName)
```

AST · строки 196–199

```
198 Вызывает static_cast<IDatasmithMaterialExpressionScalar*>( InternalMaterialExpression )->SetGroupName( InGroupName )
```

<a id="sym-940196"></a>

## FDatasmithFacadeMaterialExpressionTexture::GetTexturePathName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 201 · function

```
const TCHAR * FDatasmithFacadeMaterialExpressionTexture::GetTexturePathName() const
```

AST · строки 201–204

```
203 Возвращает static_cast<IDatasmithMaterialExpressionTexture*>( InternalMaterialExpression )->GetTexturePathName()
```

<a id="sym-940197"></a>

## FDatasmithFacadeMaterialExpressionTexture::SetTexturePathName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 206 · function

```
void FDatasmithFacadeMaterialExpressionTexture::SetTexturePathName(const TCHAR * InTexturePathName)
```

AST · строки 206–209

```
208 Вызывает static_cast<IDatasmithMaterialExpressionTexture*>( InternalMaterialExpression )->SetTexturePathName( InTexturePathName )
```

<a id="sym-940198"></a>

## FDatasmithFacadeMaterialExpressionTexture::GetInputCoordinate

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 211 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeMaterialExpressionTexture::GetInputCoordinate()
```

AST · строки 211–214

```
213 Возвращает FDatasmithFacadeExpressionInput( &static_cast<IDatasmithMaterialExpressionTexture*>( InternalMaterialExpression )->GetInputCoordinate(), ReferencedMaterial )
```

<a id="sym-940199"></a>

## FDatasmithFacadeMaterialExpressionTexture::GetGroupName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 216 · function

```
const TCHAR * FDatasmithFacadeMaterialExpressionTexture::GetGroupName() const
```

AST · строки 216–219

```
218 Возвращает static_cast<IDatasmithMaterialExpressionTexture*>( InternalMaterialExpression )->GetGroupName()
```

<a id="sym-940200"></a>

## FDatasmithFacadeMaterialExpressionTexture::SetGroupName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 221 · function

```
void FDatasmithFacadeMaterialExpressionTexture::SetGroupName(const TCHAR * InGroupName)
```

AST · строки 221–224

```
223 Вызывает static_cast<IDatasmithMaterialExpressionTexture*>( InternalMaterialExpression )->SetGroupName( InGroupName )
```

<a id="sym-940201"></a>

## FDatasmithFacadeMaterialExpressionTextureCoordinate::GetCoordinateIndex

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 226 · function

```
int32 FDatasmithFacadeMaterialExpressionTextureCoordinate::GetCoordinateIndex() const
```

AST · строки 226–229

```
228 Возвращает static_cast<IDatasmithMaterialExpressionTextureCoordinate*>( InternalMaterialExpression )->GetCoordinateIndex()
```

<a id="sym-940202"></a>

## FDatasmithFacadeMaterialExpressionTextureCoordinate::SetCoordinateIndex

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 231 · function

```
void FDatasmithFacadeMaterialExpressionTextureCoordinate::SetCoordinateIndex(int32 InCoordinateIndex)
```

AST · строки 231–234

```
233 Вызывает static_cast<IDatasmithMaterialExpressionTextureCoordinate*>( InternalMaterialExpression )->SetCoordinateIndex( InCoordinateIndex )
```

<a id="sym-940203"></a>

## FDatasmithFacadeMaterialExpressionTextureCoordinate::GetUTiling

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 236 · function

```
float FDatasmithFacadeMaterialExpressionTextureCoordinate::GetUTiling() const
```

AST · строки 236–239

```
238 Возвращает static_cast<IDatasmithMaterialExpressionTextureCoordinate*>( InternalMaterialExpression )->GetUTiling()
```

<a id="sym-940204"></a>

## FDatasmithFacadeMaterialExpressionTextureCoordinate::SetUTiling

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 241 · function

```
void FDatasmithFacadeMaterialExpressionTextureCoordinate::SetUTiling(float InUTiling)
```

AST · строки 241–244

```
243 Вызывает static_cast<IDatasmithMaterialExpressionTextureCoordinate*>( InternalMaterialExpression )->SetUTiling( InUTiling )
```

<a id="sym-940205"></a>

## FDatasmithFacadeMaterialExpressionTextureCoordinate::GetVTiling

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 246 · function

```
float FDatasmithFacadeMaterialExpressionTextureCoordinate::GetVTiling() const
```

AST · строки 246–249

```
248 Возвращает static_cast<IDatasmithMaterialExpressionTextureCoordinate*>( InternalMaterialExpression )->GetVTiling()
```

<a id="sym-940206"></a>

## FDatasmithFacadeMaterialExpressionTextureCoordinate::SetVTiling

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 251 · function

```
void FDatasmithFacadeMaterialExpressionTextureCoordinate::SetVTiling(float InVTiling)
```

AST · строки 251–254

```
253 Вызывает static_cast<IDatasmithMaterialExpressionTextureCoordinate*>( InternalMaterialExpression )->SetVTiling( InVTiling )
```

<a id="sym-940207"></a>

## FDatasmithFacadeMaterialExpressionFlattenNormal::GetNormal

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 256 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeMaterialExpressionFlattenNormal::GetNormal() const
```

AST · строки 256–259

```
258 Возвращает FDatasmithFacadeExpressionInput( &static_cast<IDatasmithMaterialExpressionFlattenNormal*>( InternalMaterialExpression )->GetNormal(), ReferencedMaterial )
```

<a id="sym-940208"></a>

## FDatasmithFacadeMaterialExpressionFlattenNormal::GetFlatness

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 261 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeMaterialExpressionFlattenNormal::GetFlatness() const
```

AST · строки 261–264

```
263 Возвращает FDatasmithFacadeExpressionInput( &static_cast<IDatasmithMaterialExpressionFlattenNormal*>( InternalMaterialExpression )->GetFlatness(), ReferencedMaterial )
```

<a id="sym-940209"></a>

## FDatasmithFacadeMaterialExpressionGeneric::SetExpressionName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 266 · function

```
void FDatasmithFacadeMaterialExpressionGeneric::SetExpressionName(const TCHAR * InExpressionName)
```

AST · строки 266–269

```
268 Вызывает static_cast<IDatasmithMaterialExpressionGeneric*>( InternalMaterialExpression )->SetExpressionName( InExpressionName )
```

<a id="sym-940210"></a>

## FDatasmithFacadeMaterialExpressionGeneric::GetExpressionName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 271 · function

```
const TCHAR * FDatasmithFacadeMaterialExpressionGeneric::GetExpressionName() const
```

AST · строки 271–274

```
273 Возвращает static_cast<IDatasmithMaterialExpressionGeneric*>( InternalMaterialExpression )->GetExpressionName()
```

<a id="sym-940211"></a>

## FDatasmithFacadeMaterialExpressionGeneric::GetPropertiesCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 276 · function

```
int32 FDatasmithFacadeMaterialExpressionGeneric::GetPropertiesCount() const
```

AST · строки 276–279

```
278 Возвращает static_cast<IDatasmithMaterialExpressionGeneric*>( InternalMaterialExpression )->GetPropertiesCount()
```

<a id="sym-940212"></a>

## FDatasmithFacadeMaterialExpressionGeneric::AddProperty

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 281 · function

```
void FDatasmithFacadeMaterialExpressionGeneric::AddProperty(const FDatasmithFacadeKeyValueProperty * InPropertyPtr)
```

AST · строки 281–287

```
283 Если ( InPropertyPtr )
285   Вызывает static_cast<IDatasmithMaterialExpressionGeneric*>( InternalMaterialExpression )->AddProperty( InPropertyPtr->GetDatasmithKeyValueProperty() )
```

<a id="sym-940213"></a>

## FDatasmithFacadeMaterialExpressionGeneric::GetNewProperty

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 289 · function

```
FDatasmithFacadeKeyValueProperty * FDatasmithFacadeMaterialExpressionGeneric::GetNewProperty(int32 Index)
```

AST · строки 289–297

```
291 Если ( const TSharedPtr<IDatasmithKeyValueProperty>& Property = static_cast<IDatasmithMaterialExpressionGeneric*>( InternalMaterialExpression )->GetProperty( Index ) )
293   Возвращает new FDatasmithFacadeKeyValueProperty( Property.ToSharedRef() )
296 Возвращает nullptr
```

<a id="sym-940214"></a>

## FDatasmithFacadeMaterialExpressionFunctionCall::SetFunctionPathName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 299 · function

```
void FDatasmithFacadeMaterialExpressionFunctionCall::SetFunctionPathName(const TCHAR * InFunctionPathName)
```

AST · строки 299–302

```
301 Вызывает static_cast<IDatasmithMaterialExpressionFunctionCall*>( InternalMaterialExpression )->SetFunctionPathName( InFunctionPathName )
```

<a id="sym-940215"></a>

## FDatasmithFacadeMaterialExpressionFunctionCall::GetFunctionPathName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 304 · function

```
const TCHAR * FDatasmithFacadeMaterialExpressionFunctionCall::GetFunctionPathName() const
```

AST · строки 304–307

```
306 Возвращает static_cast<IDatasmithMaterialExpressionFunctionCall*>( InternalMaterialExpression )->GetFunctionPathName()
```

<a id="sym-940216"></a>

## FDatasmithFacadeUEPbrMaterial::FDatasmithFacadeUEPbrMaterial

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 309 · function

```
FDatasmithFacadeUEPbrMaterial::FDatasmithFacadeUEPbrMaterial(const TCHAR * InElementName)
```

AST · строки 309–311

```
310 Инициализирует — : FDatasmithFacadeBaseMaterial( FDatasmithSceneFactory::CreateUEPbrMaterial( InElementName ) )
311 Пустое тело функции.
```

<a id="sym-940217"></a>

## FDatasmithFacadeUEPbrMaterial::FDatasmithFacadeUEPbrMaterial

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 313 · function

```
FDatasmithFacadeUEPbrMaterial::FDatasmithFacadeUEPbrMaterial(const TSharedRef<IDatasmithUEPbrMaterialElement> & InMaterialRef)
```

AST · строки 313–315

```
314 Инициализирует — : FDatasmithFacadeBaseMaterial( InMaterialRef )
315 Пустое тело функции.
```

<a id="sym-940218"></a>

## FDatasmithFacadeUEPbrMaterial::GetBaseColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 317 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetBaseColor() const
```

AST · строки 317–321

```
319 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
320 Возвращает FDatasmithFacadeExpressionInput( &UEPbrMaterial->GetBaseColor(), UEPbrMaterial )
```

<a id="sym-940219"></a>

## FDatasmithFacadeUEPbrMaterial::GetMetallic

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 323 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetMetallic() const
```

AST · строки 323–327

```
325 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
326 Возвращает FDatasmithFacadeExpressionInput( &UEPbrMaterial->GetMetallic(), UEPbrMaterial )
```

<a id="sym-940220"></a>

## FDatasmithFacadeUEPbrMaterial::GetSpecular

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 329 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetSpecular() const
```

AST · строки 329–333

```
331 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
332 Возвращает FDatasmithFacadeExpressionInput( &UEPbrMaterial->GetSpecular(), UEPbrMaterial )
```

<a id="sym-940221"></a>

## FDatasmithFacadeUEPbrMaterial::GetRoughness

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 335 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetRoughness() const
```

AST · строки 335–339

```
337 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
338 Возвращает FDatasmithFacadeExpressionInput( &UEPbrMaterial->GetRoughness(), UEPbrMaterial )
```

<a id="sym-940222"></a>

## FDatasmithFacadeUEPbrMaterial::GetEmissiveColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 341 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetEmissiveColor() const
```

AST · строки 341–345

```
343 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
344 Возвращает FDatasmithFacadeExpressionInput( &UEPbrMaterial->GetEmissiveColor(), UEPbrMaterial )
```

<a id="sym-940223"></a>

## FDatasmithFacadeUEPbrMaterial::GetOpacity

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 347 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetOpacity() const
```

AST · строки 347–351

```
349 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
350 Возвращает FDatasmithFacadeExpressionInput( &UEPbrMaterial->GetOpacity(), UEPbrMaterial )
```

<a id="sym-940224"></a>

## FDatasmithFacadeUEPbrMaterial::GetNormal

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 353 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetNormal() const
```

AST · строки 353–357

```
355 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
356 Возвращает FDatasmithFacadeExpressionInput( &UEPbrMaterial->GetNormal(), UEPbrMaterial )
```

<a id="sym-940225"></a>

## FDatasmithFacadeUEPbrMaterial::GetRefraction

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 359 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetRefraction() const
```

AST · строки 359–363

```
361 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
362 Возвращает FDatasmithFacadeExpressionInput( &UEPbrMaterial->GetRefraction(), UEPbrMaterial )
```

<a id="sym-940226"></a>

## FDatasmithFacadeUEPbrMaterial::GetAmbientOcclusion

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 365 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetAmbientOcclusion() const
```

AST · строки 365–369

```
367 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
368 Возвращает FDatasmithFacadeExpressionInput( &UEPbrMaterial->GetAmbientOcclusion(), UEPbrMaterial )
```

<a id="sym-940227"></a>

## FDatasmithFacadeUEPbrMaterial::GetClearCoat

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 371 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetClearCoat() const
```

AST · строки 371–375

```
373 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
374 Возвращает FDatasmithFacadeExpressionInput( &UEPbrMaterial->GetClearCoat(), UEPbrMaterial )
```

<a id="sym-940228"></a>

## FDatasmithFacadeUEPbrMaterial::GetClearCoatRoughness

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 377 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetClearCoatRoughness() const
```

AST · строки 377–381

```
379 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
380 Возвращает FDatasmithFacadeExpressionInput( &UEPbrMaterial->GetClearCoatRoughness(), UEPbrMaterial )
```

<a id="sym-940229"></a>

## FDatasmithFacadeUEPbrMaterial::GetWorldPositionOffset

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 383 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetWorldPositionOffset() const
```

AST · строки 383–387

```
385 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
386 Возвращает FDatasmithFacadeExpressionInput( &UEPbrMaterial->GetWorldPositionOffset(), UEPbrMaterial )
```

<a id="sym-940230"></a>

## FDatasmithFacadeUEPbrMaterial::GetMaterialAttributes

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 389 · function

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetMaterialAttributes() const
```

AST · строки 389–393

```
391 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
392 Возвращает FDatasmithFacadeExpressionInput( &UEPbrMaterial->GetMaterialAttributes(), UEPbrMaterial )
```

<a id="sym-940231"></a>

## FDatasmithFacadeUEPbrMaterial::GetBlendMode

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 395 · function

```
int FDatasmithFacadeUEPbrMaterial::GetBlendMode() const
```

AST · строки 395–398

```
397 Возвращает GetDatasmithUEPbrMaterialElement()->GetBlendMode()
```

<a id="sym-940232"></a>

## FDatasmithFacadeUEPbrMaterial::SetBlendMode

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 400 · function

```
void FDatasmithFacadeUEPbrMaterial::SetBlendMode(int bInBlendMode)
```

AST · строки 400–403

```
402 Вызывает GetDatasmithUEPbrMaterialElement()->SetBlendMode( bInBlendMode )
```

<a id="sym-940233"></a>

## FDatasmithFacadeUEPbrMaterial::GetTwoSided

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 405 · function

```
bool FDatasmithFacadeUEPbrMaterial::GetTwoSided() const
```

AST · строки 405–408

```
407 Возвращает GetDatasmithUEPbrMaterialElement()->GetTwoSided()
```

<a id="sym-940234"></a>

## FDatasmithFacadeUEPbrMaterial::SetTwoSided

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 410 · function

```
void FDatasmithFacadeUEPbrMaterial::SetTwoSided(bool bTwoSided)
```

AST · строки 410–413

```
412 Вызывает GetDatasmithUEPbrMaterialElement()->SetTwoSided( bTwoSided )
```

<a id="sym-940235"></a>

## FDatasmithFacadeUEPbrMaterial::GetUseMaterialAttributes

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 415 · function

```
bool FDatasmithFacadeUEPbrMaterial::GetUseMaterialAttributes() const
```

AST · строки 415–418

```
417 Возвращает GetDatasmithUEPbrMaterialElement()->GetUseMaterialAttributes()
```

<a id="sym-940236"></a>

## FDatasmithFacadeUEPbrMaterial::SetUseMaterialAttributes

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 420 · function

```
void FDatasmithFacadeUEPbrMaterial::SetUseMaterialAttributes(bool bInUseMaterialAttributes)
```

AST · строки 420–423

```
422 Вызывает GetDatasmithUEPbrMaterialElement()->SetUseMaterialAttributes( bInUseMaterialAttributes )
```

<a id="sym-940237"></a>

## FDatasmithFacadeUEPbrMaterial::GetMaterialFunctionOnly

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 425 · function

```
bool FDatasmithFacadeUEPbrMaterial::GetMaterialFunctionOnly() const
```

AST · строки 425–428

```
427 Возвращает GetDatasmithUEPbrMaterialElement()->GetMaterialFunctionOnly()
```

<a id="sym-940238"></a>

## FDatasmithFacadeUEPbrMaterial::SetMaterialFunctionOnly

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 430 · function

```
void FDatasmithFacadeUEPbrMaterial::SetMaterialFunctionOnly(bool bInMaterialFunctionOnly)
```

AST · строки 430–433

```
432 Вызывает GetDatasmithUEPbrMaterialElement()->SetMaterialFunctionOnly( bInMaterialFunctionOnly )
```

<a id="sym-940239"></a>

## FDatasmithFacadeUEPbrMaterial::GetOpacityMaskClipValue

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 435 · function

```
float FDatasmithFacadeUEPbrMaterial::GetOpacityMaskClipValue() const
```

AST · строки 435–438

```
437 Возвращает GetDatasmithUEPbrMaterialElement()->GetOpacityMaskClipValue()
```

<a id="sym-940240"></a>

## FDatasmithFacadeUEPbrMaterial::SetOpacityMaskClipValue

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 440 · function

```
void FDatasmithFacadeUEPbrMaterial::SetOpacityMaskClipValue(float InClipValue)
```

AST · строки 440–443

```
442 Вызывает GetDatasmithUEPbrMaterialElement()->SetOpacityMaskClipValue( InClipValue )
```

<a id="sym-940241"></a>

## FDatasmithFacadeUEPbrMaterial::GetExpressionsCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 445 · function

```
int32 FDatasmithFacadeUEPbrMaterial::GetExpressionsCount() const
```

AST · строки 445–448

```
447 Возвращает GetDatasmithUEPbrMaterialElement()->GetExpressionsCount()
```

<a id="sym-940242"></a>

## FDatasmithFacadeUEPbrMaterial::GetNewFacadeExpression

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 450 · function

```
FDatasmithFacadeMaterialExpression * FDatasmithFacadeUEPbrMaterial::GetNewFacadeExpression(int32 Index)
```

AST · строки 450–454

```
452 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterial = GetDatasmithUEPbrMaterialElement();
453 Возвращает CreateFacadeExpression( UEPbrMaterial->GetExpression( Index ), UEPbrMaterial )
```

<a id="sym-940243"></a>

## FDatasmithFacadeUEPbrMaterial::GetExpressionIndex

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 456 · function

```
int32 FDatasmithFacadeUEPbrMaterial::GetExpressionIndex(const FDatasmithFacadeMaterialExpression & Expression) const
```

AST · строки 456–459

```
458 Возвращает GetDatasmithUEPbrMaterialElement()->GetExpressionIndex( Expression.GetMaterialExpression() )
```

<a id="sym-940244"></a>

## FDatasmithFacadeUEPbrMaterial::AddMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 461 · function

```
IDatasmithMaterialExpression * FDatasmithFacadeUEPbrMaterial::AddMaterialExpression(const EDatasmithFacadeMaterialExpressionType ExpressionType)
```

AST · строки 461–464

```
463 Возвращает GetDatasmithUEPbrMaterialElement()->AddMaterialExpression( static_cast<EDatasmithMaterialExpressionType>( ExpressionType ) )
```

<a id="sym-940245"></a>

## FDatasmithFacadeUEPbrMaterial::SetParentLabel

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 466 · function

```
void FDatasmithFacadeUEPbrMaterial::SetParentLabel(const TCHAR * InParentLabel)
```

AST · строки 466–469

```
468 Вызывает GetDatasmithUEPbrMaterialElement()->SetParentLabel( InParentLabel )
```

<a id="sym-940246"></a>

## FDatasmithFacadeUEPbrMaterial::GetParentLabel

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 471 · function

```
const TCHAR * FDatasmithFacadeUEPbrMaterial::GetParentLabel() const
```

AST · строки 471–474

```
473 Возвращает GetDatasmithUEPbrMaterialElement()->GetParentLabel()
```

<a id="sym-940247"></a>

## FDatasmithFacadeUEPbrMaterial::GetDatasmithUEPbrMaterialElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUEPbrMaterial.cpp, строка 476 · function

```
TSharedRef<IDatasmithUEPbrMaterialElement> FDatasmithFacadeUEPbrMaterial::GetDatasmithUEPbrMaterialElement() const
```

AST · строки 476–479

```
478 Возвращает StaticCastSharedRef<IDatasmithUEPbrMaterialElement>( InternalDatasmithElement )
```

<a id="sym-940248"></a>

## FDatasmithFacadeUniqueNameProvider::FDatasmithFacadeUniqueNameProvider

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUtils.cpp, строка 6 · function

```
FDatasmithFacadeUniqueNameProvider::FDatasmithFacadeUniqueNameProvider()
```

AST · строки 6–8

```
7 Инициализирует — :InternalNameProvider(MakeUnique<FDatasmithUniqueNameProvider>())
8 Пустое тело функции.
```

<a id="sym-940249"></a>

## FDatasmithFacadeUniqueNameProvider::GenerateUniqueName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUtils.cpp, строка 11 · function

```
const TCHAR * FDatasmithFacadeUniqueNameProvider::GenerateUniqueName(const TCHAR * BaseName)
```

AST · строки 11–15

```
13 Записывает в CachedGeneratedName значение InternalNameProvider->GenerateUniqueName(BaseName)
14 Возвращает *CachedGeneratedName
```

<a id="sym-940250"></a>

## FDatasmithFacadeUniqueNameProvider::Reserve

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUtils.cpp, строка 17 · function

```
void FDatasmithFacadeUniqueNameProvider::Reserve(int32 NumberOfName)
```

Передаёт управление InternalNameProvider->Reserve с аргументами NumberOfName. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает InternalNameProvider->Reserve(NumberOfName)
```

<a id="sym-940251"></a>

## FDatasmithFacadeUniqueNameProvider::AddExistingName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUtils.cpp, строка 22 · function

```
void FDatasmithFacadeUniqueNameProvider::AddExistingName(const TCHAR * Name)
```

Передаёт управление InternalNameProvider->AddExistingName с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает InternalNameProvider->AddExistingName(Name)
```

<a id="sym-940252"></a>

## FDatasmithFacadeUniqueNameProvider::RemoveExistingName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeUtils.cpp, строка 27 · function

```
void FDatasmithFacadeUniqueNameProvider::RemoveExistingName(const TCHAR * Name)
```

Передаёт управление InternalNameProvider->RemoveExistingName с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает InternalNameProvider->RemoveExistingName(Name)
```

<a id="sym-940253"></a>

## FDatasmithFacadePropertyCapture::FDatasmithFacadePropertyCapture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 7 · function

```
FDatasmithFacadePropertyCapture::FDatasmithFacadePropertyCapture()
```

AST · строки 7–10

```
8 Инициализирует — : FDatasmithFacadeElement(FDatasmithSceneFactory::CreatePropertyCapture())
9 Пустое тело функции.
```

<a id="sym-940254"></a>

## FDatasmithFacadePropertyCapture::FDatasmithFacadePropertyCapture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 12 · function

```
FDatasmithFacadePropertyCapture::FDatasmithFacadePropertyCapture(const TSharedRef<IDatasmithBasePropertyCaptureElement> & InInternalPropertyCapture)
```

AST · строки 12–17

```
14 Инициализирует — : FDatasmithFacadeElement( InInternalPropertyCapture )
16 Пустое тело функции.
```

<a id="sym-940255"></a>

## FDatasmithFacadePropertyCapture::SetPropertyPath

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 19 · function

```
void FDatasmithFacadePropertyCapture::SetPropertyPath(const TCHAR * Path)
```

AST · строки 19–22

```
21 Вызывает GetDatasmithPropertyCapture()->SetPropertyPath(Path)
```

<a id="sym-940256"></a>

## FDatasmithFacadePropertyCapture::GetPropertyPath

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 24 · function

```
const TCHAR * FDatasmithFacadePropertyCapture::GetPropertyPath()
```

AST · строки 24–27

```
26 Возвращает *GetDatasmithPropertyCapture()->GetPropertyPath()
```

<a id="sym-940257"></a>

## FDatasmithFacadePropertyCapture::GetCategory

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 29 · function

```
EDatasmithFacadePropertyCategory FDatasmithFacadePropertyCapture::GetCategory() const
```

AST · строки 29–32

```
31 Возвращает static_cast<EDatasmithFacadePropertyCategory>(GetDatasmithPropertyCapture()->GetCategory())
```

<a id="sym-940258"></a>

## FDatasmithFacadePropertyCapture::GetDatasmithPropertyCapture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 34 · function

```
TSharedRef<IDatasmithBasePropertyCaptureElement> FDatasmithFacadePropertyCapture::GetDatasmithPropertyCapture() const
```

AST · строки 34–37

```
36 Возвращает StaticCastSharedRef<IDatasmithBasePropertyCaptureElement>( InternalDatasmithElement )
```

<a id="sym-940259"></a>

## FDatasmithFacadeActorBinding::FDatasmithFacadeActorBinding

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 39 · function

```
FDatasmithFacadeActorBinding::FDatasmithFacadeActorBinding(FDatasmithFacadeActor * InActorPtr)
```

AST · строки 39–45

```
41 Инициализирует — : FDatasmithFacadeElement(FDatasmithSceneFactory::CreateActorBinding())
44 Вызывает GetDatasmithActorBinding()->SetActor(InActorPtr->GetDatasmithActorElement())
```

<a id="sym-940260"></a>

## FDatasmithFacadeActorBinding::FDatasmithFacadeActorBinding

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 47 · function

```
FDatasmithFacadeActorBinding::FDatasmithFacadeActorBinding(const TSharedRef<IDatasmithActorBindingElement> & InInternalActorBinding)
```

AST · строки 47–52

```
49 Инициализирует — : FDatasmithFacadeElement( InInternalActorBinding )
51 Пустое тело функции.
```

<a id="sym-940261"></a>

## FDatasmithFacadeActorBinding::GetDatasmithActorBinding

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 54 · function

```
TSharedRef<IDatasmithActorBindingElement> FDatasmithFacadeActorBinding::GetDatasmithActorBinding() const
```

AST · строки 54–57

```
56 Возвращает StaticCastSharedRef<IDatasmithActorBindingElement>( InternalDatasmithElement )
```

<a id="sym-940262"></a>

## FDatasmithFacadeActorBinding::AddRelativeLocationCapture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 59 · function

```
void FDatasmithFacadeActorBinding::AddRelativeLocationCapture(double X,double Y,double Z)
```

AST · строки 59–70

```
65 Объявляет — FVector Location(X, Y, Z);
66 Объявляет — TSharedRef<IDatasmithPropertyCaptureElement> LocationProperty = FDatasmithSceneFactory::CreatePropertyCapture();
67 Вызывает LocationProperty->SetCategory(EDatasmithPropertyCategory::RelativeLocation)
68 Вызывает LocationProperty->SetRecordedData((uint8*)&Location, sizeof(FVector))
69 Вызывает GetDatasmithActorBinding()->AddPropertyCapture(LocationProperty)
```

<a id="sym-940263"></a>

## FDatasmithFacadeActorBinding::AddRelativeRotationCapture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 72 · function

```
void FDatasmithFacadeActorBinding::AddRelativeRotationCapture(double Pitch,double Yaw,double Roll)
```

AST · строки 72–83

```
78 Объявляет — FRotator Rotation(Pitch, Yaw, Roll);
79 Объявляет — TSharedRef<IDatasmithPropertyCaptureElement> RotationProperty = FDatasmithSceneFactory::CreatePropertyCapture();
80 Вызывает RotationProperty->SetCategory(EDatasmithPropertyCategory::RelativeRotation)
81 Вызывает RotationProperty->SetRecordedData((uint8*)&Rotation, sizeof(FRotator))
82 Вызывает GetDatasmithActorBinding()->AddPropertyCapture(RotationProperty)
```

<a id="sym-940264"></a>

## FDatasmithFacadeActorBinding::AddRelativeRotationCapture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 85 · function

```
void FDatasmithFacadeActorBinding::AddRelativeRotationCapture(double X,double Y,double Z,double W)
```

AST · строки 85–97

```
92 Объявляет — FRotator Rotation(FQuat(X, Y, Z, W));
93 Объявляет — TSharedRef<IDatasmithPropertyCaptureElement> RotationProperty = FDatasmithSceneFactory::CreatePropertyCapture();
94 Вызывает RotationProperty->SetCategory(EDatasmithPropertyCategory::RelativeRotation)
95 Вызывает RotationProperty->SetRecordedData((uint8*)&Rotation, sizeof(FRotator))
96 Вызывает GetDatasmithActorBinding()->AddPropertyCapture(RotationProperty)
```

<a id="sym-940265"></a>

## FDatasmithFacadeActorBinding::AddRelativeScaleCapture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 99 · function

```
void FDatasmithFacadeActorBinding::AddRelativeScaleCapture(double X,double Y,double Z)
```

AST · строки 99–110

```
105 Объявляет — FVector Scale(X, Y, Z);
106 Объявляет — TSharedRef<IDatasmithPropertyCaptureElement> ScaleProperty = FDatasmithSceneFactory::CreatePropertyCapture();
107 Вызывает ScaleProperty->SetCategory(EDatasmithPropertyCategory::RelativeScale3D)
108 Вызывает ScaleProperty->SetRecordedData((uint8*)&Scale, sizeof(FVector))
109 Вызывает GetDatasmithActorBinding()->AddPropertyCapture(ScaleProperty)
```

<a id="sym-940266"></a>

## FDatasmithFacadeActorBinding::AddRelativeTransformCapture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 112 · function

```
void FDatasmithFacadeActorBinding::AddRelativeTransformCapture(const double InMatrix[16],bool bRowMajor)
```

AST · строки 112–131

```
117 Объявляет — TSharedPtr<IDatasmithActorElement> Actor = GetDatasmithActorBinding()->GetActor();
118 Объявляет — FDatasmithFacadeActor FacadeActor(Actor.ToSharedRef());
121 Объявляет — FTransform Transform = FacadeActor.ConvertTransform(InMatrix, bRowMajor);
124 Объявляет — FVector Scale = Transform.GetScale3D();
125 Объявляет — FVector Location = Transform.GetTranslation();
126 Объявляет — FQuat Rotation = Transform.GetRotation();
128 Вызывает AddRelativeScaleCapture(Scale.X, Scale.Y, Scale.Z)
129 Вызывает AddRelativeLocationCapture(Location.X, Location.Y, Location.Z)
130 Вызывает AddRelativeRotationCapture(Rotation.X, Rotation.Y, Rotation.Z, Rotation.W)
```

<a id="sym-940267"></a>

## FDatasmithFacadeActorBinding::AddVisibilityCapture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 133 · function

```
void FDatasmithFacadeActorBinding::AddVisibilityCapture(bool bInVisibility)
```

AST · строки 133–141

```
137 Объявляет — TSharedRef<IDatasmithPropertyCaptureElement> VisibilityProperty = FDatasmithSceneFactory::CreatePropertyCapture();
138 Вызывает VisibilityProperty->SetCategory(EDatasmithPropertyCategory::Visibility)
139 Вызывает VisibilityProperty->SetRecordedData((uint8*)&bInVisibility, sizeof(bool))
140 Вызывает GetDatasmithActorBinding()->AddPropertyCapture(VisibilityProperty)
```

<a id="sym-940268"></a>

## FDatasmithFacadeActorBinding::AddMaterialCapture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 143 · function

```
void FDatasmithFacadeActorBinding::AddMaterialCapture(FDatasmithFacadeBaseMaterial * InMaterialPtr)
```

AST · строки 143–151

```
147 Объявляет — TSharedRef<IDatasmithObjectPropertyCaptureElement> MaterialProperty = FDatasmithSceneFactory::CreateObjectPropertyCapture();
148 Вызывает MaterialProperty->SetCategory(EDatasmithPropertyCategory::Material)
149 Вызывает MaterialProperty->SetRecordedObject(InMaterialPtr->GetDatasmithBaseMaterial())
150 Вызывает GetDatasmithActorBinding()->AddPropertyCapture(MaterialProperty)
```

<a id="sym-940269"></a>

## FDatasmithFacadeActorBinding::AddPropertyCapture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 153 · function

```
void FDatasmithFacadeActorBinding::AddPropertyCapture(FDatasmithFacadePropertyCapture * InPropertyCapturePtr)
```

AST · строки 153–161

```
157 Если (InPropertyCapturePtr)
159   Вызывает GetDatasmithActorBinding()->AddPropertyCapture(InPropertyCapturePtr->GetDatasmithPropertyCapture())
```

<a id="sym-940270"></a>

## FDatasmithFacadeActorBinding::GetPropertyCapturesCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 163 · function

```
int32 FDatasmithFacadeActorBinding::GetPropertyCapturesCount() const
```

AST · строки 163–166

```
165 Возвращает GetDatasmithActorBinding()->GetPropertyCapturesCount()
```

<a id="sym-940271"></a>

## FDatasmithFacadeActorBinding::GetNewPropertyCapture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 168 · function

```
FDatasmithFacadePropertyCapture * FDatasmithFacadeActorBinding::GetNewPropertyCapture(int32 PropertyCaptureIndex)
```

AST · строки 168–178

```
172 Если (TSharedPtr<IDatasmithBasePropertyCaptureElement> PropertyCaptureElement = GetDatasmithActorBinding()->GetPropertyCapture(PropertyCaptureIndex))
174   Возвращает new FDatasmithFacadePropertyCapture(PropertyCaptureElement.ToSharedRef())
177 Возвращает nullptr
```

<a id="sym-940272"></a>

## FDatasmithFacadeActorBinding::RemovePropertyCapture

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 180 · function

```
void FDatasmithFacadeActorBinding::RemovePropertyCapture(FDatasmithFacadePropertyCapture * InPropertyCapturePtr)
```

AST · строки 180–185

```
184 Вызывает GetDatasmithActorBinding()->RemovePropertyCapture(InPropertyCapturePtr->GetDatasmithPropertyCapture())
```

<a id="sym-940273"></a>

## FDatasmithFacadeVariant::FDatasmithFacadeVariant

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 187 · function

```
FDatasmithFacadeVariant::FDatasmithFacadeVariant(const TCHAR * InElementName)
```

AST · строки 187–192

```
189 Инициализирует — : FDatasmithFacadeElement(FDatasmithSceneFactory::CreateVariant(InElementName))
191 Пустое тело функции.
```

<a id="sym-940274"></a>

## FDatasmithFacadeVariant::FDatasmithFacadeVariant

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 194 · function

```
FDatasmithFacadeVariant::FDatasmithFacadeVariant(const TSharedRef<IDatasmithVariantElement> & InInternalVariant)
```

AST · строки 194–199

```
196 Инициализирует — : FDatasmithFacadeElement( InInternalVariant )
198 Пустое тело функции.
```

<a id="sym-940275"></a>

## FDatasmithFacadeVariant::GetDatasmithVariant

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 201 · function

```
TSharedRef<IDatasmithVariantElement> FDatasmithFacadeVariant::GetDatasmithVariant() const
```

AST · строки 201–204

```
203 Возвращает StaticCastSharedRef<IDatasmithVariantElement>( InternalDatasmithElement )
```

<a id="sym-940276"></a>

## FDatasmithFacadeVariant::AddActorBinding

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 206 · function

```
void FDatasmithFacadeVariant::AddActorBinding(FDatasmithFacadeActorBinding * InActorBindingPtr)
```

AST · строки 206–214

```
210 Если (InActorBindingPtr)
212   Вызывает GetDatasmithVariant()->AddActorBinding(InActorBindingPtr->GetDatasmithActorBinding())
```

<a id="sym-940277"></a>

## FDatasmithFacadeVariant::GetActorBindingsCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 216 · function

```
int32 FDatasmithFacadeVariant::GetActorBindingsCount() const
```

AST · строки 216–219

```
218 Возвращает GetDatasmithVariant()->GetActorBindingsCount()
```

<a id="sym-940278"></a>

## FDatasmithFacadeVariant::GetNewActorBinding

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 221 · function

```
FDatasmithFacadeActorBinding * FDatasmithFacadeVariant::GetNewActorBinding(int32 ActorBindingIndex)
```

AST · строки 221–231

```
225 Если (TSharedPtr<IDatasmithActorBindingElement> ActorBindingElement = GetDatasmithVariant()->GetActorBinding(ActorBindingIndex))
227   Возвращает new FDatasmithFacadeActorBinding(ActorBindingElement.ToSharedRef())
230 Возвращает nullptr
```

<a id="sym-940279"></a>

## FDatasmithFacadeVariant::RemoveActorBinding

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 233 · function

```
void FDatasmithFacadeVariant::RemoveActorBinding(FDatasmithFacadeActorBinding * InActorBindingPtr)
```

AST · строки 233–238

```
237 Вызывает GetDatasmithVariant()->RemoveActorBinding(InActorBindingPtr->GetDatasmithActorBinding())
```

<a id="sym-940280"></a>

## FDatasmithFacadeVariantSet::FDatasmithFacadeVariantSet

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 240 · function

```
FDatasmithFacadeVariantSet::FDatasmithFacadeVariantSet(const TCHAR * InElementName)
```

AST · строки 240–245

```
242 Инициализирует — : FDatasmithFacadeElement(FDatasmithSceneFactory::CreateVariantSet(InElementName))
244 Пустое тело функции.
```

<a id="sym-940281"></a>

## FDatasmithFacadeVariantSet::FDatasmithFacadeVariantSet

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 247 · function

```
FDatasmithFacadeVariantSet::FDatasmithFacadeVariantSet(const TSharedRef<IDatasmithVariantSetElement> & InInternalVariantSet)
```

AST · строки 247–252

```
249 Инициализирует — : FDatasmithFacadeElement( InInternalVariantSet )
251 Пустое тело функции.
```

<a id="sym-940282"></a>

## FDatasmithFacadeVariantSet::GetDatasmithVariantSet

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 254 · function

```
TSharedRef<IDatasmithVariantSetElement> FDatasmithFacadeVariantSet::GetDatasmithVariantSet() const
```

AST · строки 254–257

```
256 Возвращает StaticCastSharedRef<IDatasmithVariantSetElement>( InternalDatasmithElement )
```

<a id="sym-940283"></a>

## FDatasmithFacadeVariantSet::AddVariant

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 259 · function

```
void FDatasmithFacadeVariantSet::AddVariant(FDatasmithFacadeVariant * InVariantPtr)
```

AST · строки 259–267

```
263 Если (InVariantPtr)
265   Вызывает GetDatasmithVariantSet()->AddVariant(InVariantPtr->GetDatasmithVariant())
```

<a id="sym-940284"></a>

## FDatasmithFacadeVariantSet::GetVariantsCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 269 · function

```
int32 FDatasmithFacadeVariantSet::GetVariantsCount() const
```

AST · строки 269–272

```
271 Возвращает GetDatasmithVariantSet()->GetVariantsCount()
```

<a id="sym-940285"></a>

## FDatasmithFacadeVariantSet::GetNewVariant

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 274 · function

```
FDatasmithFacadeVariant * FDatasmithFacadeVariantSet::GetNewVariant(int32 VariantIndex)
```

AST · строки 274–284

```
278 Если (TSharedPtr<IDatasmithVariantElement> VariantElement = GetDatasmithVariantSet()->GetVariant(VariantIndex))
280   Возвращает new FDatasmithFacadeVariant(VariantElement.ToSharedRef())
283 Возвращает nullptr
```

<a id="sym-940286"></a>

## FDatasmithFacadeVariantSet::RemoveVariant

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 286 · function

```
void FDatasmithFacadeVariantSet::RemoveVariant(FDatasmithFacadeVariant * InVariantPtr)
```

AST · строки 286–291

```
290 Вызывает GetDatasmithVariantSet()->RemoveVariant(InVariantPtr->GetDatasmithVariant())
```

<a id="sym-940287"></a>

## FDatasmithFacadeLevelVariantSets::FDatasmithFacadeLevelVariantSets

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 293 · function

```
FDatasmithFacadeLevelVariantSets::FDatasmithFacadeLevelVariantSets(const TCHAR * InElementName)
```

AST · строки 293–298

```
295 Инициализирует — : FDatasmithFacadeElement(FDatasmithSceneFactory::CreateLevelVariantSets(InElementName))
297 Пустое тело функции.
```

<a id="sym-940288"></a>

## FDatasmithFacadeLevelVariantSets::FDatasmithFacadeLevelVariantSets

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 300 · function

```
FDatasmithFacadeLevelVariantSets::FDatasmithFacadeLevelVariantSets(const TSharedRef<IDatasmithLevelVariantSetsElement> & InInternalLevelVariantsSet)
```

AST · строки 300–305

```
302 Инициализирует — : FDatasmithFacadeElement( InInternalLevelVariantsSet )
304 Пустое тело функции.
```

<a id="sym-940289"></a>

## FDatasmithFacadeLevelVariantSets::GetDatasmithLevelVariantSets

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 307 · function

```
TSharedRef<IDatasmithLevelVariantSetsElement> FDatasmithFacadeLevelVariantSets::GetDatasmithLevelVariantSets() const
```

AST · строки 307–310

```
309 Возвращает StaticCastSharedRef<IDatasmithLevelVariantSetsElement>( InternalDatasmithElement )
```

<a id="sym-940290"></a>

## FDatasmithFacadeLevelVariantSets::AddVariantSet

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 312 · function

```
void FDatasmithFacadeLevelVariantSets::AddVariantSet(FDatasmithFacadeVariantSet * InVariantSetPtr)
```

AST · строки 312–320

```
316 Если (InVariantSetPtr)
318   Вызывает GetDatasmithLevelVariantSets()->AddVariantSet(InVariantSetPtr->GetDatasmithVariantSet())
```

<a id="sym-940291"></a>

## FDatasmithFacadeLevelVariantSets::GetVariantSetsCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 322 · function

```
int32 FDatasmithFacadeLevelVariantSets::GetVariantSetsCount() const
```

AST · строки 322–325

```
324 Возвращает GetDatasmithLevelVariantSets()->GetVariantSetsCount()
```

<a id="sym-940292"></a>

## FDatasmithFacadeLevelVariantSets::GetNewVariantSet

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 327 · function

```
FDatasmithFacadeVariantSet * FDatasmithFacadeLevelVariantSets::GetNewVariantSet(int32 VariantSetIndex)
```

AST · строки 327–337

```
331 Если (TSharedPtr<IDatasmithVariantSetElement> VariantSetElement = GetDatasmithLevelVariantSets()->GetVariantSet(VariantSetIndex))
333   Возвращает new FDatasmithFacadeVariantSet(VariantSetElement.ToSharedRef())
336 Возвращает nullptr
```

<a id="sym-940293"></a>

## FDatasmithFacadeLevelVariantSets::RemoveVariantSet

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeVariant.cpp, строка 339 · function

```
void FDatasmithFacadeLevelVariantSets::RemoveVariantSet(FDatasmithFacadeVariantSet * InVariantSetPtr)
```

AST · строки 339–344

```
343 Вызывает GetDatasmithLevelVariantSets()->RemoveVariantSet(InVariantSetPtr->GetDatasmithVariantSet())
```

<a id="sym-940294"></a>

## FDatasmithFacadeDirectLink::Init

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeDirectLink.cpp, строка 16 · function

```
bool FDatasmithFacadeDirectLink::Init()
```

Возвращает результат Init с аргументами false, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает Init(false, nullptr)
```

<a id="sym-940295"></a>

## FDatasmithFacadeDirectLink::Init

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeDirectLink.cpp, строка 21 · function

```
bool FDatasmithFacadeDirectLink::Init(bool bUseDatasmithExporterUI,const TCHAR * RemoteEngineDirPath)
```

AST · строки 21–44

```
23 Объявляет — FDatasmithExporterManager::FInitOptions Options;
24 Записывает в Options.bEnableMessaging значение true
25 Записывает в Options.bSuppressLogs значение false
26 Записывает в Options.bUseDatasmithExporterUI значение bUseDatasmithExporterUI
27 Записывает в Options.RemoteEngineDirPath значение RemoteEngineDirPath
30 Если (!FDatasmithExporterManager::Initialize(Options))
32   Вызывает UE_LOGF(LogDatasmithFacade, Error, "Fail to initialize FDatasmithExporterManager")
33   Возвращает false
36 Если (int32 ErrorCode = FDatasmithDirectLink::ValidateCommunicationSetup())
38   Вызывает UE_LOGF(LogDatasmithFacade, Error, "Communication setup issue: ErrorCode=%d", ErrorCode)
39   Возвращает false
42 Вызывает UE_LOGF(LogDatasmithFacade, Display, "FDatasmithFacadeDirectLink Init OK")
43 Возвращает true
```

<a id="sym-940296"></a>

## FDatasmithFacadeDirectLink::Shutdown

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeDirectLink.cpp, строка 46 · function

```
bool FDatasmithFacadeDirectLink::Shutdown()
```

AST · строки 46–51

```
48 Вызывает FDatasmithDirectLink::Shutdown()
49 Вызывает FDatasmithExporterManager::Shutdown()
50 Возвращает true
```

<a id="sym-940297"></a>

## FDatasmithFacadeDirectLink::InitializeForScene

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeDirectLink.cpp, строка 53 · function

```
bool FDatasmithFacadeDirectLink::InitializeForScene(FDatasmithFacadeScene * FacadeScene)
```

AST · строки 53–61

```
55 Если (FacadeScene)
57   Объявляет — TSharedRef<IDatasmithScene> Scene = FacadeScene->GetScene();
58   Возвращает Impl.InitializeForScene(Scene)
60 Возвращает false
```

<a id="sym-940298"></a>

## FDatasmithFacadeDirectLink::UpdateScene

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeDirectLink.cpp, строка 63 · function

```
bool FDatasmithFacadeDirectLink::UpdateScene(FDatasmithFacadeScene * FacadeScene)
```

AST · строки 63–71

```
65 Если (FacadeScene)
67   Объявляет — TSharedRef<IDatasmithScene> Scene = FacadeScene->GetScene();
68   Возвращает Impl.UpdateScene(Scene)
70 Возвращает false
```

<a id="sym-940299"></a>

## FDatasmithFacadeDirectLink::CloseCurrentSource

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeDirectLink.cpp, строка 73 · function

```
void FDatasmithFacadeDirectLink::CloseCurrentSource()
```

Передаёт управление Impl.CloseCurrentSource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Impl.CloseCurrentSource()
```

<a id="sym-940300"></a>

## FDatasmithFacadeDirectLink::AddEndpointObserver

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeDirectLink.cpp, строка 78 · function

```
void FDatasmithFacadeDirectLink::AddEndpointObserver(FDatasmithFacadeEndpointObserver * Observer)
```

AST · строки 78–84

```
80 Если (Observer)
82   Вызывает Impl.GetEnpoint()->AddEndpointObserver(&*Observer->GetObserver())
```

<a id="sym-940301"></a>

## FDatasmithFacadeDirectLink::RemoveEndpointObserver

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeDirectLink.cpp, строка 86 · function

```
void FDatasmithFacadeDirectLink::RemoveEndpointObserver(FDatasmithFacadeEndpointObserver * Observer)
```

AST · строки 86–92

```
88 Если (Observer)
90   Вызывает Impl.GetEnpoint()->RemoveEndpointObserver(&*Observer->GetObserver())
```

<a id="sym-940302"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetNewDestination

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeEndpointObserver.cpp, строка 7 · function

```
FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointId * FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetNewDestination(int32 Index) const
```

Границы Ctags · строки 7–14

```
9 Если (EndpointInfo.Destinations.IsValidIndex(Index))
11   Возвращает new FDatasmithFacadeDataPointId(EndpointInfo.Destinations[Index])
13 Возвращает nullptr
```

<a id="sym-940303"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetNewSource

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeEndpointObserver.cpp, строка 16 · function

```
FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointId * FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetNewSource(int32 Index) const
```

Границы Ctags · строки 16–23

```
18 Если (EndpointInfo.Sources.IsValidIndex(Index))
20   Возвращает new FDatasmithFacadeDataPointId(EndpointInfo.Sources[Index])
22 Возвращает nullptr
```

<a id="sym-940304"></a>

## FDatasmithFacadeRawInfo::GetNewEndpointInfo

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeEndpointObserver.cpp, строка 25 · function

```
FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo * FDatasmithFacadeRawInfo::GetNewEndpointInfo(const FMessageAddress * MessageAddress) const
```

AST · строки 25–34

```
27 Объявляет — const DirectLink::FRawInfo::FEndpointInfo* EndPointInfo = MessageAddress ? RawInfo.EndpointsInfo.Find(*MessageAddress) : nullptr;
29 Если (EndPointInfo)
31   Возвращает new FDatasmithFacadeEndpointInfo(*EndPointInfo)
33 Возвращает nullptr
```

<a id="sym-940305"></a>

## FDatasmithFacadeRawInfo::GetNewDataPointsInfo

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeEndpointObserver.cpp, строка 36 · function

```
FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointInfo * FDatasmithFacadeRawInfo::GetNewDataPointsInfo(const FGuid * Id) const
```

AST · строки 36–45

```
38 Объявляет — const DirectLink::FRawInfo::FDataPointInfo* DataPointInfo = Id ? RawInfo.DataPointsInfo.Find(*Id) : nullptr;
40 Если (DataPointInfo)
42   Возвращает new FDatasmithFacadeDataPointInfo(*DataPointInfo)
44 Возвращает nullptr
```

<a id="sym-940306"></a>

## FDatasmithFacadeRawInfo::GetNewStreamInfo

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeEndpointObserver.cpp, строка 47 · function

```
FDatasmithFacadeRawInfo::FDatasmithFacadeStreamInfo * FDatasmithFacadeRawInfo::GetNewStreamInfo(int32 Index) const
```

AST · строки 47–54

```
49 Если (RawInfo.StreamsInfo.IsValidIndex(Index))
51   Возвращает new FDatasmithFacadeStreamInfo(RawInfo.StreamsInfo[Index])
53 Возвращает nullptr
```

<a id="sym-940307"></a>

## FDatasmithFacadeEndpointObserver::FDatasmithFacadeEndpointObserver

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeEndpointObserver.cpp, строка 56 · function

```
FDatasmithFacadeEndpointObserver::FDatasmithFacadeEndpointObserver()
```

AST · строки 56–58

```
57 Инициализирует — : ObserverImpl(MakeShared<FDatasmithFacadeEndpointObserverImpl>())
58 Пустое тело функции.
```

<a id="sym-940308"></a>

## FDatasmithFacadeEndpointObserver::RegisterOnStateChangedDelegateInternal

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeEndpointObserver.cpp, строка 60 · function

```
void FDatasmithFacadeEndpointObserver::RegisterOnStateChangedDelegateInternal(FDatasmithFacadeEndpointObserver::OnStateChangedDelegate InOnStateChangedDelegate)
```

Передаёт управление ObserverImpl->RegisterOnStateChangedDelegate с аргументами InOnStateChangedDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает ObserverImpl->RegisterOnStateChangedDelegate(InOnStateChangedDelegate)
```

<a id="sym-940309"></a>

## FDatasmithFacadeEndpointObserver::UnregisterOnStateChangedDelegateInternal

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeEndpointObserver.cpp, строка 65 · function

```
void FDatasmithFacadeEndpointObserver::UnregisterOnStateChangedDelegateInternal(FDatasmithFacadeEndpointObserver::OnStateChangedDelegate InOnStateChangedDelegate)
```

Передаёт управление ObserverImpl->UnregisterOnStateChangedDelegate с аргументами InOnStateChangedDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает ObserverImpl->UnregisterOnStateChangedDelegate(InOnStateChangedDelegate)
```

<a id="sym-940310"></a>

## FDatasmithFacadeEndpointObserverImpl::OnStateChanged

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeEndpointObserverImpl.h, строка 12 · function

```
void FDatasmithFacadeEndpointObserverImpl::OnStateChanged(const DirectLink::FRawInfo & RawInfo)
```

AST · строки 12–19

```
14 Если (OnStateChangedPtr)
17   Вызывает OnStateChangedPtr(new FDatasmithFacadeRawInfo(RawInfo))
```

<a id="sym-940311"></a>

## FDatasmithFacadeEndpointObserverImpl::RegisterOnStateChangedDelegate

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeEndpointObserverImpl.h, строка 21 · function

```
void FDatasmithFacadeEndpointObserverImpl::RegisterOnStateChangedDelegate(FDatasmithFacadeEndpointObserver::OnStateChangedDelegate InOnStateChangedDelegate)
```

AST · строки 21–27

```
23 Если (ensure(!OnStateChangedPtr))
25   Записывает в OnStateChangedPtr значение InOnStateChangedDelegate
```

<a id="sym-940312"></a>

## FDatasmithFacadeEndpointObserverImpl::UnregisterOnStateChangedDelegate

Source/Developer/Datasmith/DatasmithFacade/Private/DirectLink/DatasmithFacadeEndpointObserverImpl.h, строка 29 · function

```
void FDatasmithFacadeEndpointObserverImpl::UnregisterOnStateChangedDelegate(FDatasmithFacadeEndpointObserver::OnStateChangedDelegate InOnStateChangedDelegate)
```

AST · строки 29–35

```
31 Если (ensure(OnStateChangedPtr == InOnStateChangedDelegate))
33   Записывает в OnStateChangedPtr значение nullptr
```

<a id="sym-940313"></a>

## FDatasmithFacadeActor::FDatasmithFacadeActor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 31 · prototype

```
FDatasmithFacadeActor::FDatasmithFacadeActor(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939785)

<a id="sym-940314"></a>

## FDatasmithFacadeActor::~FDatasmithFacadeActor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 35 · function

```
FDatasmithFacadeActor::~FDatasmithFacadeActor()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-940315"></a>

## FDatasmithFacadeActor::SetWorldTransform

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 37 · prototype

```
void FDatasmithFacadeActor::SetWorldTransform(const double InWorldMatrix[16],bool bRowMajor=false)
```

[Разбор связанной реализации](symbols-0940.md#sym-939787)

<a id="sym-940316"></a>

## FDatasmithFacadeActor::SetWorldTransform

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 42 · function

```
void FDatasmithFacadeActor::SetWorldTransform(const float InWorldMatrix[16],bool bRowMajor=false)
```

AST · строки 42–53

```
47 Объявляет — double InMatrixD[16];
48 Цикл — for(int I = 0; I < 16; ++I)
50   Записывает в InMatrixD[I] значение InWorldMatrix[I]
52 Вызывает SetWorldTransform(InMatrixD, bRowMajor)
```

<a id="sym-940317"></a>

## FDatasmithFacadeActor::SetScale

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 55 · prototype

```
void FDatasmithFacadeActor::SetScale(double X,double Y,double Z)
```

[Разбор связанной реализации](symbols-0940.md#sym-939788)

<a id="sym-940318"></a>

## FDatasmithFacadeActor::GetScale

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 61 · prototype

```
void FDatasmithFacadeActor::GetScale(double & OutX,double & OutY,double & OutZ) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939789)

<a id="sym-940319"></a>

## FDatasmithFacadeActor::SetRotation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 67 · prototype

```
void FDatasmithFacadeActor::SetRotation(double Pitch,double Yaw,double Roll)
```

[Разбор связанной реализации](symbols-0940.md#sym-939790)

<a id="sym-940320"></a>

## FDatasmithFacadeActor::GetRotation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 73 · prototype

```
void FDatasmithFacadeActor::GetRotation(double & OutPitch,double & OutYaw,double & OutRoll) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939791)

<a id="sym-940321"></a>

## FDatasmithFacadeActor::SetRotation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 79 · prototype

```
void FDatasmithFacadeActor::SetRotation(double X,double Y,double Z,double W)
```

[Разбор связанной реализации](symbols-0940.md#sym-939792)

<a id="sym-940322"></a>

## FDatasmithFacadeActor::GetRotation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 86 · prototype

```
void FDatasmithFacadeActor::GetRotation(double & OutX,double & OutY,double & OutZ,double & OutW) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939793)

<a id="sym-940323"></a>

## FDatasmithFacadeActor::SetTranslation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 93 · prototype

```
void FDatasmithFacadeActor::SetTranslation(double X,double Y,double Z)
```

[Разбор связанной реализации](symbols-0940.md#sym-939794)

<a id="sym-940324"></a>

## FDatasmithFacadeActor::GetTranslation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 99 · prototype

```
void FDatasmithFacadeActor::GetTranslation(double & OutX,double & OutY,double & OutZ) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939795)

<a id="sym-940325"></a>

## FDatasmithFacadeActor::SetLayer

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 106 · prototype

```
void FDatasmithFacadeActor::SetLayer(const TCHAR * InLayerName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939796)

Комментарий исходника

```
Set the layer of the Datasmith actor.
```

<a id="sym-940326"></a>

## FDatasmithFacadeActor::GetLayer

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 111 · prototype

```
const TCHAR * FDatasmithFacadeActor::GetLayer() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939797)

Комментарий исходника

```
Get the layer of the Datasmith actor.
```

<a id="sym-940327"></a>

## FDatasmithFacadeActor::AddTag

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 114 · prototype

```
void FDatasmithFacadeActor::AddTag(const TCHAR * InTag)
```

[Разбор связанной реализации](symbols-0940.md#sym-939798)

Комментарий исходника

```
Add a new tag to the Datasmith actor.
```

<a id="sym-940328"></a>

## FDatasmithFacadeActor::ResetTags

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 119 · prototype

```
void FDatasmithFacadeActor::ResetTags()
```

[Разбор связанной реализации](symbols-0940.md#sym-939799)

Комментарий исходника

```
Remove all Tags on the Actor element
```

<a id="sym-940329"></a>

## FDatasmithFacadeActor::GetTagsCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 122 · prototype

```
int32 FDatasmithFacadeActor::GetTagsCount() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939800)

Комментарий исходника

```
Get the number of tags attached to an Actor element
```

<a id="sym-940330"></a>

## FDatasmithFacadeActor::GetTag

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 125 · prototype

```
const TCHAR * FDatasmithFacadeActor::GetTag(int32 TagIndex) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939801)

Комментарий исходника

```
Get the 'TagIndex'th tag of an Actor element
```

<a id="sym-940331"></a>

## FDatasmithFacadeActor::IsComponent

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 130 · prototype

```
bool FDatasmithFacadeActor::IsComponent() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939802)

Комментарий исходника

```
Get whether or not the Datasmith actor is a component when used in a hierarchy.
```

<a id="sym-940332"></a>

## FDatasmithFacadeActor::SetIsComponent

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 133 · prototype

```
void FDatasmithFacadeActor::SetIsComponent(bool bInIsComponent)
```

[Разбор связанной реализации](symbols-0940.md#sym-939803)

Комментарий исходника

```
Set whether or not the Datasmith actor is a component when used in a hierarchy.
```

<a id="sym-940333"></a>

## FDatasmithFacadeActor::AddChild

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 138 · prototype

```
void FDatasmithFacadeActor::AddChild(FDatasmithFacadeActor * InChildActorPtr)
```

[Разбор связанной реализации](symbols-0940.md#sym-939811)

Комментарий исходника

```
Add a new child to the Datasmith actor.
```

<a id="sym-940334"></a>

## FDatasmithFacadeActor::GetChildrenCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 143 · prototype

```
int32 FDatasmithFacadeActor::GetChildrenCount() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939812)

Комментарий исходника

```
Get the number of children on this actor
```

<a id="sym-940335"></a>

## FDatasmithFacadeActor::GetNewChild

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 150 · prototype

```
FDatasmithFacadeActor * FDatasmithFacadeActor::GetNewChild(int32 InIndex)
```

[Разбор связанной реализации](symbols-0940.md#sym-939813)

Комментарий исходника

```
Returns a new FDatasmithFacadeActor pointing to the InIndex-th child of the mesh actor
If there is no child at the given index, returned value is nullptr.
The caller is responsible of deleting the returned object pointer.
```

<a id="sym-940336"></a>

## FDatasmithFacadeActor::RemoveChild

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 154 · prototype

```
void FDatasmithFacadeActor::RemoveChild(FDatasmithFacadeActor * InChild)
```

[Разбор связанной реализации](symbols-0940.md#sym-939814)

<a id="sym-940337"></a>

## FDatasmithFacadeActor::GetNewParentActor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 163 · function

```
FDatasmithFacadeActor * FDatasmithFacadeActor::GetNewParentActor() const
```

AST · строки 163–166

```
165 Возвращает GetNewFacadeActorFromSharedPtr( GetDatasmithActorElement()->GetParentActor() )
```

<a id="sym-940338"></a>

## FDatasmithFacadeActor::SetVisibility

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 169 · prototype

```
void FDatasmithFacadeActor::SetVisibility(bool bInVisibility)
```

[Разбор связанной реализации](symbols-0940.md#sym-939804)

Комментарий исходника

```
Get a mesh actor's visibility
```

<a id="sym-940339"></a>

## FDatasmithFacadeActor::GetVisibility

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 174 · prototype

```
bool FDatasmithFacadeActor::GetVisibility() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939805)

Комментарий исходника

```
Set a mesh actor's visibility
```

<a id="sym-940340"></a>

## FDatasmithFacadeActor::SetCastShadow

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 176 · prototype

```
void FDatasmithFacadeActor::SetCastShadow(bool bInCastShadow)
```

[Разбор связанной реализации](symbols-0940.md#sym-939806)

<a id="sym-940341"></a>

## FDatasmithFacadeActor::GetCastShadow

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 180 · prototype

```
bool FDatasmithFacadeActor::GetCastShadow() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939807)

<a id="sym-940342"></a>

## FDatasmithFacadeActor::GetActorType

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 182 · prototype

```
EActorType FDatasmithFacadeActor::GetActorType() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939808)

<a id="sym-940343"></a>

## FDatasmithFacadeActor::FDatasmithFacadeActor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 188 · prototype

```
FDatasmithFacadeActor::FDatasmithFacadeActor(const TSharedRef<IDatasmithActorElement> & InInternalActor)
```

[Разбор связанной реализации](symbols-0940.md#sym-939786)

<a id="sym-940344"></a>

## FDatasmithFacadeActor::GetActorType

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 192 · prototype

```
EActorType FDatasmithFacadeActor::GetActorType(const TSharedPtr<const IDatasmithActorElement> & InActor)
```

[Разбор связанной реализации](symbols-0940.md#sym-939809)

<a id="sym-940345"></a>

## FDatasmithFacadeActor::GetNewFacadeActorFromSharedPtr

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 196 · prototype

```
FDatasmithFacadeActor * FDatasmithFacadeActor::GetNewFacadeActorFromSharedPtr(const TSharedPtr<IDatasmithActorElement> & InActor)
```

[Разбор связанной реализации](symbols-0940.md#sym-939810)

<a id="sym-940346"></a>

## FDatasmithFacadeActor::ConvertTransform

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 201 · prototype

```
FTransform FDatasmithFacadeActor::ConvertTransform(const double InSourceMatrix[16],bool bRowMajor) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939815)

Комментарий исходника

```
Convert a source matrix into a Datasmith actor transform.
```

<a id="sym-940347"></a>

## FDatasmithFacadeActor::GetDatasmithActorElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActor.h, строка 206 · prototype

```
TSharedRef<IDatasmithActorElement> FDatasmithFacadeActor::GetDatasmithActorElement() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939816)

<a id="sym-940348"></a>

## FDatasmithFacadeActorCamera::FDatasmithFacadeActorCamera

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 14 · prototype

```
FDatasmithFacadeActorCamera::FDatasmithFacadeActorCamera(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939817)

<a id="sym-940349"></a>

## FDatasmithFacadeActorCamera::~FDatasmithFacadeActorCamera

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 18 · function

```
FDatasmithFacadeActorCamera::~FDatasmithFacadeActorCamera()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-940350"></a>

## FDatasmithFacadeActorCamera::SetCameraPosition

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 21 · prototype

```
void FDatasmithFacadeActorCamera::SetCameraPosition(double InX,double InY,double InZ)
```

[Разбор связанной реализации](symbols-0940.md#sym-939819)

Комментарий исходника

```
Set the world position of the Datasmith camera actor.
```

<a id="sym-940351"></a>

## FDatasmithFacadeActorCamera::SetCameraRotation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 28 · prototype

```
void FDatasmithFacadeActorCamera::SetCameraRotation(double InForwardX,double InForwardY,double InForwardZ,double InUpX,double InUpY,double InUpZ)
```

[Разбор связанной реализации](symbols-0940.md#sym-939820)

Комментарий исходника

```
Set the world rotation of the Datasmith camera actor with the camera world forward and up directions.
```

<a id="sym-940352"></a>

## FDatasmithFacadeActorCamera::SetSensorWidth

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 38 · prototype

```
void FDatasmithFacadeActorCamera::SetSensorWidth(float InSensorWidth)
```

[Разбор связанной реализации](symbols-0940.md#sym-939821)

Комментарий исходника

```
Set the sensor width of the Datasmith camera.
```

<a id="sym-940353"></a>

## FDatasmithFacadeActorCamera::GetSensorWidth

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 43 · prototype

```
float FDatasmithFacadeActorCamera::GetSensorWidth() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939822)

Комментарий исходника

```
Get camera sensor width
```

<a id="sym-940354"></a>

## FDatasmithFacadeActorCamera::SetAspectRatio

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 46 · prototype

```
void FDatasmithFacadeActorCamera::SetAspectRatio(float InAspectRatio)
```

[Разбор связанной реализации](symbols-0940.md#sym-939823)

Комментарий исходника

```
Set the aspect ratio of the Datasmith camera.
```

<a id="sym-940355"></a>

## FDatasmithFacadeActorCamera::GetAspectRatio

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 51 · prototype

```
float FDatasmithFacadeActorCamera::GetAspectRatio() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939824)

Комментарий исходника

```
Get Datasmith camera aspect ratio (width/height)
```

<a id="sym-940356"></a>

## FDatasmithFacadeActorCamera::SetFocusDistance

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 54 · prototype

```
void FDatasmithFacadeActorCamera::SetFocusDistance(float InTargetX,float InTargetY,float InTargetZ)
```

[Разбор связанной реализации](symbols-0940.md#sym-939825)

Комментарий исходника

```
Set the Datasmith camera focus distance with the current camera world position and a target world position.
```

<a id="sym-940357"></a>

## FDatasmithFacadeActorCamera::SetFocusDistance

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 61 · prototype

```
void FDatasmithFacadeActorCamera::SetFocusDistance(float InFocusDistance)
```

[Разбор связанной реализации](symbols-0940.md#sym-939826)

Комментарий исходника

```
Set the Datasmith camera focus distance.
```

<a id="sym-940358"></a>

## FDatasmithFacadeActorCamera::GetFocusDistance

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 66 · prototype

```
float FDatasmithFacadeActorCamera::GetFocusDistance() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939827)

Комментарий исходника

```
Get camera focus distance
```

<a id="sym-940359"></a>

## FDatasmithFacadeActorCamera::SetFocalLength

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 69 · prototype

```
void FDatasmithFacadeActorCamera::SetFocalLength(float InFocalLength)
```

[Разбор связанной реализации](symbols-0940.md#sym-939828)

Комментарий исходника

```
Set the Datasmith camera focal length.
```

<a id="sym-940360"></a>

## FDatasmithFacadeActorCamera::SetFocalLength

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 74 · prototype

```
void FDatasmithFacadeActorCamera::SetFocalLength(float InFOV,bool bInVerticalFOV)
```

[Разбор связанной реализации](symbols-0940.md#sym-939829)

Комментарий исходника

```
Set the Datasmith camera focal length.
```

<a id="sym-940361"></a>

## FDatasmithFacadeActorCamera::GetFocalLength

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 80 · prototype

```
float FDatasmithFacadeActorCamera::GetFocalLength() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939830)

Комментарий исходника

```
Get camera focal length in millimeters
```

<a id="sym-940362"></a>

## FDatasmithFacadeActorCamera::SetLookAtActor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 83 · prototype

```
void FDatasmithFacadeActorCamera::SetLookAtActor(const TCHAR * InActorName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939831)

Комментарий исходника

```
Set the Datasmith camera look-at actor.
```

<a id="sym-940363"></a>

## FDatasmithFacadeActorCamera::GetLookAtActor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 88 · prototype

```
const TCHAR * FDatasmithFacadeActorCamera::GetLookAtActor() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939832)

Комментарий исходника

```
Get the Datasmith camera look-at actor.
```

<a id="sym-940364"></a>

## FDatasmithFacadeActorCamera::SetLookAtAllowRoll

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 91 · prototype

```
void FDatasmithFacadeActorCamera::SetLookAtAllowRoll(bool bInAllow)
```

[Разбор связанной реализации](symbols-0940.md#sym-939833)

Комментарий исходника

```
Set the Datasmith camera look-at roll allowed state.
```

<a id="sym-940365"></a>

## FDatasmithFacadeActorCamera::GetLookAtAllowRoll

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 96 · prototype

```
bool FDatasmithFacadeActorCamera::GetLookAtAllowRoll() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939834)

Комментарий исходника

```
Get the Datasmith camera look-at actor.
```

<a id="sym-940366"></a>

## FDatasmithFacadeActorCamera::GetEnableDepthOfField

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 99 · prototype

```
bool FDatasmithFacadeActorCamera::GetEnableDepthOfField() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939836)

Комментарий исходника

```
The focus method of the camera, either None (no DoF) or Manual
```

<a id="sym-940367"></a>

## FDatasmithFacadeActorCamera::SetEnableDepthOfField

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 102 · prototype

```
void FDatasmithFacadeActorCamera::SetEnableDepthOfField(bool bInEnableDepthOfField)
```

[Разбор связанной реализации](symbols-0940.md#sym-939835)

Комментарий исходника

```
The focus method of the camera, either None (no DoF) or Manual
```

<a id="sym-940368"></a>

## FDatasmithFacadeActorCamera::GetFStop

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 107 · prototype

```
float FDatasmithFacadeActorCamera::GetFStop() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939837)

Комментарий исходника

```
Get camera FStop also known as FNumber
```

<a id="sym-940369"></a>

## FDatasmithFacadeActorCamera::SetFStop

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 110 · prototype

```
void FDatasmithFacadeActorCamera::SetFStop(float InFStop)
```

[Разбор связанной реализации](symbols-0940.md#sym-939838)

Комментарий исходника

```
Set camera FStop also known as FNumber
```

<a id="sym-940370"></a>

## FDatasmithFacadeActorCamera::FDatasmithFacadeActorCamera

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 118 · prototype

```
FDatasmithFacadeActorCamera::FDatasmithFacadeActorCamera(const TSharedRef<IDatasmithCameraActorElement> & InInternalElement)
```

[Разбор связанной реализации](symbols-0940.md#sym-939818)

<a id="sym-940371"></a>

## FDatasmithFacadeActorCamera::GetDatasmithActorCameraElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorCamera.h, строка 122 · prototype

```
TSharedRef<IDatasmithCameraActorElement> FDatasmithFacadeActorCamera::GetDatasmithActorCameraElement() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939839)

<a id="sym-940372"></a>

## FDatasmithFacadeActorLight::~FDatasmithFacadeActorLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 15 · function

```
FDatasmithFacadeActorLight::~FDatasmithFacadeActorLight()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-940373"></a>

## FDatasmithFacadeActorLight::IsEnabled

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 18 · prototype

```
bool FDatasmithFacadeActorLight::IsEnabled() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939841)

Комментарий исходника

```
Return true on light enabled, false otherwise
```

<a id="sym-940374"></a>

## FDatasmithFacadeActorLight::SetEnabled

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 21 · prototype

```
void FDatasmithFacadeActorLight::SetEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0940.md#sym-939842)

Комментарий исходника

```
Set enable property of the light
```

<a id="sym-940375"></a>

## FDatasmithFacadeActorLight::GetIntensity

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 26 · prototype

```
double FDatasmithFacadeActorLight::GetIntensity() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939843)

Комментарий исходника

```
Get light intensity
```

<a id="sym-940376"></a>

## FDatasmithFacadeActorLight::SetIntensity

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 29 · prototype

```
void FDatasmithFacadeActorLight::SetIntensity(double Intensity)
```

[Разбор связанной реализации](symbols-0940.md#sym-939844)

Комментарий исходника

```
Set light intensity
```

<a id="sym-940377"></a>

## FDatasmithFacadeActorLight::GetColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 34 · prototype

```
void FDatasmithFacadeActorLight::GetColor(uint8 & OutR,uint8 & OutG,uint8 & OutB,uint8 & OutA) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939845)

Комментарий исходника

```
Get light color in sRGB mode
```

<a id="sym-940378"></a>

## FDatasmithFacadeActorLight::GetColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 42 · prototype

```
void FDatasmithFacadeActorLight::GetColor(float & OutR,float & OutG,float & OutB,float & OutA) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939846)

Комментарий исходника

```
Get light color on linear mode
```

<a id="sym-940379"></a>

## FDatasmithFacadeActorLight::SetColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 50 · prototype

```
void FDatasmithFacadeActorLight::SetColor(uint8 InR,uint8 InG,uint8 InB,uint8 InA)
```

[Разбор связанной реализации](symbols-0940.md#sym-939847)

Комментарий исходника

```
Set the Datasmith light sRGBA color.
```

<a id="sym-940380"></a>

## FDatasmithFacadeActorLight::SetColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 58 · prototype

```
void FDatasmithFacadeActorLight::SetColor(float InR,float InG,float InB,float InA)
```

[Разбор связанной реализации](symbols-0940.md#sym-939848)

Комментарий исходника

```
Set the Datasmith light linear color.
```

<a id="sym-940381"></a>

## FDatasmithFacadeActorLight::GetTemperature

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 66 · prototype

```
double FDatasmithFacadeActorLight::GetTemperature() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939849)

Комментарий исходника

```
Get the light temperature in Kelvin
```

<a id="sym-940382"></a>

## FDatasmithFacadeActorLight::SetTemperature

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 69 · prototype

```
void FDatasmithFacadeActorLight::SetTemperature(double Temperature)
```

[Разбор связанной реализации](symbols-0940.md#sym-939850)

Комментарий исходника

```
Set the light temperature in Kelvin
```

<a id="sym-940383"></a>

## FDatasmithFacadeActorLight::GetUseTemperature

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 74 · prototype

```
bool FDatasmithFacadeActorLight::GetUseTemperature() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939851)

Комментарий исходника

```
Get if the light color is controlled by temperature
```

<a id="sym-940384"></a>

## FDatasmithFacadeActorLight::SetUseTemperature

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 77 · prototype

```
void FDatasmithFacadeActorLight::SetUseTemperature(bool bUseTemperature)
```

[Разбор связанной реализации](symbols-0940.md#sym-939852)

Комментарий исходника

```
Set if the light color is controlled by temperature
```

<a id="sym-940385"></a>

## FDatasmithFacadeActorLight::GetIesFile

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 82 · prototype

```
const TCHAR * FDatasmithFacadeActorLight::GetIesFile() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939853)

Комментарий исходника

```
Get the path of the Ies definition file
```

<a id="sym-940386"></a>

## FDatasmithFacadeActorLight::WriteIESFile

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 84 · prototype

```
void FDatasmithFacadeActorLight::WriteIESFile(const TCHAR * InIESFileFolder,const TCHAR * InIESFileName,const TCHAR * InIESData)
```

[Разбор связанной реализации](symbols-0940.md#sym-939854)

<a id="sym-940387"></a>

## FDatasmithFacadeActorLight::SetIesFile

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 91 · prototype

```
void FDatasmithFacadeActorLight::SetIesFile(const TCHAR * IesFile)
```

[Разбор связанной реализации](symbols-0940.md#sym-939855)

Комментарий исходника

```
Set the path of the Ies definition file
```

<a id="sym-940388"></a>

## FDatasmithFacadeActorLight::GetUseIes

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 96 · prototype

```
bool FDatasmithFacadeActorLight::GetUseIes() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939856)

Комментарий исходника

```
Set if this light is controlled by Ies definition file
```

<a id="sym-940389"></a>

## FDatasmithFacadeActorLight::SetUseIes

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 99 · prototype

```
void FDatasmithFacadeActorLight::SetUseIes(bool bUseIes)
```

[Разбор связанной реализации](symbols-0940.md#sym-939857)

Комментарий исходника

```
Get if this light is controlled by Ies definition file
```

<a id="sym-940390"></a>

## FDatasmithFacadeActorLight::GetIesBrightnessScale

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 104 · prototype

```
double FDatasmithFacadeActorLight::GetIesBrightnessScale() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939858)

Комментарий исходника

```
Get the Ies brightness multiplier
```

<a id="sym-940391"></a>

## FDatasmithFacadeActorLight::SetIesBrightnessScale

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 107 · prototype

```
void FDatasmithFacadeActorLight::SetIesBrightnessScale(double IesBrightnessScale)
```

[Разбор связанной реализации](symbols-0940.md#sym-939859)

Комментарий исходника

```
Set the Ies brightness multiplier
```

<a id="sym-940392"></a>

## FDatasmithFacadeActorLight::GetUseIesBrightness

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 112 · prototype

```
bool FDatasmithFacadeActorLight::GetUseIesBrightness() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939860)

Комментарий исходника

```
Get if the emissive amount of the ies is controlled by the brightness scale
```

<a id="sym-940393"></a>

## FDatasmithFacadeActorLight::SetUseIesBrightness

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 115 · prototype

```
void FDatasmithFacadeActorLight::SetUseIesBrightness(bool bUseIesBrightness)
```

[Разбор связанной реализации](symbols-0940.md#sym-939861)

Комментарий исходника

```
Set if the emissive amount of the ies is controlled by the brightness scale
```

<a id="sym-940394"></a>

## FDatasmithFacadeActorLight::GetIesRotation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 120 · prototype

```
void FDatasmithFacadeActorLight::GetIesRotation(float & OutX,float & OutY,float & OutZ,float & OutW) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939862)

Комментарий исходника

```
Get the rotation applied to the IES shape in the form of quaternion members
```

<a id="sym-940395"></a>

## FDatasmithFacadeActorLight::GetIesRotation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 128 · prototype

```
void FDatasmithFacadeActorLight::GetIesRotation(float & OutPitch,float & OutYaw,float & OutRoll) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939863)

Комментарий исходника

```
Get the rotation applied to the IES shape in the form of euler angles
```

<a id="sym-940396"></a>

## FDatasmithFacadeActorLight::SetIesRotation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 135 · prototype

```
void FDatasmithFacadeActorLight::SetIesRotation(float X,float Y,float Z,float W)
```

[Разбор связанной реализации](symbols-0940.md#sym-939864)

Комментарий исходника

```
Set the rotation to apply to the IES shape in Quaternion format
```

<a id="sym-940397"></a>

## FDatasmithFacadeActorLight::SetIesRotation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 143 · prototype

```
void FDatasmithFacadeActorLight::SetIesRotation(float Pitch,float Yaw,float Roll)
```

[Разбор связанной реализации](symbols-0940.md#sym-939865)

Комментарий исходника

```
Set the rotation to apply to the IES shape from euler angles
```

<a id="sym-940398"></a>

## FDatasmithFacadeActorLight::GetNewLightFunctionMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 154 · prototype

```
FDatasmithFacadeMaterialID * FDatasmithFacadeActorLight::GetNewLightFunctionMaterial()
```

[Разбор связанной реализации](symbols-0940.md#sym-939866)

Комментарий исходника

```
Returns a new FDatasmithFacadeMaterialID pointing to emissive material on this light
If there is no child at the given index, returned value is nullptr.
The caller is responsible of deleting the returned object pointer.
```

<a id="sym-940399"></a>

## FDatasmithFacadeActorLight::SetLightFunctionMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 157 · prototype

```
void FDatasmithFacadeActorLight::SetLightFunctionMaterial(FDatasmithFacadeMaterialID & InMaterial)
```

[Разбор связанной реализации](symbols-0940.md#sym-939867)

Комментарий исходника

```
Set emissive material on this light
```

<a id="sym-940400"></a>

## FDatasmithFacadeActorLight::SetLightFunctionMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 162 · prototype

```
void FDatasmithFacadeActorLight::SetLightFunctionMaterial(const TCHAR * InMaterialName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939868)

Комментарий исходника

```
Set emissive material on this light
```

<a id="sym-940401"></a>

## FDatasmithFacadeActorLight::FDatasmithFacadeActorLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 169 · prototype

```
FDatasmithFacadeActorLight::FDatasmithFacadeActorLight(const TSharedRef<IDatasmithLightActorElement> & InInternalActor)
```

[Разбор связанной реализации](symbols-0940.md#sym-939840)

<a id="sym-940402"></a>

## FDatasmithFacadeActorLight::GetDatasmithLightActorElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 173 · prototype

```
TSharedRef<IDatasmithLightActorElement> FDatasmithFacadeActorLight::GetDatasmithLightActorElement() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939869)

<a id="sym-940403"></a>

## FDatasmithFacadePointLight::FDatasmithFacadePointLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 188 · prototype

```
FDatasmithFacadePointLight::FDatasmithFacadePointLight(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939870)

<a id="sym-940404"></a>

## FDatasmithFacadePointLight::~FDatasmithFacadePointLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 192 · function

```
FDatasmithFacadePointLight::~FDatasmithFacadePointLight()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-940405"></a>

## FDatasmithFacadePointLight::SetIntensityUnits

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 194 · prototype

```
void FDatasmithFacadePointLight::SetIntensityUnits(EPointLightIntensityUnit InUnits)
```

[Разбор связанной реализации](symbols-0940.md#sym-939872)

<a id="sym-940406"></a>

## FDatasmithFacadePointLight::GetIntensityUnits

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 198 · prototype

```
EPointLightIntensityUnit FDatasmithFacadePointLight::GetIntensityUnits() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939873)

<a id="sym-940407"></a>

## FDatasmithFacadePointLight::GetSourceRadius

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 201 · prototype

```
float FDatasmithFacadePointLight::GetSourceRadius() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939874)

Комментарий исходника

```
Get light radius, width in case of 2D light sources
```

<a id="sym-940408"></a>

## FDatasmithFacadePointLight::SetSourceRadius

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 204 · prototype

```
void FDatasmithFacadePointLight::SetSourceRadius(float SourceRadius)
```

[Разбор связанной реализации](symbols-0940.md#sym-939875)

Комментарий исходника

```
Set light radius, width in case of 2D light sources
```

<a id="sym-940409"></a>

## FDatasmithFacadePointLight::GetSourceLength

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 209 · prototype

```
float FDatasmithFacadePointLight::GetSourceLength() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939876)

Комментарий исходника

```
Get light length only affects 2D shaped lights
```

<a id="sym-940410"></a>

## FDatasmithFacadePointLight::SetSourceLength

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 212 · prototype

```
void FDatasmithFacadePointLight::SetSourceLength(float SourceLength)
```

[Разбор связанной реализации](symbols-0940.md#sym-939877)

Комментарий исходника

```
Set light length only affects 2D shaped lights
```

<a id="sym-940411"></a>

## FDatasmithFacadePointLight::GetAttenuationRadius

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 217 · prototype

```
float FDatasmithFacadePointLight::GetAttenuationRadius() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939878)

Комментарий исходника

```
Get attenuation radius in centimeters
```

<a id="sym-940412"></a>

## FDatasmithFacadePointLight::SetAttenuationRadius

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 220 · prototype

```
void FDatasmithFacadePointLight::SetAttenuationRadius(float AttenuationRadius)
```

[Разбор связанной реализации](symbols-0940.md#sym-939879)

Комментарий исходника

```
Set attenuation radius in centimeters
```

<a id="sym-940413"></a>

## FDatasmithFacadePointLight::FDatasmithFacadePointLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 227 · prototype

```
FDatasmithFacadePointLight::FDatasmithFacadePointLight(const TSharedRef<IDatasmithPointLightElement> & InInternalActor)
```

[Разбор связанной реализации](symbols-0940.md#sym-939871)

<a id="sym-940414"></a>

## FDatasmithFacadePointLight::GetDatasmithPointLightElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 233 · prototype

```
TSharedRef<IDatasmithPointLightElement> FDatasmithFacadePointLight::GetDatasmithPointLightElement() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939880)

<a id="sym-940415"></a>

## FDatasmithFacadeSpotLight::FDatasmithFacadeSpotLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 239 · prototype

```
FDatasmithFacadeSpotLight::FDatasmithFacadeSpotLight(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939881)

<a id="sym-940416"></a>

## FDatasmithFacadeSpotLight::~FDatasmithFacadeSpotLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 243 · function

```
FDatasmithFacadeSpotLight::~FDatasmithFacadeSpotLight()
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-940417"></a>

## FDatasmithFacadeSpotLight::GetInnerConeAngle

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 246 · prototype

```
float FDatasmithFacadeSpotLight::GetInnerConeAngle() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939883)

Комментарий исходника

```
Get the inner cone angle for spot lights in degrees
```

<a id="sym-940418"></a>

## FDatasmithFacadeSpotLight::SetInnerConeAngle

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 249 · prototype

```
void FDatasmithFacadeSpotLight::SetInnerConeAngle(float InnerConeAngle)
```

[Разбор связанной реализации](symbols-0940.md#sym-939884)

Комментарий исходника

```
Set the inner cone angle for spot lights in degrees
```

<a id="sym-940419"></a>

## FDatasmithFacadeSpotLight::GetOuterConeAngle

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 254 · prototype

```
float FDatasmithFacadeSpotLight::GetOuterConeAngle() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939885)

Комментарий исходника

```
Get the outer cone angle for spot lights in degrees
```

<a id="sym-940420"></a>

## FDatasmithFacadeSpotLight::SetOuterConeAngle

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 257 · prototype

```
void FDatasmithFacadeSpotLight::SetOuterConeAngle(float OuterConeAngle)
```

[Разбор связанной реализации](symbols-0940.md#sym-939886)

Комментарий исходника

```
Set the outer cone angle for spot lights in degrees
```

<a id="sym-940421"></a>

## FDatasmithFacadeSpotLight::FDatasmithFacadeSpotLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 264 · prototype

```
FDatasmithFacadeSpotLight::FDatasmithFacadeSpotLight(const TSharedRef<IDatasmithSpotLightElement> & InInternalActor)
```

[Разбор связанной реализации](symbols-0940.md#sym-939882)

<a id="sym-940422"></a>

## FDatasmithFacadeSpotLight::GetDatasmithSpotLightElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 270 · prototype

```
TSharedRef<IDatasmithSpotLightElement> FDatasmithFacadeSpotLight::GetDatasmithSpotLightElement() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939887)

<a id="sym-940423"></a>

## FDatasmithFacadeDirectionalLight::FDatasmithFacadeDirectionalLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 276 · prototype

```
FDatasmithFacadeDirectionalLight::FDatasmithFacadeDirectionalLight(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939888)

<a id="sym-940424"></a>

## FDatasmithFacadeDirectionalLight::~FDatasmithFacadeDirectionalLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 280 · function

```
FDatasmithFacadeDirectionalLight::~FDatasmithFacadeDirectionalLight()
```

AST · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-940425"></a>

## FDatasmithFacadeDirectionalLight::FDatasmithFacadeDirectionalLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 285 · prototype

```
FDatasmithFacadeDirectionalLight::FDatasmithFacadeDirectionalLight(const TSharedRef<IDatasmithDirectionalLightElement> & InInternalActor)
```

[Разбор связанной реализации](symbols-0940.md#sym-939889)

<a id="sym-940426"></a>

## FDatasmithFacadeAreaLight::FDatasmithFacadeAreaLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 296 · prototype

```
FDatasmithFacadeAreaLight::FDatasmithFacadeAreaLight(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939890)

<a id="sym-940427"></a>

## FDatasmithFacadeAreaLight::~FDatasmithFacadeAreaLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 300 · function

```
FDatasmithFacadeAreaLight::~FDatasmithFacadeAreaLight()
```

AST · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-940428"></a>

## FDatasmithFacadeAreaLight::GetLightShape

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 324 · prototype

```
EAreaLightShape FDatasmithFacadeAreaLight::GetLightShape() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939892)

Комментарий исходника

```
Get the light shape Rectangle/Sphere/Disc/Cylinder
```

<a id="sym-940429"></a>

## FDatasmithFacadeAreaLight::SetLightShape

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 327 · prototype

```
void FDatasmithFacadeAreaLight::SetLightShape(EAreaLightShape Shape)
```

[Разбор связанной реализации](symbols-0940.md#sym-939893)

Комментарий исходника

```
Set the light shape Rectangle/Sphere/Disc/Cylinder
```

<a id="sym-940430"></a>

## FDatasmithFacadeAreaLight::SetLightType

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 332 · prototype

```
void FDatasmithFacadeAreaLight::SetLightType(EAreaLightType LightType)
```

[Разбор связанной реализации](symbols-0940.md#sym-939894)

Комментарий исходника

```
Set the type of light for an area light: Point/Spot/Rect
```

<a id="sym-940431"></a>

## FDatasmithFacadeAreaLight::GetLightType

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 336 · prototype

```
EAreaLightType FDatasmithFacadeAreaLight::GetLightType() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939895)

<a id="sym-940432"></a>

## FDatasmithFacadeAreaLight::SetWidth

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 339 · prototype

```
void FDatasmithFacadeAreaLight::SetWidth(float InWidth)
```

[Разбор связанной реализации](symbols-0940.md#sym-939896)

Комментарий исходника

```
Set the area light shape size on the Y axis
```

<a id="sym-940433"></a>

## FDatasmithFacadeAreaLight::GetWidth

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 343 · prototype

```
float FDatasmithFacadeAreaLight::GetWidth() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939897)

<a id="sym-940434"></a>

## FDatasmithFacadeAreaLight::SetLength

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 346 · prototype

```
void FDatasmithFacadeAreaLight::SetLength(float InLength)
```

[Разбор связанной реализации](symbols-0940.md#sym-939898)

Комментарий исходника

```
Set the area light shape size on the X axis
```

<a id="sym-940435"></a>

## FDatasmithFacadeAreaLight::GetLength

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 350 · prototype

```
float FDatasmithFacadeAreaLight::GetLength() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939899)

<a id="sym-940436"></a>

## FDatasmithFacadeAreaLight::FDatasmithFacadeAreaLight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 355 · prototype

```
FDatasmithFacadeAreaLight::FDatasmithFacadeAreaLight(const TSharedRef<IDatasmithAreaLightElement> & InInternalActor)
```

[Разбор связанной реализации](symbols-0940.md#sym-939891)

<a id="sym-940437"></a>

## FDatasmithFacadeAreaLight::GetDatasmithAreaLightElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 359 · prototype

```
TSharedRef<IDatasmithAreaLightElement> FDatasmithFacadeAreaLight::GetDatasmithAreaLightElement() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939900)

<a id="sym-940438"></a>

## FDatasmithFacadeLightmassPortal::FDatasmithFacadeLightmassPortal

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 370 · prototype

```
FDatasmithFacadeLightmassPortal::FDatasmithFacadeLightmassPortal(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939901)

<a id="sym-940439"></a>

## FDatasmithFacadeLightmassPortal::~FDatasmithFacadeLightmassPortal

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 374 · function

```
FDatasmithFacadeLightmassPortal::~FDatasmithFacadeLightmassPortal()
```

AST · строки 374–374

```
374 Пустое тело функции.
```

<a id="sym-940440"></a>

## FDatasmithFacadeLightmassPortal::FDatasmithFacadeLightmassPortal

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorLight.h, строка 379 · prototype

```
FDatasmithFacadeLightmassPortal::FDatasmithFacadeLightmassPortal(const TSharedRef<IDatasmithLightmassPortalElement> & InInternalActor)
```

[Разбор связанной реализации](symbols-0940.md#sym-939902)

<a id="sym-940441"></a>

## FDatasmithFacadeActorMesh::FDatasmithFacadeActorMesh

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorMesh.h, строка 15 · prototype

```
FDatasmithFacadeActorMesh::FDatasmithFacadeActorMesh(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939903)

<a id="sym-940442"></a>

## FDatasmithFacadeActorMesh::~FDatasmithFacadeActorMesh

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorMesh.h, строка 19 · function

```
FDatasmithFacadeActorMesh::~FDatasmithFacadeActorMesh()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-940443"></a>

## FDatasmithFacadeActorMesh::SetMesh

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorMesh.h, строка 22 · prototype

```
void FDatasmithFacadeActorMesh::SetMesh(const TCHAR * InMeshName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939905)

Комментарий исходника

```
Set the static mesh of the Datasmith mesh actor.
```

<a id="sym-940444"></a>

## FDatasmithFacadeActorMesh::GetMeshName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorMesh.h, строка 27 · prototype

```
const TCHAR * FDatasmithFacadeActorMesh::GetMeshName() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939906)

Комментарий исходника

```
Get the name of the StaticMesh associated with the actor
```

<a id="sym-940445"></a>

## FDatasmithFacadeActorMesh::AddMaterialOverride

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorMesh.h, строка 30 · prototype

```
void FDatasmithFacadeActorMesh::AddMaterialOverride(const TCHAR * MaterialName,int32 Id)
```

[Разбор связанной реализации](symbols-0940.md#sym-939907)

Комментарий исходника

```
Adds a new material override to the Actor Element
```

<a id="sym-940446"></a>

## FDatasmithFacadeActorMesh::AddMaterialOverride

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorMesh.h, строка 36 · prototype

```
void FDatasmithFacadeActorMesh::AddMaterialOverride(FDatasmithFacadeMaterialID & Material)
```

[Разбор связанной реализации](symbols-0940.md#sym-939908)

Комментарий исходника

```
Adds a new material override to the Actor Element
```

<a id="sym-940447"></a>

## FDatasmithFacadeActorMesh::GetMaterialOverridesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorMesh.h, строка 41 · prototype

```
int32 FDatasmithFacadeActorMesh::GetMaterialOverridesCount() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939909)

Комментарий исходника

```
Get the amount of material overrides on this mesh
```

<a id="sym-940448"></a>

## FDatasmithFacadeActorMesh::GetNewMaterialOverride

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorMesh.h, строка 48 · prototype

```
FDatasmithFacadeMaterialID * FDatasmithFacadeActorMesh::GetNewMaterialOverride(int32 MaterialOverrideIndex)
```

[Разбор связанной реализации](symbols-0940.md#sym-939910)

Комментарий исходника

```
Returns a new FDatasmithFacadeMaterialID pointing to the i-th material override of this actor.
If there is no child at the given index, returned value is nullptr.
The caller is responsible of deleting the returned object pointer.
```

<a id="sym-940449"></a>

## FDatasmithFacadeActorMesh::RemoveMaterialOverride

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorMesh.h, строка 53 · prototype

```
void FDatasmithFacadeActorMesh::RemoveMaterialOverride(FDatasmithFacadeMaterialID & Material)
```

[Разбор связанной реализации](symbols-0940.md#sym-939911)

Комментарий исходника

```
Remove material from the Actor Element
```

<a id="sym-940450"></a>

## FDatasmithFacadeActorMesh::ResetMaterialOverrides

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorMesh.h, строка 60 · prototype

```
void FDatasmithFacadeActorMesh::ResetMaterialOverrides()
```

[Разбор связанной реализации](symbols-0940.md#sym-939912)

Комментарий исходника

```
Remove all material overrides from the Actor Element.
```

<a id="sym-940451"></a>

## FDatasmithFacadeActorMesh::FDatasmithFacadeActorMesh

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorMesh.h, строка 66 · prototype

```
FDatasmithFacadeActorMesh::FDatasmithFacadeActorMesh(const TSharedRef<IDatasmithMeshActorElement> & InInternalElement)
```

[Разбор связанной реализации](symbols-0940.md#sym-939904)

<a id="sym-940452"></a>

## FDatasmithFacadeActorMesh::GetDatasmithMeshActorElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeActorMesh.h, строка 70 · prototype

```
TSharedRef<IDatasmithMeshActorElement> FDatasmithFacadeActorMesh::GetDatasmithMeshActorElement() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939913)

<a id="sym-940453"></a>

## FDatasmithFacadeBaseAnimation::IsSubType

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 61 · prototype

```
bool FDatasmithFacadeBaseAnimation::IsSubType(const EDatasmithFacadeElementAnimationSubType AnimSubType) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939915)

<a id="sym-940454"></a>

## FDatasmithFacadeBaseAnimation::SetCompletionMode

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 64 · prototype

```
void FDatasmithFacadeBaseAnimation::SetCompletionMode(EDatasmithFacadeCompletionMode CompletionMode)
```

[Разбор связанной реализации](symbols-0940.md#sym-939916)

Комментарий исходника

```
Set how the actor should behave once its animation completes
```

<a id="sym-940455"></a>

## FDatasmithFacadeBaseAnimation::GetCompletionMode

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 67 · prototype

```
EDatasmithFacadeCompletionMode FDatasmithFacadeBaseAnimation::GetCompletionMode() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939917)

Комментарий исходника

```
Get how the actor behaves once this animation is complete
```

<a id="sym-940456"></a>

## FDatasmithFacadeBaseAnimation::FDatasmithFacadeBaseAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 73 · prototype

```
FDatasmithFacadeBaseAnimation::FDatasmithFacadeBaseAnimation(const TSharedRef<IDatasmithBaseAnimationElement> & InInternalAnimation)
```

[Разбор связанной реализации](symbols-0940.md#sym-939914)

<a id="sym-940457"></a>

## FDatasmithFacadeBaseAnimation::GetDatasmithBaseAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 77 · prototype

```
TSharedRef<IDatasmithBaseAnimationElement> FDatasmithFacadeBaseAnimation::GetDatasmithBaseAnimation() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939918)

<a id="sym-940458"></a>

## FDatasmithFacadeTransformAnimation::FDatasmithFacadeTransformAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 83 · prototype

```
FDatasmithFacadeTransformAnimation::FDatasmithFacadeTransformAnimation(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939919)

<a id="sym-940459"></a>

## FDatasmithFacadeTransformAnimation::AddFrame

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 86 · prototype

```
void FDatasmithFacadeTransformAnimation::AddFrame(EDatasmithFacadeAnimationTransformType TransformType,int32 FrameNumber,float X,float Y,float Z)
```

[Разбор связанной реализации](symbols-0940.md#sym-939922)

Комментарий исходника

```
Add a frame of the given transform type to the animation
```

<a id="sym-940460"></a>

## FDatasmithFacadeTransformAnimation::GetFramesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 89 · prototype

```
int32 FDatasmithFacadeTransformAnimation::GetFramesCount(EDatasmithFacadeAnimationTransformType TransformType) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939923)

Комментарий исходника

```
Return the number of frames of the given transform type in the animation
```

<a id="sym-940461"></a>

## FDatasmithFacadeTransformAnimation::SetCurveInterpMode

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 92 · prototype

```
void FDatasmithFacadeTransformAnimation::SetCurveInterpMode(EDatasmithFacadeAnimationTransformType TransformType,EDatasmithFacadeCurveInterpMode CurveInterpMode)
```

[Разбор связанной реализации](symbols-0940.md#sym-939924)

Комментарий исходника

```
Set the interpolation mode of the given transform type in the animation
```

<a id="sym-940462"></a>

## FDatasmithFacadeTransformAnimation::GetCurveInterpMode

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 95 · prototype

```
EDatasmithFacadeCurveInterpMode FDatasmithFacadeTransformAnimation::GetCurveInterpMode(EDatasmithFacadeAnimationTransformType TransformType) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939925)

Комментарий исходника

```
Get the interpolation mode of the given transform type in the animation
```

<a id="sym-940463"></a>

## FDatasmithFacadeTransformAnimation::GetFrame

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 98 · prototype

```
void FDatasmithFacadeTransformAnimation::GetFrame(EDatasmithFacadeAnimationTransformType TransformType,int32 Index,int32 & OutFrameNumber,double & OutX,double & OutY,double & OutZ) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939926)

Комментарий исходника

```
Return the frame of the given transform type at the given index or an invalid frame if the index was out of bounds
```

<a id="sym-940464"></a>

## FDatasmithFacadeTransformAnimation::RemoveFrame

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 101 · prototype

```
void FDatasmithFacadeTransformAnimation::RemoveFrame(EDatasmithFacadeAnimationTransformType TransformType,int32 Index)
```

[Разбор связанной реализации](symbols-0940.md#sym-939927)

Комментарий исходника

```
Remove the frame of the given transform type at the given index from the animation
```

<a id="sym-940465"></a>

## FDatasmithFacadeTransformAnimation::GetEnabledTransformChannels

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 104 · prototype

```
EDatasmithFacadeTransformChannels FDatasmithFacadeTransformAnimation::GetEnabledTransformChannels() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939928)

Комментарий исходника

```
Gets which channels of this animation will be moved to the animation assets or serialized. All channels are enabled by default
```

<a id="sym-940466"></a>

## FDatasmithFacadeTransformAnimation::SetEnabledTransformChannels

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 107 · prototype

```
void FDatasmithFacadeTransformAnimation::SetEnabledTransformChannels(EDatasmithFacadeTransformChannels Channels)
```

[Разбор связанной реализации](symbols-0940.md#sym-939929)

Комментарий исходника

```
Sets which channels of this animation will be moved to the animation assets or serialized. All channels are enabled by default
```

<a id="sym-940467"></a>

## FDatasmithFacadeTransformAnimation::FDatasmithFacadeTransformAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 113 · prototype

```
FDatasmithFacadeTransformAnimation::FDatasmithFacadeTransformAnimation(const TSharedRef<IDatasmithTransformAnimationElement> & InInternalAnimation)
```

[Разбор связанной реализации](symbols-0940.md#sym-939920)

<a id="sym-940468"></a>

## FDatasmithFacadeTransformAnimation::GetDatasmithTransformAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 117 · prototype

```
TSharedRef<IDatasmithTransformAnimationElement> FDatasmithFacadeTransformAnimation::GetDatasmithTransformAnimation() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939921)

<a id="sym-940469"></a>

## FDatasmithFacadeVisibilityAnimation::FDatasmithFacadeVisibilityAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 123 · prototype

```
FDatasmithFacadeVisibilityAnimation::FDatasmithFacadeVisibilityAnimation(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939930)

<a id="sym-940470"></a>

## FDatasmithFacadeVisibilityAnimation::AddFrame

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 126 · prototype

```
void FDatasmithFacadeVisibilityAnimation::AddFrame(int32 FrameNumber,bool bVisible)
```

[Разбор связанной реализации](symbols-0940.md#sym-939933)

Комментарий исходника

```
Add a frame to the animation
```

<a id="sym-940471"></a>

## FDatasmithFacadeVisibilityAnimation::GetFramesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 129 · prototype

```
int32 FDatasmithFacadeVisibilityAnimation::GetFramesCount() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939934)

Комментарий исходника

```
Return the number of frames of the animation
```

<a id="sym-940472"></a>

## FDatasmithFacadeVisibilityAnimation::SetCurveInterpMode

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 132 · prototype

```
void FDatasmithFacadeVisibilityAnimation::SetCurveInterpMode(EDatasmithFacadeCurveInterpMode CurveInterpMode)
```

[Разбор связанной реализации](symbols-0940.md#sym-939935)

Комментарий исходника

```
Set the interpolation mode of the animation
```

<a id="sym-940473"></a>

## FDatasmithFacadeVisibilityAnimation::GetCurveInterpMode

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 135 · prototype

```
EDatasmithFacadeCurveInterpMode FDatasmithFacadeVisibilityAnimation::GetCurveInterpMode() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939936)

Комментарий исходника

```
Get the interpolation mode of the animation
```

<a id="sym-940474"></a>

## FDatasmithFacadeVisibilityAnimation::GetFrame

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 138 · prototype

```
void FDatasmithFacadeVisibilityAnimation::GetFrame(int32 Index,int32 & OutFrameNumber,bool & bOutVisible) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939937)

Комментарий исходника

```
Return the frame of the animation at the given index or an invalid frame if the index was out of bounds
```

<a id="sym-940475"></a>

## FDatasmithFacadeVisibilityAnimation::RemoveFrame

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 141 · prototype

```
void FDatasmithFacadeVisibilityAnimation::RemoveFrame(int32 Index)
```

[Разбор связанной реализации](symbols-0940.md#sym-939938)

Комментарий исходника

```
Remove the frame at the given index from the animation
```

<a id="sym-940476"></a>

## FDatasmithFacadeVisibilityAnimation::SetPropagateToChildren

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 144 · prototype

```
void FDatasmithFacadeVisibilityAnimation::SetPropagateToChildren(bool bPropagate)
```

[Разбор связанной реализации](symbols-0940.md#sym-939939)

Комментарий исходника

```
Sets whether this animation will be duplicated to all children (recursively) when imported
```

<a id="sym-940477"></a>

## FDatasmithFacadeVisibilityAnimation::GetPropagateToChildren

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 147 · prototype

```
bool FDatasmithFacadeVisibilityAnimation::GetPropagateToChildren() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939940)

Комментарий исходника

```
Gets whether this animation will be duplicated to all children (recursively) when imported
```

<a id="sym-940478"></a>

## FDatasmithFacadeVisibilityAnimation::FDatasmithFacadeVisibilityAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 153 · prototype

```
FDatasmithFacadeVisibilityAnimation::FDatasmithFacadeVisibilityAnimation(const TSharedRef<IDatasmithVisibilityAnimationElement> & InInternalAnimation)
```

[Разбор связанной реализации](symbols-0940.md#sym-939931)

<a id="sym-940479"></a>

## FDatasmithFacadeVisibilityAnimation::GetDatasmithVisibilityAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 157 · prototype

```
TSharedRef<IDatasmithVisibilityAnimationElement> FDatasmithFacadeVisibilityAnimation::GetDatasmithVisibilityAnimation() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939932)

<a id="sym-940480"></a>

## FDatasmithFacadeSubsequenceAnimation::FDatasmithFacadeSubsequenceAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 165 · prototype

```
FDatasmithFacadeSubsequenceAnimation::FDatasmithFacadeSubsequenceAnimation(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939941)

<a id="sym-940481"></a>

## FDatasmithFacadeSubsequenceAnimation::GetStartTime

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 168 · prototype

```
int32 FDatasmithFacadeSubsequenceAnimation::GetStartTime() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939944)

Комментарий исходника

```
Get the frame where the subsequence starts
```

<a id="sym-940482"></a>

## FDatasmithFacadeSubsequenceAnimation::SetStartTime

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 171 · prototype

```
void FDatasmithFacadeSubsequenceAnimation::SetStartTime(int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0940.md#sym-939945)

Комментарий исходника

```
Set the frame where the subsequence starts
```

<a id="sym-940483"></a>

## FDatasmithFacadeSubsequenceAnimation::GetDuration

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 174 · prototype

```
int32 FDatasmithFacadeSubsequenceAnimation::GetDuration() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939946)

Комментарий исходника

```
Get the subsequence duration in number of frames
```

<a id="sym-940484"></a>

## FDatasmithFacadeSubsequenceAnimation::SetDuration

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 177 · prototype

```
void FDatasmithFacadeSubsequenceAnimation::SetDuration(int32 InDuration)
```

[Разбор связанной реализации](symbols-0940.md#sym-939947)

Комментарий исходника

```
Set the subsequence duration in number of frames
```

<a id="sym-940485"></a>

## FDatasmithFacadeSubsequenceAnimation::GetTimeScale

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 180 · prototype

```
float FDatasmithFacadeSubsequenceAnimation::GetTimeScale() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939948)

Комментарий исходника

```
Get the time scale used for the subsequence
```

<a id="sym-940486"></a>

## FDatasmithFacadeSubsequenceAnimation::SetTimeScale

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 183 · prototype

```
void FDatasmithFacadeSubsequenceAnimation::SetTimeScale(float InTimeScale)
```

[Разбор связанной реализации](symbols-0940.md#sym-939949)

Комментарий исходника

```
Set the time scale used for the subsequence
```

<a id="sym-940487"></a>

## FDatasmithFacadeSubsequenceAnimation::GetNewSubsequence

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 186 · prototype

```
FDatasmithFacadeLevelSequence * FDatasmithFacadeSubsequenceAnimation::GetNewSubsequence() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939950)

Комментарий исходника

```
Get a pointer to the subsequence that this element references
```

<a id="sym-940488"></a>

## FDatasmithFacadeSubsequenceAnimation::SetSubsequence

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 189 · prototype

```
void FDatasmithFacadeSubsequenceAnimation::SetSubsequence(FDatasmithFacadeLevelSequence * InSubsequence)
```

[Разбор связанной реализации](symbols-0940.md#sym-939951)

Комментарий исходника

```
Set the subsequence that this element references
```

<a id="sym-940489"></a>

## FDatasmithFacadeSubsequenceAnimation::FDatasmithFacadeSubsequenceAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 195 · prototype

```
FDatasmithFacadeSubsequenceAnimation::FDatasmithFacadeSubsequenceAnimation(const TSharedRef<IDatasmithSubsequenceAnimationElement> & InInternalAnimation)
```

[Разбор связанной реализации](symbols-0940.md#sym-939942)

<a id="sym-940490"></a>

## FDatasmithFacadeSubsequenceAnimation::GetDatasmithSubsequenceAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 199 · prototype

```
TSharedRef<IDatasmithSubsequenceAnimationElement> FDatasmithFacadeSubsequenceAnimation::GetDatasmithSubsequenceAnimation() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939943)

<a id="sym-940491"></a>

## FDatasmithFacadeLevelSequence::FDatasmithFacadeLevelSequence

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 205 · prototype

```
FDatasmithFacadeLevelSequence::FDatasmithFacadeLevelSequence(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939952)

<a id="sym-940492"></a>

## FDatasmithFacadeLevelSequence::GetFile

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 208 · prototype

```
const TCHAR * FDatasmithFacadeLevelSequence::GetFile() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939955)

Комментарий исходника

```
Get the output filename, it can be absolute or relative to the scene file
```

<a id="sym-940493"></a>

## FDatasmithFacadeLevelSequence::SetFile

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 211 · prototype

```
void FDatasmithFacadeLevelSequence::SetFile(const TCHAR * InFile)
```

[Разбор связанной реализации](symbols-0940.md#sym-939956)

Комментарий исходника

```
Set the output filename, it can be absolute or relative to the scene file
```

<a id="sym-940494"></a>

## FDatasmithFacadeLevelSequence::GetFileHash

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 214 · prototype

```
void FDatasmithFacadeLevelSequence::GetFileHash(TCHAR OutBuffer[33],size_t BufferSize) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939957)

Комментарий исходника

```
Return a MD5 hash of the content of the Level Sequence Element. Used in CalculateElementHash to quickly identify Element with identical content
```

<a id="sym-940495"></a>

## FDatasmithFacadeLevelSequence::SetFileHash

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 217 · prototype

```
void FDatasmithFacadeLevelSequence::SetFileHash(const TCHAR * Hash)
```

[Разбор связанной реализации](symbols-0940.md#sym-939958)

Комментарий исходника

```
Set the MD5 hash of the Level Sequence file. This should be a hash of its content.
```

<a id="sym-940496"></a>

## FDatasmithFacadeLevelSequence::GetFrameRate

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 220 · prototype

```
float FDatasmithFacadeLevelSequence::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939959)

Комментарий исходника

```
Gets the frame rate for the animations in the level sequence
```

<a id="sym-940497"></a>

## FDatasmithFacadeLevelSequence::SetFrameRate

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 223 · prototype

```
void FDatasmithFacadeLevelSequence::SetFrameRate(float FramePerSecs)
```

[Разбор связанной реализации](symbols-0940.md#sym-939960)

Комментарий исходника

```
Sets the frame rate for the animations in the level sequence
```

<a id="sym-940498"></a>

## FDatasmithFacadeLevelSequence::AddAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 230 · prototype

```
void FDatasmithFacadeLevelSequence::AddAnimation(FDatasmithFacadeTransformAnimation * InAnimation)
```

[Разбор связанной реализации](symbols-0940.md#sym-939961)

Комментарий исходника

```
Adds an animation to the level sequence.

@param InAnimation the animation to add
```

<a id="sym-940499"></a>

## FDatasmithFacadeLevelSequence::GetAnimationsCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 233 · prototype

```
int32 FDatasmithFacadeLevelSequence::GetAnimationsCount() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939962)

Комментарий исходника

```
Returns the number of animations in the level sequence
```

<a id="sym-940500"></a>

## FDatasmithFacadeLevelSequence::GetNewTransformAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 236 · prototype

```
FDatasmithFacadeTransformAnimation * FDatasmithFacadeLevelSequence::GetNewTransformAnimation(int32 InIndex)
```

[Разбор связанной реализации](symbols-0940.md#sym-939963)

Комментарий исходника

```
Returns the animation using this index
```

<a id="sym-940501"></a>

## FDatasmithFacadeLevelSequence::GetNewVisibilityAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 237 · prototype

```
FDatasmithFacadeVisibilityAnimation * FDatasmithFacadeLevelSequence::GetNewVisibilityAnimation(int32 InIndex)
```

[Разбор связанной реализации](symbols-0940.md#sym-939964)

<a id="sym-940502"></a>

## FDatasmithFacadeLevelSequence::GetNewSubsequenceAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 238 · prototype

```
FDatasmithFacadeSubsequenceAnimation * FDatasmithFacadeLevelSequence::GetNewSubsequenceAnimation(int32 InIndex)
```

[Разбор связанной реализации](symbols-0940.md#sym-939965)

<a id="sym-940503"></a>

## FDatasmithFacadeLevelSequence::RemoveAnimation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 245 · prototype

```
void FDatasmithFacadeLevelSequence::RemoveAnimation(FDatasmithFacadeBaseAnimation * InAnimation)
```

[Разбор связанной реализации](symbols-0940.md#sym-939966)

Комментарий исходника

```
Removes an animation from the level sequence.

@param InAnimation the animation to remove
```

<a id="sym-940504"></a>

## FDatasmithFacadeLevelSequence::FDatasmithFacadeLevelSequence

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 251 · prototype

```
FDatasmithFacadeLevelSequence::FDatasmithFacadeLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> & InInternalLevelSequence)
```

[Разбор связанной реализации](symbols-0940.md#sym-939953)

<a id="sym-940505"></a>

## FDatasmithFacadeLevelSequence::GetDatasmithLevelSequence

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeAnimation.h, строка 255 · prototype

```
TSharedRef<IDatasmithLevelSequenceElement> FDatasmithFacadeLevelSequence::GetDatasmithLevelSequence() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939954)

<a id="sym-940506"></a>

## FDatasmithFacadeActorDecal::FDatasmithFacadeActorDecal

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 14 · prototype

```
FDatasmithFacadeActorDecal::FDatasmithFacadeActorDecal(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939967)

<a id="sym-940507"></a>

## FDatasmithFacadeActorDecal::~FDatasmithFacadeActorDecal

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 18 · function

```
FDatasmithFacadeActorDecal::~FDatasmithFacadeActorDecal()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-940508"></a>

## FDatasmithFacadeActorDecal::GetDimensions

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 21 · prototype

```
void FDatasmithFacadeActorDecal::GetDimensions(double & OutX,double & OutY,double & OutZ) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939970)

Комментарий исходника

```
Get the Decal element size
```

<a id="sym-940509"></a>

## FDatasmithFacadeActorDecal::SetDimensions

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 24 · prototype

```
void FDatasmithFacadeActorDecal::SetDimensions(double InX,double InY,double InZ)
```

[Разбор связанной реализации](symbols-0940.md#sym-939971)

Комментарий исходника

```
Set the Decal element size
```

<a id="sym-940510"></a>

## FDatasmithFacadeActorDecal::GetDecalMaterialPathName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 27 · prototype

```
const TCHAR * FDatasmithFacadeActorDecal::GetDecalMaterialPathName() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939972)

Комментарий исходника

```
Get the path name of the Material associated with the actor
```

<a id="sym-940511"></a>

## FDatasmithFacadeActorDecal::SetDecalMaterialPathName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 30 · prototype

```
void FDatasmithFacadeActorDecal::SetDecalMaterialPathName(const TCHAR *)
```

[Разбор связанной реализации](symbols-0940.md#sym-939973)

Комментарий исходника

```
Set the path name of the Material that the Decal actor uses
```

<a id="sym-940512"></a>

## FDatasmithFacadeActorDecal::GetSortOrder

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 33 · prototype

```
int32 FDatasmithFacadeActorDecal::GetSortOrder() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939974)

Комментарий исходника

```
Get the order in which Decal element is rendered
```

<a id="sym-940513"></a>

## FDatasmithFacadeActorDecal::SetSortOrder

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 36 · prototype

```
void FDatasmithFacadeActorDecal::SetSortOrder(int32)
```

[Разбор связанной реализации](symbols-0940.md#sym-939975)

Комментарий исходника

```
Set the order in which decal elements are rendered.  Higher values draw later (on top)
```

<a id="sym-940514"></a>

## FDatasmithFacadeActorDecal::FDatasmithFacadeActorDecal

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 41 · prototype

```
FDatasmithFacadeActorDecal::FDatasmithFacadeActorDecal(const TSharedRef<IDatasmithDecalActorElement> & InInternalActor)
```

[Разбор связанной реализации](symbols-0940.md#sym-939968)

<a id="sym-940515"></a>

## FDatasmithFacadeActorDecal::GetDatasmithDecalActorElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 45 · prototype

```
TSharedRef<IDatasmithDecalActorElement> FDatasmithFacadeActorDecal::GetDatasmithDecalActorElement() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939969)

<a id="sym-940516"></a>

## FDatasmithFacadeDecalMaterial::FDatasmithFacadeDecalMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 54 · prototype

```
FDatasmithFacadeDecalMaterial::FDatasmithFacadeDecalMaterial(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939977)

<a id="sym-940517"></a>

## FDatasmithFacadeDecalMaterial::~FDatasmithFacadeDecalMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 58 · function

```
FDatasmithFacadeDecalMaterial::~FDatasmithFacadeDecalMaterial()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-940518"></a>

## FDatasmithFacadeDecalMaterial::GetDiffuseTexturePathName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 61 · prototype

```
const TCHAR * FDatasmithFacadeDecalMaterial::GetDiffuseTexturePathName() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939979)

Комментарий исходника

```
Get path name of the diffuse texture associated with the material
```

<a id="sym-940519"></a>

## FDatasmithFacadeDecalMaterial::SetDiffuseTexturePathName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 64 · prototype

```
void FDatasmithFacadeDecalMaterial::SetDiffuseTexturePathName(const TCHAR * DiffuseTexturePathName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939980)

Комментарий исходника

```
Set path name of the diffuse texture associated with the material
```

<a id="sym-940520"></a>

## FDatasmithFacadeDecalMaterial::GetNormalTexturePathName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 67 · prototype

```
const TCHAR * FDatasmithFacadeDecalMaterial::GetNormalTexturePathName() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939981)

Комментарий исходника

```
Get path name of the normal texture associated with the material
```

<a id="sym-940521"></a>

## FDatasmithFacadeDecalMaterial::SetNormalTexturePathName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 70 · prototype

```
void FDatasmithFacadeDecalMaterial::SetNormalTexturePathName(const TCHAR * NormalTexturePathName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939982)

Комментарий исходника

```
Set path name of the normal texture associated with the material
```

<a id="sym-940522"></a>

## FDatasmithFacadeDecalMaterial::FDatasmithFacadeDecalMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 76 · prototype

```
FDatasmithFacadeDecalMaterial::FDatasmithFacadeDecalMaterial(const TSharedRef<IDatasmithDecalMaterialElement> & InMaterialRef)
```

[Разбор связанной реализации](symbols-0940.md#sym-939976)

<a id="sym-940523"></a>

## FDatasmithFacadeDecalMaterial::GetDatasmithDecalMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeDecal.h, строка 80 · prototype

```
TSharedRef<IDatasmithDecalMaterialElement> FDatasmithFacadeDecalMaterial::GetDatasmithDecalMaterial() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939978)

<a id="sym-940524"></a>

## FDatasmithFacadeElement::SetCoordinateSystemType

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 27 · prototype

```
void FDatasmithFacadeElement::SetCoordinateSystemType(ECoordinateSystemType InWorldCoordinateSystemType)
```

[Разбор связанной реализации](symbols-0940.md#sym-939983)

Комментарий исходника

```
Set the coordinate system type of the world geometries and transforms.
```

<a id="sym-940525"></a>

## FDatasmithFacadeElement::SetWorldUnitScale

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 35 · prototype

```
void FDatasmithFacadeElement::SetWorldUnitScale(float InWorldUnitScale)
```

[Разбор связанной реализации](symbols-0940.md#sym-939984)

Комментарий исходника

```
Set the scale factor from world units to Datasmith centimeters.
If the given value is too close to 0, it is clamped to SMALL_NUMBER value.
```

<a id="sym-940526"></a>

## FDatasmithFacadeElement::~FDatasmithFacadeElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 39 · function

```
FDatasmithFacadeElement::~FDatasmithFacadeElement()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-940527"></a>

## FDatasmithFacadeElement::GetStringHash

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 42 · prototype

```
void FDatasmithFacadeElement::GetStringHash(const TCHAR * InString,TCHAR OutBuffer[33],size_t BufferSize)
```

[Разбор связанной реализации](symbols-0940.md#sym-939986)

Комментарий исходника

```
Hash the given InString and fills the OutBuffer up to the BufferSize. A string hash has 32 character (+ null character).
```

<a id="sym-940528"></a>

## FDatasmithFacadeElement::SetName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 45 · prototype

```
void FDatasmithFacadeElement::SetName(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939987)

Комментарий исходника

```
Set the Datasmith element name.
```

<a id="sym-940529"></a>

## FDatasmithFacadeElement::GetName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 50 · prototype

```
const TCHAR * FDatasmithFacadeElement::GetName() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939988)

Комментарий исходника

```
Return the Datasmith element name.
```

<a id="sym-940530"></a>

## FDatasmithFacadeElement::SetLabel

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 53 · prototype

```
void FDatasmithFacadeElement::SetLabel(const TCHAR * InElementLabel)
```

[Разбор связанной реализации](symbols-0940.md#sym-939989)

Комментарий исходника

```
Set the Datasmith element label.
```

<a id="sym-940531"></a>

## FDatasmithFacadeElement::GetLabel

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 58 · prototype

```
const TCHAR * FDatasmithFacadeElement::GetLabel() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939990)

Комментарий исходника

```
Return the Datasmith element label.
```

<a id="sym-940532"></a>

## FDatasmithFacadeElement::Convert

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 64 · prototype

```
Vec_t FDatasmithFacadeElement::Convert(const Vec_t & V)
```

[Разбор связанной реализации](symbols-0940.md#sym-939991)

<a id="sym-940533"></a>

## FDatasmithFacadeElement::ConvertDirection

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 66 · prototype

```
FVector FDatasmithFacadeElement::ConvertDirection(const FVector & In)
```

[Разбор связанной реализации](symbols-0940.md#sym-939992)

<a id="sym-940534"></a>

## FDatasmithFacadeElement::ConvertBackDirection

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 67 · prototype

```
FVector FDatasmithFacadeElement::ConvertBackDirection(const FVector & In)
```

[Разбор связанной реализации](symbols-0940.md#sym-939993)

<a id="sym-940535"></a>

## FDatasmithFacadeElement::ConvertPosition

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 68 · prototype

```
FVector FDatasmithFacadeElement::ConvertPosition(const FVector & In)
```

[Разбор связанной реализации](symbols-0940.md#sym-939994)

<a id="sym-940536"></a>

## FDatasmithFacadeElement::ConvertBackPosition

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 69 · prototype

```
FVector FDatasmithFacadeElement::ConvertBackPosition(const FVector & In)
```

[Разбор связанной реализации](symbols-0940.md#sym-939995)

<a id="sym-940537"></a>

## FDatasmithFacadeElement::ConvertDirection

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 71 · prototype

```
FVector FDatasmithFacadeElement::ConvertDirection(double InX,double InY,double InZ)
```

[Разбор связанной реализации](symbols-0940.md#sym-939996)

<a id="sym-940538"></a>

## FDatasmithFacadeElement::ConvertBackDirection

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 72 · prototype

```
FVector FDatasmithFacadeElement::ConvertBackDirection(double InX,double InY,double InZ)
```

[Разбор связанной реализации](symbols-0940.md#sym-939997)

<a id="sym-940539"></a>

## FDatasmithFacadeElement::ConvertPosition

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 73 · prototype

```
FVector FDatasmithFacadeElement::ConvertPosition(double InX,double InY,double InZ)
```

[Разбор связанной реализации](symbols-0940.md#sym-939998)

<a id="sym-940540"></a>

## FDatasmithFacadeElement::ConvertBackPosition

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 74 · prototype

```
FVector FDatasmithFacadeElement::ConvertBackPosition(double InX,double InY,double InZ)
```

[Разбор связанной реализации](symbols-0940.md#sym-939999)

<a id="sym-940541"></a>

## FDatasmithFacadeElement::ConvertDirection

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 76 · prototype

```
FVector3f FDatasmithFacadeElement::ConvertDirection(const FVector3f & In)
```

[Разбор связанной реализации](symbols-0940.md#sym-940000)

<a id="sym-940542"></a>

## FDatasmithFacadeElement::ConvertBackDirection

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 77 · prototype

```
FVector3f FDatasmithFacadeElement::ConvertBackDirection(const FVector3f & In)
```

[Разбор связанной реализации](symbols-0941.md#sym-940001)

<a id="sym-940543"></a>

## FDatasmithFacadeElement::ConvertPosition

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 78 · prototype

```
FVector3f FDatasmithFacadeElement::ConvertPosition(const FVector3f & In)
```

[Разбор связанной реализации](symbols-0941.md#sym-940002)

<a id="sym-940544"></a>

## FDatasmithFacadeElement::ConvertBackPosition

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 79 · prototype

```
FVector3f FDatasmithFacadeElement::ConvertBackPosition(const FVector3f & In)
```

[Разбор связанной реализации](symbols-0941.md#sym-940003)

<a id="sym-940545"></a>

## FDatasmithFacadeElement::ConvertDirection

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 81 · prototype

```
FVector3f FDatasmithFacadeElement::ConvertDirection(float InX,float InY,float InZ)
```

[Разбор связанной реализации](symbols-0941.md#sym-940004)

<a id="sym-940546"></a>

## FDatasmithFacadeElement::ConvertBackDirection

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 82 · prototype

```
FVector3f FDatasmithFacadeElement::ConvertBackDirection(float InX,float InY,float InZ)
```

[Разбор связанной реализации](symbols-0941.md#sym-940005)

<a id="sym-940547"></a>

## FDatasmithFacadeElement::ConvertPosition

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 83 · prototype

```
FVector3f FDatasmithFacadeElement::ConvertPosition(float InX,float InY,float InZ)
```

[Разбор связанной реализации](symbols-0941.md#sym-940006)

<a id="sym-940548"></a>

## FDatasmithFacadeElement::ConvertBackPosition

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 84 · prototype

```
FVector3f FDatasmithFacadeElement::ConvertBackPosition(float InX,float InY,float InZ)
```

[Разбор связанной реализации](symbols-0941.md#sym-940007)

<a id="sym-940549"></a>

## FDatasmithFacadeElement::ConvertTranslation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 86 · function

```
FVector FDatasmithFacadeElement::ConvertTranslation(FVector const & InVertex)
```

Возвращает результат ConvertPosition с аргументами InVertex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает ConvertPosition(InVertex)
```

<a id="sym-940550"></a>

## FDatasmithFacadeElement::ConvertTranslation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 87 · function

```
FVector3f FDatasmithFacadeElement::ConvertTranslation(FVector3f const & InVertex)
```

Возвращает результат ConvertPosition с аргументами InVertex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает ConvertPosition(InVertex)
```

<a id="sym-940551"></a>

## FDatasmithFacadeElement::ExportAsset

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 91 · prototype

```
void FDatasmithFacadeElement::ExportAsset(FString const & InAssetFolder)
```

[Разбор связанной реализации](symbols-0941.md#sym-940008)

Комментарий исходника

```
Build and export the Datasmith scene element asset when required.
This must be done before building a Datasmith scene element.
```

<a id="sym-940552"></a>

## FDatasmithFacadeElement::GetDatasmithElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 95 · function

```
TSharedRef<IDatasmithElement> & FDatasmithFacadeElement::GetDatasmithElement()
```

Границы Ctags · строки 95–95

```
95 Возвращает InternalDatasmithElement
```

<a id="sym-940553"></a>

## FDatasmithFacadeElement::GetDatasmithElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 97 · function

```
const TSharedRef<IDatasmithElement> & FDatasmithFacadeElement::GetDatasmithElement() const
```

Границы Ctags · строки 97–97

```
97 Возвращает InternalDatasmithElement
```

<a id="sym-940554"></a>

## FDatasmithFacadeElement::FDatasmithFacadeElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeElement.h, строка 101 · prototype

```
FDatasmithFacadeElement::FDatasmithFacadeElement(const TSharedRef<IDatasmithElement> & InElement)
```

[Разбор связанной реализации](symbols-0940.md#sym-939985)

<a id="sym-940555"></a>

## FDatasmithFacadeKeyValueProperty::FDatasmithFacadeKeyValueProperty

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeKeyValueProperty.h, строка 23 · prototype

```
FDatasmithFacadeKeyValueProperty::FDatasmithFacadeKeyValueProperty(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940009)

<a id="sym-940556"></a>

## FDatasmithFacadeKeyValueProperty::~FDatasmithFacadeKeyValueProperty

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeKeyValueProperty.h, строка 25 · function

```
FDatasmithFacadeKeyValueProperty::~FDatasmithFacadeKeyValueProperty()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-940557"></a>

## FDatasmithFacadeKeyValueProperty::GetPropertyType

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeKeyValueProperty.h, строка 28 · function

```
EKeyValuePropertyType FDatasmithFacadeKeyValueProperty::GetPropertyType() const
```

AST · строки 28–31

```
30 Возвращает static_cast<EKeyValuePropertyType>(GetDatasmithKeyValueProperty()->GetPropertyType())
```

<a id="sym-940558"></a>

## FDatasmithFacadeKeyValueProperty::SetPropertyType

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeKeyValueProperty.h, строка 34 · function

```
void FDatasmithFacadeKeyValueProperty::SetPropertyType(EKeyValuePropertyType InType)
```

AST · строки 34–37

```
36 Вызывает GetDatasmithKeyValueProperty()->SetPropertyType( static_cast<EDatasmithKeyValuePropertyType>(InType) )
```

<a id="sym-940559"></a>

## FDatasmithFacadeKeyValueProperty::GetValue

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeKeyValueProperty.h, строка 40 · function

```
const TCHAR * FDatasmithFacadeKeyValueProperty::GetValue() const
```

AST · строки 40–43

```
42 Возвращает GetDatasmithKeyValueProperty()->GetValue()
```

<a id="sym-940560"></a>

## FDatasmithFacadeKeyValueProperty::SetValue

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeKeyValueProperty.h, строка 46 · function

```
void FDatasmithFacadeKeyValueProperty::SetValue(const TCHAR * Value)
```

AST · строки 46–49

```
48 Вызывает GetDatasmithKeyValueProperty()->SetValue( Value )
```

<a id="sym-940561"></a>

## FDatasmithFacadeKeyValueProperty::FDatasmithFacadeKeyValueProperty

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeKeyValueProperty.h, строка 55 · prototype

```
FDatasmithFacadeKeyValueProperty::FDatasmithFacadeKeyValueProperty(const TSharedRef<IDatasmithKeyValueProperty> & InKeyValueProperty)
```

[Разбор связанной реализации](symbols-0941.md#sym-940010)

<a id="sym-940562"></a>

## FDatasmithFacadeKeyValueProperty::GetDatasmithKeyValueProperty

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeKeyValueProperty.h, строка 57 · function

```
TSharedRef<IDatasmithKeyValueProperty> FDatasmithFacadeKeyValueProperty::GetDatasmithKeyValueProperty() const
```

AST · строки 57–60

```
59 Возвращает StaticCastSharedRef<IDatasmithKeyValueProperty>( GetDatasmithElement() )
```

<a id="sym-940563"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDatasmithFacade,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-940564"></a>

## FDatasmithFacadeLog::FDatasmithFacadeLog

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeLog.h, строка 15 · prototype

```
FDatasmithFacadeLog::FDatasmithFacadeLog()
```

[Разбор связанной реализации](symbols-0941.md#sym-940012)

<a id="sym-940565"></a>

## FDatasmithFacadeLog::AddLine

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeLog.h, строка 18 · prototype

```
void FDatasmithFacadeLog::AddLine(const TCHAR * InLine)
```

[Разбор связанной реализации](symbols-0941.md#sym-940013)

Комментарий исходника

```
Append a text line to the log string.
```

<a id="sym-940566"></a>

## FDatasmithFacadeLog::MoreIndentation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeLog.h, строка 23 · prototype

```
void FDatasmithFacadeLog::MoreIndentation()
```

[Разбор связанной реализации](symbols-0941.md#sym-940014)

Комментарий исходника

```
Add one level of indentation for further logged text lines.
```

<a id="sym-940567"></a>

## FDatasmithFacadeLog::LessIndentation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeLog.h, строка 26 · prototype

```
void FDatasmithFacadeLog::LessIndentation()
```

[Разбор связанной реализации](symbols-0941.md#sym-940015)

Комментарий исходника

```
Remove one level of indentation for further logged text lines.
```

<a id="sym-940568"></a>

## FDatasmithFacadeLog::WriteFile

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeLog.h, строка 29 · prototype

```
void FDatasmithFacadeLog::WriteFile(const TCHAR * InFilePath) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940016)

Комментарий исходника

```
Write the multi-line log string into a text file.
```

<a id="sym-940569"></a>

## FDatasmithFacadeBaseMaterial::GetDatasmithMaterialType

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 23 · prototype

```
EDatasmithMaterialType FDatasmithFacadeBaseMaterial::GetDatasmithMaterialType() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940018)

<a id="sym-940570"></a>

## FDatasmithFacadeBaseMaterial::FDatasmithFacadeBaseMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 28 · prototype

```
FDatasmithFacadeBaseMaterial::FDatasmithFacadeBaseMaterial(const TSharedRef<IDatasmithBaseMaterialElement> & BaseMaterialElement)
```

[Разбор связанной реализации](symbols-0941.md#sym-940017)

<a id="sym-940571"></a>

## FDatasmithFacadeBaseMaterial::GetDatasmithMaterialType

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 32 · prototype

```
EDatasmithMaterialType FDatasmithFacadeBaseMaterial::GetDatasmithMaterialType(const TSharedRef<IDatasmithBaseMaterialElement> & InMaterial)
```

[Разбор связанной реализации](symbols-0941.md#sym-940019)

<a id="sym-940572"></a>

## FDatasmithFacadeBaseMaterial::GetDatasmithBaseMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 36 · prototype

```
TSharedRef<IDatasmithBaseMaterialElement> FDatasmithFacadeBaseMaterial::GetDatasmithBaseMaterial() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940020)

<a id="sym-940573"></a>

## FDatasmithFacadeBaseMaterial::GetNewFacadeBaseMaterialFromSharedPtr

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 38 · prototype

```
FDatasmithFacadeBaseMaterial * FDatasmithFacadeBaseMaterial::GetNewFacadeBaseMaterialFromSharedPtr(const TSharedPtr<IDatasmithBaseMaterialElement> & InMaterial)
```

[Разбор связанной реализации](symbols-0941.md#sym-940021)

<a id="sym-940574"></a>

## FDatasmithFacadeMaterialInstance::FDatasmithFacadeMaterialInstance

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 76 · prototype

```
FDatasmithFacadeMaterialInstance::FDatasmithFacadeMaterialInstance(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940022)

<a id="sym-940575"></a>

## FDatasmithFacadeMaterialInstance::~FDatasmithFacadeMaterialInstance

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 80 · function

```
FDatasmithFacadeMaterialInstance::~FDatasmithFacadeMaterialInstance()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-940576"></a>

## FDatasmithFacadeMaterialInstance::GetMaterialType

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 82 · prototype

```
EMaterialInstanceType FDatasmithFacadeMaterialInstance::GetMaterialType() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940024)

<a id="sym-940577"></a>

## FDatasmithFacadeMaterialInstance::SetMaterialType

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 84 · prototype

```
void FDatasmithFacadeMaterialInstance::SetMaterialType(EMaterialInstanceType InMaterialInstanceType)
```

[Разбор связанной реализации](symbols-0941.md#sym-940025)

<a id="sym-940578"></a>

## FDatasmithFacadeMaterialInstance::GetQuality

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 88 · prototype

```
EMaterialInstanceQuality FDatasmithFacadeMaterialInstance::GetQuality() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940026)

<a id="sym-940579"></a>

## FDatasmithFacadeMaterialInstance::SetQuality

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 90 · prototype

```
void FDatasmithFacadeMaterialInstance::SetQuality(EMaterialInstanceQuality InQuality)
```

[Разбор связанной реализации](symbols-0941.md#sym-940027)

<a id="sym-940580"></a>

## FDatasmithFacadeMaterialInstance::GetCustomMaterialPathName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 95 · prototype

```
const TCHAR * FDatasmithFacadeMaterialInstance::GetCustomMaterialPathName() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940028)

Комментарий исходника

```
Get the material path name used when material type is set to Custom
```

<a id="sym-940581"></a>

## FDatasmithFacadeMaterialInstance::SetCustomMaterialPathName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 98 · prototype

```
void FDatasmithFacadeMaterialInstance::SetCustomMaterialPathName(const TCHAR * InPathName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940029)

Комментарий исходника

```
Set the material path name used when material type is set to Custom
```

<a id="sym-940582"></a>

## FDatasmithFacadeMaterialInstance::AddColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 103 · prototype

```
void FDatasmithFacadeMaterialInstance::AddColor(const TCHAR * InPropertyName,unsigned char InR,unsigned char InG,unsigned char InB,unsigned char InA)
```

[Разбор связанной реализации](symbols-0941.md#sym-940030)

Комментарий исходника

```
Add a Datasmith material sRGBA color property.
```

<a id="sym-940583"></a>

## FDatasmithFacadeMaterialInstance::AddColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 112 · prototype

```
void FDatasmithFacadeMaterialInstance::AddColor(const TCHAR * InPropertyName,float InR,float InG,float InB,float InA)
```

[Разбор связанной реализации](symbols-0941.md#sym-940031)

Комментарий исходника

```
Add a Datasmith material linear color property.
```

<a id="sym-940584"></a>

## FDatasmithFacadeMaterialInstance::AddTexture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 121 · prototype

```
void FDatasmithFacadeMaterialInstance::AddTexture(const TCHAR * InPropertyName,const FDatasmithFacadeTexture * InTexture)
```

[Разбор связанной реализации](symbols-0941.md#sym-940032)

Комментарий исходника

```
Add a Datasmith material texture property.
```

<a id="sym-940585"></a>

## FDatasmithFacadeMaterialInstance::AddString

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 127 · prototype

```
void FDatasmithFacadeMaterialInstance::AddString(const TCHAR * InPropertyName,const TCHAR * InPropertyValue)
```

[Разбор связанной реализации](symbols-0941.md#sym-940033)

Комментарий исходника

```
Add a Datasmith material string property.
```

<a id="sym-940586"></a>

## FDatasmithFacadeMaterialInstance::AddFloat

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 133 · prototype

```
void FDatasmithFacadeMaterialInstance::AddFloat(const TCHAR * InPropertyName,float InPropertyValue)
```

[Разбор связанной реализации](symbols-0941.md#sym-940034)

Комментарий исходника

```
Add a Datasmith material float property.
```

<a id="sym-940587"></a>

## FDatasmithFacadeMaterialInstance::AddBoolean

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 139 · prototype

```
void FDatasmithFacadeMaterialInstance::AddBoolean(const TCHAR * InPropertyName,bool bInPropertyValue)
```

[Разбор связанной реализации](symbols-0941.md#sym-940035)

Комментарий исходника

```
Add a Datasmith material boolean property.
```

<a id="sym-940588"></a>

## FDatasmithFacadeMaterialInstance::GetPropertiesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 144 · prototype

```
int32 FDatasmithFacadeMaterialInstance::GetPropertiesCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940036)

<a id="sym-940589"></a>

## FDatasmithFacadeMaterialInstance::GetNewProperty

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 147 · prototype

```
FDatasmithFacadeKeyValueProperty * FDatasmithFacadeMaterialInstance::GetNewProperty(int32 PropertyIndex) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940037)

Комментарий исходника

```
Returns a new FDatasmithFacadeKeyValueProperty pointing to the KeyValueProperty at the given index, the returned value must be deleted after used, can be nullptr.
```

<a id="sym-940590"></a>

## FDatasmithFacadeMaterialInstance::GetNewPropertyByName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 152 · prototype

```
FDatasmithFacadeKeyValueProperty * FDatasmithFacadeMaterialInstance::GetNewPropertyByName(const TCHAR * PropertyName) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940038)

Комментарий исходника

```
Returns a new FDatasmithFacadeKeyValueProperty pointing to the KeyValueProperty with the given name, the returned value must be deleted after used, can be nullptr.
```

<a id="sym-940591"></a>

## FDatasmithFacadeMaterialInstance::FDatasmithFacadeMaterialInstance

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 160 · prototype

```
FDatasmithFacadeMaterialInstance::FDatasmithFacadeMaterialInstance(const TSharedRef<IDatasmithMaterialInstanceElement> & InMaterialRef)
```

[Разбор связанной реализации](symbols-0941.md#sym-940023)

<a id="sym-940592"></a>

## FDatasmithFacadeMaterialInstance::GetDatasmithMaterialInstance

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterial.h, строка 164 · prototype

```
TSharedRef<IDatasmithMaterialInstanceElement> FDatasmithFacadeMaterialInstance::GetDatasmithMaterialInstance() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940039)

<a id="sym-940593"></a>

## FDatasmithFacadeMaterialID::FDatasmithFacadeMaterialID

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialID.h, строка 13 · prototype

```
FDatasmithFacadeMaterialID::FDatasmithFacadeMaterialID(const TCHAR * MaterialIDName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940040)

<a id="sym-940594"></a>

## FDatasmithFacadeMaterialID::~FDatasmithFacadeMaterialID

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialID.h, строка 17 · function

```
FDatasmithFacadeMaterialID::~FDatasmithFacadeMaterialID()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-940595"></a>

## FDatasmithFacadeMaterialID::SetId

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialID.h, строка 19 · prototype

```
void FDatasmithFacadeMaterialID::SetId(int32 Id)
```

[Разбор связанной реализации](symbols-0941.md#sym-940042)

<a id="sym-940596"></a>

## FDatasmithFacadeMaterialID::GetId

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialID.h, строка 23 · prototype

```
int32 FDatasmithFacadeMaterialID::GetId() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940043)

<a id="sym-940597"></a>

## FDatasmithFacadeMaterialID::FDatasmithFacadeMaterialID

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialID.h, строка 29 · prototype

```
FDatasmithFacadeMaterialID::FDatasmithFacadeMaterialID(const TSharedRef<IDatasmithMaterialIDElement> & InMaterialElement)
```

[Разбор связанной реализации](symbols-0941.md#sym-940041)

<a id="sym-940598"></a>

## FDatasmithFacadeMaterialID::GetMaterialIDElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialID.h, строка 33 · prototype

```
TSharedRef<IDatasmithMaterialIDElement> FDatasmithFacadeMaterialID::GetMaterialIDElement() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940044)

<a id="sym-940599"></a>

## FDatasmithFacadeMaterialsUtils::FDatasmithFacadeMaterialsUtils

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 23 · prototype

```
FDatasmithFacadeMaterialsUtils::FDatasmithFacadeMaterialsUtils()
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-940600"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetUVOffset

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 28 · prototype

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetUVOffset(float X,float Y)
```

[Разбор связанной реализации](symbols-0941.md#sym-940045)

Комментарий исходника

```
UV space has its origin at top-left, with U going left-to-right, V top-to-bottom
```

<a id="sym-940601"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetUVOffset

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 29 · prototype

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetUVOffset(float & OutX,float & OutY) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940046)

<a id="sym-940602"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetUVTiling

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 32 · prototype

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetUVTiling(float X,float Y)
```

[Разбор связанной реализации](symbols-0941.md#sym-940047)

Комментарий исходника

```
FVector2D UVTiling;
```

<a id="sym-940603"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetUVTiling

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 33 · prototype

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetUVTiling(float & OutX,float & OutY) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940048)

<a id="sym-940604"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetRotationPivot

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 36 · prototype

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetRotationPivot(float X,float Y,float Z)
```

[Разбор связанной реализации](symbols-0941.md#sym-940049)

Комментарий исходника

```
W rotation center
```

<a id="sym-940605"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetRotationPivot

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 37 · prototype

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetRotationPivot(float & OutX,float & OutY,float & OutZ) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940050)

<a id="sym-940606"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetRotationAngle

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 40 · prototype

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetRotationAngle(float Angle)
```

[Разбор связанной реализации](symbols-0941.md#sym-940051)

Комментарий исходника

```
W rotation in degrees (rotation is counterclockwise)
```

<a id="sym-940607"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetRotationAngle

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 41 · prototype

```
float FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetRotationAngle() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940052)

<a id="sym-940608"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetChannelIndex

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 44 · prototype

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetChannelIndex(uint8 ChannelIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940053)

Комментарий исходника

```
UV channel to use
```

<a id="sym-940609"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetChannelIndex

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 45 · prototype

```
uint8 FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetChannelIndex() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940054)

<a id="sym-940610"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetIsUsingRealWorldScale

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 48 · prototype

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetIsUsingRealWorldScale(bool bIsUsingRealWorldScale)
```

Комментарий исходника

```
Enable "Real-World Scale" behavior as in 3ds max
```

<a id="sym-940611"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetIsUsingRealWorldScale

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 49 · prototype

```
bool FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetIsUsingRealWorldScale() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940056)

<a id="sym-940612"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetMirrorU

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 52 · prototype

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetMirrorU(bool bMirrorU)
```

[Разбор связанной реализации](symbols-0941.md#sym-940057)

Комментарий исходника

```
Enable mirroring of texture in U and V
```

<a id="sym-940613"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetMirrorU

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 53 · prototype

```
bool FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetMirrorU() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940058)

<a id="sym-940614"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetMirrorV

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 54 · prototype

```
void FDatasmithFacadeMaterialsUtils::FUVEditParameters::SetMirrorV(bool bMirrorV)
```

[Разбор связанной реализации](symbols-0941.md#sym-940059)

<a id="sym-940615"></a>

## FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetMirrorV

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 55 · prototype

```
bool FDatasmithFacadeMaterialsUtils::FUVEditParameters::GetMirrorV() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940060)

<a id="sym-940616"></a>

## FDatasmithFacadeMaterialsUtils::CreateNewFacadeTextureExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 72 · prototype

```
FDatasmithFacadeMaterialExpressionTexture * FDatasmithFacadeMaterialsUtils::CreateNewFacadeTextureExpression(FDatasmithFacadeUEPbrMaterial & MaterialElement,const TCHAR * ParameterName,const TCHAR * TextureMapPath,const FUVEditParameters & UVParameters)
```

[Разбор связанной реализации](symbols-0941.md#sym-940066)

Комментарий исходника

```
Generate material expressions on a given DatasmithUEPbrMaterialElement to output a texture with UV settings applied to it
The returned pointer must be deleted after use.
@param MaterialElement		The UEPbrMaterialElement on which to create the material expressions
@param ParameterName			The display name for the Texture expression
@param TextureMapPath		The texture to use for the Texture expression
@param UVParameters			The UVEditParameters to apply
@return						Texture expression with UVEdit applied to it; nullptr if no TextureMapPath is specified
```

<a id="sym-940617"></a>

## FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::FWeightedMaterialExpressionParameters

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 78 · function

```
FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::FWeightedMaterialExpressionParameters(float InWeight)
```

AST · строки 78–82

```
79 Инициализирует — : Weight( InWeight ) , TextureMode( FDatasmithFacadeTexture::ETextureMode::Diffuse ) , Expression( nullptr, TSharedPtr<IDatasmithUEPbrMaterialElement>() )
82 Пустое тело функции.
```

<a id="sym-940618"></a>

## FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 85 · prototype

```
void FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetColor(float R,float G,float B,float A)
```

[Разбор связанной реализации](symbols-0941.md#sym-940061)

Комментарий исходника

```
Set the color parameter taking linear channel input.
```

<a id="sym-940619"></a>

## FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetColorsRGB

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 87 · prototype

```
void FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetColorsRGB(uint8 R,uint8 G,uint8 B,uint8 A)
```

[Разбор связанной реализации](symbols-0941.md#sym-940062)

Комментарий исходника

```
Set the color parameter taking non-linear sRGB channel input.
```

<a id="sym-940620"></a>

## FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetScalar

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 89 · prototype

```
void FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetScalar(float Value)
```

[Разбор связанной реализации](symbols-0941.md#sym-940063)

<a id="sym-940621"></a>

## FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetTextureMode

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 91 · prototype

```
void FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetTextureMode(FDatasmithFacadeTexture::ETextureMode InTextureMode)
```

[Разбор связанной реализации](symbols-0941.md#sym-940064)

<a id="sym-940622"></a>

## FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 93 · prototype

```
void FDatasmithFacadeMaterialsUtils::FWeightedMaterialExpressionParameters::SetExpression(const FDatasmithFacadeMaterialExpression & InExpression)
```

[Разбор связанной реализации](symbols-0941.md#sym-940065)

<a id="sym-940623"></a>

## FDatasmithFacadeMaterialsUtils::CreateNewFacadeWeightedMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 120 · prototype

```
FDatasmithFacadeMaterialExpression * FDatasmithFacadeMaterialsUtils::CreateNewFacadeWeightedMaterialExpression(FDatasmithFacadeUEPbrMaterial & MaterialElement,const TCHAR * ParameterName,FWeightedMaterialExpressionParameters & WeightedExpressionParameter)
```

[Разбор связанной реализации](symbols-0941.md#sym-940067)

Комментарий исходника

```
Generate material expressions on a given FDatasmithFacadeUEPbrMaterial that output a color or scalar interpolated with a MaterialExpression.
The returned pointer must be deleted after use.
@param MaterialElement				The UEPbrMaterialElement on which to create the material expressions
@param ParameterName					The display name for the Color or Scalar input
@param WeightedExpressionParamater	The structure defining the parameters of this weighted expression.
```

<a id="sym-940624"></a>

## FDatasmithFacadeMaterialsUtils::CreateSimpleTextureElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMaterialsUtils.h, строка 129 · prototype

```
FDatasmithFacadeTexture * FDatasmithFacadeMaterialsUtils::CreateSimpleTextureElement(const TCHAR * InTextureFilePath,FDatasmithFacadeTexture::ETextureMode InTextureMode=FDatasmithFacadeTexture::ETextureMode::Diffuse)
```

[Разбор связанной реализации](symbols-0941.md#sym-940068)

Комментарий исходника

```
Create a new FDatasmithFacadeTexture and automatically fill its properties from the given arguments.
The returned pointer can be null if the path in empty and must be deleted after use.

@param InTextureFilePath	The file path of the texture, used to determine the texture name and label as well.
@param InTextureMode		The mode of the texture, used to determine the texture name and label as well.
```

<a id="sym-940625"></a>

## FDatasmithFacadeMesh::FDatasmithFacadeMesh

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 17 · function

```
FDatasmithFacadeMesh::FDatasmithFacadeMesh()
```

AST · строки 17–20

```
18 Инициализирует — : RootOwnerMesh(MakeShared<FDatasmithMesh>()) , InternalMesh(RootOwnerMesh.Get())
20 Пустое тело функции.
```

<a id="sym-940626"></a>

## FDatasmithFacadeMesh::SetName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 22 · function

```
void FDatasmithFacadeMesh::SetName(const TCHAR * InName)
```

AST · строки 22–27

```
26 Вызывает GetDatasmithMesh().SetName(InName)
```

<a id="sym-940627"></a>

## FDatasmithFacadeMesh::GetName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 29 · function

```
const TCHAR * FDatasmithFacadeMesh::GetName() const
```

AST · строки 29–32

```
31 Возвращает GetDatasmithMesh().GetName()
```

<a id="sym-940628"></a>

## FDatasmithFacadeMesh::CalculateHash

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 35 · prototype

```
void FDatasmithFacadeMesh::CalculateHash(TCHAR OutBuffer[33],size_t BufferSize) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940069)

Комментарий исходника

```
Return a MD5 hash of the content of the Datasmith Mesh
```

<a id="sym-940629"></a>

## FDatasmithFacadeMesh::SetFacesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 41 · function

```
void FDatasmithFacadeMesh::SetFacesCount(int32 NumFaces)
```

AST · строки 41–46

```
45 Вызывает GetDatasmithMesh().SetFacesCount(NumFaces)
```

<a id="sym-940630"></a>

## FDatasmithFacadeMesh::GetFacesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 49 · function

```
int32 FDatasmithFacadeMesh::GetFacesCount() const
```

AST · строки 49–52

```
51 Возвращает GetDatasmithMesh().GetFacesCount()
```

<a id="sym-940631"></a>

## FDatasmithFacadeMesh::SetFace

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 62 · function

```
void FDatasmithFacadeMesh::SetFace(int32 Index,int32 Vertex1,int32 Vertex2,int32 Vertex3,int32 MaterialId=0)
```

AST · строки 62–71

```
70 Вызывает GetDatasmithMesh().SetFace(Index, Vertex1, Vertex2, Vertex3, MaterialId)
```

<a id="sym-940632"></a>

## FDatasmithFacadeMesh::GetFace

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 73 · function

```
void FDatasmithFacadeMesh::GetFace(int32 Index,int32 & OutVertex1,int32 & OutVertex2,int32 & OutVertex3,int32 & OutMaterialId) const
```

AST · строки 73–82

```
81 Вызывает GetDatasmithMesh().GetFace(Index, OutVertex1, OutVertex2, OutVertex3, OutMaterialId)
```

<a id="sym-940633"></a>

## FDatasmithFacadeMesh::SetFaceSmoothingMask

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 90 · function

```
void FDatasmithFacadeMesh::SetFaceSmoothingMask(int32 Index,uint32 SmoothingMask)
```

AST · строки 90–96

```
95 Вызывает GetDatasmithMesh().SetFaceSmoothingMask(Index, SmoothingMask)
```

<a id="sym-940634"></a>

## FDatasmithFacadeMesh::GetFaceSmoothingMask

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 103 · function

```
uint32 FDatasmithFacadeMesh::GetFaceSmoothingMask(int32 Index) const
```

AST · строки 103–108

```
107 Возвращает GetDatasmithMesh().GetFaceSmoothingMask(Index)
```

<a id="sym-940635"></a>

## FDatasmithFacadeMesh::GetMaterialsCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 110 · function

```
int32 FDatasmithFacadeMesh::GetMaterialsCount() const
```

AST · строки 110–113

```
112 Возвращает GetDatasmithMesh().GetMaterialsCount()
```

<a id="sym-940636"></a>

## FDatasmithFacadeMesh::IsMaterialIdUsed

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 115 · function

```
bool FDatasmithFacadeMesh::IsMaterialIdUsed(int32 MaterialId) const
```

AST · строки 115–120

```
119 Возвращает GetDatasmithMesh().IsMaterialIdUsed(MaterialId)
```

<a id="sym-940637"></a>

## FDatasmithFacadeMesh::SetVerticesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 126 · function

```
void FDatasmithFacadeMesh::SetVerticesCount(int32 NumVerts)
```

AST · строки 126–131

```
130 Вызывает GetDatasmithMesh().SetVerticesCount(NumVerts)
```

<a id="sym-940638"></a>

## FDatasmithFacadeMesh::GetVerticesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 134 · function

```
int32 FDatasmithFacadeMesh::GetVerticesCount() const
```

AST · строки 134–137

```
136 Возвращает GetDatasmithMesh().GetVerticesCount()
```

<a id="sym-940639"></a>

## FDatasmithFacadeMesh::SetVertex

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 147 · prototype

```
void FDatasmithFacadeMesh::SetVertex(int32 Index,float X,float Y,float Z)
```

[Разбор связанной реализации](symbols-0941.md#sym-940070)

Комментарий исходника

```
Sets the 3d position of the vertex

@param Index value to choose the vertex that will be affected
@x position on the x axis
@y position on the y axis
@z position on the z axis
```

<a id="sym-940640"></a>

## FDatasmithFacadeMesh::GetVertex

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 154 · prototype

```
void FDatasmithFacadeMesh::GetVertex(int32 Index,float & OutX,float & OutY,float & OutZ) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940071)

<a id="sym-940641"></a>

## FDatasmithFacadeMesh::SetNormal

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 172 · prototype

```
void FDatasmithFacadeMesh::SetNormal(int32 Index,float X,float Y,float Z)
```

[Разбор связанной реализации](symbols-0941.md#sym-940072)

Комментарий исходника

```
Sets the 3d normal

@param Index value to choose the normal that will be affected
@x direction on the x axis
@y direction on the y axis
@z direction on the z axis
```

<a id="sym-940642"></a>

## FDatasmithFacadeMesh::GetNormal

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 179 · prototype

```
void FDatasmithFacadeMesh::GetNormal(int32 Index,float & OutX,float & OutY,float & OutZ) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940073)

<a id="sym-940643"></a>

## FDatasmithFacadeMesh::SetUVChannelsCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 194 · function

```
void FDatasmithFacadeMesh::SetUVChannelsCount(int32 ChannelCount)
```

AST · строки 194–199

```
198 Вызывает GetDatasmithMesh().SetUVChannelsCount(ChannelCount)
```

<a id="sym-940644"></a>

## FDatasmithFacadeMesh::AddUVChannel

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 204 · function

```
void FDatasmithFacadeMesh::AddUVChannel()
```

AST · строки 204–207

```
206 Вызывает GetDatasmithMesh().AddUVChannel()
```

<a id="sym-940645"></a>

## FDatasmithFacadeMesh::RemoveUVChannel

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 212 · function

```
void FDatasmithFacadeMesh::RemoveUVChannel()
```

AST · строки 212–215

```
214 Вызывает GetDatasmithMesh().RemoveUVChannel()
```

<a id="sym-940646"></a>

## FDatasmithFacadeMesh::GetUVChannelsCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 218 · function

```
int32 FDatasmithFacadeMesh::GetUVChannelsCount() const
```

AST · строки 218–221

```
220 Возвращает GetDatasmithMesh().GetUVChannelsCount()
```

<a id="sym-940647"></a>

## FDatasmithFacadeMesh::SetUVCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 229 · function

```
void FDatasmithFacadeMesh::SetUVCount(int32 Channel,int32 NumVerts)
```

AST · строки 229–235

```
234 Возвращает GetDatasmithMesh().SetUVCount(Channel, NumVerts)
```

<a id="sym-940648"></a>

## FDatasmithFacadeMesh::GetUVCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 238 · function

```
int32 FDatasmithFacadeMesh::GetUVCount(int32 Channel) const
```

AST · строки 238–243

```
242 Возвращает GetDatasmithMesh().GetUVCount(Channel)
```

<a id="sym-940649"></a>

## FDatasmithFacadeMesh::SetUV

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 252 · function

```
void FDatasmithFacadeMesh::SetUV(int32 Channel,int32 Index,double U,double V)
```

AST · строки 252–260

```
259 Возвращает GetDatasmithMesh().SetUV(Channel, Index, U, V)
```

<a id="sym-940650"></a>

## FDatasmithFacadeMesh::GetHashForUVChannel

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 265 · function

```
uint32 FDatasmithFacadeMesh::GetHashForUVChannel(int32 Channel) const
```

AST · строки 265–270

```
269 Возвращает GetDatasmithMesh().GetHashForUVChannel(Channel)
```

<a id="sym-940651"></a>

## FDatasmithFacadeMesh::GetUV

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 278 · function

```
void FDatasmithFacadeMesh::GetUV(int32 Channel,int32 Index,double & OutU,double & OutV) const
```

AST · строки 278–288

```
285 Объявляет — FVector2D UV(GetDatasmithMesh().GetUV(Channel, Index));
286 Записывает в OutU значение UV.X
287 Записывает в OutV значение UV.Y
```

<a id="sym-940652"></a>

## FDatasmithFacadeMesh::SetFaceUV

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 299 · function

```
void FDatasmithFacadeMesh::SetFaceUV(int32 Index,int32 Channel,int32 Vertex1,int32 Vertex2,int32 Vertex3)
```

AST · строки 299–308

```
307 Возвращает GetDatasmithMesh().SetFaceUV(Index, Channel, Vertex1, Vertex2, Vertex3)
```

<a id="sym-940653"></a>

## FDatasmithFacadeMesh::GetFaceUV

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 319 · function

```
void FDatasmithFacadeMesh::GetFaceUV(int32 Index,int32 Channel,int32 & OutVertex1,int32 & OutVertex2,int32 & OutVertex3) const
```

AST · строки 319–328

```
327 Вызывает GetDatasmithMesh().GetFaceUV(Index, Channel, OutVertex1, OutVertex2, OutVertex3)
```

<a id="sym-940654"></a>

## FDatasmithFacadeMesh::GetVertexColorCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 331 · function

```
int32 FDatasmithFacadeMesh::GetVertexColorCount() const
```

AST · строки 331–334

```
333 Возвращает GetDatasmithMesh().GetVertexColorCount()
```

<a id="sym-940655"></a>

## FDatasmithFacadeMesh::SetVertexColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 342 · function

```
void FDatasmithFacadeMesh::SetVertexColor(int32 Index,uint8 R,uint8 G,uint8 B,uint8 A)
```

AST · строки 342–351

```
350 Возвращает GetDatasmithMesh().SetVertexColor( Index, FColor(R, G, B, A) )
```

<a id="sym-940656"></a>

## FDatasmithFacadeMesh::GetVertexColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 358 · function

```
void FDatasmithFacadeMesh::GetVertexColor(int32 Index,uint8 & OutR,uint8 OutG,uint8 & OutB,uint8 & OutA) const
```

AST · строки 358–371

```
366 Объявляет — FColor VertexColor(GetDatasmithMesh().GetVertexColor(Index));
367 Записывает в OutR значение VertexColor.R
368 Записывает в OutG значение VertexColor.G
369 Записывает в OutB значение VertexColor.B
370 Записывает в OutA значение VertexColor.A
```

<a id="sym-940657"></a>

## FDatasmithFacadeMesh::SetLightmapSourceUVChannel

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 377 · function

```
void FDatasmithFacadeMesh::SetLightmapSourceUVChannel(int32 Channel)
```

AST · строки 377–382

```
381 Возвращает GetDatasmithMesh().SetLightmapSourceUVChannel(Channel)
```

<a id="sym-940658"></a>

## FDatasmithFacadeMesh::GetLightmapSourceUVChannel

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 385 · function

```
int32 FDatasmithFacadeMesh::GetLightmapSourceUVChannel() const
```

AST · строки 385–388

```
387 Возвращает GetDatasmithMesh().GetLightmapSourceUVChannel()
```

<a id="sym-940659"></a>

## FDatasmithFacadeMesh::AddLOD

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 395 · function

```
void FDatasmithFacadeMesh::AddLOD(const FDatasmithFacadeMesh & InLODMesh)
```

AST · строки 395–395

```
395 Вызывает GetDatasmithMesh().AddLOD(InLODMesh.GetDatasmithMesh())
```

<a id="sym-940660"></a>

## FDatasmithFacadeMesh::GetLODsCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 396 · function

```
int32 FDatasmithFacadeMesh::GetLODsCount() const
```

AST · строки 396–396

```
396 Возвращает GetDatasmithMesh().GetLODsCount()
```

<a id="sym-940661"></a>

## FDatasmithFacadeMesh::GetNewLOD

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 397 · function

```
FDatasmithFacadeMesh * FDatasmithFacadeMesh::GetNewLOD(int32 Index)
```

AST · строки 397–405

```
399 Если (FDatasmithMesh* MeshLOD = GetDatasmithMesh().GetLOD(Index))
401   Возвращает new FDatasmithFacadeMesh(RootOwnerMesh, *MeshLOD)
404 Возвращает nullptr
```

<a id="sym-940662"></a>

## FDatasmithFacadeMesh::ComputeArea

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 411 · function

```
float FDatasmithFacadeMesh::ComputeArea() const
```

AST · строки 411–414

```
413 Возвращает GetDatasmithMesh().ComputeArea()
```

<a id="sym-940663"></a>

## FDatasmithFacadeMesh::FDatasmithFacadeMesh

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 422 · function

```
FDatasmithFacadeMesh::FDatasmithFacadeMesh(const TSharedRef<FDatasmithMesh> & InRootOwnerMesh,FDatasmithMesh & InReferencedMesh)
```

AST · строки 422–428

```
426 Инициализирует — : RootOwnerMesh(InRootOwnerMesh) , InternalMesh(InReferencedMesh)
428 Пустое тело функции.
```

<a id="sym-940664"></a>

## FDatasmithFacadeMesh::GetDatasmithMesh

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 430 · function

```
FDatasmithMesh & FDatasmithFacadeMesh::GetDatasmithMesh()
```

Границы Ctags · строки 430–430

```
430 Возвращает InternalMesh
```

<a id="sym-940665"></a>

## FDatasmithFacadeMesh::GetDatasmithMesh

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 431 · function

```
const FDatasmithMesh & FDatasmithFacadeMesh::GetDatasmithMesh() const
```

Границы Ctags · строки 431–431

```
431 Возвращает InternalMesh
```

<a id="sym-940666"></a>

## FDatasmithFacadeMeshElement::FDatasmithFacadeMeshElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 441 · prototype

```
FDatasmithFacadeMeshElement::FDatasmithFacadeMeshElement(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940074)

<a id="sym-940667"></a>

## FDatasmithFacadeMeshElement::GetFile

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 446 · function

```
const TCHAR * FDatasmithFacadeMeshElement::GetFile() const
```

AST · строки 446–449

```
448 Возвращает GetDatasmithMeshElement()->GetFile()
```

<a id="sym-940668"></a>

## FDatasmithFacadeMeshElement::SetFile

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 452 · function

```
void FDatasmithFacadeMeshElement::SetFile(const TCHAR * InFile)
```

AST · строки 452–457

```
456 Вызывает GetDatasmithMeshElement()->SetFile(InFile)
```

<a id="sym-940669"></a>

## FDatasmithFacadeMeshElement::GetFileHash

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 460 · prototype

```
void FDatasmithFacadeMeshElement::GetFileHash(TCHAR OutBuffer[33],size_t BufferSize) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940076)

Комментарий исходника

```
Return a string representation of a MD5 hash of the content of the Mesh Element. Used in CalculateElementHash to quickly identify Element with identical content
```

<a id="sym-940670"></a>

## FDatasmithFacadeMeshElement::SetFileHash

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 466 · prototype

```
void FDatasmithFacadeMeshElement::SetFileHash(const TCHAR * Hash)
```

[Разбор связанной реализации](symbols-0941.md#sym-940077)

Комментарий исходника

```
Set the MD5 hash of the current texture file. This should be a hash of its content.
```

<a id="sym-940671"></a>

## FDatasmithFacadeMeshElement::SetDimensions

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 478 · function

```
void FDatasmithFacadeMeshElement::SetDimensions(float InArea,float InWidth,float InHeight,float InDepth)
```

AST · строки 478–486

```
485 Вызывает GetDatasmithMeshElement()->SetDimensions(InArea, InWidth, InHeight, InDepth)
```

<a id="sym-940672"></a>

## FDatasmithFacadeMeshElement::GetArea

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 489 · function

```
float FDatasmithFacadeMeshElement::GetArea() const
```

AST · строки 489–492

```
491 Возвращает GetDatasmithMeshElement()->GetArea()
```

<a id="sym-940673"></a>

## FDatasmithFacadeMeshElement::GetWidth

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 495 · function

```
float FDatasmithFacadeMeshElement::GetWidth() const
```

AST · строки 495–498

```
497 Возвращает GetDatasmithMeshElement()->GetWidth()
```

<a id="sym-940674"></a>

## FDatasmithFacadeMeshElement::GetHeight

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 501 · function

```
float FDatasmithFacadeMeshElement::GetHeight() const
```

AST · строки 501–504

```
503 Возвращает GetDatasmithMeshElement()->GetHeight()
```

<a id="sym-940675"></a>

## FDatasmithFacadeMeshElement::GetDepth

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 507 · function

```
float FDatasmithFacadeMeshElement::GetDepth() const
```

AST · строки 507–510

```
509 Возвращает GetDatasmithMeshElement()->GetDepth()
```

<a id="sym-940676"></a>

## FDatasmithFacadeMeshElement::GetLightmapCoordinateIndex

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 513 · function

```
int32 FDatasmithFacadeMeshElement::GetLightmapCoordinateIndex() const
```

AST · строки 513–516

```
515 Возвращает GetDatasmithMeshElement()->GetLightmapCoordinateIndex()
```

<a id="sym-940677"></a>

## FDatasmithFacadeMeshElement::SetLightmapCoordinateIndex

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 522 · function

```
void FDatasmithFacadeMeshElement::SetLightmapCoordinateIndex(int32 UVChannel)
```

AST · строки 522–525

```
524 Вызывает GetDatasmithMeshElement()->SetLightmapCoordinateIndex(UVChannel)
```

<a id="sym-940678"></a>

## FDatasmithFacadeMeshElement::GetLightmapSourceUV

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 528 · function

```
int32 FDatasmithFacadeMeshElement::GetLightmapSourceUV() const
```

AST · строки 528–531

```
530 Возвращает GetDatasmithMeshElement()->GetLightmapSourceUV()
```

<a id="sym-940679"></a>

## FDatasmithFacadeMeshElement::SetLightmapSourceUV

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 534 · function

```
void FDatasmithFacadeMeshElement::SetLightmapSourceUV(int32 UVChannel)
```

AST · строки 534–537

```
536 Вызывает GetDatasmithMeshElement()->SetLightmapSourceUV(UVChannel)
```

<a id="sym-940680"></a>

## FDatasmithFacadeMeshElement::SetMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 540 · function

```
void FDatasmithFacadeMeshElement::SetMaterial(const TCHAR * MaterialPathName,int32 SlotId)
```

AST · строки 540–543

```
542 Вызывает GetDatasmithMeshElement()->SetMaterial(MaterialPathName, SlotId)
```

<a id="sym-940681"></a>

## FDatasmithFacadeMeshElement::GetMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 546 · function

```
const TCHAR * FDatasmithFacadeMeshElement::GetMaterial(int32 SlotId) const
```

AST · строки 546–549

```
548 Возвращает GetDatasmithMeshElement()->GetMaterial(SlotId)
```

<a id="sym-940682"></a>

## FDatasmithFacadeMeshElement::GetMaterialSlotCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 552 · function

```
int32 FDatasmithFacadeMeshElement::GetMaterialSlotCount() const
```

AST · строки 552–555

```
554 Возвращает GetDatasmithMeshElement()->GetMaterialSlotCount()
```

<a id="sym-940683"></a>

## FDatasmithFacadeMeshElement::GetMaterialSlotAt

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 558 · prototype

```
FDatasmithFacadeMaterialID * FDatasmithFacadeMeshElement::GetMaterialSlotAt(int32 Index)
```

[Разбор связанной реализации](symbols-0941.md#sym-940078)

Комментарий исходника

```
Get the material mapping for slot Index
```

<a id="sym-940684"></a>

## FDatasmithFacadeMeshElement::FDatasmithFacadeMeshElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 566 · prototype

```
FDatasmithFacadeMeshElement::FDatasmithFacadeMeshElement(const TSharedRef<IDatasmithMeshElement> & InMeshElement)
```

[Разбор связанной реализации](symbols-0941.md#sym-940075)

<a id="sym-940685"></a>

## FDatasmithFacadeMeshElement::GetDatasmithMeshElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMesh.h, строка 570 · function

```
TSharedRef<IDatasmithMeshElement> FDatasmithFacadeMeshElement::GetDatasmithMeshElement() const
```

AST · строки 570–573

```
572 Возвращает StaticCastSharedRef<IDatasmithMeshElement>(InternalDatasmithElement)
```

<a id="sym-940686"></a>

## FDatasmithFacadeMetaData::FDatasmithFacadeMetaData

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 16 · prototype

```
FDatasmithFacadeMetaData::FDatasmithFacadeMetaData(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940079)

<a id="sym-940687"></a>

## FDatasmithFacadeMetaData::AddPropertyBoolean

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 21 · prototype

```
void FDatasmithFacadeMetaData::AddPropertyBoolean(const TCHAR * InPropertyName,bool bInPropertyValue)
```

[Разбор связанной реализации](symbols-0941.md#sym-940081)

Комментарий исходника

```
Add a property boolean property to the Datasmith actor.
```

<a id="sym-940688"></a>

## FDatasmithFacadeMetaData::AddPropertyColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 27 · prototype

```
void FDatasmithFacadeMetaData::AddPropertyColor(const TCHAR * InPropertyName,uint8 InR,uint8 InG,uint8 InB,uint8 InA)
```

[Разбор связанной реализации](symbols-0941.md#sym-940082)

Комментарий исходника

```
Add a property sRGBA color property to the Datasmith actor.
```

<a id="sym-940689"></a>

## FDatasmithFacadeMetaData::AddPropertyFloat

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 36 · prototype

```
void FDatasmithFacadeMetaData::AddPropertyFloat(const TCHAR * InPropertyName,float InPropertyValue)
```

[Разбор связанной реализации](symbols-0941.md#sym-940083)

Комментарий исходника

```
Add a property float property to the Datasmith actor.
```

<a id="sym-940690"></a>

## FDatasmithFacadeMetaData::AddPropertyString

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 42 · prototype

```
void FDatasmithFacadeMetaData::AddPropertyString(const TCHAR * InPropertyName,const TCHAR * InPropertyValue)
```

[Разбор связанной реализации](symbols-0941.md#sym-940084)

Комментарий исходника

```
Add a property string property to the Datasmith actor.
```

<a id="sym-940691"></a>

## FDatasmithFacadeMetaData::AddPropertyTexture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 48 · prototype

```
void FDatasmithFacadeMetaData::AddPropertyTexture(const TCHAR * InPropertyName,const TCHAR * InTextureFilePath)
```

[Разбор связанной реализации](symbols-0941.md#sym-940085)

Комментарий исходника

```
Add a property texture property to the Datasmith actor.
```

<a id="sym-940692"></a>

## FDatasmithFacadeMetaData::AddPropertyVector

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 54 · prototype

```
void FDatasmithFacadeMetaData::AddPropertyVector(const TCHAR * InPropertyName,const TCHAR * InPropertyValue)
```

[Разбор связанной реализации](symbols-0941.md#sym-940086)

Комментарий исходника

```
Add a property vector property to the Datasmith actor.
```

<a id="sym-940693"></a>

## FDatasmithFacadeMetaData::AddProperty

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 59 · prototype

```
void FDatasmithFacadeMetaData::AddProperty(const FDatasmithFacadeKeyValueProperty * InProperty)
```

[Разбор связанной реализации](symbols-0941.md#sym-940087)

<a id="sym-940694"></a>

## FDatasmithFacadeMetaData::GetPropertiesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 64 · prototype

```
int32 FDatasmithFacadeMetaData::GetPropertiesCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940088)

Комментарий исходника

```
Get the total amount of properties in this meta data.
```

<a id="sym-940695"></a>

## FDatasmithFacadeMetaData::GetNewProperty

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 67 · prototype

```
FDatasmithFacadeKeyValueProperty * FDatasmithFacadeMetaData::GetNewProperty(int32 PropertyIndex) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940089)

Комментарий исходника

```
Returns a new FDatasmithFacadeKeyValueProperty pointing to the KeyValueProperty at the given index, the returned value must be deleted after used, can be nullptr.
```

<a id="sym-940696"></a>

## FDatasmithFacadeMetaData::SetAssociatedElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 72 · prototype

```
void FDatasmithFacadeMetaData::SetAssociatedElement(const FDatasmithFacadeElement * Element)
```

[Разбор связанной реализации](symbols-0941.md#sym-940090)

Комментарий исходника

```
Sets the Datasmith element that is associated with this meta data
```

<a id="sym-940697"></a>

## FDatasmithFacadeMetaData::RemoveProperty

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 77 · prototype

```
void FDatasmithFacadeMetaData::RemoveProperty(const FDatasmithFacadeKeyValueProperty * Property)
```

[Разбор связанной реализации](symbols-0941.md#sym-940091)

Комментарий исходника

```
Remove the property from this meta data
```

<a id="sym-940698"></a>

## FDatasmithFacadeMetaData::ResetProperties

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 82 · function

```
void FDatasmithFacadeMetaData::ResetProperties()
```

AST · строки 82–85

```
84 Вызывает GetDatasmithMetaDataElement()->ResetProperties()
```

<a id="sym-940699"></a>

## FDatasmithFacadeMetaData::FDatasmithFacadeMetaData

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 91 · prototype

```
FDatasmithFacadeMetaData::FDatasmithFacadeMetaData(const TSharedRef<IDatasmithMetaDataElement> & InMetaDataElement)
```

[Разбор связанной реализации](symbols-0941.md#sym-940080)

<a id="sym-940700"></a>

## FDatasmithFacadeMetaData::GetDatasmithMetaDataElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeMetaData.h, строка 95 · prototype

```
TSharedRef<IDatasmithMetaDataElement> FDatasmithFacadeMetaData::GetDatasmithMetaDataElement() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940092)

<a id="sym-940701"></a>

## FDatasmithFacadeScene::FDatasmithFacadeScene

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 35 · prototype

```
FDatasmithFacadeScene::FDatasmithFacadeScene(const TCHAR * InApplicationHostName,const TCHAR * InApplicationVendorName,const TCHAR * InApplicationProductName,const TCHAR * InApplicationProductVersion)
```

[Разбор связанной реализации](symbols-0941.md#sym-940093)

<a id="sym-940702"></a>

## FDatasmithFacadeScene::AddActor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 43 · prototype

```
void FDatasmithFacadeScene::AddActor(FDatasmithFacadeActor * InActorPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940094)

Комментарий исходника

```
Collect an element for the Datasmith scene to build.
```

<a id="sym-940703"></a>

## FDatasmithFacadeScene::GetActorsCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 47 · prototype

```
int32 FDatasmithFacadeScene::GetActorsCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940095)

<a id="sym-940704"></a>

## FDatasmithFacadeScene::GetNewActor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 49 · prototype

```
FDatasmithFacadeActor * FDatasmithFacadeScene::GetNewActor(int32 ActorIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940096)

<a id="sym-940705"></a>

## FDatasmithFacadeScene::RemoveActor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 53 · prototype

```
void FDatasmithFacadeScene::RemoveActor(FDatasmithFacadeActor * InActorPtr,EActorRemovalRule RemovalRule=EActorRemovalRule::RemoveChildren)
```

[Разбор связанной реализации](symbols-0941.md#sym-940097)

<a id="sym-940706"></a>

## FDatasmithFacadeScene::RemoveActorAt

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 58 · function

```
void FDatasmithFacadeScene::RemoveActorAt(int32 ActorIndex,EActorRemovalRule RemovalRule=EActorRemovalRule::RemoveChildren)
```

AST · строки 58–64

```
63 Вызывает SceneRef->RemoveActorAt(ActorIndex, static_cast<EDatasmithActorRemovalRule>(RemovalRule))
```

<a id="sym-940707"></a>

## FDatasmithFacadeScene::AddMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 66 · prototype

```
void FDatasmithFacadeScene::AddMaterial(FDatasmithFacadeBaseMaterial * InMaterialPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940098)

<a id="sym-940708"></a>

## FDatasmithFacadeScene::GetMaterialsCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 73 · prototype

```
int32 FDatasmithFacadeScene::GetMaterialsCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940099)

Комментарий исходника

```
Returns the number of material elements added to the scene.
```

<a id="sym-940709"></a>

## FDatasmithFacadeScene::GetNewMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 81 · prototype

```
FDatasmithFacadeBaseMaterial * FDatasmithFacadeScene::GetNewMaterial(int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940100)

Комментарий исходника

```
Returns a new FDatasmithFacadeBaseMaterial pointing to the Material at the specified index.
If the given index is invalid, the returned value is nullptr.

@param MaterialIndex The index of the material in the scene.
```

<a id="sym-940710"></a>

## FDatasmithFacadeScene::RemoveMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 90 · prototype

```
void FDatasmithFacadeScene::RemoveMaterial(FDatasmithFacadeBaseMaterial * InMaterialPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940101)

Комментарий исходника

```
Removes a Material Element from the scene.

@param InMaterialPtr the Material Element to remove
```

<a id="sym-940711"></a>

## FDatasmithFacadeScene::RemoveMaterialAt

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 94 · function

```
void FDatasmithFacadeScene::RemoveMaterialAt(int32 MaterialIndex)
```

Передаёт управление SceneRef->RemoveMaterialAt с аргументами MaterialIndex. Сам вызов записан как отдельная инструкция.

AST · строки 94–99

```
98 Вызывает SceneRef->RemoveMaterialAt(MaterialIndex)
```

<a id="sym-940712"></a>

## FDatasmithFacadeScene::ExportDatasmithMesh

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 101 · prototype

```
FDatasmithFacadeMeshElement * FDatasmithFacadeScene::ExportDatasmithMesh(FDatasmithFacadeMesh * Mesh,FDatasmithFacadeMesh * CollisionMesh=nullptr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940102)

<a id="sym-940713"></a>

## FDatasmithFacadeScene::ExportDatasmithMesh

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 106 · prototype

```
bool FDatasmithFacadeScene::ExportDatasmithMesh(FDatasmithFacadeMeshElement * MeshElement,FDatasmithFacadeMesh * Mesh,FDatasmithFacadeMesh * CollisionMesh=nullptr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940103)

<a id="sym-940714"></a>

## FDatasmithFacadeScene::AddMesh

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 112 · prototype

```
void FDatasmithFacadeScene::AddMesh(FDatasmithFacadeMeshElement * InMeshPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940104)

<a id="sym-940715"></a>

## FDatasmithFacadeScene::GetMeshesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 116 · function

```
int32 FDatasmithFacadeScene::GetMeshesCount() const
```

Возвращает результат SceneRef->GetMeshesCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает SceneRef->GetMeshesCount()
```

<a id="sym-940716"></a>

## FDatasmithFacadeScene::GetNewMesh

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 121 · prototype

```
FDatasmithFacadeMeshElement * FDatasmithFacadeScene::GetNewMesh(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940105)

<a id="sym-940717"></a>

## FDatasmithFacadeScene::RemoveMesh

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 125 · prototype

```
void FDatasmithFacadeScene::RemoveMesh(FDatasmithFacadeMeshElement * MeshElement)
```

[Разбор связанной реализации](symbols-0941.md#sym-940106)

<a id="sym-940718"></a>

## FDatasmithFacadeScene::RemoveMeshAt

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 129 · function

```
void FDatasmithFacadeScene::RemoveMeshAt(int32 MeshIndex)
```

Передаёт управление SceneRef->RemoveMeshAt с аргументами MeshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 129–134

```
133 Вызывает SceneRef->RemoveMeshAt(MeshIndex)
```

<a id="sym-940719"></a>

## FDatasmithFacadeScene::AddTexture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 136 · prototype

```
void FDatasmithFacadeScene::AddTexture(FDatasmithFacadeTexture * InTexturePtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940107)

<a id="sym-940720"></a>

## FDatasmithFacadeScene::GetTexturesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 140 · prototype

```
int32 FDatasmithFacadeScene::GetTexturesCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940108)

<a id="sym-940721"></a>

## FDatasmithFacadeScene::GetNewTexture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 146 · prototype

```
FDatasmithFacadeTexture * FDatasmithFacadeScene::GetNewTexture(int32 TextureIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940109)

Комментарий исходника

```
Returns a new FDatasmithFacadeTexture pointing to the Texture at the specified index.
If the given index is invalid, the returned value is nullptr.
```

<a id="sym-940722"></a>

## FDatasmithFacadeScene::RemoveTexture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 150 · prototype

```
void FDatasmithFacadeScene::RemoveTexture(FDatasmithFacadeTexture * InTexturePtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940110)

<a id="sym-940723"></a>

## FDatasmithFacadeScene::RemoveTextureAt

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 154 · function

```
void FDatasmithFacadeScene::RemoveTextureAt(int32 TextureIndex)
```

Передаёт управление SceneRef->RemoveTextureAt с аргументами TextureIndex. Сам вызов записан как отдельная инструкция.

AST · строки 154–159

```
158 Вызывает SceneRef->RemoveTextureAt(TextureIndex)
```

<a id="sym-940724"></a>

## FDatasmithFacadeScene::AddLevelVariantSets

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 161 · prototype

```
void FDatasmithFacadeScene::AddLevelVariantSets(FDatasmithFacadeLevelVariantSets * InLevelVariantSetsPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940115)

<a id="sym-940725"></a>

## FDatasmithFacadeScene::GetLevelVariantSetsCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 165 · prototype

```
int32 FDatasmithFacadeScene::GetLevelVariantSetsCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940116)

<a id="sym-940726"></a>

## FDatasmithFacadeScene::GetNewLevelVariantSets

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 167 · prototype

```
FDatasmithFacadeLevelVariantSets * FDatasmithFacadeScene::GetNewLevelVariantSets(int32 LevelVariantSetsIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940117)

<a id="sym-940727"></a>

## FDatasmithFacadeScene::RemoveLevelVariantSets

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 171 · prototype

```
void FDatasmithFacadeScene::RemoveLevelVariantSets(FDatasmithFacadeLevelVariantSets * InLevelVariantSetsPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940118)

<a id="sym-940728"></a>

## FDatasmithFacadeScene::RemoveLevelVariantSetsAt

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 175 · function

```
void FDatasmithFacadeScene::RemoveLevelVariantSetsAt(int32 LevelVariantSetsIndex)
```

Передаёт управление SceneRef->RemoveLevelVariantSetsAt с аргументами LevelVariantSetsIndex. Сам вызов записан как отдельная инструкция.

AST · строки 175–180

```
179 Вызывает SceneRef->RemoveLevelVariantSetsAt(LevelVariantSetsIndex)
```

<a id="sym-940729"></a>

## FDatasmithFacadeScene::AddLevelSequence

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 182 · prototype

```
void FDatasmithFacadeScene::AddLevelSequence(FDatasmithFacadeLevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-0941.md#sym-940111)

<a id="sym-940730"></a>

## FDatasmithFacadeScene::GetLevelSequencesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 186 · prototype

```
int32 FDatasmithFacadeScene::GetLevelSequencesCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940112)

<a id="sym-940731"></a>

## FDatasmithFacadeScene::GetNewLevelSequence

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 188 · prototype

```
FDatasmithFacadeLevelSequence * FDatasmithFacadeScene::GetNewLevelSequence(int32 LevelSequenceIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940113)

<a id="sym-940732"></a>

## FDatasmithFacadeScene::RemoveLevelSequence

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 192 · prototype

```
void FDatasmithFacadeScene::RemoveLevelSequence(FDatasmithFacadeLevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-0941.md#sym-940114)

<a id="sym-940733"></a>

## FDatasmithFacadeScene::RemoveLevelSequenceAt

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 196 · function

```
void FDatasmithFacadeScene::RemoveLevelSequenceAt(int32 LevelSequenceIndex)
```

Передаёт управление SceneRef->RemoveLevelSequenceAt с аргументами LevelSequenceIndex. Сам вызов записан как отдельная инструкция.

AST · строки 196–201

```
200 Вызывает SceneRef->RemoveLevelSequenceAt(LevelSequenceIndex)
```

<a id="sym-940734"></a>

## FDatasmithFacadeScene::AddMetaData

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 203 · prototype

```
void FDatasmithFacadeScene::AddMetaData(FDatasmithFacadeMetaData * InMetaDataPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940119)

<a id="sym-940735"></a>

## FDatasmithFacadeScene::GetMetaDataCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 207 · prototype

```
int32 FDatasmithFacadeScene::GetMetaDataCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940120)

<a id="sym-940736"></a>

## FDatasmithFacadeScene::GetNewMetaData

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 213 · prototype

```
FDatasmithFacadeMetaData * FDatasmithFacadeScene::GetNewMetaData(int32 MetaDataIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940121)

Комментарий исходника

```
Returns a new FDatasmithFacadeMetaData pointing to the MetaData at the specified index.
If the given index is invalid, the returned value is nullptr.
```

<a id="sym-940737"></a>

## FDatasmithFacadeScene::GetNewMetaData

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 221 · prototype

```
FDatasmithFacadeMetaData * FDatasmithFacadeScene::GetNewMetaData(FDatasmithFacadeElement * Element)
```

[Разбор связанной реализации](symbols-0941.md#sym-940122)

Комментарий исходника

```
Returns a new FDatasmithFacadeMetaData pointing to the MetaData associated to the specified DatasmithElement.
If there is no associated metadata or the element is null, the returned value is nullptr.
```

<a id="sym-940738"></a>

## FDatasmithFacadeScene::RemoveMetaData

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 225 · prototype

```
void FDatasmithFacadeScene::RemoveMetaData(FDatasmithFacadeMetaData * InMetaDataPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940123)

<a id="sym-940739"></a>

## FDatasmithFacadeScene::RemoveMetaDataAt

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 229 · function

```
void FDatasmithFacadeScene::RemoveMetaDataAt(int32 MetaDataIndex)
```

Передаёт управление SceneRef->RemoveMetaDataAt с аргументами MetaDataIndex. Сам вызов записан как отдельная инструкция.

AST · строки 229–234

```
233 Вызывает SceneRef->RemoveMetaDataAt(MetaDataIndex)
```

<a id="sym-940740"></a>

## FDatasmithFacadeScene::SetName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 237 · prototype

```
void FDatasmithFacadeScene::SetName(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940127)

Комментарий исходника

```
Set the Datasmith scene name
```

<a id="sym-940741"></a>

## FDatasmithFacadeScene::GetName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 240 · prototype

```
const TCHAR * FDatasmithFacadeScene::GetName() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940128)

Комментарий исходника

```
Get the Datasmith scene file name
```

<a id="sym-940742"></a>

## FDatasmithFacadeScene::SetOutputPath

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 243 · prototype

```
void FDatasmithFacadeScene::SetOutputPath(const TCHAR * InOutputPath)
```

[Разбор связанной реализации](symbols-0941.md#sym-940129)

Комментарий исходника

```
Set the path to the folder where the .datasmith file will be saved.
```

<a id="sym-940743"></a>

## FDatasmithFacadeScene::GetOutputPath

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 246 · prototype

```
const TCHAR * FDatasmithFacadeScene::GetOutputPath() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940130)

Комментарий исходника

```
Get the path to the folder where the .datasmith file will be saved.
```

<a id="sym-940744"></a>

## FDatasmithFacadeScene::GetAssetsOutputPath

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 249 · prototype

```
const TCHAR * FDatasmithFacadeScene::GetAssetsOutputPath() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940131)

Комментарий исходника

```
Get the path were additional assets will be saved to.
```

<a id="sym-940745"></a>

## FDatasmithFacadeScene::GetGeolocation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 252 · prototype

```
void FDatasmithFacadeScene::GetGeolocation(double & OutLatitude,double & OutLongitude,double & OutElevation) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940135)

Комментарий исходника

```
Get the Datasmith scene Geolocation data
```

<a id="sym-940746"></a>

## FDatasmithFacadeScene::SetGeolocationLatitude

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 255 · prototype

```
void FDatasmithFacadeScene::SetGeolocationLatitude(double Latitude)
```

[Разбор связанной реализации](symbols-0941.md#sym-940132)

Комментарий исходника

```
Set the Datasmith scene Geolocation data
```

<a id="sym-940747"></a>

## FDatasmithFacadeScene::SetGeolocationLongitude

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 256 · prototype

```
void FDatasmithFacadeScene::SetGeolocationLongitude(double Longitude)
```

[Разбор связанной реализации](symbols-0941.md#sym-940133)

<a id="sym-940748"></a>

## FDatasmithFacadeScene::SetGeolocationElevation

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 257 · prototype

```
void FDatasmithFacadeScene::SetGeolocationElevation(double Elevation)
```

[Разбор связанной реализации](symbols-0941.md#sym-940134)

<a id="sym-940749"></a>

## FDatasmithFacadeScene::PreExport

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 260 · prototype

```
void FDatasmithFacadeScene::PreExport()
```

[Разбор связанной реализации](symbols-0941.md#sym-940126)

Комментарий исходника

```
Instantiate an exporter and register export start time
```

<a id="sym-940750"></a>

## FDatasmithFacadeScene::CleanUp

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 263 · prototype

```
void FDatasmithFacadeScene::CleanUp()
```

[Разбор связанной реализации](symbols-0941.md#sym-940125)

Комментарий исходника

```
Validate assets and remove unused ones.
```

<a id="sym-940751"></a>

## FDatasmithFacadeScene::Shutdown

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 269 · prototype

```
void FDatasmithFacadeScene::Shutdown()
```

[Разбор связанной реализации](symbols-0941.md#sym-940136)

Комментарий исходника

```
Manually shutdown the Facade and close down all the core engine systems and release the resources they allocated
You don't need to call this function on Windows platform.
```

<a id="sym-940752"></a>

## FDatasmithFacadeScene::ExportScene

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 276 · prototype

```
bool FDatasmithFacadeScene::ExportScene(const TCHAR * InOutputPath,bool bCleanupUnusedElements=true)
```

[Разбор связанной реализации](symbols-0941.md#sym-940137)

Комментарий исходника

```
Build and export a Datasmith scene instance and its scene element assets.
 The passed InOutputPath parameter will override any Name and OutputPath previously specified.
@param bCleanupUnusedElements Remove unused meshes, textures and materials before exporting
@return True if the scene was properly exported.
```

<a id="sym-940753"></a>

## FDatasmithFacadeScene::ExportScene

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 285 · prototype

```
bool FDatasmithFacadeScene::ExportScene(bool bCleanupUnusedElements=true)
```

[Разбор связанной реализации](symbols-0941.md#sym-940138)

Комментарий исходника

```
Build and export a Datasmith scene instance and its scene element assets.
@param bCleanupUnusedElements Remove unused meshes, textures and materials before exporting
@return True if the scene was properly exported.
```

<a id="sym-940754"></a>

## FDatasmithFacadeScene::SerializeLevelSequences

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 291 · prototype

```
void FDatasmithFacadeScene::SerializeLevelSequences()
```

[Разбор связанной реализации](symbols-0941.md#sym-940139)

Комментарий исходника

```
Save Datasmith LevelSequences into files and specify those files in each corresponding LevelSequenceElement
```

<a id="sym-940755"></a>

## FDatasmithFacadeScene::SetLabel

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 298 · prototype

```
void FDatasmithFacadeScene::SetLabel(const TCHAR * InSceneLabel)
```

[Разбор связанной реализации](symbols-0941.md#sym-940141)

Комментарий исходника

```
Set the Datasmith scene's label.
This is mainly used in conjunction with DirectLink. The scene's label is used
to name the source (stream) created to broadcast the content of the scene
```

<a id="sym-940756"></a>

## FDatasmithFacadeScene::GetLabel

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 303 · prototype

```
const TCHAR * FDatasmithFacadeScene::GetLabel() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940142)

Комментарий исходника

```
Return the Datasmith scene's label.
```

<a id="sym-940757"></a>

## FDatasmithFacadeScene::Reset

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 305 · function

```
void FDatasmithFacadeScene::Reset()
```

Передаёт управление SceneRef->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает SceneRef->Reset()
```

<a id="sym-940758"></a>

## FDatasmithFacadeScene::GetHost

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 312 · function

```
const TCHAR * FDatasmithFacadeScene::GetHost() const
```

Возвращает результат SceneRef->GetHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает SceneRef->GetHost()
```

<a id="sym-940759"></a>

## FDatasmithFacadeScene::SetHost

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 322 · function

```
void FDatasmithFacadeScene::SetHost(const TCHAR * InHost)
```

Передаёт управление SceneRef->SetHost с аргументами InHost. Сам вызов записан как отдельная инструкция.

AST · строки 322–327

```
326 Вызывает SceneRef->SetHost(InHost)
```

<a id="sym-940760"></a>

## FDatasmithFacadeScene::GetVendor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 330 · function

```
const TCHAR * FDatasmithFacadeScene::GetVendor() const
```

Возвращает результат SceneRef->GetVendor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает SceneRef->GetVendor()
```

<a id="sym-940761"></a>

## FDatasmithFacadeScene::SetVendor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 340 · function

```
void FDatasmithFacadeScene::SetVendor(const TCHAR * InApplicationVendorName)
```

Передаёт управление SceneRef->SetVendor с аргументами InApplicationVendorName. Сам вызов записан как отдельная инструкция.

AST · строки 340–345

```
344 Вызывает SceneRef->SetVendor(InApplicationVendorName)
```

<a id="sym-940762"></a>

## FDatasmithFacadeScene::GetProductName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 348 · function

```
const TCHAR * FDatasmithFacadeScene::GetProductName() const
```

Возвращает результат SceneRef->GetProductName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает SceneRef->GetProductName()
```

<a id="sym-940763"></a>

## FDatasmithFacadeScene::SetProductName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 358 · function

```
void FDatasmithFacadeScene::SetProductName(const TCHAR * InApplicationProductName)
```

Передаёт управление SceneRef->SetProductName с аргументами InApplicationProductName. Сам вызов записан как отдельная инструкция.

AST · строки 358–363

```
362 Вызывает SceneRef->SetProductName(InApplicationProductName)
```

<a id="sym-940764"></a>

## FDatasmithFacadeScene::GetProductVersion

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 366 · function

```
const TCHAR * FDatasmithFacadeScene::GetProductVersion() const
```

Возвращает результат SceneRef->GetProductVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает SceneRef->GetProductVersion()
```

<a id="sym-940765"></a>

## FDatasmithFacadeScene::SetProductVersion

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 376 · function

```
void FDatasmithFacadeScene::SetProductVersion(const TCHAR * InApplicationProductVersion)
```

Передаёт управление SceneRef->SetProductVersion с аргументами InApplicationProductVersion. Сам вызов записан как отдельная инструкция.

AST · строки 376–381

```
380 Вызывает SceneRef->SetProductVersion(InApplicationProductVersion)
```

<a id="sym-940766"></a>

## FDatasmithFacadeScene::GetScene

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeScene.h, строка 388 · prototype

```
TSharedRef<IDatasmithScene> FDatasmithFacadeScene::GetScene() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940140)

Комментарий исходника

```
Return the build Datasmith scene instance.
```

<a id="sym-940767"></a>

## FDatasmithFacadeTexture::FDatasmithFacadeTexture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 77 · prototype

```
FDatasmithFacadeTexture::FDatasmithFacadeTexture(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940143)

<a id="sym-940768"></a>

## FDatasmithFacadeTexture::~FDatasmithFacadeTexture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 81 · function

```
FDatasmithFacadeTexture::~FDatasmithFacadeTexture()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-940769"></a>

## FDatasmithFacadeTexture::GetFile

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 84 · prototype

```
const TCHAR * FDatasmithFacadeTexture::GetFile() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940145)

Комментарий исходника

```
Get texture filename
```

<a id="sym-940770"></a>

## FDatasmithFacadeTexture::SetFile

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 87 · prototype

```
void FDatasmithFacadeTexture::SetFile(const TCHAR * File)
```

[Разбор связанной реализации](symbols-0941.md#sym-940146)

Комментарий исходника

```
Set texture filename
```

<a id="sym-940771"></a>

## FDatasmithFacadeTexture::SetData

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 97 · prototype

```
void FDatasmithFacadeTexture::SetData(const uint8 * InData,uint32 InDataSize,ETextureFormat InFormat)
```

[Разбор связанной реализации](symbols-0941.md#sym-940147)

Комментарий исходника

```
Set the output data buffer, used only when no output filename is set

@param InData data to load the texture from
@param InDataSize size in bytes of the buffer
@param InFormat texture format(e.g. png or jpeg)

@note The given data is not freed by the DatasmithImporter.
```

<a id="sym-940772"></a>

## FDatasmithFacadeTexture::GetData

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 100 · prototype

```
const uint8 * FDatasmithFacadeTexture::GetData(uint32 & OutDataSize,ETextureFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940148)

Комментарий исходника

```
Return the optional data, if loading from memory. Must be callable from any thread.
```

<a id="sym-940773"></a>

## FDatasmithFacadeTexture::GetFileHash

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 103 · prototype

```
void FDatasmithFacadeTexture::GetFileHash(TCHAR OutBuffer[33],size_t BufferSize) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940149)

Комментарий исходника

```
Return a string representation of a MD5 hash of the content of the Texture Element. Used in CalculateElementHash to quickly identify Element with identical content
```

<a id="sym-940774"></a>

## FDatasmithFacadeTexture::SetFileHash

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 106 · prototype

```
void FDatasmithFacadeTexture::SetFileHash(const TCHAR * Hash)
```

[Разбор связанной реализации](symbols-0941.md#sym-940150)

Комментарий исходника

```
Set the MD5 hash of the current texture file. This should be a hash of its content.
```

<a id="sym-940775"></a>

## FDatasmithFacadeTexture::GetTextureMode

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 109 · prototype

```
ETextureMode FDatasmithFacadeTexture::GetTextureMode() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940151)

Комментарий исходника

```
Get texture usage
```

<a id="sym-940776"></a>

## FDatasmithFacadeTexture::SetTextureMode

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 112 · prototype

```
void FDatasmithFacadeTexture::SetTextureMode(ETextureMode Mode)
```

[Разбор связанной реализации](symbols-0941.md#sym-940152)

Комментарий исходника

```
Set texture usage
```

<a id="sym-940777"></a>

## FDatasmithFacadeTexture::GetTextureFilter

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 115 · prototype

```
ETextureFilter FDatasmithFacadeTexture::GetTextureFilter() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940153)

Комментарий исходника

```
Get texture filter
```

<a id="sym-940778"></a>

## FDatasmithFacadeTexture::SetTextureFilter

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 118 · prototype

```
void FDatasmithFacadeTexture::SetTextureFilter(ETextureFilter Filter)
```

[Разбор связанной реализации](symbols-0941.md#sym-940154)

Комментарий исходника

```
Set texture filter
```

<a id="sym-940779"></a>

## FDatasmithFacadeTexture::GetTextureAddressX

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 121 · prototype

```
ETextureAddress FDatasmithFacadeTexture::GetTextureAddressX() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940155)

Комментарий исходника

```
Get texture X axis address mode
```

<a id="sym-940780"></a>

## FDatasmithFacadeTexture::SetTextureAddressX

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 124 · prototype

```
void FDatasmithFacadeTexture::SetTextureAddressX(ETextureAddress Mode)
```

[Разбор связанной реализации](symbols-0941.md#sym-940156)

Комментарий исходника

```
Set texture X axis address mode
```

<a id="sym-940781"></a>

## FDatasmithFacadeTexture::GetTextureAddressY

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 127 · prototype

```
ETextureAddress FDatasmithFacadeTexture::GetTextureAddressY() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940157)

Комментарий исходника

```
Get texture Y axis address mode
```

<a id="sym-940782"></a>

## FDatasmithFacadeTexture::SetTextureAddressY

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 130 · prototype

```
void FDatasmithFacadeTexture::SetTextureAddressY(ETextureAddress Mode)
```

[Разбор связанной реализации](symbols-0941.md#sym-940158)

Комментарий исходника

```
Set texture Y axis address mode
```

<a id="sym-940783"></a>

## FDatasmithFacadeTexture::GetAllowResize

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 133 · prototype

```
bool FDatasmithFacadeTexture::GetAllowResize() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940159)

Комментарий исходника

```
Get allow texture resizing
```

<a id="sym-940784"></a>

## FDatasmithFacadeTexture::SetAllowResize

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 136 · prototype

```
void FDatasmithFacadeTexture::SetAllowResize(bool bAllowResize)
```

[Разбор связанной реализации](symbols-0941.md#sym-940160)

Комментарий исходника

```
Set allow texture resizing
```

<a id="sym-940785"></a>

## FDatasmithFacadeTexture::GetRGBCurve

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 139 · prototype

```
float FDatasmithFacadeTexture::GetRGBCurve() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940161)

Комментарий исходника

```
Get texture gamma <= 0 for auto
```

<a id="sym-940786"></a>

## FDatasmithFacadeTexture::SetRGBCurve

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 142 · prototype

```
void FDatasmithFacadeTexture::SetRGBCurve(const float InRGBCurve)
```

[Разбор связанной реализации](symbols-0941.md#sym-940162)

Комментарий исходника

```
Set texture gamma <= 0 for auto
```

<a id="sym-940787"></a>

## FDatasmithFacadeTexture::GetSRGB

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 145 · prototype

```
EColorSpace FDatasmithFacadeTexture::GetSRGB() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940163)

Комментарий исходника

```
Gets the color space of the texture
```

<a id="sym-940788"></a>

## FDatasmithFacadeTexture::SetSRGB

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 148 · prototype

```
void FDatasmithFacadeTexture::SetSRGB(EColorSpace Option)
```

[Разбор связанной реализации](symbols-0941.md#sym-940164)

Комментарий исходника

```
Sets the color space of the texture
```

<a id="sym-940789"></a>

## FDatasmithFacadeTexture::FDatasmithFacadeTexture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 154 · prototype

```
FDatasmithFacadeTexture::FDatasmithFacadeTexture(TSharedRef<IDatasmithTextureElement> InTextureElement)
```

[Разбор связанной реализации](symbols-0941.md#sym-940144)

<a id="sym-940790"></a>

## FDatasmithFacadeTexture::GetDatasmithTextureElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeTexture.h, строка 156 · prototype

```
TSharedRef<IDatasmithTextureElement> FDatasmithFacadeTexture::GetDatasmithTextureElement() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940165)

<a id="sym-940791"></a>

## FDatasmithFacadeExpressionInput::GetName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 22 · prototype

```
const TCHAR * FDatasmithFacadeExpressionInput::GetName() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940167)

<a id="sym-940792"></a>

## FDatasmithFacadeExpressionInput::SetName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 23 · prototype

```
void FDatasmithFacadeExpressionInput::SetName(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940168)

<a id="sym-940793"></a>

## FDatasmithFacadeExpressionInput::GetNewFacadeExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 26 · prototype

```
FDatasmithFacadeMaterialExpression * FDatasmithFacadeExpressionInput::GetNewFacadeExpression()
```

[Разбор связанной реализации](symbols-0941.md#sym-940169)

Комментарий исходника

```
Returns a new FDatasmithFacadeMaterialExpression pointing to the connected expression, the returned value must be deleted after used, can be nullptr.
```

<a id="sym-940794"></a>

## FDatasmithFacadeExpressionInput::SetExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 27 · prototype

```
void FDatasmithFacadeExpressionInput::SetExpression(FDatasmithFacadeMaterialExpression * InExpression)
```

[Разбор связанной реализации](symbols-0941.md#sym-940170)

<a id="sym-940795"></a>

## FDatasmithFacadeExpressionInput::GetOutputIndex

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 29 · prototype

```
int32 FDatasmithFacadeExpressionInput::GetOutputIndex() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940171)

<a id="sym-940796"></a>

## FDatasmithFacadeExpressionInput::SetOutputIndex

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 30 · prototype

```
void FDatasmithFacadeExpressionInput::SetOutputIndex(int32 InOutputIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940172)

<a id="sym-940797"></a>

## FDatasmithFacadeExpressionInput::FDatasmithFacadeExpressionInput

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 35 · function

```
FDatasmithFacadeExpressionInput::FDatasmithFacadeExpressionInput(IDatasmithExpressionInput * InExpressionInput,const TSharedPtr<IDatasmithUEPbrMaterialElement> & InMaterialElement)
```

AST · строки 35–38

```
36 Инициализирует — : InternalExpressionInput(InExpressionInput) , ReferencedMaterial(InMaterialElement)
38 Пустое тело функции.
```

<a id="sym-940798"></a>

## FDatasmithFacadeExpressionInput::GetExpressionInput

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 40 · function

```
IDatasmithExpressionInput & FDatasmithFacadeExpressionInput::GetExpressionInput()
```

Границы Ctags · строки 40–40

```
40 Возвращает *InternalExpressionInput
```

<a id="sym-940799"></a>

## FDatasmithFacadeExpressionInput::GetExpressionInput

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 41 · function

```
const IDatasmithExpressionInput & FDatasmithFacadeExpressionInput::GetExpressionInput() const
```

Границы Ctags · строки 41–41

```
41 Возвращает *InternalExpressionInput
```

<a id="sym-940800"></a>

## FDatasmithFacadeMaterialExpression::GetName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 82 · prototype

```
const TCHAR * FDatasmithFacadeMaterialExpression::GetName() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940173)

Комментарий исходника

```
The name of the expression. Used as parameter name for material instances.
```

<a id="sym-940801"></a>

## FDatasmithFacadeMaterialExpression::SetName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 83 · prototype

```
void FDatasmithFacadeMaterialExpression::SetName(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940174)

<a id="sym-940802"></a>

## FDatasmithFacadeMaterialExpression::GetExpressionType

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 85 · prototype

```
EDatasmithFacadeMaterialExpressionType FDatasmithFacadeMaterialExpression::GetExpressionType() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940175)

<a id="sym-940803"></a>

## FDatasmithFacadeMaterialExpression::ConnectExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 88 · prototype

```
void FDatasmithFacadeMaterialExpression::ConnectExpression(FDatasmithFacadeExpressionInput & ExpressionInput)
```

[Разбор связанной реализации](symbols-0941.md#sym-940176)

Комментарий исходника

```
Connects the default output to an expression input
```

<a id="sym-940804"></a>

## FDatasmithFacadeMaterialExpression::ConnectExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 91 · prototype

```
void FDatasmithFacadeMaterialExpression::ConnectExpression(FDatasmithFacadeExpressionInput & ExpressionInput,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940177)

Комментарий исходника

```
Connects a specific output to an expression input
```

<a id="sym-940805"></a>

## FDatasmithFacadeMaterialExpression::GetInputCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 93 · prototype

```
int32 FDatasmithFacadeMaterialExpression::GetInputCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940178)

<a id="sym-940806"></a>

## FDatasmithFacadeMaterialExpression::GetNewFacadeInput

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 99 · prototype

```
FDatasmithFacadeExpressionInput * FDatasmithFacadeMaterialExpression::GetNewFacadeInput(int32 Index)
```

[Разбор связанной реализации](symbols-0941.md#sym-940179)

Комментарий исходника

```
Returns a pointer to a new FDatasmithFacadeExpressionInput object wrapping the IDatasmithExpressionInput at the specified index if it exists.
Returns null if the index is invalid.
The caller is responsible for the destruction of returned object.
```

<a id="sym-940807"></a>

## FDatasmithFacadeMaterialExpression::GetDefaultOutputIndex

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 102 · prototype

```
int32 FDatasmithFacadeMaterialExpression::GetDefaultOutputIndex() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940180)

Комментарий исходника

```
The output index to use by default for this expression when connecting it to other inputs.
```

<a id="sym-940808"></a>

## FDatasmithFacadeMaterialExpression::SetDefaultOutputIndex

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 103 · prototype

```
void FDatasmithFacadeMaterialExpression::SetDefaultOutputIndex(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940181)

<a id="sym-940809"></a>

## FDatasmithFacadeMaterialExpression::~FDatasmithFacadeMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 105 · prototype

```
FDatasmithFacadeMaterialExpression::~FDatasmithFacadeMaterialExpression()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-940810"></a>

## FDatasmithFacadeMaterialExpression::ResetExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 107 · function

```
void FDatasmithFacadeMaterialExpression::ResetExpression()
```

AST · строки 107–107

```
107 Вызывает GetMaterialExpression()->ResetExpression()
```

<a id="sym-940811"></a>

## FDatasmithFacadeMaterialExpression::FDatasmithFacadeMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 112 · function

```
FDatasmithFacadeMaterialExpression::FDatasmithFacadeMaterialExpression(IDatasmithMaterialExpression * InMaterialExpression,const TSharedPtr<IDatasmithUEPbrMaterialElement> & InMaterialElement)
```

AST · строки 112–115

```
113 Инициализирует — : InternalMaterialExpression( InMaterialExpression ) , ReferencedMaterial( InMaterialElement )
115 Пустое тело функции.
```

<a id="sym-940812"></a>

## FDatasmithFacadeMaterialExpression::GetMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 117 · function

```
IDatasmithMaterialExpression * FDatasmithFacadeMaterialExpression::GetMaterialExpression()
```

AST · строки 117–117

```
117 Возвращает InternalMaterialExpression
```

<a id="sym-940813"></a>

## FDatasmithFacadeMaterialExpression::GetMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 118 · function

```
const IDatasmithMaterialExpression * FDatasmithFacadeMaterialExpression::GetMaterialExpression() const
```

AST · строки 118–118

```
118 Возвращает InternalMaterialExpression
```

<a id="sym-940814"></a>

## FDatasmithFacadeExpressionParameter::~FDatasmithFacadeExpressionParameter

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 132 · prototype

```
FDatasmithFacadeExpressionParameter::~FDatasmithFacadeExpressionParameter()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-940815"></a>

## FDatasmithFacadeExpressionParameter::GetGroupName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 134 · prototype

```
const TCHAR * FDatasmithFacadeExpressionParameter::GetGroupName() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-940816"></a>

## FDatasmithFacadeExpressionParameter::SetGroupName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 135 · prototype

```
void FDatasmithFacadeExpressionParameter::SetGroupName(const TCHAR * InGroupName)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-940817"></a>

## FDatasmithFacadeMaterialExpressionBool::GetBool

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 144 · prototype

```
bool FDatasmithFacadeMaterialExpressionBool::GetBool() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940182)

<a id="sym-940818"></a>

## FDatasmithFacadeMaterialExpressionBool::SetBool

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 145 · prototype

```
void FDatasmithFacadeMaterialExpressionBool::SetBool(bool InValue)
```

[Разбор связанной реализации](symbols-0941.md#sym-940183)

<a id="sym-940819"></a>

## FDatasmithFacadeMaterialExpressionBool::GetGroupName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 147 · prototype

```
const TCHAR * FDatasmithFacadeMaterialExpressionBool::GetGroupName() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940184)

<a id="sym-940820"></a>

## FDatasmithFacadeMaterialExpressionBool::SetGroupName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 148 · prototype

```
void FDatasmithFacadeMaterialExpressionBool::SetGroupName(const TCHAR * InGroupName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940185)

<a id="sym-940821"></a>

## FDatasmithFacadeMaterialExpressionBool::FDatasmithFacadeMaterialExpressionBool

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 153 · function

```
FDatasmithFacadeMaterialExpressionBool::FDatasmithFacadeMaterialExpressionBool(IDatasmithMaterialExpression * InMaterialExpression,const TSharedPtr<IDatasmithUEPbrMaterialElement> & InMaterialElement)
```

AST · строки 153–155

```
154 Инициализирует — : FDatasmithFacadeMaterialExpression( InMaterialExpression, InMaterialElement )
155 Пустое тело функции.
```

<a id="sym-940822"></a>

## FDatasmithFacadeMaterialExpressionColor::GetsRGBColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 164 · prototype

```
void FDatasmithFacadeMaterialExpressionColor::GetsRGBColor(uint8 & OutR,uint8 & OutG,uint8 & OutB,uint8 & OutA) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940186)

Комментарий исходника

```
Get the color value of the expression in a sRGB format
```

<a id="sym-940823"></a>

## FDatasmithFacadeMaterialExpressionColor::SetsRGBColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 168 · prototype

```
void FDatasmithFacadeMaterialExpressionColor::SetsRGBColor(uint8 R,uint8 G,uint8 B,uint8 A)
```

[Разбор связанной реализации](symbols-0941.md#sym-940187)

Комментарий исходника

```
Set the color value of the expression in a sRGB format
```

<a id="sym-940824"></a>

## FDatasmithFacadeMaterialExpressionColor::GetColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 173 · prototype

```
void FDatasmithFacadeMaterialExpressionColor::GetColor(float & OutR,float & OutG,float & OutB,float & OutA) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940188)

Комментарий исходника

```
Get the color value of the expression in a linear format with values between 0 and 1.
```

<a id="sym-940825"></a>

## FDatasmithFacadeMaterialExpressionColor::SetColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 177 · prototype

```
void FDatasmithFacadeMaterialExpressionColor::SetColor(float R,float G,float B,float A)
```

[Разбор связанной реализации](symbols-0941.md#sym-940189)

Комментарий исходника

```
Set the color value of the expression in a linear format with values between 0 and 1.
```

<a id="sym-940826"></a>

## FDatasmithFacadeMaterialExpressionColor::GetGroupName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 179 · prototype

```
const TCHAR * FDatasmithFacadeMaterialExpressionColor::GetGroupName() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940190)

<a id="sym-940827"></a>

## FDatasmithFacadeMaterialExpressionColor::SetGroupName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 180 · prototype

```
void FDatasmithFacadeMaterialExpressionColor::SetGroupName(const TCHAR * InGroupName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940191)

<a id="sym-940828"></a>

## FDatasmithFacadeMaterialExpressionColor::FDatasmithFacadeMaterialExpressionColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 185 · function

```
FDatasmithFacadeMaterialExpressionColor::FDatasmithFacadeMaterialExpressionColor(IDatasmithMaterialExpression * InMaterialExpression,const TSharedPtr<IDatasmithUEPbrMaterialElement> & InMaterialElement)
```

AST · строки 185–187

```
186 Инициализирует — : FDatasmithFacadeMaterialExpression( InMaterialExpression, InMaterialElement )
187 Пустое тело функции.
```

<a id="sym-940829"></a>

## FDatasmithFacadeMaterialExpressionScalar::GetScalar

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 193 · prototype

```
float FDatasmithFacadeMaterialExpressionScalar::GetScalar() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940192)

<a id="sym-940830"></a>

## FDatasmithFacadeMaterialExpressionScalar::SetScalar

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 194 · prototype

```
void FDatasmithFacadeMaterialExpressionScalar::SetScalar(float InScalar)
```

[Разбор связанной реализации](symbols-0941.md#sym-940193)

<a id="sym-940831"></a>

## FDatasmithFacadeMaterialExpressionScalar::GetGroupName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 196 · prototype

```
const TCHAR * FDatasmithFacadeMaterialExpressionScalar::GetGroupName() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940194)

<a id="sym-940832"></a>

## FDatasmithFacadeMaterialExpressionScalar::SetGroupName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 197 · prototype

```
void FDatasmithFacadeMaterialExpressionScalar::SetGroupName(const TCHAR * InGroupName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940195)

<a id="sym-940833"></a>

## FDatasmithFacadeMaterialExpressionScalar::FDatasmithFacadeMaterialExpressionScalar

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 202 · function

```
FDatasmithFacadeMaterialExpressionScalar::FDatasmithFacadeMaterialExpressionScalar(IDatasmithMaterialExpression * InMaterialExpression,const TSharedPtr<IDatasmithUEPbrMaterialElement> & InMaterialElement)
```

AST · строки 202–204

```
203 Инициализирует — : FDatasmithFacadeMaterialExpression( InMaterialExpression, InMaterialElement )
204 Пустое тело функции.
```

<a id="sym-940834"></a>

## FDatasmithFacadeMaterialExpressionTexture::GetTexturePathName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 210 · prototype

```
const TCHAR * FDatasmithFacadeMaterialExpressionTexture::GetTexturePathName() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940196)

<a id="sym-940835"></a>

## FDatasmithFacadeMaterialExpressionTexture::SetTexturePathName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 211 · prototype

```
void FDatasmithFacadeMaterialExpressionTexture::SetTexturePathName(const TCHAR * InTexturePathName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940197)

<a id="sym-940836"></a>

## FDatasmithFacadeMaterialExpressionTexture::GetInputCoordinate

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 216 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeMaterialExpressionTexture::GetInputCoordinate()
```

[Разбор связанной реализации](symbols-0941.md#sym-940198)

Комментарий исходника

```
Inputs
```

<a id="sym-940837"></a>

## FDatasmithFacadeMaterialExpressionTexture::GetGroupName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 227 · prototype

```
const TCHAR * FDatasmithFacadeMaterialExpressionTexture::GetGroupName() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940199)

<a id="sym-940838"></a>

## FDatasmithFacadeMaterialExpressionTexture::SetGroupName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 228 · prototype

```
void FDatasmithFacadeMaterialExpressionTexture::SetGroupName(const TCHAR * InGroupName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940200)

<a id="sym-940839"></a>

## FDatasmithFacadeMaterialExpressionTexture::FDatasmithFacadeMaterialExpressionTexture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 233 · function

```
FDatasmithFacadeMaterialExpressionTexture::FDatasmithFacadeMaterialExpressionTexture(IDatasmithMaterialExpression * InMaterialExpression,const TSharedPtr<IDatasmithUEPbrMaterialElement> & InMaterialElement)
```

AST · строки 233–235

```
234 Инициализирует — : FDatasmithFacadeMaterialExpression( InMaterialExpression, InMaterialElement )
235 Пустое тело функции.
```

<a id="sym-940840"></a>

## FDatasmithFacadeMaterialExpressionTextureCoordinate::GetCoordinateIndex

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 241 · prototype

```
int32 FDatasmithFacadeMaterialExpressionTextureCoordinate::GetCoordinateIndex() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940201)

<a id="sym-940841"></a>

## FDatasmithFacadeMaterialExpressionTextureCoordinate::SetCoordinateIndex

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 242 · prototype

```
void FDatasmithFacadeMaterialExpressionTextureCoordinate::SetCoordinateIndex(int32 InCoordinateIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940202)

<a id="sym-940842"></a>

## FDatasmithFacadeMaterialExpressionTextureCoordinate::GetUTiling

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 244 · prototype

```
float FDatasmithFacadeMaterialExpressionTextureCoordinate::GetUTiling() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940203)

<a id="sym-940843"></a>

## FDatasmithFacadeMaterialExpressionTextureCoordinate::SetUTiling

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 245 · prototype

```
void FDatasmithFacadeMaterialExpressionTextureCoordinate::SetUTiling(float InUTiling)
```

[Разбор связанной реализации](symbols-0941.md#sym-940204)

<a id="sym-940844"></a>

## FDatasmithFacadeMaterialExpressionTextureCoordinate::GetVTiling

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 247 · prototype

```
float FDatasmithFacadeMaterialExpressionTextureCoordinate::GetVTiling() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940205)

<a id="sym-940845"></a>

## FDatasmithFacadeMaterialExpressionTextureCoordinate::SetVTiling

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 248 · prototype

```
void FDatasmithFacadeMaterialExpressionTextureCoordinate::SetVTiling(float InVTiling)
```

[Разбор связанной реализации](symbols-0941.md#sym-940206)

<a id="sym-940846"></a>

## FDatasmithFacadeMaterialExpressionTextureCoordinate::FDatasmithFacadeMaterialExpressionTextureCoordinate

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 253 · function

```
FDatasmithFacadeMaterialExpressionTextureCoordinate::FDatasmithFacadeMaterialExpressionTextureCoordinate(IDatasmithMaterialExpression * InMaterialExpression,const TSharedPtr<IDatasmithUEPbrMaterialElement> & InMaterialElement)
```

AST · строки 253–255

```
254 Инициализирует — : FDatasmithFacadeMaterialExpression( InMaterialExpression, InMaterialElement )
255 Пустое тело функции.
```

<a id="sym-940847"></a>

## FDatasmithFacadeMaterialExpressionFlattenNormal::GetNormal

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 264 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeMaterialExpressionFlattenNormal::GetNormal() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940207)

Комментарий исходника

```
Inputs
```

<a id="sym-940848"></a>

## FDatasmithFacadeMaterialExpressionFlattenNormal::GetFlatness

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 266 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeMaterialExpressionFlattenNormal::GetFlatness() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940208)

<a id="sym-940849"></a>

## FDatasmithFacadeMaterialExpressionFlattenNormal::FDatasmithFacadeMaterialExpressionFlattenNormal

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 271 · function

```
FDatasmithFacadeMaterialExpressionFlattenNormal::FDatasmithFacadeMaterialExpressionFlattenNormal(IDatasmithMaterialExpression * InMaterialExpression,const TSharedPtr<IDatasmithUEPbrMaterialElement> & InMaterialElement)
```

AST · строки 271–273

```
272 Инициализирует — : FDatasmithFacadeMaterialExpression( InMaterialExpression, InMaterialElement )
273 Пустое тело функции.
```

<a id="sym-940850"></a>

## FDatasmithFacadeMaterialExpressionGeneric::SetExpressionName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 279 · prototype

```
void FDatasmithFacadeMaterialExpressionGeneric::SetExpressionName(const TCHAR * InExpressionName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940209)

<a id="sym-940851"></a>

## FDatasmithFacadeMaterialExpressionGeneric::GetExpressionName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 280 · prototype

```
const TCHAR * FDatasmithFacadeMaterialExpressionGeneric::GetExpressionName() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940210)

<a id="sym-940852"></a>

## FDatasmithFacadeMaterialExpressionGeneric::GetPropertiesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 283 · prototype

```
int32 FDatasmithFacadeMaterialExpressionGeneric::GetPropertiesCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940211)

Комментарий исходника

```
Get the total amount of properties in this expression
```

<a id="sym-940853"></a>

## FDatasmithFacadeMaterialExpressionGeneric::AddProperty

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 286 · prototype

```
void FDatasmithFacadeMaterialExpressionGeneric::AddProperty(const FDatasmithFacadeKeyValueProperty * InPropertyPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940212)

Комментарий исходника

```
Add a property to this expression
```

<a id="sym-940854"></a>

## FDatasmithFacadeMaterialExpressionGeneric::GetNewProperty

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 289 · prototype

```
FDatasmithFacadeKeyValueProperty * FDatasmithFacadeMaterialExpressionGeneric::GetNewProperty(int32 Index)
```

[Разбор связанной реализации](symbols-0941.md#sym-940213)

Комментарий исходника

```
Returns a new FDatasmithFacadeKeyValueProperty pointing to the property at the given index, the returned value must be deleted after used, can be nullptr.
```

<a id="sym-940855"></a>

## FDatasmithFacadeMaterialExpressionGeneric::FDatasmithFacadeMaterialExpressionGeneric

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 294 · function

```
FDatasmithFacadeMaterialExpressionGeneric::FDatasmithFacadeMaterialExpressionGeneric(IDatasmithMaterialExpression * InMaterialExpression,const TSharedPtr<IDatasmithUEPbrMaterialElement> & InMaterialElement)
```

AST · строки 294–296

```
295 Инициализирует — : FDatasmithFacadeMaterialExpression( InMaterialExpression, InMaterialElement )
296 Пустое тело функции.
```

<a id="sym-940856"></a>

## FDatasmithFacadeMaterialExpressionFunctionCall::SetFunctionPathName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 302 · prototype

```
void FDatasmithFacadeMaterialExpressionFunctionCall::SetFunctionPathName(const TCHAR * InFunctionPathName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940214)

<a id="sym-940857"></a>

## FDatasmithFacadeMaterialExpressionFunctionCall::GetFunctionPathName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 303 · prototype

```
const TCHAR * FDatasmithFacadeMaterialExpressionFunctionCall::GetFunctionPathName() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940215)

<a id="sym-940858"></a>

## FDatasmithFacadeMaterialExpressionFunctionCall::FDatasmithFacadeMaterialExpressionFunctionCall

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 308 · function

```
FDatasmithFacadeMaterialExpressionFunctionCall::FDatasmithFacadeMaterialExpressionFunctionCall(IDatasmithMaterialExpression * InMaterialExpression,const TSharedPtr<IDatasmithUEPbrMaterialElement> & InMaterialElement)
```

AST · строки 308–310

```
309 Инициализирует — : FDatasmithFacadeMaterialExpression( InMaterialExpression, InMaterialElement )
310 Пустое тело функции.
```

<a id="sym-940859"></a>

## FDatasmithFacadeUEPbrMaterial::FDatasmithFacadeUEPbrMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 320 · prototype

```
FDatasmithFacadeUEPbrMaterial::FDatasmithFacadeUEPbrMaterial(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940216)

<a id="sym-940860"></a>

## FDatasmithFacadeUEPbrMaterial::~FDatasmithFacadeUEPbrMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 322 · function

```
FDatasmithFacadeUEPbrMaterial::~FDatasmithFacadeUEPbrMaterial()
```

AST · строки 322–322

```
322 Пустое тело функции.
```

<a id="sym-940861"></a>

## FDatasmithFacadeUEPbrMaterial::GetBaseColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 324 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetBaseColor() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940218)

<a id="sym-940862"></a>

## FDatasmithFacadeUEPbrMaterial::GetMetallic

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 325 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetMetallic() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940219)

<a id="sym-940863"></a>

## FDatasmithFacadeUEPbrMaterial::GetSpecular

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 326 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetSpecular() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940220)

<a id="sym-940864"></a>

## FDatasmithFacadeUEPbrMaterial::GetRoughness

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 327 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetRoughness() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940221)

<a id="sym-940865"></a>

## FDatasmithFacadeUEPbrMaterial::GetEmissiveColor

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 328 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetEmissiveColor() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940222)

<a id="sym-940866"></a>

## FDatasmithFacadeUEPbrMaterial::GetOpacity

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 329 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetOpacity() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940223)

<a id="sym-940867"></a>

## FDatasmithFacadeUEPbrMaterial::GetNormal

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 330 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetNormal() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940224)

<a id="sym-940868"></a>

## FDatasmithFacadeUEPbrMaterial::GetRefraction

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 331 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetRefraction() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940225)

<a id="sym-940869"></a>

## FDatasmithFacadeUEPbrMaterial::GetAmbientOcclusion

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 332 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetAmbientOcclusion() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940226)

<a id="sym-940870"></a>

## FDatasmithFacadeUEPbrMaterial::GetClearCoat

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 333 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetClearCoat() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940227)

<a id="sym-940871"></a>

## FDatasmithFacadeUEPbrMaterial::GetClearCoatRoughness

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 334 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetClearCoatRoughness() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940228)

<a id="sym-940872"></a>

## FDatasmithFacadeUEPbrMaterial::GetWorldPositionOffset

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 335 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetWorldPositionOffset() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940229)

<a id="sym-940873"></a>

## FDatasmithFacadeUEPbrMaterial::GetMaterialAttributes

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 336 · prototype

```
FDatasmithFacadeExpressionInput FDatasmithFacadeUEPbrMaterial::GetMaterialAttributes() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940230)

<a id="sym-940874"></a>

## FDatasmithFacadeUEPbrMaterial::GetBlendMode

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 338 · prototype

```
int FDatasmithFacadeUEPbrMaterial::GetBlendMode() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940231)

<a id="sym-940875"></a>

## FDatasmithFacadeUEPbrMaterial::SetBlendMode

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 339 · prototype

```
void FDatasmithFacadeUEPbrMaterial::SetBlendMode(int bInBlendMode)
```

[Разбор связанной реализации](symbols-0941.md#sym-940232)

<a id="sym-940876"></a>

## FDatasmithFacadeUEPbrMaterial::GetTwoSided

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 341 · prototype

```
bool FDatasmithFacadeUEPbrMaterial::GetTwoSided() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940233)

<a id="sym-940877"></a>

## FDatasmithFacadeUEPbrMaterial::SetTwoSided

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 342 · prototype

```
void FDatasmithFacadeUEPbrMaterial::SetTwoSided(bool bTwoSided)
```

[Разбор связанной реализации](symbols-0941.md#sym-940234)

<a id="sym-940878"></a>

## FDatasmithFacadeUEPbrMaterial::GetUseMaterialAttributes

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 344 · prototype

```
bool FDatasmithFacadeUEPbrMaterial::GetUseMaterialAttributes() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940235)

<a id="sym-940879"></a>

## FDatasmithFacadeUEPbrMaterial::SetUseMaterialAttributes

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 345 · prototype

```
void FDatasmithFacadeUEPbrMaterial::SetUseMaterialAttributes(bool bInUseMaterialAttributes)
```

[Разбор связанной реализации](symbols-0941.md#sym-940236)

<a id="sym-940880"></a>

## FDatasmithFacadeUEPbrMaterial::GetMaterialFunctionOnly

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 348 · prototype

```
bool FDatasmithFacadeUEPbrMaterial::GetMaterialFunctionOnly() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940237)

Комментарий исходника

```
If a material is only referenced by other materials then it is only used as a material function and there is no need to instantiate it.
```

<a id="sym-940881"></a>

## FDatasmithFacadeUEPbrMaterial::SetMaterialFunctionOnly

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 349 · prototype

```
void FDatasmithFacadeUEPbrMaterial::SetMaterialFunctionOnly(bool bInMaterialFunctionOnly)
```

[Разбор связанной реализации](symbols-0941.md#sym-940238)

<a id="sym-940882"></a>

## FDatasmithFacadeUEPbrMaterial::GetOpacityMaskClipValue

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 351 · prototype

```
float FDatasmithFacadeUEPbrMaterial::GetOpacityMaskClipValue() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940239)

<a id="sym-940883"></a>

## FDatasmithFacadeUEPbrMaterial::SetOpacityMaskClipValue

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 352 · prototype

```
void FDatasmithFacadeUEPbrMaterial::SetOpacityMaskClipValue(float InClipValue)
```

[Разбор связанной реализации](symbols-0941.md#sym-940240)

<a id="sym-940884"></a>

## FDatasmithFacadeUEPbrMaterial::GetExpressionsCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 354 · prototype

```
int32 FDatasmithFacadeUEPbrMaterial::GetExpressionsCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940241)

<a id="sym-940885"></a>

## FDatasmithFacadeUEPbrMaterial::GetNewFacadeExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 357 · prototype

```
FDatasmithFacadeMaterialExpression * FDatasmithFacadeUEPbrMaterial::GetNewFacadeExpression(int32 Index)
```

[Разбор связанной реализации](symbols-0941.md#sym-940242)

Комментарий исходника

```
Returns a new FDatasmithFacadeMaterialExpression pointing to the expression at the given index, the returned value must be deleted after used, can be nullptr.
```

<a id="sym-940886"></a>

## FDatasmithFacadeUEPbrMaterial::GetExpressionIndex

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 359 · prototype

```
int32 FDatasmithFacadeUEPbrMaterial::GetExpressionIndex(const FDatasmithFacadeMaterialExpression & Expression) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940243)

<a id="sym-940887"></a>

## FDatasmithFacadeUEPbrMaterial::AddMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 362 · function

```
T FDatasmithFacadeUEPbrMaterial::AddMaterialExpression()
```

AST · строки 362–364

```
363 Пустое тело функции.
```

<a id="sym-940888"></a>

## FDatasmithFacadeUEPbrMaterial::ResetExpressionGraph

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 367 · function

```
void FDatasmithFacadeUEPbrMaterial::ResetExpressionGraph()
```

AST · строки 367–371

```
369 Объявляет — constexpr bool bRemoveAllExpressions = false;
370 Вызывает GetDatasmithUEPbrMaterialElement()->ResetExpressionGraph( bRemoveAllExpressions )
```

<a id="sym-940889"></a>

## FDatasmithFacadeUEPbrMaterial::SetParentLabel

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 374 · prototype

```
void FDatasmithFacadeUEPbrMaterial::SetParentLabel(const TCHAR * InParentLabel)
```

[Разбор связанной реализации](symbols-0941.md#sym-940245)

Комментарий исходника

```
If a parent material is generated from this material, this will be its label. If none, the instance and the parent will have the same label.
```

<a id="sym-940890"></a>

## FDatasmithFacadeUEPbrMaterial::GetParentLabel

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 375 · prototype

```
const TCHAR * FDatasmithFacadeUEPbrMaterial::GetParentLabel() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940246)

<a id="sym-940891"></a>

## FDatasmithFacadeUEPbrMaterial::FDatasmithFacadeUEPbrMaterial

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 381 · prototype

```
FDatasmithFacadeUEPbrMaterial::FDatasmithFacadeUEPbrMaterial(const TSharedRef<IDatasmithUEPbrMaterialElement> & InMaterialRef)
```

[Разбор связанной реализации](symbols-0941.md#sym-940217)

<a id="sym-940892"></a>

## FDatasmithFacadeUEPbrMaterial::AddMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 383 · prototype

```
IDatasmithMaterialExpression * FDatasmithFacadeUEPbrMaterial::AddMaterialExpression(const EDatasmithFacadeMaterialExpressionType ExpressionType)
```

[Разбор связанной реализации](symbols-0941.md#sym-940244)

<a id="sym-940893"></a>

## FDatasmithFacadeUEPbrMaterial::GetDatasmithUEPbrMaterialElement

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 385 · prototype

```
TSharedRef<IDatasmithUEPbrMaterialElement> FDatasmithFacadeUEPbrMaterial::GetDatasmithUEPbrMaterialElement() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940247)

<a id="sym-940894"></a>

## FDatasmithFacadeUEPbrMaterial::AddMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 389 · function

```
FDatasmithFacadeMaterialExpressionBool FDatasmithFacadeUEPbrMaterial::AddMaterialExpression()
```

Границы Ctags · строки 389–392

```
391 Возвращает FDatasmithFacadeMaterialExpressionBool( AddMaterialExpression( EDatasmithFacadeMaterialExpressionType::ConstantBool), GetDatasmithUEPbrMaterialElement() )
```

<a id="sym-940895"></a>

## FDatasmithFacadeUEPbrMaterial::AddMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 395 · function

```
FDatasmithFacadeMaterialExpressionColor FDatasmithFacadeUEPbrMaterial::AddMaterialExpression()
```

Границы Ctags · строки 395–398

```
397 Возвращает FDatasmithFacadeMaterialExpressionColor( AddMaterialExpression( EDatasmithFacadeMaterialExpressionType::ConstantColor ), GetDatasmithUEPbrMaterialElement() )
```

<a id="sym-940896"></a>

## FDatasmithFacadeUEPbrMaterial::AddMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 401 · function

```
FDatasmithFacadeMaterialExpressionFlattenNormal FDatasmithFacadeUEPbrMaterial::AddMaterialExpression()
```

Границы Ctags · строки 401–404

```
403 Возвращает FDatasmithFacadeMaterialExpressionFlattenNormal( AddMaterialExpression( EDatasmithFacadeMaterialExpressionType::FlattenNormal ), GetDatasmithUEPbrMaterialElement() )
```

<a id="sym-940897"></a>

## FDatasmithFacadeUEPbrMaterial::AddMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 407 · function

```
FDatasmithFacadeMaterialExpressionFunctionCall FDatasmithFacadeUEPbrMaterial::AddMaterialExpression()
```

Границы Ctags · строки 407–410

```
409 Возвращает FDatasmithFacadeMaterialExpressionFunctionCall( AddMaterialExpression( EDatasmithFacadeMaterialExpressionType::FunctionCall ), GetDatasmithUEPbrMaterialElement() )
```

<a id="sym-940898"></a>

## FDatasmithFacadeUEPbrMaterial::AddMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 413 · function

```
FDatasmithFacadeMaterialExpressionGeneric FDatasmithFacadeUEPbrMaterial::AddMaterialExpression()
```

Границы Ctags · строки 413–416

```
415 Возвращает FDatasmithFacadeMaterialExpressionGeneric( AddMaterialExpression( EDatasmithFacadeMaterialExpressionType::Generic ), GetDatasmithUEPbrMaterialElement() )
```

<a id="sym-940899"></a>

## FDatasmithFacadeUEPbrMaterial::AddMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 419 · function

```
FDatasmithFacadeMaterialExpressionScalar FDatasmithFacadeUEPbrMaterial::AddMaterialExpression()
```

Границы Ctags · строки 419–422

```
421 Возвращает FDatasmithFacadeMaterialExpressionScalar( AddMaterialExpression( EDatasmithFacadeMaterialExpressionType::ConstantScalar ), GetDatasmithUEPbrMaterialElement() )
```

<a id="sym-940900"></a>

## FDatasmithFacadeUEPbrMaterial::AddMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 425 · function

```
FDatasmithFacadeMaterialExpressionTexture FDatasmithFacadeUEPbrMaterial::AddMaterialExpression()
```

Границы Ctags · строки 425–428

```
427 Возвращает FDatasmithFacadeMaterialExpressionTexture( AddMaterialExpression( EDatasmithFacadeMaterialExpressionType::Texture ), GetDatasmithUEPbrMaterialElement() )
```

<a id="sym-940901"></a>

## FDatasmithFacadeUEPbrMaterial::AddMaterialExpression

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUEPbrMaterial.h, строка 431 · function

```
FDatasmithFacadeMaterialExpressionTextureCoordinate FDatasmithFacadeUEPbrMaterial::AddMaterialExpression()
```

Границы Ctags · строки 431–434

```
433 Возвращает FDatasmithFacadeMaterialExpressionTextureCoordinate( AddMaterialExpression( EDatasmithFacadeMaterialExpressionType::TextureCoordinate ), GetDatasmithUEPbrMaterialElement() )
```

<a id="sym-940902"></a>

## FDatasmithFacadeUniqueNameProvider::FDatasmithFacadeUniqueNameProvider

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUtils.h, строка 12 · prototype

```
FDatasmithFacadeUniqueNameProvider::FDatasmithFacadeUniqueNameProvider()
```

[Разбор связанной реализации](symbols-0941.md#sym-940248)

<a id="sym-940903"></a>

## FDatasmithFacadeUniqueNameProvider::GenerateUniqueName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUtils.h, строка 20 · prototype

```
const TCHAR * FDatasmithFacadeUniqueNameProvider::GenerateUniqueName(const TCHAR * BaseName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940249)

Комментарий исходника

```
Generates a unique name
@param BaseName Name that will be suffixed with an index to be unique
@return TCHAR* Unique name. Calling "Contains()" with this name will be false. 
               Pointer is only valid until the next GenerateUniqueName() call.
```

<a id="sym-940904"></a>

## FDatasmithFacadeUniqueNameProvider::Reserve

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUtils.h, строка 26 · prototype

```
void FDatasmithFacadeUniqueNameProvider::Reserve(int32 NumberOfName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940250)

Комментарий исходника

```
Reserves space in the internal data structures to contain at least the number of name specified.
@param NumberOfName The number of name to reserve for.
```

<a id="sym-940905"></a>

## FDatasmithFacadeUniqueNameProvider::AddExistingName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUtils.h, строка 32 · prototype

```
void FDatasmithFacadeUniqueNameProvider::AddExistingName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0941.md#sym-940251)

Комментарий исходника

```
Register a name as known
@param Name name to register
```

<a id="sym-940906"></a>

## FDatasmithFacadeUniqueNameProvider::RemoveExistingName

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeUtils.h, строка 38 · prototype

```
void FDatasmithFacadeUniqueNameProvider::RemoveExistingName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0941.md#sym-940252)

Комментарий исходника

```
Remove a name from the list of existing name
@param Name name to unregister
```

<a id="sym-940907"></a>

## FDatasmithFacadePropertyCapture::FDatasmithFacadePropertyCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 50 · prototype

```
FDatasmithFacadePropertyCapture::FDatasmithFacadePropertyCapture()
```

[Разбор связанной реализации](symbols-0941.md#sym-940253)

<a id="sym-940908"></a>

## FDatasmithFacadePropertyCapture::~FDatasmithFacadePropertyCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 52 · function

```
FDatasmithFacadePropertyCapture::~FDatasmithFacadePropertyCapture()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-940909"></a>

## FDatasmithFacadePropertyCapture::SetPropertyPath

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 54 · prototype

```
void FDatasmithFacadePropertyCapture::SetPropertyPath(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-0941.md#sym-940255)

<a id="sym-940910"></a>

## FDatasmithFacadePropertyCapture::GetPropertyPath

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 56 · prototype

```
const TCHAR * FDatasmithFacadePropertyCapture::GetPropertyPath()
```

[Разбор связанной реализации](symbols-0941.md#sym-940256)

<a id="sym-940911"></a>

## FDatasmithFacadePropertyCapture::GetCategory

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 58 · prototype

```
EDatasmithFacadePropertyCategory FDatasmithFacadePropertyCapture::GetCategory() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940257)

<a id="sym-940912"></a>

## FDatasmithFacadePropertyCapture::FDatasmithFacadePropertyCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 64 · prototype

```
FDatasmithFacadePropertyCapture::FDatasmithFacadePropertyCapture(const TSharedRef<IDatasmithBasePropertyCaptureElement> & InInternalPropertyCapture)
```

[Разбор связанной реализации](symbols-0941.md#sym-940254)

<a id="sym-940913"></a>

## FDatasmithFacadePropertyCapture::GetDatasmithPropertyCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 68 · prototype

```
TSharedRef<IDatasmithBasePropertyCaptureElement> FDatasmithFacadePropertyCapture::GetDatasmithPropertyCapture() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940258)

<a id="sym-940914"></a>

## FDatasmithFacadeActorBinding::FDatasmithFacadeActorBinding

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 76 · prototype

```
FDatasmithFacadeActorBinding::FDatasmithFacadeActorBinding(FDatasmithFacadeActor * InActorPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940259)

<a id="sym-940915"></a>

## FDatasmithFacadeActorBinding::~FDatasmithFacadeActorBinding

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 80 · function

```
FDatasmithFacadeActorBinding::~FDatasmithFacadeActorBinding()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-940916"></a>

## FDatasmithFacadeActorBinding::AddPropertyCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 82 · prototype

```
void FDatasmithFacadeActorBinding::AddPropertyCapture(FDatasmithFacadePropertyCapture * InPropertyCapturePtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940269)

<a id="sym-940917"></a>

## FDatasmithFacadeActorBinding::GetPropertyCapturesCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 86 · prototype

```
int32 FDatasmithFacadeActorBinding::GetPropertyCapturesCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940270)

<a id="sym-940918"></a>

## FDatasmithFacadeActorBinding::GetNewPropertyCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 88 · prototype

```
FDatasmithFacadePropertyCapture * FDatasmithFacadeActorBinding::GetNewPropertyCapture(int32 PropertyCaptureIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940271)

<a id="sym-940919"></a>

## FDatasmithFacadeActorBinding::RemovePropertyCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 92 · prototype

```
void FDatasmithFacadeActorBinding::RemovePropertyCapture(FDatasmithFacadePropertyCapture * InPropertyCapturePtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940272)

<a id="sym-940920"></a>

## FDatasmithFacadeActorBinding::AddRelativeLocationCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 96 · prototype

```
void FDatasmithFacadeActorBinding::AddRelativeLocationCapture(double X,double Y,double Z)
```

[Разбор связанной реализации](symbols-0941.md#sym-940262)

<a id="sym-940921"></a>

## FDatasmithFacadeActorBinding::AddRelativeRotationCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 102 · prototype

```
void FDatasmithFacadeActorBinding::AddRelativeRotationCapture(double Pitch,double Yaw,double Roll)
```

[Разбор связанной реализации](symbols-0941.md#sym-940263)

<a id="sym-940922"></a>

## FDatasmithFacadeActorBinding::AddRelativeRotationCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 108 · prototype

```
void FDatasmithFacadeActorBinding::AddRelativeRotationCapture(double X,double Y,double Z,double W)
```

[Разбор связанной реализации](symbols-0941.md#sym-940264)

<a id="sym-940923"></a>

## FDatasmithFacadeActorBinding::AddRelativeScaleCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 115 · prototype

```
void FDatasmithFacadeActorBinding::AddRelativeScaleCapture(double X,double Y,double Z)
```

[Разбор связанной реализации](symbols-0941.md#sym-940265)

<a id="sym-940924"></a>

## FDatasmithFacadeActorBinding::AddRelativeTransformCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 121 · prototype

```
void FDatasmithFacadeActorBinding::AddRelativeTransformCapture(const double InMatrix[16],bool bRowMajor=false)
```

[Разбор связанной реализации](symbols-0941.md#sym-940266)

<a id="sym-940925"></a>

## FDatasmithFacadeActorBinding::AddRelativeTransformCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 126 · function

```
void FDatasmithFacadeActorBinding::AddRelativeTransformCapture(const float InMatrix[16],bool bRowMajor=false)
```

AST · строки 126–137

```
131 Объявляет — double InMatrixD[16];
132 Цикл — for(int I = 0; I < 16; ++I)
134   Записывает в InMatrixD[I] значение InMatrix[I]
136 Вызывает AddRelativeTransformCapture(InMatrixD, bRowMajor)
```

<a id="sym-940926"></a>

## FDatasmithFacadeActorBinding::AddVisibilityCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 139 · prototype

```
void FDatasmithFacadeActorBinding::AddVisibilityCapture(bool bInVisibility)
```

[Разбор связанной реализации](symbols-0941.md#sym-940267)

<a id="sym-940927"></a>

## FDatasmithFacadeActorBinding::AddMaterialCapture

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 143 · prototype

```
void FDatasmithFacadeActorBinding::AddMaterialCapture(FDatasmithFacadeBaseMaterial * InMaterialPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940268)

<a id="sym-940928"></a>

## FDatasmithFacadeActorBinding::FDatasmithFacadeActorBinding

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 151 · prototype

```
FDatasmithFacadeActorBinding::FDatasmithFacadeActorBinding(const TSharedRef<IDatasmithActorBindingElement> & InInternalActorBinding)
```

[Разбор связанной реализации](symbols-0941.md#sym-940260)

<a id="sym-940929"></a>

## FDatasmithFacadeActorBinding::GetDatasmithActorBinding

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 155 · prototype

```
TSharedRef<IDatasmithActorBindingElement> FDatasmithFacadeActorBinding::GetDatasmithActorBinding() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940261)

<a id="sym-940930"></a>

## FDatasmithFacadeVariant::FDatasmithFacadeVariant

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 163 · prototype

```
FDatasmithFacadeVariant::FDatasmithFacadeVariant(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940273)

<a id="sym-940931"></a>

## FDatasmithFacadeVariant::~FDatasmithFacadeVariant

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 167 · function

```
FDatasmithFacadeVariant::~FDatasmithFacadeVariant()
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-940932"></a>

## FDatasmithFacadeVariant::AddActorBinding

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 169 · prototype

```
void FDatasmithFacadeVariant::AddActorBinding(FDatasmithFacadeActorBinding * InActorBindingPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940276)

<a id="sym-940933"></a>

## FDatasmithFacadeVariant::GetActorBindingsCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 173 · prototype

```
int32 FDatasmithFacadeVariant::GetActorBindingsCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940277)

<a id="sym-940934"></a>

## FDatasmithFacadeVariant::GetNewActorBinding

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 175 · prototype

```
FDatasmithFacadeActorBinding * FDatasmithFacadeVariant::GetNewActorBinding(int32 ActorBindingIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940278)

<a id="sym-940935"></a>

## FDatasmithFacadeVariant::RemoveActorBinding

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 179 · prototype

```
void FDatasmithFacadeVariant::RemoveActorBinding(FDatasmithFacadeActorBinding * InActorBindingPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940279)

<a id="sym-940936"></a>

## FDatasmithFacadeVariant::FDatasmithFacadeVariant

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 187 · prototype

```
FDatasmithFacadeVariant::FDatasmithFacadeVariant(const TSharedRef<IDatasmithVariantElement> & InInternalVariant)
```

[Разбор связанной реализации](symbols-0941.md#sym-940274)

<a id="sym-940937"></a>

## FDatasmithFacadeVariant::GetDatasmithVariant

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 191 · prototype

```
TSharedRef<IDatasmithVariantElement> FDatasmithFacadeVariant::GetDatasmithVariant() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940275)

<a id="sym-940938"></a>

## FDatasmithFacadeVariantSet::FDatasmithFacadeVariantSet

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 199 · prototype

```
FDatasmithFacadeVariantSet::FDatasmithFacadeVariantSet(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940280)

<a id="sym-940939"></a>

## FDatasmithFacadeVariantSet::~FDatasmithFacadeVariantSet

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 203 · function

```
FDatasmithFacadeVariantSet::~FDatasmithFacadeVariantSet()
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-940940"></a>

## FDatasmithFacadeVariantSet::AddVariant

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 205 · prototype

```
void FDatasmithFacadeVariantSet::AddVariant(FDatasmithFacadeVariant * InVariantPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940283)

<a id="sym-940941"></a>

## FDatasmithFacadeVariantSet::GetVariantsCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 209 · prototype

```
int32 FDatasmithFacadeVariantSet::GetVariantsCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940284)

<a id="sym-940942"></a>

## FDatasmithFacadeVariantSet::GetNewVariant

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 211 · prototype

```
FDatasmithFacadeVariant * FDatasmithFacadeVariantSet::GetNewVariant(int32 VariantIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940285)

<a id="sym-940943"></a>

## FDatasmithFacadeVariantSet::RemoveVariant

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 215 · prototype

```
void FDatasmithFacadeVariantSet::RemoveVariant(FDatasmithFacadeVariant * InVariantPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940286)

<a id="sym-940944"></a>

## FDatasmithFacadeVariantSet::FDatasmithFacadeVariantSet

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 223 · prototype

```
FDatasmithFacadeVariantSet::FDatasmithFacadeVariantSet(const TSharedRef<IDatasmithVariantSetElement> & InInternalVariantSet)
```

[Разбор связанной реализации](symbols-0941.md#sym-940281)

<a id="sym-940945"></a>

## FDatasmithFacadeVariantSet::GetDatasmithVariantSet

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 227 · prototype

```
TSharedRef<IDatasmithVariantSetElement> FDatasmithFacadeVariantSet::GetDatasmithVariantSet() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940282)

<a id="sym-940946"></a>

## FDatasmithFacadeLevelVariantSets::FDatasmithFacadeLevelVariantSets

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 235 · prototype

```
FDatasmithFacadeLevelVariantSets::FDatasmithFacadeLevelVariantSets(const TCHAR * InElementName)
```

[Разбор связанной реализации](symbols-0941.md#sym-940287)

<a id="sym-940947"></a>

## FDatasmithFacadeLevelVariantSets::~FDatasmithFacadeLevelVariantSets

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 239 · function

```
FDatasmithFacadeLevelVariantSets::~FDatasmithFacadeLevelVariantSets()
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-940948"></a>

## FDatasmithFacadeLevelVariantSets::AddVariantSet

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 241 · prototype

```
void FDatasmithFacadeLevelVariantSets::AddVariantSet(FDatasmithFacadeVariantSet * InVariantSetPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940290)

<a id="sym-940949"></a>

## FDatasmithFacadeLevelVariantSets::GetVariantSetsCount

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 245 · prototype

```
int32 FDatasmithFacadeLevelVariantSets::GetVariantSetsCount() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940291)

<a id="sym-940950"></a>

## FDatasmithFacadeLevelVariantSets::GetNewVariantSet

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 247 · prototype

```
FDatasmithFacadeVariantSet * FDatasmithFacadeLevelVariantSets::GetNewVariantSet(int32 VariantSetIndex)
```

[Разбор связанной реализации](symbols-0941.md#sym-940292)

<a id="sym-940951"></a>

## FDatasmithFacadeLevelVariantSets::RemoveVariantSet

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 251 · prototype

```
void FDatasmithFacadeLevelVariantSets::RemoveVariantSet(FDatasmithFacadeVariantSet * InVariantSetPtr)
```

[Разбор связанной реализации](symbols-0941.md#sym-940293)

<a id="sym-940952"></a>

## FDatasmithFacadeLevelVariantSets::FDatasmithFacadeLevelVariantSets

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 259 · prototype

```
FDatasmithFacadeLevelVariantSets::FDatasmithFacadeLevelVariantSets(const TSharedRef<IDatasmithLevelVariantSetsElement> & InInternalLevelVariantsSet)
```

[Разбор связанной реализации](symbols-0941.md#sym-940288)

<a id="sym-940953"></a>

## FDatasmithFacadeLevelVariantSets::GetDatasmithLevelVariantSets

Source/Developer/Datasmith/DatasmithFacade/Public/DatasmithFacadeVariant.h, строка 263 · prototype

```
TSharedRef<IDatasmithLevelVariantSetsElement> FDatasmithFacadeLevelVariantSets::GetDatasmithLevelVariantSets() const
```

[Разбор связанной реализации](symbols-0941.md#sym-940289)

<a id="sym-940954"></a>

## FDatasmithFacadeDirectLink::Init

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeDirectLink.h, строка 15 · prototype

```
bool FDatasmithFacadeDirectLink::Init()
```

[Разбор связанной реализации](symbols-0941.md#sym-940294)

<a id="sym-940955"></a>

## FDatasmithFacadeDirectLink::Init

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeDirectLink.h, строка 16 · prototype

```
bool FDatasmithFacadeDirectLink::Init(bool bUseDatasmithExporterUI,const TCHAR * RemoteEngineDirPath)
```

[Разбор связанной реализации](symbols-0941.md#sym-940295)

<a id="sym-940956"></a>

## FDatasmithFacadeDirectLink::ValidateCommunicationSetup

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeDirectLink.h, строка 17 · function

```
int FDatasmithFacadeDirectLink::ValidateCommunicationSetup()
```

Возвращает результат FDatasmithDirectLink::ValidateCommunicationSetup без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает FDatasmithDirectLink::ValidateCommunicationSetup()
```

<a id="sym-940957"></a>

## FDatasmithFacadeDirectLink::Shutdown

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeDirectLink.h, строка 18 · prototype

```
bool FDatasmithFacadeDirectLink::Shutdown()
```

[Разбор связанной реализации](symbols-0941.md#sym-940296)

<a id="sym-940958"></a>

## FDatasmithFacadeDirectLink::InitializeForScene

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeDirectLink.h, строка 20 · prototype

```
bool FDatasmithFacadeDirectLink::InitializeForScene(FDatasmithFacadeScene * FacadeScene)
```

[Разбор связанной реализации](symbols-0941.md#sym-940297)

<a id="sym-940959"></a>

## FDatasmithFacadeDirectLink::UpdateScene

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeDirectLink.h, строка 21 · prototype

```
bool FDatasmithFacadeDirectLink::UpdateScene(FDatasmithFacadeScene * FacadeScene)
```

[Разбор связанной реализации](symbols-0941.md#sym-940298)

<a id="sym-940960"></a>

## FDatasmithFacadeDirectLink::CloseCurrentSource

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeDirectLink.h, строка 26 · prototype

```
void FDatasmithFacadeDirectLink::CloseCurrentSource()
```

[Разбор связанной реализации](symbols-0941.md#sym-940299)

Комментарий исходника

```
Close the initialized DirectLink source if any.
```

<a id="sym-940961"></a>

## FDatasmithFacadeDirectLink::AddEndpointObserver

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeDirectLink.h, строка 32 · prototype

```
void FDatasmithFacadeDirectLink::AddEndpointObserver(FDatasmithFacadeEndpointObserver * Observer)
```

[Разбор связанной реализации](symbols-0941.md#sym-940300)

Комментарий исходника

```
Register an IEndpointObserver that will be notified periodically with the last state of the swarm.
@param Observer      Object that should be notified
```

<a id="sym-940962"></a>

## FDatasmithFacadeDirectLink::RemoveEndpointObserver

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeDirectLink.h, строка 38 · prototype

```
void FDatasmithFacadeDirectLink::RemoveEndpointObserver(FDatasmithFacadeEndpointObserver * Observer)
```

[Разбор связанной реализации](symbols-0941.md#sym-940301)

Комментарий исходника

```
Removes a previously added observer
@param Observer      Observer to remove
```

<a id="sym-940963"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointId::GetName

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 18 · function

```
const TCHAR * FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointId::GetName() const
```

AST · строки 18–18

```
18 Возвращает *DataPointId.Name
```

<a id="sym-940964"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointId::GetId

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 19 · function

```
FGuid FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointId::GetId() const
```

AST · строки 19–19

```
19 Возвращает DataPointId.Id
```

<a id="sym-940965"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointId::IsPublic

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 20 · function

```
bool FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointId::IsPublic() const
```

AST · строки 20–20

```
20 Возвращает DataPointId.bIsPublic
```

<a id="sym-940966"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointId::FDatasmithFacadeDataPointId

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 25 · function

```
FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointId::FDatasmithFacadeDataPointId(const DirectLink::FRawInfo::FDataPointId & InDataPointId)
```

AST · строки 25–27

```
26 Инициализирует — : DataPointId(InDataPointId)
27 Пустое тело функции.
```

<a id="sym-940967"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetName

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 36 · function

```
const TCHAR * FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetName() const
```

AST · строки 36–36

```
36 Возвращает *EndpointInfo.Name
```

<a id="sym-940968"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetNumberOfDestinations

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 38 · function

```
int32 FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetNumberOfDestinations() const
```

Возвращает результат EndpointInfo.Destinations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает EndpointInfo.Destinations.Num()
```

<a id="sym-940969"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetNewDestination

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 43 · prototype

```
FDatasmithFacadeDataPointId * FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetNewDestination(int32 Index) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940302)

Комментарий исходника

```
Returns the Destination info at the given index, returns null if the index is invalid.
The caller is responsible of deleting the returned object pointer.
```

<a id="sym-940970"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetNumberOfSources

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 45 · function

```
int32 FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetNumberOfSources() const
```

Возвращает результат EndpointInfo.Sources.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает EndpointInfo.Sources.Num()
```

<a id="sym-940971"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetNewSource

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 50 · prototype

```
FDatasmithFacadeDataPointId * FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetNewSource(int32 Index) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940303)

Комментарий исходника

```
Returns the Source info at the given index, returns null if the index is invalid.
The caller is responsible of deleting the returned object pointer.
```

<a id="sym-940972"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetUserName

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 52 · function

```
const TCHAR * FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetUserName() const
```

AST · строки 52–52

```
52 Возвращает *EndpointInfo.UserName
```

<a id="sym-940973"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetExecutableName

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 53 · function

```
const TCHAR * FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetExecutableName() const
```

AST · строки 53–53

```
53 Возвращает *EndpointInfo.ExecutableName
```

<a id="sym-940974"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetComputerName

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 54 · function

```
const TCHAR * FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetComputerName() const
```

AST · строки 54–54

```
54 Возвращает *EndpointInfo.ComputerName
```

<a id="sym-940975"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::IsLocal

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 55 · function

```
bool FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::IsLocal() const
```

AST · строки 55–55

```
55 Возвращает EndpointInfo.bIsLocal
```

<a id="sym-940976"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetProcessId

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 56 · function

```
uint32 FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::GetProcessId() const
```

AST · строки 56–56

```
56 Возвращает EndpointInfo.ProcessId
```

<a id="sym-940977"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::FDatasmithFacadeEndpointInfo

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 61 · function

```
FDatasmithFacadeRawInfo::FDatasmithFacadeEndpointInfo::FDatasmithFacadeEndpointInfo(const DirectLink::FRawInfo::FEndpointInfo & InEndpointInfo)
```

AST · строки 61–63

```
62 Инициализирует — : EndpointInfo(InEndpointInfo)
63 Пустое тело функции.
```

<a id="sym-940978"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointInfo::GetEndpointAddress

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 71 · function

```
FMessageAddress FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointInfo::GetEndpointAddress() const
```

AST · строки 71–71

```
71 Возвращает DataPointInfo.EndpointAddress
```

<a id="sym-940979"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointInfo::GetName

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 72 · function

```
const TCHAR * FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointInfo::GetName() const
```

AST · строки 72–72

```
72 Возвращает *DataPointInfo.Name
```

<a id="sym-940980"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointInfo::IsSource

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 73 · function

```
bool FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointInfo::IsSource() const
```

AST · строки 73–73

```
73 Возвращает DataPointInfo.bIsSource
```

<a id="sym-940981"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointInfo::IsOnThisEndpoint

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 74 · function

```
bool FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointInfo::IsOnThisEndpoint() const
```

AST · строки 74–74

```
74 Возвращает DataPointInfo.bIsOnThisEndpoint
```

<a id="sym-940982"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointInfo::IsPublic

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 75 · function

```
bool FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointInfo::IsPublic() const
```

AST · строки 75–75

```
75 Возвращает DataPointInfo.bIsPublic
```

<a id="sym-940983"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointInfo::FDatasmithFacadeDataPointInfo

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 80 · function

```
FDatasmithFacadeRawInfo::FDatasmithFacadeDataPointInfo::FDatasmithFacadeDataPointInfo(const DirectLink::FRawInfo::FDataPointInfo & InDataPointInfo)
```

AST · строки 80–82

```
81 Инициализирует — : DataPointInfo(InDataPointInfo)
82 Пустое тело функции.
```

<a id="sym-940984"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeStreamInfo::GetStreamId

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 91 · function

```
uint32 FDatasmithFacadeRawInfo::FDatasmithFacadeStreamInfo::GetStreamId() const
```

AST · строки 91–91

```
91 Возвращает StreamInfo.StreamId
```

<a id="sym-940985"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeStreamInfo::GetSource

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 92 · function

```
FGuid FDatasmithFacadeRawInfo::FDatasmithFacadeStreamInfo::GetSource() const
```

AST · строки 92–92

```
92 Возвращает StreamInfo.Source
```

<a id="sym-940986"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeStreamInfo::GetDestination

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 93 · function

```
FGuid FDatasmithFacadeRawInfo::FDatasmithFacadeStreamInfo::GetDestination() const
```

AST · строки 93–93

```
93 Возвращает StreamInfo.Destination
```

<a id="sym-940987"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeStreamInfo::IsActive

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 94 · function

```
bool FDatasmithFacadeRawInfo::FDatasmithFacadeStreamInfo::IsActive() const
```

Результат определяет оператор == для левого операнда StreamInfo.ConnectionState и правого операнда DirectLink::EStreamConnectionState::Active.

AST · строки 94–94

```
94 Возвращает StreamInfo.ConnectionState == DirectLink::EStreamConnectionState::Active
```

<a id="sym-940988"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeStreamInfo::FDatasmithFacadeStreamInfo

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 99 · function

```
FDatasmithFacadeRawInfo::FDatasmithFacadeStreamInfo::FDatasmithFacadeStreamInfo(const DirectLink::FRawInfo::FStreamInfo & InStreamInfo)
```

AST · строки 99–101

```
100 Инициализирует — : StreamInfo(InStreamInfo)
101 Пустое тело функции.
```

<a id="sym-940989"></a>

## FDatasmithFacadeRawInfo::GetThisEndpointAddress

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 110 · function

```
FMessageAddress FDatasmithFacadeRawInfo::GetThisEndpointAddress() const
```

AST · строки 110–110

```
110 Возвращает RawInfo.ThisEndpointAddress
```

<a id="sym-940990"></a>

## FDatasmithFacadeRawInfo::GetNewEndpointInfo

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 116 · prototype

```
FDatasmithFacadeEndpointInfo * FDatasmithFacadeRawInfo::GetNewEndpointInfo(const FMessageAddress * MessageAddress) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940304)

Комментарий исходника

```
Returns the Endpoint info associated to given MessageAddress, returns null if there is no Endpoint associated to the MessageAddress.
The caller is responsible of deleting the returned object pointer.
```

<a id="sym-940991"></a>

## FDatasmithFacadeRawInfo::GetNewDataPointsInfo

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 122 · prototype

```
FDatasmithFacadeDataPointInfo * FDatasmithFacadeRawInfo::GetNewDataPointsInfo(const FGuid * Id) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940305)

Комментарий исходника

```
Returns the DataPointInfo (Source or Destination) associated to the given Id, returns null if there is no DataPointInfo associated to the Id.
The caller is responsible of deleting the returned object pointer.
```

<a id="sym-940992"></a>

## FDatasmithFacadeRawInfo::GetNumberOfStreamsInfo

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 124 · function

```
int32 FDatasmithFacadeRawInfo::GetNumberOfStreamsInfo() const
```

Возвращает результат RawInfo.StreamsInfo.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает RawInfo.StreamsInfo.Num()
```

<a id="sym-940993"></a>

## FDatasmithFacadeRawInfo::GetNewStreamInfo

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 130 · prototype

```
FDatasmithFacadeStreamInfo * FDatasmithFacadeRawInfo::GetNewStreamInfo(int32 Index) const
```

[Разбор связанной реализации](symbols-0941.md#sym-940306)

Комментарий исходника

```
Returns the Stream info at the given index, returns null if the index is invalid.
The caller is responsible of deleting the returned object pointer.
```

<a id="sym-940994"></a>

## FDatasmithFacadeRawInfo::FDatasmithFacadeRawInfo

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 135 · function

```
FDatasmithFacadeRawInfo::FDatasmithFacadeRawInfo(const DirectLink::FRawInfo & InRawInfo)
```

AST · строки 135–137

```
136 Инициализирует — : RawInfo(InRawInfo)
137 Пустое тело функции.
```

<a id="sym-940995"></a>

## FDatasmithFacadeEndpointObserver::FDatasmithFacadeEndpointObserver

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 150 · prototype

```
FDatasmithFacadeEndpointObserver::FDatasmithFacadeEndpointObserver()
```

[Разбор связанной реализации](symbols-0941.md#sym-940307)

<a id="sym-940996"></a>

## FDatasmithFacadeEndpointObserver::RegisterOnStateChangedDelegateInternal

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 152 · prototype

```
void FDatasmithFacadeEndpointObserver::RegisterOnStateChangedDelegateInternal(FDatasmithFacadeEndpointObserver::OnStateChangedDelegate InOnStateChanged)
```

[Разбор связанной реализации](symbols-0941.md#sym-940308)

<a id="sym-940997"></a>

## FDatasmithFacadeEndpointObserver::UnregisterOnStateChangedDelegateInternal

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 153 · prototype

```
void FDatasmithFacadeEndpointObserver::UnregisterOnStateChangedDelegateInternal(FDatasmithFacadeEndpointObserver::OnStateChangedDelegate InOnStateChanged)
```

[Разбор связанной реализации](symbols-0941.md#sym-940309)

<a id="sym-940998"></a>

## FDatasmithFacadeEndpointObserver::GetObserver

Source/Developer/Datasmith/DatasmithFacade/Public/DirectLink/DatasmithFacadeEndpointObserver.h, строка 159 · function

```
const TSharedRef<FDatasmithFacadeEndpointObserverImpl> & FDatasmithFacadeEndpointObserver::GetObserver() const
```

Границы Ctags · строки 159–159

```
159 Возвращает ObserverImpl
```

<a id="sym-940999"></a>

## UE::TConcurrentChunkedSparseArray::FMath::IsPowerOfTwo

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 27 · prototype

```
static_assert (,"ElementsPerChunk must be a power of two to support efficient index calculations.") UE::TConcurrentChunkedSparseArray::FMath::IsPowerOfTwo(ElementsPerChunk)
```

[Одноимённые определения макроса](macros.md#macro-711)

<a id="sym-941000"></a>

## UE::TConcurrentChunkedSparseArray::TConcurrentChunkedSparseArray

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 33 · prototype

```
UE::TConcurrentChunkedSparseArray::TConcurrentChunkedSparseArray(const TConcurrentChunkedSparseArray &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

