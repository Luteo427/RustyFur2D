# Записи 1606001–1607000

[По модулям](README.md) · [Предыдущий том](symbols-1606.md) · [Следующий том](symbols-1608.md)

<a id="sym-1606001"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IBasePropertyT::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IBaseProperty.h, строка 171 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::IBasePropertyT::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

Комментарий исходника

```
! The unspecified-bool-type operator casts the object to "true"
! if it is valid, and "false" otherwise.
```

<a id="sym-1606002"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IBasePropertyT::IBasePropertyT

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IBaseProperty.h, строка 181 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::IBasePropertyT::IBasePropertyT(PROP_PTR iPtr,ErrorHandler::Policy iPolicy)
```

AST · строки 181–188

```
185 Инициализирует — : m_property( iPtr )
187 Вызывает getErrorHandler().setPolicy( iPolicy )
```

<a id="sym-1606003"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IBasePropertyT::getHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IBaseProperty.h, строка 192 · function

```
const AbcA::PropertyHeader & Alembic::Abc::ALEMBIC_VERSION_NS::IBasePropertyT::getHeader() const
```

Границы Ctags · строки 192–203

```
194 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "IBasePropertyT::getHeader()" )
196 Возвращает m_property->getHeader()
198 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
201 Объявляет — static const AbcA::PropertyHeader phd;
202 Возвращает phd
```

<a id="sym-1606004"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IBasePropertyT::getObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IBaseProperty.h, строка 207 · function

```
IObject Alembic::Abc::ALEMBIC_VERSION_NS::IBasePropertyT::getObject() const
```

AST · строки 207–218

```
209 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "IBasePropertyT::getObject()" )
211 Возвращает IObject( m_property->getObject(), getErrorHandlerPolicy() )
214 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
217 Возвращает IObject()
```

<a id="sym-1606005"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::ICompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 65 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::ICompoundProperty()
```

AST · строки 65–65

```
65 Инициализирует — : IBasePropertyT<AbcA::CompoundPropertyReaderPtr>()
65 Пустое тело функции.
```

<a id="sym-1606006"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::ICompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 71 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::ICompoundProperty(const ICompoundProperty & iParent,const std::string & iName,const Argument & iArg0=Argument ())
```

Комментарий исходника

```
! This constructor creates a new compound property reader.
! The first argument is the parent ICompundProperty, from which the error
! handler policy for inheritance is also derived.  The remaining optional
! arguments can be used to override the ErrorHandlerPolicy, and that's it.
```

<a id="sym-1606007"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::ICompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 80 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::ICompoundProperty(AbcA::CompoundPropertyReaderPtr iPtr,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

Комментарий исходника

```
! This attaches an ICompoundProperty wrapper around an existing
! CompoundPropertyReaderPtr, with an optional error handling policy.
!
! The extra argument is to support ISchema, which is publicly derived
! from ICompoundProperty (see ISchema.h).
```

<a id="sym-1606008"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::ICompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 86 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::ICompoundProperty(AbcA::CompoundPropertyReaderPtr iPtr,WrapExistingFlag,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

Комментарий исходника

```
Deprecated in favor of the constructor above
```

<a id="sym-1606009"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::ICompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 97 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::ICompoundProperty(const IObject & iObject,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

Комментарий исходника

```
! This attaches an ICompoundProperty wrapper around the top
! properties of any object, with an optional error handling policy.
!
! The extra argument is to support ISchema, which is publicly derived
! from ICompoundProperty (see ISchema.h).
```

<a id="sym-1606010"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::ICompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 103 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::ICompoundProperty(const IObject & iObject,TopFlag,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

Комментарий исходника

```
Deprecated in favor of the constructor above
```

<a id="sym-1606011"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::~ICompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 114 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::~ICompoundProperty()
```

Комментарий исходника

```
! Destructor
! ...
```

<a id="sym-1606012"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::getNumProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 121 · prototype

```
size_t Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::getNumProperties() const
```

Комментарий исходника

```
! Returns the number of properties contained in this ICompoundProperty
```

<a id="sym-1606013"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::getPropertyHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 126 · prototype

```
const AbcA::PropertyHeader & Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::getPropertyHeader(size_t i) const
```

Комментарий исходника

```
! Return the header of a child property.
! Property is selected by index.
! This will throw an exception on out-of-range access.
```

<a id="sym-1606014"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::getPropertyHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 131 · prototype

```
const AbcA::PropertyHeader * Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::getPropertyHeader(const std::string & iName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606015"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::getParent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 141 · prototype

```
ICompoundProperty Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::getParent() const
```

Комментарий исходника

```
! Return the parent compound property, handily wrapped in a
! ICompoundProperty wrapper.
```

<a id="sym-1606016"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 145 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::init(const IObject & iObject,const Argument & iArg0,const Argument & iArg1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606017"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 149 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::ICompoundProperty::init(AbcA::CompoundPropertyReaderPtr iParentObject,const std::string & iName,ErrorHandler::Policy iParentPolicy,const Argument & iArg0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606018"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::GetCompoundPropertyReaderPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ICompoundProperty.h, строка 159 · function

```
AbcA::CompoundPropertyReaderPtr Alembic::Abc::ALEMBIC_VERSION_NS::GetCompoundPropertyReaderPtr(ICompoundProperty & iPrp)
```

Возвращает результат iPrp.getPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–160

```
160 Возвращает iPrp.getPtr()
```

<a id="sym-1606019"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::IObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 68 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::IObject::IObject()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1606020"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::IObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 74 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::IObject::IObject(const IObject & iParent,const std::string & iName,const Argument & iArg0=Argument ())
```

AST · строки 74–83

```
78 Вызывает init( iParent.getPtr(), iName, GetErrorHandlerPolicy( iParent, iArg0 ) )
82 Вызывает initInstance()
```

<a id="sym-1606021"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::IObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 87 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::IObject::IObject(AbcA::ObjectReaderPtr iPtr,const Argument & iArg0=Argument ())
```

AST · строки 87–96

```
89 Инициализирует — : m_object( GetObjectReaderPtr( iPtr ) )
92 Вызывает getErrorHandler().setPolicy( GetErrorHandlerPolicy( iPtr, iArg0 ) )
95 Вызывает initInstance()
```

<a id="sym-1606022"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::IObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 99 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::IObject::IObject(AbcA::ObjectReaderPtr iPtr,WrapExistingFlag,const Argument & iArg0=Argument ())
```

AST · строки 99–109

```
102 Инициализирует — : m_object( GetObjectReaderPtr( iPtr ) )
105 Вызывает getErrorHandler().setPolicy( GetErrorHandlerPolicy( iPtr, iArg0 ) )
108 Вызывает initInstance()
```

<a id="sym-1606023"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::IObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 113 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::IObject::IObject(IArchive & iArchive,const Argument & iArg0=Argument ())
```

Передаёт управление init с аргументами  iArchive, iArg0 . Сам вызов записан как отдельная инструкция.

AST · строки 113–117

```
116 Вызывает init( iArchive, iArg0 )
```

<a id="sym-1606024"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::IObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 120 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::IObject::IObject(IArchive & iArchive,TopFlag iFlag,const Argument & iArg0=Argument ())
```

Передаёт управление init с аргументами  iArchive, iArg0 . Сам вызов записан как отдельная инструкция.

AST · строки 120–125

```
124 Вызывает init( iArchive, iArg0 )
```

