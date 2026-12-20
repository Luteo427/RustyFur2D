# Записи 778001–779000

[По модулям](README.md) · [Предыдущий том](symbols-0778.md) · [Следующий том](symbols-0780.md)

<a id="sym-778001"></a>

## SdfChangeList::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 210 · function

```
const_iterator SdfChangeList::end() const
```

Возвращает результат _entries.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–212

```
211 Возвращает _entries.end()
```

<a id="sym-778002"></a>

## SdfChangeList::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 214 · function

```
const_iterator SdfChangeList::cend() const
```

Возвращает результат _entries.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–216

```
215 Возвращает _entries.cend()
```

<a id="sym-778003"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 219 · function

```
void swap(SdfChangeList & a,SdfChangeList & b)
```

AST · строки 219–222

```
220 Вызывает a._entries.swap(b._entries)
221 Вызывает a._entriesAccel.swap(b._entriesAccel)
```

<a id="sym-778004"></a>

## SdfChangeList::_GetEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 224 · prototype

```
Entry & SdfChangeList::_GetEntry(SdfPath const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-778005"></a>

## SdfChangeList::_MoveEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 229 · prototype

```
Entry & SdfChangeList::_MoveEntry(SdfPath const & oldPath,SdfPath const & newPath)
```

Комментарий исходника

```
If no entry with `newPath` exists, create one.  If an entry with
`oldPath` exists, move its contents over `newPath`'s and erase it.
Return a reference to `newPath`'s entry.
```

<a id="sym-778006"></a>

## SdfChangeList::_MakeNonConstIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 231 · prototype

```
EntryList::iterator SdfChangeList::_MakeNonConstIterator(EntryList::const_iterator i)
```

Реализация для этой записи пока не установлена.

<a id="sym-778007"></a>

## SdfChangeList::_AddNewEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 233 · prototype

```
Entry & SdfChangeList::_AddNewEntry(SdfPath const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-778008"></a>

## SdfChangeList::_EraseEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 235 · prototype

```
void SdfChangeList::_EraseEntry(SdfPath const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-778009"></a>

## SdfChangeList::_RebuildAccel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 237 · prototype

```
void SdfChangeList::_RebuildAccel()
```

Реализация для этой записи пока не установлена.

<a id="sym-778010"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 246 · prototype

```
SDF_API std::ostream & operator <<(std::ostream &,const SdfChangeList &)
```

Комментарий исходника

```
Stream-output operator
```

<a id="sym-778011"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 19 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778012"></a>

## Sdf_Children::Sdf_Children

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 43 · prototype

```
SDF_API Sdf_Children::Sdf_Children()
```

Реализация для этой записи пока не установлена.

<a id="sym-778013"></a>

## Sdf_Children::Sdf_Children

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 46 · prototype

```
SDF_API Sdf_Children::Sdf_Children(const Sdf_Children<ChildPolicy> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-778014"></a>

## Sdf_Children::Sdf_Children

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 49 · prototype

```
SDF_API Sdf_Children::Sdf_Children(const SdfLayerHandle & layer,const SdfPath & parentPath,const TfToken & childrenKey,const KeyPolicy & keyPolicy=KeyPolicy ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778015"></a>

## Sdf_Children::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 55 · prototype

```
SDF_API bool Sdf_Children::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778016"></a>

## Sdf_Children::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 59 · prototype

```
SDF_API size_t Sdf_Children::GetSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778017"></a>

## Sdf_Children::GetChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 63 · prototype

```
SDF_API ValueType Sdf_Children::GetChild(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778018"></a>

## Sdf_Children::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 67 · prototype

```
SDF_API size_t Sdf_Children::Find(const KeyType & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778019"></a>

## Sdf_Children::FindKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 72 · prototype

```
SDF_API KeyType Sdf_Children::FindKey(const ValueType & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778020"></a>

## Sdf_Children::IsEqualTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 76 · prototype

```
SDF_API bool Sdf_Children::IsEqualTo(const This & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778021"></a>

## Sdf_Children::Copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 80 · prototype

```
SDF_API bool Sdf_Children::Copy(const std::vector<ValueType> & values,const std::string & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-778022"></a>

## Sdf_Children::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 84 · prototype

```
SDF_API bool Sdf_Children::Insert(const ValueType & value,size_t index,const std::string & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-778023"></a>

## Sdf_Children::Erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 88 · prototype

```
SDF_API bool Sdf_Children::Erase(const KeyType & key,const std::string & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-778024"></a>

## Sdf_Children::_UpdateChildNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/children.h, строка 91 · prototype

```
void Sdf_Children::_UpdateChildNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778025"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 24 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfAttributeSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778026"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 25 · prototype

```
SDF_DECLARE_HANDLES(SdfPrimSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778027"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 26 · prototype

```
SDF_DECLARE_HANDLES(SdfPropertySpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778028"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 27 · prototype

```
SDF_DECLARE_HANDLES(SdfRelationshipSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778029"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 28 · prototype

```
SDF_DECLARE_HANDLES(SdfVariantSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778030"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 29 · prototype

```
SDF_DECLARE_HANDLES(SdfVariantSetSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778031"></a>

## Sdf_TokenChildPolicy::GetKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 43 · function

```
KeyType Sdf_TokenChildPolicy::GetKey(const ValueType & spec)
```

AST · строки 43–45

```
44 Возвращает spec->GetPath().GetName()
```

<a id="sym-778032"></a>

## Sdf_TokenChildPolicy::GetParentPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 47 · function

```
SdfPath Sdf_TokenChildPolicy::GetParentPath(const SdfPath & childPath)
```

Возвращает результат childPath.GetParentPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–49

```
48 Возвращает childPath.GetParentPath()
```

<a id="sym-778033"></a>

## Sdf_TokenChildPolicy::GetFieldValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 51 · function

```
FieldType Sdf_TokenChildPolicy::GetFieldValue(const SdfPath & childPath)
```

Возвращает результат childPath.GetNameToken без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–53

```
52 Возвращает childPath.GetNameToken()
```

<a id="sym-778034"></a>

## Sdf_TokenChildPolicy::IsValidIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 55 · function

```
bool Sdf_TokenChildPolicy::IsValidIdentifier(const std::string & name)
```

Возвращает результат SdfSchema::IsValidIdentifier с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает SdfSchema::IsValidIdentifier(name)
```

<a id="sym-778035"></a>

## Sdf_PrimChildPolicy::GetChildPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 66 · function

```
SdfPath Sdf_PrimChildPolicy::GetChildPath(const SdfPath & parentPath,const FieldType & key)
```

Возвращает результат parentPath.AppendChild с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–68

```
67 Возвращает parentPath.AppendChild(key)
```

<a id="sym-778036"></a>

## Sdf_PrimChildPolicy::GetChildrenToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 70 · function

```
TfToken Sdf_PrimChildPolicy::GetChildrenToken(const SdfPath & parentPath)
```

AST · строки 70–72

```
71 Возвращает SdfChildrenKeys->PrimChildren
```

<a id="sym-778037"></a>

## Sdf_PropertyChildPolicy::GetChildPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 79 · function

```
SdfPath Sdf_PropertyChildPolicy::GetChildPath(const SdfPath & parentPath,const FieldType & key)
```

AST · строки 79–86

```
80 Если (parentPath.IsTargetPath())
81   Возвращает parentPath.AppendRelationalAttribute(key)
83 Иначе
84   Возвращает parentPath.AppendProperty(key)
```

<a id="sym-778038"></a>

## Sdf_PropertyChildPolicy::GetChildrenToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 88 · function

```
TfToken Sdf_PropertyChildPolicy::GetChildrenToken(const SdfPath & parentPath)
```

AST · строки 88–90

```
89 Возвращает SdfChildrenKeys->PropertyChildren
```

<a id="sym-778039"></a>

## Sdf_PropertyChildPolicy::IsValidIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 92 · function

```
bool Sdf_PropertyChildPolicy::IsValidIdentifier(const std::string & name)
```

Возвращает результат SdfSchema::IsValidNamespacedIdentifier с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает SdfSchema::IsValidNamespacedIdentifier(name)
```

<a id="sym-778040"></a>

## Sdf_AttributeChildPolicy::GetChildPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 101 · function

```
SdfPath Sdf_AttributeChildPolicy::GetChildPath(const SdfPath & parentPath,const FieldType & key)
```

AST · строки 101–108

```
102 Если (parentPath.IsTargetPath())
103   Возвращает parentPath.AppendRelationalAttribute(key)
105 Иначе
106   Возвращает parentPath.AppendProperty(key)
```

<a id="sym-778041"></a>

## Sdf_AttributeChildPolicy::GetChildrenToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 110 · function

```
TfToken Sdf_AttributeChildPolicy::GetChildrenToken(const SdfPath & parentPath)
```

AST · строки 110–112

```
111 Возвращает SdfChildrenKeys->PropertyChildren
```

<a id="sym-778042"></a>

## Sdf_AttributeChildPolicy::IsValidIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 114 · function

```
bool Sdf_AttributeChildPolicy::IsValidIdentifier(const std::string & name)
```

Возвращает результат SdfSchema::IsValidNamespacedIdentifier с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает SdfSchema::IsValidNamespacedIdentifier(name)
```

<a id="sym-778043"></a>

## Sdf_RelationshipChildPolicy::GetChildPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 124 · function

```
SdfPath Sdf_RelationshipChildPolicy::GetChildPath(const SdfPath & parentPath,const FieldType & key)
```

Возвращает результат parentPath.AppendProperty с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает parentPath.AppendProperty(key)
```

<a id="sym-778044"></a>

## Sdf_RelationshipChildPolicy::GetChildrenToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 128 · function

```
TfToken Sdf_RelationshipChildPolicy::GetChildrenToken(const SdfPath & parentPath)
```

AST · строки 128–130

```
129 Возвращает SdfChildrenKeys->PropertyChildren
```

<a id="sym-778045"></a>

## Sdf_RelationshipChildPolicy::IsValidIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 132 · function

```
bool Sdf_RelationshipChildPolicy::IsValidIdentifier(const std::string & name)
```

Возвращает результат SdfSchema::IsValidNamespacedIdentifier с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–134

```
133 Возвращает SdfSchema::IsValidNamespacedIdentifier(name)
```

<a id="sym-778046"></a>

## Sdf_MapperArgChildPolicy::GetChildPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 142 · function

```
SdfPath Sdf_MapperArgChildPolicy::GetChildPath(const SdfPath & parentPath,const FieldType & key)
```

Возвращает результат parentPath.AppendMapperArg с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–144

```
143 Возвращает parentPath.AppendMapperArg(key)
```

<a id="sym-778047"></a>

## Sdf_MapperArgChildPolicy::GetChildrenToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 146 · function

```
TfToken Sdf_MapperArgChildPolicy::GetChildrenToken(const SdfPath & parentPath)
```

AST · строки 146–148

```
147 Возвращает SdfChildrenKeys->MapperArgChildren
```

<a id="sym-778048"></a>

## Sdf_ExpressionChildPolicy::GetChildPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 155 · function

```
SdfPath Sdf_ExpressionChildPolicy::GetChildPath(const SdfPath & parentPath,const FieldType & key)
```

Возвращает результат parentPath.AppendExpression без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–157

```
156 Возвращает parentPath.AppendExpression()
```

<a id="sym-778049"></a>

## Sdf_ExpressionChildPolicy::GetChildrenToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 159 · function

```
TfToken Sdf_ExpressionChildPolicy::GetChildrenToken(const SdfPath & parentPath)
```

AST · строки 159–161

```
160 Возвращает SdfChildrenKeys->ExpressionChildren
```

<a id="sym-778050"></a>

## Sdf_VariantChildPolicy::GetChildPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 169 · function

```
SdfPath Sdf_VariantChildPolicy::GetChildPath(const SdfPath & parentPath,const FieldType & key)
```

AST · строки 169–173

```
170 Объявляет — std::string variantSet = parentPath.GetVariantSelection().first;
171 Возвращает parentPath.GetParentPath().AppendVariantSelection( TfToken(variantSet), key)
```

<a id="sym-778051"></a>

## Sdf_VariantChildPolicy::GetParentPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 175 · function

```
SdfPath Sdf_VariantChildPolicy::GetParentPath(const SdfPath & childPath)
```

AST · строки 175–179

```
177 Объявляет — std::string variantSet = childPath.GetVariantSelection().first;
178 Возвращает childPath.GetParentPath().AppendVariantSelection(variantSet, "")
```

<a id="sym-778052"></a>

## Sdf_VariantChildPolicy::GetChildrenToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 181 · function

```
TfToken Sdf_VariantChildPolicy::GetChildrenToken(const SdfPath & parentPath)
```

AST · строки 181–183

```
182 Возвращает SdfChildrenKeys->VariantChildren
```

<a id="sym-778053"></a>

## Sdf_VariantSetChildPolicy::GetChildPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 191 · function

```
SdfPath Sdf_VariantSetChildPolicy::GetChildPath(const SdfPath & parentPath,const FieldType & key)
```

Возвращает результат parentPath.AppendVariantSelection с аргументами key, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–193

```
192 Возвращает parentPath.AppendVariantSelection(key, "")
```

<a id="sym-778054"></a>

## Sdf_VariantSetChildPolicy::GetChildrenToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 195 · function

```
TfToken Sdf_VariantSetChildPolicy::GetChildrenToken(const SdfPath & parentPath)
```

AST · строки 195–197

```
196 Возвращает SdfChildrenKeys->VariantSetChildren
```

<a id="sym-778055"></a>

## Sdf_PathChildPolicy::GetParentPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 213 · function

```
SdfPath Sdf_PathChildPolicy::GetParentPath(const SdfPath & childPath)
```

Возвращает результат childPath.GetParentPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–215

```
214 Возвращает childPath.GetParentPath()
```

<a id="sym-778056"></a>

## Sdf_PathChildPolicy::GetKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 217 · function

```
KeyType Sdf_PathChildPolicy::GetKey(const ValueType & value)
```

AST · строки 217–219

```
218 Возвращает value->GetPath().GetTargetPath()
```

<a id="sym-778057"></a>

## Sdf_PathChildPolicy::GetChildPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 221 · function

```
SdfPath Sdf_PathChildPolicy::GetChildPath(const SdfPath & parentPath,const FieldType & key)
```

Возвращает результат parentPath.AppendTarget с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–223

```
222 Возвращает parentPath.AppendTarget(key)
```

<a id="sym-778058"></a>

## Sdf_PathChildPolicy::GetFieldValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 225 · function

```
FieldType Sdf_PathChildPolicy::GetFieldValue(const SdfPath & childPath)
```

Возвращает результат childPath.GetTargetPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–227

```
226 Возвращает childPath.GetTargetPath()
```

<a id="sym-778059"></a>

## Sdf_PathChildPolicy::IsValidIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 229 · function

```
bool Sdf_PathChildPolicy::IsValidIdentifier(const FieldType & path)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 229–231

```
230 Возвращает true
```

<a id="sym-778060"></a>

## Sdf_PathChildPolicy::IsValidIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 233 · function

```
bool Sdf_PathChildPolicy::IsValidIdentifier(const std::string & path)
```

Возвращает результат SdfPath::IsValidPathString с аргументами path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–235

```
234 Возвращает SdfPath::IsValidPathString(path)
```

<a id="sym-778061"></a>

## Sdf_MapperChildPolicy::GetChildPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 242 · function

```
SdfPath Sdf_MapperChildPolicy::GetChildPath(const SdfPath & parentPath,const FieldType & key)
```

AST · строки 242–245

```
243 Объявляет — SdfPath targetPath = key.MakeAbsolutePath(parentPath.GetPrimPath());
244 Возвращает parentPath.AppendMapper(targetPath)
```

<a id="sym-778062"></a>

## Sdf_MapperChildPolicy::GetFieldValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 247 · function

```
FieldType Sdf_MapperChildPolicy::GetFieldValue(const SdfPath & childPath)
```

AST · строки 247–250

```
248 Объявляет — SdfPath targetPath = childPath.GetTargetPath();
249 Возвращает targetPath.MakeAbsolutePath(childPath.GetPrimPath())
```

<a id="sym-778063"></a>

## Sdf_MapperChildPolicy::GetChildrenToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 252 · function

```
TfToken Sdf_MapperChildPolicy::GetChildrenToken(const SdfPath & parentPath)
```

AST · строки 252–254

```
253 Возвращает SdfChildrenKeys->MapperChildren
```

<a id="sym-778064"></a>

## Sdf_AttributeConnectionChildPolicy::GetChildrenToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 260 · function

```
TfToken Sdf_AttributeConnectionChildPolicy::GetChildrenToken(const SdfPath & parentPath)
```

AST · строки 260–262

```
261 Возвращает SdfChildrenKeys->ConnectionChildren
```

<a id="sym-778065"></a>

## Sdf_RelationshipTargetChildPolicy::GetChildrenToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenPolicies.h, строка 269 · function

```
TfToken Sdf_RelationshipTargetChildPolicy::GetChildrenToken(const SdfPath & parentPath)
```

AST · строки 269–271

```
270 Возвращает SdfChildrenKeys->RelationshipTargetChildren
```

<a id="sym-778066"></a>

## SdfChildrenProxy::_ValueProxy::_ValueProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 44 · function

```
SdfChildrenProxy::_ValueProxy::_ValueProxy()
```

AST · строки 44–44

```
44 Инициализирует — : _owner(NULL)
44 Пустое тело функции.
```

<a id="sym-778067"></a>

## SdfChildrenProxy::_ValueProxy::_ValueProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 45 · function

```
SdfChildrenProxy::_ValueProxy::_ValueProxy(This * owner,_inner_iterator i)
```

AST · строки 45–48

```
45 Инициализирует — : _owner(owner), _pos(i)
46 Пустое тело функции.
```

<a id="sym-778068"></a>

## SdfChildrenProxy::_ValueProxy::operator mapped_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 50 · function

```
SdfChildrenProxy::_ValueProxy::operator mapped_type() const
```

Границы Ctags · строки 50–53

```
52 Возвращает *_pos
```

<a id="sym-778069"></a>

## SdfChildrenProxy::_ValueProxy::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 55 · function

```
bool SdfChildrenProxy::_ValueProxy::operator ==(const mapped_type & other) const
```

AST · строки 55–58

```
57 Возвращает *_pos == other
```

<a id="sym-778070"></a>

## SdfChildrenProxy::_PairProxy::_PairProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 67 · function

```
SdfChildrenProxy::_PairProxy::_PairProxy(This * owner,_inner_iterator i)
```

AST · строки 67–68

```
67 Инициализирует — : first(owner->_view.key(i)), second(owner, i)
68 Пустое тело функции.
```

<a id="sym-778071"></a>

## SdfChildrenProxy::_PairProxy::operator value_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 73 · function

```
SdfChildrenProxy::_PairProxy::operator value_type() const
```

Возвращает результат value_type с аргументами first, second. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–76

```
75 Возвращает value_type(first, second)
```

<a id="sym-778072"></a>

## SdfChildrenProxy::_Traits::Dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 82 · function

```
value_type SdfChildrenProxy::_Traits::Dereference(const This * owner,_inner_iterator i)
```

AST · строки 82–85

```
84 Возвращает value_type(owner->_view.key(i), *i)
```

<a id="sym-778073"></a>

## SdfChildrenProxy::_Traits::Dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 87 · function

```
_PairProxy SdfChildrenProxy::_Traits::Dereference(This * owner,_inner_iterator i)
```

Возвращает результат _PairProxy с аргументами owner, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает _PairProxy(owner, i)
```

<a id="sym-778074"></a>

## SdfChildrenProxy::_Iterator::_PtrProxy::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 97 · function

```
_Value * SdfChildrenProxy::_Iterator::_PtrProxy::operator ->()
```

Применяет унарный оператор & к _value и возвращает результат.

AST · строки 97–97

```
97 Возвращает &_value
```

<a id="sym-778075"></a>

## SdfChildrenProxy::_Iterator::_PtrProxy::_PtrProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 100 · function

```
SdfChildrenProxy::_Iterator::_PtrProxy::_PtrProxy(const _Value & value)
```

AST · строки 100–100

```
100 Инициализирует — : _value(value)
100 Пустое тело функции.
```

<a id="sym-778076"></a>

## SdfChildrenProxy::_Iterator::_Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 113 · prototype

```
SdfChildrenProxy::_Iterator::_Iterator()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-778077"></a>

## SdfChildrenProxy::_Iterator::_Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 114 · function

```
SdfChildrenProxy::_Iterator::_Iterator(_Owner owner,_inner_iterator i)
```

AST · строки 114–114

```
114 Инициализирует — : _owner(owner), _pos(i)
114 Пустое тело функции.
```

<a id="sym-778078"></a>

## SdfChildrenProxy::_Iterator::_Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 116 · function

```
SdfChildrenProxy::_Iterator::_Iterator(const _Iterator<O2,I2,V2> & other)
```

AST · строки 116–117

```
116 Инициализирует — : _owner(other._owner), _pos(other._pos)
117 Пустое тело функции.
```

<a id="sym-778079"></a>

## SdfChildrenProxy::_Iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 119 · function

```
reference SdfChildrenProxy::_Iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает dereference()
```

<a id="sym-778080"></a>

## SdfChildrenProxy::_Iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 120 · function

```
pointer SdfChildrenProxy::_Iterator::operator ->() const
```

AST · строки 120–120

```
120 Возвращает pointer(dereference())
```

<a id="sym-778081"></a>

## SdfChildrenProxy::_Iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 122 · function

```
_Iterator & SdfChildrenProxy::_Iterator::operator ++()
```

Границы Ctags · строки 122–125

```
123 Вызывает increment()
124 Возвращает *this
```

<a id="sym-778082"></a>

## SdfChildrenProxy::_Iterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 127 · function

```
_Iterator & SdfChildrenProxy::_Iterator::operator --()
```

Границы Ctags · строки 127–130

```
128 Вызывает decrement()
129 Возвращает *this
```

<a id="sym-778083"></a>

## SdfChildrenProxy::_Iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 132 · function

```
_Iterator SdfChildrenProxy::_Iterator::operator ++(int)
```

AST · строки 132–136

```
133 Объявляет — _Iterator result(*this);
134 Вызывает increment()
135 Возвращает result
```

<a id="sym-778084"></a>

## SdfChildrenProxy::_Iterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 138 · function

```
_Iterator SdfChildrenProxy::_Iterator::operator --(int)
```

AST · строки 138–142

```
139 Объявляет — _Iterator result(*this);
140 Вызывает decrement()
141 Возвращает result
```

<a id="sym-778085"></a>

## SdfChildrenProxy::_Iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 145 · function

```
bool SdfChildrenProxy::_Iterator::operator ==(const _Iterator<O2,I2,V2> & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–147

```
146 Возвращает equal(other)
```

<a id="sym-778086"></a>

## SdfChildrenProxy::_Iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 150 · function

```
bool SdfChildrenProxy::_Iterator::operator !=(const _Iterator<O2,I2,V2> & other) const
```

AST · строки 150–152

```
151 Возвращает !equal(other)
```

<a id="sym-778087"></a>

## SdfChildrenProxy::_Iterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 155 · function

```
_Value SdfChildrenProxy::_Iterator::dereference() const
```

Возвращает результат _Traits::Dereference с аргументами _owner, _pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает _Traits::Dereference(_owner, _pos)
```

<a id="sym-778088"></a>

## SdfChildrenProxy::_Iterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 161 · function

```
bool SdfChildrenProxy::_Iterator::equal(const _Iterator<O2,I2,V2> & other) const
```

Результат определяет оператор == для левого операнда _pos и правого операнда other._pos.

AST · строки 161–164

```
163 Возвращает _pos == other._pos
```

<a id="sym-778089"></a>

## SdfChildrenProxy::_Iterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 166 · function

```
void SdfChildrenProxy::_Iterator::increment()
```

AST · строки 166–168

```
167 Операция — ++_pos
```

<a id="sym-778090"></a>

## SdfChildrenProxy::_Iterator::decrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 170 · function

```
void SdfChildrenProxy::_Iterator::decrement()
```

AST · строки 170–172

```
171 Операция — --_pos
```

<a id="sym-778091"></a>

## SdfChildrenProxy::SdfChildrenProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 193 · function

```
SdfChildrenProxy::SdfChildrenProxy(const View & view,const std::string & type,int permission=CanSet|CanInsert|CanErase)
```

AST · строки 193–198

```
194 Инициализирует — : _view(view), _type(type), _permission(permission)
196 Пустое тело функции.
```

<a id="sym-778092"></a>

## SdfChildrenProxy::SdfChildrenProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 201 · function

```
SdfChildrenProxy::SdfChildrenProxy(const SdfChildrenProxy<U> & other)
```

AST · строки 201–205

```
201 Инициализирует — : _view(other._view), _type(other._type), _permission(other._permission)
203 Пустое тело функции.
```

<a id="sym-778093"></a>

## SdfChildrenProxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 207 · function

```
This & SdfChildrenProxy::operator =(const This & other)
```

Границы Ctags · строки 207–213

```
209 Если (other._Validate())
210   Вызывает _Copy(other._view.values())
212 Возвращает *this
```

<a id="sym-778094"></a>

## SdfChildrenProxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 216 · function

```
This & SdfChildrenProxy::operator =(const SdfChildrenProxy<U> & other)
```

Границы Ctags · строки 216–222

```
218 Если (other._Validate())
219   Вызывает _Copy(other._view.values())
221 Возвращает *this
```

<a id="sym-778095"></a>

## SdfChildrenProxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 224 · function

```
This & SdfChildrenProxy::operator =(const mapped_vector_type & values)
```

Границы Ctags · строки 224–228

```
226 Вызывает _Copy(values)
227 Возвращает *this
```

<a id="sym-778096"></a>

## SdfChildrenProxy::operator mapped_vector_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 230 · function

```
SdfChildrenProxy::operator mapped_vector_type() const
```

Границы Ctags · строки 230–233

```
232 Возвращает _Validate() ? _view.values() : mapped_vector_type()
```

<a id="sym-778097"></a>

## SdfChildrenProxy::items

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 235 · function

```
map_type SdfChildrenProxy::items() const
```

AST · строки 235–238

```
237 Возвращает _Validate() ? _view.template items_as<map_type>() :map_type()
```

<a id="sym-778098"></a>

## SdfChildrenProxy::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 240 · function

```
iterator SdfChildrenProxy::begin()
```

AST · строки 240–243

```
242 Возвращает iterator(_GetThis(), _view.begin())
```

<a id="sym-778099"></a>

## SdfChildrenProxy::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 244 · function

```
iterator SdfChildrenProxy::end()
```

AST · строки 244–247

```
246 Возвращает iterator(_GetThis(), _view.end())
```

<a id="sym-778100"></a>

## SdfChildrenProxy::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 248 · function

```
const_iterator SdfChildrenProxy::begin() const
```

AST · строки 248–251

```
250 Возвращает const_iterator(_GetThis(), _view.begin())
```

<a id="sym-778101"></a>

## SdfChildrenProxy::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 252 · function

```
const_iterator SdfChildrenProxy::end() const
```

AST · строки 252–255

```
254 Возвращает const_iterator(_GetThis(), _view.end())
```

<a id="sym-778102"></a>

## SdfChildrenProxy::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 257 · function

```
reverse_iterator SdfChildrenProxy::rbegin()
```

AST · строки 257–260

```
259 Возвращает reverse_iterator(end())
```

<a id="sym-778103"></a>

## SdfChildrenProxy::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 261 · function

```
reverse_iterator SdfChildrenProxy::rend()
```

AST · строки 261–264

```
263 Возвращает reverse_iterator(begin())
```

<a id="sym-778104"></a>

## SdfChildrenProxy::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 265 · function

```
const_reverse_iterator SdfChildrenProxy::rbegin() const
```

AST · строки 265–268

```
267 Возвращает reverse_iterator(end())
```

<a id="sym-778105"></a>

## SdfChildrenProxy::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 269 · function

```
const_reverse_iterator SdfChildrenProxy::rend() const
```

AST · строки 269–272

```
271 Возвращает reverse_iterator(begin())
```

<a id="sym-778106"></a>

## SdfChildrenProxy::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 274 · function

```
size_type SdfChildrenProxy::size() const
```

AST · строки 274–277

```
276 Возвращает _Validate() ? _view.size() : 0
```

<a id="sym-778107"></a>

## SdfChildrenProxy::max_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 279 · function

```
size_type SdfChildrenProxy::max_size() const
```

Возвращает результат _view.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает _view.max_size()
```

<a id="sym-778108"></a>

## SdfChildrenProxy::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 284 · function

```
bool SdfChildrenProxy::empty() const
```

AST · строки 284–287

```
286 Возвращает _Validate() ? _view.empty() : true
```

<a id="sym-778109"></a>

## SdfChildrenProxy::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 289 · function

```
std::pair<iterator,bool> SdfChildrenProxy::insert(const mapped_type & value)
```

AST · строки 289–308

```
291 Если (_Validate(CanInsert))
292   Объявляет — iterator i = find(_view.key(value));
293   Если (i == end())
294     Если (_PrimInsert(value, size()))
295       Возвращает std::make_pair(find(_view.key(value)), true)
297     Иначе
298       Возвращает std::make_pair(end(), false)
301   Иначе
302     Возвращает std::make_pair(i, false)
305 Иначе
306   Возвращает std::make_pair(iterator(), false)
```

<a id="sym-778110"></a>

## SdfChildrenProxy::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 310 · function

```
iterator SdfChildrenProxy::insert(iterator pos,const mapped_type & value)
```

AST · строки 310–313

```
312 Возвращает insert(value).first
```

<a id="sym-778111"></a>

## SdfChildrenProxy::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 316 · function

```
void SdfChildrenProxy::insert(InputIterator first,InputIterator last)
```

AST · строки 316–324

```
318 Если (_Validate(CanInsert))
319   Объявляет — SdfChangeBlock block;
320   Цикл — for (; first != last; ++first)
321     Вызывает _PrimInsert(*first, size())
```

<a id="sym-778112"></a>

## SdfChildrenProxy::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 326 · function

```
void SdfChildrenProxy::erase(iterator pos)
```

Передаёт управление _Erase с аргументами pos->first. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает _Erase(pos->first)
```

<a id="sym-778113"></a>

## SdfChildrenProxy::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 331 · function

```
size_type SdfChildrenProxy::erase(const key_type & key)
```

AST · строки 331–334

```
333 Возвращает _Erase(key) ? 1 : 0
```

<a id="sym-778114"></a>

## SdfChildrenProxy::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 336 · function

```
void SdfChildrenProxy::erase(iterator first,iterator last)
```

AST · строки 336–346

```
338 Если (_Validate(CanErase))
339   Объявляет — SdfChangeBlock block;
340   Цикл с условием — while (first != last)
341     Объявляет — const key_type& key = first->first;
342     Операция — ++first
343     Вызывает _PrimErase(key)
```

<a id="sym-778115"></a>

## SdfChildrenProxy::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 348 · function

```
void SdfChildrenProxy::clear()
```

AST · строки 348–351

```
350 Вызывает _Copy(mapped_vector_type())
```

<a id="sym-778116"></a>

## SdfChildrenProxy::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 353 · function

```
iterator SdfChildrenProxy::find(const key_type & key)
```

AST · строки 353–356

```
355 Возвращает _Validate() ? iterator(this, _view.find(key)) : iterator()
```

<a id="sym-778117"></a>

## SdfChildrenProxy::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 358 · function

```
const_iterator SdfChildrenProxy::find(const key_type & key) const
```

AST · строки 358–362

```
360 Возвращает _Validate() ? const_iterator(this, _view.find(key)) : const_iterator()
```

<a id="sym-778118"></a>

## SdfChildrenProxy::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 364 · function

```
size_type SdfChildrenProxy::count(const key_type & key) const
```

AST · строки 364–367

```
366 Возвращает _Validate() ? _view.count(key) : 0
```

<a id="sym-778119"></a>

## SdfChildrenProxy::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 369 · function

```
bool SdfChildrenProxy::operator ==(const This & other) const
```

Результат определяет оператор == для левого операнда _view и правого операнда other._view.

AST · строки 369–372

```
371 Возвращает _view == other._view
```

<a id="sym-778120"></a>

## SdfChildrenProxy::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 374 · function

```
bool SdfChildrenProxy::operator !=(const This & other) const
```

AST · строки 374–377

```
376 Возвращает !(*this == other)
```

<a id="sym-778121"></a>

## SdfChildrenProxy::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 381 · function

```
SdfChildrenProxy::operator bool() const
```

Возвращает результат _view.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 381–384

```
383 Возвращает _view.IsValid()
```

<a id="sym-778122"></a>

## SdfChildrenProxy::_GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 387 · function

```
const std::string & SdfChildrenProxy::_GetType() const
```

Границы Ctags · строки 387–390

```
389 Возвращает _type
```

<a id="sym-778123"></a>

## SdfChildrenProxy::_GetPermission

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 392 · function

```
int SdfChildrenProxy::_GetPermission() const
```

AST · строки 392–395

```
394 Возвращает _permission
```

<a id="sym-778124"></a>

## SdfChildrenProxy::_GetThis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 397 · function

```
This * SdfChildrenProxy::_GetThis()
```

AST · строки 397–400

```
399 Возвращает _Validate() ? this : NULL
```

<a id="sym-778125"></a>

## SdfChildrenProxy::_GetThis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 402 · function

```
const This * SdfChildrenProxy::_GetThis() const
```

AST · строки 402–405

```
404 Возвращает _Validate() ? this : NULL
```

<a id="sym-778126"></a>

## SdfChildrenProxy::_Validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 407 · function

```
bool SdfChildrenProxy::_Validate() const
```

AST · строки 407–416

```
409 Если (_view.IsValid())
410   Возвращает true
412 Иначе
413   Вызывает TF_CODING_ERROR("Accessing expired %s", _type.c_str())
414   Возвращает false
```

<a id="sym-778127"></a>

## SdfChildrenProxy::_Validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 418 · function

```
bool SdfChildrenProxy::_Validate(int permission)
```

AST · строки 418–438

```
420 Если (!_Validate())
421   Возвращает false
423 Если ((_permission & permission) == permission)
424   Возвращает true
426 Объявляет — const char* op = "edit";
427 Если (~_permission & permission & CanSet)
428   Записывает в op значение "replace"
430 Иначе
430   Если (~_permission & permission & CanInsert)
431     Записывает в op значение "insert"
433   Иначе
433     Если (~_permission & permission & CanErase)
434       Записывает в op значение "remove"
436 Вызывает TF_CODING_ERROR("Cannot %s %s", op, _type.c_str())
437 Возвращает false
```

<a id="sym-778128"></a>

## SdfChildrenProxy::_Copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 440 · function

```
bool SdfChildrenProxy::_Copy(const mapped_vector_type & values)
```

AST · строки 440–443

```
442 Возвращает _Validate(CanSet) ? _PrimCopy(values) : false
```

<a id="sym-778129"></a>

## SdfChildrenProxy::_Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 445 · function

```
bool SdfChildrenProxy::_Insert(const mapped_type & value,size_t index)
```

AST · строки 445–448

```
447 Возвращает _Validate(CanInsert) ? _PrimInsert(value, index) : false
```

<a id="sym-778130"></a>

## SdfChildrenProxy::_Erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 450 · function

```
bool SdfChildrenProxy::_Erase(const key_type & key)
```

AST · строки 450–453

```
452 Возвращает _Validate(CanErase) ? _PrimErase(key) : false
```

<a id="sym-778131"></a>

## SdfChildrenProxy::_PrimCopy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 455 · function

```
bool SdfChildrenProxy::_PrimCopy(const mapped_vector_type & values)
```

AST · строки 455–465

```
457 Операция — typedef std::vector<typename ChildPolicy::ValueType> ChildrenValueVector;
460 Объявляет — ChildrenValueVector v;
461 Цикл — for (size_t i = 0; i < values.size(); ++i)
462   Вызывает v.push_back(Adapter::Convert(values[i]))
464 Возвращает _view.GetChildren().Copy(v, _type)
```

<a id="sym-778132"></a>

## SdfChildrenProxy::_PrimInsert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 467 · function

```
bool SdfChildrenProxy::_PrimInsert(const mapped_type & value,size_t index)
```

AST · строки 467–471

```
469 Возвращает _view.GetChildren().Insert( Adapter::Convert(value), index, _type)
```

<a id="sym-778133"></a>

## SdfChildrenProxy::_PrimErase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 473 · function

```
bool SdfChildrenProxy::_PrimErase(const key_type & key)
```

AST · строки 473–476

```
475 Возвращает _view.GetChildren().Erase(key, _type)
```

<a id="sym-778134"></a>

## Vt_DefaultValueFactory::Invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenProxy.h, строка 496 · prototype

```
Vt_DefaultValueHolder Vt_DefaultValueFactory::Invoke()
```

Явное объявление · строки 496–496

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-778135"></a>

## Sdf_ChildrenUtils::CreateSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenUtils.h, строка 40 · function

```
bool Sdf_ChildrenUtils::CreateSpec(const SdfLayerHandle & layer,const SdfPath & childPath,SdfSpecType specType,bool inert=true)
```

AST · строки 40–46

```
45 Возвращает CreateSpec(get_pointer(layer), childPath, specType, inert)
```

<a id="sym-778136"></a>

## Sdf_ChildrenUtils::CreateSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenUtils.h, строка 50 · prototype

```
SDF_API bool Sdf_ChildrenUtils::CreateSpec(SdfLayer * layer,const SdfPath & childPath,SdfSpecType specType,bool inert=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-778137"></a>

## Sdf_ChildrenUtils::IsValidName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenUtils.h, строка 61 · prototype

```
SDF_API bool Sdf_ChildrenUtils::IsValidName(const FieldType & newName)
```

Реализация для этой записи пока не установлена.

<a id="sym-778138"></a>

## Sdf_ChildrenUtils::IsValidName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenUtils.h, строка 65 · prototype

```
SDF_API bool Sdf_ChildrenUtils::IsValidName(const std::string & newName)
```

Реализация для этой записи пока не установлена.

<a id="sym-778139"></a>

## Sdf_ChildrenUtils::CanRename

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenUtils.h, строка 68 · prototype

```
SdfAllowed Sdf_ChildrenUtils::CanRename(const SdfSpec & spec,const FieldType & newName)
```

Комментарий исходника

```
Return whether \a spec can be renamed to \a newName.
```

<a id="sym-778140"></a>

## Sdf_ChildrenUtils::Rename

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenUtils.h, строка 76 · prototype

```
SDF_API bool Sdf_ChildrenUtils::Rename(const SdfSpec & spec,const FieldType & newName)
```

Реализация для этой записи пока не установлена.

<a id="sym-778141"></a>

## Sdf_ChildrenUtils::SetChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenUtils.h, строка 89 · prototype

```
SDF_API bool Sdf_ChildrenUtils::SetChildren(const SdfLayerHandle & layer,const SdfPath & path,const std::vector<typename ChildPolicy::ValueType> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-778142"></a>

## Sdf_ChildrenUtils::InsertChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenUtils.h, строка 96 · prototype

```
SDF_API bool Sdf_ChildrenUtils::InsertChild(const SdfLayerHandle & layer,const SdfPath & path,const typename ChildPolicy::ValueType & value,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-778143"></a>

## Sdf_ChildrenUtils::RemoveChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenUtils.h, строка 104 · prototype

```
SDF_API bool Sdf_ChildrenUtils::RemoveChild(const SdfLayerHandle & layer,const SdfPath & path,const typename ChildPolicy::KeyType & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-778144"></a>

## Sdf_ChildrenUtils::MoveChildForBatchNamespaceEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenUtils.h, строка 117 · prototype

```
SDF_API bool Sdf_ChildrenUtils::MoveChildForBatchNamespaceEdit(const SdfLayerHandle & layer,const SdfPath & path,const typename ChildPolicy::ValueType & value,const typename ChildPolicy::FieldType & newName,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-778145"></a>

## Sdf_ChildrenUtils::RemoveChildForBatchNamespaceEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenUtils.h, строка 126 · function

```
SDF_API bool Sdf_ChildrenUtils::RemoveChildForBatchNamespaceEdit(const SdfLayerHandle & layer,const SdfPath & path,const typename ChildPolicy::KeyType & key)
```

Возвращает результат RemoveChild с аргументами layer, path, key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–132

```
131 Возвращает RemoveChild(layer, path, key)
```

<a id="sym-778146"></a>

## Sdf_ChildrenUtils::CanMoveChildForBatchNamespaceEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenUtils.h, строка 138 · prototype

```
SDF_API bool Sdf_ChildrenUtils::CanMoveChildForBatchNamespaceEdit(const SdfLayerHandle & layer,const SdfPath & path,const typename ChildPolicy::ValueType & value,const typename ChildPolicy::FieldType & newName,int index,std::string * whyNot)
```

Реализация для этой записи пока не установлена.

<a id="sym-778147"></a>

## Sdf_ChildrenUtils::CanRemoveChildForBatchNamespaceEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenUtils.h, строка 149 · prototype

```
SDF_API bool Sdf_ChildrenUtils::CanRemoveChildForBatchNamespaceEdit(const SdfLayerHandle & layer,const SdfPath & path,const typename ChildPolicy::FieldType & key,std::string * whyNot)
```

Реализация для этой записи пока не установлена.

<a id="sym-778148"></a>

## SdfChildrenViewTrivialPredicate::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 33 · function

```
bool SdfChildrenViewTrivialPredicate::operator ()(const T & x) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-778149"></a>

## SdfChildrenViewTrivialAdapter::Convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 45 · function

```
const PublicType & SdfChildrenViewTrivialAdapter::Convert(const PrivateType & t)
```

Границы Ctags · строки 45–45

```
45 Возвращает t
```

<a id="sym-778150"></a>

## Sdf_ChildrenViewTraits::_FilterIterator::_FilterIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 69 · prototype

```
Sdf_ChildrenViewTraits::_FilterIterator::_FilterIterator()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-778151"></a>

## Sdf_ChildrenViewTraits::_FilterIterator::_FilterIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 70 · function

```
Sdf_ChildrenViewTraits::_FilterIterator::_FilterIterator(const _Owner * owner,const _InnerIterator & underlyingIterator,const _InnerIterator & end)
```

AST · строки 70–77

```
72 Инициализирует — : _owner(owner), _underlyingIterator(underlyingIterator), _end(end)
76 Вызывает _Filter()
```

<a id="sym-778152"></a>

## Sdf_ChildrenViewTraits::_FilterIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 79 · function

```
reference Sdf_ChildrenViewTraits::_FilterIterator::operator *() const
```

AST · строки 79–81

```
80 Возвращает *_underlyingIterator
```

<a id="sym-778153"></a>

## Sdf_ChildrenViewTraits::_FilterIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 83 · function

```
pointer Sdf_ChildrenViewTraits::_FilterIterator::operator ->() const
```

AST с фрагментами · строки 83–85

```
84 Возвращает _underlyingIterator.operator->()
```

<a id="sym-778154"></a>

## Sdf_ChildrenViewTraits::_FilterIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 87 · function

```
_FilterIterator & Sdf_ChildrenViewTraits::_FilterIterator::operator ++()
```

Границы Ctags · строки 87–92

```
88 Вызывает TF_DEV_AXIOM(_underlyingIterator != _end)
89 Операция — ++_underlyingIterator
90 Вызывает _Filter()
91 Возвращает *this
```

<a id="sym-778155"></a>

## Sdf_ChildrenViewTraits::_FilterIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 94 · function

```
_FilterIterator Sdf_ChildrenViewTraits::_FilterIterator::operator ++(int)
```

AST · строки 94–100

```
95 Вызывает TF_DEV_AXIOM(_underlyingIterator != _end)
96 Объявляет — _FilterIterator result(*this);
97 Операция — ++_underlyingIterator
98 Вызывает _Filter()
99 Возвращает result
```

<a id="sym-778156"></a>

## Sdf_ChildrenViewTraits::_FilterIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 102 · function

```
bool Sdf_ChildrenViewTraits::_FilterIterator::operator ==(const _FilterIterator & other) const
```

Результат определяет оператор == для левого операнда _underlyingIterator и правого операнда other._underlyingIterator.

AST · строки 102–104

```
103 Возвращает _underlyingIterator == other._underlyingIterator
```

<a id="sym-778157"></a>

## Sdf_ChildrenViewTraits::_FilterIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 106 · function

```
bool Sdf_ChildrenViewTraits::_FilterIterator::operator !=(const _FilterIterator & other) const
```

Результат определяет оператор != для левого операнда _underlyingIterator и правого операнда other._underlyingIterator.

AST · строки 106–108

```
107 Возвращает _underlyingIterator != other._underlyingIterator
```

<a id="sym-778158"></a>

## Sdf_ChildrenViewTraits::_FilterIterator::GetBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 110 · function

```
const _InnerIterator & Sdf_ChildrenViewTraits::_FilterIterator::GetBase() const
```

Границы Ctags · строки 110–110

```
110 Возвращает _underlyingIterator
```

<a id="sym-778159"></a>

## Sdf_ChildrenViewTraits::_FilterIterator::_ShouldFilter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 114 · function

```
bool Sdf_ChildrenViewTraits::_FilterIterator::_ShouldFilter(const value_type & x) const
```

AST · строки 114–118

```
116 Возвращает !_owner->GetPredicate()( _Owner::Adapter::Convert(x))
```

<a id="sym-778160"></a>

## Sdf_ChildrenViewTraits::_FilterIterator::_Filter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 120 · function

```
void Sdf_ChildrenViewTraits::_FilterIterator::_Filter()
```

AST · строки 120–126

```
122 Цикл с условием — while (_underlyingIterator != _end && _ShouldFilter(*_underlyingIterator))
124   Операция — ++_underlyingIterator
```

<a id="sym-778161"></a>

## Sdf_ChildrenViewTraits::GetIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 139 · function

```
const_iterator Sdf_ChildrenViewTraits::GetIterator(const _Owner * owner,const _InnerIterator & i,size_t size)
```

AST · строки 139–145

```
143 Объявляет — _InnerIterator end(owner,size);
144 Возвращает const_iterator(owner, i, end)
```

<a id="sym-778162"></a>

## Sdf_ChildrenViewTraits::GetBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 148 · function

```
const _InnerIterator & Sdf_ChildrenViewTraits::GetBase(const const_iterator & i)
```

Возвращает результат i.GetBase без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 148–151

```
150 Возвращает i.GetBase()
```

<a id="sym-778163"></a>

## Sdf_ChildrenViewTraits::GetIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 165 · function

```
const const_iterator & Sdf_ChildrenViewTraits::GetIterator(const _Owner *,const _InnerIterator & i,size_t size)
```

Границы Ctags · строки 165–169

```
168 Возвращает i
```

<a id="sym-778164"></a>

## Sdf_ChildrenViewTraits::GetBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 171 · function

```
const _InnerIterator & Sdf_ChildrenViewTraits::GetBase(const const_iterator & i)
```

Границы Ctags · строки 171–174

```
173 Возвращает i
```

<a id="sym-778165"></a>

## SdfChildrenView::_InnerIterator::_PtrProxy::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 228 · function

```
SdfChildrenView::value_type * SdfChildrenView::_InnerIterator::_PtrProxy::operator ->()
```

Применяет унарный оператор & к _value и возвращает результат.

AST · строки 228–228

```
228 Возвращает &_value
```

<a id="sym-778166"></a>

## SdfChildrenView::_InnerIterator::_PtrProxy::_PtrProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 231 · function

```
SdfChildrenView::_InnerIterator::_PtrProxy::_PtrProxy(const SdfChildrenView::value_type & value)
```

AST · строки 231–232

```
232 Инициализирует — : _value(value)
232 Пустое тело функции.
```

<a id="sym-778167"></a>

## SdfChildrenView::_InnerIterator::_InnerIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 242 · prototype

```
SdfChildrenView::_InnerIterator::_InnerIterator()
```

Явное объявление · строки 242–242

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-778168"></a>

## SdfChildrenView::_InnerIterator::_InnerIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 243 · function

```
SdfChildrenView::_InnerIterator::_InnerIterator(const This * owner,const size_t & pos)
```

AST · строки 243–244

```
243 Инициализирует — : _owner(owner), _pos(pos)
244 Пустое тело функции.
```

<a id="sym-778169"></a>

## SdfChildrenView::_InnerIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 246 · function

```
reference SdfChildrenView::_InnerIterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает dereference()
```

<a id="sym-778170"></a>

## SdfChildrenView::_InnerIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 247 · function

```
pointer SdfChildrenView::_InnerIterator::operator ->() const
```

AST · строки 247–247

```
247 Возвращает pointer(dereference())
```

<a id="sym-778171"></a>

## SdfChildrenView::_InnerIterator::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 248 · function

```
reference SdfChildrenView::_InnerIterator::operator [](const difference_type index) const
```

AST · строки 248–252

```
249 Объявляет — _InnerIterator advanced(*this);
250 Вызывает advanced.advance(index)
251 Возвращает advanced.dereference()
```

<a id="sym-778172"></a>

## SdfChildrenView::_InnerIterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 254 · function

```
difference_type SdfChildrenView::_InnerIterator::operator -(const _InnerIterator & other) const
```

AST · строки 254–256

```
255 Возвращает -distance_to(other)
```

<a id="sym-778173"></a>

## SdfChildrenView::_InnerIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 258 · function

```
_InnerIterator & SdfChildrenView::_InnerIterator::operator ++()
```

Границы Ctags · строки 258–261

```
259 Вызывает increment()
260 Возвращает *this
```

<a id="sym-778174"></a>

## SdfChildrenView::_InnerIterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 263 · function

```
_InnerIterator & SdfChildrenView::_InnerIterator::operator --()
```

Границы Ctags · строки 263–266

```
264 Вызывает decrement()
265 Возвращает *this
```

<a id="sym-778175"></a>

## SdfChildrenView::_InnerIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 268 · function

```
_InnerIterator SdfChildrenView::_InnerIterator::operator ++(int)
```

AST · строки 268–272

```
269 Объявляет — _InnerIterator result(*this);
270 Вызывает increment()
271 Возвращает result
```

<a id="sym-778176"></a>

## SdfChildrenView::_InnerIterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 274 · function

```
_InnerIterator SdfChildrenView::_InnerIterator::operator --(int)
```

AST · строки 274–278

```
275 Объявляет — _InnerIterator result(*this);
276 Вызывает decrement()
277 Возвращает result
```

<a id="sym-778177"></a>

## SdfChildrenView::_InnerIterator::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 280 · function

```
_InnerIterator SdfChildrenView::_InnerIterator::operator +(const difference_type increment) const
```

AST · строки 280–284

```
281 Объявляет — _InnerIterator result(*this);
282 Вызывает result.advance(increment)
283 Возвращает result
```

<a id="sym-778178"></a>

## SdfChildrenView::_InnerIterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 286 · function

```
_InnerIterator SdfChildrenView::_InnerIterator::operator -(const difference_type decrement) const
```

AST · строки 286–290

```
287 Объявляет — _InnerIterator result(*this);
288 Вызывает result.advance(-decrement)
289 Возвращает result
```

<a id="sym-778179"></a>

## SdfChildrenView::_InnerIterator::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 292 · function

```
_InnerIterator & SdfChildrenView::_InnerIterator::operator +=(const difference_type increment)
```

Границы Ctags · строки 292–295

```
293 Вызывает advance(increment)
294 Возвращает *this
```

<a id="sym-778180"></a>

## SdfChildrenView::_InnerIterator::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 297 · function

```
_InnerIterator & SdfChildrenView::_InnerIterator::operator -=(const difference_type decrement)
```

Границы Ctags · строки 297–300

```
298 Вызывает advance(-decrement)
299 Возвращает *this
```

<a id="sym-778181"></a>

## SdfChildrenView::_InnerIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 302 · function

```
bool SdfChildrenView::_InnerIterator::operator ==(const _InnerIterator & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–304

```
303 Возвращает equal(other)
```

<a id="sym-778182"></a>

## SdfChildrenView::_InnerIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 306 · function

```
bool SdfChildrenView::_InnerIterator::operator !=(const _InnerIterator & other) const
```

AST · строки 306–308

```
307 Возвращает !equal(other)
```

<a id="sym-778183"></a>

## SdfChildrenView::_InnerIterator::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 310 · function

```
bool SdfChildrenView::_InnerIterator::operator <(const _InnerIterator & other) const
```

AST · строки 310–313

```
311 Вызывает TF_DEV_AXIOM(_owner == other._owner)
312 Возвращает _pos < other._pos
```

<a id="sym-778184"></a>

## SdfChildrenView::_InnerIterator::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 315 · function

```
bool SdfChildrenView::_InnerIterator::operator <=(const _InnerIterator & other) const
```

AST · строки 315–318

```
316 Вызывает TF_DEV_AXIOM(_owner == other._owner)
317 Возвращает _pos <= other._pos
```

<a id="sym-778185"></a>

## SdfChildrenView::_InnerIterator::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 320 · function

```
bool SdfChildrenView::_InnerIterator::operator >(const _InnerIterator & other) const
```

AST · строки 320–323

```
321 Вызывает TF_DEV_AXIOM(_owner == other._owner)
322 Возвращает _pos > other._pos
```

<a id="sym-778186"></a>

## SdfChildrenView::_InnerIterator::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 325 · function

```
bool SdfChildrenView::_InnerIterator::operator >=(const _InnerIterator & other) const
```

AST · строки 325–328

```
326 Вызывает TF_DEV_AXIOM(_owner == other._owner)
327 Возвращает _pos >= other._pos
```

<a id="sym-778187"></a>

## SdfChildrenView::_InnerIterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 332 · function

```
reference SdfChildrenView::_InnerIterator::dereference() const
```

Возвращает результат _owner->_Get с аргументами _pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает _owner->_Get(_pos)
```

<a id="sym-778188"></a>

## SdfChildrenView::_InnerIterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 337 · function

```
bool SdfChildrenView::_InnerIterator::equal(const _InnerIterator & other) const
```

Результат определяет оператор == для левого операнда _pos и правого операнда other._pos.

AST · строки 337–340

```
339 Возвращает _pos == other._pos
```

<a id="sym-778189"></a>

## SdfChildrenView::_InnerIterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 342 · function

```
void SdfChildrenView::_InnerIterator::increment()
```

AST · строки 342–344

```
343 Операция — ++_pos
```

<a id="sym-778190"></a>

## SdfChildrenView::_InnerIterator::decrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 346 · function

```
void SdfChildrenView::_InnerIterator::decrement()
```

AST · строки 346–348

```
347 Операция — --_pos
```

<a id="sym-778191"></a>

## SdfChildrenView::_InnerIterator::advance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 350 · function

```
void SdfChildrenView::_InnerIterator::advance(difference_type n)
```

AST · строки 350–352

```
351 Обновляет _pos операцией += с n
```

<a id="sym-778192"></a>

## SdfChildrenView::_InnerIterator::distance_to

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 354 · function

```
difference_type SdfChildrenView::_InnerIterator::distance_to(const _InnerIterator & other) const
```

AST · строки 354–356

```
355 Возвращает other._pos-_pos
```

<a id="sym-778193"></a>

## SdfChildrenView::SdfChildrenView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 370 · function

```
SdfChildrenView::SdfChildrenView()
```

AST · строки 370–372

```
371 Пустое тело функции.
```

<a id="sym-778194"></a>

## SdfChildrenView::SdfChildrenView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 374 · function

```
SdfChildrenView::SdfChildrenView(const SdfLayerHandle & layer,const SdfPath & path,const TfToken & childrenKey,const KeyPolicy & keyPolicy=KeyPolicy ())
```

AST · строки 374–379

```
376 Инициализирует — : _children(layer, path, childrenKey, keyPolicy)
378 Пустое тело функции.
```

<a id="sym-778195"></a>

## SdfChildrenView::SdfChildrenView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 381 · function

```
SdfChildrenView::SdfChildrenView(const SdfLayerHandle & layer,const SdfPath & path,const TfToken & childrenKey,const Predicate & predicate,const KeyPolicy & keyPolicy=KeyPolicy ())
```

AST · строки 381–388

```
384 Инициализирует — : _children(layer, path, childrenKey, keyPolicy), _predicate(predicate)
387 Пустое тело функции.
```

<a id="sym-778196"></a>

## SdfChildrenView::SdfChildrenView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 390 · function

```
SdfChildrenView::SdfChildrenView(const SdfChildrenView & other)
```

AST · строки 390–394

```
390 Инициализирует — : _children(other._children), _predicate(other._predicate)
393 Пустое тело функции.
```

<a id="sym-778197"></a>

## SdfChildrenView::SdfChildrenView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 397 · function

```
SdfChildrenView::SdfChildrenView(const SdfChildrenView<ChildPolicy,Predicate,OtherAdapter> & other)
```

AST · строки 397–402

```
398 Инициализирует — : _children(other._children), _predicate(other._predicate)
401 Пустое тело функции.
```

<a id="sym-778198"></a>

## SdfChildrenView::~SdfChildrenView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 404 · function

```
SdfChildrenView::~SdfChildrenView()
```

AST · строки 404–406

```
405 Пустое тело функции.
```

<a id="sym-778199"></a>

## SdfChildrenView::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 408 · function

```
SdfChildrenView & SdfChildrenView::operator =(const SdfChildrenView & other)
```

Границы Ctags · строки 408–413

```
410 Записывает в _children значение other._children
411 Записывает в _predicate значение other._predicate
412 Возвращает *this
```

<a id="sym-778200"></a>

## SdfChildrenView::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 416 · function

```
const_iterator SdfChildrenView::begin() const
```

AST · строки 416–419

```
417 Объявляет — _InnerIterator i(this,0);
418 Возвращает _Traits::GetIterator(this, i, _GetSize())
```

<a id="sym-778201"></a>

## SdfChildrenView::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 422 · function

```
const_iterator SdfChildrenView::end() const
```

AST · строки 422–425

```
423 Объявляет — _InnerIterator i(this,_GetSize());
424 Возвращает _Traits::GetIterator(this, i, _GetSize())
```

<a id="sym-778202"></a>

## SdfChildrenView::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 429 · function

```
const_reverse_iterator SdfChildrenView::rbegin() const
```

AST · строки 429–431

```
430 Возвращает const_reverse_iterator(end())
```

<a id="sym-778203"></a>

## SdfChildrenView::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 435 · function

```
const_reverse_iterator SdfChildrenView::rend() const
```

AST · строки 435–437

```
436 Возвращает const_reverse_iterator(begin())
```

<a id="sym-778204"></a>

## SdfChildrenView::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 440 · function

```
size_type SdfChildrenView::size() const
```

AST · строки 440–442

```
441 Возвращает std::distance(begin(), end())
```

<a id="sym-778205"></a>

## SdfChildrenView::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 445 · function

```
bool SdfChildrenView::empty() const
```

AST · строки 445–447

```
446 Возвращает begin() == end()
```

<a id="sym-778206"></a>

## SdfChildrenView::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 450 · function

```
value_type SdfChildrenView::operator [](size_type n) const
```

AST · строки 450–454

```
451 Объявляет — const_iterator i = begin();
452 Вызывает std::advance(i, n)
453 Возвращает *i
```

<a id="sym-778207"></a>

## SdfChildrenView::front

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 457 · function

```
value_type SdfChildrenView::front() const
```

AST · строки 457–459

```
458 Возвращает *begin()
```

<a id="sym-778208"></a>

## SdfChildrenView::back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 462 · function

```
value_type SdfChildrenView::back() const
```

AST · строки 462–464

```
463 Возвращает *rbegin()
```

<a id="sym-778209"></a>

## SdfChildrenView::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 467 · function

```
const_iterator SdfChildrenView::find(const key_type & x) const
```

AST · строки 467–477

```
468 Объявляет — _InnerIterator inner(this, _children.Find(x));
469 Объявляет — const_iterator iter = _Traits::GetIterator(this, inner, _GetSize());
476 Возвращает _Traits::GetBase(iter) == inner ? iter : end()
```

<a id="sym-778210"></a>

## SdfChildrenView::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 480 · function

```
const_iterator SdfChildrenView::find(const value_type & x) const
```

AST · строки 480–483

```
481 Объявляет — const_iterator i = find(key(x));
482 Возвращает (i != end() && *i == x) ? i : end()
```

<a id="sym-778211"></a>

## SdfChildrenView::key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 486 · function

```
key_type SdfChildrenView::key(const const_iterator & x) const
```

Возвращает результат key с аргументами *x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–488

```
487 Возвращает key(*x)
```

<a id="sym-778212"></a>

## SdfChildrenView::key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 491 · function

```
key_type SdfChildrenView::key(const value_type & x) const
```

AST · строки 491–493

```
492 Возвращает _children.FindKey(Adapter::Convert(x))
```

<a id="sym-778213"></a>

## SdfChildrenView::values

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 496 · function

```
std::vector<value_type> SdfChildrenView::values() const
```

AST · строки 496–498

```
497 Возвращает std::vector<value_type>(begin(), end())
```

<a id="sym-778214"></a>

## SdfChildrenView::values_as

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 502 · function

```
V SdfChildrenView::values_as() const
```

AST · строки 502–506

```
503 Объявляет — V x;
504 Вызывает std::copy(begin(), end(), std::inserter(x, x.begin()))
505 Возвращает x
```

<a id="sym-778215"></a>

## SdfChildrenView::keys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 509 · function

```
std::vector<key_type> SdfChildrenView::keys() const
```

AST · строки 509–516

```
510 Объявляет — std::vector<key_type> result;
511 Вызывает result.reserve(size())
512 Цикл — for (const_iterator i = begin(), n = end(); i != n; ++i)
513   Вызывает result.push_back(key(i))
515 Возвращает result
```

<a id="sym-778216"></a>

## SdfChildrenView::keys_as

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 520 · function

```
V SdfChildrenView::keys_as() const
```

AST · строки 520–523

```
521 Объявляет — std::vector<key_type> k = keys();
522 Возвращает V(k.begin(), k.end())
```

<a id="sym-778217"></a>

## SdfChildrenView::items_as

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 527 · function

```
Dict SdfChildrenView::items_as() const
```

AST · строки 527–533

```
528 Объявляет — Dict result;
529 Цикл — for (const_iterator i = begin(), n = end(); i != n; ++i)
530   Вызывает result.insert(std::make_pair(key(i), *i))
532 Возвращает result
```

<a id="sym-778218"></a>

## SdfChildrenView::has

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 536 · function

```
bool SdfChildrenView::has(const key_type & x) const
```

AST · строки 536–538

```
537 Возвращает (_children.Find(x) != _GetSize())
```

<a id="sym-778219"></a>

## SdfChildrenView::has

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 542 · function

```
bool SdfChildrenView::has(const value_type & x) const
```

AST · строки 542–544

```
543 Возвращает has(key(Adapter::Convert(x)))
```

<a id="sym-778220"></a>

## SdfChildrenView::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 547 · function

```
size_type SdfChildrenView::count(const key_type & x) const
```

Возвращает результат has с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–549

```
548 Возвращает has(x)
```

<a id="sym-778221"></a>

## SdfChildrenView::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 553 · function

```
value_type SdfChildrenView::get(const key_type & x) const
```

AST · строки 553–559

```
554 Объявляет — size_t index = _children.Find(x);
555 Если (index == _GetSize())
556   Возвращает value_type()
558 Возвращает _Get(index)
```

<a id="sym-778222"></a>

## SdfChildrenView::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 563 · function

```
value_type SdfChildrenView::get(const key_type & x,const value_type & fallback) const
```

AST · строки 563–569

```
564 Объявляет — size_t index = _children.Find(x);
565 Если (index == _GetSize())
566   Возвращает fallback
568 Возвращает _Get(index)
```

<a id="sym-778223"></a>

## SdfChildrenView::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 573 · function

```
value_type SdfChildrenView::operator [](const key_type & x) const
```

Возвращает результат get с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–575

```
574 Возвращает get(x)
```

<a id="sym-778224"></a>

## SdfChildrenView::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 579 · function

```
bool SdfChildrenView::operator ==(const This & other) const
```

Возвращает результат _children.IsEqualTo с аргументами other._children. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–581

```
580 Возвращает _children.IsEqualTo(other._children)
```

<a id="sym-778225"></a>

## SdfChildrenView::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 586 · function

```
bool SdfChildrenView::operator !=(const This & other) const
```

AST · строки 586–588

```
587 Возвращает !_children.IsEqualTo(other._children)
```

<a id="sym-778226"></a>

## SdfChildrenView::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 591 · function

```
bool SdfChildrenView::IsValid() const
```

Возвращает результат _children.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–593

```
592 Возвращает _children.IsValid()
```

<a id="sym-778227"></a>

## SdfChildrenView::GetChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 596 · function

```
ChildrenType & SdfChildrenView::GetChildren()
```

Границы Ctags · строки 596–598

```
597 Возвращает _children
```

<a id="sym-778228"></a>

## SdfChildrenView::GetPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 601 · function

```
const Predicate & SdfChildrenView::GetPredicate() const
```

Границы Ctags · строки 601–603

```
602 Возвращает _predicate
```

<a id="sym-778229"></a>

## SdfChildrenView::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 607 · function

```
value_type SdfChildrenView::_Get(size_type index) const
```

AST · строки 607–609

```
608 Возвращает Adapter::Convert(_children.GetChild(index))
```

<a id="sym-778230"></a>

## SdfChildrenView::_GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 612 · function

```
size_t SdfChildrenView::_GetSize() const
```

Возвращает результат _children.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–614

```
613 Возвращает _children.GetSize()
```

<a id="sym-778231"></a>

## SdfAdaptedChildrenViewCreator::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 632 · function

```
AdaptedView SdfAdaptedChildrenViewCreator::Create(const OriginalView & view)
```

Возвращает результат AdaptedView с аргументами view. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–635

```
634 Возвращает AdaptedView(view)
```

<a id="sym-778232"></a>

## Tf_IteratorInterface::Begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 647 · function

```
IteratorType Tf_IteratorInterface::Begin(Type const & c)
```

Возвращает результат c.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–647

```
647 Возвращает c.begin()
```

<a id="sym-778233"></a>

## Tf_IteratorInterface::End

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 648 · function

```
IteratorType Tf_IteratorInterface::End(Type const & c)
```

Возвращает результат c.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–648

```
648 Возвращает c.end()
```

<a id="sym-778234"></a>

## Tf_IteratorInterface::Begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 654 · function

```
IteratorType Tf_IteratorInterface::Begin(Type const & c)
```

Возвращает результат c.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–654

```
654 Возвращает c.rbegin()
```

<a id="sym-778235"></a>

## Tf_IteratorInterface::End

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/childrenView.h, строка 655 · function

```
IteratorType Tf_IteratorInterface::End(Type const & c)
```

Возвращает результат c.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–655

```
655 Возвращает c.rend()
```

<a id="sym-778236"></a>

## TF_DEFINE_STACKED

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/cleanupEnabler.h, строка 52 · function

```
PXR_NAMESPACE_OPEN_SCOPE TF_DEFINE_STACKED(SdfCleanupEnabler,false,SDF_API)
```

AST с фрагментами · строки 52–62

```
54 Операция — public: SDF_API SdfCleanupEnabler();
58 Объявляет — SDF_API ~SdfCleanupEnabler();
61 Объявляет — SDF_API static bool IsCleanupEnabled();
```

<a id="sym-778237"></a>

## __anon564fca6d0102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/composeTimeSampleSeries.h, строка 17 · function

```
__anon564fca6d0102(double t1, double t2)
```

Лямбда AST · строки 17–19

```
17 Захват лямбды — []
18 Возвращает GfIsClose(t1, t2, 1e-6)
```

<a id="sym-778238"></a>

## SdfComposeTimeSampleSeries

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/composeTimeSampleSeries.h, строка 47 · function

```
void SdfComposeTimeSampleSeries(Iter strongBegin,Iter strongEnd,Iter weakBegin,Iter weakEnd,GetTimeFn const & getTime,GetValueFn const & getValue,ComposeFn const & composeFn,OutputFn const & outputFn,TimesEqualFn const & timesEqual=Sdf_timesEqualDefaultFn)
```

AST · строки 47–134

```
57 Если (weakBegin == weakEnd)
58   Цикл с условием — while (strongBegin != strongEnd)
59     Вызывает outputFn(getValue(strongBegin), getTime(strongBegin))
60     Операция — ++strongBegin
62   Завершает вызов без значения
64 Если (strongBegin == strongEnd)
65   Цикл с условием — while (weakBegin != weakEnd)
66     Вызывает outputFn(getValue(weakBegin), getTime(weakBegin))
67     Операция — ++weakBegin
69   Завершает вызов без значения
72 Объявляет — auto held = [&getTime, &timesEqual](Iter iter, Iter begin, Iter end, double time) { return iter == end || (!timesEqual( getTime(iter), time) && iter != begin) ? std::prev(iter) : iter; };
80 Объявляет — constexpr double inf = std::numeric_limits<double>::infinity();
82 Объявляет — Iter strongIter = strongBegin;
83 Объявляет — Iter weakIter = weakBegin;
85 Цикл с условием — while (strongIter != strongEnd || weakIter != weakEnd)
86   Объявляет — const double strongTime = strongIter == strongEnd ? inf : getTime(strongIter);
88   Объявляет — const double weakTime = weakIter == weakEnd ? inf : getTime(weakIter);
90   Если (strongTime <= weakTime)
91     Если (auto composed = composeFn( getValue(strongIter), getValue(held(weakIter, weakBegin, weakEnd, strongTime))))
95       Вызывает outputFn(std::move(*composed), strongTime)
97     Иначе
98       Вызывает outputFn(getValue(strongIter), strongTime)
101   Иначе
102     Если (auto composed = composeFn( getValue(held(strongIter, strongBegin, strongEnd, weakTime)), getValue(weakIter)))
106       Вызывает outputFn(std::move(*composed), weakTime)
108     Иначе
116   Если (strongIter == strongEnd)
117     Операция — ++weakIter
119   Иначе
119     Если (weakIter == weakEnd)
120       Операция — ++strongIter
122     Иначе
123       Если (timesEqual(strongTime, weakTime))
124         Операция — ++strongIter, ++weakIter
126       Иначе
126         Если (strongTime < weakTime)
127           Операция — ++strongIter
129         Иначе
130           Операция — ++weakIter
```

<a id="sym-778239"></a>

## SdfComposeTimeSampleSeries::__anon564fca6d0202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/composeTimeSampleSeries.h, строка 73 · function

```
SdfComposeTimeSampleSeries::__anon564fca6d0202(Iter iter, Iter begin, Iter end, double time)
```

Лямбда AST · строки 73–78

```
72 Захват лямбды — [&getTime, &timesEqual]
74 Возвращает iter == end || (!timesEqual( getTime(iter), time) && iter != begin) ? std::prev(iter) : iter
```

<a id="sym-778240"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/copyUtils.h, строка 26 · prototype

```
SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778241"></a>

## SdfCopySpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/copyUtils.h, строка 64 · prototype

```
SDF_API bool SdfCopySpec(const SdfLayerHandle & srcLayer,const SdfPath & srcPath,const SdfLayerHandle & dstLayer,const SdfPath & dstPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-778242"></a>

## SdfCopySpecsValueEdit::SdfCopySpecsValueEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/copyUtils.h, строка 113 · function

```
SdfCopySpecsValueEdit::SdfCopySpecsValueEdit(const EditFunction & edit)
```

AST · строки 113–113

```
113 Инициализирует — : _edit(edit)
113 Пустое тело функции.
```

<a id="sym-778243"></a>

## SdfCopySpecsValueEdit::GetEditFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/copyUtils.h, строка 114 · function

```
const EditFunction & SdfCopySpecsValueEdit::GetEditFunction() const
```

Границы Ctags · строки 114–114

```
114 Возвращает _edit
```

<a id="sym-778244"></a>

## SdfCopySpecsValueEdit::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/copyUtils.h, строка 118 · function

```
bool SdfCopySpecsValueEdit::operator ==(const SdfCopySpecsValueEdit & rhs) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–118

```
118 Возвращает false
```

<a id="sym-778245"></a>

## SdfCopySpecsValueEdit::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/copyUtils.h, строка 119 · function

```
bool SdfCopySpecsValueEdit::operator !=(const SdfCopySpecsValueEdit & rhs) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 119–119

```
119 Возвращает true
```

<a id="sym-778246"></a>

## SdfShouldCopyValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/copyUtils.h, строка 157 · prototype

```
SDF_API bool SdfShouldCopyValue(const SdfPath & srcRootPath,const SdfPath & dstRootPath,SdfSpecType specType,const TfToken & field,const SdfLayerHandle & srcLayer,const SdfPath & srcPath,bool fieldInSrc,const SdfLayerHandle & dstLayer,const SdfPath & dstPath,bool fieldInDst,std::optional<VtValue> * valueToCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-778247"></a>

## SdfShouldCopyChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/copyUtils.h, строка 174 · prototype

```
SDF_API bool SdfShouldCopyChildren(const SdfPath & srcRootPath,const SdfPath & dstRootPath,const TfToken & childrenField,const SdfLayerHandle & srcLayer,const SdfPath & srcPath,bool fieldInSrc,const SdfLayerHandle & dstLayer,const SdfPath & dstPath,bool fieldInDst,std::optional<VtValue> * srcChildren,std::optional<VtValue> * dstChildren)
```

Реализация для этой записи пока не установлена.

<a id="sym-778248"></a>

## SdfCopySpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/copyUtils.h, строка 216 · prototype

```
SDF_API bool SdfCopySpec(const SdfLayerHandle & srcLayer,const SdfPath & srcPath,const SdfLayerHandle & dstLayer,const SdfPath & dstPath,const SdfShouldCopyValueFn & shouldCopyValueFn,const SdfShouldCopyChildrenFn & shouldCopyChildrenFn)
```

Реализация для этой записи пока не установлена.

<a id="sym-778249"></a>

## SdfCrateInfo::Section::Section

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/crateInfo.h, строка 32 · prototype

```
SdfCrateInfo::Section::Section()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-778250"></a>

## SdfCrateInfo::Section::Section

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/crateInfo.h, строка 33 · function

```
SdfCrateInfo::Section::Section(std::string const & name,int64_t start,int64_t size)
```

AST · строки 33–34

```
34 Инициализирует — : name(name), start(start), size(size)
34 Пустое тело функции.
```

<a id="sym-778251"></a>

## SdfCrateInfo::Open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/crateInfo.h, строка 50 · prototype

```
SDF_API SdfCrateInfo SdfCrateInfo::Open(std::string const & fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-778252"></a>

## SdfCrateInfo::GetSummaryStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/crateInfo.h, строка 54 · prototype

```
SDF_API SummaryStats SdfCrateInfo::GetSummaryStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778253"></a>

## SdfCrateInfo::GetSections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/crateInfo.h, строка 58 · prototype

```
SDF_API std::vector<Section> SdfCrateInfo::GetSections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778254"></a>

## SdfCrateInfo::GetFileVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/crateInfo.h, строка 62 · prototype

```
SDF_API TfToken SdfCrateInfo::GetFileVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778255"></a>

## SdfCrateInfo::GetSoftwareVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/crateInfo.h, строка 66 · prototype

```
SDF_API TfToken SdfCrateInfo::GetSoftwareVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778256"></a>

## SdfCrateInfo::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/crateInfo.h, строка 69 · function

```
SdfCrateInfo::operator bool() const
```

Границы Ctags · строки 69–69

```
69 Возвращает (bool)_impl
```

<a id="sym-778257"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 23 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(SdfData)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-778258"></a>

## SdfData::SdfData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 35 · function

```
SdfData::SdfData()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-778259"></a>

## SdfData::~SdfData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 37 · prototype

```
SDF_API SdfData::~SdfData()
```

Реализация для этой записи пока не установлена.

<a id="sym-778260"></a>

## SdfData::StreamsData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 42 · prototype

```
SDF_API bool SdfData::StreamsData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778261"></a>

## SdfData::IsDetached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 45 · prototype

```
SDF_API bool SdfData::IsDetached() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778262"></a>

## SdfData::CreateSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 48 · prototype

```
SDF_API void SdfData::CreateSpec(const SdfPath & path,SdfSpecType specType)
```

Реализация для этой записи пока не установлена.

<a id="sym-778263"></a>

## SdfData::HasSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 51 · prototype

```
SDF_API bool SdfData::HasSpec(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778264"></a>

## SdfData::EraseSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 53 · prototype

```
SDF_API void SdfData::EraseSpec(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-778265"></a>

## SdfData::MoveSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 55 · prototype

```
SDF_API void SdfData::MoveSpec(const SdfPath & oldPath,const SdfPath & newPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-778266"></a>

## SdfData::GetSpecType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 58 · prototype

```
SDF_API SdfSpecType SdfData::GetSpecType(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778267"></a>

## SdfData::Has

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 61 · prototype

```
SDF_API bool SdfData::Has(const SdfPath & path,const TfToken & fieldName,SdfAbstractDataValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778268"></a>

## SdfData::Has

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 64 · prototype

```
SDF_API bool SdfData::Has(const SdfPath & path,const TfToken & fieldName,VtValue * value=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778269"></a>

## SdfData::HasSpecAndField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 68 · prototype

```
SDF_API bool SdfData::HasSpecAndField(const SdfPath & path,const TfToken & fieldName,SdfAbstractDataValue * value,SdfSpecType * specType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778270"></a>

## SdfData::HasSpecAndField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 73 · prototype

```
SDF_API bool SdfData::HasSpecAndField(const SdfPath & path,const TfToken & fieldName,VtValue * value,SdfSpecType * specType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778271"></a>

## SdfData::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 77 · prototype

```
SDF_API VtValue SdfData::Get(const SdfPath & path,const TfToken & fieldName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778272"></a>

## SdfData::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 80 · prototype

```
SDF_API void SdfData::Set(const SdfPath & path,const TfToken & fieldName,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778273"></a>

## SdfData::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 83 · prototype

```
SDF_API void SdfData::Set(const SdfPath & path,const TfToken & fieldName,const SdfAbstractDataConstValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778274"></a>

## SdfData::Erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 86 · prototype

```
SDF_API void SdfData::Erase(const SdfPath & path,const TfToken & fieldName)
```

Реализация для этой записи пока не установлена.

<a id="sym-778275"></a>

## SdfData::List

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 89 · prototype

```
SDF_API std::vector<TfToken> SdfData::List(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778276"></a>

## SdfData::ListAllTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 93 · prototype

```
SDF_API std::set<double> SdfData::ListAllTimeSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778277"></a>

## SdfData::ListTimeSamplesForPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 97 · prototype

```
SDF_API std::set<double> SdfData::ListTimeSamplesForPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778278"></a>

## SdfData::GetBracketingTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 101 · prototype

```
SDF_API bool SdfData::GetBracketingTimeSamples(double time,double * tLower,double * tUpper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778279"></a>

## SdfData::GetNumTimeSamplesForPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 105 · prototype

```
SDF_API size_t SdfData::GetNumTimeSamplesForPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778280"></a>

## SdfData::GetBracketingTimeSamplesForPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 109 · prototype

```
SDF_API bool SdfData::GetBracketingTimeSamplesForPath(const SdfPath & path,double time,double * tLower,double * tUpper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778281"></a>

## SdfData::GetPreviousTimeSampleForPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 115 · prototype

```
SDF_API bool SdfData::GetPreviousTimeSampleForPath(const SdfPath & path,double time,double * tPrevious) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778282"></a>

## SdfData::QueryTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 120 · prototype

```
SDF_API bool SdfData::QueryTimeSample(const SdfPath & path,double time,SdfAbstractDataValue * optionalValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778283"></a>

## SdfData::QueryTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 124 · prototype

```
SDF_API bool SdfData::QueryTimeSample(const SdfPath & path,double time,VtValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778284"></a>

## SdfData::SetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 129 · prototype

```
SDF_API void SdfData::SetTimeSample(const SdfPath & path,double time,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778285"></a>

## SdfData::EraseTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 134 · prototype

```
SDF_API void SdfData::EraseTimeSample(const SdfPath & path,double time)
```

Реализация для этой записи пока не установлена.

<a id="sym-778286"></a>

## SdfData::_VisitSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 139 · prototype

```
SDF_API void SdfData::_VisitSpecs(SdfAbstractDataSpecVisitor * visitor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778287"></a>

## SdfData::_GetSpecTypeAndFieldValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 142 · prototype

```
const VtValue * SdfData::_GetSpecTypeAndFieldValue(const SdfPath & path,const TfToken & field,SdfSpecType * specType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778288"></a>

## SdfData::_GetFieldValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 146 · prototype

```
const VtValue * SdfData::_GetFieldValue(const SdfPath & path,const TfToken & field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778289"></a>

## SdfData::_GetMutableFieldValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 149 · prototype

```
VtValue * SdfData::_GetMutableFieldValue(const SdfPath & path,const TfToken & field)
```

Реализация для этой записи пока не установлена.

<a id="sym-778290"></a>

## SdfData::_GetOrCreateFieldValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 152 · prototype

```
VtValue * SdfData::_GetOrCreateFieldValue(const SdfPath & path,const TfToken & field)
```

Реализация для этой записи пока не установлена.

<a id="sym-778291"></a>

## SdfData::_SpecData::_SpecData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/data.h, строка 159 · function

```
SdfData::_SpecData::_SpecData()
```

AST · строки 159–159

```
159 Инициализирует — : specType(SdfSpecTypeUnknown)
159 Пустое тело функции.
```

<a id="sym-778292"></a>

## SdfHandle::SdfHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 53 · function

```
SdfHandle::SdfHandle()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-778293"></a>

## SdfHandle::SdfHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 54 · function

```
SdfHandle::SdfHandle(TfNullPtrType)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-778294"></a>

## SdfHandle::SdfHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 55 · function

```
SdfHandle::SdfHandle(const Sdf_IdentityRefPtr & id)
```

AST · строки 55–55

```
55 Инициализирует — : _spec(id)
55 Пустое тело функции.
```

<a id="sym-778295"></a>

## SdfHandle::SdfHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 56 · function

```
SdfHandle::SdfHandle(const SpecType & spec)
```

AST · строки 56–56

```
56 Инициализирует — : _spec(spec)
56 Пустое тело функции.
```

<a id="sym-778296"></a>

## SdfHandle::SdfHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 59 · function

```
SdfHandle::SdfHandle(const SdfHandle<U> & x)
```

AST · строки 59–59

```
59 Инициализирует — : _spec(x._spec)
59 Пустое тело функции.
```

<a id="sym-778297"></a>

## SdfHandle::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 61 · function

```
This & SdfHandle::operator =(const This & x)
```

Границы Ctags · строки 61–65

```
63 Записывает в const_cast<NonConstSpecType&>(_spec) значение x._spec
64 Возвращает *this
```

<a id="sym-778298"></a>

## SdfHandle::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 68 · function

```
This & SdfHandle::operator =(const SdfHandle<U> & x)
```

Границы Ctags · строки 68–72

```
70 Записывает в const_cast<NonConstSpecType&>(_spec) значение x._spec
71 Возвращает *this
```

<a id="sym-778299"></a>

## SdfHandle::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 76 · function

```
SpecType * SdfHandle::operator ->() const
```

AST · строки 76–84

```
78 Если (ARCH_UNLIKELY(_spec.IsDormant()))
79   Вызывает TF_FATAL_ERROR("Dereferenced an invalid %s", ArchGetDemangled(typeid(SpecType)).c_str())
81   Возвращает 0
83 Возвращает const_cast<SpecType*>(&_spec)
```

<a id="sym-778300"></a>

## SdfHandle::GetSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 86 · function

```
const SpecType & SdfHandle::GetSpec() const
```

Границы Ctags · строки 86–89

```
88 Возвращает _spec
```

<a id="sym-778301"></a>

## SdfHandle::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 91 · function

```
void SdfHandle::Reset()
```

AST · строки 91–94

```
93 Записывает в const_cast<SpecType&>(_spec) значение SpecType()
```

<a id="sym-778302"></a>

## SdfHandle::operator UnspecifiedBoolType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 102 · function

```
SdfHandle::operator UnspecifiedBoolType() const
```

Границы Ctags · строки 102–105

```
104 Возвращает _spec.IsDormant() ? 0 : &This::_spec
```

<a id="sym-778303"></a>

## SdfHandle::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 108 · function

```
bool SdfHandle::operator !() const
```

Возвращает результат _spec.IsDormant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает _spec.IsDormant()
```

<a id="sym-778304"></a>

## SdfHandle::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 115 · function

```
bool SdfHandle::operator ==(const SdfHandle<U> & other) const
```

Результат определяет оператор == для левого операнда _spec и правого операнда other._spec.

AST · строки 115–118

```
117 Возвращает _spec == other._spec
```

<a id="sym-778305"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 121 · function

```
bool operator !=(const SdfHandle & lhs,const SdfHandle & rhs)
```

AST · строки 121–124

```
123 Возвращает !(lhs == rhs)
```

<a id="sym-778306"></a>

## SdfHandle::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 129 · function

```
bool SdfHandle::operator <(const SdfHandle<U> & other) const
```

Результат определяет оператор < для левого операнда _spec и правого операнда other._spec.

AST · строки 129–132

```
131 Возвращает _spec < other._spec
```

<a id="sym-778307"></a>

## operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 135 · function

```
bool operator >(const SdfHandle & lhs,const SdfHandle & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 135–138

```
137 Возвращает rhs < lhs
```

<a id="sym-778308"></a>

## operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 141 · function

```
bool operator <=(const SdfHandle & lhs,const SdfHandle & rhs)
```

AST · строки 141–144

```
143 Возвращает !(rhs < lhs)
```

<a id="sym-778309"></a>

## operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 147 · function

```
bool operator >=(const SdfHandle & lhs,const SdfHandle & rhs)
```

AST · строки 147–150

```
149 Возвращает !(lhs < rhs)
```

<a id="sym-778310"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 153 · function

```
size_t hash_value(const This & x)
```

Возвращает результат hash_value с аргументами x._spec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–155

```
154 Возвращает hash_value(x._spec)
```

<a id="sym-778311"></a>

## get_pointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 159 · function

```
SpecType * get_pointer(const SdfHandle & x)
```

AST · строки 159–162

```
160 Возвращает ARCH_UNLIKELY(x._spec.IsDormant()) ? nullptr : const_cast<SpecType*>(&x._spec)
```

<a id="sym-778312"></a>

## SdfCreateHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 187 · function

```
SdfHandleTo<T>::Handle SdfCreateHandle(T * p)
```

AST с фрагментами · строки 187–190

```
189 Возвращает typename SdfHandleTo<T>::Handle(p ? *p : T())
```

<a id="sym-778313"></a>

## SdfCreateHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 194 · prototype

```
SDF_API SdfHandleTo<SdfLayer>::Handle SdfCreateHandle(SdfLayer * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-778314"></a>

## SdfCreateNonConstHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 198 · function

```
SdfHandleTo<T>::Handle SdfCreateNonConstHandle(T const * p)
```

AST · строки 198–201

```
200 Возвращает SdfCreateHandle(const_cast<T *>(p))
```

<a id="sym-778315"></a>

## Sdf_CastAccess::CastSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 205 · function

```
DST Sdf_CastAccess::CastSpec(const SRC & spec)
```

Возвращает результат DST с аргументами spec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–207

```
206 Возвращает DST(spec)
```

<a id="sym-778316"></a>

## Sdf_CanCastToType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 211 · prototype

```
SDF_API bool Sdf_CanCastToType(const SdfSpec & srcSpec,const std::type_info & destType)
```

Реализация для этой записи пока не установлена.

<a id="sym-778317"></a>

## Sdf_CanCastToTypeCheckSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 215 · prototype

```
SDF_API bool Sdf_CanCastToTypeCheckSchema(const SdfSpec & srcSpec,const std::type_info & destType)
```

Реализация для этой записи пока не установлена.

<a id="sym-778318"></a>

## TfDynamic_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 238 · function

```
SdfHandle<typename DST::SpecType> TfDynamic_cast(const SdfHandle<SRC> & x)
```

AST · строки 238–248

```
240 Операция — typedef typename DST::SpecType Spec;
241 Операция — typedef SdfHandle<Spec> Handle;
243 Если (Sdf_CanCastToType(x.GetSpec(), typeid(Spec)))
244   Возвращает Handle(Sdf_CastAccess::CastSpec<Spec,SRC>(x.GetSpec()))
247 Возвращает Handle()
```

<a id="sym-778319"></a>

## TfSafeDynamic_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 253 · function

```
SdfHandle<typename DST::SpecType> TfSafeDynamic_cast(const SdfHandle<SRC> & x)
```

Возвращает результат TfDynamic_cast с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает TfDynamic_cast(x)
```

<a id="sym-778320"></a>

## TfStatic_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 265 · function

```
SdfHandle<typename DST::SpecType> TfStatic_cast(const SdfHandle<SRC> & x)
```

AST · строки 265–273

```
267 Операция — typedef typename DST::SpecType Spec;
268 Операция — typedef SdfHandle<Spec> Handle;
269 Операция — static_assert(Sdf_SpecTypesAreDirectlyRelated<Spec, SRC>::value, "Spec and SRC must be directly related.");
272 Возвращает Handle(Sdf_CastAccess::CastSpec<Spec,SRC>(x.GetSpec()))
```

<a id="sym-778321"></a>

## TfConst_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 278 · function

```
SdfHandle<typename T::SpecType> TfConst_cast(const SdfHandle<const typename T::SpecType> & x)
```

AST · строки 278–281

```
280 Возвращает TfStatic_cast<T>(x)
```

<a id="sym-778322"></a>

## SdfSpecDynamic_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 290 · function

```
SdfHandle<typename DST::SpecType> SdfSpecDynamic_cast(const SdfHandle<SRC> & x)
```

AST · строки 290–300

```
292 Операция — typedef typename DST::SpecType Spec;
293 Операция — typedef SdfHandle<Spec> Handle;
295 Если (Sdf_CanCastToTypeCheckSchema(x.GetSpec(), typeid(Spec)))
296   Возвращает Handle(Sdf_CastAccess::CastSpec<Spec,SRC>(x.GetSpec()))
299 Возвращает Handle()
```

<a id="sym-778323"></a>

## SdfSpecStatic_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 308 · function

```
SdfHandle<typename DST::SpecType> SdfSpecStatic_cast(const SdfHandle<SRC> & x)
```

AST · строки 308–313

```
310 Операция — typedef typename DST::SpecType Spec;
311 Операция — typedef SdfHandle<Spec> Handle;
312 Возвращает Handle(Sdf_CastAccess::CastSpec<Spec,SRC>(x.GetSpec()))
```

<a id="sym-778324"></a>

## SdfSpecStatic_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/declareHandles.h, строка 319 · function

```
DST_SPEC SdfSpecStatic_cast(const SRC_SPEC & x)
```

AST · строки 319–322

```
321 Возвращает Sdf_CastAccess::CastSpec<DST_SPEC,SRC_SPEC>(x)
```

<a id="sym-778325"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 33 · prototype

```
SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778326"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 34 · prototype

```
SDF_DECLARE_HANDLES(SdfSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778327"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 35 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(SdfAbstractData)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-778328"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 36 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(SdfFileFormat)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-778329"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 41 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdfFileFormatTokens,SDF_API,SDF_FILE_FORMAT_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-778330"></a>

## SdfFileFormat::SdfFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 52 · prototype

```
SdfFileFormat::SdfFileFormat(const SdfFileFormat &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-778331"></a>

## SdfFileFormat::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 53 · prototype

```
SdfFileFormat & SdfFileFormat::operator =(const SdfFileFormat &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-778332"></a>

## SdfFileFormat::GetSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 56 · prototype

```
SDF_API const SdfSchemaBase & SdfFileFormat::GetSchema() const
```

Комментарий исходника

```
Returns the schema for this format.
```

<a id="sym-778333"></a>

## SdfFileFormat::GetFormatId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 59 · prototype

```
SDF_API const TfToken & SdfFileFormat::GetFormatId() const
```

Комментарий исходника

```
Returns the format identifier.
```

<a id="sym-778334"></a>

## SdfFileFormat::GetTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 62 · prototype

```
SDF_API const TfToken & SdfFileFormat::GetTarget() const
```

Комментарий исходника

```
Returns the target for this file format.
```

<a id="sym-778335"></a>

## SdfFileFormat::GetFileCookie

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 65 · prototype

```
SDF_API const std::string & SdfFileFormat::GetFileCookie() const
```

Комментарий исходника

```
Returns the cookie to be used when writing files with this format.
```

<a id="sym-778336"></a>

## SdfFileFormat::GetVersionString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 68 · prototype

```
SDF_API const TfToken & SdfFileFormat::GetVersionString() const
```

Комментарий исходника

```
Returns the current version of this file format.
```

<a id="sym-778337"></a>

## SdfFileFormat::IsPrimaryFormatForExtensions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 72 · prototype

```
SDF_API bool SdfFileFormat::IsPrimaryFormatForExtensions() const
```

Комментарий исходника

```
Returns true if this file format is the primary format for the
extensions it handles.
```

<a id="sym-778338"></a>

## SdfFileFormat::GetFileExtensions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 75 · prototype

```
SDF_API const std::vector<std::string> & SdfFileFormat::GetFileExtensions() const
```

Комментарий исходника

```
Returns a list of extensions that this format supports.
```

<a id="sym-778339"></a>

## SdfFileFormat::GetPrimaryFileExtension

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 79 · prototype

```
SDF_API const std::string & SdfFileFormat::GetPrimaryFileExtension() const
```

Комментарий исходника

```
Returns the primary file extension for this format. This is the
extension that is reported for layers using this file format.
```

<a id="sym-778340"></a>

## SdfFileFormat::IsSupportedExtension

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 83 · prototype

```
SDF_API bool SdfFileFormat::IsSupportedExtension(const std::string & extension) const
```

Комментарий исходника

```
Returns true if \p extension matches one of the extensions returned by
GetFileExtensions.
```

<a id="sym-778341"></a>

## SdfFileFormat::IsPackage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 88 · prototype

```
SDF_API bool SdfFileFormat::IsPackage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778342"></a>

## SdfFileFormat::GetPackageRootLayerPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 97 · prototype

```
SDF_API std::string SdfFileFormat::GetPackageRootLayerPath(const std::string & resolvedPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778343"></a>

## SdfFileFormat::GetDefaultFileFormatArguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 108 · prototype

```
SDF_API FileFormatArguments SdfFileFormat::GetDefaultFileFormatArguments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778344"></a>

## SdfFileFormat::InitData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 116 · prototype

```
SDF_API SdfAbstractDataRefPtr SdfFileFormat::InitData(const FileFormatArguments & args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778345"></a>

## SdfFileFormat::InitDetachedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 121 · prototype

```
SDF_API SdfAbstractDataRefPtr SdfFileFormat::InitDetachedData(const FileFormatArguments & args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778346"></a>

## SdfFileFormat::NewLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 126 · prototype

```
SDF_API SdfLayerRefPtr SdfFileFormat::NewLayer(const SdfFileFormatConstPtr & fileFormat,const std::string & identifier,const std::string & realPath,const ArAssetInfo & assetInfo,const FileFormatArguments & args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778347"></a>

## SdfFileFormat::ShouldSkipAnonymousReload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 134 · prototype

```
SDF_API bool SdfFileFormat::ShouldSkipAnonymousReload() const
```

Комментарий исходника

```
Return true if this file format prefers to skip reloading anonymous
layers.
```

<a id="sym-778348"></a>

## SdfFileFormat::ShouldReadAnonymousLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 148 · prototype

```
SDF_API bool SdfFileFormat::ShouldReadAnonymousLayers() const
```

Комментарий исходника

```
Returns true if anonymous layer identifiers should be passed to Read
when a layer is opened or reloaded.

Anonymous layers will not have an asset backing and thus for most
file formats there is nothing that can be read for an anonymous layer.
However, there are file formats that use Read to generate dynamic layer
content without reading any data from the resolved asset associated with
the layer's identifier.

For these types of file formats it is useful to be able to open
anonymous layers and allow Read to populate them to avoid requiring a
placeholder asset to exist just so Read can populate the layer.
```

<a id="sym-778349"></a>

## SdfFileFormat::CanRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 152 · prototype

```
SDF_API bool SdfFileFormat::CanRead(const std::string & file) const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778350"></a>

## SdfFileFormat::Read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 166 · prototype

```
SDF_API bool SdfFileFormat::Read(SdfLayer * layer,const std::string & resolvedPath,bool metadataOnly) const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778351"></a>

## SdfFileFormat::ReadDetached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 184 · prototype

```
SDF_API bool SdfFileFormat::ReadDetached(SdfLayer * layer,const std::string & resolvedPath,bool metadataOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778352"></a>

## SdfFileFormat::WriteToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 202 · prototype

```
SDF_API bool SdfFileFormat::WriteToFile(const SdfLayer & layer,const std::string & filePath,const std::string & comment=std::string (),const FileFormatArguments & args=FileFormatArguments ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778353"></a>

## SdfFileFormat::SaveToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 221 · prototype

```
SDF_API bool SdfFileFormat::SaveToFile(const SdfLayer & layer,const std::string & filePath,const std::string & comment=std::string (),const FileFormatArguments & args=FileFormatArguments ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778354"></a>

## SdfFileFormat::ReadFromString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 231 · prototype

```
SDF_API bool SdfFileFormat::ReadFromString(SdfLayer * layer,const std::string & str) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778355"></a>

## SdfFileFormat::WriteToStream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 237 · prototype

```
SDF_API bool SdfFileFormat::WriteToStream(const SdfSpecHandle & spec,std::ostream & out,size_t indent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778356"></a>

## SdfFileFormat::WriteToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 246 · prototype

```
SDF_API bool SdfFileFormat::WriteToString(const SdfLayer & layer,std::string * str,const std::string & comment=std::string ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778357"></a>

## SdfFileFormat::GetExternalAssetDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 264 · prototype

```
SDF_API std::set<std::string> SdfFileFormat::GetExternalAssetDependencies(const SdfLayer & layer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778358"></a>

## SdfFileFormat::SupportsReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 271 · prototype

```
SDF_API bool SdfFileFormat::SupportsReading() const
```

Комментарий исходника

```
Returns true if this file format supports reading.
This is a convenience method for invoking \ref FormatSupportsReading
with this format's extension and target
```

<a id="sym-778359"></a>

## SdfFileFormat::SupportsWriting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 276 · prototype

```
SDF_API bool SdfFileFormat::SupportsWriting() const
```

Комментарий исходника

```
Returns true if this file format supports writing.
This is a convenience method for invoking \ref FormatSupportsWriting
with this format's extension and target
```

<a id="sym-778360"></a>

## SdfFileFormat::SupportsEditing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 281 · prototype

```
SDF_API bool SdfFileFormat::SupportsEditing() const
```

Комментарий исходника

```
Returns true if this file format supports editing.
This is a convenience method for invoking \ref FormatSupportsEditing
with this format's extension and target
```

<a id="sym-778361"></a>

## SdfFileFormat::GetFileExtension

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 285 · prototype

```
SDF_API std::string SdfFileFormat::GetFileExtension(const std::string & s)
```

Комментарий исходника

```
Returns the file extension for path or file name \p s, without the
leading dot character.
```

<a id="sym-778362"></a>

## SdfFileFormat::FindAllFileFormatExtensions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 289 · prototype

```
SDF_API std::set<std::string> SdfFileFormat::FindAllFileFormatExtensions()
```

Комментарий исходника

```
Returns a set containing the extension(s) corresponding to
all registered file formats.
```

<a id="sym-778363"></a>

## SdfFileFormat::FindAllDerivedFileFormatExtensions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 295 · prototype

```
SDF_API std::set<std::string> SdfFileFormat::FindAllDerivedFileFormatExtensions(const TfType & baseType)
```

Комментарий исходника

```
Returns a set containing the extension(s) corresponding to
all registered file formats that derive from \p baseType.

\p baseType must derive from SdfFileFormat.
```

<a id="sym-778364"></a>

## SdfFileFormat::FormatSupportsReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 306 · prototype

```
SDF_API bool SdfFileFormat::FormatSupportsReading(const std::string & extension,const std::string & target=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778365"></a>

## SdfFileFormat::FormatSupportsWriting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 318 · prototype

```
SDF_API bool SdfFileFormat::FormatSupportsWriting(const std::string & extension,const std::string & target=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778366"></a>

## SdfFileFormat::FormatSupportsEditing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 330 · prototype

```
SDF_API bool SdfFileFormat::FormatSupportsEditing(const std::string & extension,const std::string & target=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778367"></a>

## SdfFileFormat::FindById

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 338 · prototype

```
SDF_API SdfFileFormatConstPtr SdfFileFormat::FindById(const TfToken & formatId)
```

Реализация для этой записи пока не установлена.

<a id="sym-778368"></a>

## SdfFileFormat::FindByExtension

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 351 · prototype

```
SDF_API SdfFileFormatConstPtr SdfFileFormat::FindByExtension(const std::string & path,const std::string & target=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778369"></a>

## SdfFileFormat::FindByExtension

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 362 · prototype

```
SDF_API SdfFileFormatConstPtr SdfFileFormat::FindByExtension(const std::string & path,const FileFormatArguments & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-778370"></a>

## SdfFileFormat::SdfFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 368 · prototype

```
SDF_API SdfFileFormat::SdfFileFormat(const TfToken & formatId,const TfToken & versionString,const TfToken & target,const std::string & extension)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-778371"></a>

## SdfFileFormat::SdfFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 376 · prototype

```
SDF_API SdfFileFormat::SdfFileFormat(const TfToken & formatId,const TfToken & versionString,const TfToken & target,const std::string & extension,const SdfSchemaBase & schema)
```

Комментарий исходника

```
Constructor.
\p schema must remain valid for the lifetime of this file format.
```

<a id="sym-778372"></a>

## SdfFileFormat::SdfFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 384 · prototype

```
SdfFileFormat::SdfFileFormat(const TfToken & formatId,const TfToken & versionString,const TfToken & target,const std::string & extension,const SdfSchemaBase && schema)
```

Явное объявление · строки 384–384

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-778373"></a>

## SdfFileFormat::SdfFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 392 · prototype

```
SDF_API SdfFileFormat::SdfFileFormat(const TfToken & formatId,const TfToken & versionString,const TfToken & target,const std::vector<std::string> & extensions)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-778374"></a>

## SdfFileFormat::SdfFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 400 · prototype

```
SDF_API SdfFileFormat::SdfFileFormat(const TfToken & formatId,const TfToken & versionString,const TfToken & target,const std::vector<std::string> & extensions,const SdfSchemaBase & schema)
```

Комментарий исходника

```
Constructor.
\p schema must remain valid for the lifetime of this file format.
```

<a id="sym-778375"></a>

## SdfFileFormat::SdfFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 408 · prototype

```
SdfFileFormat::SdfFileFormat(const TfToken & formatId,const TfToken & versionString,const TfToken & target,const std::vector<std::string> & extensions,const SdfSchemaBase && schema)
```

Явное объявление · строки 408–408

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-778376"></a>

## SdfFileFormat::~SdfFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 416 · prototype

```
SDF_API SdfFileFormat::~SdfFileFormat()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-778377"></a>

## SdfFileFormat::_SetLayerData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 429 · prototype

```
SDF_API void SdfFileFormat::_SetLayerData(SdfLayer * layer,SdfAbstractDataRefPtr & data)
```

Реализация для этой записи пока не установлена.

<a id="sym-778378"></a>

## SdfFileFormat::_SetLayerData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 437 · prototype

```
SDF_API void SdfFileFormat::_SetLayerData(SdfLayer * layer,SdfAbstractDataRefPtr & data,SdfLayerHints hints)
```

Реализация для этой записи пока не установлена.

<a id="sym-778379"></a>

## SdfFileFormat::_GetLayerData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 443 · prototype

```
SDF_API SdfAbstractDataConstPtr SdfFileFormat::_GetLayerData(const SdfLayer & layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-778380"></a>

## SdfFileFormat::_ReadAndCopyLayerDataToMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 460 · prototype

```
SDF_API bool SdfFileFormat::_ReadAndCopyLayerDataToMemory(SdfLayer * layer,const std::string & resolvedPath,bool metadataOnly,bool * didCopyData=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778381"></a>

## SdfFileFormat::_InstantiateNewLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 468 · prototype

```
SDF_API SdfLayer * SdfFileFormat::_InstantiateNewLayer(const SdfFileFormatConstPtr & fileFormat,const std::string & identifier,const std::string & realPath,const ArAssetInfo & assetInfo,const FileFormatArguments & args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778382"></a>

## SdfFileFormat::_ShouldSkipAnonymousReload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 478 · prototype

```
SDF_API bool SdfFileFormat::_ShouldSkipAnonymousReload() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778383"></a>

## SdfFileFormat::_ShouldReadAnonymousLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 485 · prototype

```
SDF_API bool SdfFileFormat::_ShouldReadAnonymousLayers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778384"></a>

## SdfFileFormat::_InitDetachedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 494 · prototype

```
SDF_API SdfAbstractDataRefPtr SdfFileFormat::_InitDetachedData(const FileFormatArguments & args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778385"></a>

## SdfFileFormat::_ReadDetached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 509 · prototype

```
SDF_API bool SdfFileFormat::_ReadDetached(SdfLayer * layer,const std::string & resolvedPath,bool metadataOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778386"></a>

## Sdf_FileFormatFactoryBase::~Sdf_FileFormatFactoryBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 527 · prototype

```
SDF_API Sdf_FileFormatFactoryBase::~Sdf_FileFormatFactoryBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-778387"></a>

## Sdf_FileFormatFactoryBase::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 528 · prototype

```
SdfFileFormatRefPtr Sdf_FileFormatFactoryBase::New() const
```

Явное объявление · строки 528–528

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778388"></a>

## Sdf_FileFormatFactory::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 535 · function

```
SdfFileFormatRefPtr Sdf_FileFormatFactory::New() const
```

Возвращает результат TfCreateRefPtr с аргументами new T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–538

```
537 Возвращает TfCreateRefPtr(new T)
```

<a id="sym-778389"></a>

## SdfDefineFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 568 · function

```
void SdfDefineFileFormat()
```

AST · строки 568–572

```
570 Вызывает TfType::Define<FileFormat, TfType::Bases<BaseFormats...>>() .template SetFactory<Sdf_FileFormatFactory<FileFormat>>()
```

<a id="sym-778390"></a>

## SdfDefineAbstractFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileFormat.h, строка 603 · function

```
void SdfDefineAbstractFileFormat()
```

AST · строки 603–606

```
605 Вызывает TfType::Define<FileFormat, TfType::Bases<BaseFormats...>>()
```

<a id="sym-778391"></a>

## SdfFileVersion::SdfFileVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileVersion.h, строка 26 · function

```
SdfFileVersion::SdfFileVersion()
```

AST · строки 26–27

```
27 Инициализирует — : SdfFileVersion(0,0,0)
27 Пустое тело функции.
```

<a id="sym-778392"></a>

## SdfFileVersion::SdfFileVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileVersion.h, строка 29 · function

```
SdfFileVersion::SdfFileVersion(uint8_t majver,uint8_t minver,uint8_t patchver)
```

AST · строки 29–30

```
30 Инициализирует — : majver(majver), minver(minver), patchver(patchver)
30 Пустое тело функции.
```

<a id="sym-778393"></a>

## SdfFileVersion::SdfFileVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileVersion.h, строка 34 · function

```
SdfFileVersion::SdfFileVersion(const uint8_t version[])
```

AST · строки 34–35

```
35 Инициализирует — : SdfFileVersion(version[0], version[1], version[2])
35 Пустое тело функции.
```

<a id="sym-778394"></a>

## SdfFileVersion::FromString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileVersion.h, строка 39 · prototype

```
SDF_API SdfFileVersion SdfFileVersion::FromString(char const * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-778395"></a>

## SdfFileVersion::FromString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileVersion.h, строка 42 · function

```
SdfFileVersion SdfFileVersion::FromString(std::string str)
```

AST · строки 42–44

```
43 Возвращает FromString(str.c_str())
```

<a id="sym-778396"></a>

## SdfFileVersion::AsInt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileVersion.h, строка 49 · function

```
uint32_t SdfFileVersion::AsInt() const
```

AST · строки 49–53

```
50 Возвращает static_cast<uint32_t>(majver) << 16 | static_cast<uint32_t>(minver) << 8 | static_cast<uint32_t>(patchver)
```

<a id="sym-778397"></a>

## SdfFileVersion::AsString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileVersion.h, строка 58 · prototype

```
SDF_API std::string SdfFileVersion::AsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778398"></a>

## SdfFileVersion::AsFullString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileVersion.h, строка 63 · prototype

```
SDF_API std::string SdfFileVersion::AsFullString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778399"></a>

## SdfFileVersion::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileVersion.h, строка 66 · function

```
bool SdfFileVersion::IsValid() const
```

AST · строки 66–66

```
66 Возвращает AsInt() != 0
```

<a id="sym-778400"></a>

## SdfFileVersion::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileVersion.h, строка 68 · function

```
SdfFileVersion::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 68–70

```
69 Возвращает IsValid()
```

<a id="sym-778401"></a>

## SdfFileVersion::CanRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileVersion.h, строка 76 · function

```
bool SdfFileVersion::CanRead(SdfFileVersion const & fileVer) const
```

AST · строки 76–78

```
77 Возвращает fileVer.majver == majver && fileVer.minver <= minver
```

<a id="sym-778402"></a>

## SdfFileVersion::CanWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/fileVersion.h, строка 83 · function

```
bool SdfFileVersion::CanWrite(SdfFileVersion const & fileVer) const
```

AST · строки 83–87

```
84 Возвращает fileVer.majver == majver && (fileVer.minver < minver || (fileVer.minver == minver && fileVer.patchver <= patchver))
```

<a id="sym-778403"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 22 · prototype

```
SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778404"></a>

## Sdf_Identity::Sdf_Identity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 31 · prototype

```
Sdf_Identity::Sdf_Identity(Sdf_Identity const &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-778405"></a>

## Sdf_Identity::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 32 · prototype

```
Sdf_Identity & Sdf_Identity::operator =(Sdf_Identity const &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-778406"></a>

## Sdf_Identity::GetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 36 · prototype

```
SDF_API const SdfLayerHandle & Sdf_Identity::GetLayer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778407"></a>

## Sdf_Identity::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 39 · function

```
const SdfPath & Sdf_Identity::GetPath() const
```

Границы Ctags · строки 39–41

```
40 Возвращает _path
```

<a id="sym-778408"></a>

## Sdf_Identity::Sdf_Identity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 51 · function

```
Sdf_Identity::Sdf_Identity(Sdf_IdRegistryImpl * regImpl,const SdfPath & path)
```

AST · строки 51–52

```
52 Инициализирует — : _refCount(0), _path(path), _regImpl(regImpl)
52 Пустое тело функции.
```

<a id="sym-778409"></a>

## Sdf_Identity::_UnregisterOrDelete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 55 · prototype

```
SDF_API void Sdf_Identity::_UnregisterOrDelete(Sdf_IdRegistryImpl * reg,Sdf_Identity * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-778410"></a>

## Sdf_Identity::_Forget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 57 · prototype

```
void Sdf_Identity::_Forget()
```

Реализация для этой записи пока не установлена.

<a id="sym-778411"></a>

## TfDelegatedCountIncrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 65 · function

```
void TfDelegatedCountIncrement(PXR_NS::Sdf_Identity * p)
```

AST · строки 65–67

```
66 Операция — ++p->_refCount
```

<a id="sym-778412"></a>

## TfDelegatedCountDecrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 68 · function

```
void TfDelegatedCountDecrement(PXR_NS::Sdf_Identity * p)
```

AST · строки 68–79

```
73 Объявляет — Sdf_Identity *self = p;
74 Объявляет — Sdf_IdRegistryImpl *reg = p->_regImpl;
75 Если (--p->_refCount == 0)
77   Вызывает Sdf_Identity::_UnregisterOrDelete(reg, self)
```

<a id="sym-778413"></a>

## Sdf_IdentityRegistry::Sdf_IdentityRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 82 · prototype

```
Sdf_IdentityRegistry::Sdf_IdentityRegistry(const Sdf_IdentityRegistry &)
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-778414"></a>

## Sdf_IdentityRegistry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 83 · prototype

```
Sdf_IdentityRegistry & Sdf_IdentityRegistry::operator =(const Sdf_IdentityRegistry &)
```

Явное объявление · строки 83–83

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-778415"></a>

## Sdf_IdentityRegistry::Sdf_IdentityRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 85 · prototype

```
Sdf_IdentityRegistry::Sdf_IdentityRegistry(const SdfLayerHandle & layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-778416"></a>

## Sdf_IdentityRegistry::~Sdf_IdentityRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 86 · prototype

```
Sdf_IdentityRegistry::~Sdf_IdentityRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-778417"></a>

## Sdf_IdentityRegistry::GetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 89 · function

```
const SdfLayerHandle & Sdf_IdentityRegistry::GetLayer() const
```

Границы Ctags · строки 89–91

```
90 Возвращает _layer
```

<a id="sym-778418"></a>

## Sdf_IdentityRegistry::Identify

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 97 · prototype

```
Sdf_IdentityRefPtr Sdf_IdentityRegistry::Identify(const SdfPath & path)
```

Комментарий исходника

```
Return the identity associated with \a path, issuing a new
one if necessary. The registry will track the identity
and update it if the logical object it represents moves
in namespace.
```

<a id="sym-778419"></a>

## Sdf_IdentityRegistry::MoveIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 100 · prototype

```
void Sdf_IdentityRegistry::MoveIdentity(const SdfPath & oldPath,const SdfPath & newPath)
```

Комментарий исходника

```
Update identity in response to a namespace edit.
```

<a id="sym-778420"></a>

## Sdf_IdentityRegistry::_UnregisterOrDelete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/identity.h, строка 110 · prototype

```
SDF_API void Sdf_IdentityRegistry::_UnregisterOrDelete()
```

Реализация для этой записи пока не установлена.

<a id="sym-778421"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 41 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_PTRS(SdfFileFormat)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-778422"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 42 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(SdfLayerStateDelegateBase)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-778423"></a>

## SdfLayer::~SdfLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 88 · prototype

```
SDF_API SdfLayer::~SdfLayer()
```

Реализация для этой записи пока не установлена.

<a id="sym-778424"></a>

## SdfLayer::SdfLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 91 · prototype

```
SdfLayer::SdfLayer(const SdfLayer &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-778425"></a>

## SdfLayer::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 92 · prototype

```
SdfLayer & SdfLayer::operator =(const SdfLayer &)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-778426"></a>

## SdfLayer::GetSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 100 · prototype

```
SDF_API const SdfSchemaBase & SdfLayer::GetSchema() const
```

Комментарий исходника

```
Returns the schema this layer adheres to. This schema provides details
about the scene description that may be authored in this layer.
```

<a id="sym-778427"></a>

## SdfLayer::GetFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 103 · prototype

```
SDF_API const SdfFileFormatConstPtr & SdfLayer::GetFileFormat() const
```

Комментарий исходника

```
Returns the file format used by this layer.
```

<a id="sym-778428"></a>

## SdfLayer::GetFileFormatArguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 111 · prototype

```
SDF_API const FileFormatArguments & SdfLayer::GetFileFormatArguments() const
```

Комментарий исходника

```
Returns the file format-specific arguments used during the construction
of this layer.
```

<a id="sym-778429"></a>

## SdfLayer::CreateNew

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 119 · prototype

```
SDF_API SdfLayerRefPtr SdfLayer::CreateNew(const std::string & identifier,const FileFormatArguments & args=FileFormatArguments ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778430"></a>

## SdfLayer::CreateNew

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 130 · prototype

```
SDF_API SdfLayerRefPtr SdfLayer::CreateNew(const SdfFileFormatConstPtr & fileFormat,const std::string & identifier,const FileFormatArguments & args=FileFormatArguments ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778431"></a>

## SdfLayer::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 144 · prototype

```
SDF_API SdfLayerRefPtr SdfLayer::New(const SdfFileFormatConstPtr & fileFormat,const std::string & identifier,const FileFormatArguments & args=FileFormatArguments ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778432"></a>

## SdfLayer::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 156 · prototype

```
SDF_API SdfLayerHandle SdfLayer::Find(const std::string & identifier,const FileFormatArguments & args=FileFormatArguments ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778433"></a>

## SdfLayer::FindRelativeToLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 171 · prototype

```
SDF_API SdfLayerHandle SdfLayer::FindRelativeToLayer(const SdfLayerHandle & anchor,const std::string & identifier,const FileFormatArguments & args=FileFormatArguments ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778434"></a>

## SdfLayer::FindOrOpen

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 183 · prototype

```
SDF_API SdfLayerRefPtr SdfLayer::FindOrOpen(const std::string & identifier,const FileFormatArguments & args=FileFormatArguments ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778435"></a>

## SdfLayer::FindOrOpenRelativeToLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 198 · prototype

```
SDF_API SdfLayerRefPtr SdfLayer::FindOrOpenRelativeToLayer(const SdfLayerHandle & anchor,const std::string & identifier,const FileFormatArguments & args=FileFormatArguments ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778436"></a>

## SdfLayer::OpenAsAnonymous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 217 · prototype

```
SDF_API SdfLayerRefPtr SdfLayer::OpenAsAnonymous(const std::string & layerPath,bool metadataOnly=false,const std::string & tag=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778437"></a>

## SdfLayer::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 224 · prototype

```
SDF_API SdfDataRefPtr SdfLayer::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778438"></a>

## SdfLayer::GetHints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 230 · prototype

```
SDF_API SdfLayerHints SdfLayer::GetHints() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778439"></a>

## SdfLayer::GetLoadedLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 234 · prototype

```
SDF_API SdfLayerHandleSet SdfLayer::GetLoadedLayers()
```

Реализация для этой записи пока не установлена.

<a id="sym-778440"></a>

## SdfLayer::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 238 · prototype

```
SDF_API bool SdfLayer::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778441"></a>

## SdfLayer::StreamsData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 248 · prototype

```
SDF_API bool SdfLayer::StreamsData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778442"></a>

## SdfLayer::IsDetached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 256 · prototype

```
SDF_API bool SdfLayer::IsDetached() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778443"></a>

## SdfLayer::TransferContent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 261 · prototype

```
SDF_API void SdfLayer::TransferContent(const SdfLayerHandle & layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-778444"></a>

## SdfLayer::CreateAnonymous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 278 · prototype

```
SDF_API SdfLayerRefPtr SdfLayer::CreateAnonymous(const std::string & tag=std::string (),const FileFormatArguments & args=FileFormatArguments ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778445"></a>

## SdfLayer::CreateAnonymous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 284 · prototype

```
SDF_API SdfLayerRefPtr SdfLayer::CreateAnonymous(const std::string & tag,const SdfFileFormatConstPtr & format,const FileFormatArguments & args=FileFormatArguments ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778446"></a>

## SdfLayer::IsAnonymous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 290 · prototype

```
SDF_API bool SdfLayer::IsAnonymous() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778447"></a>

## SdfLayer::IsAnonymousLayerIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 295 · prototype

```
SDF_API bool SdfLayer::IsAnonymousLayerIdentifier(const std::string & identifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-778448"></a>

## SdfLayer::GetDisplayNameFromIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 300 · prototype

```
SDF_API std::string SdfLayer::GetDisplayNameFromIdentifier(const std::string & identifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-778449"></a>

## SdfLayer::Save

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 312 · prototype

```
SDF_API bool SdfLayer::Save(bool force=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778450"></a>

## SdfLayer::Export

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 327 · prototype

```
SDF_API bool SdfLayer::Export(const std::string & filename,const std::string & comment=std::string (),const FileFormatArguments & args=FileFormatArguments ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778451"></a>

## SdfLayer::ExportToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 336 · prototype

```
SDF_API bool SdfLayer::ExportToString(std::string * result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778452"></a>

## SdfLayer::ImportFromString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 342 · prototype

```
SDF_API bool SdfLayer::ImportFromString(const std::string & string)
```

Реализация для этой записи пока не установлена.

<a id="sym-778453"></a>

## SdfLayer::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 352 · prototype

```
SDF_API void SdfLayer::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-778454"></a>

## SdfLayer::Reload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 376 · prototype

```
SDF_API bool SdfLayer::Reload(bool force=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-778455"></a>

## SdfLayer::ReloadLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 385 · prototype

```
SDF_API bool SdfLayer::ReloadLayers(const std::set<SdfLayerHandle> & layers,bool force=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-778456"></a>

## SdfLayer::Import

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 394 · prototype

```
SDF_API bool SdfLayer::Import(const std::string & layerPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-778457"></a>

## SdfLayer::GetExternalReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 403 · prototype

```
SDF_API std::set<std::string> SdfLayer::GetExternalReferences() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778458"></a>

## SdfLayer::UpdateExternalReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 408 · prototype

```
SDF_API bool SdfLayer::UpdateExternalReference(const std::string & oldAssetPath,const std::string & newAssetPath=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778459"></a>

## SdfLayer::GetCompositionAssetDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 420 · prototype

```
SDF_API std::set<std::string> SdfLayer::GetCompositionAssetDependencies() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778460"></a>

## SdfLayer::UpdateCompositionAssetDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 432 · prototype

```
SDF_API bool SdfLayer::UpdateCompositionAssetDependency(const std::string & oldAssetPath,const std::string & newAssetPath=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778461"></a>

## SdfLayer::GetExternalAssetDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 445 · prototype

```
SDF_API std::set<std::string> SdfLayer::GetExternalAssetDependencies() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778462"></a>

## SdfLayer::SplitIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 470 · prototype

```
SDF_API bool SdfLayer::SplitIdentifier(const std::string & identifier,std::string * layerPath,FileFormatArguments * arguments)
```

Реализация для этой записи пока не установлена.

<a id="sym-778463"></a>

## SdfLayer::CreateIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 477 · prototype

```
SDF_API std::string SdfLayer::CreateIdentifier(const std::string & layerPath,const FileFormatArguments & arguments)
```

Реализация для этой записи пока не установлена.

<a id="sym-778464"></a>

## SdfLayer::GetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 483 · prototype

```
SDF_API const std::string & SdfLayer::GetIdentifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778465"></a>

## SdfLayer::SetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 489 · prototype

```
SDF_API void SdfLayer::SetIdentifier(const std::string & identifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-778466"></a>

## SdfLayer::UpdateAssetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 496 · prototype

```
SDF_API void SdfLayer::UpdateAssetInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-778467"></a>

## SdfLayer::GetDisplayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 502 · prototype

```
SDF_API std::string SdfLayer::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778468"></a>

## SdfLayer::GetResolvedPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 507 · prototype

```
SDF_API const ArResolvedPath & SdfLayer::GetResolvedPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778469"></a>

## SdfLayer::GetRealPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 512 · prototype

```
SDF_API const std::string & SdfLayer::GetRealPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778470"></a>

## SdfLayer::GetFileExtension

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 519 · prototype

```
SDF_API std::string SdfLayer::GetFileExtension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778471"></a>

## SdfLayer::GetVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 527 · prototype

```
SDF_API const std::string & SdfLayer::GetVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778472"></a>

## SdfLayer::GetRepositoryPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 534 · prototype

```
SDF_API const std::string & SdfLayer::GetRepositoryPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778473"></a>

## SdfLayer::GetAssetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 538 · prototype

```
SDF_API const std::string & SdfLayer::GetAssetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778474"></a>

## SdfLayer::GetAssetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 543 · prototype

```
SDF_API const VtValue & SdfLayer::GetAssetInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778475"></a>

## SdfLayer::ComputeAbsolutePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 561 · prototype

```
SDF_API std::string SdfLayer::ComputeAbsolutePath(const std::string & assetPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778476"></a>

## SdfLayer::GetSpecType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 579 · prototype

```
SDF_API SdfSpecType SdfLayer::GetSpecType(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778477"></a>

## SdfLayer::HasSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 583 · prototype

```
SDF_API bool SdfLayer::HasSpec(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778478"></a>

## SdfLayer::ListFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 587 · prototype

```
SDF_API std::vector<TfToken> SdfLayer::ListFields(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778479"></a>

## SdfLayer::HasField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 592 · prototype

```
SDF_API bool SdfLayer::HasField(const SdfPath & path,const TfToken & fieldName,VtValue * value=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778480"></a>

## SdfLayer::HasField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 595 · prototype

```
SDF_API bool SdfLayer::HasField(const SdfPath & path,const TfToken & fieldName,SdfAbstractDataValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778481"></a>

## SdfLayer::HasField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 602 · function

```
bool SdfLayer::HasField(const SdfPath & path,const TfToken & name,T * value) const
```

AST · строки 602–618

```
605 Если (!value)
606   Возвращает HasField(path, name, static_cast<VtValue *>(NULL))
609 Объявляет — SdfAbstractDataTypedValue<T> outValue(value);
610 Объявляет — const bool hasValue = HasField( path, name, static_cast<SdfAbstractDataValue *>(&outValue));
613 Если (std::is_same<T, SdfValueBlock>::value)
614   Возвращает hasValue && outValue.isValueBlock
617 Возвращает hasValue && (!outValue.isValueBlock)
```

<a id="sym-778482"></a>

## SdfLayer::GetFieldTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 622 · function

```
std::type_info const & SdfLayer::GetFieldTypeid(const SdfPath & path,const TfToken & name) const
```

Возвращает результат _data->GetTypeid с аргументами path, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 622–625

```
624 Возвращает _data->GetTypeid(path, name)
```

<a id="sym-778483"></a>

## SdfLayer::HasFieldDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 631 · prototype

```
SDF_API bool SdfLayer::HasFieldDictKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,VtValue * value=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778484"></a>

## SdfLayer::HasFieldDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 636 · prototype

```
SDF_API bool SdfLayer::HasFieldDictKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,SdfAbstractDataValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778485"></a>

## SdfLayer::HasFieldDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 646 · function

```
bool SdfLayer::HasFieldDictKey(const SdfPath & path,const TfToken & name,const TfToken & keyPath,T * value) const
```

AST · строки 646–657

```
649 Если (!value)
650   Возвращает HasFieldDictKey(path, name, keyPath, static_cast<VtValue *>(NULL))
654 Объявляет — SdfAbstractDataTypedValue<T> outValue(value);
655 Возвращает HasFieldDictKey(path, name, keyPath, static_cast<SdfAbstractDataValue *>(&outValue))
```

<a id="sym-778486"></a>

## SdfLayer::GetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 663 · prototype

```
SDF_API VtValue SdfLayer::GetField(const SdfPath & path,const TfToken & fieldName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778487"></a>

## SdfLayer::GetFieldAs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 669 · function

```
T SdfLayer::GetFieldAs(const SdfPath & path,const TfToken & fieldName,const T & defaultValue=T ()) const
```

AST · строки 669–673

```
672 Возвращает _data->GetAs<T>(path, fieldName, defaultValue)
```

<a id="sym-778488"></a>

## SdfLayer::GetFieldDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 679 · prototype

```
SDF_API VtValue SdfLayer::GetFieldDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778489"></a>

## SdfLayer::SetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 685 · prototype

```
SDF_API void SdfLayer::SetField(const SdfPath & path,const TfToken & fieldName,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778490"></a>

## SdfLayer::SetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 688 · prototype

```
SDF_API void SdfLayer::SetField(const SdfPath & path,const TfToken & fieldName,const SdfAbstractDataConstValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778491"></a>

## SdfLayer::SetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 693 · function

```
void SdfLayer::SetField(const SdfPath & path,const TfToken & fieldName,const T & val)
```

AST · строки 693–704

```
703 Вызывает SetField(path, fieldName, VtValue(val))
```

<a id="sym-778492"></a>

## SdfLayer::SetFieldDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 709 · prototype

```
SDF_API void SdfLayer::SetFieldDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778493"></a>

## SdfLayer::SetFieldDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 714 · prototype

```
SDF_API void SdfLayer::SetFieldDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,const SdfAbstractDataConstValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778494"></a>

## SdfLayer::SetFieldDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 722 · function

```
void SdfLayer::SetFieldDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,const T & val)
```

AST · строки 722–735

```
734 Вызывает SetFieldDictValueByKey(path, fieldName, keyPath, VtValue(val))
```

<a id="sym-778495"></a>

## SdfLayer::EraseField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 739 · prototype

```
SDF_API void SdfLayer::EraseField(const SdfPath & path,const TfToken & fieldName)
```

Реализация для этой записи пока не установлена.

<a id="sym-778496"></a>

## SdfLayer::EraseFieldDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 745 · prototype

```
SDF_API void SdfLayer::EraseFieldDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-778497"></a>

## SdfLayer::Traverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 760 · prototype

```
SDF_API void SdfLayer::Traverse(const SdfPath & path,const TraversalFunction & func)
```

Реализация для этой записи пока не установлена.

<a id="sym-778498"></a>

## SdfLayer::GetColorConfiguration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 771 · prototype

```
SDF_API SdfAssetPath SdfLayer::GetColorConfiguration() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778499"></a>

## SdfLayer::SetColorConfiguration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 775 · prototype

```
SDF_API void SdfLayer::SetColorConfiguration(const SdfAssetPath & colorConfiguration)
```

Реализация для этой записи пока не установлена.

<a id="sym-778500"></a>

## SdfLayer::HasColorConfiguration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 780 · prototype

```
SDF_API bool SdfLayer::HasColorConfiguration() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778501"></a>

## SdfLayer::ClearColorConfiguration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 785 · prototype

```
SDF_API void SdfLayer::ClearColorConfiguration()
```

Реализация для этой записи пока не установлена.

<a id="sym-778502"></a>

## SdfLayer::GetColorManagementSystem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 795 · prototype

```
SDF_API TfToken SdfLayer::GetColorManagementSystem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778503"></a>

## SdfLayer::SetColorManagementSystem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 800 · prototype

```
SDF_API void SdfLayer::SetColorManagementSystem(const TfToken & cms)
```

Реализация для этой записи пока не установлена.

<a id="sym-778504"></a>

## SdfLayer::HasColorManagementSystem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 805 · prototype

```
SDF_API bool SdfLayer::HasColorManagementSystem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778505"></a>

## SdfLayer::ClearColorManagementSystem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 810 · prototype

```
SDF_API void SdfLayer::ClearColorManagementSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-778506"></a>

## SdfLayer::GetComment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 816 · prototype

```
SDF_API std::string SdfLayer::GetComment() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778507"></a>

## SdfLayer::SetComment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 820 · prototype

```
SDF_API void SdfLayer::SetComment(const std::string & comment)
```

Реализация для этой записи пока не установлена.

<a id="sym-778508"></a>

## SdfLayer::GetDefaultPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 828 · prototype

```
SDF_API TfToken SdfLayer::GetDefaultPrim() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778509"></a>

## SdfLayer::GetDefaultPrimAsPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 840 · prototype

```
SDF_API SdfPath SdfLayer::GetDefaultPrimAsPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778510"></a>

## SdfLayer::SetDefaultPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 849 · prototype

```
SDF_API void SdfLayer::SetDefaultPrim(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-778511"></a>

## SdfLayer::ClearDefaultPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 854 · prototype

```
SDF_API void SdfLayer::ClearDefaultPrim()
```

Реализация для этой записи пока не установлена.

<a id="sym-778512"></a>

## SdfLayer::HasDefaultPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 859 · prototype

```
SDF_API bool SdfLayer::HasDefaultPrim()
```

Реализация для этой записи пока не установлена.

<a id="sym-778513"></a>

## SdfLayer::ConvertDefaultPrimTokenToPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 869 · prototype

```
SDF_API SdfPath SdfLayer::ConvertDefaultPrimTokenToPath(const TfToken & defaultPrim)
```

Реализация для этой записи пока не установлена.

<a id="sym-778514"></a>

## SdfLayer::ConvertDefaultPrimPathToToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 880 · prototype

```
SDF_API TfToken SdfLayer::ConvertDefaultPrimPathToToken(const SdfPath & primPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-778515"></a>

## SdfLayer::GetDocumentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 886 · prototype

```
SDF_API std::string SdfLayer::GetDocumentation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778516"></a>

## SdfLayer::SetDocumentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 890 · prototype

```
SDF_API void SdfLayer::SetDocumentation(const std::string & documentation)
```

Реализация для этой записи пока не установлена.

<a id="sym-778517"></a>

## SdfLayer::GetStartTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 900 · prototype

```
SDF_API double SdfLayer::GetStartTimeCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778518"></a>

## SdfLayer::SetStartTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 904 · prototype

```
SDF_API void SdfLayer::SetStartTimeCode(double startTimecode)
```

Реализация для этой записи пока не установлена.

<a id="sym-778519"></a>

## SdfLayer::HasStartTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 908 · prototype

```
SDF_API bool SdfLayer::HasStartTimeCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778520"></a>

## SdfLayer::ClearStartTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 912 · prototype

```
SDF_API void SdfLayer::ClearStartTimeCode()
```

Реализация для этой записи пока не установлена.

<a id="sym-778521"></a>

## SdfLayer::GetEndTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 921 · prototype

```
SDF_API double SdfLayer::GetEndTimeCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778522"></a>

## SdfLayer::SetEndTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 925 · prototype

```
SDF_API void SdfLayer::SetEndTimeCode(double endTimeCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-778523"></a>

## SdfLayer::HasEndTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 929 · prototype

```
SDF_API bool SdfLayer::HasEndTimeCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778524"></a>

## SdfLayer::ClearEndTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 933 · prototype

```
SDF_API void SdfLayer::ClearEndTimeCode()
```

Реализация для этой записи пока не установлена.

<a id="sym-778525"></a>

## SdfLayer::GetTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 950 · prototype

```
SDF_API double SdfLayer::GetTimeCodesPerSecond() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778526"></a>

## SdfLayer::SetTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 954 · prototype

```
SDF_API void SdfLayer::SetTimeCodesPerSecond(double timeCodesPerSecond)
```

Реализация для этой записи пока не установлена.

<a id="sym-778527"></a>

## SdfLayer::HasTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 958 · prototype

```
SDF_API bool SdfLayer::HasTimeCodesPerSecond() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778528"></a>

## SdfLayer::ClearTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 962 · prototype

```
SDF_API void SdfLayer::ClearTimeCodesPerSecond()
```

Реализация для этой записи пока не установлена.

<a id="sym-778529"></a>

## SdfLayer::GetFramesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 974 · prototype

```
SDF_API double SdfLayer::GetFramesPerSecond() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778530"></a>

## SdfLayer::SetFramesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 978 · prototype

```
SDF_API void SdfLayer::SetFramesPerSecond(double framesPerSecond)
```

Реализация для этой записи пока не установлена.

<a id="sym-778531"></a>

## SdfLayer::HasFramesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 982 · prototype

```
SDF_API bool SdfLayer::HasFramesPerSecond() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778532"></a>

## SdfLayer::ClearFramesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 986 · prototype

```
SDF_API void SdfLayer::ClearFramesPerSecond()
```

Реализация для этой записи пока не установлена.

<a id="sym-778533"></a>

## SdfLayer::GetFramePrecision

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 990 · prototype

```
SDF_API int SdfLayer::GetFramePrecision() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778534"></a>

## SdfLayer::SetFramePrecision

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 994 · prototype

```
SDF_API void SdfLayer::SetFramePrecision(int framePrecision)
```

Реализация для этой записи пока не установлена.

<a id="sym-778535"></a>

## SdfLayer::HasFramePrecision

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 998 · prototype

```
SDF_API bool SdfLayer::HasFramePrecision() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778536"></a>

## SdfLayer::ClearFramePrecision

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1002 · prototype

```
SDF_API void SdfLayer::ClearFramePrecision()
```

Реализация для этой записи пока не установлена.

<a id="sym-778537"></a>

## SdfLayer::GetOwner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1006 · prototype

```
SDF_API std::string SdfLayer::GetOwner() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778538"></a>

## SdfLayer::SetOwner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1010 · prototype

```
SDF_API void SdfLayer::SetOwner(const std::string & owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-778539"></a>

## SdfLayer::HasOwner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1014 · prototype

```
SDF_API bool SdfLayer::HasOwner() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778540"></a>

## SdfLayer::ClearOwner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1018 · prototype

```
SDF_API void SdfLayer::ClearOwner()
```

Реализация для этой записи пока не установлена.

<a id="sym-778541"></a>

## SdfLayer::GetSessionOwner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1023 · prototype

```
SDF_API std::string SdfLayer::GetSessionOwner() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778542"></a>

## SdfLayer::SetSessionOwner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1028 · prototype

```
SDF_API void SdfLayer::SetSessionOwner(const std::string & owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-778543"></a>

## SdfLayer::HasSessionOwner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1032 · prototype

```
SDF_API bool SdfLayer::HasSessionOwner() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778544"></a>

## SdfLayer::ClearSessionOwner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1036 · prototype

```
SDF_API void SdfLayer::ClearSessionOwner()
```

Реализация для этой записи пока не установлена.

<a id="sym-778545"></a>

## SdfLayer::GetHasOwnedSubLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1040 · prototype

```
SDF_API bool SdfLayer::GetHasOwnedSubLayers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778546"></a>

## SdfLayer::SetHasOwnedSubLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1044 · prototype

```
SDF_API void SdfLayer::SetHasOwnedSubLayers(bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-778547"></a>

## SdfLayer::GetCustomLayerData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1052 · prototype

```
SDF_API VtDictionary SdfLayer::GetCustomLayerData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778548"></a>

## SdfLayer::SetCustomLayerData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1056 · prototype

```
SDF_API void SdfLayer::SetCustomLayerData(const VtDictionary & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778549"></a>

## SdfLayer::HasCustomLayerData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1060 · prototype

```
SDF_API bool SdfLayer::HasCustomLayerData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778550"></a>

## SdfLayer::ClearCustomLayerData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1064 · prototype

```
SDF_API void SdfLayer::ClearCustomLayerData()
```

Реализация для этой записи пока не установлена.

<a id="sym-778551"></a>

## SdfLayer::GetExpressionVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1069 · prototype

```
SDF_API VtDictionary SdfLayer::GetExpressionVariables() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778552"></a>

## SdfLayer::SetExpressionVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1073 · prototype

```
SDF_API void SdfLayer::SetExpressionVariables(const VtDictionary & expressionVars)
```

Реализация для этой записи пока не установлена.

<a id="sym-778553"></a>

## SdfLayer::HasExpressionVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1077 · prototype

```
SDF_API bool SdfLayer::HasExpressionVariables() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778554"></a>

## SdfLayer::ClearExpressionVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1081 · prototype

```
SDF_API void SdfLayer::ClearExpressionVariables()
```

Реализация для этой записи пока не установлена.

<a id="sym-778555"></a>

## SdfLayer::GetRootPrims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1092 · prototype

```
SDF_API RootPrimsView SdfLayer::GetRootPrims() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778556"></a>

## SdfLayer::SetRootPrims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1099 · prototype

```
SDF_API void SdfLayer::SetRootPrims(const SdfPrimSpecHandleVector & rootPrims)
```

Реализация для этой записи пока не установлена.

<a id="sym-778557"></a>

## SdfLayer::InsertRootPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1107 · prototype

```
SDF_API bool SdfLayer::InsertRootPrim(const SdfPrimSpecHandle & prim,int index=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-778558"></a>

## SdfLayer::RemoveRootPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1111 · prototype

```
SDF_API void SdfLayer::RemoveRootPrim(const SdfPrimSpecHandle & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-778559"></a>

## SdfLayer::ScheduleRemoveIfInert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1116 · prototype

```
SDF_API void SdfLayer::ScheduleRemoveIfInert(const SdfSpec & spec)
```

Реализация для этой записи пока не установлена.

<a id="sym-778560"></a>

## SdfLayer::RemovePrimIfInert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1131 · prototype

```
SDF_API void SdfLayer::RemovePrimIfInert(SdfPrimSpecHandle prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-778561"></a>

## SdfLayer::RemovePropertyIfHasOnlyRequiredFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1140 · prototype

```
SDF_API void SdfLayer::RemovePropertyIfHasOnlyRequiredFields(SdfPropertySpecHandle prop)
```

Реализация для этой записи пока не установлена.

<a id="sym-778562"></a>

## SdfLayer::RemoveInertSceneDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1148 · prototype

```
SDF_API void SdfLayer::RemoveInertSceneDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-778563"></a>

## SdfLayer::GetRootPrimOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1155 · prototype

```
SDF_API SdfNameOrderProxy SdfLayer::GetRootPrimOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778564"></a>

## SdfLayer::SetRootPrimOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1166 · prototype

```
SDF_API void SdfLayer::SetRootPrimOrder(const std::vector<TfToken> & names)
```

Реализация для этой записи пока не установлена.

<a id="sym-778565"></a>

## SdfLayer::InsertInRootPrimOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1171 · prototype

```
SDF_API void SdfLayer::InsertInRootPrimOrder(const TfToken & name,int index=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-778566"></a>

## SdfLayer::RemoveFromRootPrimOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1175 · prototype

```
SDF_API void SdfLayer::RemoveFromRootPrimOrder(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-778567"></a>

## SdfLayer::RemoveFromRootPrimOrderByIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1179 · prototype

```
SDF_API void SdfLayer::RemoveFromRootPrimOrderByIndex(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-778568"></a>

## SdfLayer::ApplyRootPrimOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1187 · prototype

```
SDF_API void SdfLayer::ApplyRootPrimOrder(std::vector<TfToken> * vec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778569"></a>

## SdfLayer::GetSubLayerPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1206 · prototype

```
SDF_API SdfSubLayerProxy SdfLayer::GetSubLayerPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778570"></a>

## SdfLayer::SetSubLayerPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1210 · prototype

```
SDF_API void SdfLayer::SetSubLayerPaths(const std::vector<std::string> & newPaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-778571"></a>

## SdfLayer::GetNumSubLayerPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1214 · prototype

```
SDF_API size_t SdfLayer::GetNumSubLayerPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778572"></a>

## SdfLayer::InsertSubLayerPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1220 · prototype

```
SDF_API void SdfLayer::InsertSubLayerPath(const std::string & path,int index=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-778573"></a>

## SdfLayer::RemoveSubLayerPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1224 · prototype

```
SDF_API void SdfLayer::RemoveSubLayerPath(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-778574"></a>

## SdfLayer::GetSubLayerOffsets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1228 · prototype

```
SDF_API SdfLayerOffsetVector SdfLayer::GetSubLayerOffsets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778575"></a>

## SdfLayer::GetSubLayerOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1232 · prototype

```
SDF_API SdfLayerOffset SdfLayer::GetSubLayerOffset(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778576"></a>

## SdfLayer::SetSubLayerOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1236 · prototype

```
SDF_API void SdfLayer::SetSubLayerOffset(const SdfLayerOffset & offset,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-778577"></a>

## SdfLayer::GetRelocates

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1251 · prototype

```
SDF_API SdfRelocates SdfLayer::GetRelocates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778578"></a>

## SdfLayer::SetRelocates

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1256 · prototype

```
SDF_API void SdfLayer::SetRelocates(const SdfRelocates & relocates)
```

Реализация для этой записи пока не установлена.

<a id="sym-778579"></a>

## SdfLayer::HasRelocates

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1263 · prototype

```
SDF_API bool SdfLayer::HasRelocates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778580"></a>

## SdfLayer::ClearRelocates

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1267 · prototype

```
SDF_API void SdfLayer::ClearRelocates()
```

Реализация для этой записи пока не установлена.

<a id="sym-778581"></a>

## SdfLayer::DetachedLayerRules::DetachedLayerRules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1312 · prototype

```
SdfLayer::DetachedLayerRules::DetachedLayerRules()
```

Явное объявление · строки 1312–1312

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-778582"></a>

## SdfLayer::DetachedLayerRules::IncludeAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1315 · function

```
DetachedLayerRules & SdfLayer::DetachedLayerRules::IncludeAll()
```

Границы Ctags · строки 1315–1320

```
1317 Записывает в _includeAll значение true
1318 Вызывает _include.clear()
1319 Возвращает *this
```

<a id="sym-778583"></a>

## SdfLayer::DetachedLayerRules::Include

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1325 · prototype

```
SDF_API DetachedLayerRules & SdfLayer::DetachedLayerRules::Include(const std::vector<std::string> & patterns)
```

Реализация для этой записи пока не установлена.

<a id="sym-778584"></a>

## SdfLayer::DetachedLayerRules::Exclude

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1330 · prototype

```
SDF_API DetachedLayerRules & SdfLayer::DetachedLayerRules::Exclude(const std::vector<std::string> & patterns)
```

Реализация для этой записи пока не установлена.

<a id="sym-778585"></a>

## SdfLayer::DetachedLayerRules::IncludedAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1332 · function

```
bool SdfLayer::DetachedLayerRules::IncludedAll() const
```

AST · строки 1332–1332

```
1332 Возвращает _includeAll
```

<a id="sym-778586"></a>

## SdfLayer::DetachedLayerRules::GetIncluded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1333 · function

```
const std::vector<std::string> & SdfLayer::DetachedLayerRules::GetIncluded() const
```

Границы Ctags · строки 1333–1333

```
1333 Возвращает _include
```

<a id="sym-778587"></a>

## SdfLayer::DetachedLayerRules::GetExcluded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1334 · function

```
const std::vector<std::string> & SdfLayer::DetachedLayerRules::GetExcluded() const
```

Границы Ctags · строки 1334–1334

```
1334 Возвращает _exclude
```

<a id="sym-778588"></a>

## SdfLayer::DetachedLayerRules::IsIncluded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1344 · prototype

```
SDF_API bool SdfLayer::DetachedLayerRules::IsIncluded(const std::string & identifier) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778589"></a>

## SdfLayer::SetDetachedLayerRules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1377 · prototype

```
SDF_API void SdfLayer::SetDetachedLayerRules(const DetachedLayerRules & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-778590"></a>

## SdfLayer::GetDetachedLayerRules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1381 · prototype

```
SDF_API const DetachedLayerRules & SdfLayer::GetDetachedLayerRules()
```

Реализация для этой записи пока не установлена.

<a id="sym-778591"></a>

## SdfLayer::IsIncludedByDetachedLayerRules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1387 · prototype

```
SDF_API bool SdfLayer::IsIncludedByDetachedLayerRules(const std::string & identifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-778592"></a>

## SdfLayer::GetMutedLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1396 · prototype

```
SDF_API std::set<std::string> SdfLayer::GetMutedLayers()
```

Реализация для этой записи пока не установлена.

<a id="sym-778593"></a>

## SdfLayer::IsMuted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1400 · prototype

```
SDF_API bool SdfLayer::IsMuted() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778594"></a>

## SdfLayer::IsMuted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1404 · prototype

```
SDF_API bool SdfLayer::IsMuted(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-778595"></a>

## SdfLayer::SetMuted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1409 · prototype

```
SDF_API void SdfLayer::SetMuted(bool muted)
```

Реализация для этой записи пока не установлена.

<a id="sym-778596"></a>

## SdfLayer::AddToMutedLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1413 · prototype

```
SDF_API void SdfLayer::AddToMutedLayers(const std::string & mutedPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-778597"></a>

## SdfLayer::RemoveFromMutedLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1417 · prototype

```
SDF_API void SdfLayer::RemoveFromMutedLayers(const std::string & mutedPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-778598"></a>

## SdfLayer::GetPseudoRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1433 · prototype

```
SDF_API SdfPrimSpecHandle SdfLayer::GetPseudoRoot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778599"></a>

## SdfLayer::GetObjectAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1442 · prototype

```
SDF_API SdfSpecHandle SdfLayer::GetObjectAtPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-778600"></a>

## SdfLayer::GetPrimAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1450 · prototype

```
SDF_API SdfPrimSpecHandle SdfLayer::GetPrimAtPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-778601"></a>

## SdfLayer::GetPropertyAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1458 · prototype

```
SDF_API SdfPropertySpecHandle SdfLayer::GetPropertyAtPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-778602"></a>

## SdfLayer::GetAttributeAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1466 · prototype

```
SDF_API SdfAttributeSpecHandle SdfLayer::GetAttributeAtPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-778603"></a>

## SdfLayer::GetRelationshipAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1474 · prototype

```
SDF_API SdfRelationshipSpecHandle SdfLayer::GetRelationshipAtPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-778604"></a>

## SdfLayer::PermissionToEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1484 · prototype

```
SDF_API bool SdfLayer::PermissionToEdit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778605"></a>

## SdfLayer::PermissionToSave

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1489 · prototype

```
SDF_API bool SdfLayer::PermissionToSave() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778606"></a>

## SdfLayer::SetPermissionToEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1493 · prototype

```
SDF_API void SdfLayer::SetPermissionToEdit(bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-778607"></a>

## SdfLayer::SetPermissionToSave

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1497 · prototype

```
SDF_API void SdfLayer::SetPermissionToSave(bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-778608"></a>

## SdfLayer::CanApply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1528 · prototype

```
SDF_API SdfNamespaceEditDetail::Result SdfLayer::CanApply(const SdfBatchNamespaceEdit &,SdfNamespaceEditDetailVector * details=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778609"></a>

## SdfLayer::Apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1535 · prototype

```
SDF_API bool SdfLayer::Apply(const SdfBatchNamespaceEdit &)
```

Реализация для этой записи пока не установлена.

<a id="sym-778610"></a>

## SdfLayer::GetStateDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1544 · prototype

```
SDF_API SdfLayerStateDelegateBasePtr SdfLayer::GetStateDelegate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778611"></a>

## SdfLayer::SetStateDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1550 · prototype

```
SDF_API void SdfLayer::SetStateDelegate(const SdfLayerStateDelegateBaseRefPtr & delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-778612"></a>

## SdfLayer::IsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1555 · prototype

```
SDF_API bool SdfLayer::IsDirty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778613"></a>

## SdfLayer::ListAllTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1562 · prototype

```
SDF_API std::set<double> SdfLayer::ListAllTimeSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778614"></a>

## SdfLayer::ListTimeSamplesForPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1566 · prototype

```
SDF_API std::set<double> SdfLayer::ListTimeSamplesForPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778615"></a>

## SdfLayer::GetBracketingTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1569 · prototype

```
SDF_API bool SdfLayer::GetBracketingTimeSamples(double time,double * tLower,double * tUpper)
```

Реализация для этой записи пока не установлена.

<a id="sym-778616"></a>

## SdfLayer::GetNumTimeSamplesForPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1572 · prototype

```
SDF_API size_t SdfLayer::GetNumTimeSamplesForPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778617"></a>

## SdfLayer::GetBracketingTimeSamplesForPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1575 · prototype

```
SDF_API bool SdfLayer::GetBracketingTimeSamplesForPath(const SdfPath & path,double time,double * tLower,double * tUpper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778618"></a>

## SdfLayer::GetPreviousTimeSampleForPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1586 · prototype

```
SDF_API bool SdfLayer::GetPreviousTimeSampleForPath(const SdfPath & path,double time,double * tPrevious) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778619"></a>

## SdfLayer::QueryTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1590 · prototype

```
SDF_API bool SdfLayer::QueryTimeSample(const SdfPath & path,double time,VtValue * value=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778620"></a>

## SdfLayer::QueryTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1594 · prototype

```
SDF_API bool SdfLayer::QueryTimeSample(const SdfPath & path,double time,SdfAbstractDataValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778621"></a>

## SdfLayer::QueryTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1598 · function

```
bool SdfLayer::QueryTimeSample(const SdfPath & path,double time,T * data) const
```

AST · строки 1598–1614

```
1601 Если (!data)
1602   Возвращает QueryTimeSample(path, time)
1605 Объявляет — SdfAbstractDataTypedValue<T> outValue(data);
1606 Объявляет — const bool hasValue = QueryTimeSample( path, time, static_cast<SdfAbstractDataValue *>(&outValue));
1609 Если (std::is_same<T, SdfValueBlock>::value)
1610   Возвращает hasValue && outValue.isValueBlock
1613 Возвращает hasValue && (!outValue.isValueBlock)
```

<a id="sym-778622"></a>

## SdfLayer::QueryTimeSampleTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1620 · prototype

```
SDF_API const std::type_info & SdfLayer::QueryTimeSampleTypeid(const SdfPath & path,double time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778623"></a>

## SdfLayer::SetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1623 · prototype

```
SDF_API void SdfLayer::SetTimeSample(const SdfPath & path,double time,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778624"></a>

## SdfLayer::SetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1627 · prototype

```
SDF_API void SdfLayer::SetTimeSample(const SdfPath & path,double time,const SdfAbstractDataConstValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778625"></a>

## SdfLayer::SetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1631 · function

```
void SdfLayer::SetTimeSample(const SdfPath & path,double time,const T & value)
```

AST · строки 1631–1637

```
1634 Объявляет — const SdfAbstractDataConstTypedValue<T> inValue(&value);
1635 Объявляет — const SdfAbstractDataConstValue& untypedInValue = inValue;
1636 Возвращает SetTimeSample(path, time, untypedInValue)
```

<a id="sym-778626"></a>

## SdfLayer::EraseTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1640 · prototype

```
SDF_API void SdfLayer::EraseTimeSample(const SdfPath & path,double time)
```

Реализация для этой записи пока не установлена.

<a id="sym-778627"></a>

## SdfLayer::DumpLayerInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1648 · prototype

```
SDF_API void SdfLayer::DumpLayerInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-778628"></a>

## SdfLayer::WriteDataFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1652 · prototype

```
SDF_API bool SdfLayer::WriteDataFile(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-778629"></a>

## SdfLayer::CreateDiff

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1664 · prototype

```
SDF_API SdfChangeList SdfLayer::CreateDiff(const SdfLayerHandle & layer,bool processPropertyFields=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778630"></a>

## SdfLayer::SdfLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1671 · prototype

```
SdfLayer::SdfLayer(const SdfFileFormatConstPtr & fileFormat,const std::string & identifier,const std::string & realPath=std::string (),const ArAssetInfo & assetInfo=ArAssetInfo (),const FileFormatArguments & args=FileFormatArguments (),bool validateAuthoring=false)
```

Комментарий исходника

```
Private constructor -- use New(), FindOrCreate(), etc.
Precondition: _layerRegistryMutex must be locked.
```

<a id="sym-778631"></a>

## SdfLayer::_CreateNew

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1681 · prototype

```
SdfLayerRefPtr SdfLayer::_CreateNew(SdfFileFormatConstPtr fileFormat,const std::string & identifier,const FileFormatArguments & args,bool saveLayer=true)
```

Комментарий исходника

```
Create a new layer.
Precondition: _layerRegistryMutex must be locked.
```

<a id="sym-778632"></a>

## SdfLayer::_CreateNewWithFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1687 · prototype

```
SdfLayerRefPtr SdfLayer::_CreateNewWithFormat(const SdfFileFormatConstPtr & fileFormat,const std::string & identifier,const std::string & realPath,const ArAssetInfo & assetInfo=ArAssetInfo (),const FileFormatArguments & args=FileFormatArguments ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778633"></a>

## SdfLayer::_CreateAnonymousWithFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1694 · prototype

```
SdfLayerRefPtr SdfLayer::_CreateAnonymousWithFormat(const SdfFileFormatConstPtr & fileFormat,const std::string & tag,const FileFormatArguments & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-778634"></a>

## SdfLayer::_FinishInitialization

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1702 · prototype

```
void SdfLayer::_FinishInitialization(bool success)
```

Комментарий исходника

```
Finish initializing this layer (which may have succeeded or not)
and publish the results to other threads by unlocking the mutex.
Sets _initializationWasSuccessful.
```

<a id="sym-778635"></a>

## SdfLayer::_WaitForInitializationAndCheckIfSuccessful

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1714 · prototype

```
bool SdfLayer::_WaitForInitializationAndCheckIfSuccessful()
```

Комментарий исходника

```
Layers retrieved from the layer registry may still be in the
process of having their contents initialized.  Other threads
retrieving layers from the registry must wait until initialization
is complete, using this method.
Returns _initializationWasSuccessful.

Callers *must* be holding an SdfLayerRefPtr to this layer to
ensure that it is not deleted out from under them, in
case initialization fails.  (This method cannot acquire the
reference itself internally without being susceptible to a race.)
```

<a id="sym-778636"></a>

## SdfLayer::_ShouldNotify

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1718 · prototype

```
bool SdfLayer::_ShouldNotify() const
```

Комментарий исходника

```
Returns whether or not this layer should post change
notification.  This simply returns (!_GetIsLoading())
```

<a id="sym-778637"></a>

## SdfLayer::_UpdateLastDirtinessState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1726 · prototype

```
bool SdfLayer::_UpdateLastDirtinessState() const
```

Комментарий исходника

```
This function keeps track of the last state of IsDirty() before
updating it. It returns false if the last saved dirty state is the
same than the current state. It returns true if the state differs and
will update the 'last dirty state' to the current state. So, after
returning true, it would return false for subsequent calls until the
IsDirty() state would change again...
```

<a id="sym-778638"></a>

## SdfLayer::_GetSpecAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1731 · prototype

```
SdfHandle<T> SdfLayer::_GetSpecAtPath(const SdfPath & path)
```

Комментарий исходника

```
Returns a handle to the spec at the given path if it exists and matches
type T.
```

<a id="sym-778639"></a>

## SdfLayer::_CanGetSpecAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1736 · prototype

```
bool SdfLayer::_CanGetSpecAtPath(const SdfPath & path,SdfPath * canonicalPath,SdfSpecType * specType) const
```

Комментарий исходника

```
Returns true if a spec can be retrieved at the given path, false
otherwise. This function will return the canonicalized path to the
spec as well as the spec type.
```

<a id="sym-778640"></a>

## SdfLayer::_InitializeFromIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1742 · prototype

```
void SdfLayer::_InitializeFromIdentifier(const std::string & identifier,const std::string & realPath=std::string (),const std::string & fileVersion=std::string (),const ArAssetInfo & assetInfo=ArAssetInfo ())
```

Комментарий исходника

```
Initialize layer internals that are based on it's path.
This includes the asset path and show path the layer to be loaded
reflects at the point of initialization.
```

<a id="sym-778641"></a>

## SdfLayer::_ComputeInfoToFindOrOpenLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1751 · prototype

```
bool SdfLayer::_ComputeInfoToFindOrOpenLayer(const std::string & identifier,const SdfLayer::FileFormatArguments & args,_FindOrOpenLayerInfo * info,bool computeAssetInfo=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-778642"></a>

## SdfLayer::_OpenLayerAndUnlockRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1761 · prototype

```
SdfLayerRefPtr SdfLayer::_OpenLayerAndUnlockRegistry(Lock & lock,const _FindOrOpenLayerInfo & info,bool metadataOnly)
```

Комментарий исходника

```
Open a layer, adding an entry to the registry and releasing
the registry lock.
Precondition: _layerRegistryMutex must be locked.
```

<a id="sym-778643"></a>

## SdfLayer::_Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1773 · prototype

```
SdfLayerRefPtr SdfLayer::_Find(const std::string & identifier,const FileFormatArguments & args,ScopedLock & lock,bool retryAsWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-778644"></a>

## SdfLayer::_TryToFindLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1787 · prototype

```
SdfLayerRefPtr SdfLayer::_TryToFindLayer(const std::string & identifier,const ArResolvedPath & resolvedPath,ScopedLock & lock,bool retryAsWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-778645"></a>

## SdfLayer::_IsInert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1798 · prototype

```
bool SdfLayer::_IsInert(const SdfPath & path,bool ignoreChildren,bool requiredFieldOnlyPropertiesAreInert=false) const
```

Комментарий исходника

```
Returns true if the spec at the specified path has no effect on the
scene.

If ignoreChildren is true, this will ignore prim and property
children of prim specs. Property specs are always considered to be
non-inert unless they have only required fields and
requiredFieldOnlyPropertiesareInert is set to false.
```

<a id="sym-778646"></a>

## SdfLayer::_IsInertSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1804 · prototype

```
bool SdfLayer::_IsInertSubtree(const SdfPath & path) const
```

Комментарий исходника

```
Return true if the entire subtree rooted at \a path does not affect the
scene. For this purpose, property specs that have only required fields
are considered inert.
```

<a id="sym-778647"></a>

## SdfLayer::_RemoveIfInert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1811 · prototype

```
void SdfLayer::_RemoveIfInert(const SdfSpec & spec)
```

Комментарий исходника

```
Cause \p spec to be removed if it does not affect the scene. This
removes any empty descendants before checking if \p spec itself is
inert. Property specs are always considered non-inert, so this will
remove them if they have only required fields (see
PropertySpec::HasOnlyRequiredFields). This also removes inert ancestors.
```

<a id="sym-778648"></a>

## SdfLayer::_RemoveInertDFS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1817 · prototype

```
bool SdfLayer::_RemoveInertDFS(SdfPrimSpecHandle prim)
```

Комментарий исходника

```
Performs a depth first search of the namespace hierarchy, beginning at
\p prim, removing prims that do not affect the scene. The return value
indicates whether the prim passed in is now inert as a result of this
call, and can itself be removed.
```

<a id="sym-778649"></a>

## SdfLayer::_RemoveInertToRootmost

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1821 · prototype

```
void SdfLayer::_RemoveInertToRootmost(SdfPrimSpecHandle prim)
```

Комментарий исходника

```
If \p prim is inert (has no affect on the scene), removes prim, then
prunes inert parent prims back to the root.
```

<a id="sym-778650"></a>

## SdfLayer::_ValidateAuthoring

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1824 · function

```
bool SdfLayer::_ValidateAuthoring() const
```

AST · строки 1824–1824

```
1824 Возвращает _validateAuthoring
```

<a id="sym-778651"></a>

## SdfLayer::_GetMutedPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1827 · prototype

```
std::string SdfLayer::_GetMutedPath() const
```

Комментарий исходника

```
Returns the path used in the muted layers set.
```

<a id="sym-778652"></a>

## SdfLayer::_UpdatePrimCompositionDependencyPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1831 · prototype

```
void SdfLayer::_UpdatePrimCompositionDependencyPaths(const SdfPrimSpecHandle & parent,const std::string & oldLayerPath,const std::string & newLayerPath)
```

Комментарий исходника

```
If old and new asset path is given, rename all external prim
composition dependency referring to the old path.
```

<a id="sym-778653"></a>

## SdfLayer::_MarkCurrentStateAsClean

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1837 · prototype

```
void SdfLayer::_MarkCurrentStateAsClean() const
```

Комментарий исходника

```
Set the clean state to the current state.
```

<a id="sym-778654"></a>

## SdfLayer::_GetRequiredFieldDef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1842 · prototype

```
SdfSchema::FieldDefinition const * SdfLayer::_GetRequiredFieldDef(const SdfPath & path,const TfToken & fieldName,SdfSpecType specType=SdfSpecTypeUnknown) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778655"></a>

## SdfLayer::_GetRequiredFieldDef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1849 · prototype

```
SdfSchema::FieldDefinition const * SdfLayer::_GetRequiredFieldDef(const SdfSchemaBase & schema,const TfToken & fieldName,SdfSpecType specType)
```

Реализация для этой записи пока не установлена.

<a id="sym-778656"></a>

## SdfLayer::_ListFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1855 · prototype

```
std::vector<TfToken> SdfLayer::_ListFields(SdfSchemaBase const & schema,SdfAbstractData const & data,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-778657"></a>

## SdfLayer::_HasField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1860 · prototype

```
bool SdfLayer::_HasField(const SdfSchemaBase & schema,const SdfAbstractData & data,const SdfPath & path,const TfToken & fieldName,VtValue * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778658"></a>

## SdfLayer::_GetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1868 · prototype

```
VtValue SdfLayer::_GetField(const SdfSchemaBase & schema,const SdfAbstractData & data,const SdfPath & path,const TfToken & fieldName)
```

Реализация для этой записи пока не установлена.

<a id="sym-778659"></a>

## SdfLayer::_SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1875 · prototype

```
void SdfLayer::_SetValue(const TfToken & key,T value)
```

Комментарий исходника

```
Set a value.
```

<a id="sym-778660"></a>

## SdfLayer::_GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1879 · prototype

```
T SdfLayer::_GetValue(const TfToken & key) const
```

Комментарий исходника

```
Get a value.
```

<a id="sym-778661"></a>

## SdfLayer::_Reload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1882 · prototype

```
_ReloadResult SdfLayer::_Reload(bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-778662"></a>

## SdfLayer::_Read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1886 · prototype

```
bool SdfLayer::_Read(const std::string & identifier,const ArResolvedPath & resolvedPath,bool metadataOnly)
```

Комментарий исходника

```
Reads contents of asset specified by \p identifier with resolved
path \p resolvedPath into this layer.
```

<a id="sym-778663"></a>

## SdfLayer::_Save

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1893 · prototype

```
bool SdfLayer::_Save(bool force) const
```

Комментарий исходника

```
Saves this layer if it is dirty or the layer doesn't already exist
on disk. If \p force is true, the layer will be written out
regardless of those conditions.
```

<a id="sym-778664"></a>

## SdfLayer::_WriteToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1901 · prototype

```
bool SdfLayer::_WriteToFile(const std::string & newFileName,const std::string & comment,SdfFileFormatConstPtr fileFormat,const FileFormatArguments & args) const
```

Комментарий исходника

```
A helper method used by Save and Export.
This method allows Save to specify the existing file format and Export
to use the format provided by the file extension in newFileName. If no
file format can be discovered from the file name, the existing file
format associated with the layer will be used in both cases. This allows
users to export and save to any file name, regardless of extension.
```

<a id="sym-778665"></a>

## SdfLayer::_SwapData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1908 · prototype

```
void SdfLayer::_SwapData(SdfAbstractDataRefPtr & data)
```

Комментарий исходника

```
Swap contents of _data and data. This operation does not register
inverses or emit change notification.
```

<a id="sym-778666"></a>

## SdfLayer::_AdoptData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1912 · prototype

```
void SdfLayer::_AdoptData(const SdfAbstractDataRefPtr & newData)
```

Комментарий исходника

```
Set _data to \p newData and send coarse DidReplaceLayerContent
invalidation notice.
```

<a id="sym-778667"></a>

## SdfLayer::_ProcessIncomingData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1921 · prototype

```
void SdfLayer::_ProcessIncomingData(const SdfAbstractDataPtr & newData,const SdfSchemaBase * newDataSchema,bool processPropertyFields,const DeleteSpecFunc & deleteSpecFunc,const CreateSpecFunc & createSpecFunc,const GetFieldValuesFunc & getFieldValuesFunc,const SetFieldFunc & setFieldFunc,const ErrorFunc & errorFunc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778668"></a>

## SdfLayer::_SetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1937 · prototype

```
void SdfLayer::_SetData(const SdfAbstractDataPtr & newData,const SdfSchemaBase * newDataSchema=nullptr)
```

Комментарий исходника

```
Set _data to match data, calling other primitive setter methods to
provide fine-grained inverses and notification.  If \p data might adhere
to a different schema than this layer's, pass a pointer to it as \p
newDataSchema.  In this case, check to see if fields from \p data are
known to this layer's schema, and if not, omit them and issue a TfError
with SdfAuthoringErrorUnrecognizedFields, but continue to set all other
known fields.
```

<a id="sym-778669"></a>

## SdfLayer::_GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1941 · prototype

```
SdfAbstractDataConstPtr SdfLayer::_GetData() const
```

Комментарий исходника

```
Returns const handle to _data.
```

<a id="sym-778670"></a>

## SdfLayer::_CreateData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1944 · prototype

```
SdfAbstractDataRefPtr SdfLayer::_CreateData() const
```

Комментарий исходника

```
Returns a new SdfAbstractData object for this layer.
```

<a id="sym-778671"></a>

## SdfLayer::_PrimSetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1952 · prototype

```
void SdfLayer::_PrimSetField(const SdfPath & path,const TfToken & fieldName,const T & value,VtValue * oldValue=nullptr,bool useDelegate=true)
```

Комментарий исходника

```
Inverse primitive for setting a single field. The previous value for the
field may be given via \p oldValue. If \p oldValue is non-nullptr, the
VtValue it points to will be moved-from after the function completes. If
\p oldValue is nullptr, the old field value will be retrieved
automatically.
```

<a id="sym-778672"></a>

## SdfLayer::_PrimSetFieldDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1964 · prototype

```
void SdfLayer::_PrimSetFieldDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,const T & value,VtValue * oldValue=nullptr,bool useDelegate=true)
```

Комментарий исходника

```
Inverse primitive for setting a single key in a dict-valued field.  The
previous dictionary value for the field (*not* the individual entry) may
be supplied via \p oldValue. If \p oldValue is non-nullptr, the VtValue
it points to will be moved-from after the function completes. If \p
oldValue is nullptr, the old field value will be retrieved automatically.
```

<a id="sym-778673"></a>

## SdfLayer::_PrimPushChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1973 · prototype

```
void SdfLayer::_PrimPushChild(const SdfPath & parentPath,const TfToken & fieldName,const T & value,bool useDelegate=true)
```

Комментарий исходника

```
Primitive for appending a child to the list of children.
```

<a id="sym-778674"></a>

## SdfLayer::_PrimPopChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1978 · prototype

```
void SdfLayer::_PrimPopChild(const SdfPath & parentPath,const TfToken & fieldName,bool useDelegate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-778675"></a>

## SdfLayer::_MoveSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1985 · prototype

```
bool SdfLayer::_MoveSpec(const SdfPath & oldPath,const SdfPath & newPath)
```

Комментарий исходника

```
Move all the fields at all paths at or below \a oldPath to be
at a corresponding location at or below \a newPath. This does
not update the children fields of the parents of these paths.
```

<a id="sym-778676"></a>

## SdfLayer::_PrimMoveSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1988 · prototype

```
void SdfLayer::_PrimMoveSpec(const SdfPath & oldPath,const SdfPath & newPath,bool useDelegate=true)
```

Комментарий исходника

```
Inverse primitive for moving a spec.
```

<a id="sym-778677"></a>

## SdfLayer::_CreateSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1993 · prototype

```
bool SdfLayer::_CreateSpec(const SdfPath & path,SdfSpecType specType,bool inert)
```

Комментарий исходника

```
Create a new spec of type \p specType at \p path.
Returns true if spec was successfully created, false otherwise.
```

<a id="sym-778678"></a>

## SdfLayer::_DeleteSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 1997 · prototype

```
bool SdfLayer::_DeleteSpec(const SdfPath & path)
```

Комментарий исходника

```
Delete all the fields at or below the specified path. This does
not update the children field of the parent of \a path.
```

<a id="sym-778679"></a>

## SdfLayer::_PrimCreateSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 2000 · prototype

```
void SdfLayer::_PrimCreateSpec(const SdfPath & path,SdfSpecType specType,bool inert,bool useDelegate=true)
```

Комментарий исходника

```
Inverse primitive for deleting a spec.
```

<a id="sym-778680"></a>

## SdfLayer::_PrimDeleteSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 2004 · prototype

```
void SdfLayer::_PrimDeleteSpec(const SdfPath & path,bool inert,bool useDelegate=true)
```

Комментарий исходника

```
Inverse primitive for deleting a spec.
```

<a id="sym-778681"></a>

## SdfLayer::_PrimSetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 2009 · prototype

```
void SdfLayer::_PrimSetTimeSample(const SdfPath & path,double time,const T & value,bool useDelegate=true)
```

Комментарий исходника

```
Inverse primitive for setting time samples.
```

<a id="sym-778682"></a>

## SdfLayer::_TraverseChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layer.h, строка 2016 · prototype

```
void SdfLayer::_TraverseChildren(const SdfPath & path,const TraversalFunction & func)
```

Комментарий исходника

```
Helper method for Traverse. Visits the children of \a path using the
specified \a ChildPolicy.
```

<a id="sym-778683"></a>

## SdfLayerHints::SdfLayerHints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerHints.h, строка 21 · prototype

```
SdfLayerHints::SdfLayerHints()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-778684"></a>

## SdfLayerHints::SdfLayerHints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerHints.h, строка 25 · function

```
SdfLayerHints::SdfLayerHints(bool mightHaveRelocates)
```

AST · строки 25–27

```
26 Инициализирует — : mightHaveRelocates(mightHaveRelocates)
27 Пустое тело функции.
```

<a id="sym-778685"></a>

## SdfLayerOffset::SdfLayerOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 50 · function

```
SdfLayerOffset::SdfLayerOffset(double offset=0.0,double scale=1.0)
```

AST · строки 50–51

```
51 Инициализирует — : _offset(offset), _scale(scale)
51 Пустое тело функции.
```

<a id="sym-778686"></a>

## SdfLayerOffset::GetOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 59 · function

```
double SdfLayerOffset::GetOffset() const
```

AST · строки 59–59

```
59 Возвращает _offset
```

<a id="sym-778687"></a>

## SdfLayerOffset::GetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 62 · function

```
double SdfLayerOffset::GetScale() const
```

AST · строки 62–62

```
62 Возвращает _scale
```

<a id="sym-778688"></a>

## SdfLayerOffset::SetOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 65 · function

```
void SdfLayerOffset::SetOffset(double newOffset)
```

Выполняет присваивание _offset из newOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в _offset значение newOffset
```

<a id="sym-778689"></a>

## SdfLayerOffset::SetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 68 · function

```
void SdfLayerOffset::SetScale(double newScale)
```

Выполняет присваивание _scale из newScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–68

```
68 Записывает в _scale значение newScale
```

<a id="sym-778690"></a>

## SdfLayerOffset::IsIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 74 · function

```
bool SdfLayerOffset::IsIdentity() const
```

AST · строки 74–80

```
76 Если (_offset == 0.0 && _scale == 1.0)
77   Возвращает true
79 Возвращает *this == SdfLayerOffset {}
```

<a id="sym-778691"></a>

## SdfLayerOffset::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 86 · prototype

```
SDF_API bool SdfLayerOffset::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778692"></a>

## SdfLayerOffset::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 90 · prototype

```
SDF_API SdfLayerOffset SdfLayerOffset::GetInverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778693"></a>

## SdfLayerOffset::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 97 · prototype

```
SDF_API size_t SdfLayerOffset::GetHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778694"></a>

## SdfLayerOffset::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 101 · function

```
size_t SdfLayerOffset::Hash::operator ()(const SdfLayerOffset & offset) const
```

Возвращает результат offset.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает offset.GetHash()
```

<a id="sym-778695"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 106 · function

```
size_t hash_value(const SdfLayerOffset & offset)
```

Возвращает результат offset.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–108

```
107 Возвращает offset.GetHash()
```

<a id="sym-778696"></a>

## SdfLayerOffset::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 121 · prototype

```
SDF_API bool SdfLayerOffset::operator ==(const SdfLayerOffset & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778697"></a>

## SdfLayerOffset::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 124 · function

```
bool SdfLayerOffset::operator !=(const SdfLayerOffset & rhs) const
```

AST · строки 124–126

```
125 Возвращает !(*this == rhs)
```

<a id="sym-778698"></a>

## SdfLayerOffset::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 131 · prototype

```
SDF_API bool SdfLayerOffset::operator <(const SdfLayerOffset & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778699"></a>

## SdfLayerOffset::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 134 · function

```
bool SdfLayerOffset::operator >(const SdfLayerOffset & rhs) const
```

AST · строки 134–136

```
135 Возвращает rhs < *this
```

<a id="sym-778700"></a>

## SdfLayerOffset::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 139 · function

```
bool SdfLayerOffset::operator >=(const SdfLayerOffset & rhs) const
```

AST · строки 139–141

```
140 Возвращает !(*this < rhs)
```

<a id="sym-778701"></a>

## SdfLayerOffset::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 144 · function

```
bool SdfLayerOffset::operator <=(const SdfLayerOffset & rhs) const
```

AST · строки 144–146

```
145 Возвращает !(*this > rhs)
```

<a id="sym-778702"></a>

## SdfLayerOffset::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 151 · prototype

```
SDF_API SdfLayerOffset SdfLayerOffset::operator *(const SdfLayerOffset & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778703"></a>

## SdfLayerOffset::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 155 · prototype

```
SDF_API double SdfLayerOffset::operator *(double rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778704"></a>

## SdfLayerOffset::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 159 · prototype

```
SDF_API SdfTimeCode SdfLayerOffset::operator *(const SdfTimeCode & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778705"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerOffset.h, строка 173 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & out,const SdfLayerOffset & layerOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-778706"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 20 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778707"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 22 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(SdfLayerStateDelegateBase)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-778708"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 23 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(SdfSimpleLayerStateDelegate)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-778709"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 24 · prototype

```
TF_DECLARE_WEAK_PTRS(SdfAbstractData)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-778710"></a>

## SdfLayerStateDelegateBase::~SdfLayerStateDelegateBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 47 · prototype

```
SDF_API SdfLayerStateDelegateBase::~SdfLayerStateDelegateBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-778711"></a>

## SdfLayerStateDelegateBase::IsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 50 · prototype

```
SDF_API bool SdfLayerStateDelegateBase::IsDirty()
```

Реализация для этой записи пока не установлена.

<a id="sym-778712"></a>

## SdfLayerStateDelegateBase::SetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 53 · prototype

```
SDF_API void SdfLayerStateDelegateBase::SetField(const SdfPath & path,const TfToken & field,const VtValue & value,VtValue * oldValue=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-778713"></a>

## SdfLayerStateDelegateBase::SetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 60 · prototype

```
SDF_API void SdfLayerStateDelegateBase::SetField(const SdfPath & path,const TfToken & field,const SdfAbstractDataConstValue & value,VtValue * oldValue=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-778714"></a>

## SdfLayerStateDelegateBase::SetFieldDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 67 · prototype

```
SDF_API void SdfLayerStateDelegateBase::SetFieldDictValueByKey(const SdfPath & path,const TfToken & field,const TfToken & keyPath,const VtValue & value,VtValue * oldValue=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-778715"></a>

## SdfLayerStateDelegateBase::SetFieldDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 75 · prototype

```
SDF_API void SdfLayerStateDelegateBase::SetFieldDictValueByKey(const SdfPath & path,const TfToken & field,const TfToken & keyPath,const SdfAbstractDataConstValue & value,VtValue * oldValue=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-778716"></a>

## SdfLayerStateDelegateBase::SetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 83 · prototype

```
SDF_API void SdfLayerStateDelegateBase::SetTimeSample(const SdfPath & path,double time,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778717"></a>

## SdfLayerStateDelegateBase::SetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 89 · prototype

```
SDF_API void SdfLayerStateDelegateBase::SetTimeSample(const SdfPath & path,double time,const SdfAbstractDataConstValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778718"></a>

## SdfLayerStateDelegateBase::CreateSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 95 · prototype

```
SDF_API void SdfLayerStateDelegateBase::CreateSpec(const SdfPath & path,SdfSpecType specType,bool inert)
```

Реализация для этой записи пока не установлена.

<a id="sym-778719"></a>

## SdfLayerStateDelegateBase::DeleteSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 101 · prototype

```
SDF_API void SdfLayerStateDelegateBase::DeleteSpec(const SdfPath & path,bool inert)
```

Реализация для этой записи пока не установлена.

<a id="sym-778720"></a>

## SdfLayerStateDelegateBase::MoveSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 106 · prototype

```
SDF_API void SdfLayerStateDelegateBase::MoveSpec(const SdfPath & oldPath,const SdfPath & newPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-778721"></a>

## SdfLayerStateDelegateBase::PushChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 111 · prototype

```
SDF_API void SdfLayerStateDelegateBase::PushChild(const SdfPath & parentPath,const TfToken & field,const TfToken & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778722"></a>

## SdfLayerStateDelegateBase::PushChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 117 · prototype

```
SDF_API void SdfLayerStateDelegateBase::PushChild(const SdfPath & parentPath,const TfToken & field,const SdfPath & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778723"></a>

## SdfLayerStateDelegateBase::PopChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 123 · prototype

```
SDF_API void SdfLayerStateDelegateBase::PopChild(const SdfPath & parentPath,const TfToken & field,const TfToken & oldValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-778724"></a>

## SdfLayerStateDelegateBase::PopChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 129 · prototype

```
SDF_API void SdfLayerStateDelegateBase::PopChild(const SdfPath & parentPath,const TfToken & field,const SdfPath & oldValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-778725"></a>

## SdfLayerStateDelegateBase::SdfLayerStateDelegateBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 136 · prototype

```
SDF_API SdfLayerStateDelegateBase::SdfLayerStateDelegateBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-778726"></a>

## SdfLayerStateDelegateBase::_GetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 141 · prototype

```
SDF_API SdfLayerHandle SdfLayerStateDelegateBase::_GetLayer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778727"></a>

## SdfLayerStateDelegateBase::_GetLayerData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 146 · prototype

```
SDF_API SdfAbstractDataPtr SdfLayerStateDelegateBase::_GetLayerData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-778728"></a>

## SdfLayerStateDelegateBase::_IsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 150 · prototype

```
bool SdfLayerStateDelegateBase::_IsDirty()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778729"></a>

## SdfLayerStateDelegateBase::_MarkCurrentStateAsClean

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 154 · prototype

```
void SdfLayerStateDelegateBase::_MarkCurrentStateAsClean()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778730"></a>

## SdfLayerStateDelegateBase::_MarkCurrentStateAsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 158 · prototype

```
void SdfLayerStateDelegateBase::_MarkCurrentStateAsDirty()
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778731"></a>

## SdfLayerStateDelegateBase::_OnSetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 162 · prototype

```
void SdfLayerStateDelegateBase::_OnSetLayer(const SdfLayerHandle & layer)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778732"></a>

## SdfLayerStateDelegateBase::_OnSetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 166 · prototype

```
void SdfLayerStateDelegateBase::_OnSetField(const SdfPath & path,const TfToken & fieldName,const VtValue & value)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778733"></a>

## SdfLayerStateDelegateBase::_OnSetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 170 · prototype

```
void SdfLayerStateDelegateBase::_OnSetField(const SdfPath & path,const TfToken & fieldName,const SdfAbstractDataConstValue & value)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778734"></a>

## SdfLayerStateDelegateBase::_OnSetFieldDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 176 · prototype

```
void SdfLayerStateDelegateBase::_OnSetFieldDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,const VtValue & value)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778735"></a>

## SdfLayerStateDelegateBase::_OnSetFieldDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 181 · prototype

```
void SdfLayerStateDelegateBase::_OnSetFieldDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,const SdfAbstractDataConstValue & value)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778736"></a>

## SdfLayerStateDelegateBase::_OnSetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 188 · prototype

```
void SdfLayerStateDelegateBase::_OnSetTimeSample(const SdfPath & path,double time,const VtValue & value)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778737"></a>

## SdfLayerStateDelegateBase::_OnSetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 192 · prototype

```
void SdfLayerStateDelegateBase::_OnSetTimeSample(const SdfPath & path,double time,const SdfAbstractDataConstValue & value)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778738"></a>

## SdfLayerStateDelegateBase::_OnCreateSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 198 · prototype

```
void SdfLayerStateDelegateBase::_OnCreateSpec(const SdfPath & path,SdfSpecType specType,bool inert)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778739"></a>

## SdfLayerStateDelegateBase::_OnDeleteSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 205 · prototype

```
void SdfLayerStateDelegateBase::_OnDeleteSpec(const SdfPath & path,bool inert)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778740"></a>

## SdfLayerStateDelegateBase::_OnMoveSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 210 · prototype

```
void SdfLayerStateDelegateBase::_OnMoveSpec(const SdfPath & oldPath,const SdfPath & newPath)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778741"></a>

## SdfLayerStateDelegateBase::_OnPushChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 215 · prototype

```
void SdfLayerStateDelegateBase::_OnPushChild(const SdfPath & parentPath,const TfToken & fieldName,const TfToken & value)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778742"></a>

## SdfLayerStateDelegateBase::_OnPushChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 221 · prototype

```
void SdfLayerStateDelegateBase::_OnPushChild(const SdfPath & parentPath,const TfToken & fieldName,const SdfPath & value)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778743"></a>

## SdfLayerStateDelegateBase::_OnPopChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 227 · prototype

```
void SdfLayerStateDelegateBase::_OnPopChild(const SdfPath & parentPath,const TfToken & fieldName,const TfToken & oldValue)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778744"></a>

## SdfLayerStateDelegateBase::_OnPopChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 233 · prototype

```
void SdfLayerStateDelegateBase::_OnPopChild(const SdfPath & parentPath,const TfToken & fieldName,const SdfPath & oldValue)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778745"></a>

## SdfLayerStateDelegateBase::_SetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 240 · prototype

```
SDF_API void SdfLayerStateDelegateBase::_SetLayer(const SdfLayerHandle & layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-778746"></a>

## SdfSimpleLayerStateDelegate::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 254 · prototype

```
SDF_API SdfSimpleLayerStateDelegateRefPtr SdfSimpleLayerStateDelegate::New()
```

Реализация для этой записи пока не установлена.

<a id="sym-778747"></a>

## SdfSimpleLayerStateDelegate::SdfSimpleLayerStateDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 258 · prototype

```
SDF_API SdfSimpleLayerStateDelegate::SdfSimpleLayerStateDelegate()
```

Реализация для этой записи пока не установлена.

<a id="sym-778748"></a>

## SdfSimpleLayerStateDelegate::_IsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 262 · prototype

```
SDF_API bool SdfSimpleLayerStateDelegate::_IsDirty()
```

Реализация для этой записи пока не установлена.

<a id="sym-778749"></a>

## SdfSimpleLayerStateDelegate::_MarkCurrentStateAsClean

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 265 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_MarkCurrentStateAsClean()
```

Реализация для этой записи пока не установлена.

<a id="sym-778750"></a>

## SdfSimpleLayerStateDelegate::_MarkCurrentStateAsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 268 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_MarkCurrentStateAsDirty()
```

Реализация для этой записи пока не установлена.

<a id="sym-778751"></a>

## SdfSimpleLayerStateDelegate::_OnSetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 271 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnSetLayer(const SdfLayerHandle & layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-778752"></a>

## SdfSimpleLayerStateDelegate::_OnSetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 275 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnSetField(const SdfPath & path,const TfToken & fieldName,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778753"></a>

## SdfSimpleLayerStateDelegate::_OnSetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 281 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnSetField(const SdfPath & path,const TfToken & fieldName,const SdfAbstractDataConstValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778754"></a>

## SdfSimpleLayerStateDelegate::_OnSetFieldDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 287 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnSetFieldDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778755"></a>

## SdfSimpleLayerStateDelegate::_OnSetFieldDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 294 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnSetFieldDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,const SdfAbstractDataConstValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778756"></a>

## SdfSimpleLayerStateDelegate::_OnSetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 301 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnSetTimeSample(const SdfPath & path,double time,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778757"></a>

## SdfSimpleLayerStateDelegate::_OnSetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 307 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnSetTimeSample(const SdfPath & path,double time,const SdfAbstractDataConstValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778758"></a>

## SdfSimpleLayerStateDelegate::_OnCreateSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 313 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnCreateSpec(const SdfPath & path,SdfSpecType specType,bool inert)
```

Реализация для этой записи пока не установлена.

<a id="sym-778759"></a>

## SdfSimpleLayerStateDelegate::_OnDeleteSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 319 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnDeleteSpec(const SdfPath & path,bool inert)
```

Реализация для этой записи пока не установлена.

<a id="sym-778760"></a>

## SdfSimpleLayerStateDelegate::_OnMoveSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 324 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnMoveSpec(const SdfPath & oldPath,const SdfPath & newPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-778761"></a>

## SdfSimpleLayerStateDelegate::_OnPushChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 329 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnPushChild(const SdfPath & path,const TfToken & fieldName,const TfToken & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778762"></a>

## SdfSimpleLayerStateDelegate::_OnPushChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 335 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnPushChild(const SdfPath & path,const TfToken & fieldName,const SdfPath & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-778763"></a>

## SdfSimpleLayerStateDelegate::_OnPopChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 341 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnPopChild(const SdfPath & path,const TfToken & fieldName,const TfToken & oldValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-778764"></a>

## SdfSimpleLayerStateDelegate::_OnPopChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerStateDelegate.h, строка 347 · prototype

```
SDF_API void SdfSimpleLayerStateDelegate::_OnPopChild(const SdfPath & path,const TfToken & fieldName,const SdfPath & oldValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-778765"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerTree.h, строка 26 · prototype

```
SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778766"></a>

## SdfLayerTree::SdfLayerTree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerTree.h, строка 41 · prototype

```
SdfLayerTree::SdfLayerTree(const SdfLayerTree &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-778767"></a>

## SdfLayerTree::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerTree.h, строка 42 · prototype

```
SdfLayerTree & SdfLayerTree::operator =(const SdfLayerTree &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-778768"></a>

## SdfLayerTree::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerTree.h, строка 47 · prototype

```
SDF_API SdfLayerTreeHandle SdfLayerTree::New(const SdfLayerHandle & layer,const SdfLayerTreeHandleVector & childTrees,const SdfLayerOffset & cumulativeOffset=SdfLayerOffset ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778769"></a>

## SdfLayerTree::GetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerTree.h, строка 52 · prototype

```
SDF_API const SdfLayerHandle & SdfLayerTree::GetLayer() const
```

Комментарий исходника

```
Returns the layer handle this tree node represents.
```

<a id="sym-778770"></a>

## SdfLayerTree::GetOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerTree.h, строка 55 · prototype

```
SDF_API const SdfLayerOffset & SdfLayerTree::GetOffset() const
```

Комментарий исходника

```
Returns the cumulative layer offset from the root of the tree.
```

<a id="sym-778771"></a>

## SdfLayerTree::GetChildTrees

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerTree.h, строка 58 · prototype

```
SDF_API const SdfLayerTreeHandleVector & SdfLayerTree::GetChildTrees() const
```

Комментарий исходника

```
Returns the children of this tree node.
```

<a id="sym-778772"></a>

## SdfLayerTree::SdfLayerTree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerTree.h, строка 61 · prototype

```
SdfLayerTree::SdfLayerTree(const SdfLayerHandle & layer,const SdfLayerTreeHandleVector & childTrees,const SdfLayerOffset & cumulativeOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-778773"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerUtils.h, строка 21 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778774"></a>

## SdfComputeAssetPathRelativeToLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerUtils.h, строка 33 · prototype

```
SDF_API std::string SdfComputeAssetPathRelativeToLayer(const SdfLayerHandle & anchor,const std::string & assetPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-778775"></a>

## SdfResolveAssetPathRelativeToLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/layerUtils.h, строка 41 · prototype

```
SDF_API std::string SdfResolveAssetPathRelativeToLayer(const SdfLayerHandle & anchor,const std::string & assetPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-778776"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 24 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778777"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 25 · prototype

```
SDF_DECLARE_HANDLES(SdfSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-778778"></a>

## Sdf_ListEditor::Sdf_ListEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 35 · prototype

```
Sdf_ListEditor::Sdf_ListEditor(const Sdf_ListEditor &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-778779"></a>

## Sdf_ListEditor::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 36 · prototype

```
Sdf_ListEditor & Sdf_ListEditor::operator =(const Sdf_ListEditor &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-778780"></a>

## Sdf_ListEditor::~Sdf_ListEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 44 · prototype

```
Sdf_ListEditor::~Sdf_ListEditor()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-778781"></a>

## Sdf_ListEditor::GetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 46 · function

```
SdfLayerHandle Sdf_ListEditor::GetLayer() const
```

AST · строки 46–49

```
48 Возвращает _owner ? _owner->GetLayer() : SdfLayerHandle()
```

<a id="sym-778782"></a>

## Sdf_ListEditor::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 51 · function

```
SdfPath Sdf_ListEditor::GetPath() const
```

AST · строки 51–54

```
53 Возвращает _owner ? _owner->GetPath() : SdfPath()
```

<a id="sym-778783"></a>

## Sdf_ListEditor::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 56 · function

```
bool Sdf_ListEditor::IsValid() const
```

AST · строки 56–59

```
58 Возвращает !IsExpired()
```

<a id="sym-778784"></a>

## Sdf_ListEditor::IsExpired

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 61 · function

```
bool Sdf_ListEditor::IsExpired() const
```

Возвращает результат применения оператора ! к _owner.

AST · строки 61–64

```
63 Возвращает !_owner
```

<a id="sym-778785"></a>

## Sdf_ListEditor::HasKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 66 · function

```
bool Sdf_ListEditor::HasKeys() const
```

AST · строки 66–81

```
68 Если (IsExplicit())
69   Возвращает true
71 Иначе
71   Если (IsOrderedOnly())
72     Возвращает !_GetOperations(SdfListOpTypeOrdered).empty()
74   Иначе
75     Возвращает (!_GetOperations(SdfListOpTypeAdded).empty() || !_GetOperations(SdfListOpTypePrepended).empty() || !_GetOperations(SdfListOpTypeAppended).empty() || !_GetOperations(SdfListOpTypeDeleted).empty() || !_GetOperations(SdfListOpTypeOrdered).empty())
```

<a id="sym-778786"></a>

## Sdf_ListEditor::IsExplicit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 83 · prototype

```
bool Sdf_ListEditor::IsExplicit() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778787"></a>

## Sdf_ListEditor::IsOrderedOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 84 · prototype

```
bool Sdf_ListEditor::IsOrderedOnly() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778788"></a>

## Sdf_ListEditor::PermissionToEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 86 · function

```
SdfAllowed Sdf_ListEditor::PermissionToEdit(SdfListOpType op) const
```

AST · строки 86–97

```
88 Если (!_owner)
89   Возвращает SdfAllowed("List editor is expired")
92 Если (!_owner->PermissionToEdit())
93   Возвращает SdfAllowed("Permission denied")
96 Возвращает true
```

<a id="sym-778789"></a>

## Sdf_ListEditor::CopyEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 99 · prototype

```
bool Sdf_ListEditor::CopyEdits(const Sdf_ListEditor & rhs)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778790"></a>

## Sdf_ListEditor::ClearEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 100 · prototype

```
bool Sdf_ListEditor::ClearEdits()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778791"></a>

## Sdf_ListEditor::ClearEditsAndMakeExplicit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 101 · prototype

```
bool Sdf_ListEditor::ClearEditsAndMakeExplicit()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778792"></a>

## Sdf_ListEditor::ModifyItemEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 114 · prototype

```
void Sdf_ListEditor::ModifyItemEdits(const ModifyCallback & cb)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778793"></a>

## Sdf_ListEditor::ApplyEditsToList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 128 · prototype

```
void Sdf_ListEditor::ApplyEditsToList(value_vector_type * vec,const ApplyCallback & cb=ApplyCallback ())
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778794"></a>

## Sdf_ListEditor::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 133 · function

```
size_t Sdf_ListEditor::GetSize(SdfListOpType op) const
```

AST · строки 133–136

```
135 Возвращает _GetOperations(op).size()
```

<a id="sym-778795"></a>

## Sdf_ListEditor::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 139 · function

```
value_type Sdf_ListEditor::Get(SdfListOpType op,size_t i) const
```

AST · строки 139–142

```
141 Возвращает _GetOperations(op)[i]
```

<a id="sym-778796"></a>

## Sdf_ListEditor::GetVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 145 · function

```
value_vector_type Sdf_ListEditor::GetVector(SdfListOpType op) const
```

Возвращает результат _GetOperations с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает _GetOperations(op)
```

<a id="sym-778797"></a>

## Sdf_ListEditor::Count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 152 · function

```
size_t Sdf_ListEditor::Count(SdfListOpType op,const value_type & val) const
```

AST · строки 152–156

```
154 Объявляет — const value_vector_type& ops = _GetOperations(op);
155 Возвращает std::count(ops.begin(), ops.end(), _typePolicy.Canonicalize(val))
```

<a id="sym-778798"></a>

## Sdf_ListEditor::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 160 · function

```
size_t Sdf_ListEditor::Find(SdfListOpType op,const value_type & val) const
```

AST · строки 160–170

```
162 Объявляет — const value_vector_type& vec = _GetOperations(op);
163 Объявляет — typename value_vector_type::const_iterator findIt = std::find(vec.begin(), vec.end(), _typePolicy.Canonicalize(val));
165 Если (findIt != vec.end())
166   Возвращает std::distance(vec.begin(), findIt)
169 Возвращает size_t(-1)
```

<a id="sym-778799"></a>

## Sdf_ListEditor::ReplaceEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 174 · prototype

```
bool Sdf_ListEditor::ReplaceEdits(SdfListOpType op,size_t index,size_t n,const value_vector_type & elems)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778800"></a>

## Sdf_ListEditor::ApplyList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 179 · prototype

```
void Sdf_ListEditor::ApplyList(SdfListOpType op,const Sdf_ListEditor & rhs)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778801"></a>

## Sdf_ListEditor::Sdf_ListEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 182 · function

```
Sdf_ListEditor::Sdf_ListEditor()
```

AST · строки 182–184

```
183 Пустое тело функции.
```

<a id="sym-778802"></a>

## Sdf_ListEditor::Sdf_ListEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 186 · function

```
Sdf_ListEditor::Sdf_ListEditor(const SdfSpecHandle & owner,const TfToken & field,const TypePolicy & typePolicy)
```

AST · строки 186–192

```
188 Инициализирует — : _owner(owner), _field(field), _typePolicy(typePolicy)
191 Пустое тело функции.
```

<a id="sym-778803"></a>

## Sdf_ListEditor::_GetOwner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 194 · function

```
const SdfSpecHandle & Sdf_ListEditor::_GetOwner() const
```

Границы Ctags · строки 194–197

```
196 Возвращает _owner
```

<a id="sym-778804"></a>

## Sdf_ListEditor::_GetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 199 · function

```
const TfToken & Sdf_ListEditor::_GetField() const
```

Границы Ctags · строки 199–202

```
201 Возвращает _field
```

<a id="sym-778805"></a>

## Sdf_ListEditor::_GetTypePolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 204 · function

```
const TypePolicy & Sdf_ListEditor::_GetTypePolicy() const
```

Границы Ctags · строки 204–207

```
206 Возвращает _typePolicy
```

<a id="sym-778806"></a>

## Sdf_ListEditor::_ValidateEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 209 · function

```
bool Sdf_ListEditor::_ValidateEdit(SdfListOpType op,const value_vector_type & oldValues,const value_vector_type & newValues) const
```

AST · строки 209–269

```
228 Объявляет — typename value_vector_type::const_iterator oldValuesTail = oldValues.begin(), newValuesTail = newValues.begin();
231 Объявляет — auto oldEnd = oldValues.end(), newEnd = newValues.end();
232 Цикл с условием — while (oldValuesTail != oldEnd && newValuesTail != newEnd && *oldValuesTail == *newValuesTail)
234   Операция — ++oldValuesTail, ++newValuesTail
237 Цикл — for (auto i = newValuesTail; i != newEnd; ++i)
239   Цикл — for (auto j = newValues.begin(); j != i; ++j)
240     Если (*i == *j)
241       Вызывает TF_CODING_ERROR("Duplicate item '%s' not allowed for " "field '%s' on <%s>", TfStringify(*i).c_str(), _field.GetText(), this->GetPath().GetText())
246       Возвращает false
252 Объявляет — const SdfSchema::FieldDefinition* fieldDef = _owner->GetSchema().GetFieldDefinition(_field);
254 Если (!fieldDef)
255   Вызывает TF_CODING_ERROR("No field definition for field '%s'", _field.GetText())
258 Иначе
259   Цикл — for (auto i = newValuesTail; i != newEnd; ++i)
260     Если (SdfAllowed isValid = fieldDef->IsValidListValue(*i))
261     Иначе
262       Вызывает TF_CODING_ERROR("%s", isValid.GetWhyNot().c_str())
263       Возвращает false
268 Возвращает true
```

<a id="sym-778807"></a>

## Sdf_ListEditor::_OnEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 271 · function

```
void Sdf_ListEditor::_OnEdit(SdfListOpType op,const value_vector_type & oldValues,const value_vector_type & newValues) const
```

AST · строки 271–275

```
274 Пустое тело функции.
```

<a id="sym-778808"></a>

## Sdf_ListEditor::_GetOperations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 277 · prototype

```
const value_vector_type & Sdf_ListEditor::_GetOperations(SdfListOpType op) const
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-778809"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 288 · function

```
std::ostream & operator <<(std::ostream & s,const Sdf_ListEditor<TypePolicy> & x)
```

AST · строки 288–331

```
290 Операция — struct Util { typedef typename Sdf_ListEditor<TypePolicy>::value_vector_type value_vector_type; static void _Write(std::ostream& s, const value_vector_type& v) { s << '['; for (size_t i = 0, n = v.size(); i < n; ++i) { if (i != 0) { s << ", "; } s << v[i]; } s << ']'; } }
307 Если (!x.IsValid())
308   Возвращает s
310 Иначе
310   Если (x.IsExplicit())
311     Вызывает Util::_Write(s, x.GetVector(SdfListOpTypeExplicit))
312     Возвращает s
314   Иначе
315     Операция — s << "{ "
316     Если (!x.IsOrderedOnly())
317       Операция — s << "'added': "
318       Вызывает Util::_Write(s, x.GetVector(SdfListOpTypeAdded))
319       Операция — s << "'prepended': "
320       Вызывает Util::_Write(s, x.GetVector(SdfListOpTypePrepended))
321       Операция — s << "'appended': "
322       Вызывает Util::_Write(s, x.GetVector(SdfListOpTypeAppended))
323       Операция — s << ", 'deleted': "
324       Вызывает Util::_Write(s, x.GetVector(SdfListOpTypeDeleted))
325       Операция — s << ", "
327     Операция — s << "'ordered': "
328     Вызывает Util::_Write(s, x.GetVector(SdfListOpTypeOrdered))
329     Возвращает s << " }"
```

<a id="sym-778810"></a>

## operator <<::Util::_Write

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditor.h, строка 294 · function

```
void operator <<::Util::_Write(std::ostream & s,const value_vector_type & v)
```

AST · строки 294–304

```
296 Операция — s << '['
297 Цикл — for (size_t i = 0, n = v.size(); i < n; ++i)
298   Если (i != 0)
299     Операция — s << ", "
301   Операция — s << v[i]
303 Операция — s << ']'
```

<a id="sym-778811"></a>

## SdfListEditorProxy::SdfListEditorProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 57 · function

```
SdfListEditorProxy::SdfListEditorProxy()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-778812"></a>

## SdfListEditorProxy::SdfListEditorProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 62 · function

```
SdfListEditorProxy::SdfListEditorProxy(const std::shared_ptr<Sdf_ListEditor<TypePolicy>> & listEditor)
```

AST · строки 62–66

```
64 Инициализирует — : _listEditor(listEditor)
65 Пустое тело функции.
```

<a id="sym-778813"></a>

## SdfListEditorProxy::IsExpired

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 69 · function

```
bool SdfListEditorProxy::IsExpired() const
```

AST · строки 69–76

```
71 Если (!_listEditor)
72   Возвращает false
75 Возвращает _listEditor->IsExpired()
```

<a id="sym-778814"></a>

## SdfListEditorProxy::IsExplicit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 80 · function

```
bool SdfListEditorProxy::IsExplicit() const
```

AST · строки 80–83

```
82 Возвращает _Validate() ? _listEditor->IsExplicit() : true
```

<a id="sym-778815"></a>

## SdfListEditorProxy::IsOrderedOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 87 · function

```
bool SdfListEditorProxy::IsOrderedOnly() const
```

AST · строки 87–90

```
89 Возвращает _Validate() ? _listEditor->IsOrderedOnly() : false
```

<a id="sym-778816"></a>

## SdfListEditorProxy::HasKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 95 · function

```
bool SdfListEditorProxy::HasKeys() const
```

AST · строки 95–98

```
97 Возвращает _Validate() ? _listEditor->HasKeys() : true
```

<a id="sym-778817"></a>

## SdfListEditorProxy::ApplyEditsToList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 101 · function

```
void SdfListEditorProxy::ApplyEditsToList(value_vector_type * vec) const
```

AST · строки 101–106

```
103 Если (_Validate())
104   Вызывает _listEditor->ApplyEditsToList(vec, ApplyCallback())
```

<a id="sym-778818"></a>

## SdfListEditorProxy::ApplyEditsToList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 114 · function

```
void SdfListEditorProxy::ApplyEditsToList(value_vector_type * vec,CB callback) const
```

AST · строки 114–119

```
116 Если (_Validate())
117   Вызывает _listEditor->ApplyEditsToList(vec, ApplyCallback(callback))
```

<a id="sym-778819"></a>

## SdfListEditorProxy::CopyItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 128 · function

```
bool SdfListEditorProxy::CopyItems(const This & other)
```

AST · строки 128–132

```
130 Возвращает _Validate() && other._Validate() ? _listEditor->CopyEdits(*other._listEditor) : false
```

<a id="sym-778820"></a>

## SdfListEditorProxy::ClearEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 139 · function

```
bool SdfListEditorProxy::ClearEdits()
```

AST · строки 139–142

```
141 Возвращает _Validate() ? _listEditor->ClearEdits() : false
```

<a id="sym-778821"></a>

## SdfListEditorProxy::ClearEditsAndMakeExplicit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 149 · function

```
bool SdfListEditorProxy::ClearEditsAndMakeExplicit()
```

AST · строки 149–152

```
151 Возвращает _Validate() ? _listEditor->ClearEditsAndMakeExplicit() : false
```

<a id="sym-778822"></a>

## SdfListEditorProxy::ModifyItemEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 158 · function

```
void SdfListEditorProxy::ModifyItemEdits(CB callback)
```

AST · строки 158–163

```
160 Если (_Validate())
161   Вызывает _listEditor->ModifyItemEdits(ModifyCallback(callback))
```

<a id="sym-778823"></a>

## SdfListEditorProxy::ContainsItemEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 168 · function

```
bool SdfListEditorProxy::ContainsItemEdit(const value_type & item,bool onlyAddOrExplicit=false) const
```

AST · строки 168–208

```
171 Если (_Validate())
172   Объявляет — size_t i;
174   Записывает в i значение GetExplicitItems().Find(item)
175   Если (i != size_t(-1))
176     Возвращает true
179   Записывает в i значение GetAddedItems().Find(item)
180   Если (i != size_t(-1))
181     Возвращает true
184   Записывает в i значение GetPrependedItems().Find(item)
185   Если (i != size_t(-1))
186     Возвращает true
189   Записывает в i значение GetAppendedItems().Find(item)
190   Если (i != size_t(-1))
191     Возвращает true
194   Если (!onlyAddOrExplicit)
195     Записывает в i значение GetDeletedItems().Find(item)
196     Если (i != size_t(-1))
197       Возвращает true
200     Записывает в i значение GetOrderedItems().Find(item)
201     Если (i != size_t(-1))
202       Возвращает true
207 Возвращает false
```

<a id="sym-778824"></a>

## SdfListEditorProxy::RemoveItemEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 212 · function

```
void SdfListEditorProxy::RemoveItemEdits(const value_type & item)
```

AST · строки 212–224

```
214 Если (_Validate())
215   Объявляет — SdfChangeBlock block;
217   Вызывает GetExplicitItems().Remove(item)
218   Вызывает GetAddedItems().Remove(item)
219   Вызывает GetPrependedItems().Remove(item)
220   Вызывает GetAppendedItems().Remove(item)
221   Вызывает GetDeletedItems().Remove(item)
222   Вызывает GetOrderedItems().Remove(item)
```

<a id="sym-778825"></a>

## SdfListEditorProxy::ReplaceItemEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 229 · function

```
void SdfListEditorProxy::ReplaceItemEdits(const value_type & oldItem,const value_type & newItem)
```

AST · строки 229–241

```
231 Если (_Validate())
232   Объявляет — SdfChangeBlock block;
234   Вызывает GetExplicitItems().Replace(oldItem, newItem)
235   Вызывает GetAddedItems().Replace(oldItem, newItem)
236   Вызывает GetPrependedItems().Replace(oldItem, newItem)
237   Вызывает GetAppendedItems().Replace(oldItem, newItem)
238   Вызывает GetDeletedItems().Replace(oldItem, newItem)
239   Вызывает GetOrderedItems().Replace(oldItem, newItem)
```

<a id="sym-778826"></a>

## SdfListEditorProxy::GetExplicitItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 244 · function

```
ListProxy SdfListEditorProxy::GetExplicitItems() const
```

Возвращает результат ListProxy с аргументами _listEditor, SdfListOpTypeExplicit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает ListProxy(_listEditor, SdfListOpTypeExplicit)
```

<a id="sym-778827"></a>

## SdfListEditorProxy::GetAddedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 250 · function

```
ListProxy SdfListEditorProxy::GetAddedItems() const
```

Возвращает результат ListProxy с аргументами _listEditor, SdfListOpTypeAdded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает ListProxy(_listEditor, SdfListOpTypeAdded)
```

<a id="sym-778828"></a>

## SdfListEditorProxy::GetPrependedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 256 · function

```
ListProxy SdfListEditorProxy::GetPrependedItems() const
```

Возвращает результат ListProxy с аргументами _listEditor, SdfListOpTypePrepended. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает ListProxy(_listEditor, SdfListOpTypePrepended)
```

<a id="sym-778829"></a>

## SdfListEditorProxy::GetAppendedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 262 · function

```
ListProxy SdfListEditorProxy::GetAppendedItems() const
```

Возвращает результат ListProxy с аргументами _listEditor, SdfListOpTypeAppended. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает ListProxy(_listEditor, SdfListOpTypeAppended)
```

<a id="sym-778830"></a>

## SdfListEditorProxy::GetDeletedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 268 · function

```
ListProxy SdfListEditorProxy::GetDeletedItems() const
```

Возвращает результат ListProxy с аргументами _listEditor, SdfListOpTypeDeleted. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает ListProxy(_listEditor, SdfListOpTypeDeleted)
```

<a id="sym-778831"></a>

## SdfListEditorProxy::GetOrderedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 274 · function

```
ListProxy SdfListEditorProxy::GetOrderedItems() const
```

Возвращает результат ListProxy с аргументами _listEditor, SdfListOpTypeOrdered. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает ListProxy(_listEditor, SdfListOpTypeOrdered)
```

<a id="sym-778832"></a>

## SdfListEditorProxy::GetAddedOrExplicitItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 280 · function

```
value_vector_type SdfListEditorProxy::GetAddedOrExplicitItems() const
```

Возвращает результат GetAppliedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает GetAppliedItems()
```

<a id="sym-778833"></a>

## SdfListEditorProxy::GetAppliedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 292 · function

```
value_vector_type SdfListEditorProxy::GetAppliedItems() const
```

AST · строки 292–299

```
294 Объявляет — value_vector_type result;
295 Если (_Validate())
296   Вызывает _listEditor->ApplyEditsToList(&result)
298 Возвращает result
```

<a id="sym-778834"></a>

## SdfListEditorProxy::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 301 · function

```
void SdfListEditorProxy::Add(const value_type & value)
```

AST · строки 301–314

```
303 Если (_Validate())
304   Если (!_listEditor->IsOrderedOnly())
305     Если (_listEditor->IsExplicit())
306       Вызывает _AddOrReplace(SdfListOpTypeExplicit, value)
308     Иначе
309       Вызывает GetDeletedItems().Remove(value)
310       Вызывает _AddOrReplace(SdfListOpTypeAdded, value)
```

<a id="sym-778835"></a>

## SdfListEditorProxy::Prepend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 316 · function

```
void SdfListEditorProxy::Prepend(const value_type & value)
```

AST · строки 316–329

```
318 Если (_Validate())
319   Если (!_listEditor->IsOrderedOnly())
320     Если (_listEditor->IsExplicit())
321       Вызывает _Prepend(SdfListOpTypeExplicit, value)
323     Иначе
324       Вызывает GetDeletedItems().Remove(value)
325       Вызывает _Prepend(SdfListOpTypePrepended, value)
```

<a id="sym-778836"></a>

## SdfListEditorProxy::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 331 · function

```
void SdfListEditorProxy::Append(const value_type & value)
```

AST · строки 331–344

```
333 Если (_Validate())
334   Если (!_listEditor->IsOrderedOnly())
335     Если (_listEditor->IsExplicit())
336       Вызывает _Append(SdfListOpTypeExplicit, value)
338     Иначе
339       Вызывает GetDeletedItems().Remove(value)
340       Вызывает _Append(SdfListOpTypeAppended, value)
```

<a id="sym-778837"></a>

## SdfListEditorProxy::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 346 · function

```
void SdfListEditorProxy::Remove(const value_type & value)
```

AST · строки 346–359

```
348 Если (_Validate())
349   Если (_listEditor->IsExplicit())
350     Вызывает GetExplicitItems().Remove(value)
352   Иначе
352     Если (!_listEditor->IsOrderedOnly())
353       Вызывает GetAddedItems().Remove(value)
354       Вызывает GetPrependedItems().Remove(value)
355       Вызывает GetAppendedItems().Remove(value)
356       Вызывает _AddIfMissing(SdfListOpTypeDeleted, value)
```

<a id="sym-778838"></a>

## SdfListEditorProxy::Erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 361 · function

```
void SdfListEditorProxy::Erase(const value_type & value)
```

AST · строки 361–375

```
363 Если (_Validate())
364   Если (!_listEditor->IsOrderedOnly())
365     Если (_listEditor->IsExplicit())
366       Вызывает GetExplicitItems().Remove(value)
368     Иначе
369       Вызывает GetAddedItems().Remove(value)
370       Вызывает GetPrependedItems().Remove(value)
371       Вызывает GetAppendedItems().Remove(value)
```

<a id="sym-778839"></a>

## SdfListEditorProxy::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 380 · function

```
SdfListEditorProxy::operator bool() const
```

Границы Ctags · строки 380–383

```
382 Возвращает _listEditor && _listEditor->IsValid()
```

<a id="sym-778840"></a>

## SdfListEditorProxy::_Validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 386 · function

```
bool SdfListEditorProxy::_Validate()
```

AST · строки 386–397

```
388 Если (!_listEditor)
389   Возвращает false
392 Если (IsExpired())
393   Вызывает TF_CODING_ERROR("Accessing expired list editor")
394   Возвращает false
396 Возвращает true
```

<a id="sym-778841"></a>

## SdfListEditorProxy::_Validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 399 · function

```
bool SdfListEditorProxy::_Validate() const
```

AST · строки 399–410

```
401 Если (!_listEditor)
402   Возвращает false
405 Если (IsExpired())
406   Вызывает TF_CODING_ERROR("Accessing expired list editor")
407   Возвращает false
409 Возвращает true
```

<a id="sym-778842"></a>

## SdfListEditorProxy::_AddIfMissing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 412 · function

```
void SdfListEditorProxy::_AddIfMissing(SdfListOpType op,const value_type & value)
```

AST · строки 412–419

```
414 Объявляет — ListProxy proxy(_listEditor, op);
415 Объявляет — size_t index = proxy.Find(value);
416 Если (index == size_t(-1))
417   Вызывает proxy.push_back(value)
```

<a id="sym-778843"></a>

## SdfListEditorProxy::_AddOrReplace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 421 · function

```
void SdfListEditorProxy::_AddOrReplace(SdfListOpType op,const value_type & value)
```

AST · строки 421–431

```
423 Объявляет — ListProxy proxy(_listEditor, op);
424 Объявляет — size_t index = proxy.Find(value);
425 Если (index == size_t(-1))
426   Вызывает proxy.push_back(value)
428 Иначе
428   Если (value != static_cast<value_type>(proxy[index]))
429     Записывает в proxy[index] значение value
```

<a id="sym-778844"></a>

## SdfListEditorProxy::_Prepend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 433 · function

```
void SdfListEditorProxy::_Prepend(SdfListOpType op,const value_type & value)
```

AST · строки 433–443

```
435 Объявляет — ListProxy proxy(_listEditor, op);
436 Объявляет — size_t index = proxy.Find(value);
437 Если (index != 0)
438   Если (index != size_t(-1))
439     Вызывает proxy.Erase(index)
441   Вызывает proxy.insert(proxy.begin(), value)
```

<a id="sym-778845"></a>

## SdfListEditorProxy::_Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 445 · function

```
void SdfListEditorProxy::_Append(SdfListOpType op,const value_type & value)
```

AST · строки 445–455

```
447 Объявляет — ListProxy proxy(_listEditor, op);
448 Объявляет — size_t index = proxy.Find(value);
449 Если (proxy.empty() || (index != proxy.size()-1))
450   Если (index != size_t(-1))
451     Вызывает proxy.Erase(index)
453   Вызывает proxy.push_back(value)
```

<a id="sym-778846"></a>

## Vt_DefaultValueFactory::Invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listEditorProxy.h, строка 467 · prototype

```
Vt_DefaultValueHolder Vt_DefaultValueFactory::Invoke()
```

Явное объявление · строки 467–467

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-778847"></a>

## SdfListOp::CreateExplicit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 79 · prototype

```
SDF_API SdfListOp SdfListOp::CreateExplicit(const ItemVector & explicitItems=ItemVector ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778848"></a>

## SdfListOp::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 85 · prototype

```
SDF_API SdfListOp SdfListOp::Create(const ItemVector & prependedItems=ItemVector (),const ItemVector & appendedItems=ItemVector (),const ItemVector & deletedItems=ItemVector ())
```

Реализация для этой записи пока не установлена.

<a id="sym-778849"></a>

## SdfListOp::SdfListOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 91 · prototype

```
SDF_API SdfListOp::SdfListOp()
```

Комментарий исходника

```
Create an empty ListOp in non-explicit mode.
```

<a id="sym-778850"></a>

## SdfListOp::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 93 · prototype

```
SDF_API void SdfListOp::Swap(SdfListOp<T> & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-778851"></a>

## SdfListOp::HasKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 98 · function

```
bool SdfListOp::HasKeys() const
```

AST · строки 98–110

```
100 Если (IsExplicit())
101   Возвращает true
103 Если (_addedItems.size() != 0 || _prependedItems.size() != 0 || _appendedItems.size() != 0 || _deletedItems.size() != 0)
107   Возвращает true
109 Возвращает _orderedItems.size() != 0
```

<a id="sym-778852"></a>

## SdfListOp::HasItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 113 · prototype

```
SDF_API bool SdfListOp::HasItem(const T & item) const
```

Комментарий исходника

```
Returns \c true if the given item is in any of the item lists.
```

<a id="sym-778853"></a>

## SdfListOp::IsExplicit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 116 · function

```
bool SdfListOp::IsExplicit() const
```

AST · строки 116–119

```
118 Возвращает _isExplicit
```

<a id="sym-778854"></a>

## SdfListOp::GetExplicitItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 122 · function

```
const ItemVector & SdfListOp::GetExplicitItems() const
```

Границы Ctags · строки 122–125

```
124 Возвращает _explicitItems
```

<a id="sym-778855"></a>

## SdfListOp::GetPrependedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 128 · function

```
const ItemVector & SdfListOp::GetPrependedItems() const
```

Границы Ctags · строки 128–131

```
130 Возвращает _prependedItems
```

<a id="sym-778856"></a>

## SdfListOp::GetAppendedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 134 · function

```
const ItemVector & SdfListOp::GetAppendedItems() const
```

Границы Ctags · строки 134–137

```
136 Возвращает _appendedItems
```

<a id="sym-778857"></a>

## SdfListOp::GetDeletedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 140 · function

```
const ItemVector & SdfListOp::GetDeletedItems() const
```

Границы Ctags · строки 140–143

```
142 Возвращает _deletedItems
```

<a id="sym-778858"></a>

## SdfListOp::GetItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 146 · prototype

```
SDF_API const ItemVector & SdfListOp::GetItems(SdfListOpType type) const
```

Комментарий исходника

```
Return the item vector identified by \p type.
```

<a id="sym-778859"></a>

## SdfListOp::GetAppliedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 154 · prototype

```
SDF_API ItemVector SdfListOp::GetAppliedItems() const
```

Комментарий исходника

```
Returns the effective list of items represented by the operations in
this list op. This function should be used to determine the final list
of items added instead of looking at the individual explicit, prepended,
and appended item lists.

This is equivalent to calling ApplyOperations on an empty item vector.
```

<a id="sym-778860"></a>

## SdfListOp::SetExplicitItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 160 · prototype

```
SDF_API bool SdfListOp::SetExplicitItems(const ItemVector & items,std::string * errMsg=nullptr)
```

Комментарий исходника

```
Sets the explicit items. If duplicates are present in \p items,
preserves the first occurence.
Returns true if no duplicates were present, false otherwise. If
duplicates were present, errMsg is set to indicate which item was duplicated.
```

<a id="sym-778861"></a>

## SdfListOp::SetPrependedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 166 · prototype

```
SDF_API bool SdfListOp::SetPrependedItems(const ItemVector & items,std::string * errMsg=nullptr)
```

Комментарий исходника

```
Sets the prepended items. If duplicates are present in \p items,
preserves the first occurence.
Returns true if no duplicates were present, false otherwise. If
duplicates were present, errMsg is set to indicate which item was duplicated.
```

<a id="sym-778862"></a>

## SdfListOp::SetAppendedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 172 · prototype

```
SDF_API bool SdfListOp::SetAppendedItems(const ItemVector & items,std::string * errMsg=nullptr)
```

Комментарий исходника

```
Sets the appended items. If duplicates are present in \p items,
preserves the last occurence.
Returns true if no duplicates were present, false otherwise. If
duplicates were present, errMsg is set to indicate which item was duplicated.
```

<a id="sym-778863"></a>

## SdfListOp::SetDeletedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 178 · prototype

```
SDF_API bool SdfListOp::SetDeletedItems(const ItemVector & items,std::string * errMsg=nullptr)
```

Комментарий исходника

```
Sets the deleted items. If duplicates are present in \p items,
preserves the first occurence.
Returns true if no duplicates were present, false otherwise. If
duplicates were present, errMsg is set to indicate which item was duplicated.
```

<a id="sym-778864"></a>

## SdfListOp::SetItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 184 · prototype

```
SDF_API bool SdfListOp::SetItems(const ItemVector & items,SdfListOpType type,std::string * errMsg=nullptr)
```

Комментарий исходника

```
Sets the item vector for the given operation \p type.
Removes duplicates in \p items if present.
Returns true if no duplicates were present, false otherwise. If
duplicates were present, errMsg is set to indicate which item was duplicated.
```

<a id="sym-778865"></a>

## SdfListOp::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 188 · prototype

```
SDF_API void SdfListOp::Clear()
```

Комментарий исходника

```
Removes all items and changes the list to be non-explicit.
```

<a id="sym-778866"></a>

## SdfListOp::ClearAndMakeExplicit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 191 · prototype

```
SDF_API void SdfListOp::ClearAndMakeExplicit()
```

Комментарий исходника

```
Removes all items and changes the list to be explicit.
```

<a id="sym-778867"></a>

## SdfListOp::ApplyOperations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 204 · prototype

```
SDF_API void SdfListOp::ApplyOperations(ItemVector * vec,const ApplyCallback & cb=ApplyCallback ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778868"></a>

## SdfListOp::ApplyOperations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 219 · prototype

```
SDF_API std::optional<SdfListOp<T>> SdfListOp::ApplyOperations(const SdfListOp<T> & inner) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778869"></a>

## SdfListOp::ModifyOperations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 237 · prototype

```
SDF_API bool SdfListOp::ModifyOperations(const ModifyCallback & callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-778870"></a>

## SdfListOp::ModifyOperations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 242 · prototype

```
SDF_API bool SdfListOp::ModifyOperations(const ModifyCallback & callback,bool unusedRemoveDuplicates)
```

Реализация для этой записи пока не установлена.

<a id="sym-778871"></a>

## SdfListOp::ReplaceOperations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 249 · prototype

```
SDF_API bool SdfListOp::ReplaceOperations(const SdfListOpType op,size_t index,size_t n,const ItemVector & newItems)
```

Реализация для этой записи пока не установлена.

<a id="sym-778872"></a>

## SdfListOp::ComposeOperations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 255 · prototype

```
SDF_API void SdfListOp::ComposeOperations(const SdfListOp<T> & stronger,SdfListOpType op)
```

Реализация для этой записи пока не установлена.

<a id="sym-778873"></a>

## SdfListOp::GetAddedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 259 · function

```
const ItemVector & SdfListOp::GetAddedItems() const
```

Границы Ctags · строки 259–262

```
261 Возвращает _addedItems
```

<a id="sym-778874"></a>

## SdfListOp::GetOrderedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 266 · function

```
const ItemVector & SdfListOp::GetOrderedItems() const
```

Границы Ctags · строки 266–269

```
268 Возвращает _orderedItems
```

<a id="sym-778875"></a>

## SdfListOp::SetAddedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 272 · prototype

```
SDF_API void SdfListOp::SetAddedItems(const ItemVector & items)
```

Комментарий исходника

```
\deprecated The add and reorder operations have been deprecated in favor
of the append and prepend operations.
```

<a id="sym-778876"></a>

## SdfListOp::SetOrderedItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 276 · prototype

```
SDF_API void SdfListOp::SetOrderedItems(const ItemVector & items)
```

Комментарий исходника

```
\deprecated The add and reorder operations have been deprecated in favor
of the append and prepend operations.
```

<a id="sym-778877"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 278 · function

```
size_t hash_value(const SdfListOp & op)
```

Возвращает результат TfHash::Combine с аргументами  op._isExplicit, op._explicitItems, op._addedItems, op._prependedItems, op._appendedItems, op._deletedItems, op._orderedItems . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–288

```
279 Возвращает TfHash::Combine( op._isExplicit, op._explicitItems, op._addedItems, op._prependedItems, op._appendedItems, op._deletedItems, op._orderedItems )
```

<a id="sym-778878"></a>

## SdfListOp::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 290 · function

```
bool SdfListOp::operator ==(const SdfListOp<T> & rhs) const
```

AST · строки 290–298

```
291 Возвращает _isExplicit == rhs._isExplicit && _explicitItems == rhs._explicitItems && _addedItems == rhs._addedItems && _prependedItems == rhs._prependedItems && _appendedItems == rhs._appendedItems && _deletedItems == rhs._deletedItems && _orderedItems == rhs._orderedItems
```

<a id="sym-778879"></a>

## SdfListOp::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 300 · function

```
bool SdfListOp::operator !=(const SdfListOp<T> & rhs) const
```

AST · строки 300–302

```
301 Возвращает !(*this == rhs)
```

<a id="sym-778880"></a>

## SdfListOp::_SetExplicit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 305 · prototype

```
void SdfListOp::_SetExplicit(bool isExplicit)
```

Реализация для этой записи пока не установлена.

<a id="sym-778881"></a>

## SdfListOp::_PrependKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 312 · prototype

```
void SdfListOp::_PrependKeys(const ApplyCallback & cb,_ApplyList * result,_ApplyMap * search) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778882"></a>

## SdfListOp::_AppendKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 314 · prototype

```
void SdfListOp::_AppendKeys(const ApplyCallback & cb,_ApplyList * result,_ApplyMap * search) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778883"></a>

## SdfListOp::_DeleteKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 316 · prototype

```
void SdfListOp::_DeleteKeys(const ApplyCallback & cb,_ApplyList * result,_ApplyMap * search) const
```

Реализация для этой записи пока не установлена.

<a id="sym-778884"></a>

## SdfListOp::_AddKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 321 · prototype

```
void SdfListOp::_AddKeys(SdfListOpType,const ApplyCallback & cb,_ApplyList * result,_ApplyMap * search) const
```

Комментарий исходника

```
\deprecated
Use _PrependKeys or _AppendKeys instead.
```

<a id="sym-778885"></a>

## SdfListOp::_ReorderKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 326 · prototype

```
void SdfListOp::_ReorderKeys(const ApplyCallback & cb,_ApplyList * result,_ApplyMap * search) const
```

Комментарий исходника

```
\deprecated
Use _PrependKeys or _AppendKeys instead.
```

<a id="sym-778886"></a>

## SdfListOp::_ReorderKeysHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 328 · prototype

```
void SdfListOp::_ReorderKeysHelper(ItemVector order,const ApplyCallback & cb,_ApplyList * result,_ApplyMap * search)
```

Реализация для этой записи пока не установлена.

<a id="sym-778887"></a>

## SdfListOp::_MakeUnique

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 333 · prototype

```
bool SdfListOp::_MakeUnique(std::vector<T> & items,bool reverse=false,std::string * errMsg=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-778888"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 352 · function

```
void swap(SdfListOp<T> & x,SdfListOp<T> & y)
```

Передаёт управление x.Swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает x.Swap(y)
```

<a id="sym-778889"></a>

## SdfApplyListOrdering

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 361 · prototype

```
SDF_API void SdfApplyListOrdering(std::vector<ItemType> * v,const std::vector<ItemType> & order)
```

Реализация для этой записи пока не установлена.

<a id="sym-778890"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listOp.h, строка 368 · prototype

```
SDF_API std::ostream & operator <<(std::ostream &,const SdfListOp<T> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-778891"></a>

## SdfListProxy::_ItemProxy::_ItemProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 52 · function

```
SdfListProxy::_ItemProxy::_ItemProxy(This * owner,size_t index)
```

AST · строки 52–56

```
52 Инициализирует — : _owner(owner), _index(index)
54 Пустое тело функции.
```

<a id="sym-778892"></a>

## SdfListProxy::_ItemProxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 58 · function

```
_ItemProxy & SdfListProxy::_ItemProxy::operator =(const _ItemProxy & x)
```

Границы Ctags · строки 58–61

```
59 Вызывает _owner->_Edit(_index, 1, value_vector_type(1, x))
60 Возвращает *this
```

<a id="sym-778893"></a>

## SdfListProxy::_ItemProxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 63 · function

```
_ItemProxy & SdfListProxy::_ItemProxy::operator =(const value_type & x)
```

Границы Ctags · строки 63–66

```
64 Вызывает _owner->_Edit(_index, 1, value_vector_type(1, x))
65 Возвращает *this
```

<a id="sym-778894"></a>

## SdfListProxy::_ItemProxy::operator value_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 68 · function

```
SdfListProxy::_ItemProxy::operator value_type() const
```

Возвращает результат _owner->_Get с аргументами _index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 68–70

```
69 Возвращает _owner->_Get(_index)
```

<a id="sym-778895"></a>

## SdfListProxy::_ItemProxy::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 74 · function

```
bool SdfListProxy::_ItemProxy::operator ==(const value_type & x) const
```

AST · строки 74–76

```
75 Возвращает _owner->_Get(_index) == x
```

<a id="sym-778896"></a>

## SdfListProxy::_ItemProxy::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 78 · function

```
bool SdfListProxy::_ItemProxy::operator !=(const value_type & x) const
```

AST · строки 78–80

```
79 Возвращает !(*this == x)
```

<a id="sym-778897"></a>

## SdfListProxy::_ItemProxy::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 82 · function

```
bool SdfListProxy::_ItemProxy::operator <(const value_type & x) const
```

AST · строки 82–84

```
83 Возвращает _owner->_Get(_index) < x
```

<a id="sym-778898"></a>

## SdfListProxy::_ItemProxy::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 86 · function

```
bool SdfListProxy::_ItemProxy::operator >(const value_type & x) const
```

AST · строки 86–88

```
87 Возвращает x < value_type(*this)
```

<a id="sym-778899"></a>

## SdfListProxy::_ItemProxy::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 90 · function

```
bool SdfListProxy::_ItemProxy::operator >=(const value_type & x) const
```

AST · строки 90–92

```
91 Возвращает !(*this < x)
```

<a id="sym-778900"></a>

## SdfListProxy::_ItemProxy::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 94 · function

```
bool SdfListProxy::_ItemProxy::operator <=(const value_type & x) const
```

AST · строки 94–96

```
95 Возвращает !(x < value_type(*this))
```

<a id="sym-778901"></a>

## SdfListProxy::_GetHelper::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 108 · function

```
result_type SdfListProxy::_GetHelper::operator ()(This * owner,size_t index) const
```

Возвращает результат _ItemProxy с аргументами owner, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–110

```
109 Возвращает _ItemProxy(owner, index)
```

<a id="sym-778902"></a>

## SdfListProxy::_ConstGetHelper::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 116 · function

```
result_type SdfListProxy::_ConstGetHelper::operator ()(const This * owner,size_t index) const
```

Возвращает результат owner->_Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–118

```
117 Возвращает owner->_Get(index)
```

<a id="sym-778903"></a>

## SdfListProxy::_Iterator::_PtrProxy::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 127 · function

```
std::add_pointer_t<typename GetItem::result_type> SdfListProxy::_Iterator::_PtrProxy::operator ->()
```

Возвращает результат std::addressof с аргументами _result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–129

```
128 Возвращает std::addressof(_result)
```

<a id="sym-778904"></a>

## SdfListProxy::_Iterator::_PtrProxy::_PtrProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 132 · function

```
SdfListProxy::_Iterator::_PtrProxy::_PtrProxy(std::add_const_t<std::add_lvalue_reference_t<typename GetItem::result_type>> result)
```

AST · строки 132–136

```
136 Инициализирует — : _result(result)
136 Пустое тело функции.
```

<a id="sym-778905"></a>

## SdfListProxy::_Iterator::_Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 155 · prototype

```
SdfListProxy::_Iterator::_Iterator()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-778906"></a>

## SdfListProxy::_Iterator::_Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 157 · function

```
SdfListProxy::_Iterator::_Iterator(Owner owner,size_t index)
```

AST · строки 157–160

```
157 Инициализирует — : _owner(owner), _index(index)
158 Пустое тело функции.
```

<a id="sym-778907"></a>

## SdfListProxy::_Iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 162 · function

```
reference SdfListProxy::_Iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает dereference()
```

<a id="sym-778908"></a>

## SdfListProxy::_Iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 163 · function

```
pointer SdfListProxy::_Iterator::operator ->() const
```

AST · строки 163–163

```
163 Возвращает pointer(dereference())
```

<a id="sym-778909"></a>

## SdfListProxy::_Iterator::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 164 · function

```
reference SdfListProxy::_Iterator::operator [](const difference_type index) const
```

AST · строки 164–168

```
165 Объявляет — This advanced(*this);
166 Вызывает advanced.advance(index)
167 Возвращает advanced.dereference()
```

<a id="sym-778910"></a>

## SdfListProxy::_Iterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 170 · function

```
difference_type SdfListProxy::_Iterator::operator -(const This & other) const
```

AST · строки 170–172

```
171 Возвращает -distance_to(other)
```

<a id="sym-778911"></a>

## SdfListProxy::_Iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 174 · function

```
This & SdfListProxy::_Iterator::operator ++()
```

Границы Ctags · строки 174–177

```
175 Вызывает increment()
176 Возвращает *this
```

<a id="sym-778912"></a>

## SdfListProxy::_Iterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 179 · function

```
This & SdfListProxy::_Iterator::operator --()
```

Границы Ctags · строки 179–182

```
180 Вызывает decrement()
181 Возвращает *this
```

<a id="sym-778913"></a>

## SdfListProxy::_Iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 184 · function

```
This SdfListProxy::_Iterator::operator ++(int)
```

AST · строки 184–188

```
185 Объявляет — This result(*this);
186 Вызывает increment()
187 Возвращает result
```

<a id="sym-778914"></a>

## SdfListProxy::_Iterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 190 · function

```
This SdfListProxy::_Iterator::operator --(int)
```

AST · строки 190–194

```
191 Объявляет — This result(*this);
192 Вызывает decrement()
193 Возвращает result
```

<a id="sym-778915"></a>

## SdfListProxy::_Iterator::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 196 · function

```
This SdfListProxy::_Iterator::operator +(const difference_type increment) const
```

AST · строки 196–200

```
197 Объявляет — This result(*this);
198 Вызывает result.advance(increment)
199 Возвращает result
```

<a id="sym-778916"></a>

## SdfListProxy::_Iterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 202 · function

```
This SdfListProxy::_Iterator::operator -(const difference_type decrement) const
```

AST · строки 202–206

```
203 Объявляет — This result(*this);
204 Вызывает result.advance(-decrement)
205 Возвращает result
```

<a id="sym-778917"></a>

## SdfListProxy::_Iterator::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 208 · function

```
This & SdfListProxy::_Iterator::operator +=(const difference_type increment)
```

Границы Ctags · строки 208–211

```
209 Вызывает advance(increment)
210 Возвращает *this
```

<a id="sym-778918"></a>

## SdfListProxy::_Iterator::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 213 · function

```
This & SdfListProxy::_Iterator::operator -=(const difference_type decrement)
```

Границы Ctags · строки 213–216

```
214 Вызывает advance(-decrement)
215 Возвращает *this
```

<a id="sym-778919"></a>

## SdfListProxy::_Iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 218 · function

```
bool SdfListProxy::_Iterator::operator ==(const This & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–220

```
219 Возвращает equal(other)
```

<a id="sym-778920"></a>

## SdfListProxy::_Iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 222 · function

```
bool SdfListProxy::_Iterator::operator !=(const This & other) const
```

AST · строки 222–224

```
223 Возвращает !equal(other)
```

<a id="sym-778921"></a>

## SdfListProxy::_Iterator::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 226 · function

```
bool SdfListProxy::_Iterator::operator <(const This & other) const
```

AST · строки 226–229

```
227 Вызывает TF_DEV_AXIOM(_owner == other._owner)
228 Возвращает _index < other._index
```

<a id="sym-778922"></a>

## SdfListProxy::_Iterator::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 231 · function

```
bool SdfListProxy::_Iterator::operator <=(const This & other) const
```

AST · строки 231–234

```
232 Вызывает TF_DEV_AXIOM(_owner == other._owner)
233 Возвращает _index <= other._index
```

<a id="sym-778923"></a>

## SdfListProxy::_Iterator::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 236 · function

```
bool SdfListProxy::_Iterator::operator >(const This & other) const
```

AST · строки 236–239

```
237 Вызывает TF_DEV_AXIOM(_owner == other._owner)
238 Возвращает _index > other._index
```

<a id="sym-778924"></a>

## SdfListProxy::_Iterator::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 241 · function

```
bool SdfListProxy::_Iterator::operator >=(const This & other) const
```

AST · строки 241–244

```
242 Вызывает TF_DEV_AXIOM(_owner == other._owner)
243 Возвращает _index >= other._index
```

<a id="sym-778925"></a>

## SdfListProxy::_Iterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 248 · function

```
reference SdfListProxy::_Iterator::dereference() const
```

Возвращает результат _getItem с аргументами _owner, _index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–250

```
249 Возвращает _getItem(_owner, _index)
```

<a id="sym-778926"></a>

## SdfListProxy::_Iterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 252 · function

```
bool SdfListProxy::_Iterator::equal(const This & other) const
```

AST · строки 252–259

```
253 Если (_owner != other._owner)
254   Вызывает TF_CODING_ERROR("Comparing SdfListProxy iterators from " "different proxies!")
256   Возвращает false
258 Возвращает _index == other._index
```

<a id="sym-778927"></a>

## SdfListProxy::_Iterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 261 · function

```
void SdfListProxy::_Iterator::increment()
```

AST · строки 261–263

```
262 Операция — ++_index
```

<a id="sym-778928"></a>

## SdfListProxy::_Iterator::decrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 265 · function

```
void SdfListProxy::_Iterator::decrement()
```

AST · строки 265–267

```
266 Операция — --_index
```

<a id="sym-778929"></a>

## SdfListProxy::_Iterator::advance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 269 · function

```
void SdfListProxy::_Iterator::advance(difference_type n)
```

AST · строки 269–271

```
270 Обновляет _index операцией += с n
```

<a id="sym-778930"></a>

## SdfListProxy::_Iterator::distance_to

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 273 · function

```
difference_type SdfListProxy::_Iterator::distance_to(const This & other) const
```

AST · строки 273–275

```
274 Возвращает other._index - _index
```

<a id="sym-778931"></a>

## SdfListProxy::SdfListProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 293 · function

```
SdfListProxy::SdfListProxy(SdfListOpType op)
```

AST · строки 293–296

```
293 Инициализирует — : _op(op)
295 Пустое тело функции.
```

<a id="sym-778932"></a>

## SdfListProxy::SdfListProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 300 · function

```
SdfListProxy::SdfListProxy(const std::shared_ptr<Sdf_ListEditor<TypePolicy>> & editor,SdfListOpType op)
```

AST · строки 300–305

```
301 Инициализирует — : _listEditor(editor), _op(op)
304 Пустое тело функции.
```

<a id="sym-778933"></a>

## SdfListProxy::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 308 · function

```
iterator SdfListProxy::begin()
```

AST · строки 308–310

```
309 Возвращает iterator(_GetThis(), 0)
```

<a id="sym-778934"></a>

## SdfListProxy::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 312 · function

```
iterator SdfListProxy::end()
```

AST · строки 312–314

```
313 Возвращает iterator(_GetThis(), _GetSize())
```

<a id="sym-778935"></a>

## SdfListProxy::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 317 · function

```
reverse_iterator SdfListProxy::rbegin()
```

AST · строки 317–319

```
318 Возвращает reverse_iterator(end())
```

<a id="sym-778936"></a>

## SdfListProxy::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 321 · function

```
reverse_iterator SdfListProxy::rend()
```

AST · строки 321–323

```
322 Возвращает reverse_iterator(begin())
```

<a id="sym-778937"></a>

## SdfListProxy::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 326 · function

```
const_iterator SdfListProxy::begin() const
```

AST · строки 326–328

```
327 Возвращает const_iterator(_GetThis(), 0)
```

<a id="sym-778938"></a>

## SdfListProxy::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 330 · function

```
const_iterator SdfListProxy::end() const
```

AST · строки 330–332

```
331 Возвращает const_iterator(_GetThis(), _GetSize())
```

<a id="sym-778939"></a>

## SdfListProxy::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 335 · function

```
const_reverse_iterator SdfListProxy::rbegin() const
```

AST · строки 335–337

```
336 Возвращает const_reverse_iterator(end())
```

<a id="sym-778940"></a>

## SdfListProxy::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 340 · function

```
const_reverse_iterator SdfListProxy::rend() const
```

AST · строки 340–342

```
341 Возвращает const_reverse_iterator(begin())
```

<a id="sym-778941"></a>

## SdfListProxy::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 345 · function

```
size_t SdfListProxy::size() const
```

AST · строки 345–347

```
346 Возвращает _Validate() ? _GetSize() : 0
```

<a id="sym-778942"></a>

## SdfListProxy::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 350 · function

```
bool SdfListProxy::empty() const
```

AST · строки 350–352

```
351 Возвращает size() == 0
```

<a id="sym-778943"></a>

## SdfListProxy::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 355 · function

```
reference SdfListProxy::operator [](size_t n)
```

AST · строки 355–357

```
356 Возвращает reference(_GetThis(), n)
```

<a id="sym-778944"></a>

## SdfListProxy::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 360 · function

```
value_type SdfListProxy::operator [](size_t n) const
```

Возвращает результат _Get с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–362

```
361 Возвращает _Get(n)
```

<a id="sym-778945"></a>

## SdfListProxy::front

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 365 · function

```
reference SdfListProxy::front()
```

AST · строки 365–367

```
366 Возвращает reference(_GetThis(), 0)
```

<a id="sym-778946"></a>

## SdfListProxy::back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 370 · function

```
reference SdfListProxy::back()
```

AST · строки 370–372

```
371 Возвращает reference(_GetThis(), _GetSize() - 1)
```

<a id="sym-778947"></a>

## SdfListProxy::front

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 375 · function

```
value_type SdfListProxy::front() const
```

Возвращает результат _Get с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–377

```
376 Возвращает _Get(0)
```

<a id="sym-778948"></a>

## SdfListProxy::back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 380 · function

```
value_type SdfListProxy::back() const
```

AST · строки 380–382

```
381 Возвращает _Get(_GetSize() - 1)
```

<a id="sym-778949"></a>

## SdfListProxy::push_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 385 · function

```
void SdfListProxy::push_back(const value_type & elem)
```

AST · строки 385–387

```
386 Вызывает _Edit(_GetSize(), 0, value_vector_type(1, elem))
```

<a id="sym-778950"></a>

## SdfListProxy::pop_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 390 · function

```
void SdfListProxy::pop_back()
```

AST · строки 390–392

```
391 Вызывает _Edit(_GetSize() - 1, 1, value_vector_type())
```

<a id="sym-778951"></a>

## SdfListProxy::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 395 · function

```
iterator SdfListProxy::insert(iterator pos,const value_type & x)
```

AST · строки 395–398

```
396 Вызывает _Edit(pos - iterator(this, 0), 0, value_vector_type(1, x))
397 Возвращает pos
```

<a id="sym-778952"></a>

## SdfListProxy::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 403 · function

```
void SdfListProxy::insert(iterator pos,InputIterator f,InputIterator l)
```

AST · строки 403–405

```
404 Вызывает _Edit(pos - iterator(this, 0), 0, value_vector_type(f, l))
```

<a id="sym-778953"></a>

## SdfListProxy::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 408 · function

```
void SdfListProxy::erase(iterator pos)
```

AST · строки 408–410

```
409 Вызывает _Edit(pos - iterator(this, 0), 1, value_vector_type())
```

<a id="sym-778954"></a>

## SdfListProxy::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 413 · function

```
void SdfListProxy::erase(iterator f,iterator l)
```

AST · строки 413–415

```
414 Вызывает _Edit(f - iterator(this, 0), l - f, value_vector_type())
```

<a id="sym-778955"></a>

## SdfListProxy::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 418 · function

```
void SdfListProxy::clear()
```

AST · строки 418–420

```
419 Вызывает _Edit(0, _GetSize(), value_vector_type())
```

<a id="sym-778956"></a>

## SdfListProxy::resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 426 · function

```
void SdfListProxy::resize(size_t n,const value_type & t=value_type ())
```

AST · строки 426–434

```
427 Объявляет — size_t s = _GetSize();
428 Если (n > s)
429   Вызывает _Edit(s, 0, value_vector_type(n - s, t))
431 Иначе
431   Если (n < s)
432     Вызывает _Edit(n, s - n, value_vector_type())
```

<a id="sym-778957"></a>

## SdfListProxy::operator value_vector_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 437 · function

```
SdfListProxy::operator value_vector_type() const
```

Границы Ctags · строки 437–439

```
438 Возвращает _listEditor ? _listEditor->GetVector(_op) : value_vector_type()
```

<a id="sym-778958"></a>

## SdfListProxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 444 · function

```
This & SdfListProxy::operator =(const SdfListProxy<T2> & other)
```

Границы Ctags · строки 444–447

```
445 Вызывает _Edit(0, _GetSize(), static_cast<value_vector_type>(other))
446 Возвращает *this
```

<a id="sym-778959"></a>

## SdfListProxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 450 · function

```
This & SdfListProxy::operator =(const value_vector_type & other)
```

Границы Ctags · строки 450–453

```
451 Вызывает _Edit(0, _GetSize(), other)
452 Возвращает *this
```

<a id="sym-778960"></a>

## SdfListProxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 457 · function

```
This & SdfListProxy::operator =(const std::vector<Y> & v)
```

Границы Ctags · строки 457–460

```
458 Вызывает _Edit(0, _GetSize(), value_vector_type(v.begin(), v.end()))
459 Возвращает *this
```

<a id="sym-778961"></a>

## SdfListProxy::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 464 · function

```
bool SdfListProxy::operator ==(const SdfListProxy<T2> & y) const
```

AST · строки 464–466

```
465 Возвращает value_vector_type(*this) == value_vector_type(y)
```

<a id="sym-778962"></a>

## SdfListProxy::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 470 · function

```
bool SdfListProxy::operator !=(const SdfListProxy<T2> & y) const
```

AST · строки 470–472

```
471 Возвращает !(*this == y)
```

<a id="sym-778963"></a>

## SdfListProxy::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 476 · function

```
bool SdfListProxy::operator <(const SdfListProxy<T2> & y) const
```

AST · строки 476–478

```
477 Возвращает value_vector_type(*this) < value_vector_type(y)
```

<a id="sym-778964"></a>

## SdfListProxy::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 482 · function

```
bool SdfListProxy::operator <=(const SdfListProxy<T2> & y) const
```

AST · строки 482–484

```
483 Возвращает value_vector_type(*this) <= value_vector_type(y)
```

<a id="sym-778965"></a>

## SdfListProxy::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 488 · function

```
bool SdfListProxy::operator >(const SdfListProxy<T2> & y) const
```

AST · строки 488–490

```
489 Возвращает !(*this <= y)
```

<a id="sym-778966"></a>

## SdfListProxy::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 494 · function

```
bool SdfListProxy::operator >=(const SdfListProxy<T2> & y) const
```

AST · строки 494–496

```
495 Возвращает !(*this < y)
```

<a id="sym-778967"></a>

## SdfListProxy::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 499 · function

```
bool SdfListProxy::operator ==(const value_vector_type & y) const
```

AST · строки 499–501

```
500 Возвращает value_vector_type(*this) == y
```

<a id="sym-778968"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 504 · function

```
bool operator ==(const value_vector_type & x,const SdfListProxy & y)
```

Результат определяет оператор == для левого операнда y и правого операнда x.

AST · строки 504–506

```
505 Возвращает y == x
```

<a id="sym-778969"></a>

## SdfListProxy::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 509 · function

```
bool SdfListProxy::operator !=(const value_vector_type & y) const
```

AST · строки 509–511

```
510 Возвращает !(*this == y)
```

<a id="sym-778970"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 514 · function

```
bool operator !=(const value_vector_type & x,const SdfListProxy & y)
```

Результат определяет оператор != для левого операнда y и правого операнда x.

AST · строки 514–516

```
515 Возвращает y != x
```

<a id="sym-778971"></a>

## SdfListProxy::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 519 · function

```
bool SdfListProxy::operator <(const value_vector_type & y) const
```

AST · строки 519–521

```
520 Возвращает value_vector_type(*this) < y
```

<a id="sym-778972"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 524 · function

```
bool operator <(const value_vector_type & x,const SdfListProxy & y)
```

AST · строки 524–526

```
525 Возвращает x < value_vector_type(y)
```

<a id="sym-778973"></a>

## SdfListProxy::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 529 · function

```
bool SdfListProxy::operator >(const value_vector_type & y) const
```

AST · строки 529–531

```
530 Возвращает value_vector_type(*this) > y
```

<a id="sym-778974"></a>

## operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 534 · function

```
bool operator >(const value_vector_type & x,const SdfListProxy & y)
```

AST · строки 534–536

```
535 Возвращает x > value_vector_type(y)
```

<a id="sym-778975"></a>

## SdfListProxy::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 539 · function

```
bool SdfListProxy::operator <=(const value_vector_type & y) const
```

AST · строки 539–541

```
540 Возвращает !(*this > y)
```

<a id="sym-778976"></a>

## operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 544 · function

```
bool operator <=(const value_vector_type & x,const SdfListProxy & y)
```

AST · строки 544–546

```
545 Возвращает x <= value_vector_type(y)
```

<a id="sym-778977"></a>

## SdfListProxy::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 549 · function

```
bool SdfListProxy::operator >=(const value_vector_type & y) const
```

AST · строки 549–551

```
550 Возвращает !(*this < y)
```

<a id="sym-778978"></a>

## operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 554 · function

```
bool operator >=(const value_vector_type & x,const SdfListProxy & y)
```

AST · строки 554–556

```
555 Возвращает x >= value_vector_type(y)
```

<a id="sym-778979"></a>

## SdfListProxy::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 560 · function

```
SdfListProxy::operator bool() const
```

Границы Ctags · строки 560–563

```
562 Возвращает _listEditor && _listEditor->IsValid() && _IsRelevant()
```

<a id="sym-778980"></a>

## SdfListProxy::GetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 568 · function

```
SdfLayerHandle SdfListProxy::GetLayer() const
```

AST · строки 568–571

```
570 Возвращает _listEditor ? _listEditor->GetLayer() : SdfLayerHandle()
```

<a id="sym-778981"></a>

## SdfListProxy::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 574 · function

```
SdfPath SdfListProxy::GetPath() const
```

AST · строки 574–577

```
576 Возвращает _listEditor ? _listEditor->GetPath() : SdfPath()
```

<a id="sym-778982"></a>

## SdfListProxy::IsExpired

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 580 · function

```
bool SdfListProxy::IsExpired() const
```

AST · строки 580–583

```
582 Возвращает _listEditor && _listEditor->IsExpired()
```

<a id="sym-778983"></a>

## SdfListProxy::Count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 585 · function

```
size_t SdfListProxy::Count(const value_type & value) const
```

AST · строки 585–588

```
587 Возвращает (_Validate() ? _listEditor->Count(_op, value) : 0)
```

<a id="sym-778984"></a>

## SdfListProxy::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 592 · function

```
size_t SdfListProxy::Find(const value_type & value) const
```

AST · строки 592–595

```
594 Возвращает (_Validate() ? _listEditor->Find(_op, value) : invalidIndex)
```

<a id="sym-778985"></a>

## SdfListProxy::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 597 · function

```
void SdfListProxy::Insert(int index,const value_type & value)
```

AST · строки 597–603

```
599 Если (index == -1)
600   Записывает в index значение static_cast<int>(_GetSize())
602 Вызывает _Edit(index, 0, value_vector_type(1, value))
```

<a id="sym-778986"></a>

## SdfListProxy::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 605 · function

```
void SdfListProxy::Remove(const value_type & value)
```

AST · строки 605–616

```
607 Объявляет — size_t index = Find(value);
608 Если (index != invalidIndex)
609   Вызывает Erase(index)
611 Иначе
614   Вызывает _Edit(_GetSize(), 0, value_vector_type())
```

<a id="sym-778987"></a>

## SdfListProxy::Replace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 618 · function

```
void SdfListProxy::Replace(const value_type & oldValue,const value_type & newValue)
```

AST · строки 618–629

```
620 Объявляет — size_t index = Find(oldValue);
621 Если (index != size_t(-1))
622   Вызывает _Edit(index, 1, value_vector_type(1, newValue))
624 Иначе
627   Вызывает _Edit(_GetSize(), 0, value_vector_type())
```

<a id="sym-778988"></a>

## SdfListProxy::Erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 631 · function

```
void SdfListProxy::Erase(size_t index)
```

AST · строки 631–634

```
633 Вызывает _Edit(index, 1, value_vector_type())
```

<a id="sym-778989"></a>

## SdfListProxy::ApplyList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 637 · function

```
void SdfListProxy::ApplyList(const SdfListProxy & list)
```

AST · строки 637–642

```
639 Если (_Validate() && list._Validate())
640   Вызывает _listEditor->ApplyList(_op, *list._listEditor)
```

<a id="sym-778990"></a>

## SdfListProxy::ApplyEditsToList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 645 · function

```
void SdfListProxy::ApplyEditsToList(value_vector_type * vec)
```

AST · строки 645–650

```
647 Если (_Validate())
648   Вызывает _listEditor->ApplyEditsToList(vec)
```

<a id="sym-778991"></a>

## SdfListProxy::ModifyItemEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 663 · function

```
void SdfListProxy::ModifyItemEdits(CB callback)
```

AST · строки 663–668

```
665 Если (_Validate())
666   Вызывает _listEditor->ModifyItemEdits(std::forward<CB>(callback))
```

<a id="sym-778992"></a>

## SdfListProxy::_Validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 671 · function

```
bool SdfListProxy::_Validate()
```

AST · строки 671–682

```
673 Если (!_listEditor)
674   Возвращает false
677 Если (IsExpired())
678   Вызывает TF_CODING_ERROR("Accessing expired list editor")
679   Возвращает false
681 Возвращает true
```

<a id="sym-778993"></a>

## SdfListProxy::_Validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 684 · function

```
bool SdfListProxy::_Validate() const
```

AST · строки 684–695

```
686 Если (!_listEditor)
687   Возвращает false
690 Если (IsExpired())
691   Вызывает TF_CODING_ERROR("Accessing expired list editor")
692   Возвращает false
694 Возвращает true
```

<a id="sym-778994"></a>

## SdfListProxy::_GetThis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 697 · function

```
This * SdfListProxy::_GetThis()
```

AST · строки 697–700

```
699 Возвращает _Validate() ? this : NULL
```

<a id="sym-778995"></a>

## SdfListProxy::_GetThis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 702 · function

```
const This * SdfListProxy::_GetThis() const
```

AST · строки 702–705

```
704 Возвращает _Validate() ? this : NULL
```

<a id="sym-778996"></a>

## SdfListProxy::_IsRelevant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 707 · function

```
bool SdfListProxy::_IsRelevant() const
```

AST · строки 707–718

```
709 Если (_listEditor->IsExplicit())
710   Возвращает _op == SdfListOpTypeExplicit
712 Иначе
712   Если (_listEditor->IsOrderedOnly())
713     Возвращает _op == SdfListOpTypeOrdered
715   Иначе
716     Возвращает _op != SdfListOpTypeExplicit
```

<a id="sym-778997"></a>

## SdfListProxy::_GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 720 · function

```
size_t SdfListProxy::_GetSize() const
```

AST · строки 720–723

```
722 Возвращает _listEditor ? _listEditor->GetSize(_op) : 0
```

<a id="sym-778998"></a>

## SdfListProxy::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 725 · function

```
value_type SdfListProxy::_Get(size_t n) const
```

AST · строки 725–728

```
727 Возвращает _Validate() ? _listEditor->Get(_op, n) : value_type()
```

<a id="sym-778999"></a>

## SdfListProxy::_Edit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/listProxy.h, строка 730 · function

```
void SdfListProxy::_Edit(size_t index,size_t n,const value_vector_type & elems)
```

AST · строки 730–750

```
732 Если (_Validate())
735   Если (n == 0 && elems.empty())
736     Объявляет — SdfAllowed canEdit = _listEditor->PermissionToEdit(_op);
737     Если (!canEdit)
738       Вызывает TF_CODING_ERROR("Editing list: %s", canEdit.GetWhyNot().c_str())
741     Завершает вызов без значения
744   Объявляет — bool valid = _listEditor->ReplaceEdits(_op, index, n, elems);
746   Если (!valid)
747     Вызывает TF_CODING_ERROR("Inserting invalid value into list editor")
```

<a id="sym-779000"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 30 · prototype

```
SDF_DECLARE_HANDLES(SdfSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