<a id="sym-1606025"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::~IObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 132 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::IObject::~IObject()
```

Комментарий исходника

```
! Destructor
! ...
```

<a id="sym-1606026"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 141 · prototype

```
const AbcA::ObjectHeader & Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getHeader() const
```

Комментарий исходника

```
! All objects have a header, which contains all the MetaData that was
! specified upon their creation.
! This function returns a constant reference to that Header.
```

<a id="sym-1606027"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 147 · prototype

```
const std::string & Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getName() const
```

Комментарий исходника

```
! All objects have a name. This name is unique amongst their siblings
! Returned by reference, since it is guaranteed to exist and be
! unchanging.
! This is a convenience function which returns the header's name.
```

<a id="sym-1606028"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getFullName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 153 · prototype

```
const std::string & Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getFullName() const
```

Комментарий исходника

```
! The full name of an object is the complete path name all the way
! to the root object of the archive. It is guaranteed to be fully
! unique within the entire archive.
! This is a convenience function which returns the header's full name.
```

<a id="sym-1606029"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 161 · function

```
const AbcA::MetaData & Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getMetaData() const
```

Границы Ctags · строки 161–162

```
162 Возвращает getHeader().getMetaData()
```

<a id="sym-1606030"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 166 · prototype

```
IArchive Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getArchive() const
```

Комментарий исходника

```
! This function returns the object's archive, handily
! wrapped in an IArchive wrapper.
```

<a id="sym-1606031"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getParent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 171 · prototype

```
IObject Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getParent() const
```

Комментарий исходника

```
! This function returns the object's parent, handily
! wrapped in an IObject wrapper. If the object is the top
! level object, the IObject returned will be NULL.
```

<a id="sym-1606032"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getNumChildren

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 175 · prototype

```
size_t Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getNumChildren() const
```

Комментарий исходника

```
! This function returns the number of child objects that
! this object has.
```

<a id="sym-1606033"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getChildHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 179 · prototype

```
const AbcA::ObjectHeader & Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getChildHeader(size_t i) const
```

Комментарий исходника

```
! This function returns the headers of each of the child
! objects that were written as children of this object.
```

<a id="sym-1606034"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getChildHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 184 · prototype

```
const AbcA::ObjectHeader * Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getChildHeader(const std::string & iName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606035"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 188 · prototype

```
ICompoundProperty Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getProperties() const
```

Комментарий исходника

```
! This returns the single top-level CompoundPropertyReader that exists
! automatically as part of the object.
```

<a id="sym-1606036"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getChild

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 199 · prototype

```
IObject Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getChild(size_t iChildIndex) const
```

Комментарий исходника

```
! This function returns an IObject constructed from the indexed
! object.
```

<a id="sym-1606037"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getChild

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 205 · prototype

```
IObject Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getChild(const std::string & iChildName) const
```

Комментарий исходника

```
! This function returns an IObject wrapped constructed from the
! header referenced by the name. If the child of the given name
! does not exist, this will fail in the same way as if the
! equivalent constructor was called.
```

<a id="sym-1606038"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::isInstanceRoot

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 218 · prototype

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::IObject::isInstanceRoot() const
```

Комментарий исходника

```
! Returns whether this object directly instances another object.
```

<a id="sym-1606039"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::isInstanceDescendant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 222 · prototype

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::IObject::isInstanceDescendant() const
```

Комментарий исходника

```
! Returns whether this object has been arrived at via an instance, or if
! this object is an instance itself.
```

<a id="sym-1606040"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::instanceSourcePath

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 226 · prototype

```
std::string Alembic::Abc::ALEMBIC_VERSION_NS::IObject::instanceSourcePath() const
```

Комментарий исходника

```
! If this object is an instance (isInstanceRoot), returns the source path
! that the instance points at.  Otherwise and empty string is returned.
```

<a id="sym-1606041"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::isChildInstance

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 228 · prototype

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::IObject::isChildInstance(size_t iChildIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606042"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::isChildInstance

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 229 · prototype

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::IObject::isChildInstance(const std::string & iChildName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606043"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getInstancePtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 232 · function

```
AbcA::ObjectReaderPtr Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getInstancePtr() const
```

AST · строки 232–232

```
232 Возвращает m_instanceObject
```

<a id="sym-1606044"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 244 · function

```
AbcA::ObjectReaderPtr Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getPtr() const
```

AST · строки 244–244

```
244 Возвращает m_object
```

<a id="sym-1606045"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 247 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::IObject::reset()
```

Комментарий исходника

```
! Reset returns this function set to an empty, default state.
```

<a id="sym-1606046"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 251 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::IObject::valid() const
```

AST · строки 251–254

```
253 Возвращает ( Base::valid() && m_object )
```

<a id="sym-1606047"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getPropertiesHash

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 258 · prototype

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getPropertiesHash(Util::Digest & oDigest)
```

Комментарий исходника

```
! If an aggregated properties hash exists fill oDigest with it and
! return true, if it doesn't exist return false
```

<a id="sym-1606048"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getChildrenHash

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 262 · prototype

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::IObject::getChildrenHash(Util::Digest & oDigest)
```

Комментарий исходника

```
! If an aggregated child objects hash exists fill oDigest with it and
! return true, if it doesn't exist return false
```

<a id="sym-1606049"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 266 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::IObject::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

Комментарий исходника

```
! The unspecified-bool-type operator casts the object to "true"
! if it is valid, and "false" otherwise.
```

<a id="sym-1606050"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 273 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::IObject::init(IArchive & iArchive,const Argument & iArg0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-1607.md#sym-1606020) · [строка 116](symbols-1607.md#sym-1606023) · [строка 124](symbols-1607.md#sym-1606024)

<a id="sym-1606051"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 275 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::IObject::init(AbcA::ObjectReaderPtr iParentObject,const std::string & iName,ErrorHandler::Policy iPolicy)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-1607.md#sym-1606020) · [строка 116](symbols-1607.md#sym-1606023) · [строка 124](symbols-1607.md#sym-1606024)

<a id="sym-1606052"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::initInstance

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 279 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::IObject::initInstance()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 82](symbols-1607.md#sym-1606020) · [строка 95](symbols-1607.md#sym-1606021) · [строка 108](symbols-1607.md#sym-1606022)

<a id="sym-1606053"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IObject::setInstancedFullName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 281 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::IObject::setInstancedFullName(const std::string & parentPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606054"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::GetObjectReaderPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 294 · function

```
AbcA::ObjectReaderPtr Alembic::Abc::ALEMBIC_VERSION_NS::GetObjectReaderPtr(IObject & iPrp)
```

Возвращает результат iPrp.getPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает iPrp.getPtr()
```

<a id="sym-1606055"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::GetErrorHandlerPolicy

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IObject.h, строка 301 · function

```
ErrorHandler::Policy Alembic::Abc::ALEMBIC_VERSION_NS::GetErrorHandlerPolicy(OBJ iObj,ErrorHandler::Policy iPcy)
```

AST · строки 301–306

```
304 Объявляет — Argument arg( iPcy );
305 Возвращает GetErrorHandlerPolicy( iObj, arg )
```

<a id="sym-1606056"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::ISampleSelector

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISampleSelector.h, строка 58 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::ISampleSelector()
```

AST · строки 58–61

```
59 Инициализирует — : m_requestedIndex( 0 ), m_requestedTime( 0.0 ), m_requestedTimeIndexType( kNearIndex )
61 Пустое тело функции.
```

<a id="sym-1606057"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::ISampleSelector

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISampleSelector.h, строка 63 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::ISampleSelector(index_t iReqIdx)
```

AST · строки 63–66

```
64 Инициализирует — : m_requestedIndex( iReqIdx ), m_requestedTime( 0.0 ), m_requestedTimeIndexType( kNearIndex )
66 Пустое тело функции.
```

<a id="sym-1606058"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::ISampleSelector

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISampleSelector.h, строка 68 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::ISampleSelector(chrono_t iReqTime,TimeIndexType iReqIdxType=kNearIndex)
```

AST · строки 68–72

```
70 Инициализирует — : m_requestedIndex( -1 ), m_requestedTime( iReqTime ), m_requestedTimeIndexType( iReqIdxType )
72 Пустое тело функции.
```

<a id="sym-1606059"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::getRequestedIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISampleSelector.h, строка 74 · function

```
index_t Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::getRequestedIndex() const
```

AST · строки 74–74

```
74 Возвращает m_requestedIndex
```

<a id="sym-1606060"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::getRequestedTime

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISampleSelector.h, строка 75 · function

```
chrono_t Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::getRequestedTime() const
```

AST · строки 75–75

```
75 Возвращает m_requestedTime
```

<a id="sym-1606061"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::getRequestedTimeIndexType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISampleSelector.h, строка 76 · function

```
TimeIndexType Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::getRequestedTimeIndexType() const
```

AST · строки 76–77

```
77 Возвращает m_requestedTimeIndexType
```

<a id="sym-1606062"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::getIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISampleSelector.h, строка 79 · prototype

```
index_t Alembic::Abc::ALEMBIC_VERSION_NS::ISampleSelector::getIndex(const AbcA::TimeSamplingPtr & iTsmp,index_t iNumSamples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606063"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::IScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IScalarProperty.h, строка 66 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::IScalarProperty()
```

AST · строки 66–66

```
66 Инициализирует — : IBasePropertyT<AbcA::ScalarPropertyReaderPtr>()
66 Пустое тело функции.
```

<a id="sym-1606064"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::IScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IScalarProperty.h, строка 72 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::IScalarProperty(const ICompoundProperty & iParent,const std::string & iName,const Argument & iArg0=Argument ())
```

Комментарий исходника

```
! This constructor creates a new scalar property reader.
! The first argument is the parent ICompundProperty, from which the error
! handler policy for inheritance is also derived.  The remaining optional
! arguments can be used to override the ErrorHandlerPolicy, and that's it.
```

<a id="sym-1606065"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::IScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IScalarProperty.h, строка 79 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::IScalarProperty(AbcA::ScalarPropertyReaderPtr iPtr,const Argument & iArg0=Argument ())
```

AST · строки 79–89

```
87 Инициализирует — : IBasePropertyT<AbcA::ScalarPropertyReaderPtr>( iPtr, GetErrorHandlerPolicy( iPtr, iArg0 ) )
89 Пустое тело функции.
```

<a id="sym-1606066"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::IScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IScalarProperty.h, строка 92 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::IScalarProperty(AbcA::ScalarPropertyReaderPtr iPtr,WrapExistingFlag iWrapFlag,const Argument & iArg0=Argument ())
```

AST · строки 92–98

```
96 Инициализирует — : IBasePropertyT<AbcA::ScalarPropertyReaderPtr>( iPtr, GetErrorHandlerPolicy( iPtr, iArg0 ) )
98 Пустое тело функции.
```

<a id="sym-1606067"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::~IScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IScalarProperty.h, строка 105 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::~IScalarProperty()
```

Комментарий исходника

```
! Destructor
! ...
```

<a id="sym-1606068"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IScalarProperty.h, строка 115 · prototype

```
size_t Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::getNumSamples() const
```

Комментарий исходника

```
! Return the number of samples contained in the property.
! This can be any number, including zero.
! This returns the number of samples that were written, independently
! of whether or not they were constant.
```

<a id="sym-1606069"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IScalarProperty.h, строка 119 · prototype

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::isConstant() const
```

Комментарий исходника

```
! Ask if we're constant - no change in value amongst samples,
! regardless of the time sampling.
```

<a id="sym-1606070"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IScalarProperty.h, строка 123 · prototype

```
AbcA::TimeSamplingPtr Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::getTimeSampling() const
```

Комментарий исходника

```
! Time information.
! This will be valid regardless of TimeSamplingType or number of samples.
```

<a id="sym-1606071"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IScalarProperty.h, строка 127 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::get(void * oSample,const ISampleSelector & iSS=ISampleSelector ()) const
```

Комментарий исходника

```
! Get a sample into the address of a datum.
! ...
```

<a id="sym-1606072"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::getParent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IScalarProperty.h, строка 132 · prototype

```
ICompoundProperty Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::getParent() const
```

Комментарий исходника

```
! Return the parent compound property, handily wrapped in a
! ICompoundProperty wrapper.
```

<a id="sym-1606073"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/IScalarProperty.h, строка 135 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::IScalarProperty::init(AbcA::CompoundPropertyReaderPtr iParentObject,const std::string & iName,ErrorHandler::Policy iParentPolicy,const Argument & iArg0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606074"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::getSchemaTitle

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchema.h, строка 68 · function

```
const char * Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::getSchemaTitle()
```

Возвращает результат INFO::title без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает INFO::title()
```

<a id="sym-1606075"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::getDefaultSchemaName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchema.h, строка 75 · function

```
const char * Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::getDefaultSchemaName()
```

Возвращает результат INFO::defaultName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает INFO::defaultName()
```

<a id="sym-1606076"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchema.h, строка 83 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::matches(const AbcA::MetaData & iMetaData,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 83–95

```
86 Если ( std::string() == getSchemaTitle() || iMatching == kNoMatching )
87   Возвращает true
89 Если ( iMatching == kStrictMatching || iMatching == kSchemaTitleMatching )
91   Возвращает iMetaData.get( "schema" ) == getSchemaTitle()
94 Возвращает false
```

<a id="sym-1606077"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchema.h, строка 100 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::matches(const AbcA::PropertyHeader & iHeader,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 100–104

```
103 Возвращает matches( iHeader.getMetaData(), iMatching )
```

<a id="sym-1606078"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::ISchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchema.h, строка 112 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::ISchema()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1606079"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::ISchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchema.h, строка 117 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::ISchema(const ICompoundProperty & iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

Передаёт управление init с аргументами  iParent, iName, iArg0, iArg1 . Сам вызов записан как отдельная инструкция.

AST · строки 117–123

```
122 Вызывает init( iParent, iName, iArg0, iArg1 )
```

<a id="sym-1606080"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::ISchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchema.h, строка 128 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::ISchema(const ICompoundProperty & iProperty,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 128–153

```
131 Инициализирует — : ICompoundProperty( iProperty.getPtr(), GetErrorHandlerPolicy( iProperty, iArg0, iArg1 ) )
134 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ISchema::ISchema( wrap )" )
136 Объявляет — const AbcA::PropertyHeader &pheader = this->getHeader();
138 Вызывает ABCA_ASSERT( matches( pheader, GetSchemaInterpMatching( iArg0, iArg1 ) ), "Incorrect match of schema: " << pheader.getMetaData().get( "schema" ) << " to expected: " << INFO::title() )
146 Если ( !iProperty.getParent().valid() )
148   Вызывает init( iProperty, getDefaultSchemaName(), iArg0, iArg1 )
152 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606081"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::ISchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchema.h, строка 156 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::ISchema(const ICompoundProperty & iProperty,WrapExistingFlag iFlag,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 156–162

```
161 Записывает в *this значение ISchema( iProperty, iArg0, iArg1 )
```

<a id="sym-1606082"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::~ISchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchema.h, строка 167 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::~ISchema()
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-1606083"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchema.h, строка 170 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::init(const ICompoundProperty & iParentObject,const std::string & iName,const Argument & iArg0,const Argument & iArg1)
```

[Разбор связанной реализации](symbols-1607.md#sym-1606084)

<a id="sym-1606084"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchema.h, строка 180 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::ISchema::init(const ICompoundProperty & iParent,const std::string & iName,const Argument & iArg0,const Argument & iArg1)
```

AST · строки 180–216

```
185 Объявляет — Arguments args;
186 Вызывает iArg0.setInto( args )
187 Вызывает iArg1.setInto( args )
189 Вызывает getErrorHandler().setPolicy( args.getErrorHandlerPolicy() )
191 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ISchema::ISchema::init()" )
194 Вызывает ABCA_ASSERT( iParent, "NULL parent passed into ISchema ctor" )
196 Объявляет — AbcA::CompoundPropertyReaderPtr parent = iParent.getPtr();
197 Вызывает ABCA_ASSERT( parent, "NULL CompoundPropertyReaderPtr" )
199 Объявляет — const AbcA::PropertyHeader *pheader = parent->getPropertyHeader( iName );
201 Вызывает ABCA_ASSERT( pheader != NULL, "Nonexistent compound property: " << iName )
205 Вызывает ABCA_ASSERT( matches( *pheader, args.getSchemaInterpMatching() ), "Incorrect match of schema: " << pheader->getMetaData().get( "schema" ) << " to expected: " << INFO::title() )
213 Записывает в m_property значение parent->getCompoundProperty( iName )
215 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606085"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::getSchemaObjTitle

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 70 · function

```
std::string Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::getSchemaObjTitle()
```

AST · строки 70–74

```
72 Возвращает SCHEMA::getSchemaTitle() + std::string( ":" ) + SCHEMA::getDefaultSchemaName()
```

<a id="sym-1606086"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::getSchemaTitle

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 76 · function

```
const char * Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::getSchemaTitle()
```

Возвращает результат SCHEMA::getSchemaTitle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает SCHEMA::getSchemaTitle()
```

<a id="sym-1606087"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 84 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::matches(const AbcA::MetaData & iMetaData,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 84–106

```
88 Если ( std::string() == getSchemaTitle() || iMatching == kNoMatching )
90   Возвращает true
94 Если ( iMatching == kStrictMatching )
96   Возвращает iMetaData.get( "schemaObjTitle" ) == getSchemaObjTitle() || iMetaData.get( "schema" ) == getSchemaObjTitle()
100 Если ( iMatching == kSchemaTitleMatching )
102   Возвращает iMetaData.get( "schema" ) == getSchemaTitle()
105 Возвращает false
```

<a id="sym-1606088"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 111 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::matches(const AbcA::ObjectHeader & iHeader,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 111–115

```
114 Возвращает matches( iHeader.getMetaData(), iMatching )
```

<a id="sym-1606089"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::ISchemaObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 124 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::ISchemaObject()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-1606090"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::ISchemaObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 127 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::ISchemaObject(const IObject & iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 127–156

```
131 Инициализирует — : IObject( iParent, iName, GetErrorHandlerPolicyFromArgs( iArg0, iArg1 ) )
133 Объявляет — Arguments args;
134 Вызывает iArg0.setInto( args )
135 Вызывает iArg1.setInto( args )
137 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ISchemaObject::ISchemaObject( IObject )" )
140 Объявляет — const AbcA::ObjectHeader &oheader = this->getHeader();
142 Вызывает ABCA_ASSERT( matches( oheader, args.getSchemaInterpMatching() ), "Incorrect match of schema: " << oheader.getMetaData().get( "schema" ) << " to expected: " << getSchemaTitle() )
148 Вызывает ABCA_ASSERT(m_object, "Bad child: " << iName)
150 Записывает в m_schema значение SCHEMA( m_object->getProperties(), SCHEMA::getDefaultSchemaName(), this->getErrorHandlerPolicy(), args.getSchemaInterpMatching() )
155 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606091"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::ISchemaObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 160 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::ISchemaObject(const IObject & iObject,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 160–186

```
163 Инициализирует — : IObject( iObject )
165 Вызывает getErrorHandler().setPolicy( GetErrorHandlerPolicy( iObject, iArg0, iArg1 ) )
168 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ISchemaObject::ISchemaObject( wrap )" )
171 Объявляет — const AbcA::ObjectHeader &oheader = this->getHeader();
173 Вызывает ABCA_ASSERT( matches( oheader.getMetaData(), GetSchemaInterpMatching( iArg0, iArg1 ) ), "Incorrect match of schema: " << oheader.getMetaData().get( "schemaObjTitle" ) << " to expected: " << getSchemaObjTitle() )
180 Записывает в m_schema значение SCHEMA( this->getProperties(), SCHEMA::getDefaultSchemaName(), this->getErrorHandlerPolicy(), GetSchemaInterpMatching( iArg0, iArg1 ) )
185 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606092"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::ISchemaObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 189 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::ISchemaObject(const IObject & iObject,WrapExistingFlag iFlag,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 189–216

```
193 Инициализирует — : IObject( iObject )
195 Вызывает getErrorHandler().setPolicy( GetErrorHandlerPolicy( iObject, iArg0, iArg1 ) )
198 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ISchemaObject::ISchemaObject( wrapflag )" )
201 Объявляет — const AbcA::ObjectHeader &oheader = this->getHeader();
203 Вызывает ABCA_ASSERT( matches( oheader.getMetaData(), GetSchemaInterpMatching( iArg0, iArg1 ) ), "Incorrect match of schema: " << oheader.getMetaData().get( "schemaObjTitle" ) << " to expected: " << getSchemaObjTitle() )
210 Записывает в m_schema значение SCHEMA( this->getProperties(), SCHEMA::getDefaultSchemaName(), this->getErrorHandlerPolicy(), GetSchemaInterpMatching( iArg0, iArg1 ) )
215 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606093"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::getSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 226 · function

```
SCHEMA & Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::getSchema()
```

Границы Ctags · строки 226–226

```
226 Возвращает m_schema
```

<a id="sym-1606094"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::getSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 227 · function

```
const SCHEMA & Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::getSchema() const
```

Границы Ctags · строки 227–227

```
227 Возвращает m_schema
```

<a id="sym-1606095"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 231 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::reset()
```

AST · строки 231–231

```
231 Вызывает m_schema.reset()
231 Вызывает IObject::reset()
```

<a id="sym-1606096"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 235 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::valid() const
```

AST · строки 235–238

```
237 Возвращает ( IObject::valid() && m_schema.valid() )
```

<a id="sym-1606097"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 242 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::ISchemaObject::ALEMBIC_OVERRIDE_OPERATOR_BOOL(this_type::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! The unspecified-bool-type operator casts the object to "true"
! if it is valid, and "false" otherwise.
```

<a id="sym-1606098"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::GetErrorHandlerPolicy

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ISchemaObject.h, строка 252 · function

```
ErrorHandler::Policy Alembic::Abc::ALEMBIC_VERSION_NS::GetErrorHandlerPolicy(const Argument & iArg0,const Argument & iArg1)
```

AST · строки 252–259

```
255 Объявляет — Arguments args;
256 Вызывает iArg0.setInto( args )
257 Вызывает iArg1.setInto( args )
258 Возвращает args.getErrorHandlerPolicy()
```

<a id="sym-1606099"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::getInterpretation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedArrayProperty.h, строка 64 · function

```
const char * Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::getInterpretation()
```

Возвращает результат TRAITS::interpretation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает TRAITS::interpretation()
```

<a id="sym-1606100"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedArrayProperty.h, строка 72 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::matches(const AbcA::MetaData & iMetaData,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 72–81

```
75 Если ( iMatching == kStrictMatching )
77   Возвращает ( iMetaData.get( "interpretation" ) == getInterpretation() )
80 Возвращает true
```

<a id="sym-1606101"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedArrayProperty.h, строка 86 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::matches(const AbcA::PropertyHeader & iHeader,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 86–96

```
89 Возвращает ( iHeader.getDataType().getPod() == TRAITS::dataType().getPod() && ( iHeader.getDataType().getExtent() == TRAITS::dataType().getExtent() || std::string() == getInterpretation() ) ) && iHeader.isArray() && matches( iHeader.getMetaData(), iMatching )
```

<a id="sym-1606102"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::ITypedArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedArrayProperty.h, строка 104 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::ITypedArrayProperty()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1606103"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::ITypedArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedArrayProperty.h, строка 111 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::ITypedArrayProperty(const ICompoundProperty & iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 111–148

```
116 Объявляет — Arguments args( GetErrorHandlerPolicy( iParent ) );
117 Вызывает iArg0.setInto( args )
118 Вызывает iArg1.setInto( args )
120 Вызывает getErrorHandler().setPolicy( args.getErrorHandlerPolicy() )
122 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ITypedArrayProperty::ITypedArrayProperty()" )
125 Объявляет — AbcA::CompoundPropertyReaderPtr parent = iParent.getPtr();
126 Вызывает ABCA_ASSERT( parent != NULL, "NULL CompoundPropertyReader passed into " << "ITypedArrayProperty ctor" )
130 Объявляет — const AbcA::PropertyHeader *pheader = parent->getPropertyHeader( iName );
132 Вызывает ABCA_ASSERT( pheader != NULL, "Nonexistent array property: " << iName )
135 Вызывает ABCA_ASSERT( matches( *pheader, args.getSchemaInterpMatching() ), "Incorrect match of header datatype: " << pheader->getDataType() << " to expected: " << TRAITS::dataType() << ",\n...or incorrect match of interpretation: " << pheader->getMetaData().get( "interpretation" ) << " to expected: " << TRAITS::interpretation() )
145 Записывает в m_property значение parent->getArrayProperty( iName )
147 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606104"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::ITypedArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedArrayProperty.h, строка 153 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::ITypedArrayProperty(AbcA::ArrayPropertyReaderPtr iProperty,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 153–175

```
157 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ITypedArrayProperty::ITypedArrayProperty()" )
160 Объявляет — const AbcA::PropertyHeader &pheader = iProperty->getHeader();
162 Вызывает ABCA_ASSERT( matches( pheader,GetSchemaInterpMatching( iArg0, iArg1 ) ), "Incorrect match of header datatype: " << pheader.getDataType() << " to expected: " << TRAITS::dataType() << ",\n...or incorrect match of interpretation: " << pheader.getMetaData().get( "interpretation" ) << " to expected: " << TRAITS::interpretation() )
172 Записывает в m_property значение iProperty
174 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606105"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::ITypedArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedArrayProperty.h, строка 178 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::ITypedArrayProperty(AbcA::ArrayPropertyReaderPtr iProp,WrapExistingFlag iWrapFlag,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 178–184

```
183 Записывает в *this значение ITypedArrayProperty( iProp, iArg0, iArg1 )
```

<a id="sym-1606106"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedArrayProperty.h, строка 192 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::get(sample_ptr_type & iVal,const ISampleSelector & iSS=ISampleSelector ()) const
```

AST · строки 192–199

```
195 Объявляет — AbcA::ArraySamplePtr ptr;
196 Вызывает IArrayProperty::get( ptr, iSS )
197 Записывает в iVal значение Alembic::Util::static_pointer_cast<sample_type, AbcA::ArraySample>( ptr )
```

<a id="sym-1606107"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::getValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedArrayProperty.h, строка 203 · function

```
sample_ptr_type Alembic::Abc::ALEMBIC_VERSION_NS::ITypedArrayProperty::getValue(const ISampleSelector & iSS=ISampleSelector ()) const
```

AST · строки 203–208

```
205 Объявляет — sample_ptr_type ret;
206 Вызывает get( ret, iSS )
207 Возвращает ret
```

<a id="sym-1606108"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::getInterpretation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedScalarProperty.h, строка 61 · function

```
const char * Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::getInterpretation()
```

Возвращает результат TRAITS::interpretation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает TRAITS::interpretation()
```

<a id="sym-1606109"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedScalarProperty.h, строка 69 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::matches(const AbcA::MetaData & iMetaData,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 69–78

```
72 Если ( iMatching == kStrictMatching )
74   Возвращает ( iMetaData.get( "interpretation" ) == getInterpretation() )
77 Возвращает true
```

<a id="sym-1606110"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedScalarProperty.h, строка 83 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::matches(const AbcA::PropertyHeader & iHeader,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 83–92

```
86 Возвращает ( iHeader.getDataType().getPod() == TRAITS::dataType().getPod() && iHeader.getDataType().getExtent() == TRAITS::dataType().getExtent() && iHeader.isScalar() && matches( iHeader.getMetaData(), iMatching ) )
```

<a id="sym-1606111"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::ITypedScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedScalarProperty.h, строка 100 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::ITypedScalarProperty()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1606112"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::ITypedScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedScalarProperty.h, строка 107 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::ITypedScalarProperty(const ICompoundProperty & iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 107–146

```
113 Объявляет — Arguments args( GetErrorHandlerPolicy( iParent ) );
114 Вызывает iArg0.setInto( args )
115 Вызывает iArg1.setInto( args )
117 Вызывает getErrorHandler().setPolicy( args.getErrorHandlerPolicy() )
119 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ITypedScalarProperty::ITypedScalarProperty()" )
122 Объявляет — AbcA::CompoundPropertyReaderPtr parent = iParent.getPtr();
124 Вызывает ABCA_ASSERT( parent != NULL, "NULL CompoundPropertyReader passed into " << "ITypedScalarProperty ctor" )
128 Объявляет — const AbcA::PropertyHeader *pheader = parent->getPropertyHeader( iName );
130 Вызывает ABCA_ASSERT( pheader != NULL, "Nonexistent scalar property: " << iName )
133 Вызывает ABCA_ASSERT( matches( *pheader, args.getSchemaInterpMatching() ), "Incorrect match of header datatype: " << pheader->getDataType() << " to expected: " << TRAITS::dataType() << ",\n...or incorrect match of interpretation: " << pheader->getMetaData().get( "interpretation" ) << " to expected: " << TRAITS::interpretation() )
143 Записывает в m_property значение parent->getScalarProperty( iName )
145 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606113"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::ITypedScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedScalarProperty.h, строка 152 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::ITypedScalarProperty(AbcA::ScalarPropertyReaderPtr iProperty,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 152–176

```
157 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ITypedScalarProperty::ITypedScalarProperty()" )
160 Объявляет — const AbcA::PropertyHeader &pheader = iProperty->getHeader();
162 Вызывает ABCA_ASSERT( matches( pheader, GetSchemaInterpMatching( iArg0, iArg1 ) ), "Incorrect match of header datatype: " << pheader.getDataType() << " to expected: " << TRAITS::dataType() << ",\n...or incorrect match of interpretation: " << pheader.getMetaData().get( "interpretation" ) << " to expected: " << TRAITS::interpretation() )
173 Записывает в m_property значение iProperty
175 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606114"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::ITypedScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedScalarProperty.h, строка 180 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::ITypedScalarProperty(AbcA::ScalarPropertyReaderPtr iProp,WrapExistingFlag iWrapFlag,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 180–186

```
185 Записывает в *this значение ITypedScalarProperty( iProp, iArg0, iArg1 )
```

<a id="sym-1606115"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedScalarProperty.h, строка 194 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::get(value_type & iVal,const ISampleSelector & iSS=ISampleSelector ()) const
```

AST · строки 194–198

```
197 Вызывает IScalarProperty::get( reinterpret_cast<void*>( &iVal ), iSS )
```

<a id="sym-1606116"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::getValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/ITypedScalarProperty.h, строка 202 · function

```
value_type Alembic::Abc::ALEMBIC_VERSION_NS::ITypedScalarProperty::getValue(const ISampleSelector & iSS=ISampleSelector ()) const
```

AST · строки 202–207

```
204 Объявляет — value_type ret;
205 Вызывает get( ret, iSS )
206 Возвращает ret
```

<a id="sym-1606117"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::OArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 66 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::OArchive()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1606118"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::OArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 72 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::OArchive(ARCHIVE_CTOR iCtor,const std::string & iFileName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

[Разбор связанной реализации](symbols-1607.md#sym-1606134)

Комментарий исходника

```
! The explicit constructor creates an archive with the given
! file name. Additional arguments that may be passed are the
! error handling policy and meta data.
```

<a id="sym-1606119"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::OArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 89 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::OArchive(AbcA::ArchiveWriterPtr iPtr,ErrorHandler::Policy iPolicy=ErrorHandler::kThrowPolicy)
```

AST · строки 89–102

```
98 Инициализирует — : m_archive( iPtr )
101 Вызывает getErrorHandler().setPolicy( iPolicy )
```

<a id="sym-1606120"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::OArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 105 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::OArchive(AbcA::ArchiveWriterPtr iPtr,WrapExistingFlag,ErrorHandler::Policy iPolicy=ErrorHandler::kThrowPolicy)
```

AST · строки 105–113

```
109 Инициализирует — : m_archive( iPtr )
112 Вызывает getErrorHandler().setPolicy( iPolicy )
```

<a id="sym-1606121"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::~OArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 117 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::~OArchive()
```

Комментарий исходника

```
! Destructor
! ...
```

<a id="sym-1606122"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 128 · prototype

```
std::string Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::getName() const
```

Комментарий исходника

```
! Returns the file name.
! It is an error to do so with an invalid object.
```

<a id="sym-1606123"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::getTop

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 132 · prototype

```
OObject Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::getTop()
```

Комментарий исходника

```
! This returns the single top-level OObject that exists
! automatically as part of the archive.
```

<a id="sym-1606124"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::getCompressionHint

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 137 · prototype

```
int8_t Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::getCompressionHint() const
```

Комментарий исходника

```
! Get the compression applied to array properties.
! The value will be -1 for uncompressed, and 0-9 for weak through
! strong gzip compression.
```

<a id="sym-1606125"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::setCompressionHint

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 142 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::setCompressionHint(int8_t iCh)
```

Комментарий исходника

```
! Set the compression applied to array properties.
! Value of -1 means uncompressed, and values of 0-9 indicate increasingly
! compressed data, at the expense of time.
```

<a id="sym-1606126"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::addTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 149 · prototype

```
uint32_t Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::addTimeSampling(const AbcA::TimeSampling & iTs)
```

Комментарий исходника

```
! Adds the TimeSampling to the Archive TimeSampling pool.
! If the TimeSampling already exists in the pool, the index for the match
! should be returned.
! index 0 is automatically reserved for uniform time sampling with a start
! time of 0 and time per cycle of 1 (aka identity sampling)
```

<a id="sym-1606127"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 154 · prototype

```
AbcA::TimeSamplingPtr Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::getTimeSampling(uint32_t iIndex)
```

Комментарий исходника

```
! Returns the TimeSampling at a given index.
! index 0 is automatically reserved for uniform time sampling with a start
! time of 0 and time per cycle of 1 (aka identity sampling)
```

<a id="sym-1606128"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::getNumTimeSamplings

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 158 · prototype

```
uint32_t Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::getNumTimeSamplings()
```

Комментарий исходника

```
! Returns the total number of TimeSamplingPtrs in the Archive
! TimeSampling pool.
```

<a id="sym-1606129"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::getPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 169 · function

```
AbcA::ArchiveWriterPtr Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::getPtr()
```

AST · строки 169–169

```
169 Возвращает m_archive
```

<a id="sym-1606130"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 173 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::reset()
```

AST · строки 173–173

```
173 Вызывает m_archive.reset()
173 Вызывает Base::reset()
```

<a id="sym-1606131"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 177 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::valid() const
```

AST · строки 177–180

```
179 Возвращает ( Base::valid() && m_archive )
```

<a id="sym-1606132"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 184 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

Комментарий исходника

```
! The unspecified-bool-type operator casts the object to "true"
! if it is valid, and "false" otherwise.
```

<a id="sym-1606133"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::GetArchiveWriterPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 191 · function

```
AbcA::ArchiveWriterPtr Alembic::Abc::ALEMBIC_VERSION_NS::GetArchiveWriterPtr(OArchive & iArch)
```

Возвращает результат iArch.getPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает iArch.getPtr()
```

<a id="sym-1606134"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::OArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArchive.h, строка 199 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OArchive::OArchive(ARCHIVE_CTOR iCtor,const std::string & iFileName,const Argument & iArg0,const Argument & iArg1)
```

AST · строки 199–217

```
205 Объявляет — Arguments args( ErrorHandler::kThrowPolicy );
206 Вызывает iArg0.setInto( args )
207 Вызывает iArg1.setInto( args )
210 Вызывает getErrorHandler().setPolicy( args.getErrorHandlerPolicy() )
212 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OArchive::OArchive( iFileName )" )
214 Записывает в m_archive значение iCtor( iFileName, args.getMetaData() )
216 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606135"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::OArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArrayProperty.h, строка 65 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::OArrayProperty()
```

AST · строки 65–65

```
65 Инициализирует — : OBasePropertyT<AbcA::ArrayPropertyWriterPtr>()
65 Пустое тело функции.
```

<a id="sym-1606136"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::OArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArrayProperty.h, строка 71 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::OArrayProperty(OCompoundProperty iParent,const std::string & iName,const AbcA::DataType & iDataType,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

Комментарий исходника

```
! Create a new OArrayProperty named iName as a child of compound iParent,
! of data type iDataType.  The remaining optional arguments can be used
! to override the ErrorHandlerPolicy, specify MetaData,
! and to specify time sampling or time sampling index.
```

<a id="sym-1606137"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::OArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArrayProperty.h, строка 81 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::OArrayProperty(AbcA::ArrayPropertyWriterPtr iPtr,const Argument & iArg0=Argument ())
```

AST · строки 81–85

```
84 Инициализирует — : OBasePropertyT<AbcA::ArrayPropertyWriterPtr>( iPtr, GetErrorHandlerPolicy( iPtr, iArg0 ) )
85 Пустое тело функции.
```

<a id="sym-1606138"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::OArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArrayProperty.h, строка 88 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::OArrayProperty(AbcA::ArrayPropertyWriterPtr iPtr,WrapExistingFlag iWrapFlag,const Argument & iArg0=Argument ())
```

AST · строки 88–93

```
92 Инициализирует — : OBasePropertyT<AbcA::ArrayPropertyWriterPtr>( iPtr, GetErrorHandlerPolicy( iPtr, iArg0 ) )
93 Пустое тело функции.
```

<a id="sym-1606139"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::~OArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArrayProperty.h, строка 100 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::~OArrayProperty()
```

Комментарий исходника

```
! Destructor
! ...
```

<a id="sym-1606140"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArrayProperty.h, строка 108 · prototype

```
size_t Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::getNumSamples() const
```

Комментарий исходника

```
! Get the number of samples written so far.
! May change over time as more samples are written.
```

<a id="sym-1606141"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArrayProperty.h, строка 112 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::set(const AbcA::ArraySample & iSample)
```

Комментарий исходника

```
! Set a sample from the address of a datum.
! ...
```

<a id="sym-1606142"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::setFromPrevious

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArrayProperty.h, строка 116 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::setFromPrevious()
```

Комментарий исходника

```
! Set a sample from the previous sample.
! ...
```

<a id="sym-1606143"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArrayProperty.h, строка 122 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::setTimeSampling(uint32_t iIndex)
```

Комментарий исходника

```
! Changes the TimeSampling used by this property.
! If the TimeSampling is changed to Acyclic and the number of samples
! currently set is more than the number of times provided in the Acyclic
! TimeSampling, an exception will be thrown.
```

<a id="sym-1606144"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArrayProperty.h, строка 128 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::setTimeSampling(AbcA::TimeSamplingPtr iTime)
```

Комментарий исходника

```
! Changes the TimeSampling used by this property.
! If the TimeSampling is changed to Acyclic and the number of samples
! currently set is more than the number of times provided in the Acyclic
! TimeSampling, an exception will be thrown.
```

<a id="sym-1606145"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::getParent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArrayProperty.h, строка 132 · prototype

```
OCompoundProperty Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::getParent() const
```

Комментарий исходника

```
! Return the parent compound property, handily wrapped in a
! OCompoundProperty wrapper.
```

<a id="sym-1606146"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OArrayProperty.h, строка 135 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OArrayProperty::init(AbcA::CompoundPropertyWriterPtr iParentObject,const std::string & iName,const AbcA::DataType & iDataType,ErrorHandler::Policy iParentPolicy,const Argument & iArg0,const Argument & iArg1,const Argument & iArg2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606147"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::OBasePropertyT

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 74 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::OBasePropertyT()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1606148"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::OBasePropertyT

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 78 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::OBasePropertyT(PROP_PTR iPtr,ErrorHandler::Policy iPolicy)
```

[Разбор связанной реализации](symbols-1607.md#sym-1606164)

Комментарий исходника

```
! This attaches an OBaseProperty wrapper around an existing
! PROP_PTR, with the given error handler policy
```

<a id="sym-1606149"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 98 · prototype

```
const AbcA::PropertyHeader & Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getHeader() const
```

[Разбор связанной реализации](symbols-1607.md#sym-1606165)

Комментарий исходника

```
! Return the property's header.
! ...
```

<a id="sym-1606150"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 102 · function

```
const std::string & Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getName() const
```

Границы Ctags · строки 102–103

```
103 Возвращает getHeader().getName()
```

<a id="sym-1606151"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getPropertyType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 107 · function

```
AbcA::PropertyType Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getPropertyType() const
```

AST · строки 107–108

```
108 Возвращает getHeader().getPropertyType()
```

<a id="sym-1606152"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::isScalar

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 112 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::isScalar() const
```

AST · строки 112–112

```
112 Возвращает getPropertyType() == AbcA::kScalarProperty
```

<a id="sym-1606153"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::isArray

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 116 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::isArray() const
```

AST · строки 116–116

```
116 Возвращает getPropertyType() == AbcA::kArrayProperty
```

<a id="sym-1606154"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::isCompound

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 120 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::isCompound() const
```

AST · строки 120–121

```
120 Возвращает getPropertyType() == AbcA::kCompoundProperty
```

<a id="sym-1606155"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::isSimple

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 125 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::isSimple() const
```

AST · строки 125–125

```
125 Возвращает !isCompound()
```

<a id="sym-1606156"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 129 · function

```
const AbcA::MetaData & Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getMetaData() const
```

Границы Ctags · строки 129–130

```
130 Возвращает getHeader().getMetaData()
```

<a id="sym-1606157"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getDataType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 136 · function

```
const AbcA::DataType & Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getDataType() const
```

Границы Ctags · строки 136–137

```
137 Возвращает getHeader().getDataType()
```

<a id="sym-1606158"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 143 · function

```
AbcA::TimeSamplingPtr Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getTimeSampling() const
```

AST · строки 143–144

```
144 Возвращает getHeader().getTimeSampling()
```

<a id="sym-1606159"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 148 · prototype

```
OObject Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getObject() const
```

[Разбор связанной реализации](symbols-1607.md#sym-1606166)

Комментарий исходника

```
! This function returns the property's object, handily
! wrapped in an OObject wrapper.
```

<a id="sym-1606160"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 162 · function

```
PROP_PTR Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getPtr() const
```

AST · строки 162–162

```
162 Возвращает m_property
```

<a id="sym-1606161"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 166 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::reset()
```

AST · строки 166–166

```
166 Вызывает m_property.reset()
166 Вызывает Base::reset()
```

<a id="sym-1606162"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 170 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::valid() const
```

AST · строки 170–173

```
172 Возвращает ( Base::valid() && m_property )
```

<a id="sym-1606163"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 177 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

Комментарий исходника

```
! The unspecified-bool-type operator casts the object to "true"
! if it is valid, and "false" otherwise.
```

<a id="sym-1606164"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::OBasePropertyT

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 192 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::OBasePropertyT(PROP_PTR iPtr,ErrorHandler::Policy iPolicy)
```

AST · строки 192–199

```
196 Инициализирует — : m_property( iPtr )
198 Вызывает getErrorHandler().setPolicy( iPolicy )
```

<a id="sym-1606165"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 211 · function

```
const AbcA::PropertyHeader & Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getHeader() const
```

Границы Ctags · строки 211–221

```
213 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OBaseProperty::getHeader()" )
215 Возвращает m_property->getHeader()
217 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
220 Возвращает g_phd
```

<a id="sym-1606166"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OBaseProperty.h, строка 225 · function

```
OObject Alembic::Abc::ALEMBIC_VERSION_NS::OBasePropertyT::getObject() const
```

AST · строки 225–236

```
227 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OBaseProperty::getObject()" )
229 Возвращает OObject( m_property->getObject(), getErrorHandlerPolicy() )
232 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
235 Возвращает OObject()
```

<a id="sym-1606167"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 65 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty()
```

AST · строки 65–65

```
65 Инициализирует — : OBasePropertyT<AbcA::CompoundPropertyWriterPtr>()
65 Пустое тело функции.
```

<a id="sym-1606168"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 71 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

Комментарий исходника

```
! Create a new OCompoundProperty named iName as a child of iParent.
! The remaining optional arguments can be used to override the
! ErrorHandlerPolicy, or to specify MetaData.
```

<a id="sym-1606169"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 79 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty(OCompoundProperty iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

Комментарий исходника

```
! Create a new OCompoundProperty named iName as a child of iParent.
! The remaining optional arguments can be used to override the
! ErrorHandlerPolicy, or to specify MetaData.
```

<a id="sym-1606170"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 86 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty(AbcA::CompoundPropertyWriterPtr iProp,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

Комментарий исходника

```
! This attaches an OCompoundProperty wrapper around an existing
! CompoundPropertyWriterPtr, with an optional error handling policy.
```

<a id="sym-1606171"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 92 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty(AbcA::CompoundPropertyWriterPtr iProp,WrapExistingFlag iWrapFlag=kWrapExisting,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

Комментарий исходника

```
Deprecated in favor of the constructor above
```

<a id="sym-1606172"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 100 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty(OObject iObject,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

Комментарий исходника

```
! This attaches an OCompoundProperty wrapper around the top
! properties of an OObject.
```

<a id="sym-1606173"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 106 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::OCompoundProperty(OObject iObject,TopFlag iTopFlag=kTop,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

Комментарий исходника

```
Deprecated in favor of the constructor above
```

<a id="sym-1606174"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::~OCompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 117 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::~OCompoundProperty()
```

Комментарий исходника

```
! Destructor
! ...
```

<a id="sym-1606175"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::getNumProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 125 · prototype

```
size_t Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::getNumProperties() const
```

Комментарий исходника

```
! Returns the number of properties that have been created thus far.
! May change as more are created.
```

<a id="sym-1606176"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::getPropertyHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 130 · prototype

```
const AbcA::PropertyHeader & Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::getPropertyHeader(size_t i) const
```

Комментарий исходника

```
! Return the header of a property that has already been added.
! Property is selected by index.
! This will throw an exception on out-of-range access.
```

<a id="sym-1606177"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::getPropertyHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 135 · prototype

```
const AbcA::PropertyHeader * Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::getPropertyHeader(const std::string & iName) const
```

Комментарий исходника

```
! Return the header of a property that has already been added.
! Property is selected by name.
! This will return NULL if no property with the given name is found.
```

<a id="sym-1606178"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::getProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 141 · prototype

```
OBaseProperty Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::getProperty(size_t i) const
```

Комментарий исходника

```
! Return a wrapped base property version of an ALREADY ADDED property.
! Will return an empty pointer if the writer for this property
! no longer exists or was never added.
! This would primarily be used for introspection.
```

<a id="sym-1606179"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::getProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 147 · prototype

```
OBaseProperty Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::getProperty(const std::string & iName) const
```

Комментарий исходника

```
! Return a wrapped base property version of an ALREADY ADDED property.
! Will return an empty pointer if the writer for this property
! no longer exists or was never added.
! This would primarily be used for introspection.
```

<a id="sym-1606180"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::getParent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 151 · prototype

```
OCompoundProperty Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::getParent() const
```

Комментарий исходника

```
! Return the parent compound property, handily wrapped in a
! OCompoundProperty wrapper.
```

<a id="sym-1606181"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 155 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::init(OObject iObject,const Argument & iArg0,const Argument & iArg1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606182"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 157 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OCompoundProperty::init(AbcA::CompoundPropertyWriterPtr iParentObject,const std::string & iName,const Argument & iArg0,const Argument & iArg1,const Argument & iArg2=Argument ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1606183"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::GetCompoundPropertyWriterPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OCompoundProperty.h, строка 166 · function

```
AbcA::CompoundPropertyWriterPtr Alembic::Abc::ALEMBIC_VERSION_NS::GetCompoundPropertyWriterPtr(OCompoundProperty iPrp)
```

Возвращает результат iPrp.getPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–167

```
167 Возвращает iPrp.getPtr()
```

<a id="sym-1606184"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::OObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 68 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OObject::OObject()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1606185"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::OObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 74 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OObject::OObject(OObject iParentObject,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

Комментарий исходника

```
! This creates a new object writer.
! The first argument is the parent OObject from which the error handler
! policy for inheritance is derived.  The remaining optional arguments
! can be used to override the ErrorHandlerPolicy, and MetaData
```

<a id="sym-1606186"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::OObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 84 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OObject::OObject(AbcA::ObjectWriterPtr iPtr,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

AST · строки 84–93

```
88 Инициализирует — : m_object( iPtr )
91 Вызывает getErrorHandler().setPolicy( GetErrorHandlerPolicy( iPtr, iArg0, iArg1, iArg2 ) )
```

<a id="sym-1606187"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::OObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 96 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OObject::OObject(AbcA::ObjectWriterPtr iPtr,WrapExistingFlag,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

AST · строки 96–106

```
101 Инициализирует — : m_object( iPtr )
104 Вызывает getErrorHandler().setPolicy( GetErrorHandlerPolicy( iPtr, iArg0, iArg1, iArg2 ) )
```

<a id="sym-1606188"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::OObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 111 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OObject::OObject(OArchive & iArchive,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

Передаёт управление init с аргументами  iArchive, iArg0, iArg1, iArg2 . Сам вызов записан как отдельная инструкция.

AST · строки 111–117

```
116 Вызывает init( iArchive, iArg0, iArg1, iArg2 )
```

<a id="sym-1606189"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::OObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 120 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OObject::OObject(OArchive & iArchive,TopFlag,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

Передаёт управление init с аргументами  iArchive, iArg0, iArg1, iArg2 . Сам вызов записан как отдельная инструкция.

AST · строки 120–127

```
126 Вызывает init( iArchive, iArg0, iArg1, iArg2 )
```

<a id="sym-1606190"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::~OObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 134 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OObject::~OObject()
```

Комментарий исходника

```
! Destructor
! ...
```

<a id="sym-1606191"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 142 · prototype

```
const AbcA::ObjectHeader & Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getHeader() const
```

Комментарий исходника

```
! Return the object's header.
! ...
```

<a id="sym-1606192"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 146 · function

```
const std::string & Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getName() const
```

Границы Ctags · строки 146–147

```
147 Возвращает getHeader().getName()
```

<a id="sym-1606193"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getFullName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 151 · function

```
const std::string & Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getFullName() const
```

Границы Ctags · строки 151–152

```
152 Возвращает getHeader().getFullName()
```

<a id="sym-1606194"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 156 · function

```
const AbcA::MetaData & Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getMetaData() const
```

Границы Ctags · строки 156–157

```
157 Возвращает getHeader().getMetaData()
```

<a id="sym-1606195"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 161 · prototype

```
OArchive Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getArchive()
```

Комментарий исходника

```
! This function returns the object's archive, handily
! wrapped in an OArchive wrapper.
```

<a id="sym-1606196"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getParent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 166 · prototype

```
OObject Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getParent()
```

Комментарий исходника

```
! This function returns the object's parent, handily
! wrapped in an OObject wrapper. If the object is the top
! level object, the OObject returned will be NULL.
```

<a id="sym-1606197"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getNumChildren

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 171 · prototype

```
size_t Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getNumChildren()
```

Комментарий исходника

```
! This function returns the number of child objects that
! this object has. This may change as new children
! are created for writing.
```

<a id="sym-1606198"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getChildHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 175 · prototype

```
const AbcA::ObjectHeader & Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getChildHeader(size_t i)
```

Комментарий исходника

```
! This function returns the headers of each of the child
! objects created so far.
```

<a id="sym-1606199"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getChildHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 179 · prototype

```
const AbcA::ObjectHeader * Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getChildHeader(const std::string & iName)
```

Комментарий исходника

```
! This function returns the header of a named object if it has
! been created - even if the object no longer exists.
```

<a id="sym-1606200"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 183 · prototype

```
OCompoundProperty Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getProperties()
```

Комментарий исходника

```
! This returns the single top-level OCompoundProperty that exists
! automatically as part of the object.
```

<a id="sym-1606201"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getChild

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 196 · prototype

```
OObject Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getChild(size_t iChildIndex)
```

Комментарий исходника

```
! This function returns an OObject wrapped around a pointer
! to an already created child. This is distinct from creating a new
! OObject as a child. If the writer associated with this child no longer
! exists, this function will return an empty OObject.
```

<a id="sym-1606202"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getChild

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 202 · prototype

```
OObject Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getChild(const std::string & iChildName)
```

Комментарий исходника

```
! This function returns an OObject wrapped around a pointer
! to an already created child. This is distinct from creating a new
! OObject as a child. If the writer associated with this child no longer
! exists, this function will return an empty OObject.
```

<a id="sym-1606203"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::addChildInstance

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 209 · prototype

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OObject::addChildInstance(OObject iTarget,const std::string & iName)
```

Комментарий исходника

```
!-************************************************************************
PROXY METHODS
An OObject can refer to another OObject. When read in, this instance
will be represented by the target source hierarchy and its children.
!-************************************************************************
```

<a id="sym-1606204"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 220 · function

```
AbcA::ObjectWriterPtr Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getPtr()
```

AST · строки 220–220

```
220 Возвращает m_object
```

<a id="sym-1606205"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 221 · function

```
const AbcA::ObjectWriterPtr Alembic::Abc::ALEMBIC_VERSION_NS::OObject::getPtr() const
```

AST · строки 221–221

```
221 Возвращает m_object
```

<a id="sym-1606206"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 225 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OObject::reset()
```

AST · строки 225–225

```
225 Вызывает m_object.reset()
225 Вызывает Base::reset()
```

<a id="sym-1606207"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 229 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OObject::valid() const
```

AST · строки 229–232

```
231 Возвращает ( Base::valid() && m_object )
```

<a id="sym-1606208"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 236 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OObject::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

Комментарий исходника

```
! The unspecified-bool-type operator casts the object to "true"
! if it is valid, and "false" otherwise.
```

<a id="sym-1606209"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 240 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OObject::init(OArchive & iArchive,const Argument & iArg0,const Argument & iArg1,const Argument & iArg2)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 116](symbols-1607.md#sym-1606188) · [строка 126](symbols-1607.md#sym-1606189)

<a id="sym-1606210"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OObject::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OObject.h, строка 245 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OObject::init(AbcA::ObjectWriterPtr iParentObject,const std::string & iName,ErrorHandler::Policy iParentPolicy,const Argument & iArg0,const Argument & iArg1,const Argument & iARg2)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 116](symbols-1607.md#sym-1606188) · [строка 126](symbols-1607.md#sym-1606189)

<a id="sym-1606211"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::OScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OScalarProperty.h, строка 65 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::OScalarProperty()
```

AST · строки 65–65

```
65 Инициализирует — : OBasePropertyT<AbcA::ScalarPropertyWriterPtr>()
65 Пустое тело функции.
```

<a id="sym-1606212"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::OScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OScalarProperty.h, строка 71 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::OScalarProperty(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const AbcA::DataType & iDataType,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument (),const Argument & iArg3=Argument ())
```

Комментарий исходника

```
! Create a new OScalarProperty named iName as a child of compound iParent,
! of data type iDataType.  The remaining optional arguments can be used
! the inherited parent ErrorHandlerPolicy, an override to that policy,
! specify MetaData, and to specify time sampling or time sampling index.
```

<a id="sym-1606213"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::OScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OScalarProperty.h, строка 84 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::OScalarProperty(OCompoundProperty iParent,const std::string & iName,const AbcA::DataType & iDataType,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

Комментарий исходника

```
! Create a new OScalarProperty named iName as a child of compound iParent,
! of data type iDataType.  The remaining optional arguments can be used
! to override the ErrorHandlerPolicy, specify MetaData,
! and to specify time sampling or time sampling index.
```

<a id="sym-1606214"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::OScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OScalarProperty.h, строка 96 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::OScalarProperty(AbcA::ScalarPropertyWriterPtr iPtr,ErrorHandler::Policy iPolicy=ErrorHandler::kThrowPolicy)
```

AST · строки 96–99

```
99 Инициализирует — : OBasePropertyT<AbcA::ScalarPropertyWriterPtr>( iPtr, iPolicy )
99 Пустое тело функции.
```

<a id="sym-1606215"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::OScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OScalarProperty.h, строка 102 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::OScalarProperty(AbcA::ScalarPropertyWriterPtr iPtr,WrapExistingFlag iWrapFlag,ErrorHandler::Policy iPolicy=ErrorHandler::kThrowPolicy)
```

AST · строки 102–106

```
106 Инициализирует — : OBasePropertyT<AbcA::ScalarPropertyWriterPtr>( iPtr, iPolicy )
106 Пустое тело функции.
```

<a id="sym-1606216"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::~OScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OScalarProperty.h, строка 113 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::~OScalarProperty()
```

Комментарий исходника

```
! Destructor
! ...
```

<a id="sym-1606217"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OScalarProperty.h, строка 124 · prototype

```
size_t Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::getNumSamples() const
```

Комментарий исходника

```
! Return the number of samples contained in the property.
! This can be any number, including zero.
! This returns the number of samples that were written, independently
! of whether or not they were constant.
! It make change over time as more samples are written.
```

<a id="sym-1606218"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OScalarProperty.h, строка 128 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::set(const void * iSample)
```

Комментарий исходника

```
! Set a sample from the address of a datum.
! ...
```

<a id="sym-1606219"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::setFromPrevious

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OScalarProperty.h, строка 132 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::setFromPrevious()
```

Комментарий исходника

```
! Set a sample from the previous sample.
! ...
```

<a id="sym-1606220"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OScalarProperty.h, строка 138 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::setTimeSampling(uint32_t iIndex)
```

Комментарий исходника

```
! Changes the TimeSampling used by this property.
! If the TimeSampling is changed to Acyclic and the number of samples
! currently set is more than the number of times provided in the Acyclic
! TimeSampling, an exception will be thrown.
```

<a id="sym-1606221"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OScalarProperty.h, строка 144 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::setTimeSampling(AbcA::TimeSamplingPtr iTime)
```

Комментарий исходника

```
! Changes the TimeSampling used by this property.
! If the TimeSampling is changed to Acyclic and the number of samples
! currently set is more than the number of times provided in the Acyclic
! TimeSampling, an exception will be thrown.
```

<a id="sym-1606222"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::getParent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OScalarProperty.h, строка 148 · prototype

```
OCompoundProperty Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::getParent() const
```

Комментарий исходника

```
! Return the parent compound property, handily wrapped in a
! OCompoundProperty wrapper.
```

<a id="sym-1606223"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OScalarProperty.h, строка 151 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OScalarProperty::init(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const AbcA::DataType & iDataType,const Argument & iArg0,const Argument & iArg1,const Argument & iArg2,const Argument & iArg3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606224"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::getSchemaTitle

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchema.h, строка 130 · function

```
const char * Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::getSchemaTitle()
```

Возвращает результат INFO::title без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает INFO::title()
```

<a id="sym-1606225"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::getSchemaBaseType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchema.h, строка 137 · function

```
const char * Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::getSchemaBaseType()
```

Возвращает результат INFO::schemaBaseType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает INFO::schemaBaseType()
```

<a id="sym-1606226"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::getDefaultSchemaName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchema.h, строка 144 · function

```
const char * Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::getDefaultSchemaName()
```

Возвращает результат INFO::defaultName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает INFO::defaultName()
```

<a id="sym-1606227"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::replaceOnSparse

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchema.h, строка 154 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::replaceOnSparse()
```

Возвращает результат INFO::replaceOnSparse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает INFO::replaceOnSparse()
```

<a id="sym-1606228"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchema.h, строка 162 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::matches(const AbcA::MetaData & iMetaData,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 162–174

```
165 Если ( std::string() == getSchemaTitle() || iMatching == kNoMatching )
166   Возвращает true
168 Если ( iMatching == kStrictMatching || iMatching == kSchemaTitleMatching )
170   Возвращает iMetaData.get( "schema" ) == getSchemaTitle()
173 Возвращает false
```

<a id="sym-1606229"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchema.h, строка 179 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::matches(const AbcA::PropertyHeader & iHeader,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 179–183

```
182 Возвращает matches( iHeader.getMetaData(), iMatching )
```

<a id="sym-1606230"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::OSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchema.h, строка 191 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::OSchema()
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1606231"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::OSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchema.h, строка 195 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::OSchema(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument (),const Argument & iArg3=Argument ())
```

Передаёт управление this_type::init с аргументами  iParent, iName, iArg0, iArg1, iArg2, iArg3 . Сам вызов записан как отдельная инструкция.

AST · строки 195–204

```
203 Вызывает this_type::init( iParent, iName, iArg0, iArg1, iArg2, iArg3 )
```

<a id="sym-1606232"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::OSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchema.h, строка 208 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::OSchema(OCompoundProperty iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

AST · строки 208–217

```
215 Записывает в *this значение OSchema( iParent.getPtr(), iName, GetErrorHandlerPolicy( iParent ), iArg0, iArg1, iArg2)
```

<a id="sym-1606233"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::~OSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchema.h, строка 219 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::~OSchema()
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-1606234"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchema.h, строка 225 · prototype

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::init(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Argument & iArg0,const Argument & iArg1,const Argument & iArg2,const Argument & iArg3)
```

[Разбор связанной реализации](symbols-1607.md#sym-1606235)

<a id="sym-1606235"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchema.h, строка 237 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OSchema::init(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Argument & iArg0,const Argument & iArg1,const Argument & iArg2,const Argument & iArg3)
```

AST · строки 237–275

```
244 Объявляет — Arguments args;
245 Вызывает iArg0.setInto( args )
246 Вызывает iArg1.setInto( args )
247 Вызывает iArg2.setInto( args )
248 Вызывает iArg3.setInto( args )
250 Вызывает getErrorHandler().setPolicy( args.getErrorHandlerPolicy() )
252 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OSchema::OSchema::init()" )
256 Вызывает ABCA_ASSERT( iParent, "NULL parent passed into OSchema ctor" )
260 Объявляет — AbcA::MetaData mdata = args.getMetaData();
261 Объявляет — std::string emptyStr;
262 Если ( emptyStr != getSchemaTitle() && !args.isSparse() )
264   Вызывает mdata.set( "schema", getSchemaTitle() )
266 Если ( emptyStr != getSchemaBaseType() && !args.isSparse() )
268   Вызывает mdata.set( "schemaBaseType", getSchemaBaseType() )
272 Записывает в m_property значение iParent->createCompoundProperty( iName, mdata )
274 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606236"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::getSchemaObjTitle

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchemaObject.h, строка 68 · function

```
std::string Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::getSchemaObjTitle()
```

AST · строки 68–72

```
70 Возвращает SCHEMA::getSchemaTitle() + std::string( ":" ) + SCHEMA::getDefaultSchemaName()
```

<a id="sym-1606237"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::getSchemaTitle

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchemaObject.h, строка 74 · function

```
const char * Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::getSchemaTitle()
```

Возвращает результат SCHEMA::getSchemaTitle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает SCHEMA::getSchemaTitle()
```

<a id="sym-1606238"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchemaObject.h, строка 82 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::matches(const AbcA::MetaData & iMetaData,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 82–100

```
85 Если ( std::string() == getSchemaTitle() || iMatching == kNoMatching )
86   Возвращает true
88 Если ( iMatching == kStrictMatching )
91   Возвращает iMetaData.get( "schemaObjTitle" ) == getSchemaObjTitle()
94 Если ( iMatching == kSchemaTitleMatching )
96   Возвращает iMetaData.get( "schema" ) == getSchemaTitle()
99 Возвращает false
```

<a id="sym-1606239"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchemaObject.h, строка 105 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::matches(const AbcA::ObjectHeader & iHeader,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 105–109

```
108 Возвращает matches( iHeader.getMetaData(), iMatching )
```

<a id="sym-1606240"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::OSchemaObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchemaObject.h, строка 118 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::OSchemaObject()
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1606241"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::OSchemaObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchemaObject.h, строка 123 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::OSchemaObject(OObject iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

[Разбор связанной реализации](symbols-1607.md#sym-1606247)

Комментарий исходника

```
! The primary constructor creates an OSchemaObject as a child of the
! first argument, which is any Abc or AbcCoreAbstract (or other)
! object which can be intrusively cast to an ObjectWriterPtr.
```

<a id="sym-1606242"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::getSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchemaObject.h, строка 138 · function

```
SCHEMA & Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::getSchema()
```

Границы Ctags · строки 138–138

```
138 Возвращает m_schema
```

<a id="sym-1606243"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::getSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchemaObject.h, строка 139 · function

```
const SCHEMA & Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::getSchema() const
```

Границы Ctags · строки 139–139

```
139 Возвращает m_schema
```

<a id="sym-1606244"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchemaObject.h, строка 143 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::reset()
```

AST · строки 143–143

```
143 Вызывает m_schema.reset()
143 Вызывает OObject::reset()
```

<a id="sym-1606245"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchemaObject.h, строка 147 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::valid() const
```

AST · строки 147–150

```
149 Возвращает ( OObject::valid() && m_schema.valid() )
```

<a id="sym-1606246"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchemaObject.h, строка 154 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::ALEMBIC_OVERRIDE_OPERATOR_BOOL(this_type::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! The unspecified-bool-type operator casts the object to "true"
! if it is valid, and "false" otherwise.
```

<a id="sym-1606247"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::OSchemaObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OSchemaObject.h, строка 166 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OSchemaObject::OSchemaObject(OObject iParent,const std::string & iName,const Argument & iArg0,const Argument & iArg1,const Argument & iArg2)
```

AST · строки 166–234

```
174 Объявляет — Arguments args( GetErrorHandlerPolicy( iParent ) );
175 Вызывает iArg0.setInto( args )
176 Вызывает iArg1.setInto( args )
177 Вызывает iArg2.setInto( args )
179 Вызывает getErrorHandler().setPolicy( args.getErrorHandlerPolicy() )
181 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OSchemaObject::OSchemaObject( OObject )" )
185 Объявляет — AbcA::ObjectWriterPtr parent = iParent.getPtr();
186 Вызывает ABCA_ASSERT( parent, "NULL Parent ObjectWriter in OSchemaObject ctor" )
191 Объявляет — AbcA::MetaData metaData = args.getMetaData();
193 Объявляет — SparseFlag sparseFlag = kSparse;
194 Если ( !args.isSparse() )
196   Записывает в sparseFlag значение kFull
197   Вызывает metaData.set( "schema", SCHEMA::getSchemaTitle() )
198   Вызывает metaData.set( "schemaObjTitle", getSchemaObjTitle() )
199   Если ( std::string() != SCHEMA::getSchemaBaseType() )
201     Вызывает metaData.set( "schemaBaseType", SCHEMA::getSchemaBaseType() )
206 Объявляет — AbcA::ObjectHeader ohdr( iName, metaData );
207 Записывает в m_object значение parent->createChild( ohdr )
209 Объявляет — AbcA::TimeSamplingPtr tsPtr = args.getTimeSampling();
210 Объявляет — uint32_t tsIndex = args.getTimeSamplingIndex();
214 Если (tsPtr)
216   Записывает в tsIndex значение parent->getArchive()->addTimeSampling(*tsPtr)
219 Объявляет — AbcA::MetaData schemaMetaData;
220 Если ( args.isSparse() && SCHEMA::replaceOnSparse() )
222   Вызывает schemaMetaData.set( "replace", "1" )
226 Записывает в m_schema значение SCHEMA( m_object->getProperties(), SCHEMA::getDefaultSchemaName(), this->getErrorHandlerPolicy(), tsIndex, schemaMetaData, sparseFlag )
233 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606248"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::getInterpretation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedArrayProperty.h, строка 63 · function

```
const char * Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::getInterpretation()
```

Возвращает результат TRAITS::interpretation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает TRAITS::interpretation()
```

<a id="sym-1606249"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedArrayProperty.h, строка 71 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::matches(const AbcA::MetaData & iMetaData,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 71–76

```
74 Возвращает ( iMetaData.get( "interpretation" ) == getInterpretation() )
```

<a id="sym-1606250"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedArrayProperty.h, строка 81 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::matches(const AbcA::PropertyHeader & iHeader,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 81–91

```
84 Возвращает ( iHeader.getDataType().getPod() == TRAITS::dataType().getPod() && ( iHeader.getDataType().getExtent() == TRAITS::dataType().getExtent() || std::string() == getInterpretation() ) ) && iHeader.isArray() && matches( iHeader.getMetaData(), iMatching )
```

<a id="sym-1606251"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::OTypedArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedArrayProperty.h, строка 99 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::OTypedArrayProperty()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1606252"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::OTypedArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedArrayProperty.h, строка 105 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::OTypedArrayProperty(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument (),const Argument & iArg3=Argument ())
```

Передаёт управление init с аргументами  iParent, iName, iArg0, iArg1, iArg2, iArg3 . Сам вызов записан как отдельная инструкция.

AST · строки 105–115

```
114 Вызывает init( iParent, iName, iArg0, iArg1, iArg2, iArg3 )
```

<a id="sym-1606253"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::OTypedArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedArrayProperty.h, строка 120 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::OTypedArrayProperty(OCompoundProperty iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

AST · строки 120–130

```
128 Вызывает init( iParent.getPtr(), iName, GetErrorHandlerPolicy( iParent ), iArg0, iArg1, iArg2 )
```

<a id="sym-1606254"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::OTypedArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedArrayProperty.h, строка 134 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::OTypedArrayProperty(AbcA::ArrayPropertyWriterPtr iProp,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 134–142

```
138 Инициализирует — : OArrayProperty( iProp, GetErrorHandlerPolicy( iProp, iArg0, iArg1 ) )
141 Вызывает init( iProp, iArg0, iArg1 )
```

<a id="sym-1606255"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::OTypedArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedArrayProperty.h, строка 146 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::OTypedArrayProperty(AbcA::ArrayPropertyWriterPtr iProp,WrapExistingFlag iWrapFlag,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 146–155

```
151 Инициализирует — : OArrayProperty( iProp, GetErrorHandlerPolicy( iProp, iArg0, iArg1 ) )
154 Вызывает init( iProp, iArg0, iArg1 )
```

<a id="sym-1606256"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedArrayProperty.h, строка 163 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::set(const sample_type & iVal)
```

Передаёт управление OArrayProperty::set с аргументами  iVal . Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает OArrayProperty::set( iVal )
```

<a id="sym-1606257"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedArrayProperty.h, строка 170 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::init(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Argument & iArg0,const Argument & iArg1,const Argument & iArg2,const Argument & iArg3)
```

AST · строки 170–215

```
178 Объявляет — Arguments args;
179 Вызывает iArg0.setInto( args )
180 Вызывает iArg1.setInto( args )
181 Вызывает iArg2.setInto( args )
182 Вызывает iArg3.setInto( args )
184 Вызывает getErrorHandler().setPolicy( args.getErrorHandlerPolicy() )
186 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OTypedArrayProperty::init()" )
189 Вызывает ABCA_ASSERT( iParent, "NULL CompoundPropertyWriterPtr" )
192 Объявляет — AbcA::MetaData mdata = args.getMetaData();
193 Если ( std::string() != getInterpretation() )
195   Вызывает mdata.set( "interpretation", getInterpretation() )
199 Объявляет — AbcA::TimeSamplingPtr tsPtr = args.getTimeSampling();
200 Объявляет — uint32_t tsIndex = args.getTimeSamplingIndex();
205 Если (tsPtr)
207   Записывает в tsIndex значение iParent->getObject()->getArchive()->addTimeSampling( *tsPtr)
211 Записывает в m_property значение iParent->createArrayProperty( iName, mdata, TRAITS::dataType(), tsIndex )
214 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606258"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedArrayProperty.h, строка 217 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OTypedArrayProperty::init(AbcA::ArrayPropertyWriterPtr iProp,const Argument & iArg0,const Argument & iArg1)
```

AST · строки 217–236

```
220 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OTypedArrayProperty::init( ArrayPtr )" )
223 Объявляет — const AbcA::PropertyHeader &pheader = iProp->getHeader();
225 Вызывает ABCA_ASSERT( matches( pheader, GetSchemaInterpMatching( iArg0,iArg1 ) ), "Incorrect match of header datatype: " << pheader.getDataType() << " to expected: " << TRAITS::dataType() << ",\n...or incorrect match of interpretation: " << pheader.getMetaData().get( "interpretation" ) << " to expected: " << TRAITS::interpretation() )
235 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606259"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::getInterpretation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedScalarProperty.h, строка 61 · function

```
const char * Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::getInterpretation()
```

Возвращает результат TRAITS::interpretation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает TRAITS::interpretation()
```

<a id="sym-1606260"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedScalarProperty.h, строка 69 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::matches(const AbcA::MetaData & iMetaData,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 69–74

```
72 Возвращает ( iMetaData.get( "interpretation" ) == getInterpretation() )
```

<a id="sym-1606261"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedScalarProperty.h, строка 79 · function

```
bool Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::matches(const AbcA::PropertyHeader & iHeader,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 79–89

```
82 Возвращает ( iHeader.getDataType().getPod() == TRAITS::dataType().getPod() && ( iHeader.getDataType().getExtent() == TRAITS::dataType().getExtent() || std::string() == getInterpretation() ) ) && iHeader.isScalar() && matches( iHeader.getMetaData(), iMatching )
```

<a id="sym-1606262"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::OTypedScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedScalarProperty.h, строка 97 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::OTypedScalarProperty()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1606263"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::OTypedScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedScalarProperty.h, строка 102 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::OTypedScalarProperty(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument (),const Argument & iArg3=Argument ())
```

Передаёт управление init с аргументами  iParent, iName, iArg0, iArg1, iArg2, iArg3 . Сам вызов записан как отдельная инструкция.

AST · строки 102–112

```
111 Вызывает init( iParent, iName, iArg0, iArg1, iArg2, iArg3 )
```

<a id="sym-1606264"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::OTypedScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedScalarProperty.h, строка 117 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::OTypedScalarProperty(OCompoundProperty iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

AST · строки 117–127

```
125 Вызывает init( iParent.getPtr(), iName, GetErrorHandlerPolicy( iParent ), iArg0, iArg1, iArg2 )
```

<a id="sym-1606265"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::OTypedScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedScalarProperty.h, строка 132 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::OTypedScalarProperty(AbcA::ScalarPropertyWriterPtr iProp,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 132–155

```
136 Инициализирует — : OScalarProperty( iProp, GetErrorHandlerPolicy( iProp, iArg0, iArg1 ) )
138 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OTypedScalarProperty::OTypedScalarProperty()" )
141 Объявляет — const AbcA::PropertyHeader &pheader = iProp->getHeader();
143 Вызывает ABCA_ASSERT( matches( pheader, GetSchemaInterpMatching( iArg0,iArg1 ) ), "Incorrect match of header datatype: " << pheader.getDataType() << " to expected: " << TRAITS::dataType() << ",\n...or incorrect match of interpretation: " << pheader.getMetaData().get( "interpretation" ) << " to expected: " << TRAITS::interpretation() )
154 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606266"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::OTypedScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedScalarProperty.h, строка 158 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::OTypedScalarProperty(AbcA::ScalarPropertyWriterPtr iProp,WrapExistingFlag iWrapFlag,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 158–165

```
164 Записывает в *this значение OTypedScalarProperty( iProp, iArg0, iArg1 )
```

<a id="sym-1606267"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedScalarProperty.h, строка 173 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::set(const value_type & iVal)
```

AST · строки 173–176

```
175 Вызывает OScalarProperty::set( reinterpret_cast<const void *>( &iVal ) )
```

<a id="sym-1606268"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/OTypedScalarProperty.h, строка 180 · function

```
void Alembic::Abc::ALEMBIC_VERSION_NS::OTypedScalarProperty::init(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Argument & iArg0,const Argument & iArg1,const Argument & iArg2,const Argument & iArg3)
```

AST · строки 180–222

```
187 Объявляет — Arguments args;
188 Вызывает iArg0.setInto( args )
189 Вызывает iArg1.setInto( args )
190 Вызывает iArg2.setInto( args )
191 Вызывает iArg3.setInto( args )
193 Вызывает getErrorHandler().setPolicy( args.getErrorHandlerPolicy() )
195 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OTypedScalarProperty::init()" )
197 Вызывает ABCA_ASSERT( iParent, "NULL CompoundPropertyWriterPtr" )
199 Объявляет — AbcA::MetaData mdata = args.getMetaData();
200 Если ( std::string() != getInterpretation() )
202   Вызывает mdata.set( "interpretation", getInterpretation() )
205 Объявляет — AbcA::TimeSamplingPtr tsPtr = args.getTimeSampling();
207 Объявляет — uint32_t tsIndex = args.getTimeSamplingIndex();
212 Если (tsPtr)
214   Записывает в tsIndex значение iParent->getObject()->getArchive()->addTimeSampling( *tsPtr)
218 Записывает в m_property значение iParent->createScalarProperty( iName, mdata, TRAITS::dataType(), tsIndex )
221 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606269"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::SetReference

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/Reference.h, строка 47 · prototype

```
ALEMBIC_EXPORT void Alembic::Abc::ALEMBIC_VERSION_NS::SetReference(AbcA::MetaData & ioMetaData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606270"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::isReference

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/Reference.h, строка 48 · prototype

```
ALEMBIC_EXPORT bool Alembic::Abc::ALEMBIC_VERSION_NS::isReference(const AbcA::PropertyHeader & iHeader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606271"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::SetSourceName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/SourceName.h, строка 47 · prototype

```
ALEMBIC_EXPORT void Alembic::Abc::ALEMBIC_VERSION_NS::SetSourceName(AbcA::MetaData & ioMetaData,const std::string & iName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606272"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::GetSourceName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/SourceName.h, строка 48 · prototype

```
ALEMBIC_EXPORT std::string Alembic::Abc::ALEMBIC_VERSION_NS::GetSourceName(const AbcA::MetaData & iMetaData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606273"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::TypedArraySample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedArraySample.h, строка 61 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::TypedArraySample()
```

AST · строки 61–62

```
62 Инициализирует — : AbcA::ArraySample( NULL, TRAITS::dataType(), Dimensions() )
62 Пустое тело функции.
```

<a id="sym-1606274"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::TypedArraySample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedArraySample.h, строка 66 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::TypedArraySample(const value_type * iValues,size_t iNumVals)
```

AST · строки 66–68

```
67 Инициализирует — : AbcA::ArraySample( reinterpret_cast<const void *>( iValues ), TRAITS::dataType(), Dimensions( iNumVals ) )
68 Пустое тело функции.
```

<a id="sym-1606275"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::TypedArraySample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedArraySample.h, строка 70 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::TypedArraySample(const value_type * iValues,const Dimensions & iDims)
```

AST · строки 70–72

```
71 Инициализирует — : AbcA::ArraySample( reinterpret_cast<const void *>( iValues ), TRAITS::dataType(), iDims )
72 Пустое тело функции.
```

<a id="sym-1606276"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::TypedArraySample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedArraySample.h, строка 76 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::TypedArraySample(const value_vector & iVec)
```

AST · строки 76–80

```
77 Инициализирует — : AbcA::ArraySample( reinterpret_cast<const void *>( iVec.size() > 0 ? &iVec.front() : NULL ), TRAITS::dataType(), Dimensions( iVec.size() ) )
80 Пустое тело функции.
```

<a id="sym-1606277"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::TypedArraySample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedArraySample.h, строка 83 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::TypedArraySample(const value_vector & iVec,const Dimensions & iDims)
```

AST · строки 83–92

```
85 Инициализирует — : AbcA::ArraySample( reinterpret_cast<const void *>( iVec.size() > 0 ? &iVec.front() : NULL ), TRAITS::dataType(), iDims )
90 Вызывает ABCA_ASSERT( iDims.numPoints() == iVec.size(), "Invalid dimensions in TypedArraySample" )
```

<a id="sym-1606278"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::TypedArraySample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedArraySample.h, строка 99 · function

```
Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::TypedArraySample(const AbcA::ArraySample & iCopy)
```

AST · строки 99–106

```
100 Инициализирует — : AbcA::ArraySample( iCopy )
102 Вызывает ABCA_ASSERT( iCopy.getDataType() == TRAITS::dataType(), "Invalid DataType in TypedArraySample. Expected: " << TRAITS::dataType() << ", but got: " << iCopy.getDataType() )
```

<a id="sym-1606279"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::operator =

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedArraySample.h, строка 108 · function

```
TypedArraySample<TRAITS> Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::operator =(const AbcA::ArraySample & iCopy)
```

AST · строки 108–118

```
110 Вызывает ArraySample::operator=( iCopy )
112 Вызывает ABCA_ASSERT( iCopy.getDataType() == TRAITS::dataType(), "Invalid DataType in TypedArraySample. Expected: " << TRAITS::dataType() << ", but got: " << iCopy.getDataType() )
117 Возвращает *this
```

<a id="sym-1606280"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedArraySample.h, строка 120 · function

```
const value_type * Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::get() const
```

AST · строки 120–123

```
122 Возвращает reinterpret_cast<const value_type *>( getData() )
```

<a id="sym-1606281"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::operator ->

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedArraySample.h, строка 125 · function

```
const value_type * Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::operator ->() const
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает this->get()
```

<a id="sym-1606282"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::operator []

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedArraySample.h, строка 128 · function

```
const value_type & Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::operator [](const size_t i) const
```

Границы Ctags · строки 128–131

```
130 Возвращает this->get()[i]
```

<a id="sym-1606283"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::size

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedArraySample.h, строка 134 · function

```
size_t Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::size() const
```

AST · строки 134–134

```
134 Возвращает this->getDimensions().numPoints()
```

<a id="sym-1606284"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::emptySample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedArraySample.h, строка 136 · function

```
TypedArraySample<TRAITS> Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::emptySample()
```

AST · строки 136–139

```
138 Возвращает TypedArraySample<TRAITS>( NULL, 0 )
```

<a id="sym-1606285"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedArraySample.h, строка 142 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::TypedArraySample::ALEMBIC_OPERATOR_BOOL(ArraySample::valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

Комментарий исходника

```
-*************************************************************************
```

<a id="sym-1606286"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 86 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(bool_t,BooleanTPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

Комментарий исходника

```
-*****************************************************************************
```

<a id="sym-1606287"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 87 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(uint8_t,Uint8TPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

<a id="sym-1606288"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 88 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(int8_t,Int8TPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

<a id="sym-1606289"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 89 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(uint16_t,Uint16TPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

<a id="sym-1606290"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 90 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(int16_t,Int16TPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

<a id="sym-1606291"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 91 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(uint32_t,Uint32TPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

<a id="sym-1606292"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 92 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(int32_t,Int32TPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

<a id="sym-1606293"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 93 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(uint64_t,Uint64TPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

<a id="sym-1606294"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 94 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(int64_t,Int64TPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

<a id="sym-1606295"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 95 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(float16_t,Float16TPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

<a id="sym-1606296"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 96 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(float32_t,Float32TPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

<a id="sym-1606297"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 97 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(float64_t,Float64TPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

<a id="sym-1606298"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 98 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(string,StringTPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

<a id="sym-1606299"></a>

## Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Abc/TypedPropertyTraits.h, строка 99 · prototype

```
Alembic::Abc::ALEMBIC_VERSION_NS::DECLARE_POD_TRAITS(wstring,WstringTPTraits)
```

[Одноимённые определения макроса](macros.md#macro-352)

<a id="sym-1606300"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::ICollectionsSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/ICollections.h, строка 56 · function

```
Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::ICollectionsSchema()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1606301"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::ICollectionsSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/ICollections.h, строка 64 · function

```
Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::ICollectionsSchema(const ICompoundProperty & iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 64–71

```
68 Инициализирует — : Abc::ISchema<CollectionsSchemaInfo>( iParent, iName, iArg0, iArg1 )
70 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606302"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::ICollectionsSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/ICollections.h, строка 77 · function

```
Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::ICollectionsSchema(const ICompoundProperty & iProp,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 77–83

```
80 Инициализирует — : Abc::ISchema<CollectionsSchemaInfo>( iProp, iArg0, iArg1 )
82 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606303"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::getNumCollections

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/ICollections.h, строка 86 · function

```
size_t Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::getNumCollections()
```

Возвращает результат m_collections.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает m_collections.size()
```

<a id="sym-1606304"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::getCollection

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/ICollections.h, строка 89 · prototype

```
Abc::IStringArrayProperty Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::getCollection(size_t i)
```

Комментарий исходника

```
! Return a collection by index
```

<a id="sym-1606305"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::getCollection

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/ICollections.h, строка 92 · prototype

```
Abc::IStringArrayProperty Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::getCollection(const std::string & iName)
```

Комментарий исходника

```
! Return a collection by name
```

<a id="sym-1606306"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::getCollectionName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/ICollections.h, строка 95 · prototype

```
std::string Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::getCollectionName(size_t i)
```

Комментарий исходника

```
! Returns the name of a collection at a given index
```

<a id="sym-1606307"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/ICollections.h, строка 98 · function

```
bool Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::valid() const
```

AST · строки 98–101

```
100 Возвращает ( Abc::ISchema<CollectionsSchemaInfo>::valid() )
```

<a id="sym-1606308"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/ICollections.h, строка 104 · prototype

```
void Alembic::AbcCollection::ALEMBIC_VERSION_NS::ICollectionsSchema::init(const Abc::Argument & iArg0,const Abc::Argument & iArg1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 70](symbols-1607.md#sym-1606301) · [строка 82](symbols-1607.md#sym-1606302)

<a id="sym-1606309"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::OCollectionsSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/OCollections.h, строка 55 · function

```
Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::OCollectionsSchema()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1606310"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::OCollectionsSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/OCollections.h, строка 63 · prototype

```
Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::OCollectionsSchema(Alembic::AbcCoreAbstract::CompoundPropertyWriterPtr iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument (),const Abc::Argument & iArg3=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new collections writer.
! The first argument is an CompoundPropertyWriterPtr to use as a parent.
! The next is the name to give the schema which is usually the default
! name given by OCollections (.collection)   The remaining optional
! arguments can be used to override the ErrorHandlerPolicy, to specify
! MetaData, specify sparse sampling and to set TimeSampling.
```

<a id="sym-1606311"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::OCollectionsSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/OCollections.h, строка 77 · prototype

```
Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::OCollectionsSchema(Abc::OCompoundProperty iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new collections writer.
! The first argument is an OCompundProperty to use as a parent, and from
! which the ErrorHandlerPolicy is derived.  The next is the name to give
! the schema which is usually the default name given by OCollections
! (.collection) The remaining optional arguments can be used to specify
! MetaData, specify sparse sampling and to set TimeSampling.
```

<a id="sym-1606312"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::createCollection

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/OCollections.h, строка 86 · prototype

```
Abc::OStringArrayProperty Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::createCollection(const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1606313"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::getNumCollections

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/OCollections.h, строка 92 · function

```
size_t Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::getNumCollections()
```

Возвращает результат m_collections.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает m_collections.size()
```

<a id="sym-1606314"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::getCollection

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/OCollections.h, строка 95 · prototype

```
Abc::OStringArrayProperty Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::getCollection(size_t i)
```

Комментарий исходника

```
! Return a collection by index
```

<a id="sym-1606315"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::getCollection

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/OCollections.h, строка 98 · prototype

```
Abc::OStringArrayProperty Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::getCollection(const std::string & iName)
```

Комментарий исходника

```
! Return a collection by name
```

<a id="sym-1606316"></a>

## Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCollection/OCollections.h, строка 101 · function

```
bool Alembic::AbcCollection::ALEMBIC_VERSION_NS::OCollectionsSchema::valid() const
```

AST · строки 101–104

```
103 Возвращает ( Abc::OSchema<CollectionsSchemaInfo>::valid() )
```

<a id="sym-1606317"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::IllustrationOnly::ArchiveReaderConstructor::operator ()

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveReader.h, строка 64 · prototype

```
ArchiveReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::IllustrationOnly::ArchiveReaderConstructor::operator ()(const std::string & iFileName)
```

Комментарий исходника

```
Create whatever cache is the default caching mechanism associated
with the archive reader implementation
```

<a id="sym-1606318"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::IllustrationOnly::ArchiveReaderConstructor::operator ()

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveReader.h, строка 67 · prototype

```
ArchiveReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::IllustrationOnly::ArchiveReaderConstructor::operator ()(const std::string & iFileName,ReadArraySampleCachePtr iCachePtr)
```

Комментарий исходника

```
Use the explicitly supplied cache implementation.
```

<a id="sym-1606319"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::~ArchiveReader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveReader.h, строка 81 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::~ArchiveReader()
```

Комментарий исходника

```
! Virtual destructor
! ...
```

<a id="sym-1606320"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveReader.h, строка 89 · prototype

```
const std::string & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getName() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606321"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveReader.h, строка 93 · prototype

```
const MetaData & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getMetaData() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606322"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getTop

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveReader.h, строка 97 · prototype

```
ObjectReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getTop()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606323"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getReadArraySampleCachePtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveReader.h, строка 102 · prototype

```
ReadArraySampleCachePtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getReadArraySampleCachePtr()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606324"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::setReadArraySampleCachePtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveReader.h, строка 107 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::setReadArraySampleCachePtr(ReadArraySampleCachePtr iPtr)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606325"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveReader.h, строка 110 · prototype

```
TimeSamplingPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getTimeSampling(uint32_t iIndex)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606326"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getMaxNumSamplesForTimeSamplingIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveReader.h, строка 116 · prototype

```
index_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getMaxNumSamplesForTimeSamplingIndex(uint32_t iIndex)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606327"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getNumTimeSamplings

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveReader.h, строка 120 · prototype

```
uint32_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getNumTimeSamplings()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606328"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getArchiveVersion

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveReader.h, строка 124 · prototype

```
int32_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::getArchiveVersion()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606329"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::asArchivePtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveReader.h, строка 128 · prototype

```
ArchiveReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveReader::asArchivePtr()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606330"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::IllustrationOnly::ArchiveWriterConstructor::operator ()

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 61 · prototype

```
ArchiveWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::IllustrationOnly::ArchiveWriterConstructor::operator ()(const std::string & iFileName,const MetaData & iMetaData)
```

Комментарий исходника

```
Create an archive writer with the given file name and meta data.
```

<a id="sym-1606331"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::ArchiveWriter

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 73 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::ArchiveWriter()
```

AST · строки 73–74

```
74 Инициализирует — : m_compressionHint( -1 )
74 Пустое тело функции.
```

<a id="sym-1606332"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::~ArchiveWriter

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 79 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::~ArchiveWriter()
```

Комментарий исходника

```
! Virtual destructor
! ...
```

<a id="sym-1606333"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 87 · prototype

```
const std::string & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getName() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606334"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 91 · prototype

```
const MetaData & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getMetaData() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606335"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getTop

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 96 · prototype

```
ObjectWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getTop()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606336"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getCompressionHint

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 100 · function

```
int8_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getCompressionHint() const
```

AST · строки 100–100

```
100 Возвращает m_compressionHint
```

<a id="sym-1606337"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::setCompressionHint

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 105 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::setCompressionHint(int8_t iCh)
```

AST · строки 105–109

```
107 Записывает в m_compressionHint значение iCh < -1 ? -1 : ( iCh > 9 ? 9 : iCh )
```

<a id="sym-1606338"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::asArchivePtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 113 · prototype

```
ArchiveWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::asArchivePtr()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606339"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::addTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 120 · prototype

```
uint32_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::addTimeSampling(const TimeSampling & iTs)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606340"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 125 · prototype

```
TimeSamplingPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getTimeSampling(uint32_t iIndex)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606341"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getNumTimeSamplings

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 129 · prototype

```
uint32_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getNumTimeSamplings()
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606342"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getMaxNumSamplesForTimeSamplingIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 134 · prototype

```
index_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::getMaxNumSamplesForTimeSamplingIndex(uint32_t iIndex)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606343"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::setMaxNumSamplesForTimeSamplingIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArchiveWriter.h, строка 139 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArchiveWriter::setMaxNumSamplesForTimeSamplingIndex(uint32_t iIndex,index_t iMaxIndex)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606344"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::~ArrayPropertyReader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyReader.h, строка 61 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::~ArrayPropertyReader()
```

Комментарий исходника

```
! Virtual destructor
! ...
```

<a id="sym-1606345"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyReader.h, строка 72 · prototype

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getNumSamples()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606346"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyReader.h, строка 76 · prototype

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::isConstant()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606347"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyReader.h, строка 93 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getSample(index_t iSampleIndex,ArraySamplePtr & oSample)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606348"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getFloorIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyReader.h, строка 100 · prototype

```
std::pair<index_t,chrono_t> Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getFloorIndex(chrono_t iTime)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606349"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getCeilIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyReader.h, строка 106 · prototype

```
std::pair<index_t,chrono_t> Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getCeilIndex(chrono_t iTime)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606350"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getNearIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyReader.h, строка 110 · prototype

```
std::pair<index_t,chrono_t> Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getNearIndex(chrono_t iTime)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606351"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getKey

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyReader.h, строка 113 · prototype

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getKey(index_t iSampleIndex,ArraySampleKey & oKey)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606352"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getDimensions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyReader.h, строка 118 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getDimensions(index_t iSampleIndex,Dimensions & oDim)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606353"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::isScalarLike

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyReader.h, строка 123 · prototype

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::isScalarLike()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606354"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getAs

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyReader.h, строка 142 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyReader::getAs(index_t iSample,void * iIntoLocation,PlainOldDataType iPod)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606355"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyWriter::~ArrayPropertyWriter

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyWriter.h, строка 61 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyWriter::~ArrayPropertyWriter()
```

Комментарий исходника

```
! Virtual destructor
! ...
```

<a id="sym-1606356"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyWriter::setSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyWriter.h, строка 76 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyWriter::setSample(const ArraySample & iSamp)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606357"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyWriter::setFromPreviousSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyWriter.h, строка 80 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyWriter::setFromPreviousSample()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606358"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyWriter::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyWriter.h, строка 84 · prototype

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyWriter::getNumSamples()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606359"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyWriter::setTimeSamplingIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArrayPropertyWriter.h, строка 90 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArrayPropertyWriter::setTimeSamplingIndex(uint32_t iIndex)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606360"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::ArraySample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySample.h, строка 68 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::ArraySample()
```

AST · строки 68–71

```
69 Инициализирует — : m_data( NULL ) , m_dataType() , m_dimensions()
71 Пустое тело функции.
```

<a id="sym-1606361"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::ArraySample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySample.h, строка 75 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::ArraySample(const void * iData,const DataType & iDataType,const Dimensions & iDims)
```

AST · строки 75–80

```
78 Инициализирует — : m_data( iData ) , m_dataType( iDataType ) , m_dimensions( iDims )
80 Пустое тело функции.
```

<a id="sym-1606362"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::getData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySample.h, строка 87 · function

```
const void * Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::getData() const
```

AST · строки 87–87

```
87 Возвращает m_data
```

<a id="sym-1606363"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::getDataType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySample.h, строка 91 · function

```
const DataType & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::getDataType() const
```

Границы Ctags · строки 91–91

```
91 Возвращает m_dataType
```

<a id="sym-1606364"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::getDimensions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySample.h, строка 95 · function

```
const Dimensions & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::getDimensions() const
```

Границы Ctags · строки 95–95

```
95 Возвращает m_dimensions
```

<a id="sym-1606365"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::size

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySample.h, строка 99 · function

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::size() const
```

Возвращает результат m_dimensions.numPoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает m_dimensions.numPoints()
```

<a id="sym-1606366"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::getKey

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySample.h, строка 103 · prototype

```
Key Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::getKey() const
```

Комментарий исходника

```
! Compute the Key.
! This is a calculation.
```

<a id="sym-1606367"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySample.h, строка 111 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::valid() const
```

AST · строки 111–115

```
113 Возвращает ( m_dataType.getPod() != kUnknownPOD ) && !( m_data == NULL && m_dimensions.rank() < 1 )
```

<a id="sym-1606368"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySample.h, строка 119 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySample::reset()
```

AST · строки 119–124

```
121 Записывает в m_data значение NULL
122 Записывает в m_dataType значение DataType()
123 Записывает в m_dimensions значение Dimensions()
```

<a id="sym-1606369"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::AllocateArraySample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySample.h, строка 149 · prototype

```
ALEMBIC_EXPORT ArraySamplePtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::AllocateArraySample(const DataType & iDtype,const Dimensions & iDims)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606370"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TArrayDeleter::operator ()

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySample.h, строка 164 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TArrayDeleter::operator ()(void * memory) const
```

AST · строки 164–176

```
166 Объявляет — ArraySample *arraySample = static_cast<ArraySample*>( memory );
167 Если ( arraySample )
169   Объявляет — T *data = reinterpret_cast<T*>( const_cast<void*>( arraySample->getData() ) );
173   Операция — delete[] data
175 Операция — delete arraySample
```

<a id="sym-1606371"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TAllocateArraySample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySample.h, строка 181 · function

```
ArraySamplePtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TAllocateArraySample(size_t iDataTypeExtent,const Dimensions & iDims)
```

AST · строки 181–202

```
184 Объявляет — DataType dtype( PODTraitsFromType<T>::pod_enum, iDataTypeExtent );
185 Объявляет — size_t numPODs = iDims.numPoints() * iDataTypeExtent;
186 Если ( numPODs > 0 )
188   Объявляет — T *data = new T[numPODs];
189   Объявляет — ArraySamplePtr ret( new ArraySample( reinterpret_cast<const void *>( data ), dtype, iDims ), TArrayDeleter<T>() );
193   Возвращает ret
195 Иначе
197   Объявляет — ArraySamplePtr ret( new ArraySample( ( const void * )NULL, dtype, iDims ) );
200   Возвращает ret
```

<a id="sym-1606372"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySampleKey::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySampleKey.h, строка 60 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySampleKey::operator ==(const ArraySampleKey & iRhs) const
```

AST · строки 60–66

```
62 Возвращает ( ( numBytes == iRhs.numBytes ) && ( origPOD == iRhs.origPOD ) && ( readPOD == iRhs.readPOD ) && ( digest == iRhs.digest ) )
```

<a id="sym-1606373"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySampleKey::operator <

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySampleKey.h, строка 68 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySampleKey::operator <(const ArraySampleKey & iRhs) const
```

AST · строки 68–80

```
70 Возвращает ( numBytes < iRhs.numBytes ? true : ( numBytes > iRhs.numBytes ? false : ( origPOD < iRhs.origPOD ? true : ( origPOD > iRhs.origPOD ? false : ( readPOD < iRhs.readPOD ? true : ( readPOD > iRhs.readPOD ? false : ( digest < iRhs.digest ) ) ) ) ) ) )
```

<a id="sym-1606374"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySampleKeyEqualTo::operator ()

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySampleKey.h, строка 92 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySampleKeyEqualTo::operator ()(ArraySampleKey const & a,ArraySampleKey const & b) const
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 92–96

```
95 Возвращает a == b
```

<a id="sym-1606375"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::StdHash

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySampleKey.h, строка 101 · function

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::StdHash(ArraySampleKey const & a)
```

AST · строки 101–108

```
107 Возвращает *(( const size_t * )&a.digest)
```

<a id="sym-1606376"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySampleKeyStdHash::operator ()

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ArraySampleKey.h, строка 116 · function

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ArraySampleKeyStdHash::operator ()(ArraySampleKey const & a) const
```

Возвращает результат StdHash с аргументами  a . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает StdHash( a )
```

<a id="sym-1606377"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::~BasePropertyReader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 57 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::~BasePropertyReader()
```

Комментарий исходника

```
! Virtual destructor
! ...
```

<a id="sym-1606378"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 67 · prototype

```
const PropertyHeader & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getHeader() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606379"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 73 · function

```
const std::string & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getName() const
```

Границы Ctags · строки 73–74

```
74 Возвращает getHeader().getName()
```

<a id="sym-1606380"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getPropertyType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 81 · function

```
PropertyType Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getPropertyType() const
```

AST · строки 81–82

```
82 Возвращает getHeader().getPropertyType()
```

<a id="sym-1606381"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::isScalar

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 86 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::isScalar() const
```

AST · строки 86–86

```
86 Возвращает getPropertyType() == kScalarProperty
```

<a id="sym-1606382"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::isArray

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 90 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::isArray() const
```

AST · строки 90–90

```
90 Возвращает getPropertyType() == kArrayProperty
```

<a id="sym-1606383"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::isCompound

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 94 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::isCompound() const
```

AST · строки 94–94

```
94 Возвращает getPropertyType() == kCompoundProperty
```

<a id="sym-1606384"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::isSimple

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 98 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::isSimple() const
```

AST · строки 98–98

```
98 Возвращает !isCompound()
```

<a id="sym-1606385"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 102 · function

```
const MetaData & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getMetaData() const
```

Границы Ctags · строки 102–103

```
103 Возвращает getHeader().getMetaData()
```

<a id="sym-1606386"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getDataType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 109 · function

```
const DataType & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getDataType() const
```

Границы Ctags · строки 109–110

```
110 Возвращает getHeader().getDataType()
```

<a id="sym-1606387"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 116 · function

```
TimeSamplingPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getTimeSampling() const
```

AST · строки 116–117

```
117 Возвращает getHeader().getTimeSampling()
```

<a id="sym-1606388"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 122 · prototype

```
ObjectReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getObject()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606389"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getParent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 127 · prototype

```
CompoundPropertyReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::getParent()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606390"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::asScalarPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 134 · prototype

```
ScalarPropertyReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::asScalarPtr()
```

Комментарий исходника

```
! Up-cast this base property to a ScalarProperty, if such an
! upcast is valid. This can be checked with the \ref isScalar()
! function. If the upcast is not valid, an empty pointer will
! be returned. This default implementation returns an empty
! pointer.
```

<a id="sym-1606391"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::asArrayPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 141 · prototype

```
ArrayPropertyReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::asArrayPtr()
```

Комментарий исходника

```
! Up-cast this base property to an ArrayProperty, if such an
! upcast is valid. This can be checked with the \ref isArray()
! function. If the upcast is not valid, an empty pointer will
! be returned. This default implementation returns an empty
! pointer.
```

<a id="sym-1606392"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::asCompoundPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyReader.h, строка 148 · prototype

```
CompoundPropertyReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyReader::asCompoundPtr()
```

Комментарий исходника

```
! Up-cast this base property to a CompoundProperty, if such an
! upcast is valid. This can be checked with the \ref isCompound()
! function. If the upcast is not valid, an empty pointer will
! be returned. This default implementation returns an empty
! pointer.
```

<a id="sym-1606393"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::~BasePropertyWriter

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 62 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::~BasePropertyWriter()
```

Комментарий исходника

```
! Virtual destructor
! ...
```

<a id="sym-1606394"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 72 · prototype

```
const PropertyHeader & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getHeader() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606395"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 78 · function

```
const std::string & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getName() const
```

Границы Ctags · строки 78–79

```
79 Возвращает getHeader().getName()
```

<a id="sym-1606396"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getPropertyType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 86 · function

```
PropertyType Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getPropertyType() const
```

AST · строки 86–87

```
87 Возвращает getHeader().getPropertyType()
```

<a id="sym-1606397"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::isScalar

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 91 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::isScalar() const
```

AST · строки 91–91

```
91 Возвращает getPropertyType() == kScalarProperty
```

<a id="sym-1606398"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::isArray

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 95 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::isArray() const
```

AST · строки 95–95

```
95 Возвращает getPropertyType() == kArrayProperty
```

<a id="sym-1606399"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::isCompound

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 99 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::isCompound() const
```

AST · строки 99–99

```
99 Возвращает getPropertyType() == kCompoundProperty
```

<a id="sym-1606400"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::isSimple

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 103 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::isSimple() const
```

AST · строки 103–103

```
103 Возвращает !isCompound()
```

<a id="sym-1606401"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 107 · function

```
const MetaData & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getMetaData() const
```

Границы Ctags · строки 107–108

```
108 Возвращает getHeader().getMetaData()
```

<a id="sym-1606402"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getDataType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 114 · function

```
const DataType & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getDataType() const
```

Границы Ctags · строки 114–115

```
115 Возвращает getHeader().getDataType()
```

<a id="sym-1606403"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 121 · function

```
TimeSamplingPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getTimeSampling() const
```

AST · строки 121–122

```
122 Возвращает getHeader().getTimeSampling()
```

<a id="sym-1606404"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getObject

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 127 · prototype

```
ObjectWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getObject()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606405"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getParent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 132 · prototype

```
CompoundPropertyWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::getParent()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606406"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::asScalarPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 139 · prototype

```
ScalarPropertyWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::asScalarPtr()
```

Комментарий исходника

```
! Up-cast this base property to a ScalarProperty, if such an
! upcast is valid. This can be checked with the \ref isScalar()
! function. If the upcast is not valid, an empty pointer will
! be returned. This default implementation returns an empty
! pointer.
```

<a id="sym-1606407"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::asArrayPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 146 · prototype

```
ArrayPropertyWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::asArrayPtr()
```

Комментарий исходника

```
! Up-cast this base property to an ArrayProperty, if such an
! upcast is valid. This can be checked with the \ref isArray()
! function. If the upcast is not valid, an empty pointer will
! be returned. This default implementation returns an empty
! pointer.
```

<a id="sym-1606408"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::asCompoundPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/BasePropertyWriter.h, строка 153 · prototype

```
CompoundPropertyWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::BasePropertyWriter::asCompoundPtr()
```

Комментарий исходника

```
! Up-cast this base property to a CompoundProperty, if such an
! upcast is valid. This can be checked with the \ref isCompound()
! function. If the upcast is not valid, an empty pointer will
! be returned. This default implementation returns an empty
! pointer.
```

<a id="sym-1606409"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::~CompoundPropertyReader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyReader.h, строка 59 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::~CompoundPropertyReader()
```

Комментарий исходника

```
! Virtual destructor
! ...
```

<a id="sym-1606410"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getNumProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyReader.h, строка 67 · prototype

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getNumProperties()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606411"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getPropertyHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyReader.h, строка 71 · prototype

```
const PropertyHeader & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getPropertyHeader(size_t i)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606412"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getPropertyHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyReader.h, строка 76 · prototype

```
const PropertyHeader * Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getPropertyHeader(const std::string & iName)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606413"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyReader.h, строка 82 · prototype

```
ScalarPropertyReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getScalarProperty(const std::string & iName)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606414"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyReader.h, строка 88 · prototype

```
ArrayPropertyReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getArrayProperty(const std::string & iName)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606415"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getCompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyReader.h, строка 94 · prototype

```
CompoundPropertyReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getCompoundProperty(const std::string & iName)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606416"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyReader.h, строка 100 · prototype

```
BasePropertyReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getProperty(const std::string & iName)
```

Комментарий исходника

```
! Get a base property by name.
! That property can be safely upcast.
! This is a convenience function that uses getPropertyHeader and
! the various named "get" functions here.
```

<a id="sym-1606417"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyReader.h, строка 108 · prototype

```
ScalarPropertyReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getScalarProperty(size_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606418"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyReader.h, строка 116 · prototype

```
ArrayPropertyReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getArrayProperty(size_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606419"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getCompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyReader.h, строка 124 · prototype

```
CompoundPropertyReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getCompoundProperty(size_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606420"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyReader.h, строка 130 · prototype

```
BasePropertyReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyReader::getProperty(size_t i)
```

Комментарий исходника

```
! Get a base property by index.
! It is an error to call with out-of-range indices.
! This is a convenience function that uses getPropertyHeader and
! the various named "get" functions here.
```

<a id="sym-1606421"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::~CompoundPropertyWriter

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyWriter.h, строка 57 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::~CompoundPropertyWriter()
```

Комментарий исходника

```
! Virtual destructor
! ...
```

<a id="sym-1606422"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::getNumProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyWriter.h, строка 65 · prototype

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::getNumProperties()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606423"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::getPropertyHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyWriter.h, строка 70 · prototype

```
const PropertyHeader & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::getPropertyHeader(size_t i)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606424"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::getPropertyHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyWriter.h, строка 80 · prototype

```
const PropertyHeader * Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::getPropertyHeader(const std::string & iName)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606425"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::getProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyWriter.h, строка 89 · prototype

```
BasePropertyWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::getProperty(size_t i)
```

Комментарий исходника

```
! It is an error to request for a property by index out of range.
! This returns a property that has ALREADY BEEN ADDED.
! This will throw an exception on out-of-range access.
! There is a possibility it could return a NULL pointer, if the
! added property has been closed (deleted).
! This is just a convenience function which calls getPropertyHeader
! and then getProperty.
```

<a id="sym-1606426"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::getProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyWriter.h, строка 94 · prototype

```
BasePropertyWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::getProperty(const std::string & iName)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606427"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::createScalarProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyWriter.h, строка 101 · prototype

```
ScalarPropertyWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::createScalarProperty(const std::string & iName,const MetaData & iMetaData,const DataType & iDataType,uint32_t iTimeSamplingIndex)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606428"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::createArrayProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyWriter.h, строка 111 · prototype

```
ArrayPropertyWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::createArrayProperty(const std::string & iName,const MetaData & iMetaData,const DataType & iDataType,uint32_t iTimeSamplingIndex)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606429"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::createCompoundProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/CompoundPropertyWriter.h, строка 120 · prototype

```
CompoundPropertyWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::CompoundPropertyWriter::createCompoundProperty(const std::string & iName,const MetaData & iMetaData)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606430"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::DataType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/DataType.h, строка 59 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::DataType()
```

AST · строки 59–60

```
60 Инициализирует — : m_pod( kUnknownPOD ), m_extent( 0 )
60 Пустое тело функции.
```

<a id="sym-1606431"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::DataType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/DataType.h, строка 66 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::DataType(PlainOldDataType iPod,uint8_t iExtent=1)
```

AST · строки 66–67

```
67 Инициализирует — : m_pod( iPod ), m_extent( iExtent )
67 Пустое тело функции.
```

<a id="sym-1606432"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::getPod

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/DataType.h, строка 74 · function

```
PlainOldDataType Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::getPod() const
```

AST · строки 74–74

```
74 Возвращает m_pod
```

<a id="sym-1606433"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::setPod

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/DataType.h, строка 78 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::setPod(PlainOldDataType iPod)
```

Выполняет присваивание m_pod из iPod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в m_pod значение iPod
```

<a id="sym-1606434"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::getExtent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/DataType.h, строка 82 · function

```
uint8_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::getExtent() const
```

AST · строки 82–82

```
82 Возвращает m_extent
```

<a id="sym-1606435"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::setExtent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/DataType.h, строка 86 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::setExtent(uint8_t iExtent)
```

Выполняет присваивание m_extent из iExtent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в m_extent значение iExtent
```

<a id="sym-1606436"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::getNumBytes

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/DataType.h, строка 96 · function

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::getNumBytes() const
```

AST · строки 96–99

```
98 Возвращает PODNumBytes( m_pod ) * ( size_t )m_extent
```

<a id="sym-1606437"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/DataType.h, строка 103 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::operator ==(const DataType & b) const
```

AST · строки 103–107

```
105 Возвращает ( ( m_pod == b.m_pod ) && ( m_extent == b.m_extent ) )
```

<a id="sym-1606438"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::operator <

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/DataType.h, строка 113 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::DataType::operator <(const DataType & b) const
```

AST · строки 113–118

```
115 Если ( m_pod < b.m_pod )
115   Возвращает true
116 Иначе
116   Если ( m_pod > b.m_pod )
116     Возвращает false
117   Иначе
117     Возвращает ( m_extent < b.m_extent )
```

<a id="sym-1606439"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::operator <<

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/DataType.h, строка 133 · function

```
std::ostream & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::operator <<(std::ostream & ostr,const DataType & a)
```

Границы Ctags · строки 133–141

```
135 Операция — ostr << PODName( a.getPod() )
136 Если ( a.getExtent() > 1 )
138   Операция — ostr << "[" << ( size_t )a.getExtent() << "]"
140 Возвращает ostr
```

<a id="sym-1606440"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::GetLibraryVersion

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/Foundation.h, строка 88 · prototype

```
ALEMBIC_EXPORT std::string Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::GetLibraryVersion()
```

Комментарий исходника

```
! Helper function which returns the version and date built in a string
! e.g. "Alembic 1.0.0 (built Jul  6 2011)"
```

<a id="sym-1606441"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::GetLibraryVersionShort

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/Foundation.h, строка 91 · prototype

```
ALEMBIC_EXPORT std::string Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::GetLibraryVersionShort()
```

Комментарий исходника

```
! Returns just the version number, as a string, of the Alembic library.
! e.g. "1.0.0"
```

<a id="sym-1606442"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::MetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 101 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::MetaData()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1606443"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::MetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 105 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::MetaData(const MetaData & iCopy)
```

AST · строки 105–105

```
105 Инициализирует — : m_tokenMap( iCopy.m_tokenMap )
105 Пустое тело функции.
```

<a id="sym-1606444"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::operator =

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 109 · function

```
MetaData & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::operator =(const MetaData & iCopy)
```

Границы Ctags · строки 109–113

```
111 Записывает в m_tokenMap значение iCopy.m_tokenMap
112 Возвращает *this
```

<a id="sym-1606445"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::deserialize

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 123 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::deserialize(const std::string & iFrom)
```

AST · строки 123–127

```
125 Вызывает m_tokenMap.clear()
126 Вызывает m_tokenMap.setUnique( iFrom, ';', '=', true )
```

<a id="sym-1606446"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::serialize

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 132 · function

```
std::string Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::serialize() const
```

Возвращает результат m_tokenMap.get с аргументами  ';', '=', true . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает m_tokenMap.get( ';', '=', true )
```

<a id="sym-1606447"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::size

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 140 · function

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::size() const
```

Возвращает результат m_tokenMap.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает m_tokenMap.size()
```

<a id="sym-1606448"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::begin

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 148 · function

```
const_iterator Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::begin() const
```

Возвращает результат m_tokenMap.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает m_tokenMap.begin()
```

<a id="sym-1606449"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::end

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 152 · function

```
const_iterator Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::end() const
```

Возвращает результат m_tokenMap.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает m_tokenMap.end()
```

<a id="sym-1606450"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::rbegin

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 156 · function

```
const_reverse_iterator Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::rbegin() const
```

Возвращает результат m_tokenMap.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает m_tokenMap.rbegin()
```

<a id="sym-1606451"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::rend

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 160 · function

```
const_reverse_iterator Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::rend() const
```

Возвращает результат m_tokenMap.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает m_tokenMap.rend()
```

<a id="sym-1606452"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 168 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::set(const std::string & iKey,const std::string & iData)
```

Передаёт управление m_tokenMap.setValue с аргументами  iKey, iData . Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает m_tokenMap.setValue( iKey, iData )
```

<a id="sym-1606453"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::setUnique

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 177 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::setUnique(const std::string & iKey,const std::string & iData)
```

AST · строки 177–188

```
179 Объявляет — std::string found = m_tokenMap.value( iKey );
180 Если ( found == "" )
182   Вызывает m_tokenMap.setValue( iKey, iData )
184 Иначе
184   Если ( found != iData )
186     Вызывает ABCA_THROW( "Key: " << iKey << " already exists in MetaData" )
```

<a id="sym-1606454"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 192 · function

```
std::string Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::get(const std::string & iKey) const
```

Возвращает результат m_tokenMap.value с аргументами  iKey . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает m_tokenMap.value( iKey )
```

<a id="sym-1606455"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::getRequired

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 199 · function

```
std::string Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::getRequired(const std::string & iKey) const
```

AST · строки 199–207

```
201 Объявляет — std::string ret = m_tokenMap.value( iKey );
202 Если ( ret == "" )
204   Вызывает ABCA_THROW( "Key: " << iKey << " did not exist in MetaData" )
206 Возвращает ret
```

<a id="sym-1606456"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::append

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 211 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::append(const MetaData & iMetaData)
```

AST · строки 211–218

```
213 Цикл — for ( const_iterator iter = iMetaData.begin(); iter != iMetaData.end(); ++iter )
216   Вызывает set( (*iter).first, (*iter).second )
```

<a id="sym-1606457"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::appendOnlyUnique

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 222 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::appendOnlyUnique(const MetaData & iMetaData)
```

AST · строки 222–232

```
224 Цикл — for ( const_iterator iter = iMetaData.begin(); iter != iMetaData.end(); ++iter )
227   Если ( !m_tokenMap.tokenExists( (*iter).first ) )
229     Вызывает set( (*iter).first, (*iter).second )
```

<a id="sym-1606458"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::appendUnique

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 236 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::appendUnique(const MetaData & iMetaData)
```

AST · строки 236–243

```
238 Цикл — for ( const_iterator iter = iMetaData.begin(); iter != iMetaData.end(); ++iter )
241   Вызывает setUnique( (*iter).first, (*iter).second )
```

<a id="sym-1606459"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 256 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::matches(const MetaData & iMetaData) const
```

AST · строки 256–267

```
258 Цикл — for ( const_iterator iter = iMetaData.begin(); iter != iMetaData.end(); ++iter )
261   Если ( get( (*iter).first ) != (*iter).second )
263     Возвращает false
266 Возвращает true
```

<a id="sym-1606460"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::matchesOverlap

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 271 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::matchesOverlap(const MetaData & iMetaData) const
```

AST · строки 271–283

```
273 Цикл — for ( const_iterator iter = iMetaData.begin(); iter != iMetaData.end(); ++iter )
276   Объявляет — std::string found = get( (*iter).first );
277   Если ( found != "" && found != (*iter).second )
279     Возвращает false
282 Возвращает true
```

<a id="sym-1606461"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::matchesExactly

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/MetaData.h, строка 288 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::MetaData::matchesExactly(const MetaData & iMetaData) const
```

Возвращает результат m_tokenMap.exactMatch с аргументами  iMetaData.m_tokenMap . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает m_tokenMap.exactMatch( iMetaData.m_tokenMap )
```

<a id="sym-1606462"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::ObjectHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectHeader.h, строка 56 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::ObjectHeader()
```

AST · строки 56–59

```
57 Инициализирует — : m_name() , m_fullName() , m_metaData()
59 Пустое тело функции.
```

<a id="sym-1606463"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::ObjectHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectHeader.h, строка 63 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::ObjectHeader(const std::string & iName,const MetaData & iMetaData)
```

AST · строки 63–67

```
65 Инициализирует — : m_name( iName ) , m_fullName( "" ) , m_metaData( iMetaData )
67 Пустое тело функции.
```

<a id="sym-1606464"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::ObjectHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectHeader.h, строка 71 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::ObjectHeader(const std::string & iName,const std::string & iFullName,const MetaData & iMetaData)
```

AST · строки 71–76

```
74 Инициализирует — : m_name( iName ) , m_fullName( iFullName ) , m_metaData( iMetaData )
76 Пустое тело функции.
```

<a id="sym-1606465"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectHeader.h, строка 83 · function

```
const std::string & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::getName() const
```

Границы Ctags · строки 83–83

```
83 Возвращает m_name
```

<a id="sym-1606466"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::setName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectHeader.h, строка 84 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::setName(const std::string & iName)
```

Выполняет присваивание m_name из iName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в m_name значение iName
```

<a id="sym-1606467"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::getFullName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectHeader.h, строка 88 · function

```
const std::string & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::getFullName() const
```

Границы Ctags · строки 88–88

```
88 Возвращает m_fullName
```

<a id="sym-1606468"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::setFullName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectHeader.h, строка 89 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::setFullName(const std::string & iFullName)
```

Выполняет присваивание m_fullName из iFullName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в m_fullName значение iFullName
```

<a id="sym-1606469"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectHeader.h, строка 93 · function

```
const MetaData & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::getMetaData() const
```

Границы Ctags · строки 93–93

```
93 Возвращает m_metaData
```

<a id="sym-1606470"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectHeader.h, строка 94 · function

```
MetaData & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectHeader::getMetaData()
```

Границы Ctags · строки 94–94

```
94 Возвращает m_metaData
```

<a id="sym-1606471"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::~ObjectReader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 61 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::~ObjectReader()
```

Комментарий исходника

```
! Virtual destructor
! ...
```

<a id="sym-1606472"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 70 · prototype

```
const ObjectHeader & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getHeader() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606473"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 76 · function

```
const std::string & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getName() const
```

Границы Ctags · строки 76–77

```
77 Возвращает getHeader().getName()
```

<a id="sym-1606474"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getFullName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 83 · function

```
const std::string & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getFullName() const
```

Границы Ctags · строки 83–84

```
84 Возвращает getHeader().getFullName()
```

<a id="sym-1606475"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 92 · function

```
const MetaData & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getMetaData() const
```

Границы Ctags · строки 92–93

```
93 Возвращает getHeader().getMetaData()
```

<a id="sym-1606476"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 107 · prototype

```
ArchiveReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getArchive()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606477"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getParent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 118 · prototype

```
ObjectReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getParent()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606478"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 124 · prototype

```
CompoundPropertyReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getProperties()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606479"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getNumChildren

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 132 · prototype

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getNumChildren()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606480"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getChildHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 136 · prototype

```
const ObjectHeader & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getChildHeader(size_t i)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606481"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getChildHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 141 · prototype

```
const ObjectHeader * Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getChildHeader(const std::string & iName)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606482"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getChild

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 146 · prototype

```
ObjectReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getChild(const std::string & iName)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606483"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getChild

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 152 · prototype

```
ObjectReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getChild(size_t i)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606484"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getPropertiesHash

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 160 · prototype

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getPropertiesHash(Util::Digest & oDigest)
```

Комментарий исходника

```
! If an aggregated properties hash exists fill oDigest with it and
! return true, if it doesn't exist return false
```

<a id="sym-1606485"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getChildrenHash

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 164 · prototype

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::getChildrenHash(Util::Digest & oDigest)
```

Комментарий исходника

```
! If an aggregated child objects hash exists fill oDigest with it and
! return true, if it doesn't exist return false
```

<a id="sym-1606486"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::asObjectPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectReader.h, строка 172 · prototype

```
ObjectReaderPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectReader::asObjectPtr()
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606487"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::~ObjectWriter

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 61 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::~ObjectWriter()
```

Комментарий исходника

```
! Virtual destructor
! ...
```

<a id="sym-1606488"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 71 · prototype

```
const ObjectHeader & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getHeader() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606489"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 77 · function

```
const std::string & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getName() const
```

Границы Ctags · строки 77–78

```
78 Возвращает getHeader().getName()
```

<a id="sym-1606490"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getFullName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 83 · function

```
const std::string & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getFullName() const
```

Границы Ctags · строки 83–84

```
84 Возвращает getHeader().getFullName()
```

<a id="sym-1606491"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 95 · function

```
const MetaData & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getMetaData() const
```

Границы Ctags · строки 95–96

```
96 Возвращает getHeader().getMetaData()
```

<a id="sym-1606492"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 110 · prototype

```
ArchiveWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getArchive()
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606493"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getParent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 121 · prototype

```
ObjectWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getParent()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606494"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 127 · prototype

```
CompoundPropertyWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getProperties()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606495"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getNumChildren

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 137 · prototype

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getNumChildren()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606496"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getChildHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 142 · prototype

```
const ObjectHeader & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getChildHeader(size_t i)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606497"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getChildHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 152 · prototype

```
const ObjectHeader * Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getChildHeader(const std::string & iName)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606498"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getChild

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 165 · prototype

```
ObjectWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getChild(size_t i)
```

Комментарий исходника

```
! Returns a pointer to an object writer at the given index,
! that has ALREADY BEEN ADDED. It is an error to request a child
! with an out of range index, and an exception will be thrown.
! In a strange case,
! this will return an empty pointer if the writer has been
! added in the past, but was closed (deleted). There is really
! no distinction between an empty weak pointer and a weak pointer
! to an expired object, so we simply return an empty pointer
! if the object had been created but no longer exists.
! This is just a convenience function that uses getChildHeader
! and getChild( name );
```

<a id="sym-1606499"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getChild

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 170 · prototype

```
ObjectWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::getChild(const std::string & iName)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606500"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::createChild

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 176 · prototype

```
ObjectWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::createChild(const ObjectHeader & iHeader)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606501"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::asObjectPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ObjectWriter.h, строка 180 · prototype

```
ObjectWriterPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ObjectWriter::asObjectPtr()
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606502"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::PropertyHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 84 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::PropertyHeader()
```

AST · строки 84–89

```
85 Инициализирует — : m_name(), m_propertyType( kScalarProperty ), m_metaData(), m_dataType(), m_timeSampling()
89 Пустое тело функции.
```

<a id="sym-1606503"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::PropertyHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 93 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::PropertyHeader(const std::string & iName,const MetaData & iMetaData)
```

AST · строки 93–99

```
95 Инициализирует — : m_name( iName ), m_propertyType( kCompoundProperty ), m_metaData( iMetaData ), m_dataType(), m_timeSampling()
99 Пустое тело функции.
```

<a id="sym-1606504"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::PropertyHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 103 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::PropertyHeader(const std::string & iName,PropertyType iPropType,const MetaData & iMetaData,const DataType & iDataType,const TimeSamplingPtr & iTsamp)
```

AST · строки 103–112

```
108 Инициализирует — : m_name( iName ), m_propertyType( iPropType ), m_metaData( iMetaData ), m_dataType( iDataType ), m_timeSampling( iTsamp )
112 Пустое тело функции.
```

<a id="sym-1606505"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::PropertyHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 116 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::PropertyHeader(const PropertyHeader & iCopy)
```

AST · строки 116–121

```
117 Инициализирует — : m_name( iCopy.m_name ), m_propertyType( iCopy.m_propertyType ), m_metaData( iCopy.m_metaData ), m_dataType( iCopy.m_dataType ), m_timeSampling( iCopy.m_timeSampling )
121 Пустое тело функции.
```

<a id="sym-1606506"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::operator =

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 125 · function

```
PropertyHeader & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::operator =(const PropertyHeader & iCopy)
```

Границы Ctags · строки 125–133

```
127 Записывает в m_name значение iCopy.m_name
128 Записывает в m_propertyType значение iCopy.m_propertyType
129 Записывает в m_metaData значение iCopy.m_metaData
130 Записывает в m_dataType значение iCopy.m_dataType
131 Записывает в m_timeSampling значение iCopy.m_timeSampling
132 Возвращает *this
```

<a id="sym-1606507"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 137 · function

```
const std::string & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::getName() const
```

Границы Ctags · строки 137–137

```
137 Возвращает m_name
```

<a id="sym-1606508"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::setName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 139 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::setName(const std::string & iName)
```

Выполняет присваивание m_name из iName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в m_name значение iName
```

<a id="sym-1606509"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::getPropertyType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 143 · function

```
PropertyType Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::getPropertyType() const
```

AST · строки 143–143

```
143 Возвращает m_propertyType
```

<a id="sym-1606510"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::setPropertyType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 145 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::setPropertyType(PropertyType iPtyp)
```

Выполняет присваивание m_propertyType из iPtyp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–145

```
145 Записывает в m_propertyType значение iPtyp
```

<a id="sym-1606511"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::isScalar

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 149 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::isScalar() const
```

Результат определяет оператор == для левого операнда m_propertyType и правого операнда kScalarProperty.

AST · строки 149–149

```
149 Возвращает m_propertyType == kScalarProperty
```

<a id="sym-1606512"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::isArray

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 153 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::isArray() const
```

Результат определяет оператор == для левого операнда m_propertyType и правого операнда kArrayProperty.

AST · строки 153–153

```
153 Возвращает m_propertyType == kArrayProperty
```

<a id="sym-1606513"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::isCompound

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 157 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::isCompound() const
```

Результат определяет оператор == для левого операнда m_propertyType и правого операнда kCompoundProperty.

AST · строки 157–157

```
157 Возвращает m_propertyType == kCompoundProperty
```

<a id="sym-1606514"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::isSimple

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 161 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::isSimple() const
```

AST · строки 161–161

```
161 Возвращает !isCompound()
```

<a id="sym-1606515"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 165 · function

```
const MetaData & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::getMetaData() const
```

Границы Ctags · строки 165–165

```
165 Возвращает m_metaData
```

<a id="sym-1606516"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::setMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 167 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::setMetaData(const MetaData & iMetaData)
```

Выполняет присваивание m_metaData из iMetaData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–167

```
167 Записывает в m_metaData значение iMetaData
```

<a id="sym-1606517"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::getDataType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 173 · function

```
const DataType & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::getDataType() const
```

Границы Ctags · строки 173–173

```
173 Возвращает m_dataType
```

<a id="sym-1606518"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::setDataType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 175 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::setDataType(const DataType & iDataType)
```

Выполняет присваивание m_dataType из iDataType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–175

```
175 Записывает в m_dataType значение iDataType
```

<a id="sym-1606519"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 181 · function

```
TimeSamplingPtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::getTimeSampling() const
```

AST · строки 181–182

```
182 Возвращает m_timeSampling
```

<a id="sym-1606520"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/PropertyHeader.h, строка 184 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::PropertyHeader::setTimeSampling(const TimeSamplingPtr & iTsamp)
```

Выполняет присваивание m_timeSampling из iTsamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–185

```
185 Записывает в m_timeSampling значение iTsamp
```

<a id="sym-1606521"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleID::ReadArraySampleID

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ReadArraySampleCache.h, строка 60 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleID::ReadArraySampleID()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1606522"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleID::ReadArraySampleID

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ReadArraySampleCache.h, строка 63 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleID::ReadArraySampleID(const ArraySample::Key & iSampleKey,ArraySamplePtr iSample)
```

AST · строки 63–66

```
65 Инициализирует — : m_sampleKey( iSampleKey ), m_sample( iSample )
66 Пустое тело функции.
```

<a id="sym-1606523"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleID::getKey

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ReadArraySampleCache.h, строка 73 · function

```
const ArraySample::Key & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleID::getKey() const
```

Границы Ctags · строки 73–74

```
74 Возвращает m_sampleKey
```

<a id="sym-1606524"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleID::getSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ReadArraySampleCache.h, строка 78 · function

```
ArraySamplePtr Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleID::getSample() const
```

AST · строки 78–79

```
79 Возвращает m_sample
```

<a id="sym-1606525"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleID::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ReadArraySampleCache.h, строка 83 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleID::valid() const
```

AST · строки 83–86

```
85 Возвращает ( m_sample && m_sample->valid() )
```

<a id="sym-1606526"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleID::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ReadArraySampleCache.h, строка 90 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleID::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

Комментарий исходника

```
! Unspecified bool type cast
! ...
```

<a id="sym-1606527"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleCache::~ReadArraySampleCache

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ReadArraySampleCache.h, строка 117 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleCache::~ReadArraySampleCache()
```

Комментарий исходника

```
! Virtual destructor
! ...
```

<a id="sym-1606528"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleCache::find

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ReadArraySampleCache.h, строка 122 · prototype

```
ReadArraySampleID Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleCache::find(const ArraySample::Key & iKey)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606529"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleCache::store

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ReadArraySampleCache.h, строка 133 · prototype

```
ReadArraySampleID Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ReadArraySampleCache::store(const ArraySample::Key & iKey,ArraySamplePtr iSamp)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606530"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::~ScalarPropertyReader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarPropertyReader.h, строка 59 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::~ScalarPropertyReader()
```

Комментарий исходника

```
! Virtual destructor
! ...
```

<a id="sym-1606531"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarPropertyReader.h, строка 70 · prototype

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::getNumSamples()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606532"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarPropertyReader.h, строка 74 · prototype

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::isConstant()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606533"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::getSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarPropertyReader.h, строка 91 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::getSample(index_t iSample,void * iIntoLocation)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606534"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::getFloorIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarPropertyReader.h, строка 98 · prototype

```
std::pair<index_t,chrono_t> Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::getFloorIndex(chrono_t iTime)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606535"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::getCeilIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarPropertyReader.h, строка 104 · prototype

```
std::pair<index_t,chrono_t> Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::getCeilIndex(chrono_t iTime)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606536"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::getNearIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarPropertyReader.h, строка 108 · prototype

```
std::pair<index_t,chrono_t> Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyReader::getNearIndex(chrono_t iTime)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606537"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyWriter::~ScalarPropertyWriter

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarPropertyWriter.h, строка 59 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyWriter::~ScalarPropertyWriter()
```

Комментарий исходника

```
! Virtual destructor
! ...
```

<a id="sym-1606538"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyWriter::setSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarPropertyWriter.h, строка 77 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyWriter::setSample(const void * iSamp)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606539"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyWriter::setFromPreviousSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarPropertyWriter.h, строка 81 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyWriter::setFromPreviousSample()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606540"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyWriter::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarPropertyWriter.h, строка 85 · prototype

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyWriter::getNumSamples()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606541"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyWriter::setTimeSamplingIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarPropertyWriter.h, строка 91 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarPropertyWriter::setTimeSamplingIndex(uint32_t iIndex)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606542"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::~Data

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 72 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::~Data()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1606543"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::setToDefault

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 74 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::setToDefault()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606544"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::copyFrom

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 75 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::copyFrom(const void * iData)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606545"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::equalTo

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 76 · prototype

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::equalTo(const void * iData) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606546"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::equalEpsilon

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 77 · prototype

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::equalEpsilon(const void * iData,double iEpsilon) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606547"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::lessThan

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 79 · prototype

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::lessThan(const void * iData) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606548"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::getData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 80 · prototype

```
const void * Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::Data::getData() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1606549"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::ScalarSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 86 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::ScalarSample(const DataType & iDataType)
```

Комментарий исходника

```
! Construct from given data type and data. Data will be
! copied. If given data is NULL, internal data will be
! set to default value.
```

<a id="sym-1606550"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::copyFrom

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 92 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::copyFrom(const void * iData)
```

Передаёт управление m_data->copyFrom с аргументами  iData . Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает m_data->copyFrom( iData )
```

<a id="sym-1606551"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::getDataType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 103 · function

```
const DataType & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::getDataType() const
```

Границы Ctags · строки 103–103

```
103 Возвращает m_dataType
```

<a id="sym-1606552"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::getData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 107 · function

```
const void * Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::getData() const
```

Возвращает результат m_data->getData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает m_data->getData()
```

<a id="sym-1606553"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 116 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::operator ==(const void * iRhs) const
```

Возвращает результат m_data->equalTo с аргументами  iRhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает m_data->equalTo( iRhs )
```

<a id="sym-1606554"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 123 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::operator ==(const ScalarSample & iRhs) const
```

AST · строки 123–127

```
125 Возвращает ( iRhs.getDataType() == m_dataType ) && m_data->equalTo( iRhs.getData() )
```

<a id="sym-1606555"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::equalWithRelAbsError

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 132 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::equalWithRelAbsError(const void * iRhs,double iRelAbsError) const
```

Возвращает результат m_data->equalEpsilon с аргументами  iRhs, iRelAbsError . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–136

```
135 Возвращает m_data->equalEpsilon( iRhs, iRelAbsError )
```

<a id="sym-1606556"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::equalWithRelAbsError

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 140 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::equalWithRelAbsError(const ScalarSample & iRhs,double iRelAbsError) const
```

AST · строки 140–145

```
143 Возвращает ( iRhs.getDataType() == m_dataType ) && m_data->equalEpsilon( iRhs.getData(), iRelAbsError )
```

<a id="sym-1606557"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::operator <

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 149 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::operator <(const void * iRhs) const
```

Возвращает результат m_data->lessThan с аргументами  iRhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает m_data->lessThan( iRhs )
```

<a id="sym-1606558"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::operator <

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 156 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::operator <(const ScalarSample & iRhs) const
```

AST · строки 156–170

```
158 Если ( m_dataType < iRhs.getDataType() )
160   Возвращает true
162 Иначе
162   Если ( m_dataType > iRhs.getDataType() )
164     Возвращает false
166   Иначе
168     Возвращает m_data->lessThan( iRhs.getData() )
```

<a id="sym-1606559"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::setToDefault

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/ScalarSample.h, строка 178 · function

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::ScalarSample::setToDefault()
```

Передаёт управление m_data->setToDefault без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает m_data->setToDefault()
```

<a id="sym-1606560"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::TimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 64 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::TimeSampling(const TimeSamplingType & iTimeSamplingType,const std::vector<chrono_t> & iSampleTimes)
```

Комментарий исходника

```
! The TimeSampling class is really a portable interface, usable
! via aggregation, that the SimplePropertyReaders and Writers (and
! their derived classes) can use to provide consistent time-sampling
! introspection to clients.
```

<a id="sym-1606561"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::TimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 71 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::TimeSampling(chrono_t iTimePerCycle,chrono_t iStartTime)
```

Комментарий исходника

```
! Convenience constructor which creates uniform time sampling with
! the specified time per cycle and the specified start time.
```

<a id="sym-1606562"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::TimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 73 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::TimeSampling()
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается TimeSampling(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1606563"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::TimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 75 · prototype

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::TimeSampling(const TimeSampling & copy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606564"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::operator =

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 76 · prototype

```
TimeSampling & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::operator =(const TimeSampling & copy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606565"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 78 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::operator ==(const TimeSampling & iRhs) const
```

AST · строки 78–82

```
80 Возвращает (m_timeSamplingType == iRhs.m_timeSamplingType && m_sampleTimes == iRhs.m_sampleTimes)
```

<a id="sym-1606566"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getNumStoredTimes

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 88 · function

```
size_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getNumStoredTimes() const
```

Возвращает результат m_sampleTimes.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает m_sampleTimes.size()
```

<a id="sym-1606567"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getStoredTimes

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 93 · function

```
const std::vector<chrono_t> & Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getStoredTimes() const
```

Границы Ctags · строки 93–96

```
95 Возвращает m_sampleTimes
```

<a id="sym-1606568"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getTimeSamplingType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 98 · function

```
TimeSamplingType Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getTimeSamplingType() const
```

AST · строки 98–101

```
100 Возвращает m_timeSamplingType
```

<a id="sym-1606569"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getSampleTime

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 105 · prototype

```
chrono_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getSampleTime(index_t iIndex) const
```

Комментарий исходника

```
! Get the time of any sample
! it is invalid to call this for out-of-range indices.
```

<a id="sym-1606570"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getFloorIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 111 · prototype

```
std::pair<index_t,chrono_t> Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getFloorIndex(chrono_t iTime,index_t iNumSamples) const
```

Комментарий исходника

```
! Find the largest valid index that has a time less than or equal
! to the given time. Invalid to call this with zero samples.
! If the minimum sample time is greater than iTime, index
! 0 will be returned.
```

<a id="sym-1606571"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getCeilIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 118 · prototype

```
std::pair<index_t,chrono_t> Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getCeilIndex(chrono_t iTime,index_t iNumSamples) const
```

Комментарий исходника

```
! Find the smallest valid index that has a time greater
! than the given time. Invalid to call this with zero samples.
! If the maximum sample time is less than iTime, index
! numSamples-1 will be returned.
```

<a id="sym-1606572"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getNearIndex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 123 · prototype

```
std::pair<index_t,chrono_t> Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::getNearIndex(chrono_t iTime,index_t iNumSamples) const
```

Комментарий исходника

```
! Find the valid index with the closest time to the given
! time. Invalid to call this with zero samples.
```

<a id="sym-1606573"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSampling.h, строка 135 · prototype

```
void Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSampling::init()
```

Комментарий исходника

```
sanity checks the data coming in
```

<a id="sym-1606574"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::AcyclicNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSamplingType.h, строка 71 · prototype

```
uint32_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::AcyclicNumSamples()
```

Реализация для этой записи пока не установлена.

<a id="sym-1606575"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::AcyclicTimePerCycle

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSamplingType.h, строка 72 · prototype

```
chrono_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::AcyclicTimePerCycle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1606576"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::TimeSamplingType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSamplingType.h, строка 77 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::TimeSamplingType()
```

AST · строки 77–79

```
78 Инициализирует — : m_numSamplesPerCycle( 1 ), m_timePerCycle( 1.0 )
79 Пустое тело функции.
```

<a id="sym-1606577"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::TimeSamplingType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSamplingType.h, строка 83 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::TimeSamplingType(chrono_t iTimePerCycle)
```

AST · строки 83–91

```
84 Инициализирует — : m_numSamplesPerCycle( 1 ) , m_timePerCycle( iTimePerCycle )
87 Вызывает ABCA_ASSERT( m_timePerCycle > 0.0 && m_timePerCycle < AcyclicTimePerCycle(), "Time per cycle must be greater than 0 " << "and can not be ACYCLIC_TIME_PER_CYCLE." )
```

<a id="sym-1606578"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::TimeSamplingType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSamplingType.h, строка 95 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::TimeSamplingType(uint32_t iNumSamplesPerCycle,chrono_t iTimePerCycle)
```

AST · строки 95–117

```
97 Инициализирует — : m_numSamplesPerCycle( iNumSamplesPerCycle ) , m_timePerCycle( iTimePerCycle )
100 Вызывает ABCA_ASSERT( // Acyclic ( m_timePerCycle == AcyclicTimePerCycle() && m_numSamplesPerCycle == AcyclicNumSamples() ) || // valid time per cycle ( m_timePerCycle > 0.0 && m_timePerCycle < AcyclicTimePerCycle() && // and valid samples per cycle m_numSamplesPerCycle > 0 && m_numSamplesPerCycle < AcyclicNumSamples() ), "Invalid Time Sampling Type, time per cycle: " << m_timePerCycle << " samples per cycle: " << m_numSamplesPerCycle )
```

<a id="sym-1606579"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::TimeSamplingType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSamplingType.h, строка 124 · function

```
Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::TimeSamplingType(AcyclicFlag)
```

AST · строки 124–128

```
126 Записывает в m_numSamplesPerCycle значение AcyclicNumSamples()
127 Записывает в m_timePerCycle значение AcyclicTimePerCycle()
```

<a id="sym-1606580"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSamplingType.h, строка 133 · prototype

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::operator ==(const TimeSamplingType & iRhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606581"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::isUniform

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSamplingType.h, строка 139 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::isUniform() const
```

Результат определяет оператор == для левого операнда m_numSamplesPerCycle и правого операнда 1.

AST · строки 139–139

```
139 Возвращает m_numSamplesPerCycle == 1
```

<a id="sym-1606582"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::isCyclic

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSamplingType.h, строка 140 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::isCyclic() const
```

AST · строки 140–144

```
142 Возвращает ( ( m_numSamplesPerCycle > 1 ) && ( m_numSamplesPerCycle < AcyclicNumSamples() ) )
```

<a id="sym-1606583"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::isAcyclic

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSamplingType.h, строка 145 · function

```
bool Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::isAcyclic() const
```

AST · строки 145–146

```
146 Возвращает m_numSamplesPerCycle == AcyclicNumSamples()
```

<a id="sym-1606584"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::getNumSamplesPerCycle

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSamplingType.h, строка 148 · function

```
uint32_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::getNumSamplesPerCycle() const
```

AST · строки 148–148

```
148 Возвращает m_numSamplesPerCycle
```

<a id="sym-1606585"></a>

## Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::getTimePerCycle

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreAbstract/TimeSamplingType.h, строка 150 · function

```
chrono_t Alembic::AbcCoreAbstract::ALEMBIC_VERSION_NS::TimeSamplingType::getTimePerCycle() const
```

AST · строки 150–150

```
150 Возвращает m_timePerCycle
```

<a id="sym-1606586"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::IFactory

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 51 · prototype

```
Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::IFactory()
```

Вхождение вызова · строки 51–51

```
51 В теле другой функции вызывается IFactory(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1606587"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::~IFactory

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 52 · prototype

```
Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::~IFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1606588"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 65 · prototype

```
Alembic::Abc::IArchive Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getArchive(const std::string & iFileName,CoreType & oType)
```

Комментарий исходника

```
! Try to open a file and set oType to the one that yields a successful
! oType, or kUnknown if the IArchive isn't valid
```

<a id="sym-1606589"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 70 · prototype

```
Alembic::Abc::IArchive Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getArchive(const std::string & iFileName)
```

Комментарий исходника

```
! Try to open a file and return IArchive.  If the file wasn't a valid
! file or known type and invalid archive is returned.
```

<a id="sym-1606590"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 74 · prototype

```
Alembic::Abc::IArchive Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getArchive(const std::vector<std::string> & iFileNames)
```

Комментарий исходника

```
! Open a series of alembic files, layering each file on top of the next
! to present a single IArchive
```

<a id="sym-1606591"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 81 · prototype

```
Alembic::Abc::IArchive Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getArchive(const std::vector<std::string> & iFileNames,CoreType & oType)
```

Комментарий исходника

```
! Try to open and layer a series of files file and return IArchive.
! If all of the files are invalid, an invalid archive is returned.
! If only some of the archives are invalid, only the good ones are
! opened and layered, while invalid ones are ignored.
```

<a id="sym-1606592"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 87 · prototype

```
Alembic::Abc::IArchive Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getArchive(const std::vector<std::istream * > & iStreams,CoreType & oType)
```

Комментарий исходника

```
! Use the streams (Alembic does not take ownership) to read the data from
! This is currently only valid for Ogawa.  The streams must all reference
! the same data.
```

<a id="sym-1606593"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::setHDF5CacheHierarchy

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 94 · function

```
void Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::setHDF5CacheHierarchy(bool iCacheHierarchy)
```

Выполняет присваивание m_cacheHierarchy из iCacheHierarchy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в m_cacheHierarchy значение iCacheHierarchy
```

<a id="sym-1606594"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getHDF5CacheHierarchy

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 100 · function

```
bool Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getHDF5CacheHierarchy() const
```

AST · строки 100–100

```
100 Возвращает m_cacheHierarchy
```

<a id="sym-1606595"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::setSampleCache

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 103 · function

```
void Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::setSampleCache(Alembic::AbcCoreAbstract::ReadArraySampleCachePtr iCachePtr)
```

Выполняет присваивание m_cachePtr из iCachePtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–107

```
106 Записывает в m_cachePtr значение iCachePtr
```

<a id="sym-1606596"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getSampleCache

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 110 · function

```
Alembic::AbcCoreAbstract::ReadArraySampleCachePtr Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getSampleCache() const
```

AST · строки 110–113

```
112 Возвращает m_cachePtr
```

<a id="sym-1606597"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getOgawaNumStreams

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 117 · function

```
size_t Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getOgawaNumStreams() const
```

AST · строки 117–117

```
117 Возвращает m_numStreams
```

<a id="sym-1606598"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::setOgawaNumStreams

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 121 · function

```
void Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::setOgawaNumStreams(size_t iNumStreams)
```

Выполняет присваивание m_numStreams из iNumStreams. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в m_numStreams значение iNumStreams
```

<a id="sym-1606599"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getOgawaReadStrategy

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 133 · function

```
OgawaReadStrategy Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getOgawaReadStrategy()
```

AST · строки 133–133

```
133 Возвращает m_readStrategy
```

<a id="sym-1606600"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::setOgawaReadStrategy

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 137 · function

```
void Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::setOgawaReadStrategy(OgawaReadStrategy iStrategy)
```

Выполняет присваивание m_readStrategy из iStrategy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в m_readStrategy значение iStrategy
```

<a id="sym-1606601"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getPolicy

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 144 · function

```
Alembic::Abc::ErrorHandler::Policy Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::getPolicy()
```

AST · строки 144–144

```
144 Возвращает m_policy
```

<a id="sym-1606602"></a>

## Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::setPolicy

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreFactory/IFactory.h, строка 147 · function

```
void Alembic::AbcCoreFactory::ALEMBIC_VERSION_NS::IFactory::setPolicy(Alembic::Abc::ErrorHandler::Policy iPolicy)
```

Выполняет присваивание m_policy из iPolicy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в m_policy значение iPolicy
```

<a id="sym-1606603"></a>

## Alembic::AbcCoreLayer::ALEMBIC_VERSION_NS::ReadArchive::ReadArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreLayer/Read.h, строка 54 · prototype

```
Alembic::AbcCoreLayer::ALEMBIC_VERSION_NS::ReadArchive::ReadArchive()
```

Вхождение вызова · строки 54–54

```
54 В теле другой функции вызывается ReadArchive(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1606604"></a>

## Alembic::AbcCoreLayer::ALEMBIC_VERSION_NS::ReadArchive::operator ()

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreLayer/Read.h, строка 58 · prototype

```
Alembic::AbcCoreAbstract::ArchiveReaderPtr Alembic::AbcCoreLayer::ALEMBIC_VERSION_NS::ReadArchive::operator ()(ArchiveReaderPtrs &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606605"></a>

## Alembic::AbcCoreLayer::ALEMBIC_VERSION_NS::SetPrune

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreLayer/Util.h, строка 54 · prototype

```
ALEMBIC_EXPORT void Alembic::AbcCoreLayer::ALEMBIC_VERSION_NS::SetPrune(Alembic::AbcCoreAbstract::MetaData & oMetaData,bool shouldPrune)
```

Комментарий исходника

```
! Used to mark that an Alembic object or property is meant to be pruned
! when read via AbcCoreLayer.  Pruning an object or compound property will
! also removes all of their children.
```

<a id="sym-1606606"></a>

## Alembic::AbcCoreLayer::ALEMBIC_VERSION_NS::SetReplace

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreLayer/Util.h, строка 61 · prototype

```
ALEMBIC_EXPORT void Alembic::AbcCoreLayer::ALEMBIC_VERSION_NS::SetReplace(Alembic::AbcCoreAbstract::MetaData & oMetaData,bool shouldReplace)
```

Комментарий исходника

```
! Used to mark that an Alembic object or property is meant to be replaced
! when read via AbcCoreLayer.  Replacing an object or compound property will
! also replace all of the children encountered so far.  Since pruning is more
! destructive it trumps replace.
```

<a id="sym-1606607"></a>

## Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::WriteArchive::WriteArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreOgawa/ReadWrite.h, строка 52 · prototype

```
Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::WriteArchive::WriteArchive()
```

Вхождение вызова · строки 52–52

```
52 В теле другой функции вызывается WriteArchive(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1606608"></a>

## Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::WriteArchive::operator ()

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreOgawa/ReadWrite.h, строка 55 · prototype

```
::Alembic::AbcCoreAbstract::ArchiveWriterPtr Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::WriteArchive::operator ()(const std::string & iFileName,const::Alembic::AbcCoreAbstract::MetaData & iMetaData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606609"></a>

## Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::WriteArchive::operator ()

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreOgawa/ReadWrite.h, строка 59 · prototype

```
::Alembic::AbcCoreAbstract::ArchiveWriterPtr Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::WriteArchive::operator ()(std::ostream * iStream,const::Alembic::AbcCoreAbstract::MetaData & iMetaData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606610"></a>

## Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::ReadArchive::ReadArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreOgawa/ReadWrite.h, строка 69 · prototype

```
Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::ReadArchive::ReadArchive()
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается ReadArchive(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1606611"></a>

## Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::ReadArchive::ReadArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreOgawa/ReadWrite.h, строка 73 · prototype

```
Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::ReadArchive::ReadArchive(size_t iNumStreams,bool iUseMMap)
```

Комментарий исходника

```
Open the file iNumStreams times and manage them internally. If iUseMMap
is true, then use memory mapped file I/O, otherwise use file streams.
```

<a id="sym-1606612"></a>

## Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::ReadArchive::ReadArchive

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreOgawa/ReadWrite.h, строка 78 · prototype

```
Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::ReadArchive::ReadArchive(const std::vector<std::istream * > & iStreams)
```

Комментарий исходника

```
Read from the provided streams, we do not own these, expect them
to remain open and all have the same data in them, and do not try to
delete them
```

<a id="sym-1606613"></a>

## Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::ReadArchive::operator ()

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreOgawa/ReadWrite.h, строка 82 · prototype

```
::Alembic::AbcCoreAbstract::ArchiveReaderPtr Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::ReadArchive::operator ()(const std::string & iFileName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606614"></a>

## Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::ReadArchive::operator ()

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcCoreOgawa/ReadWrite.h, строка 86 · prototype

```
::Alembic::AbcCoreAbstract::ArchiveReaderPtr Alembic::AbcCoreOgawa::ALEMBIC_VERSION_NS::ReadArchive::operator ()(const std::string & iFileName,::Alembic::AbcCoreAbstract::ReadArraySampleCachePtr iCache) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606615"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GetIArchiveBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ArchiveBounds.h, строка 51 · prototype

```
ALEMBIC_EXPORT Abc::IBox3dProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::GetIArchiveBounds(IArchive & iArchive,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1606616"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CreateOArchiveBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ArchiveBounds.h, строка 58 · prototype

```
ALEMBIC_EXPORT Abc::OBox3dProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::CreateOArchiveBounds(OArchive & iArchive,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1606617"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GetBasisNameFromBasisType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Basis.h, строка 58 · prototype

```
ALEMBIC_EXPORT std::string Alembic::AbcGeom::ALEMBIC_VERSION_NS::GetBasisNameFromBasisType(const BasisType basis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606618"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GetStepFromBasisType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Basis.h, строка 61 · prototype

```
ALEMBIC_EXPORT int Alembic::AbcGeom::ALEMBIC_VERSION_NS::GetStepFromBasisType(const BasisType basis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606619"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::CameraSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 54 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::CameraSample()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает reset()
```

<a id="sym-1606620"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::CameraSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 58 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::CameraSample(double iTop,double iBottom,double iLeft,double iRight)
```

Комментарий исходника

```
! Create a default sample and set the defaults so that they
! calculate the provided screen window.
```

<a id="sym-1606621"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getScreenWindow

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 60 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getScreenWindow(double & oTop,double & oBottom,double & oLeft,double & oRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606622"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getFocalLength

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 64 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getFocalLength() const
```

AST · строки 64–64

```
64 Возвращает m_focalLength
```

<a id="sym-1606623"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setFocalLength

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 67 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setFocalLength(double iVal)
```

Выполняет присваивание m_focalLength из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в m_focalLength значение iVal
```

<a id="sym-1606624"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getHorizontalAperture

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 70 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getHorizontalAperture() const
```

AST · строки 70–70

```
70 Возвращает m_horizontalAperture
```

<a id="sym-1606625"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setHorizontalAperture

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 73 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setHorizontalAperture(double iVal)
```

Выполняет присваивание m_horizontalAperture из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в m_horizontalAperture значение iVal
```

<a id="sym-1606626"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getHorizontalFilmOffset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 76 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getHorizontalFilmOffset() const
```

AST · строки 76–76

```
76 Возвращает m_horizontalFilmOffset
```

<a id="sym-1606627"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setHorizontalFilmOffset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 79 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setHorizontalFilmOffset(double iVal)
```

Выполняет присваивание m_horizontalFilmOffset из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–80

```
80 Записывает в m_horizontalFilmOffset значение iVal
```

<a id="sym-1606628"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getVerticalAperture

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 83 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getVerticalAperture() const
```

AST · строки 83–83

```
83 Возвращает m_verticalAperture
```

<a id="sym-1606629"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setVerticalAperture

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 86 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setVerticalAperture(double iVal)
```

Выполняет присваивание m_verticalAperture из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в m_verticalAperture значение iVal
```

<a id="sym-1606630"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getVerticalFilmOffset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 89 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getVerticalFilmOffset() const
```

AST · строки 89–89

```
89 Возвращает m_verticalFilmOffset
```

<a id="sym-1606631"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setVerticalFilmOffset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 92 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setVerticalFilmOffset(double iVal)
```

Выполняет присваивание m_verticalFilmOffset из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в m_verticalFilmOffset значение iVal
```

<a id="sym-1606632"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getLensSqueezeRatio

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 96 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getLensSqueezeRatio() const
```

AST · строки 96–96

```
96 Возвращает m_lensSqueezeRatio
```

<a id="sym-1606633"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setLensSqueezeRatio

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 100 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setLensSqueezeRatio(double iVal)
```

Выполняет присваивание m_lensSqueezeRatio из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–101

```
101 Записывает в m_lensSqueezeRatio значение iVal
```

<a id="sym-1606634"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getOverScanLeft

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 105 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getOverScanLeft()
```

AST · строки 105–105

```
105 Возвращает m_overscanLeft
```

<a id="sym-1606635"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setOverScanLeft

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 109 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setOverScanLeft(double iVal)
```

Выполняет присваивание m_overscanLeft из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в m_overscanLeft значение iVal
```

<a id="sym-1606636"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getOverScanRight

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 113 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getOverScanRight() const
```

AST · строки 113–113

```
113 Возвращает m_overscanRight
```

<a id="sym-1606637"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setOverScanRight

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 117 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setOverScanRight(double iVal)
```

Выполняет присваивание m_overscanRight из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–117

```
117 Записывает в m_overscanRight значение iVal
```

<a id="sym-1606638"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getOverScanTop

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 121 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getOverScanTop() const
```

AST · строки 121–121

```
121 Возвращает m_overscanTop
```

<a id="sym-1606639"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setOverScanTop

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 125 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setOverScanTop(double iVal)
```

Выполняет присваивание m_overscanTop из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в m_overscanTop значение iVal
```

<a id="sym-1606640"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getOverScanBottom

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 129 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getOverScanBottom() const
```

AST · строки 129–129

```
129 Возвращает m_overscanBottom
```

<a id="sym-1606641"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setOverScanBottom

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 133 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setOverScanBottom(double iVal)
```

Выполняет присваивание m_overscanBottom из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–133

```
133 Записывает в m_overscanBottom значение iVal
```

<a id="sym-1606642"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getFStop

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 136 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getFStop() const
```

AST · строки 136–136

```
136 Возвращает m_fStop
```

<a id="sym-1606643"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setFStop

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 139 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setFStop(double iVal)
```

Выполняет присваивание m_fStop из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в m_fStop значение iVal
```

<a id="sym-1606644"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getFocusDistance

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 143 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getFocusDistance() const
```

AST · строки 143–143

```
143 Возвращает m_focusDistance
```

<a id="sym-1606645"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setFocusDistance

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 147 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setFocusDistance(double iVal)
```

Выполняет присваивание m_focusDistance из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в m_focusDistance значение iVal
```

<a id="sym-1606646"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getShutterOpen

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 150 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getShutterOpen() const
```

AST · строки 150–150

```
150 Возвращает m_shutterOpen
```

<a id="sym-1606647"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setShutterOpen

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 153 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setShutterOpen(double iVal)
```

Выполняет присваивание m_shutterOpen из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–153

```
153 Записывает в m_shutterOpen значение iVal
```

<a id="sym-1606648"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getShutterClose

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 156 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getShutterClose() const
```

AST · строки 156–156

```
156 Возвращает m_shutterClose
```

<a id="sym-1606649"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setShutterClose

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 159 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setShutterClose(double iVal)
```

Выполняет присваивание m_shutterClose из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–159

```
159 Записывает в m_shutterClose значение iVal
```

<a id="sym-1606650"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getNearClippingPlane

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 163 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getNearClippingPlane() const
```

AST · строки 163–163

```
163 Возвращает m_nearClippingPlane
```

<a id="sym-1606651"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setNearClippingPlane

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 167 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setNearClippingPlane(double iVal)
```

Выполняет присваивание m_nearClippingPlane из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–167

```
167 Записывает в m_nearClippingPlane значение iVal
```

<a id="sym-1606652"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getFarClippingPlane

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 171 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getFarClippingPlane() const
```

AST · строки 171–171

```
171 Возвращает m_farClippingPlane
```

<a id="sym-1606653"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setFarClippingPlane

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 175 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setFarClippingPlane(double iVal)
```

Выполняет присваивание m_farClippingPlane из iVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–175

```
175 Записывает в m_farClippingPlane значение iVal
```

<a id="sym-1606654"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getChildBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 177 · function

```
Abc::Box3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getChildBounds() const
```

AST · строки 177–177

```
177 Возвращает m_childBounds
```

<a id="sym-1606655"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setChildBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 178 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::setChildBounds(const Abc::Box3d & iBounds)
```

Выполняет присваивание m_childBounds из iBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–179

```
179 Записывает в m_childBounds значение iBounds
```

<a id="sym-1606656"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getCoreValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 184 · prototype

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getCoreValue(std::size_t iIndex) const
```

Комментарий исходника

```
helper function for getting one of the 16 core, non film back xform op
related values
```

<a id="sym-1606657"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getFieldOfView

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 187 · prototype

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getFieldOfView() const
```

Комментарий исходника

```
calculated the field of view in degrees
```

<a id="sym-1606658"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::addOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 190 · prototype

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::addOp(FilmBackXformOp iOp)
```

Комментарий исходника

```
add an op and return the index of the op in its op-stack
```

<a id="sym-1606659"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 192 · prototype

```
FilmBackXformOp Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getOp(std::size_t iIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606660"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::operator []

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 193 · prototype

```
FilmBackXformOp & Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::operator [](const std::size_t & iIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606661"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::operator []

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 194 · prototype

```
const FilmBackXformOp & Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::operator [](const std::size_t & iIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606662"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getFilmBackMatrix

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 197 · prototype

```
Abc::M33d Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getFilmBackMatrix() const
```

Комментарий исходника

```
! Returns the concatenated 3x3 film back matrix
```

<a id="sym-1606663"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getNumOps

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 199 · prototype

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getNumOps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606664"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getNumOpChannels

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 200 · prototype

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::getNumOpChannels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606665"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/CameraSample.h, строка 202 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::CameraSample::reset()
```

AST · строки 202–234

```
205 Записывает в m_focalLength значение 35.0
208 Записывает в m_horizontalAperture значение 3.6
209 Записывает в m_horizontalFilmOffset значение 0.0
210 Записывает в m_verticalAperture значение 2.4
211 Записывает в m_verticalFilmOffset значение 0.0
214 Записывает в m_lensSqueezeRatio значение 1.0
216 Записывает в m_overscanLeft значение 0.0
217 Записывает в m_overscanRight значение 0.0
218 Записывает в m_overscanTop значение 0.0
219 Записывает в m_overscanBottom значение 0.0
223 Записывает в m_fStop значение 5.6
225 Записывает в m_focusDistance значение 5.0
226 Записывает в m_shutterOpen значение 0.0
227 Записывает в m_shutterClose значение 0.020833333333333332
229 Записывает в m_nearClippingPlane значение 0.1
230 Записывает в m_farClippingPlane значение 100000.0
232 Вызывает m_childBounds.makeEmpty()
233 Вызывает m_ops.clear()
```

<a id="sym-1606666"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::FilmBackXformOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 56 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::FilmBackXformOp()
```

Вхождение вызова · строки 56–56

```
56 В теле другой функции вызывается FilmBackXformOp(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1606667"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::FilmBackXformOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 58 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::FilmBackXformOp(const FilmBackXformOperationType iType,const std::string & iHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606668"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 62 · prototype

```
FilmBackXformOperationType Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getType() const
```

Комментарий исходника

```
! Get the type of transform operation. (Translate, Scale, Matrix)
```

<a id="sym-1606669"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getHint

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 66 · prototype

```
std::string Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getHint() const
```

Комментарий исходника

```
! Get the  hint to help disambiguate certain options that may have the
! same type.
```

<a id="sym-1606670"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getTypeAndHint

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 71 · prototype

```
std::string Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getTypeAndHint() const
```

Комментарий исходника

```
! Get the type and hint, where the first character is the type
! (t for translate, s for scale, m for matrix) and the rest of the
! returned string is the optional hint value.
```

<a id="sym-1606671"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getNumChannels

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 75 · prototype

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getNumChannels() const
```

Комментарий исходника

```
! Get the number of components that this operation has based on the type.
! Translate and Scale have 2, and Matrix has 9.
```

<a id="sym-1606672"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getChannelValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 79 · prototype

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getChannelValue(std::size_t iIndex) const
```

Комментарий исходника

```
! Get a single channel, 0 will be returned if iIndex is greater than
! numChannels - 1
```

<a id="sym-1606673"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::setChannelValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 83 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::setChannelValue(std::size_t iIndex,double iVal)
```

Комментарий исходника

```
! Set a single channel; nothing will be set if iIndex is greater than
! numChannels - 1.
```

<a id="sym-1606674"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::setTranslate

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 85 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::setTranslate(const Abc::V2d & iTrans)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606675"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::setScale

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 86 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::setScale(const Abc::V2d & iScale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606676"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::setMatrix

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 87 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::setMatrix(const Abc::M33d & iMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606677"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getTranslate

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 90 · prototype

```
Abc::V2d Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getTranslate() const
```

Комментарий исходника

```
synthetic getters return by value
```

<a id="sym-1606678"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getScale

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 91 · prototype

```
Abc::V2d Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getScale() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606679"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getMatrix

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 92 · prototype

```
Abc::M33d Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::getMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606680"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::isTranslateOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 94 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::isTranslateOp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606681"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::isScaleOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 96 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::isScaleOp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606682"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::isMatrixOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 98 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::isMatrixOp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606683"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::FilmBackXformOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/FilmBackXformOp.h, строка 104 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::FilmBackXformOp::FilmBackXformOp(const std::string & iTypeAndHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606684"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::SetPropUsePrevIfNull

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Foundation.h, строка 96 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::SetPropUsePrevIfNull(PROP iProp,SAMP iSamp)
```

AST · строки 96–106

```
98 Если ( iProp )
101   Вызывает assert( iProp.isArray() )
103   Если ( iSamp )
103     Вызывает iProp.set( iSamp )
104   Иначе
104     Вызывает iProp.setFromPrevious()
```

<a id="sym-1606685"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::SetPropUsePrevIfNull

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Foundation.h, строка 109 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::SetPropUsePrevIfNull(Abc::OStringProperty iProp,std::string iSamp)
```

AST · строки 109–115

```
112 Если ( ! iProp )
112   Завершает вызов без значения
113 Если ( iSamp != "" )
113   Вызывает iProp.set( iSamp )
114 Иначе
114   Вызывает iProp.setFromPrevious()
```

<a id="sym-1606686"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::SetPropUsePrevIfNull

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Foundation.h, строка 118 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::SetPropUsePrevIfNull(Abc::OWstringProperty iProp,Alembic::Util::wstring iSamp)
```

AST · строки 118–124

```
121 Если ( ! iProp )
121   Завершает вызов без значения
122 Если ( iSamp != L"" )
122   Вызывает iProp.set( iSamp )
123 Иначе
123   Вызывает iProp.setFromPrevious()
```

<a id="sym-1606687"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::SetPropUsePrevIfNull

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Foundation.h, строка 127 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::SetPropUsePrevIfNull(Abc::OBox3dProperty iProp,Abc::Box3d iSamp)
```

AST · строки 127–133

```
130 Если ( ! iProp )
130   Завершает вызов без значения
131 Если ( iSamp.hasVolume() )
131   Вызывает iProp.set( iSamp )
132 Иначе
132   Вызывает iProp.setFromPrevious()
```

<a id="sym-1606688"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ComputeBoundsFromPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Foundation.h, строка 139 · function

```
Abc::Box3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::ComputeBoundsFromPositions(const ARRAYSAMP & iSamp)
```

AST · строки 139–149

```
141 Объявляет — Abc::Box3d ret;
142 Объявляет — size_t size = iSamp.size();
143 Цикл — for ( size_t i = 0 ; i < size ; ++i )
145   Вызывает ret.extendBy( iSamp[i] )
148 Возвращает ret
```

<a id="sym-1606689"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::DegreesToRadians

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Foundation.h, строка 153 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::DegreesToRadians(double iDegrees)
```

AST · строки 153–156

```
155 Возвращает ( iDegrees * M_PI ) / 180.0
```

<a id="sym-1606690"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::RadiansToDegrees

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Foundation.h, строка 158 · function

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::RadiansToDegrees(double iRadians)
```

AST · строки 158–161

```
160 Возвращает iRadians * ( 180.0 / M_PI )
```

<a id="sym-1606691"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IsGeomParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Foundation.h, строка 166 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IsGeomParam(const AbcA::PropertyHeader & iHeader)
```

AST · строки 166–171

```
168 Возвращает iHeader.isArray() || ( iHeader.isCompound() && iHeader.getMetaData().get( "podName" ) != "" && iHeader.getMetaData().get( "podExtent" ) != "" )
```

<a id="sym-1606692"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::SetGeometryScope

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 113 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::SetGeometryScope(AbcA::MetaData & ioMetaData,GeometryScope iScope)
```

AST · строки 113–125

```
115 Выбор ветви — switch ( iScope )
117   Ветка kConstantScope
117     Вызывает ioMetaData.set( "geoScope", "con" )
117     Завершает вызов без значения
118   Ветка kUniformScope
118     Вызывает ioMetaData.set( "geoScope", "uni" )
118     Завершает вызов без значения
119   Ветка kVaryingScope
119     Вызывает ioMetaData.set( "geoScope", "var" )
119     Завершает вызов без значения
120   Ветка kVertexScope
120     Вызывает ioMetaData.set( "geoScope", "vtx" )
120     Завершает вызов без значения
121   Ветка kFacevaryingScope
121     Вызывает ioMetaData.set( "geoScope", "fvr" )
121     Завершает вызов без значения
122   Ветка kUnknownScope
122     Завершает вызов без значения
123   Ветка default
123     Завершает вызов без значения
```

<a id="sym-1606693"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GetGeometryScope

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 128 · function

```
GeometryScope Alembic::AbcGeom::ALEMBIC_VERSION_NS::GetGeometryScope(const AbcA::MetaData & iMetaData)
```

AST · строки 128–137

```
130 Объявляет — const std::string val = iMetaData.get( "geoScope" );
131 Если ( val == "con" || val == "" )
131   Возвращает kConstantScope
132 Иначе
132   Если ( val == "uni" )
132     Возвращает kUniformScope
133   Иначе
133     Если ( val == "var" )
133       Возвращает kVaryingScope
134     Иначе
134       Если ( val == "vtx" )
134         Возвращает kVertexScope
135       Иначе
135         Если ( val == "fvr" )
135           Возвращает kFacevaryingScope
136         Иначе
136           Возвращает kUnknownScope
```

<a id="sym-1606694"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesQuadrics

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 147 · prototype

```
ALEMBIC_EXPORT size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesQuadrics(GeometryScope iScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606695"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesPolygon

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 152 · prototype

```
ALEMBIC_EXPORT size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesPolygon(GeometryScope iScope,size_t iNumVerts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606696"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesPointsPolygons

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 157 · prototype

```
ALEMBIC_EXPORT size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesPointsPolygons(GeometryScope iScope,size_t iNumPolys,size_t iNumVerts,size_t iSumOfCounts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606697"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesPoints

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 165 · prototype

```
ALEMBIC_EXPORT size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesPoints(GeometryScope iScope,size_t iNumPoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606698"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesSubdivisionMesh

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 171 · prototype

```
ALEMBIC_EXPORT size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesSubdivisionMesh(GeometryScope iScope,size_t iNumFaces,size_t iNumVerts,size_t iSumOfCounts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606699"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesBilinearPatch

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 179 · prototype

```
ALEMBIC_EXPORT size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesBilinearPatch(GeometryScope iScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606700"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesBicubicPatch

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 184 · prototype

```
ALEMBIC_EXPORT size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesBicubicPatch(GeometryScope iScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606701"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesBilinearPatchMesh

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 189 · prototype

```
ALEMBIC_EXPORT size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesBilinearPatchMesh(GeometryScope iScope,size_t iNu,bool iUNoWrap,size_t iNv,bool iVNoWrap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606702"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesBicubicPatchMesh

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 197 · prototype

```
ALEMBIC_EXPORT size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesBicubicPatchMesh(GeometryScope iScope,size_t iNu,bool iUNoWrap,size_t iNv,bool iVNoWrap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606703"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesNuPatch

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 204 · prototype

```
ALEMBIC_EXPORT size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesNuPatch(GeometryScope iScope,size_t iNu,size_t iUorder,size_t iNv,size_t iVorder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606704"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesLinearCurves

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 211 · prototype

```
ALEMBIC_EXPORT size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesLinearCurves(GeometryScope iScope,size_t iNumCurves,bool iNoWrap,size_t iSumOfCounts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606705"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesCubicCurves

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 217 · prototype

```
ALEMBIC_EXPORT size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::GeometryScopeNumValuesCubicCurves(GeometryScope iScope,size_t iNumCurves,bool iNoWrap,size_t iSumOfCounts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606706"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::SetIsUV

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 226 · prototype

```
ALEMBIC_EXPORT void Alembic::AbcGeom::ALEMBIC_VERSION_NS::SetIsUV(AbcA::MetaData & ioMetaData,bool isUV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606707"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::isUV

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/GeometryScope.h, строка 228 · prototype

```
ALEMBIC_EXPORT bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::isUV(const AbcA::PropertyHeader & iHeader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606708"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::ICameraSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 66 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::ICameraSchema()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1606709"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::ICameraSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 74 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::ICameraSchema(const ICompoundProperty & iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 74–82

```
79 Инициализирует — : Abc::ISchema<CameraSchemaInfo>( iParent, iName, iArg0, iArg1 )
81 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606710"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::ICameraSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 88 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::ICameraSchema(const ICompoundProperty & iProp,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 88–94

```
91 Инициализирует — : Abc::ISchema<CameraSchemaInfo>( iProp, iArg0, iArg1 )
93 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606711"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 99 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::getTimeSampling() const
```

Возвращает результат m_coreProperties.getTimeSampling без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–100

```
100 Возвращает m_coreProperties.getTimeSampling()
```

<a id="sym-1606712"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 106 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::getNumSamples() const
```

Возвращает результат m_coreProperties.getNumSamples без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–107

```
107 Возвращает m_coreProperties.getNumSamples()
```

<a id="sym-1606713"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 111 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::isConstant() const
```

Комментарий исходника

```
! Ask if we're constant - no change in value amongst samples,
! regardless of the time sampling.
```

<a id="sym-1606714"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 113 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::get(CameraSample & oSample,const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 120](symbols-1607.md#sym-1606715)

<a id="sym-1606715"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::getValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 116 · function

```
CameraSample Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::getValue(const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

AST · строки 116–122

```
119 Объявляет — CameraSample smp;
120 Вызывает get( smp, iSS )
121 Возвращает smp
```

<a id="sym-1606716"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::getArbGeomParams

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 126 · function

```
ICompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::getArbGeomParams() const
```

AST · строки 126–126

```
126 Возвращает m_arbGeomParams
```

<a id="sym-1606717"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::getUserProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 127 · function

```
ICompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::getUserProperties() const
```

AST · строки 127–127

```
127 Возвращает m_userProperties
```

<a id="sym-1606718"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::getChildBoundsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 129 · function

```
Abc::IBox3dProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::getChildBoundsProperty() const
```

AST · строки 129–129

```
129 Возвращает m_childBoundsProperty
```

<a id="sym-1606719"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 133 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::reset()
```

AST · строки 133–141

```
135 Вызывает m_coreProperties.reset()
136 Вызывает m_childBoundsProperty.reset()
137 Вызывает m_arbGeomParams.reset()
138 Вызывает m_userProperties.reset()
139 Вызывает m_ops.clear()
140 Вызывает Abc::ISchema<CameraSchemaInfo>::reset()
```

<a id="sym-1606720"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 144 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::valid() const
```

AST · строки 144–148

```
146 Возвращает ( Abc::ISchema<CameraSchemaInfo>::valid() && m_coreProperties.valid() )
```

<a id="sym-1606721"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 152 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(ICameraSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1606722"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICamera.h, строка 155 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICameraSchema::init(const Abc::Argument & iArg0,const Abc::Argument & iArg1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 81](symbols-1607.md#sym-1606709) · [строка 93](symbols-1607.md#sym-1606710)

<a id="sym-1606723"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 62 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::Sample()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает reset()
```

<a id="sym-1606724"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 64 · function

```
Abc::P3fArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getPositions() const
```

AST · строки 64–64

```
64 Возвращает m_positions
```

<a id="sym-1606725"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getNumCurves

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 66 · function

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getNumCurves() const
```

AST · строки 66–70

```
68 Если ( m_nVertices )
68   Возвращает m_nVertices->size()
69 Иначе
69   Возвращает 0
```

<a id="sym-1606726"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getCurvesNumVertices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 72 · function

```
Abc::Int32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getCurvesNumVertices() const
```

AST · строки 72–73

```
73 Возвращает m_nVertices
```

<a id="sym-1606727"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 75 · function

```
CurveType Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getType() const
```

AST · строки 75–75

```
75 Возвращает m_type
```

<a id="sym-1606728"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getWrap

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 76 · function

```
CurvePeriodicity Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getWrap() const
```

AST · строки 76–76

```
76 Возвращает m_wrap
```

<a id="sym-1606729"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getBasis

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 77 · function

```
BasisType Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getBasis() const
```

AST · строки 77–77

```
77 Возвращает m_basis
```

<a id="sym-1606730"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getOrders

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 80 · function

```
Abc::UcharArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getOrders() const
```

AST · строки 80–80

```
80 Возвращает m_orders
```

<a id="sym-1606731"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getKnots

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 81 · function

```
Abc::FloatArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getKnots() const
```

AST · строки 81–81

```
81 Возвращает m_knots
```

<a id="sym-1606732"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getPositionWeights

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 85 · function

```
Abc::FloatArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getPositionWeights() const
```

AST · строки 85–86

```
86 Возвращает m_positionWeights
```

<a id="sym-1606733"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 88 · function

```
Abc::Box3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getSelfBounds() const
```

AST · строки 88–88

```
88 Возвращает m_selfBounds
```

<a id="sym-1606734"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 89 · function

```
Abc::V3fArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::getVelocities() const
```

AST · строки 89–89

```
89 Возвращает m_velocities
```

<a id="sym-1606735"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 91 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::valid() const
```

AST · строки 91–95

```
93 Возвращает m_positions.get() != 0 && (m_type != kVariableOrder || m_orders)
```

<a id="sym-1606736"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 97 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::reset()
```

AST · строки 97–111

```
99 Вызывает m_positions.reset()
100 Вызывает m_nVertices.reset()
101 Вызывает m_positionWeights.reset()
103 Записывает в m_type значение kCubic
104 Записывает в m_wrap значение kNonPeriodic
105 Записывает в m_basis значение kBezierBasis
107 Вызывает m_orders.reset()
108 Вызывает m_knots.reset()
110 Вызывает m_selfBounds.makeEmpty()
```

<a id="sym-1606737"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 113 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::Sample::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

<a id="sym-1606738"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::ICurvesSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 149 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::ICurvesSchema()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1606739"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::ICurvesSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 157 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::ICurvesSchema(const ICompoundProperty & iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 157–164

```
161 Инициализирует — : IGeomBaseSchema<CurvesSchemaInfo>( iParent, iName, iArg0, iArg1 )
163 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606740"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::ICurvesSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 170 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::ICurvesSchema(const ICompoundProperty & iProp,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 170–176

```
173 Инициализирует — : IGeomBaseSchema<CurvesSchemaInfo>( iProp, iArg0, iArg1 )
175 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606741"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 180 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getNumSamples() const
```

Возвращает результат m_positionsProperty.getNumSamples без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–181

```
181 Возвращает m_positionsProperty.getNumSamples()
```

<a id="sym-1606742"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getTopologyVariance

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 185 · prototype

```
MeshTopologyVariance Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getTopologyVariance() const
```

Комментарий исходника

```
! Return the topological variance.
! This indicates how the mesh may change.
```

<a id="sym-1606743"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 189 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::isConstant() const
```

AST · строки 189–190

```
190 Возвращает getTopologyVariance() == kConstantTopology
```

<a id="sym-1606744"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 194 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getTimeSampling() const
```

Возвращает результат m_positionsProperty.getTimeSampling без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает m_positionsProperty.getTimeSampling()
```

<a id="sym-1606745"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 200 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::get(sample_type & oSample,const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

Комментарий исходника

```
-*************************************************************************
```

<a id="sym-1606746"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 203 · function

```
sample_type Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getValue(const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

AST · строки 203–209

```
206 Объявляет — sample_type smp;
207 Вызывает get( smp, iSS )
208 Возвращает smp
```

<a id="sym-1606747"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getVelocitiesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 211 · function

```
Abc::IV3fArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getVelocitiesProperty() const
```

AST · строки 211–214

```
213 Возвращает m_velocitiesProperty
```

<a id="sym-1606748"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getPositionsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 216 · function

```
Abc::IP3fArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getPositionsProperty() const
```

AST · строки 216–219

```
218 Возвращает m_positionsProperty
```

<a id="sym-1606749"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getNumVerticesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 221 · function

```
Abc::IInt32ArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getNumVerticesProperty() const
```

AST · строки 221–224

```
223 Возвращает m_nVerticesProperty
```

<a id="sym-1606750"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getPositionWeightsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 227 · function

```
Abc::IFloatArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getPositionWeightsProperty() const
```

AST · строки 227–230

```
229 Возвращает m_positionWeightsProperty
```

<a id="sym-1606751"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getUVsParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 232 · function

```
IV2fGeomParam Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getUVsParam() const
```

AST · строки 232–235

```
234 Возвращает m_uvsParam
```

<a id="sym-1606752"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getNormalsParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 237 · function

```
IN3fGeomParam Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getNormalsParam() const
```

AST · строки 237–240

```
239 Возвращает m_normalsParam
```

<a id="sym-1606753"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getWidthsParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 242 · function

```
IFloatGeomParam Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getWidthsParam() const
```

AST · строки 242–245

```
244 Возвращает m_widthsParam
```

<a id="sym-1606754"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getOrdersProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 247 · function

```
Abc::IUcharArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getOrdersProperty() const
```

AST · строки 247–250

```
249 Возвращает m_ordersProperty
```

<a id="sym-1606755"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getKnotsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 252 · function

```
Abc::IFloatArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::getKnotsProperty() const
```

AST · строки 252–255

```
254 Возвращает m_knotsProperty
```

<a id="sym-1606756"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 265 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::reset()
```

AST · строки 265–282

```
267 Вызывает m_positionsProperty.reset()
268 Вызывает m_velocitiesProperty.reset()
269 Вызывает m_nVerticesProperty.reset()
271 Вызывает m_positionWeightsProperty.reset()
272 Вызывает m_ordersProperty.reset()
273 Вызывает m_knotsProperty.reset()
275 Вызывает m_uvsParam.reset()
276 Вызывает m_normalsParam.reset()
277 Вызывает m_widthsParam.reset()
279 Вызывает m_basisAndTypeProperty.reset()
281 Вызывает IGeomBaseSchema<CurvesSchemaInfo>::reset()
```

<a id="sym-1606757"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 286 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::valid() const
```

AST · строки 286–290

```
288 Возвращает ( IGeomBaseSchema<CurvesSchemaInfo>::valid() && m_positionsProperty.valid() && m_nVerticesProperty.valid() )
```

<a id="sym-1606758"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 294 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(this_type::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1606759"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ICurves.h, строка 297 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ICurvesSchema::init(const Abc::Argument & iArg0,const Abc::Argument & iArg1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 163](symbols-1607.md#sym-1606739) · [строка 175](symbols-1607.md#sym-1606740)

<a id="sym-1606760"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 64 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::Sample::Sample()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает reset()
```

<a id="sym-1606761"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::Sample::getFaces

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 67 · function

```
Abc::Int32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::Sample::getFaces() const
```

AST · строки 67–67

```
67 Возвращает m_faces
```

<a id="sym-1606762"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::Sample::getSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 70 · function

```
Abc::Box3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::Sample::getSelfBounds() const
```

AST · строки 70–70

```
70 Возвращает m_selfBounds
```

<a id="sym-1606763"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::Sample::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 72 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::Sample::valid() const
```

AST · строки 72–75

```
74 Возвращает m_faces.get() != 0
```

<a id="sym-1606764"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 77 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::Sample::reset()
```

AST · строки 77–82

```
79 Вызывает m_faces.reset()
81 Вызывает m_selfBounds.makeEmpty()
```

<a id="sym-1606765"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::Sample::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 84 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::Sample::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

<a id="sym-1606766"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::IFaceSetSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 111 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::IFaceSetSchema()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1606767"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::IFaceSetSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 119 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::IFaceSetSchema(const ICompoundProperty & iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 119–127

```
124 Инициализирует — : IGeomBaseSchema<FaceSetSchemaInfo>( iParent, iName, iArg0, iArg1 )
126 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606768"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::IFaceSetSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 133 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::IFaceSetSchema(const ICompoundProperty & iProp,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 133–139

```
136 Инициализирует — : IGeomBaseSchema<FaceSetSchemaInfo>( iProp, iArg0, iArg1 )
138 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606769"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::IFaceSetSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 143 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::IFaceSetSchema(CPROP_PTR iThis,Abc::WrapExistingFlag iFlag,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 143–151

```
148 Инициализирует — : IGeomBaseSchema<FaceSetSchemaInfo>( iThis, iFlag, iArg0, iArg1 )
150 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606770"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 161 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::isConstant() const
```

AST · строки 161–161

```
161 Возвращает (m_facesProperty.isConstant ())
```

<a id="sym-1606771"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 169 · prototype

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::getNumSamples() const
```

Комментарий исходника

```
! Get number of samples written so far.
! ...
```

<a id="sym-1606772"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 172 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::getTimeSampling() const
```

AST · строки 172–177

```
174 Если ( m_facesProperty.valid() )
175   Возвращает m_facesProperty.getTimeSampling()
176 Возвращает getObject().getArchive().getTimeSampling(0)
```

<a id="sym-1606773"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 179 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::get(Sample & iSamp,const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 185](symbols-1607.md#sym-1606774)

<a id="sym-1606774"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::getValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 182 · function

```
Sample Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::getValue(const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

AST · строки 182–187

```
184 Объявляет — Sample smp;
185 Вызывает get( smp, iSS )
186 Возвращает smp
```

<a id="sym-1606775"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::getFaceExclusivity

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 189 · prototype

```
FaceSetExclusivity Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::getFaceExclusivity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606776"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::getFacesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 191 · function

```
Abc::IInt32ArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::getFacesProperty() const
```

AST · строки 191–194

```
193 Возвращает m_facesProperty
```

<a id="sym-1606777"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 204 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::reset()
```

AST · строки 204–209

```
206 Вызывает m_facesProperty.reset()
208 Вызывает IGeomBaseSchema<FaceSetSchemaInfo>::reset()
```

<a id="sym-1606778"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 213 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::valid() const
```

AST · строки 213–217

```
215 Возвращает ( IGeomBaseSchema<FaceSetSchemaInfo>::valid() && m_facesProperty.valid() )
```

<a id="sym-1606779"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 221 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(IFaceSetSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1606780"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IFaceSet.h, строка 224 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IFaceSetSchema::init(const Abc::Argument & iArg0,const Abc::Argument & iArg1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 126](symbols-1607.md#sym-1606767) · [строка 138](symbols-1607.md#sym-1606768) · [строка 150](symbols-1607.md#sym-1606769)

<a id="sym-1606781"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::IGeomBaseSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 76 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::IGeomBaseSchema()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1606782"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::IGeomBaseSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 80 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::IGeomBaseSchema(const ICompoundProperty & iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument ())
```

AST · строки 80–87

```
84 Инициализирует — : Abc::ISchema<info_type>( iParent, iName, iArg0, iArg1 )
86 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606783"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::IGeomBaseSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 90 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::IGeomBaseSchema(const ICompoundProperty & iProp,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 90–96

```
93 Инициализирует — : Abc::ISchema<info_type>( iProp, iArg0, iArg1 )
95 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606784"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::IGeomBaseSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 99 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::IGeomBaseSchema(const ICompoundProperty & iProp,Abc::WrapExistingFlag iFlag,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 99–106

```
103 Инициализирует — : Abc::ISchema<info_type>( iProp, iArg0, iArg1 )
105 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606785"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 108 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::init(const Abc::Argument & iArg0,const Abc::Argument & iArg1)
```

AST · строки 108–138

```
110 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "IGeomBaseSchema::init()" )
112 Объявляет — Abc::Arguments args;
113 Вызывает iArg0.setInto( args )
114 Вызывает iArg1.setInto( args )
116 Объявляет — AbcA::CompoundPropertyReaderPtr _this = this->getPtr();
118 Записывает в m_selfBoundsProperty значение Abc::IBox3dProperty( _this, ".selfBnds", iArg0, iArg1 )
120 Если ( this->getPropertyHeader( ".childBnds" ) != NULL )
122   Записывает в m_childBoundsProperty значение Abc::IBox3dProperty( _this, ".childBnds", iArg0, iArg1 )
126 Если ( this->getPropertyHeader( ".arbGeomParams" ) != NULL )
128   Записывает в m_arbGeomParams значение Abc::ICompoundProperty( _this, ".arbGeomParams", args.getErrorHandlerPolicy() )
131 Если ( this->getPropertyHeader( ".userProperties" ) != NULL )
133   Записывает в m_userProperties значение Abc::ICompoundProperty( _this, ".userProperties", args.getErrorHandlerPolicy() )
137 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
```

<a id="sym-1606786"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 140 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::reset()
```

AST · строки 140–147

```
142 Вызывает m_selfBoundsProperty.reset()
143 Вызывает m_childBoundsProperty.reset()
144 Вызывает m_arbGeomParams.reset()
145 Вызывает m_userProperties.reset()
146 Вызывает Abc::ISchema<info_type>::reset()
```

<a id="sym-1606787"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 149 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::valid() const
```

AST · строки 149–154

```
152 Возвращает ( Abc::ISchema<info_type>::valid() && m_selfBoundsProperty.valid() )
```

<a id="sym-1606788"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::getSelfBoundsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 156 · function

```
Abc::IBox3dProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::getSelfBoundsProperty() const
```

AST · строки 156–159

```
158 Возвращает m_selfBoundsProperty
```

<a id="sym-1606789"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::getChildBoundsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 161 · function

```
Abc::IBox3dProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::getChildBoundsProperty() const
```

AST · строки 161–164

```
163 Возвращает m_childBoundsProperty
```

<a id="sym-1606790"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::getArbGeomParams

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 168 · function

```
ICompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::getArbGeomParams() const
```

AST · строки 168–168

```
168 Возвращает m_arbGeomParams
```

<a id="sym-1606791"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::getUserProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 172 · function

```
ICompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBaseSchema::getUserProperties() const
```

AST · строки 172–172

```
172 Возвращает m_userProperties
```

<a id="sym-1606792"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 210 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::Sample::Sample()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 210–210

```
210 Вызывает reset()
```

<a id="sym-1606793"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::Sample::getSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 212 · function

```
Abc::Box3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::Sample::getSelfBounds() const
```

AST · строки 212–212

```
212 Возвращает m_selfBounds
```

<a id="sym-1606794"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 214 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::Sample::reset()
```

Передаёт управление m_selfBounds.makeEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает m_selfBounds.makeEmpty()
```

<a id="sym-1606795"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::IGeomBase

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 233 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::IGeomBase()
```

AST · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-1606796"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::IGeomBase

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 235 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::IGeomBase(const ICompoundProperty & iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 235–245

```
242 Инициализирует — : IGeomBaseSchema<GeomBaseSchemaInfo>( iParent, iName, kNoMatching )
244 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606797"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::IGeomBase

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 247 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::IGeomBase(const ICompoundProperty & iThis,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 247–255

```
252 Инициализирует — : IGeomBaseSchema<GeomBaseSchemaInfo>( iThis, kNoMatching )
254 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606798"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::IGeomBase

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 257 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::IGeomBase(const ICompoundProperty & iThis,Abc::WrapExistingFlag iFlag,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 257–264

```
261 Инициализирует — : IGeomBaseSchema<GeomBaseSchemaInfo>( iThis, kNoMatching )
263 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606799"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 276 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::getNumSamples() const
```

Возвращает результат m_selfBoundsProperty.getNumSamples без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–277

```
277 Возвращает m_selfBoundsProperty.getNumSamples()
```

<a id="sym-1606800"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 281 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::isConstant() const
```

Возвращает результат m_selfBoundsProperty.isConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–282

```
282 Возвращает m_selfBoundsProperty.isConstant()
```

<a id="sym-1606801"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 286 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::getTimeSampling() const
```

AST · строки 286–296

```
288 Если ( m_selfBoundsProperty.valid() )
290   Возвращает m_selfBoundsProperty.getTimeSampling()
292 Иначе
294   Возвращает getObject().getArchive().getTimeSampling( 0 )
```

<a id="sym-1606802"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 299 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::get(Sample & oSample,const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

AST · строки 299–307

```
302 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "IGeomBase::get()" )
304 Вызывает m_selfBoundsProperty.get( oSample.m_selfBounds, iSS )
306 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
```

<a id="sym-1606803"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::getValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 310 · function

```
Sample Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::getValue(const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

AST · строки 310–315

```
312 Объявляет — Sample smp;
313 Вызывает get( smp, iSS )
314 Возвращает smp
```

<a id="sym-1606804"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::getArbGeomParams

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 318 · function

```
Abc::ICompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::getArbGeomParams() const
```

AST · строки 318–318

```
318 Возвращает m_arbGeomParams
```

<a id="sym-1606805"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::getUserProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 321 · function

```
Abc::ICompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::getUserProperties() const
```

AST · строки 321–321

```
321 Возвращает m_userProperties
```

<a id="sym-1606806"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 326 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::reset()
```

AST · строки 326–329

```
328 Вызывает IGeomBaseSchema<GeomBaseSchemaInfo>::reset()
```

<a id="sym-1606807"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 334 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::valid() const
```

AST · строки 334–337

```
336 Возвращает ( IGeomBaseSchema<GeomBaseSchemaInfo>::valid() )
```

<a id="sym-1606808"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 342 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::ALEMBIC_OVERRIDE_OPERATOR_BOOL(IGeomBase::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
-*************************************************************************
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1606809"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 348 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::matches(const AbcA::MetaData & iMetaData,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 348–361

```
351 Если ( iMatching == kNoMatching )
352   Возвращает true
354 Если ( iMatching == kStrictMatching || iMatching == kSchemaTitleMatching )
356   Возвращает iMetaData.get( "schemaBaseType" ) == GeomBaseSchemaInfo::title()
360 Возвращает false
```

<a id="sym-1606810"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomBase.h, строка 367 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IGeomBase::matches(const AbcA::PropertyHeader & iHeader,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 367–371

```
370 Возвращает matches( iHeader.getMetaData(), iMatching )
```

<a id="sym-1606811"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 61 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::Sample()
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-1606812"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::getIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 64 · function

```
Abc::UInt32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::getIndices() const
```

AST · строки 64–64

```
64 Возвращает m_indices
```

<a id="sym-1606813"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::getVals

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 65 · function

```
samp_ptr_type Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::getVals() const
```

AST · строки 65–65

```
65 Возвращает m_vals
```

<a id="sym-1606814"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::getScope

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 66 · function

```
GeometryScope Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::getScope() const
```

AST · строки 66–66

```
66 Возвращает m_scope
```

<a id="sym-1606815"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::isIndexed

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 67 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::isIndexed() const
```

AST · строки 67–67

```
67 Возвращает m_isIndexed
```

<a id="sym-1606816"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 69 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::reset()
```

AST · строки 69–75

```
71 Вызывает m_vals.reset()
72 Вызывает m_indices.reset()
73 Записывает в m_scope значение kUnknownScope
74 Записывает в m_isIndexed значение false
```

<a id="sym-1606817"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 77 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::valid() const
```

AST · строки 77–77

```
77 Возвращает m_vals.get() != NULL
```

<a id="sym-1606818"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 79 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::Sample::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

<a id="sym-1606819"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getInterpretation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 93 · function

```
const char * Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getInterpretation()
```

Возвращает результат TRAITS::interpretation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает TRAITS::interpretation()
```

<a id="sym-1606820"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 98 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::matches(const AbcA::PropertyHeader & iHeader,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 98–117

```
101 Если ( iHeader.isCompound() )
103   Возвращает ( iHeader.getMetaData().get( "podName" ) == Alembic::Util::PODName( TRAITS::dataType().getPod() ) && ( std::string() == getInterpretation() || atoi( iHeader.getMetaData().get( "podExtent" ).c_str() ) == TRAITS::dataType().getExtent() ) ) && prop_type::matches( iHeader.getMetaData(), iMatching )
111 Иначе
111   Если ( iHeader.isArray() )
113     Возвращает prop_type::matches( iHeader, iMatching )
116 Возвращает false
```

<a id="sym-1606821"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::ITypedGeomParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 119 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::ITypedGeomParam()
```

Выполняет присваивание m_isIndexed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в m_isIndexed значение false
```

<a id="sym-1606822"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::ITypedGeomParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 122 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::ITypedGeomParam(CPROP iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

[Разбор связанной реализации](symbols-1607.md#sym-1606845)

<a id="sym-1606823"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::ITypedGeomParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 128 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::ITypedGeomParam(PROP iThis,WrapExistingFlag iWrapFlag,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

[Разбор связанной реализации](symbols-1607.md#sym-1606846)

<a id="sym-1606824"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getIndexed

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 133 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getIndexed(sample_type & oSamp,const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 143](symbols-1607.md#sym-1606826)

<a id="sym-1606825"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getExpanded

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 136 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getExpanded(sample_type & oSamp,const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 151](symbols-1607.md#sym-1606827)

<a id="sym-1606826"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getIndexedValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 139 · function

```
sample_type Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getIndexedValue(const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

AST · строки 139–145

```
142 Объявляет — sample_type ret;
143 Вызывает getIndexed( ret, iSS )
144 Возвращает ret
```

<a id="sym-1606827"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getExpandedValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 147 · function

```
sample_type Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getExpandedValue(const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

AST · строки 147–153

```
150 Объявляет — sample_type ret;
151 Вызывает getExpanded( ret, iSS )
152 Возвращает ret
```

<a id="sym-1606828"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 155 · prototype

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getNumSamples() const
```

[Разбор связанной реализации](symbols-1607.md#sym-1606849)

<a id="sym-1606829"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getDataType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 157 · function

```
AbcA::DataType Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getDataType() const
```

Возвращает результат TRAITS::dataType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает TRAITS::dataType()
```

<a id="sym-1606830"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getArrayExtent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 159 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getArrayExtent() const
```

AST · строки 159–164

```
161 Объявляет — std::string e = m_valProp.getMetaData().get( "arrayExtent" );
162 Если ( e == "" )
162   Возвращает 1
163 Иначе
163   Возвращает atoi( e.c_str() )
```

<a id="sym-1606831"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::isIndexed

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 166 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::isIndexed() const
```

AST · строки 166–166

```
166 Возвращает m_isIndexed
```

<a id="sym-1606832"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getScope

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 168 · function

```
GeometryScope Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getScope() const
```

AST · строки 168–169

```
169 Возвращает GetGeometryScope( m_valProp.getMetaData() )
```

<a id="sym-1606833"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 171 · prototype

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getTimeSampling() const
```

[Разбор связанной реализации](symbols-1607.md#sym-1606855)

<a id="sym-1606834"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 173 · prototype

```
const std::string & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getName() const
```

[Разбор связанной реализации](symbols-1607.md#sym-1606851)

<a id="sym-1606835"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getParent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 175 · prototype

```
Abc::ICompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getParent() const
```

[Разбор связанной реализации](symbols-1607.md#sym-1606852)

<a id="sym-1606836"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 177 · prototype

```
const AbcA::PropertyHeader & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getHeader() const
```

[Разбор связанной реализации](symbols-1607.md#sym-1606853)

<a id="sym-1606837"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 179 · prototype

```
const AbcA::MetaData & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getMetaData() const
```

[Разбор связанной реализации](symbols-1607.md#sym-1606854)

<a id="sym-1606838"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 181 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::isConstant() const
```

[Разбор связанной реализации](symbols-1607.md#sym-1606850)

<a id="sym-1606839"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 183 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::reset()
```

AST · строки 183–189

```
185 Вызывает m_valProp.reset()
186 Вызывает m_indicesProperty.reset()
187 Вызывает m_cprop.reset()
188 Записывает в m_isIndexed значение false
```

<a id="sym-1606840"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 191 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::valid() const
```

AST · строки 191–195

```
193 Возвращает ( m_valProp.valid() && ( ( ! m_cprop ) || m_indicesProperty ) )
```

<a id="sym-1606841"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 197 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::ALEMBIC_OPERATOR_BOOL(this_type::valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

<a id="sym-1606842"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getValueProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 199 · function

```
prop_type Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getValueProperty()
```

AST · строки 199–199

```
199 Возвращает m_valProp
```

<a id="sym-1606843"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getIndexProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 201 · function

```
Abc::IUInt32ArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getIndexProperty()
```

AST · строки 201–201

```
201 Возвращает m_indicesProperty
```

<a id="sym-1606844"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getErrorHandler

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 204 · function

```
Abc::ErrorHandler & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getErrorHandler() const
```

Возвращает результат m_valProp.getErrorHandler без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 204–205

```
205 Возвращает m_valProp.getErrorHandler()
```

<a id="sym-1606845"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::ITypedGeomParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 222 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::ITypedGeomParam(CPROP iParent,const std::string & iName,const Abc::Argument & iArg0,const Abc::Argument & iArg1)
```

AST · строки 222–270

```
227 Объявляет — Arguments args( GetErrorHandlerPolicy( iParent ) );
228 Вызывает iArg0.setInto( args )
229 Вызывает iArg1.setInto( args )
231 Вызывает getErrorHandler().setPolicy( args.getErrorHandlerPolicy() )
233 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ITypedGeomParam::ITypedGeomParam()" )
235 Объявляет — AbcA::CompoundPropertyReaderPtr parent = GetCompoundPropertyReaderPtr( iParent );
237 Вызывает ABCA_ASSERT( parent != NULL, "NULL CompoundPropertyReader passed into " << "ITypedGeomParam ctor" )
241 Объявляет — const AbcA::PropertyHeader *pheader = parent->getPropertyHeader( iName );
243 Вызывает ABCA_ASSERT( pheader != NULL, "Nonexistent GeomParam: " << iName )
246 Если ( pheader->isCompound() )
249   Записывает в m_cprop значение ICompoundProperty( iParent, iName, args.getErrorHandlerPolicy() )
251   Записывает в m_indicesProperty значение IUInt32ArrayProperty( m_cprop, ".indices", iArg0, iArg1 )
253   Записывает в m_valProp значение ITypedArrayProperty<TRAITS>( m_cprop, ".vals", iArg0, iArg1 )
255   Записывает в m_isIndexed значение true
257 Иначе
257   Если ( pheader->isArray() )
260     Записывает в m_valProp значение ITypedArrayProperty<TRAITS>( iParent, iName, iArg0, iArg1 )
262     Записывает в m_isIndexed значение false
264   Иначе
266     Вызывает ABCA_ASSERT( false, "Invalid ITypedGeomParam: " << iName )
269 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
```

<a id="sym-1606846"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::ITypedGeomParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 275 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::ITypedGeomParam(PROP iThis,WrapExistingFlag iWrapFlag,const Abc::Argument & iArg0,const Abc::Argument & iArg1)
```

AST · строки 275–317

```
280 Объявляет — Arguments args( GetErrorHandlerPolicy( iThis ) );
281 Вызывает iArg0.setInto( args )
282 Вызывает iArg1.setInto( args )
284 Вызывает getErrorHandler().setPolicy( args.getErrorHandlerPolicy() )
286 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ITypedGeomParam::ITypedGeomParam( wrap )" )
288 Объявляет — const AbcA::PropertyHeader &ph = iThis.getHeader();
290 Вызывает ABCA_ASSERT( matches( ph, Abc::GetSchemaInterpMatching( iArg0, iArg1 ) ), "Property " << ph.getName() << " is not an " << "ITypedGeomParam" )
295 Вызывает ABCA_ASSERT( ! ph.isScalar(), "Property " << ph.getName() << " cannot be an ITypedGeomParam" )
298 Если ( ph.isCompound() )
301   Записывает в m_cprop значение ICompoundProperty( iThis, iWrapFlag, iArg0, iArg1 )
302   Записывает в m_indicesProperty значение IUInt32ArrayProperty( m_cprop, ".indices", iArg0, iArg1 )
304   Записывает в m_valProp значение ITypedArrayProperty<TRAITS>( m_cprop, ".vals", iArg0, iArg1 )
306   Записывает в m_isIndexed значение true
308 Иначе
311   Записывает в m_valProp значение ITypedArrayProperty<TRAITS>( iThis, iWrapFlag, iArg0, iArg1 )
313   Записывает в m_isIndexed значение false
316 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1606847"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getIndexed

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 322 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getIndexed(typename ITypedGeomParam<TRAITS>::Sample & oSamp,const Abc::ISampleSelector & iSS) const
```

AST · строки 322–346

```
325 Вызывает m_valProp.get( oSamp.m_vals, iSS )
326 Если ( m_indicesProperty )
326   Вызывает m_indicesProperty.get( oSamp.m_indices, iSS )
327 Иначе
329   Объявляет — uint32_t size = static_cast< uint32_t > ( oSamp.m_vals->size() );
331   Объявляет — uint32_t *v = new uint32_t[size];
333   Цикл — for ( uint32_t i = 0 ; i < size ; ++i )
335     Записывает в v[i] значение i
338   Объявляет — const Alembic::Util::Dimensions dims( size );
340   Вызывает oSamp.m_indices.reset( new Abc::UInt32ArraySample( v, dims ), AbcA::TArrayDeleter<uint32_t>() )
344 Записывает в oSamp.m_scope значение this->getScope()
345 Записывает в oSamp.m_isIndexed значение m_isIndexed
```

<a id="sym-1606848"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getExpanded

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 352 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getExpanded(typename ITypedGeomParam<TRAITS>::Sample & oSamp,const Abc::ISampleSelector & iSS) const
```

AST · строки 352–398

```
355 Записывает в oSamp.m_scope значение this->getScope()
356 Записывает в oSamp.m_isIndexed значение m_isIndexed
358 Если ( ! m_indicesProperty )
360   Вызывает m_valProp.get( oSamp.m_vals, iSS )
362 Иначе
364   Объявляет — Abc::UInt32ArraySamplePtr idxPtr = m_indicesProperty.getValue( iSS );
366   Объявляет — size_t size = idxPtr->size();
369   Если (size == 0)
371     Вызывает m_valProp.get( oSamp.m_vals, iSS )
372     Завершает вызов без значения
375   Объявляет — Alembic::Util::shared_ptr< Abc::TypedArraySample<TRAITS> > valPtr = \ m_valProp.getValue( iSS );
378   Объявляет — typename TRAITS::value_type *v = new typename TRAITS::value_type[size];
380   Цикл — for ( size_t i = 0 ; i < size ; ++i )
382     Записывает в v[i] значение (*valPtr)[ (*idxPtr)[i] ]
392   Объявляет — const Alembic::Util::Dimensions dims( size );
394   Вызывает oSamp.m_vals.reset( new Abc::TypedArraySample<TRAITS>( v, dims ), AbcA::TArrayDeleter<typename TRAITS::value_type>())
```

<a id="sym-1606849"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 402 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getNumSamples() const
```

AST · строки 402–420

```
404 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ITypedGeomParam::getNumSamples()" )
406 Если ( m_isIndexed )
408   Возвращает std::max( m_indicesProperty.getNumSamples(), m_valProp.getNumSamples() )
411 Иначе
413   Если ( m_valProp )
413     Возвращает m_valProp.getNumSamples()
414   Иначе
414     Возвращает 0
417 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
419 Возвращает 0
```

<a id="sym-1606850"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 424 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::isConstant() const
```

AST · строки 424–440

```
426 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ITypedGeomParam::isConstant()" )
428 Если ( m_isIndexed )
430   Возвращает m_valProp.isConstant() && m_indicesProperty.isConstant()
432 Иначе
434   Возвращает m_valProp.isConstant()
437 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
439 Возвращает false
```

<a id="sym-1606851"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 447 · function

```
const std::string & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getName() const
```

Границы Ctags · строки 447–457

```
449 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "ITypedGeomParam::getName()" )
451 Если ( m_isIndexed )
451   Возвращает m_cprop.getName()
452 Иначе
452   Возвращает m_valProp.getName()
454 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
456 Возвращает g_emptyStr
```

<a id="sym-1606852"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getParent

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 461 · function

```
Abc::ICompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getParent() const
```

AST · строки 461–465

```
463 Если ( m_isIndexed )
463   Возвращает m_cprop.getParent()
464 Иначе
464   Возвращает m_valProp.getParent()
```

<a id="sym-1606853"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getHeader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 469 · function

```
const AbcA::PropertyHeader & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getHeader() const
```

Границы Ctags · строки 469–473

```
471 Если ( m_isIndexed )
471   Возвращает m_cprop.getHeader()
472 Иначе
472   Возвращает m_valProp.getHeader()
```

<a id="sym-1606854"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getMetaData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 477 · function

```
const AbcA::MetaData & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getMetaData() const
```

Границы Ctags · строки 477–481

```
479 Если ( m_isIndexed )
479   Возвращает m_cprop.getMetaData()
480 Иначе
480   Возвращает m_valProp.getMetaData()
```

<a id="sym-1606855"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IGeomParam.h, строка 485 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ITypedGeomParam::getTimeSampling() const
```

AST · строки 485–497

```
487 Если ( m_valProp )
489   Возвращает m_valProp.getTimeSampling()
491 Иначе
491   Если ( m_indicesProperty )
493     Возвращает m_indicesProperty.getTimeSampling()
496 Возвращает AbcA::TimeSamplingPtr()
```

<a id="sym-1606856"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::ILightSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 66 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::ILightSchema()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1606857"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::ILightSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 74 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::ILightSchema(const ICompoundProperty & iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 74–81

```
78 Инициализирует — : Abc::ISchema<LightSchemaInfo>( iParent, iName, iArg0, iArg1 )
80 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606858"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::ILightSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 87 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::ILightSchema(const ICompoundProperty & iProp,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 87–93

```
90 Инициализирует — : Abc::ISchema<LightSchemaInfo>( iProp, iArg0, iArg1 )
92 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606859"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::getCameraSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 96 · function

```
ICameraSchema Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::getCameraSchema() const
```

AST · строки 96–96

```
96 Возвращает m_cameraSchema
```

<a id="sym-1606860"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::getChildBoundsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 99 · function

```
Abc::IBox3dProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::getChildBoundsProperty() const
```

AST · строки 99–102

```
101 Возвращает m_childBoundsProperty
```

<a id="sym-1606861"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 104 · prototype

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::getTimeSampling() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606862"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 106 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::isConstant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606863"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 108 · prototype

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::getNumSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606864"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::getArbGeomParams

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 112 · function

```
ICompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::getArbGeomParams() const
```

AST · строки 112–112

```
112 Возвращает m_arbGeomParams
```

<a id="sym-1606865"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::getUserProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 113 · function

```
ICompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::getUserProperties() const
```

AST · строки 113–113

```
113 Возвращает m_userProperties
```

<a id="sym-1606866"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 117 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::reset()
```

AST · строки 117–124

```
119 Вызывает m_childBoundsProperty.reset()
120 Вызывает m_arbGeomParams.reset()
121 Вызывает m_userProperties.reset()
122 Вызывает m_cameraSchema.reset()
123 Вызывает Abc::ISchema<LightSchemaInfo>::reset()
```

<a id="sym-1606867"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 127 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::valid() const
```

AST · строки 127–130

```
129 Возвращает ( Abc::ISchema<LightSchemaInfo>::valid() )
```

<a id="sym-1606868"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 134 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(ILightSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1606869"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ILight.h, строка 137 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ILightSchema::init(const Abc::Argument & iArg0,const Abc::Argument & iArg1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 80](symbols-1607.md#sym-1606857) · [строка 92](symbols-1607.md#sym-1606858)

<a id="sym-1606870"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 60 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::Sample()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает reset()
```

<a id="sym-1606871"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 62 · function

```
Abc::P3fArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getPositions() const
```

AST · строки 62–62

```
62 Возвращает m_positions
```

<a id="sym-1606872"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 63 · function

```
Abc::V3fArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getVelocities() const
```

AST · строки 63–63

```
63 Возвращает m_velocities
```

<a id="sym-1606873"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getNumU

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 64 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getNumU() const
```

AST · строки 64–64

```
64 Возвращает m_numU
```

<a id="sym-1606874"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getNumV

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 65 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getNumV() const
```

AST · строки 65–65

```
65 Возвращает m_numV
```

<a id="sym-1606875"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getUOrder

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 66 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getUOrder() const
```

AST · строки 66–66

```
66 Возвращает m_uOrder
```

<a id="sym-1606876"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getVOrder

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 67 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getVOrder() const
```

AST · строки 67–67

```
67 Возвращает m_vOrder
```

<a id="sym-1606877"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getUKnot

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 68 · function

```
Abc::FloatArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getUKnot() const
```

AST · строки 68–68

```
68 Возвращает m_uKnot
```

<a id="sym-1606878"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getVKnot

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 69 · function

```
Abc::FloatArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getVKnot() const
```

AST · строки 69–69

```
69 Возвращает m_vKnot
```

<a id="sym-1606879"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getPositionWeights

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 73 · function

```
Abc::FloatArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getPositionWeights() const
```

AST · строки 73–73

```
73 Возвращает m_positionWeights
```

<a id="sym-1606880"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimNumLoops

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 76 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimNumLoops() const
```

AST · строки 76–76

```
76 Возвращает m_trimNumLoops
```

<a id="sym-1606881"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimNumVertices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 77 · function

```
Abc::Int32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimNumVertices() const
```

AST · строки 77–77

```
77 Возвращает m_trimNumVertices
```

<a id="sym-1606882"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimNumCurves

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 78 · function

```
Abc::Int32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimNumCurves() const
```

AST · строки 78–78

```
78 Возвращает m_trimNumCurves
```

<a id="sym-1606883"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimOrders

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 79 · function

```
Abc::Int32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimOrders() const
```

AST · строки 79–79

```
79 Возвращает m_trimOrder
```

<a id="sym-1606884"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimKnots

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 80 · function

```
Abc::FloatArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimKnots() const
```

AST · строки 80–80

```
80 Возвращает m_trimKnot
```

<a id="sym-1606885"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimMins

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 81 · function

```
Abc::FloatArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimMins() const
```

AST · строки 81–81

```
81 Возвращает m_trimMin
```

<a id="sym-1606886"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimMaxes

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 82 · function

```
Abc::FloatArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimMaxes() const
```

AST · строки 82–82

```
82 Возвращает m_trimMax
```

<a id="sym-1606887"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimU

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 83 · function

```
Abc::FloatArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimU() const
```

AST · строки 83–83

```
83 Возвращает m_trimU
```

<a id="sym-1606888"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimV

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 84 · function

```
Abc::FloatArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimV() const
```

AST · строки 84–84

```
84 Возвращает m_trimV
```

<a id="sym-1606889"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimW

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 85 · function

```
Abc::FloatArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getTrimW() const
```

AST · строки 85–85

```
85 Возвращает m_trimW
```

<a id="sym-1606890"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::hasTrimCurve

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 87 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::hasTrimCurve() const
```

Результат определяет оператор != для левого операнда m_trimNumLoops и правого операнда 0.

AST · строки 87–87

```
87 Возвращает m_trimNumLoops != 0
```

<a id="sym-1606891"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 89 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::valid() const
```

AST · строки 89–93

```
91 Возвращает m_positions && m_numU && m_numV && m_uOrder && m_vOrder && m_uKnot && m_vKnot
```

<a id="sym-1606892"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 95 · function

```
Abc::Box3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::getSelfBounds() const
```

AST · строки 95–95

```
95 Возвращает m_selfBounds
```

<a id="sym-1606893"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 97 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::reset()
```

AST · строки 97–122

```
99 Вызывает m_positions.reset()
100 Вызывает m_velocities.reset()
101 Записывает в m_numU значение 0
102 Записывает в m_numV значение 0
103 Записывает в m_uOrder значение 0
104 Записывает в m_vOrder значение 0
105 Вызывает m_uKnot.reset()
106 Вызывает m_vKnot.reset()
107 Вызывает m_positionWeights.reset()
109 Вызывает m_selfBounds.makeEmpty()
112 Записывает в m_trimNumLoops значение 0
113 Вызывает m_trimNumCurves.reset()
114 Вызывает m_trimNumVertices.reset()
115 Вызывает m_trimOrder.reset()
116 Вызывает m_trimKnot.reset()
117 Вызывает m_trimMin.reset()
118 Вызывает m_trimMax.reset()
119 Вызывает m_trimU.reset()
120 Вызывает m_trimV.reset()
121 Вызывает m_trimW.reset()
```

<a id="sym-1606894"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 124 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::Sample::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

<a id="sym-1606895"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::INuPatchSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 172 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::INuPatchSchema()
```

Выполняет присваивание m_hasTrimCurve из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в m_hasTrimCurve значение false
```

<a id="sym-1606896"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::INuPatchSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 183 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::INuPatchSchema(const ICompoundProperty & iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 183–190

```
187 Инициализирует — : IGeomBaseSchema<NuPatchSchemaInfo>( iParent, iName, iArg0, iArg1 )
189 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606897"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::INuPatchSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 196 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::INuPatchSchema(const ICompoundProperty & iProp,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 196–203

```
200 Инициализирует — : IGeomBaseSchema<NuPatchSchemaInfo>( iProp, iArg0, iArg1 )
202 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606898"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 209 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getNumSamples() const
```

Возвращает результат m_positionsProperty.getNumSamples без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–210

```
210 Возвращает m_positionsProperty.getNumSamples()
```

<a id="sym-1606899"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getTopologyVariance

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 214 · prototype

```
MeshTopologyVariance Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getTopologyVariance() const
```

Комментарий исходника

```
! Return the topological variance.
! This indicates how the mesh may change.
```

<a id="sym-1606900"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 218 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::isConstant() const
```

AST · строки 218–218

```
218 Возвращает getTopologyVariance() == kConstantTopology
```

<a id="sym-1606901"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 221 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getTimeSampling() const
```

Возвращает результат m_positionsProperty.getTimeSampling без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает m_positionsProperty.getTimeSampling()
```

<a id="sym-1606902"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 226 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::get(sample_type & oSample,const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 232](symbols-1607.md#sym-1606903)

<a id="sym-1606903"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 229 · function

```
Sample Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getValue(const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

AST · строки 229–234

```
231 Объявляет — Sample smp;
232 Вызывает get( smp, iSS )
233 Возвращает smp
```

<a id="sym-1606904"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getPositionsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 236 · function

```
Abc::IP3fArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getPositionsProperty() const
```

AST · строки 236–236

```
236 Возвращает m_positionsProperty
```

<a id="sym-1606905"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getUKnotsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 237 · function

```
Abc::IFloatArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getUKnotsProperty() const
```

AST · строки 237–237

```
237 Возвращает m_uKnotProperty
```

<a id="sym-1606906"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getVKnotsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 238 · function

```
Abc::IFloatArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getVKnotsProperty() const
```

AST · строки 238–238

```
238 Возвращает m_vKnotProperty
```

<a id="sym-1606907"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getVelocitiesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 240 · function

```
Abc::IV3fArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getVelocitiesProperty() const
```

AST · строки 240–243

```
242 Возвращает m_velocitiesProperty
```

<a id="sym-1606908"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getPositionWeightsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 246 · function

```
Abc::IFloatArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getPositionWeightsProperty() const
```

AST · строки 246–249

```
248 Возвращает m_positionWeightsProperty
```

<a id="sym-1606909"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getNormalsParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 251 · function

```
IN3fGeomParam Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getNormalsParam() const
```

AST · строки 251–254

```
253 Возвращает m_normalsParam
```

<a id="sym-1606910"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getUVsParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 256 · function

```
IV2fGeomParam Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::getUVsParam() const
```

AST · строки 256–259

```
258 Возвращает m_uvsParam
```

<a id="sym-1606911"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::hasTrimCurve

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 262 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::hasTrimCurve() const
```

AST · строки 262–262

```
262 Возвращает m_hasTrimCurve
```

<a id="sym-1606912"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::trimCurveTopologyIsHomogenous

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 263 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::trimCurveTopologyIsHomogenous() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606913"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::trimCurveTopologyIsConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 264 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::trimCurveTopologyIsConstant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606914"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 275 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::reset()
```

AST · строки 275–303

```
277 Вызывает m_positionsProperty.reset()
278 Вызывает m_velocitiesProperty.reset()
279 Вызывает m_numUProperty.reset()
280 Вызывает m_numVProperty.reset()
281 Вызывает m_uOrderProperty.reset()
282 Вызывает m_vOrderProperty.reset()
283 Вызывает m_uKnotProperty.reset()
284 Вызывает m_vKnotProperty.reset()
285 Вызывает m_positionWeightsProperty.reset()
287 Вызывает m_normalsParam.reset()
288 Вызывает m_uvsParam.reset()
291 Вызывает m_trimNumLoopsProperty.reset()
292 Вызывает m_trimNumCurvesProperty.reset()
293 Вызывает m_trimNumVerticesProperty.reset()
294 Вызывает m_trimOrderProperty.reset()
295 Вызывает m_trimKnotProperty.reset()
296 Вызывает m_trimMinProperty.reset()
297 Вызывает m_trimMaxProperty.reset()
298 Вызывает m_trimUProperty.reset()
299 Вызывает m_trimVProperty.reset()
300 Вызывает m_trimWProperty.reset()
302 Вызывает IGeomBaseSchema<NuPatchSchemaInfo>::reset()
```

<a id="sym-1606915"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 307 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::valid() const
```

AST · строки 307–317

```
309 Возвращает ( IGeomBaseSchema<NuPatchSchemaInfo>::valid() && m_positionsProperty.valid() && m_numUProperty.valid() && m_numVProperty.valid() && m_uOrderProperty.valid() && m_vOrderProperty.valid() && m_uKnotProperty.valid() && m_vKnotProperty.valid() )
```

<a id="sym-1606916"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 321 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(INuPatchSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1606917"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::hasTrimProps

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 324 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::hasTrimProps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1606918"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/INuPatch.h, строка 327 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::INuPatchSchema::init(const Abc::Argument & iArg0,const Abc::Argument & iArg1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 189](symbols-1607.md#sym-1606896) · [строка 202](symbols-1607.md#sym-1606897)

<a id="sym-1606919"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 60 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::Sample()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает reset()
```

<a id="sym-1606920"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::getPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 62 · function

```
Abc::P3fArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::getPositions() const
```

AST · строки 62–62

```
62 Возвращает m_positions
```

<a id="sym-1606921"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::getIds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 63 · function

```
Abc::UInt64ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::getIds() const
```

AST · строки 63–63

```
63 Возвращает m_ids
```

<a id="sym-1606922"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::getVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 64 · function

```
Abc::V3fArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::getVelocities() const
```

AST · строки 64–64

```
64 Возвращает m_velocities
```

<a id="sym-1606923"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::getSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 66 · function

```
Abc::Box3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::getSelfBounds() const
```

AST · строки 66–66

```
66 Возвращает m_selfBounds
```

<a id="sym-1606924"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 68 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::valid() const
```

AST · строки 68–71

```
70 Возвращает m_positions && m_ids
```

<a id="sym-1606925"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 73 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::reset()
```

AST · строки 73–79

```
75 Вызывает m_positions.reset()
76 Вызывает m_velocities.reset()
77 Вызывает m_ids.reset()
78 Вызывает m_selfBounds.makeEmpty()
```

<a id="sym-1606926"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 81 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::Sample::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

<a id="sym-1606927"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::IPointsSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 106 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::IPointsSchema()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1606928"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::IPointsSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 114 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::IPointsSchema(const ICompoundProperty & iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 114–122

```
119 Инициализирует — : IGeomBaseSchema<PointsSchemaInfo>( iParent, iName, iArg0, iArg1 )
121 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606929"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::IPointsSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 128 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::IPointsSchema(const ICompoundProperty iProp,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 128–134

```
131 Инициализирует — : IGeomBaseSchema<PointsSchemaInfo>( iProp, iArg0, iArg1 )
133 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606930"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 146 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getNumSamples() const
```

AST · строки 146–148

```
147 Возвращает std::max( m_positionsProperty.getNumSamples(), m_idsProperty.getNumSamples() )
```

<a id="sym-1606931"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 152 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::isConstant() const
```

AST · строки 152–152

```
152 Возвращает m_positionsProperty.isConstant() && m_idsProperty.isConstant()
```

<a id="sym-1606932"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 156 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getTimeSampling() const
```

AST · строки 156–163

```
158 Если ( m_positionsProperty.valid() )
160   Возвращает m_positionsProperty.getTimeSampling()
162 Возвращает getObject().getArchive().getTimeSampling(0)
```

<a id="sym-1606933"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 166 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::get(Sample & oSample,const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

AST · строки 166–182

```
169 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "IPointsSchema::get()" )
171 Вызывает m_positionsProperty.get( oSample.m_positions, iSS )
172 Вызывает m_idsProperty.get( oSample.m_ids, iSS )
174 Вызывает m_selfBoundsProperty.get( oSample.m_selfBounds, iSS )
176 Если ( m_velocitiesProperty && m_velocitiesProperty.getNumSamples() > 0 )
177   Вызывает m_velocitiesProperty.get( oSample.m_velocities, iSS )
181 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
```

<a id="sym-1606934"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 184 · function

```
Sample Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getValue(const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

AST · строки 184–189

```
186 Объявляет — Sample smp;
187 Вызывает get( smp, iSS )
188 Возвращает smp
```

<a id="sym-1606935"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getPositionsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 191 · function

```
Abc::IP3fArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getPositionsProperty() const
```

AST · строки 191–194

```
193 Возвращает m_positionsProperty
```

<a id="sym-1606936"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getVelocitiesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 196 · function

```
Abc::IV3fArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getVelocitiesProperty() const
```

AST · строки 196–199

```
198 Возвращает m_velocitiesProperty
```

<a id="sym-1606937"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getIdsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 201 · function

```
Abc::IUInt64ArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getIdsProperty() const
```

AST · строки 201–204

```
203 Возвращает m_idsProperty
```

<a id="sym-1606938"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getWidthsParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 206 · function

```
IFloatGeomParam Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::getWidthsParam() const
```

AST · строки 206–209

```
208 Возвращает m_widthsParam
```

<a id="sym-1606939"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 219 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::reset()
```

AST · строки 219–227

```
221 Вызывает m_positionsProperty.reset()
222 Вызывает m_velocitiesProperty.reset()
223 Вызывает m_idsProperty.reset()
224 Вызывает m_widthsParam.reset()
226 Вызывает IGeomBaseSchema<PointsSchemaInfo>::reset()
```

<a id="sym-1606940"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 231 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::valid() const
```

AST · строки 231–236

```
233 Возвращает ( IGeomBaseSchema<PointsSchemaInfo>::valid() && m_positionsProperty.valid() && m_idsProperty.valid() )
```

<a id="sym-1606941"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 240 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(IPointsSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1606942"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPoints.h, строка 243 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPointsSchema::init(const Abc::Argument & iArg0,const Abc::Argument & iArg1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 121](symbols-1607.md#sym-1606928) · [строка 133](symbols-1607.md#sym-1606929)

<a id="sym-1606943"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 62 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::Sample()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает reset()
```

<a id="sym-1606944"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::getPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 64 · function

```
Abc::P3fArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::getPositions() const
```

AST · строки 64–64

```
64 Возвращает m_positions
```

<a id="sym-1606945"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::getVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 65 · function

```
Abc::V3fArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::getVelocities() const
```

AST · строки 65–65

```
65 Возвращает m_velocities
```

<a id="sym-1606946"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::getFaceIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 66 · function

```
Abc::Int32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::getFaceIndices() const
```

AST · строки 66–66

```
66 Возвращает m_indices
```

<a id="sym-1606947"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::getFaceCounts

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 67 · function

```
Abc::Int32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::getFaceCounts() const
```

AST · строки 67–67

```
67 Возвращает m_counts
```

<a id="sym-1606948"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::getSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 68 · function

```
Abc::Box3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::getSelfBounds() const
```

AST · строки 68–68

```
68 Возвращает m_selfBounds
```

<a id="sym-1606949"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 70 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::valid() const
```

AST · строки 70–73

```
72 Возвращает m_positions && m_indices && m_counts
```

<a id="sym-1606950"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 75 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::reset()
```

AST · строки 75–82

```
77 Вызывает m_positions.reset()
78 Вызывает m_velocities.reset()
79 Вызывает m_indices.reset()
80 Вызывает m_counts.reset()
81 Вызывает m_selfBounds.makeEmpty()
```

<a id="sym-1606951"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 84 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::Sample::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

<a id="sym-1606952"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::IPolyMeshSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 109 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::IPolyMeshSchema()
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-1606953"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::IPolyMeshSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 117 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::IPolyMeshSchema(const ICompoundProperty & iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 117–125

```
122 Инициализирует — : IGeomBaseSchema<PolyMeshSchemaInfo>( iParent, iName, iArg0, iArg1 )
124 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606954"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::IPolyMeshSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 131 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::IPolyMeshSchema(const ICompoundProperty & iProp,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 131–137

```
134 Инициализирует — : IGeomBaseSchema<PolyMeshSchemaInfo>( iProp, iArg0, iArg1 )
136 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606955"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::IPolyMeshSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 140 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::IPolyMeshSchema(const IPolyMeshSchema & iCopy)
```

AST · строки 140–144

```
141 Инициализирует — : IGeomBaseSchema<PolyMeshSchemaInfo>()
143 Записывает в *this значение iCopy
```

<a id="sym-1606956"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::operator =

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 145 · prototype

```
const IPolyMeshSchema & Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::operator =(const IPolyMeshSchema & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606957"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 152 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getNumSamples() const
```

Возвращает результат m_positionsProperty.getNumSamples без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–153

```
153 Возвращает m_positionsProperty.getNumSamples()
```

<a id="sym-1606958"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getTopologyVariance

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 157 · prototype

```
MeshTopologyVariance Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getTopologyVariance() const
```

Комментарий исходника

```
! Return the topological variance.
! This indicates how the mesh may change.
```

<a id="sym-1606959"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 161 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::isConstant() const
```

AST · строки 161–161

```
161 Возвращает getTopologyVariance() == kConstantTopology
```

<a id="sym-1606960"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 166 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getTimeSampling() const
```

AST · строки 166–176

```
168 Если ( m_positionsProperty.valid() )
170   Возвращает m_positionsProperty.getTimeSampling()
172 Иначе
174   Возвращает getObject().getArchive().getTimeSampling( 0 )
```

<a id="sym-1606961"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 179 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::get(Sample & oSample,const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

AST · строки 179–198

```
182 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "IPolyMeshSchema::get()" )
184 Вызывает m_positionsProperty.get( oSample.m_positions, iSS )
185 Вызывает m_indicesProperty.get( oSample.m_indices, iSS )
186 Вызывает m_countsProperty.get( oSample.m_counts, iSS )
188 Вызывает m_selfBoundsProperty.get( oSample.m_selfBounds, iSS )
190 Если ( m_velocitiesProperty && m_velocitiesProperty.getNumSamples() > 0 )
192   Вызывает m_velocitiesProperty.get( oSample.m_velocities, iSS )
197 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
```

<a id="sym-1606962"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 200 · function

```
Sample Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getValue(const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

AST · строки 200–205

```
202 Объявляет — Sample smp;
203 Вызывает get( smp, iSS )
204 Возвращает smp
```

<a id="sym-1606963"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getUVsParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 207 · function

```
IV2fGeomParam Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getUVsParam() const
```

AST · строки 207–210

```
209 Возвращает m_uvsParam
```

<a id="sym-1606964"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getNormalsParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 212 · function

```
IN3fGeomParam Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getNormalsParam() const
```

AST · строки 212–215

```
214 Возвращает m_normalsParam
```

<a id="sym-1606965"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getFaceCountsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 217 · function

```
Abc::IInt32ArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getFaceCountsProperty() const
```

AST · строки 217–220

```
219 Возвращает m_countsProperty
```

<a id="sym-1606966"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getFaceIndicesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 222 · function

```
Abc::IInt32ArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getFaceIndicesProperty() const
```

AST · строки 222–225

```
224 Возвращает m_indicesProperty
```

<a id="sym-1606967"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getPositionsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 227 · function

```
Abc::IP3fArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getPositionsProperty() const
```

AST · строки 227–230

```
229 Возвращает m_positionsProperty
```

<a id="sym-1606968"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getVelocitiesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 232 · function

```
Abc::IV3fArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getVelocitiesProperty() const
```

AST · строки 232–235

```
234 Возвращает m_velocitiesProperty
```

<a id="sym-1606969"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 245 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::reset()
```

AST · строки 245–256

```
247 Вызывает m_positionsProperty.reset()
248 Вызывает m_velocitiesProperty.reset()
249 Вызывает m_indicesProperty.reset()
250 Вызывает m_countsProperty.reset()
252 Вызывает m_uvsParam.reset()
253 Вызывает m_normalsParam.reset()
255 Вызывает IGeomBaseSchema<PolyMeshSchemaInfo>::reset()
```

<a id="sym-1606970"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 260 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::valid() const
```

AST · строки 260–266

```
262 Возвращает ( IGeomBaseSchema<PolyMeshSchemaInfo>::valid() && m_positionsProperty.valid() && m_indicesProperty.valid() && m_countsProperty.valid() )
```

<a id="sym-1606971"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getFaceSetNames

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 270 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getFaceSetNames(std::vector<std::string> & oFaceSetNames)
```

Комментарий исходника

```
FaceSet related
! Appends the names of any FaceSets for this PolyMesh.
```

<a id="sym-1606972"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getFaceSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 271 · prototype

```
IFaceSet Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::getFaceSet(const std::string & iFaceSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606973"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::hasFaceSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 272 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::hasFaceSet(const std::string & iFaceSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1606974"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 276 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(IPolyMeshSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1606975"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 279 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::init(const Abc::Argument & iArg0,const Abc::Argument & iArg1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 124](symbols-1607.md#sym-1606953) · [строка 136](symbols-1607.md#sym-1606954)

<a id="sym-1606976"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::loadFaceSetNames

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IPolyMesh.h, строка 295 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IPolyMeshSchema::loadFaceSetNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-1606977"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 64 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::Sample()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает reset()
```

<a id="sym-1606978"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 67 · function

```
Abc::P3fArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getPositions() const
```

AST · строки 67–67

```
67 Возвращает m_positions
```

<a id="sym-1606979"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getFaceIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 68 · function

```
Abc::Int32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getFaceIndices() const
```

AST · строки 68–68

```
68 Возвращает m_faceIndices
```

<a id="sym-1606980"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getFaceCounts

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 69 · function

```
Abc::Int32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getFaceCounts() const
```

AST · строки 69–69

```
69 Возвращает m_faceCounts
```

<a id="sym-1606981"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getFaceVaryingInterpolateBoundary

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 72 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getFaceVaryingInterpolateBoundary() const
```

AST · строки 72–73

```
73 Возвращает m_faceVaryingInterpolateBoundary
```

<a id="sym-1606982"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getFaceVaryingPropagateCorners

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 75 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getFaceVaryingPropagateCorners() const
```

AST · строки 75–76

```
76 Возвращает m_faceVaryingPropagateCorners
```

<a id="sym-1606983"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getInterpolateBoundary

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 78 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getInterpolateBoundary() const
```

AST · строки 78–79

```
79 Возвращает m_interpolateBoundary
```

<a id="sym-1606984"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getCreaseIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 82 · function

```
Abc::Int32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getCreaseIndices() const
```

AST · строки 82–83

```
83 Возвращает m_creaseIndices
```

<a id="sym-1606985"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getCreaseLengths

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 85 · function

```
Abc::Int32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getCreaseLengths() const
```

AST · строки 85–86

```
86 Возвращает m_creaseLengths
```

<a id="sym-1606986"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getCreaseSharpnesses

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 88 · function

```
Abc::FloatArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getCreaseSharpnesses() const
```

AST · строки 88–89

```
89 Возвращает m_creaseSharpnesses
```

<a id="sym-1606987"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getCornerIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 92 · function

```
Abc::Int32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getCornerIndices() const
```

AST · строки 92–93

```
93 Возвращает m_cornerIndices
```

<a id="sym-1606988"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getCornerSharpnesses

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 95 · function

```
Abc::FloatArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getCornerSharpnesses() const
```

AST · строки 95–96

```
96 Возвращает m_cornerSharpnesses
```

<a id="sym-1606989"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getHoles

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 99 · function

```
Abc::Int32ArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getHoles() const
```

AST · строки 99–99

```
99 Возвращает m_holes
```

<a id="sym-1606990"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getSubdivisionScheme

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 102 · function

```
std::string Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getSubdivisionScheme() const
```

AST · строки 102–103

```
103 Возвращает m_subdScheme
```

<a id="sym-1606991"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 105 · function

```
Abc::V3fArraySamplePtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getVelocities() const
```

AST · строки 105–105

```
105 Возвращает m_velocities
```

<a id="sym-1606992"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 108 · function

```
Abc::Box3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::getSelfBounds() const
```

AST · строки 108–108

```
108 Возвращает m_selfBounds
```

<a id="sym-1606993"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 110 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::valid() const
```

AST · строки 110–113

```
112 Возвращает m_positions && m_faceIndices && m_faceCounts
```

<a id="sym-1606994"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 115 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::reset()
```

AST · строки 115–138

```
117 Вызывает m_positions.reset()
118 Вызывает m_velocities.reset()
119 Вызывает m_faceIndices.reset()
120 Вызывает m_faceCounts.reset()
122 Записывает в m_faceVaryingInterpolateBoundary значение 0
123 Записывает в m_faceVaryingPropagateCorners значение 0
124 Записывает в m_interpolateBoundary значение 0
126 Вызывает m_creaseIndices.reset()
127 Вызывает m_creaseLengths.reset()
128 Вызывает m_creaseSharpnesses.reset()
130 Вызывает m_cornerIndices.reset()
131 Вызывает m_cornerSharpnesses.reset()
133 Вызывает m_holes.reset()
135 Записывает в m_subdScheme значение "catmull-clark"
137 Вызывает m_selfBounds.makeEmpty()
```

<a id="sym-1606995"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 140 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::Sample::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

<a id="sym-1606996"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::ISubDSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 188 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::ISubDSchema()
```

Выполняет присваивание m_faceSetsLoaded из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–191

```
190 Записывает в m_faceSetsLoaded значение false
```

<a id="sym-1606997"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::ISubDSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 199 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::ISubDSchema(const ICompoundProperty & iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 199–207

```
204 Инициализирует — : IGeomBaseSchema<SubDSchemaInfo>( iParent, iName, iArg0, iArg1 )
206 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606998"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::ISubDSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 213 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::ISubDSchema(const ICompoundProperty & iProp,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 213–219

```
216 Инициализирует — : IGeomBaseSchema<SubDSchemaInfo>( iProp, iArg0, iArg1 )
218 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1606999"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getTopologyVariance

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 228 · prototype

```
MeshTopologyVariance Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getTopologyVariance() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 231](symbols-1607.md#sym-1607000)

<a id="sym-1607000"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 231 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::isConstant() const
```

AST · строки 231–231

```
231 Возвращает getTopologyVariance() == kConstantTopology
```

