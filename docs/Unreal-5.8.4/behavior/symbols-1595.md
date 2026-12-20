# Записи 1594001–1595000

[По модулям](README.md) · [Предыдущий том](symbols-1594.md) · [Следующий том](symbols-1596.md)

<a id="sym-1594001"></a>

## uLang::SQualifier::LogicalScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 75 · function

```
SQualifier uLang::SQualifier::LogicalScope(const CLogicalScope * LogicalScope)
```

AST · строки 75–78

```
77 Возвращает { .U = {._LogicalScope = LogicalScope}, ._Type = EType::LogicalScope }
```

<a id="sym-1594002"></a>

## uLang::SQualifier::Local

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 79 · function

```
SQualifier uLang::SQualifier::Local()
```

AST · строки 79–82

```
81 Возвращает { .U = {._NominalType = nullptr}, ._Type = EType::Local }
```

<a id="sym-1594003"></a>

## uLang::SQualifier::Unknown

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 83 · function

```
SQualifier uLang::SQualifier::Unknown()
```

AST · строки 83–86

```
85 Возвращает { .U = {._NominalType = nullptr}, ._Type = EType::Unknown}
```

<a id="sym-1594004"></a>

## uLang::SQualifier::IsUnspecified

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 88 · function

```
bool uLang::SQualifier::IsUnspecified() const
```

Результат определяет оператор == для левого операнда _Type и правого операнда EType::Unknown.

AST · строки 88–91

```
90 Возвращает _Type == EType::Unknown
```

<a id="sym-1594005"></a>

## uLang::SQualifier::IsLocal

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 93 · function

```
bool uLang::SQualifier::IsLocal() const
```

Результат определяет оператор == для левого операнда _Type и правого операнда EType::Local.

AST · строки 93–96

```
95 Возвращает _Type == EType::Local
```

<a id="sym-1594006"></a>

## uLang::SQualifier::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 98 · function

```
bool uLang::SQualifier::operator ==(const SQualifier & Other) const
```

AST · строки 98–102

```
101 Возвращает _Type == Other._Type && U._NominalType == Other.U._NominalType
```

<a id="sym-1594007"></a>

## uLang::SQualifier::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 104 · function

```
bool uLang::SQualifier::operator !=(const SQualifier & Other) const
```

AST · строки 104–107

```
106 Возвращает !(*this == Other)
```

<a id="sym-1594008"></a>

## uLang::TAstNodeRef::GetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 117 · function

```
AstNodeType * uLang::TAstNodeRef::GetAstNode() const
```

AST · строки 117–117

```
117 Возвращает _AstNode
```

<a id="sym-1594009"></a>

## uLang::TAstNodeRef::GetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 118 · function

```
AstNodeType * uLang::TAstNodeRef::GetIrNode(bool bForce=false) const
```

AST · строки 118–118

```
118 Возвращает (bForce || _IrNode) ? _IrNode : _AstNode
```

<a id="sym-1594010"></a>

## uLang::TAstNodeRef::SetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 119 · function

```
void uLang::TAstNodeRef::SetAstNode(AstNodeType * AstNode)
```

AST · строки 119–119

```
119 Вызывает ULANG_ASSERTF(!_IrNode, "Called AST function when IR available")
119 Записывает в _AstNode значение AstNode
```

<a id="sym-1594011"></a>

## uLang::TAstNodeRef::SetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 120 · function

```
void uLang::TAstNodeRef::SetIrNode(AstNodeType * IrNode)
```

Выполняет присваивание _IrNode из IrNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–120

```
120 Записывает в _IrNode значение IrNode
```

<a id="sym-1594012"></a>

## uLang::CDefinition::CDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 153 · prototype

```
UE_API uLang::CDefinition::CDefinition(EKind Kind,CScope & EnclosingScope,const CSymbol & Name)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592426)

<a id="sym-1594013"></a>

## uLang::CDefinition::~CDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 155 · prototype

```
UE_API uLang::CDefinition::~CDefinition()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592427)

<a id="sym-1594014"></a>

## uLang::CDefinition::TryMarkOverriddenAndConstrainedDefinitionsVisited

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 160 · function

```
bool uLang::CDefinition::TryMarkOverriddenAndConstrainedDefinitionsVisited(CVisitSet & VisitSet) const
```

AST · строки 160–182

```
162 Если (!VisitSet.TryVisit(_PrototypeDefinition->_LastOverridingVisitKey))
164   Возвращает false
168 Цикл — for (const CDefinition* OverriddenDefinition = _PrototypeDefinition; OverriddenDefinition; OverriddenDefinition = OverriddenDefinition->GetOverriddenDefinition())
172   Вызывает VisitSet.TryVisit(OverriddenDefinition->GetPrototypeDefinition()->_LastOverridingVisitKey)
176 Если (_ConstrainedDefinition)
178   Вызывает VisitSet.TryVisit(_ConstrainedDefinition->GetPrototypeDefinition()->_LastOverridingVisitKey)
181 Возвращает true
```

<a id="sym-1594015"></a>

## uLang::CDefinition::GetKind

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 185 · function

```
EKind uLang::CDefinition::GetKind() const
```

AST · строки 185–185

```
185 Возвращает _Kind
```

<a id="sym-1594016"></a>

## uLang::CDefinition::AsChecked

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 188 · prototype

```
TDefinition & uLang::CDefinition::AsChecked()
```

[Разбор связанной реализации](symbols-1595.md#sym-1594065)

<a id="sym-1594017"></a>

## uLang::CDefinition::AsChecked

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 191 · prototype

```
TDefinition const & uLang::CDefinition::AsChecked() const
```

[Разбор связанной реализации](symbols-1595.md#sym-1594066)

<a id="sym-1594018"></a>

## uLang::CDefinition::IsA

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 194 · function

```
bool uLang::CDefinition::IsA() const
```

Результат определяет оператор == для левого операнда _Kind и правого операнда TDefinition::StaticDefinitionKind.

AST · строки 194–194

```
194 Возвращает _Kind == TDefinition::StaticDefinitionKind
```

<a id="sym-1594019"></a>

## uLang::CDefinition::AsNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 197 · function

```
TDefinition * uLang::CDefinition::AsNullable()
```

AST · строки 197–197

```
197 Возвращает IsA<TDefinition>() ? static_cast<TDefinition*>(this) : nullptr
```

<a id="sym-1594020"></a>

## uLang::CDefinition::AsNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 200 · function

```
TDefinition const * uLang::CDefinition::AsNullable() const
```

AST · строки 200–200

```
200 Возвращает IsA<TDefinition>() ? static_cast<TDefinition const*>(this) : nullptr
```

<a id="sym-1594021"></a>

## uLang::CDefinition::GetOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 203 · function

```
const CDefinition * uLang::CDefinition::GetOverriddenDefinition() const
```

AST · строки 203–206

```
205 Возвращает _OverriddenDefinition
```

<a id="sym-1594022"></a>

## uLang::CDefinition::GetBaseOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 207 · function

```
const CDefinition & uLang::CDefinition::GetBaseOverriddenDefinition() const
```

Границы Ctags · строки 207–215

```
209 Объявляет — const CDefinition* BaseOverriddenDefinition = this;
210 Цикл с условием — while (BaseOverriddenDefinition->GetOverriddenDefinition() != nullptr)
212   Записывает в BaseOverriddenDefinition значение BaseOverriddenDefinition->GetOverriddenDefinition()
214 Возвращает *BaseOverriddenDefinition
```

<a id="sym-1594023"></a>

## uLang::CDefinition::GetAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 218 · function

```
const CAttributable & uLang::CDefinition::GetAttributes() const
```

Границы Ctags · строки 218–222

```
220 Вызывает ULANG_ENSUREF(GetPrototypeDefinition() == this, "GetAttributes must not be called on an instantiated definition, which inherits its attributes from its prototype definition.")
221 Возвращает GetPrototypeDefinition()->_Attributes
```

<a id="sym-1594024"></a>

## uLang::CDefinition::GetAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 224 · function

```
CAttributable & uLang::CDefinition::GetAttributes()
```

Границы Ctags · строки 224–228

```
226 Вызывает ULANG_ENSUREF(GetPrototypeDefinition() == this, "GetAttributes must not be called on an instantiated definition, which inherits its attributes from its prototype definition.")
227 Возвращает const_cast<CAttributable&>(GetPrototypeDefinition()->_Attributes)
```

<a id="sym-1594025"></a>

## uLang::CDefinition::HasAttributeClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 230 · function

```
bool uLang::CDefinition::HasAttributeClass(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

AST · строки 230–233

```
232 Возвращает GetAttributes().HasAttributeClass(AttributeClass, Program)
```

<a id="sym-1594026"></a>

## uLang::CDefinition::HasAttributeSubclass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 235 · function

```
bool uLang::CDefinition::HasAttributeSubclass(const CClass * AttributeClass,const CSemanticProgram & Program) const
```

AST · строки 235–238

```
237 Возвращает GetAttributes().HasAttributeSubclass(AttributeClass, Program)
```

<a id="sym-1594027"></a>

## uLang::CDefinition::AddAttributeClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 240 · function

```
void uLang::CDefinition::AddAttributeClass(const CClass * AttributeClass)
```

AST · строки 240–243

```
242 Вызывает GetAttributes().AddAttributeClass(AttributeClass)
```

<a id="sym-1594028"></a>

## uLang::CDefinition::GetBaseClassOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 246 · prototype

```
UE_API const CDefinition & uLang::CDefinition::GetBaseClassOverriddenDefinition() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592428)

Комментарий исходника

```
As above but will stop before interface.
```

<a id="sym-1594029"></a>

## uLang::CDefinition::GetPrototypeDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 248 · function

```
const CDefinition * uLang::CDefinition::GetPrototypeDefinition() const
```

AST · строки 248–248

```
248 Возвращает _PrototypeDefinition
```

<a id="sym-1594030"></a>

## uLang::CDefinition::SetConstrainedDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 250 · function

```
void uLang::CDefinition::SetConstrainedDefinition(const CDefinition & ConstrainedDefinition)
```

AST · строки 250–254

```
252 Вызывает ULANG_ASSERTF(_PrototypeDefinition == this, "Setting constrained definition on instantiated definition")
253 Записывает в _ConstrainedDefinition значение &ConstrainedDefinition
```

<a id="sym-1594031"></a>

## uLang::CDefinition::GetConstrainedDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 255 · function

```
const CDefinition * uLang::CDefinition::GetConstrainedDefinition() const
```

AST · строки 255–258

```
257 Возвращает _PrototypeDefinition->_ConstrainedDefinition
```

<a id="sym-1594032"></a>

## uLang::CDefinition::GetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 260 · function

```
CExpressionBase * uLang::CDefinition::GetAstNode() const
```

Возвращает результат _PrototypeDefinition->CAstNodeRef::GetAstNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает _PrototypeDefinition->CAstNodeRef::GetAstNode()
```

<a id="sym-1594033"></a>

## uLang::CDefinition::GetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 261 · function

```
CExpressionBase * uLang::CDefinition::GetIrNode(bool bForce=false) const
```

Возвращает результат _PrototypeDefinition->CAstNodeRef::GetIrNode с аргументами bForce. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает _PrototypeDefinition->CAstNodeRef::GetIrNode(bForce)
```

<a id="sym-1594034"></a>

## uLang::CDefinition::SetAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 263 · function

```
void uLang::CDefinition::SetAccessLevel(const TOptional<SAccessLevel> & AccessLevel)
```

AST · строки 263–267

```
265 Вызывает ULANG_ASSERTF(_PrototypeDefinition == this, "Setting access level on instantiated definition")
266 Записывает в _AccessLevel значение AccessLevel
```

<a id="sym-1594035"></a>

## uLang::CDefinition::SelfAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 269 · function

```
const TOptional<SAccessLevel> & uLang::CDefinition::SelfAccessLevel() const
```

Границы Ctags · строки 269–269

```
269 Возвращает _PrototypeDefinition->_AccessLevel
```

<a id="sym-1594036"></a>

## uLang::CDefinition::DerivedAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 272 · prototype

```
UE_API SAccessLevel uLang::CDefinition::DerivedAccessLevel() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592429)

Комментарий исходника

```
This is the true AccessLevel of this definition. This is what you want to use most of the time when checking if
it's accessible.
```

<a id="sym-1594037"></a>

## uLang::CDefinition::IsInstanceMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 275 · prototype

```
UE_API bool uLang::CDefinition::IsInstanceMember() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592430)

Комментарий исходника

```
Returns whether this is a member of some instantiated type like a class or interface.
```

<a id="sym-1594038"></a>

## uLang::CDefinition::IsDeprecated

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 278 · prototype

```
UE_API bool uLang::CDefinition::IsDeprecated() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592431)

Комментарий исходника

```
Returns whether this definition has the deprecated attribute.
```

<a id="sym-1594039"></a>

## uLang::CDefinition::IsExperimental

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 281 · prototype

```
UE_API bool uLang::CDefinition::IsExperimental() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592432)

Комментарий исходника

```
Returns whether this definition has the experimental attribute.
```

<a id="sym-1594040"></a>

## uLang::CDefinition::IsFinal

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 284 · prototype

```
UE_API bool uLang::CDefinition::IsFinal(uint32_t UploadedAtFNVersion) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592433)

Комментарий исходника

```
Returns whether this is a final field of an inheritable type like a class or interface.
```

<a id="sym-1594041"></a>

## uLang::CDefinition::GetNativeSpecifierExpression

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 287 · prototype

```
UE_API const CExpressionBase * uLang::CDefinition::GetNativeSpecifierExpression() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592434)

Комментарий исходника

```
If the definition is native, returns the native specifier expression.
```

<a id="sym-1594042"></a>

## uLang::CDefinition::IsNative

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 290 · prototype

```
UE_API bool uLang::CDefinition::IsNative() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592435)

Комментарий исходника

```
Returns whether this is a native definition.
```

<a id="sym-1594043"></a>

## uLang::CDefinition::IsBuiltIn

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 293 · prototype

```
UE_API bool uLang::CDefinition::IsBuiltIn() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592436)

Комментарий исходника

```
Returns whether this is a built-in definition.
```

<a id="sym-1594044"></a>

## uLang::CDefinition::DefinitionAsLogicalScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 296 · function

```
const CLogicalScope * uLang::CDefinition::DefinitionAsLogicalScopeNullable() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 296–296

```
296 Возвращает nullptr
```

<a id="sym-1594045"></a>

## uLang::CDefinition::GetDefinitionAccessibilityRoot

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 314 · function

```
const CDefinition & uLang::CDefinition::GetDefinitionAccessibilityRoot() const
```

Границы Ctags · строки 314–317

```
316 Возвращает *GetBaseOverriddenDefinition().GetPrototypeDefinition()
```

<a id="sym-1594046"></a>

## uLang::CDefinition::IsAccessibleFrom

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 319 · prototype

```
UE_API bool uLang::CDefinition::IsAccessibleFrom(const CScope &) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592440)

<a id="sym-1594047"></a>

## uLang::CDefinition::IsPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 321 · prototype

```
bool uLang::CDefinition::IsPersistenceCompatConstraint() const
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1594048"></a>

## uLang::CDefinition::IsEntitlementCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 323 · prototype

```
bool uLang::CDefinition::IsEntitlementCompatConstraint() const
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1594049"></a>

## uLang::CDefinition::SetOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 325 · function

```
void uLang::CDefinition::SetOverriddenDefinition(const CDefinition & OverriddenDefinition)
```

Передаёт управление SetOverriddenDefinition с аргументами &OverriddenDefinition. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает SetOverriddenDefinition(&OverriddenDefinition)
```

<a id="sym-1594050"></a>

## uLang::CDefinition::SetOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 329 · function

```
void uLang::CDefinition::SetOverriddenDefinition(const CDefinition * OverriddenDefinition)
```

Выполняет присваивание _OverriddenDefinition из OverriddenDefinition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 329–332

```
331 Записывает в _OverriddenDefinition значение OverriddenDefinition
```

<a id="sym-1594051"></a>

## uLang::CDefinition::GetEnclosingDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 336 · prototype

```
UE_API const CDefinition * uLang::CDefinition::GetEnclosingDefinition() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592441)

Комментарий исходника

```
Find a definition that corresponds to the nearest enclosing scope with a corresponding definition.
If there is none, returns nullptr.
```

<a id="sym-1594052"></a>

## uLang::CDefinition::IsExplicitlyLocallyQualified

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 339 · prototype

```
bool uLang::CDefinition::IsExplicitlyLocallyQualified() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592442)

Комментарий исходника

```
If the definition is explicitly qualified with the `(local:)` identifier.
```

<a id="sym-1594053"></a>

## uLang::CDefinition::IsLocallyQualified

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 342 · prototype

```
bool uLang::CDefinition::IsLocallyQualified() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592443)

Комментарий исходника

```
If the definition is implicitly local by virtue of being a definition within a function body/explicitly qualified as `(local:)`.
```

<a id="sym-1594054"></a>

## uLang::CDefinition::GetImplicitQualifier

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 345 · prototype

```
UE_API SQualifier uLang::CDefinition::GetImplicitQualifier() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592444)

Комментарий исходника

```
Determines the qualifier for this definition, even if not explicitly specified (from the original source).
```

<a id="sym-1594055"></a>

## uLang::CDefinition::SetName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 347 · prototype

```
UE_API void uLang::CDefinition::SetName(const CSymbol & NewName)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592445)

<a id="sym-1594056"></a>

## uLang::CDefinition::SetInstantiatedOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 349 · prototype

```
UE_API void uLang::CDefinition::SetInstantiatedOverriddenDefinition(const CNormalType & InstType,const CDefinition & GeneralizedDefinition)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592446)

<a id="sym-1594057"></a>

## uLang::CDefinition::InstantiateDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 351 · function

```
void uLang::CDefinition::InstantiateDefinition(CScope & InstPositiveScope,CScope & InstNegativeScope,const CNormalType & InstType,const TArray<STypeVariableSubstitution> & Substitutions) const
```

AST · строки 351–354

```
353 Вызывает ULANG_ERRORF("InstantiateDefinition unimplemented for %s", AsNameCString())
```

<a id="sym-1594058"></a>

## uLang::CDefinition::CreateNegativeDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 356 · function

```
void uLang::CDefinition::CreateNegativeDefinition(CScope & NegativeScope) const
```

AST · строки 356–359

```
358 Вызывает ULANG_ERRORF("CreateNegativeDefinition unimplemented for %s", AsNameCString())
```

<a id="sym-1594059"></a>

## uLang::CDefinition::SetPrototypeDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 364 · function

```
void uLang::CDefinition::SetPrototypeDefinition(const CDefinition & PrototypeDefinition)
```

AST · строки 364–368

```
366 Вызывает ULANG_ASSERTF(PrototypeDefinition.GetPrototypeDefinition() == &PrototypeDefinition, "Setting instantiated definition as prototype")
367 Записывает в _PrototypeDefinition значение &PrototypeDefinition
```

<a id="sym-1594060"></a>

## uLang::CDefinition::SetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 369 · function

```
void uLang::CDefinition::SetAstNode(CExpressionBase * AstNode)
```

AST · строки 369–373

```
371 Вызывает ULANG_ASSERTF(_PrototypeDefinition == this, "Setting IR node on instantiated definition")
372 Вызывает CAstNodeRef::SetAstNode(AstNode)
```

<a id="sym-1594061"></a>

## uLang::CDefinition::SetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 374 · function

```
void uLang::CDefinition::SetIrNode(CExpressionBase * IrNode)
```

AST · строки 374–378

```
376 Вызывает ULANG_ASSERTF(_PrototypeDefinition == this, "Setting IR node on instantiated definition")
377 Вызывает CAstNodeRef::SetIrNode(IrNode)
```

<a id="sym-1594062"></a>

## uLang::GetQualifiedNameString

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 403 · prototype

```
CUTF8String uLang::GetQualifiedNameString(const CDefinition & Definition)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592437)

<a id="sym-1594063"></a>

## uLang::GetCrcNameString

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 404 · prototype

```
CUTF8String uLang::GetCrcNameString(const CDefinition & Definition)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592438)

<a id="sym-1594064"></a>

## uLang::DefinitionKindAsCString

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 405 · prototype

```
const char * uLang::DefinitionKindAsCString(CDefinition::EKind Kind)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592439)

<a id="sym-1594065"></a>

## uLang::CDefinition::AsChecked

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 408 · function

```
TDefinition & uLang::CDefinition::AsChecked()
```

Границы Ctags · строки 408–412

```
410 Вызывает ULANG_ASSERTF(IsA<TDefinition>(), "Failed to cast %s to %s.", DefinitionKindAsCString(_Kind), DefinitionKindAsCString(TDefinition::StaticDefinitionKind))
411 Возвращает *static_cast<TDefinition*>(this)
```

<a id="sym-1594066"></a>

## uLang::CDefinition::AsChecked

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Definition.h, строка 415 · function

```
TDefinition const & uLang::CDefinition::AsChecked() const
```

Границы Ctags · строки 415–419

```
417 Вызывает ULANG_ASSERTF(IsA<TDefinition>(), "Failed to cast %s to %s.", DefinitionKindAsCString(_Kind), DefinitionKindAsCString(TDefinition::StaticDefinitionKind))
418 Возвращает *static_cast<const TDefinition*>(this)
```

<a id="sym-1594067"></a>

## uLang::AllEffectInfos

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 40 · prototype

```
TRangeView<SEffectInfo *,SEffectInfo * > uLang::AllEffectInfos()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592447)

<a id="sym-1594068"></a>

## uLang::GetEffectInfo

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 41 · prototype

```
SEffectInfo uLang::GetEffectInfo(EEffect Effect)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592448)

<a id="sym-1594069"></a>

## uLang::SEffectSet::SEffectSet

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 47 · function

```
uLang::SEffectSet::SEffectSet()
```

Границы Ctags · строки 47–52

```
52 Пустое тело функции.
```

<a id="sym-1594070"></a>

## uLang::SEffectSet::SEffectSet

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 53 · function

```
uLang::SEffectSet::SEffectSet(EEffect SingleEffect)
```

Границы Ctags · строки 53–58

```
58 Пустое тело функции.
```

<a id="sym-1594071"></a>

## uLang::operator ~

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 60 · function

```
SEffectSet uLang::operator ~(const SEffectSet Operand)
```

AST с фрагментами · строки 60–67

```
62 Объявляет — SEffectSet Result;
63 Операция — #define VISIT_EFFECT(Name) Result._##Name = !Operand._##Name;
64 Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
65 Операция — #undef VISIT_EFFECT
66 Возвращает Result
```

<a id="sym-1594072"></a>

## uLang::SEffectSet::operator |=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 69 · function

```
SEffectSet & uLang::SEffectSet::operator |=(SEffectSet Rhs)
```

Границы Ctags с фрагментами · строки 69–75

```
71 Операция — #define VISIT_EFFECT(Name) _##Name = _##Name || Rhs._##Name;
72 Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
73 Операция — #undef VISIT_EFFECT
74 Возвращает *this
```

<a id="sym-1594073"></a>

## uLang::operator |

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 76 · function

```
SEffectSet uLang::operator |(const SEffectSet Lhs,const SEffectSet Rhs)
```

AST с фрагментами · строки 76–83

```
78 Объявляет — SEffectSet Result;
79 Операция — #define VISIT_EFFECT(Name) Result._##Name = Lhs._##Name || Rhs._##Name;
80 Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
81 Операция — #undef VISIT_EFFECT
82 Возвращает Result
```

<a id="sym-1594074"></a>

## uLang::SEffectSet::operator &=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 85 · function

```
SEffectSet & uLang::SEffectSet::operator &=(SEffectSet Rhs)
```

Границы Ctags с фрагментами · строки 85–91

```
87 Операция — #define VISIT_EFFECT(Name) _##Name = _##Name && Rhs._##Name;
88 Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
89 Операция — #undef VISIT_EFFECT
90 Возвращает *this
```

<a id="sym-1594075"></a>

## uLang::operator &

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 92 · function

```
SEffectSet uLang::operator &(const SEffectSet Lhs,const SEffectSet Rhs)
```

AST с фрагментами · строки 92–99

```
94 Объявляет — SEffectSet Result;
95 Операция — #define VISIT_EFFECT(Name) Result._##Name = Lhs._##Name && Rhs._##Name;
96 Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
97 Операция — #undef VISIT_EFFECT
98 Возвращает Result
```

<a id="sym-1594076"></a>

## uLang::SEffectSet::operator ^=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 101 · function

```
SEffectSet & uLang::SEffectSet::operator ^=(SEffectSet Rhs)
```

Границы Ctags с фрагментами · строки 101–107

```
103 Операция — #define VISIT_EFFECT(Name) _##Name = (!_##Name && Rhs._##Name) || (_##Name && !Rhs._##Name);
104 Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
105 Операция — #undef VISIT_EFFECT
106 Возвращает *this
```

<a id="sym-1594077"></a>

## uLang::operator ^

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 108 · function

```
SEffectSet uLang::operator ^(const SEffectSet Lhs,const SEffectSet Rhs)
```

AST с фрагментами · строки 108–115

```
110 Объявляет — SEffectSet Result;
111 Операция — #define VISIT_EFFECT(Name) Result._##Name = (!Lhs._##Name && Rhs._##Name) || (Lhs._##Name && !Rhs._##Name);
112 Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
113 Операция — #undef VISIT_EFFECT
114 Возвращает Result
```

<a id="sym-1594078"></a>

## uLang::SEffectSet::operator []

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 117 · function

```
bool uLang::SEffectSet::operator [](EEffect Effect) const
```

Возвращает результат Get с аргументами Effect. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает Get(Effect)
```

<a id="sym-1594079"></a>

## uLang::SEffectSet::HasAny

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 122 · function

```
bool uLang::SEffectSet::HasAny(SEffectSet Rhs) const
```

AST с фрагментами · строки 122–129

```
124 Объявляет — bool Result = false;
125 Операция — #define VISIT_EFFECT(Name) Result = Result || (_##Name && Rhs._##Name);
126 Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
127 Операция — #undef VISIT_EFFECT
128 Возвращает Result
```

<a id="sym-1594080"></a>

## uLang::SEffectSet::HasAll

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 131 · function

```
bool uLang::SEffectSet::HasAll(SEffectSet Rhs) const
```

AST с фрагментами · строки 131–138

```
133 Объявляет — bool Result = true;
134 Операция — #define VISIT_EFFECT(Name) Result = Result && (!Rhs._##Name || _##Name);
135 Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
136 Операция — #undef VISIT_EFFECT
137 Возвращает Result
```

<a id="sym-1594081"></a>

## uLang::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 140 · function

```
bool uLang::operator ==(const SEffectSet Lhs,const SEffectSet Rhs)
```

AST с фрагментами · строки 140–147

```
142 Объявляет — bool Result = true;
143 Операция — #define VISIT_EFFECT(Name) Result = Result && (Lhs._##Name == Rhs._##Name);
144 Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
145 Операция — #undef VISIT_EFFECT
146 Возвращает Result
```

<a id="sym-1594082"></a>

## uLang::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 149 · function

```
bool uLang::operator !=(const SEffectSet Lhs,const SEffectSet Rhs)
```

AST с фрагментами · строки 149–156

```
151 Объявляет — bool Result = false;
152 Операция — #define VISIT_EFFECT(Name) Result = Result || (Lhs._##Name != Rhs._##Name);
153 Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
154 Операция — #undef VISIT_EFFECT
155 Возвращает Result
```

<a id="sym-1594083"></a>

## uLang::SEffectSet::With

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 158 · function

```
SEffectSet uLang::SEffectSet::With(EEffect SingleEffect,bool bEnable=true) const
```

AST · строки 158–163

```
160 Объявляет — SEffectSet Result = *this;
161 Вызывает Result.Set(SingleEffect, bEnable)
162 Возвращает Result
```

<a id="sym-1594084"></a>

## uLang::SEffectSet::Num

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 166 · function

```
int32_t uLang::SEffectSet::Num() const
```

AST с фрагментами · строки 166–173

```
168 Возвращает 0
169 Операция — #define VISIT_EFFECT(Name) + (_##Name ? 1 : 0)
170 Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
171 Операция — #undef VISIT_EFFECT
172 Операция — ;
```

<a id="sym-1594085"></a>

## uLang::SEffectSet::VERSE_ENUM_EFFECTS

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 177 · function

```
uLang::SEffectSet::VERSE_ENUM_EFFECTS(VISIT_EFFECT)
```

Границы Ctags с фрагментами · строки 177–189

```
182 Выбор ветви — switch (Effect)
184   Операция — #define VISIT_EFFECT(Name) case EEffect::Name: return _##Name;
185   Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
186   Операция — #undef VISIT_EFFECT
187   Ветка default
187     Вызывает ULANG_UNREACHABLE()
188 Операция — ;
```

<a id="sym-1594086"></a>

## uLang::SEffectSet::Set

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 191 · function

```
void uLang::SEffectSet::Set(EEffect Effect,bool Enable)
```

AST с фрагментами · строки 191–200

```
193 Выбор ветви — switch(Effect)
195   Операция — #define VISIT_EFFECT(Name) case EEffect::Name: _##Name = Enable; break;
196   Вызывает VERSE_ENUM_EFFECTS(VISIT_EFFECT)
197   Операция — #undef VISIT_EFFECT
198   Ветка default
198     Вызывает ULANG_UNREACHABLE()
199 Операция — ;
```

<a id="sym-1594087"></a>

## uLang::operator |

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 203 · function

```
SEffectSet uLang::operator |(const EEffect Lhs,const EEffect Rhs)
```

AST · строки 203–206

```
205 Возвращает SEffectSet(Lhs) | SEffectSet(Rhs)
```

<a id="sym-1594088"></a>

## uLang::GetTypeHash

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Effects.h, строка 208 · function

```
uint32_t uLang::GetTypeHash(const SEffectSet & Effects)
```

AST · строки 208–218

```
210 Операция — static_assert(EEffectNum <= sizeof(uint32_t) * 8);
212 Объявляет — uint32_t Hash{};
213 Объявляет — uint32_t I{};
214 Операция — #define VISIT(Name) if (Effects[EEffect::Name]) { Hash |= (1 << I); } ++I;
215 Вызывает VERSE_ENUM_EFFECTS(VISIT)
216 Операция — #undef VISIT
217 Возвращает Hash
```

<a id="sym-1594089"></a>

## uLang::GetAstNodeTypeInfo

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 202 · prototype

```
SAstNodeTypeInfo uLang::GetAstNodeTypeInfo(uLang::EAstNodeType Type)
```

Комментарий исходника

```
Returns the name of an AST node type.
```

<a id="sym-1594090"></a>

## uLang::InvokeTimeAsCString

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 214 · function

```
const char * uLang::InvokeTimeAsCString(EInvokeTime InvokeTime)
```

AST · строки 214–223

```
216 Выбор ветви — switch(InvokeTime)
218   Ветка EInvokeTime::Immediate
218     Возвращает "Immediate"
219   Ветка EInvokeTime::Async
219     Возвращает "Async"
220   Ветка EInvokeTime::Any_
220     Возвращает "Any_"
221   Ветка default
221     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1594091"></a>

## uLang::SAstVisitor::VisitImmediate

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 232 · function

```
void uLang::SAstVisitor::VisitImmediate(const char * FieldName,CUTF8StringView Value)
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-1594092"></a>

## uLang::SAstVisitor::VisitImmediate

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 233 · function

```
void uLang::SAstVisitor::VisitImmediate(const char * FieldName,int64_t Value)
```

AST · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-1594093"></a>

## uLang::SAstVisitor::VisitImmediate

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 234 · function

```
void uLang::SAstVisitor::VisitImmediate(const char * FieldName,double Value)
```

AST · строки 234–234

```
234 Пустое тело функции.
```

<a id="sym-1594094"></a>

## uLang::SAstVisitor::VisitImmediate

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 235 · function

```
void uLang::SAstVisitor::VisitImmediate(const char * FieldName,bool Value)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-1594095"></a>

## uLang::SAstVisitor::VisitImmediate

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 236 · function

```
void uLang::SAstVisitor::VisitImmediate(const char * FieldName,const CTypeBase * Type)
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-1594096"></a>

## uLang::SAstVisitor::VisitImmediate

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 237 · function

```
void uLang::SAstVisitor::VisitImmediate(const char * FieldName,const CDefinition & Definition)
```

AST · строки 237–237

```
237 Пустое тело функции.
```

<a id="sym-1594097"></a>

## uLang::SAstVisitor::VisitImmediate

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 238 · function

```
void uLang::SAstVisitor::VisitImmediate(const char * FieldName,const Verse::Vst::Node & VstNode)
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-1594098"></a>

## uLang::SAstVisitor::VisitImmediate

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 240 · function

```
void uLang::SAstVisitor::VisitImmediate(const char * FieldName,const char * CString)
```

AST · строки 240–240

```
240 Вызывает VisitImmediate(FieldName, CUTF8StringView(CString))
```

<a id="sym-1594099"></a>

## uLang::SAstVisitor::Visit

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 242 · prototype

```
void uLang::SAstVisitor::Visit(const char * FieldName,CAstNode & AstNode)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1594100"></a>

## uLang::SAstVisitor::BeginArray

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 243 · function

```
void uLang::SAstVisitor::BeginArray(const char * FieldName,intptr_t Num)
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-1594101"></a>

## uLang::SAstVisitor::VisitElement

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 244 · prototype

```
void uLang::SAstVisitor::VisitElement(CAstNode & AstNode)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1594102"></a>

## uLang::SAstVisitor::EndArray

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 245 · function

```
void uLang::SAstVisitor::EndArray()
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-1594103"></a>

## uLang::SAstVisitor::Visit

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 248 · function

```
void uLang::SAstVisitor::Visit(const char * FieldName,const TSPtrG<NodeType,bAllowNull,AllocatorType,AllocatorArgTypes...> & NodePointer)
```

AST · строки 248–254

```
250 Если (!bAllowNull || NodePointer.IsValid())
252   Вызывает Visit(FieldName, *NodePointer)
```

<a id="sym-1594104"></a>

## uLang::SAstVisitor::VisitElement

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 257 · function

```
void uLang::SAstVisitor::VisitElement(const TSPtrG<NodeType,bAllowNull,AllocatorType,AllocatorArgTypes...> & NodePointer)
```

AST · строки 257–263

```
259 Если (!bAllowNull || NodePointer.IsValid())
261   Вызывает VisitElement(*NodePointer)
```

<a id="sym-1594105"></a>

## uLang::SAstVisitor::VisitArray

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 266 · function

```
void uLang::SAstVisitor::VisitArray(const char * FieldName,const TArrayG<TSPtrG<NodeType,bAllowNull,NodeAllocatorType>,ElementAllocatorType,ElementAllocatorArgTypes...> & Array)
```

AST · строки 266–277

```
268 Вызывает BeginArray(FieldName, Array.Num())
269 Перебор — for (const TSPtrG<NodeType, bAllowNull, NodeAllocatorType>& Element : Array)
271   Если (!bAllowNull || Element.IsValid())
273     Вызывает VisitElement(*Element)
276 Вызывает EndArray()
```

<a id="sym-1594106"></a>

## uLang::SAstVisitor::VisitArray

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 280 · function

```
void uLang::SAstVisitor::VisitArray(const char * FieldName,const TSPtrArrayG<NodeType,bAllowNull,ElementAllocatorType,RawAllocatorArgTypes...> & Array)
```

AST · строки 280–291

```
282 Вызывает BeginArray(FieldName, Array.Num())
283 Перебор — for (NodeType* Node : Array)
285   Если (!bAllowNull || Node)
287     Вызывает VisitElement(*Node)
290 Вызывает EndArray()
```

<a id="sym-1594107"></a>

## uLang::CAstNode::CAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 305 · function

```
uLang::CAstNode::CAstNode(EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 305–305

```
305 Инициализирует — : _VstMappingType(VstMappingType)
305 Пустое тело функции.
```

<a id="sym-1594108"></a>

## uLang::CAstNode::~CAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 307 · prototype

```
UE_API uLang::CAstNode::~CAstNode()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592450)

<a id="sym-1594109"></a>

## uLang::CAstNode::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 309 · prototype

```
EAstNodeType uLang::CAstNode::GetNodeType() const
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1594110"></a>

## uLang::CAstNode::AsExpression

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 310 · function

```
const CExpressionBase * uLang::CAstNode::AsExpression() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 310–310

```
310 Возвращает nullptr
```

<a id="sym-1594111"></a>

## uLang::CAstNode::AsExpression

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 311 · function

```
CExpressionBase * uLang::CAstNode::AsExpression()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 311–311

```
311 Возвращает nullptr
```

<a id="sym-1594112"></a>

## uLang::CAstNode::MayHaveAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 312 · function

```
bool uLang::CAstNode::MayHaveAttributes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 312–312

```
312 Возвращает true
```

<a id="sym-1594113"></a>

## uLang::CAstNode::AsIdentifierBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 313 · function

```
const CExprIdentifierBase * uLang::CAstNode::AsIdentifierBase() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 313–313

```
313 Возвращает nullptr
```

<a id="sym-1594114"></a>

## uLang::CAstNode::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 318 · function

```
void uLang::CAstNode::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 318–333

```
320 Объявляет — const char* VstMappingTypeString;
321 Выбор ветви — switch(_VstMappingType)
323   Ветка EVstMappingType::Ast
323     Записывает в VstMappingTypeString значение "Ast"
323     Выходит из ближайшего цикла или switch — break;
324   Ветка EVstMappingType::AstNonReciprocal
324     Записывает в VstMappingTypeString значение "AstNonReciprocal"
324     Выходит из ближайшего цикла или switch — break;
325   Ветка EVstMappingType::Ir
325     Записывает в VstMappingTypeString значение "Ir"
325     Выходит из ближайшего цикла или switch — break;
326   Ветка default
326     Вызывает ULANG_UNREACHABLE()
327 Операция — ;
328 Вызывает Visitor.VisitImmediate("VstMappingType", VstMappingTypeString)
329 Если (_MappedVstNode)
331   Вызывает Visitor.VisitImmediate("MappedVstNode", *_MappedVstNode)
```

<a id="sym-1594115"></a>

## uLang::CAstNode::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 338 · function

```
void uLang::CAstNode::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 338–338

```
338 Пустое тело функции.
```

<a id="sym-1594116"></a>

## uLang::CAstNode::VisitChildrenLambda

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 346 · prototype

```
void uLang::CAstNode::VisitChildrenLambda(FunctionType && Function) const
```

[Разбор связанной реализации](symbols-1595.md#sym-1594859)

Комментарий исходника

```
Wrapper for VisitChildren that takes a lambda that is called for each child.
The signature for the lambda should be (const SAstVisitor& RecurseVisitor, CAstNode&)
You can use RecurseVisitor to recursively call VisitChildren with the same lambda.
```

<a id="sym-1594117"></a>

## uLang::CAstNode::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 350 · prototype

```
CUTF8String uLang::CAstNode::GetErrorDesc() const
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1594118"></a>

## uLang::CAstNode::GetMappedVstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 354 · function

```
const Verse::Vst::Node * uLang::CAstNode::GetMappedVstNode() const
```

AST · строки 354–354

```
354 Возвращает _MappedVstNode
```

<a id="sym-1594119"></a>

## uLang::CAstNode::SetNonReciprocalMappedVstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 356 · function

```
void uLang::CAstNode::SetNonReciprocalMappedVstNode(const Verse::Vst::Node * VstNode)
```

AST · строки 356–360

```
358 Записывает в _VstMappingType значение EVstMappingType::AstNonReciprocal
359 Записывает в _MappedVstNode значение VstNode
```

<a id="sym-1594120"></a>

## uLang::CAstNode::SetIrMappedVstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 362 · function

```
void uLang::CAstNode::SetIrMappedVstNode(const Verse::Vst::Node * VstNode)
```

AST · строки 362–366

```
364 Записывает в _VstMappingType значение EVstMappingType::Ir
365 Записывает в _MappedVstNode значение VstNode
```

<a id="sym-1594121"></a>

## uLang::CAstNode::IsIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 370 · function

```
bool uLang::CAstNode::IsIrNode() const
```

Результат определяет оператор == для левого операнда _VstMappingType и правого операнда EVstMappingType::Ir.

AST · строки 370–373

```
372 Возвращает _VstMappingType == EVstMappingType::Ir
```

<a id="sym-1594122"></a>

## uLang::CAstNode::IsVstMappingReciprocal

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 375 · function

```
bool uLang::CAstNode::IsVstMappingReciprocal() const
```

Результат определяет оператор == для левого операнда _VstMappingType и правого операнда EVstMappingType::Ast.

AST · строки 375–378

```
377 Возвращает _VstMappingType == EVstMappingType::Ast
```

<a id="sym-1594123"></a>

## uLang::CExpressionBase::CExpressionBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 396 · function

```
uLang::CExpressionBase::CExpressionBase(EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 396–396

```
396 Инициализирует — : CAstNode(VstMappingType)
396 Пустое тело функции.
```

<a id="sym-1594124"></a>

## uLang::CExpressionBase::CExpressionBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 397 · function

```
uLang::CExpressionBase::CExpressionBase(const CTypeBase * InResultType)
```

AST · строки 397–399

```
398 Инициализирует — : _Report(SAnalysisResult{InResultType})
399 Пустое тело функции.
```

<a id="sym-1594125"></a>

## uLang::CExpressionBase::AsExpression

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 401 · function

```
const CExpressionBase * uLang::CExpressionBase::AsExpression() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 401–401

```
401 Возвращает this
```

<a id="sym-1594126"></a>

## uLang::CExpressionBase::AsExpression

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 402 · function

```
CExpressionBase * uLang::CExpressionBase::AsExpression()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 402–402

```
402 Возвращает this
```

<a id="sym-1594127"></a>

## uLang::CExpressionBase::MayHaveAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 403 · function

```
bool uLang::CExpressionBase::MayHaveAttributes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 403–403

```
403 Возвращает false
```

<a id="sym-1594128"></a>

## uLang::CExpressionBase::CanBePathSegment

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 408 · function

```
bool uLang::CExpressionBase::CanBePathSegment(const TMacroSymbols & MacroSymbols) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 408–408

```
408 Возвращает false
```

<a id="sym-1594129"></a>

## uLang::CExpressionBase::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 409 · function

```
void uLang::CExpressionBase::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 409–416

```
411 Вызывает CAstNode::VisitImmediates(Visitor)
412 Если (_Report.IsSet())
414   Вызывает Visitor.VisitImmediate("ResultType", _Report->ResultType)
```

<a id="sym-1594130"></a>

## uLang::CExpressionBase::DetermineInvokeTime

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 423 · function

```
EInvokeTime uLang::CExpressionBase::DetermineInvokeTime(const CSemanticProgram & Program) const
```

AST · строки 423–423

```
423 Возвращает (FindFirstAsyncSubExpr(Program) == nullptr) ? EInvokeTime::Immediate : EInvokeTime::Async
```

<a id="sym-1594131"></a>

## uLang::CExpressionBase::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 426 · function

```
const CExpressionBase * uLang::CExpressionBase::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 426–426

```
426 Возвращает nullptr
```

<a id="sym-1594132"></a>

## uLang::CExpressionBase::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 429 · function

```
bool uLang::CExpressionBase::CanFail(const CAstPackage * Package) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 429–429

```
429 Возвращает false
```

<a id="sym-1594133"></a>

## uLang::CExpressionBase::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 433 · prototype

```
UE_API const CTypeBase * uLang::CExpressionBase::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592451)

Комментарий исходника

```
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
Type methods
```

<a id="sym-1594134"></a>

## uLang::CExpressionBase::SetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 434 · prototype

```
UE_API void uLang::CExpressionBase::SetResultType(const CTypeBase * InResultType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592452)

<a id="sym-1594135"></a>

## uLang::CExpressionBase::RefineResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 435 · prototype

```
UE_API void uLang::CExpressionBase::RefineResultType(const CTypeBase * RefinedResultType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592453)

<a id="sym-1594136"></a>

## uLang::CExpressionBase::IsAnalyzed

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 437 · function

```
bool uLang::CExpressionBase::IsAnalyzed() const
```

Возвращает результат _Report.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–437

```
437 Возвращает _Report.IsSet()
```

<a id="sym-1594137"></a>

## uLang::CExpressionBase::IrGetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 439 · function

```
const CTypeBase * uLang::CExpressionBase::IrGetResultType() const
```

Выбирает возвращаемое выражение по условию _Report. При истинном условии вычисляется _Report->ResultType, при ложном — nullptr.

AST · строки 439–439

```
439 Возвращает _Report ? _Report->ResultType : nullptr
```

<a id="sym-1594138"></a>

## uLang::CExpressionBase::IrSetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 440 · function

```
void uLang::CExpressionBase::IrSetResultType(const CTypeBase * TypeBase)
```

AST · строки 440–450

```
442 Если (TypeBase)
444   Записывает в _Report значение SAnalysisResult{ TypeBase }
446 Иначе
448   Вызывает _Report.Reset()
```

<a id="sym-1594139"></a>

## uLang::CExpressionBase::SAnalysisResult::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 467 · function

```
bool uLang::CExpressionBase::SAnalysisResult::operator ==(const SAnalysisResult & Other) const
```

Результат определяет оператор == для левого операнда ResultType и правого операнда Other.ResultType.

AST · строки 467–467

```
467 Возвращает ResultType == Other.ResultType
```

<a id="sym-1594140"></a>

## uLang::CExprCompoundBase::CExprCompoundBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 486 · function

```
uLang::CExprCompoundBase::CExprCompoundBase(int32_t ReserveSubExprNum,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 486–490

```
487 Инициализирует — : CExpressionBase(VstMappingType)
489 Вызывает _SubExprs.Reserve(ReserveSubExprNum)
```

<a id="sym-1594141"></a>

## uLang::CExprCompoundBase::CExprCompoundBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 492 · function

```
uLang::CExprCompoundBase::CExprCompoundBase(TArray<TSRef<CExpressionBase>> && SubExprs,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 492–495

```
493 Инициализирует — : CExpressionBase(VstMappingType) , _SubExprs(Move(SubExprs))
495 Пустое тело функции.
```

<a id="sym-1594142"></a>

## uLang::CExprCompoundBase::CExprCompoundBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 497 · function

```
uLang::CExprCompoundBase::CExprCompoundBase(TSRef<CExpressionBase> && SubExpr1,TSRef<CExpressionBase> && SubExpr2)
```

AST · строки 497–502

```
498 Инициализирует — : CExprCompoundBase(2)
500 Вызывает AppendSubExpr(Move(SubExpr1))
501 Вызывает AppendSubExpr(Move(SubExpr2))
```

<a id="sym-1594143"></a>

## uLang::CExprCompoundBase::CExprCompoundBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 504 · prototype

```
uLang::CExprCompoundBase::CExprCompoundBase()
```

Явное объявление · строки 504–504

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1594144"></a>

## uLang::CExprCompoundBase::IsEmpty

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 506 · function

```
bool uLang::CExprCompoundBase::IsEmpty() const
```

Возвращает результат _SubExprs.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–506

```
506 Возвращает _SubExprs.IsEmpty()
```

<a id="sym-1594145"></a>

## uLang::CExprCompoundBase::SubExprNum

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 507 · function

```
int32_t uLang::CExprCompoundBase::SubExprNum() const
```

Возвращает результат _SubExprs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–507

```
507 Возвращает _SubExprs.Num()
```

<a id="sym-1594146"></a>

## uLang::CExprCompoundBase::GetLastSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 508 · function

```
const uLang::CExpressionBase * uLang::CExprCompoundBase::GetLastSubExpr() const
```

Возвращает результат _SubExprs.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–508

```
508 Возвращает _SubExprs.Last()
```

<a id="sym-1594147"></a>

## uLang::CExprCompoundBase::GetSubExprs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 509 · function

```
const TArray<TSRef<CExpressionBase>> & uLang::CExprCompoundBase::GetSubExprs() const
```

Границы Ctags · строки 509–509

```
509 Возвращает _SubExprs
```

<a id="sym-1594148"></a>

## uLang::CExprCompoundBase::GetSubExprs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 510 · function

```
TArray<TSRef<CExpressionBase>> & uLang::CExprCompoundBase::GetSubExprs()
```

Границы Ctags · строки 510–510

```
510 Возвращает _SubExprs
```

<a id="sym-1594149"></a>

## uLang::CExprCompoundBase::TakeSubExprs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 511 · function

```
TArray<TSRef<CExpressionBase>> && uLang::CExprCompoundBase::TakeSubExprs()
```

Возвращает результат Move с аргументами _SubExprs. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 511–511

```
511 Возвращает Move(_SubExprs)
```

<a id="sym-1594150"></a>

## uLang::CExprCompoundBase::AppendSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 512 · function

```
void uLang::CExprCompoundBase::AppendSubExpr(TSRef<CExpressionBase> SubExpr)
```

AST · строки 512–512

```
512 Вызывает _SubExprs.Add(Move(SubExpr))
```

<a id="sym-1594151"></a>

## uLang::CExprCompoundBase::PrependSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 513 · function

```
void uLang::CExprCompoundBase::PrependSubExpr(TSRef<CExpressionBase> SubExpr)
```

AST · строки 513–513

```
513 Вызывает _SubExprs.Insert(Move(SubExpr), 0)
```

<a id="sym-1594152"></a>

## uLang::CExprCompoundBase::SetSubExprs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 514 · function

```
void uLang::CExprCompoundBase::SetSubExprs(TArray<TSRef<CExpressionBase>> && AnalyzedExprs)
```

AST · строки 514–514

```
514 Записывает в _SubExprs значение Move(AnalyzedExprs)
```

<a id="sym-1594153"></a>

## uLang::CExprCompoundBase::ReplaceSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 515 · function

```
void uLang::CExprCompoundBase::ReplaceSubExpr(TSRef<CExpressionBase> SubExpr,int32_t Index)
```

AST · строки 515–519

```
517 Вызывает ULANG_ASSERTF(Index >= 0 && Index < _SubExprs.Num(), "Replacing invalid subexpression index")
518 Записывает в _SubExprs[Index] значение Move(SubExpr)
```

<a id="sym-1594154"></a>

## uLang::CExprCompoundBase::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 521 · prototype

```
UE_API bool uLang::CExprCompoundBase::CanFail(const CAstPackage * Package) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592454)

<a id="sym-1594155"></a>

## uLang::CExprCompoundBase::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 522 · prototype

```
UE_API const CExpressionBase * uLang::CExprCompoundBase::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592455)

<a id="sym-1594156"></a>

## uLang::CExprCompoundBase::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 523 · function

```
void uLang::CExprCompoundBase::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.VisitArray с аргументами "SubExprs", _SubExprs. Сам вызов записан как отдельная инструкция.

AST · строки 523–523

```
523 Вызывает Visitor.VisitArray("SubExprs", _SubExprs)
```

<a id="sym-1594157"></a>

## uLang::CExprBinaryOp::Lhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 545 · function

```
const TSPtr<CExpressionBase> & uLang::CExprBinaryOp::Lhs() const
```

Границы Ctags · строки 545–545

```
545 Возвращает _Lhs
```

<a id="sym-1594158"></a>

## uLang::CExprBinaryOp::Rhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 546 · function

```
const TSPtr<CExpressionBase> & uLang::CExprBinaryOp::Rhs() const
```

Границы Ctags · строки 546–546

```
546 Возвращает _Rhs
```

<a id="sym-1594159"></a>

## uLang::CExprBinaryOp::TakeRhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 547 · function

```
TSPtr<CExpressionBase> && uLang::CExprBinaryOp::TakeRhs()
```

Возвращает результат Move с аргументами _Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 547–547

```
547 Возвращает Move(_Rhs)
```

<a id="sym-1594160"></a>

## uLang::CExprBinaryOp::SetLhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 548 · function

```
void uLang::CExprBinaryOp::SetLhs(TSPtr<CExpressionBase> && NewLhs)
```

AST · строки 548–548

```
548 Записывает в _Lhs значение Move(NewLhs)
```

<a id="sym-1594161"></a>

## uLang::CExprBinaryOp::SetRhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 549 · function

```
void uLang::CExprBinaryOp::SetRhs(TSPtr<CExpressionBase> && NewRhs)
```

AST · строки 549–549

```
549 Записывает в _Rhs значение Move(NewRhs)
```

<a id="sym-1594162"></a>

## uLang::CExprBinaryOp::CExprBinaryOp

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 551 · function

```
uLang::CExprBinaryOp::CExprBinaryOp(TSPtr<CExpressionBase> && Lhs,TSPtr<CExpressionBase> && Rhs)
```

AST · строки 551–551

```
551 Инициализирует — : _Lhs(Move(Lhs)), _Rhs(Move(Rhs))
551 Пустое тело функции.
```

<a id="sym-1594163"></a>

## uLang::CExprBinaryOp::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 553 · function

```
const CExpressionBase * uLang::CExprBinaryOp::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

AST · строки 553–553

```
553 Объявляет — const CExpressionBase* AsyncExpr = _Lhs->FindFirstAsyncSubExpr(Program);
553 Возвращает AsyncExpr ? AsyncExpr : _Rhs->FindFirstAsyncSubExpr(Program)
```

<a id="sym-1594164"></a>

## uLang::CExprBinaryOp::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 554 · function

```
void uLang::CExprBinaryOp::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 554–554

```
554 Вызывает Visitor.Visit("Lhs", _Lhs)
554 Вызывает Visitor.Visit("Rhs", _Rhs)
```

<a id="sym-1594165"></a>

## uLang::CNoop::CNoop

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 563 · prototype

```
UE_API uLang::CNoop::CNoop(const CSemanticProgram & Program)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592456)

<a id="sym-1594166"></a>

## uLang::CNoop::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 565 · function

```
EAstNodeType uLang::CNoop::GetNodeType() const
```

AST · строки 565–565

```
565 Возвращает EAstNodeType::Noop_
```

<a id="sym-1594167"></a>

## uLang::CNoop::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 566 · function

```
CUTF8String uLang::CNoop::GetErrorDesc() const
```

AST · строки 566–566

```
566 Возвращает "noop_{}"
```

<a id="sym-1594168"></a>

## uLang::CExprExternal::CExprExternal

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 581 · prototype

```
UE_API uLang::CExprExternal::CExprExternal(const CSemanticProgram & Program)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592457)

<a id="sym-1594169"></a>

## uLang::CExprExternal::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 583 · function

```
EAstNodeType uLang::CExprExternal::GetNodeType() const
```

AST · строки 583–583

```
583 Возвращает EAstNodeType::External
```

<a id="sym-1594170"></a>

## uLang::CExprExternal::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 584 · function

```
CUTF8String uLang::CExprExternal::GetErrorDesc() const
```

AST · строки 584–584

```
584 Возвращает "external{}"
```

<a id="sym-1594171"></a>

## uLang::CExprLogic::CExprLogic

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 597 · prototype

```
UE_API uLang::CExprLogic::CExprLogic(const CSemanticProgram & Program,bool Value)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592458)

<a id="sym-1594172"></a>

## uLang::CExprLogic::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 599 · function

```
EAstNodeType uLang::CExprLogic::GetNodeType() const
```

AST · строки 599–599

```
599 Возвращает EAstNodeType::Literal_Logic
```

<a id="sym-1594173"></a>

## uLang::CExprLogic::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 600 · function

```
CUTF8String uLang::CExprLogic::GetErrorDesc() const
```

AST · строки 600–600

```
600 Возвращает _Value ? "true" : "false"
```

<a id="sym-1594174"></a>

## uLang::CExprLogic::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 602 · function

```
void uLang::CExprLogic::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 602–602

```
602 Вызывает CExpressionBase::VisitImmediates(Visitor)
602 Вызывает Visitor.VisitImmediate("Value", _Value)
```

<a id="sym-1594175"></a>

## uLang::CExprNumber::CExprNumber

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 621 · function

```
uLang::CExprNumber::CExprNumber()
```

AST · строки 621–624

```
622 Инициализирует — : _IntValue(0) , _bIsFloat(false)
624 Пустое тело функции.
```

<a id="sym-1594176"></a>

## uLang::CExprNumber::CExprNumber

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 626 · prototype

```
UE_API uLang::CExprNumber::CExprNumber(CSemanticProgram &,Integer)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592459)

<a id="sym-1594177"></a>

## uLang::CExprNumber::CExprNumber

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 628 · prototype

```
UE_API uLang::CExprNumber::CExprNumber(CSemanticProgram &,Float)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592460)

<a id="sym-1594178"></a>

## uLang::CExprNumber::IsFloat

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 630 · function

```
bool uLang::CExprNumber::IsFloat() const
```

AST · строки 630–630

```
630 Возвращает _bIsFloat
```

<a id="sym-1594179"></a>

## uLang::CExprNumber::GetIntValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 631 · function

```
Integer uLang::CExprNumber::GetIntValue() const
```

AST · строки 631–631

```
631 Вызывает ULANG_ASSERTF(!_bIsFloat, "Float number being treated as integer.")
631 Возвращает _IntValue
```

<a id="sym-1594180"></a>

## uLang::CExprNumber::SetIntValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 632 · prototype

```
UE_API void uLang::CExprNumber::SetIntValue(CSemanticProgram &,Integer)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592461)

<a id="sym-1594181"></a>

## uLang::CExprNumber::GetFloatValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 633 · function

```
Float uLang::CExprNumber::GetFloatValue() const
```

AST · строки 633–633

```
633 Вызывает ULANG_ASSERTF( _bIsFloat, "Int number being treated as float")
633 Возвращает _FloatValue
```

<a id="sym-1594182"></a>

## uLang::CExprNumber::SetFloatValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 634 · prototype

```
UE_API void uLang::CExprNumber::SetFloatValue(CSemanticProgram &,Float)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592462)

<a id="sym-1594183"></a>

## uLang::CExprNumber::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 636 · function

```
EAstNodeType uLang::CExprNumber::GetNodeType() const
```

AST · строки 636–636

```
636 Возвращает EAstNodeType::Literal_Number
```

<a id="sym-1594184"></a>

## uLang::CExprNumber::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 637 · function

```
CUTF8String uLang::CExprNumber::GetErrorDesc() const
```

AST · строки 637–637

```
637 Возвращает _bIsFloat ? "float literal" : "integer literal"
```

<a id="sym-1594185"></a>

## uLang::CExprNumber::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 639 · function

```
void uLang::CExprNumber::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 639–650

```
641 Вызывает CExpressionBase::VisitImmediates(Visitor)
642 Если (_bIsFloat)
644   Вызывает Visitor.VisitImmediate("FloatValue", _FloatValue)
646 Иначе
648   Вызывает Visitor.VisitImmediate("IntValue", _IntValue)
```

<a id="sym-1594186"></a>

## uLang::CExprChar::CExprChar

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 669 · function

```
uLang::CExprChar::CExprChar(uint32_t CodePoint,EType Type)
```

AST · строки 669–677

```
670 Инициализирует — : _CodePoint(CodePoint) , _Type(Type)
673 Если (_Type == EType::UTF8CodeUnit)
675   Вызывает ULANG_ASSERTF(_CodePoint <= 0xFF, "utf8 code units must be <= 0xFF")
```

<a id="sym-1594187"></a>

## uLang::CExprChar::AsString

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 679 · function

```
CUTF8String uLang::CExprChar::AsString() const
```

AST · строки 679–696

```
681 Выбор ветви — switch (_Type)
683   Ветка CExprChar::EType::UTF8CodeUnit
685     Объявляет — const UTF8Char CodeUnit = {static_cast<UTF8Char>(_CodePoint)};
686     Возвращает CUTF8StringView(&CodeUnit, &CodeUnit + 1)
688   Ветка CExprChar::EType::UnicodeCodePoint
690     Объявляет — SUTF8CodePoint Utf8 = CUnicode::EncodeUTF8(_CodePoint);
691     Возвращает CUTF8StringView(Utf8.Units, Utf8.Units + Utf8.NumUnits)
693   Ветка default
694     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1594188"></a>

## uLang::CExprChar::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 698 · function

```
EAstNodeType uLang::CExprChar::GetNodeType() const
```

AST · строки 698–698

```
698 Возвращает EAstNodeType::Literal_Char
```

<a id="sym-1594189"></a>

## uLang::CExprChar::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 699 · function

```
CUTF8String uLang::CExprChar::GetErrorDesc() const
```

AST · строки 699–699

```
699 Возвращает "char literal"
```

<a id="sym-1594190"></a>

## uLang::CExprChar::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 701 · function

```
void uLang::CExprChar::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 701–701

```
701 Вызывает CExpressionBase::VisitImmediates(Visitor)
701 Вызывает Visitor.VisitImmediate("CodePoint", static_cast<int64_t>(_CodePoint))
```

<a id="sym-1594191"></a>

## uLang::CExprString::CExprString

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 716 · function

```
uLang::CExprString::CExprString(CUTF8String String)
```

AST · строки 716–717

```
717 Инициализирует — : _String(Move(String))
717 Пустое тело функции.
```

<a id="sym-1594192"></a>

## uLang::CExprString::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 719 · function

```
EAstNodeType uLang::CExprString::GetNodeType() const
```

AST · строки 719–719

```
719 Возвращает EAstNodeType::Literal_String
```

<a id="sym-1594193"></a>

## uLang::CExprString::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 720 · function

```
CUTF8String uLang::CExprString::GetErrorDesc() const
```

AST · строки 720–720

```
720 Возвращает "string literal"
```

<a id="sym-1594194"></a>

## uLang::CExprString::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 722 · function

```
void uLang::CExprString::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 722–722

```
722 Вызывает CExpressionBase::VisitImmediates(Visitor)
722 Вызывает Visitor.VisitImmediate("String", _String)
```

<a id="sym-1594195"></a>

## uLang::CExprPath::CExprPath

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 734 · function

```
uLang::CExprPath::CExprPath(CUTF8String Path)
```

AST · строки 734–735

```
735 Инициализирует — : _Path(Move(Path))
735 Пустое тело функции.
```

<a id="sym-1594196"></a>

## uLang::CExprPath::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 737 · function

```
EAstNodeType uLang::CExprPath::GetNodeType() const
```

AST · строки 737–737

```
737 Возвращает EAstNodeType::Literal_Path
```

<a id="sym-1594197"></a>

## uLang::CExprPath::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 738 · function

```
CUTF8String uLang::CExprPath::GetErrorDesc() const
```

AST · строки 738–738

```
738 Возвращает "path literal"
```

<a id="sym-1594198"></a>

## uLang::CExprPath::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 740 · function

```
void uLang::CExprPath::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 740–740

```
740 Вызывает CExpressionBase::VisitImmediates(Visitor)
740 Вызывает Visitor.VisitImmediate("Path", _Path)
```

<a id="sym-1594199"></a>

## uLang::CExprPathPlusSymbol::CExprPathPlusSymbol

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 751 · function

```
uLang::CExprPathPlusSymbol::CExprPathPlusSymbol(const CSymbol & Symbol)
```

AST · строки 751–752

```
752 Инициализирует — : _Symbol(Symbol)
752 Пустое тело функции.
```

<a id="sym-1594200"></a>

## uLang::CExprPathPlusSymbol::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 754 · function

```
EAstNodeType uLang::CExprPathPlusSymbol::GetNodeType() const
```

AST · строки 754–754

```
754 Возвращает EAstNodeType::PathPlusSymbol
```

<a id="sym-1594201"></a>

## uLang::CExprPathPlusSymbol::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 755 · function

```
CUTF8String uLang::CExprPathPlusSymbol::GetErrorDesc() const
```

AST · строки 755–755

```
755 Возвращает "path plus symbol"
```

<a id="sym-1594202"></a>

## uLang::CExprIdentifierBase::CExprIdentifierBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 765 · function

```
uLang::CExprIdentifierBase::CExprIdentifierBase(TSPtr<CExpressionBase> && Context=nullptr,TSPtr<CExpressionBase> && Qualifier=nullptr)
```

AST · строки 765–767

```
766 Инициализирует — : _Context(Move(Context)), _Qualifier(Move(Qualifier))
767 Пустое тело функции.
```

<a id="sym-1594203"></a>

## uLang::CExprIdentifierBase::Context

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 769 · function

```
const TSPtr<CExpressionBase> & uLang::CExprIdentifierBase::Context() const
```

Границы Ctags · строки 769–769

```
769 Возвращает _Context
```

<a id="sym-1594204"></a>

## uLang::CExprIdentifierBase::Qualifier

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 770 · function

```
const TSPtr<CExpressionBase> & uLang::CExprIdentifierBase::Qualifier() const
```

Границы Ctags · строки 770–770

```
770 Возвращает _Qualifier
```

<a id="sym-1594205"></a>

## uLang::CExprIdentifierBase::TakeContext

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 772 · function

```
TSPtr<CExpressionBase> && uLang::CExprIdentifierBase::TakeContext()
```

Возвращает результат Move с аргументами _Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 772–772

```
772 Возвращает Move(_Context)
```

<a id="sym-1594206"></a>

## uLang::CExprIdentifierBase::TakeQualifier

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 773 · function

```
TSPtr<CExpressionBase> && uLang::CExprIdentifierBase::TakeQualifier()
```

Возвращает результат Move с аргументами _Qualifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 773–773

```
773 Возвращает Move(_Qualifier)
```

<a id="sym-1594207"></a>

## uLang::CExprIdentifierBase::SetContext

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 775 · function

```
void uLang::CExprIdentifierBase::SetContext(TSPtr<CExpressionBase> Context)
```

AST · строки 775–778

```
777 Записывает в _Context значение Move(Context)
```

<a id="sym-1594208"></a>

## uLang::CExprIdentifierBase::SetQualifier

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 780 · function

```
void uLang::CExprIdentifierBase::SetQualifier(TSPtr<CExpressionBase> Qualifier)
```

AST · строки 780–783

```
782 Записывает в _Qualifier значение Move(Qualifier)
```

<a id="sym-1594209"></a>

## uLang::CExprIdentifierBase::MayHaveAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 786 · function

```
bool uLang::CExprIdentifierBase::MayHaveAttributes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 786–786

```
786 Возвращает true
```

<a id="sym-1594210"></a>

## uLang::CExprIdentifierBase::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 789 · function

```
bool uLang::CExprIdentifierBase::CanFail(const CAstPackage * Package) const
```

AST · строки 789–789

```
789 Возвращает _Context.IsValid() && _Context->CanFail(Package)
```

<a id="sym-1594211"></a>

## uLang::CExprIdentifierBase::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 790 · function

```
const CExpressionBase * uLang::CExprIdentifierBase::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

AST · строки 790–796

```
792 Объявляет — const CExpressionBase* AsyncExpr = nullptr;
793 Если (_Context)
793   Записывает в AsyncExpr значение _Context->FindFirstAsyncSubExpr(Program)
794 Если (!AsyncExpr && _Qualifier)
794   Записывает в AsyncExpr значение _Qualifier->FindFirstAsyncSubExpr(Program)
795 Возвращает AsyncExpr
```

<a id="sym-1594212"></a>

## uLang::CExprIdentifierBase::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 798 · function

```
void uLang::CExprIdentifierBase::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.Visit с аргументами "Context", _Context. Сам вызов записан как отдельная инструкция.

AST · строки 798–801

```
800 Вызывает Visitor.Visit("Context", _Context)
```

<a id="sym-1594213"></a>

## uLang::CExprIdentifierBase::IdentifierDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 804 · function

```
const CDefinition * uLang::CExprIdentifierBase::IdentifierDefinition() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 804–807

```
806 Возвращает nullptr
```

<a id="sym-1594214"></a>

## uLang::CExprIdentifierBase::AsIdentifierBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 810 · function

```
const CExprIdentifierBase * uLang::CExprIdentifierBase::AsIdentifierBase() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 810–810

```
810 Возвращает this
```

<a id="sym-1594215"></a>

## uLang::CExprEnumLiteral::CExprEnumLiteral

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 827 · function

```
uLang::CExprEnumLiteral::CExprEnumLiteral(const CEnumerator * Enumerator,TSPtr<CExpressionBase> && Context=nullptr,TSPtr<CExpressionBase> && Qualifier=nullptr)
```

AST · строки 827–830

```
828 Инициализирует — : CExprIdentifierBase(Move(Context), Move(Qualifier)) , _Enumerator(Enumerator)
830 Пустое тело функции.
```

<a id="sym-1594216"></a>

## uLang::CExprEnumLiteral::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 832 · function

```
EAstNodeType uLang::CExprEnumLiteral::GetNodeType() const
```

AST · строки 832–832

```
832 Возвращает EAstNodeType::Literal_Enum
```

<a id="sym-1594217"></a>

## uLang::CExprEnumLiteral::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 833 · function

```
CUTF8String uLang::CExprEnumLiteral::GetErrorDesc() const
```

AST · строки 833–833

```
833 Возвращает "enumerator"
```

<a id="sym-1594218"></a>

## uLang::CExprEnumLiteral::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 834 · prototype

```
UE_API const CTypeBase * uLang::CExprEnumLiteral::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592463)

<a id="sym-1594219"></a>

## uLang::CExprEnumLiteral::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 835 · prototype

```
UE_API void uLang::CExprEnumLiteral::VisitImmediates(SAstVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592464)

<a id="sym-1594220"></a>

## uLang::CExprEnumLiteral::IdentifierDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 836 · prototype

```
const CDefinition * uLang::CExprEnumLiteral::IdentifierDefinition() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592465)

<a id="sym-1594221"></a>

## uLang::CExprType::CExprType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 848 · function

```
uLang::CExprType::CExprType(TSRef<CExpressionBase> && AbstractValue,const CTypeType & TypeType)
```

AST · строки 848–852

```
849 Инициализирует — : _AbstractValue(Move(AbstractValue))
851 Вызывает SetResultType(&TypeType)
```

<a id="sym-1594222"></a>

## uLang::CExprType::GetTypeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 854 · function

```
const CTypeType * uLang::CExprType::GetTypeType() const
```

AST · строки 854–857

```
856 Возвращает static_cast<const CTypeType*>(_Report->ResultType)
```

<a id="sym-1594223"></a>

## uLang::CExprType::GetType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 859 · function

```
const CTypeBase * uLang::CExprType::GetType() const
```

AST · строки 859–863

```
861 Объявляет — const CTypeType* TypeType = GetTypeType();
862 Возвращает TypeType->PositiveType()
```

<a id="sym-1594224"></a>

## uLang::CExprType::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 865 · function

```
EAstNodeType uLang::CExprType::GetNodeType() const
```

AST · строки 865–865

```
865 Возвращает EAstNodeType::Literal_Type
```

<a id="sym-1594225"></a>

## uLang::CExprType::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 866 · function

```
CUTF8String uLang::CExprType::GetErrorDesc() const
```

AST · строки 866–866

```
866 Возвращает "type"
```

<a id="sym-1594226"></a>

## uLang::CExprType::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 867 · function

```
void uLang::CExprType::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.Visit с аргументами "AbstractValue", _AbstractValue. Сам вызов записан как отдельная инструкция.

AST · строки 867–867

```
867 Вызывает Visitor.Visit("AbstractValue", _AbstractValue)
```

<a id="sym-1594227"></a>

## uLang::CExprFunctionLiteral::CExprFunctionLiteral

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 877 · function

```
uLang::CExprFunctionLiteral::CExprFunctionLiteral(TSRef<CExpressionBase> && Domain,TSRef<CExpressionBase> && Range)
```

AST · строки 877–880

```
878 Инициализирует — : _Domain(Move(Domain)) , _Range(Move(Range))
880 Пустое тело функции.
```

<a id="sym-1594228"></a>

## uLang::CExprFunctionLiteral::Domain

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 882 · function

```
const TSRef<CExpressionBase> & uLang::CExprFunctionLiteral::Domain() const
```

Границы Ctags · строки 882–882

```
882 Возвращает _Domain
```

<a id="sym-1594229"></a>

## uLang::CExprFunctionLiteral::Range

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 883 · function

```
const TSRef<CExpressionBase> & uLang::CExprFunctionLiteral::Range() const
```

Границы Ctags · строки 883–883

```
883 Возвращает _Range
```

<a id="sym-1594230"></a>

## uLang::CExprFunctionLiteral::SetDomain

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 885 · function

```
void uLang::CExprFunctionLiteral::SetDomain(TSRef<CExpressionBase> && NewDomain)
```

AST · строки 885–885

```
885 Записывает в _Domain значение Move(NewDomain)
```

<a id="sym-1594231"></a>

## uLang::CExprFunctionLiteral::SetRange

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 886 · function

```
void uLang::CExprFunctionLiteral::SetRange(TSRef<CExpressionBase> && NewRange)
```

AST · строки 886–886

```
886 Записывает в _Range значение Move(NewRange)
```

<a id="sym-1594232"></a>

## uLang::CExprFunctionLiteral::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 888 · function

```
EAstNodeType uLang::CExprFunctionLiteral::GetNodeType() const
```

AST · строки 888–888

```
888 Возвращает EAstNodeType::Literal_Function
```

<a id="sym-1594233"></a>

## uLang::CExprFunctionLiteral::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 889 · function

```
CUTF8String uLang::CExprFunctionLiteral::GetErrorDesc() const
```

AST · строки 889–889

```
889 Возвращает "function literal"
```

<a id="sym-1594234"></a>

## uLang::CExprFunctionLiteral::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 890 · function

```
void uLang::CExprFunctionLiteral::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 890–890

```
890 Вызывает Visitor.Visit("Domain", _Domain)
890 Вызывает Visitor.Visit("Range", _Range)
```

<a id="sym-1594235"></a>

## uLang::CExprSelf::CExprSelf

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 903 · function

```
uLang::CExprSelf::CExprSelf(const CTypeBase * Type,TSPtr<CExpressionBase> && Qualifier=nullptr)
```

AST · строки 903–907

```
904 Инициализирует — : CExprIdentifierBase(nullptr, Move(Qualifier))
906 Вызывает SetResultType(Type)
```

<a id="sym-1594236"></a>

## uLang::CExprSelf::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 909 · function

```
EAstNodeType uLang::CExprSelf::GetNodeType() const
```

AST · строки 909–909

```
909 Возвращает EAstNodeType::Identifier_Self
```

<a id="sym-1594237"></a>

## uLang::CExprSelf::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 910 · function

```
CUTF8String uLang::CExprSelf::GetErrorDesc() const
```

AST · строки 910–910

```
910 Возвращает "'Self'"
```

<a id="sym-1594238"></a>

## uLang::CExprSelf::IdentifierDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 911 · function

```
const CDefinition * uLang::CExprSelf::IdentifierDefinition() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 911–915

```
914 Возвращает nullptr
```

<a id="sym-1594239"></a>

## uLang::CExprLocal::CExprLocal

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 922 · function

```
uLang::CExprLocal::CExprLocal(const CScope & Scope)
```

AST · строки 922–923

```
922 Инициализирует — : CExprIdentifierBase(), _Scope(Scope)
923 Пустое тело функции.
```

<a id="sym-1594240"></a>

## uLang::CExprLocal::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 925 · function

```
EAstNodeType uLang::CExprLocal::GetNodeType() const
```

AST · строки 925–928

```
927 Возвращает EAstNodeType::Identifier_Local
```

<a id="sym-1594241"></a>

## uLang::CExprLocal::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 930 · function

```
CUTF8String uLang::CExprLocal::GetErrorDesc() const
```

AST · строки 930–933

```
932 Возвращает "'(local:)'"
```

<a id="sym-1594242"></a>

## uLang::CExprLocal::GetScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 935 · function

```
const CScope & uLang::CExprLocal::GetScope() const
```

Границы Ctags · строки 935–938

```
937 Возвращает _Scope
```

<a id="sym-1594243"></a>

## uLang::CExprIdentifierBuiltInMacro::CExprIdentifierBuiltInMacro

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 953 · function

```
uLang::CExprIdentifierBuiltInMacro::CExprIdentifierBuiltInMacro(const CSymbol Symbol,const CTypeBase * Type)
```

AST · строки 953–958

```
954 Инициализирует — : CExprIdentifierBase(nullptr, nullptr) , _Symbol(Symbol)
957 Вызывает SetResultType(Type)
```

<a id="sym-1594244"></a>

## uLang::CExprIdentifierBuiltInMacro::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 960 · function

```
EAstNodeType uLang::CExprIdentifierBuiltInMacro::GetNodeType() const
```

AST · строки 960–960

```
960 Возвращает EAstNodeType::Identifier_BuiltInMacro
```

<a id="sym-1594245"></a>

## uLang::CExprIdentifierBuiltInMacro::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 961 · function

```
CUTF8String uLang::CExprIdentifierBuiltInMacro::GetErrorDesc() const
```

Возвращает результат _Symbol.AsStringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–961

```
961 Возвращает _Symbol.AsStringView()
```

<a id="sym-1594246"></a>

## uLang::CExprIdentifierBuiltInMacro::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 962 · function

```
void uLang::CExprIdentifierBuiltInMacro::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 962–962

```
962 Вызывает CExpressionBase::VisitImmediates(Visitor)
962 Вызывает Visitor.VisitImmediate("Symbol", _Symbol.AsStringView())
```

<a id="sym-1594247"></a>

## uLang::CExprIdentifierUnresolved::CExprIdentifierUnresolved

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 980 · function

```
uLang::CExprIdentifierUnresolved::CExprIdentifierUnresolved(const CSymbol & Symbol,TSPtr<CExpressionBase> && Context=nullptr,TSPtr<CExpressionBase> && Qualifier=nullptr,bool bAllowReservedOperators=false)
```

AST · строки 980–985

```
981 Инициализирует — : CExprIdentifierBase( Move(Context), Move(Qualifier)) , _Symbol(Symbol) , _bAllowUnrestrictedAccess(false) , _bAllowReservedOperators(bAllowReservedOperators)
985 Пустое тело функции.
```

<a id="sym-1594248"></a>

## uLang::CExprIdentifierUnresolved::GrantUnrestrictedAccess

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 989 · function

```
void uLang::CExprIdentifierUnresolved::GrantUnrestrictedAccess()
```

Выполняет присваивание _bAllowUnrestrictedAccess из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 989–989

```
989 Записывает в _bAllowUnrestrictedAccess значение true
```

<a id="sym-1594249"></a>

## uLang::CExprIdentifierUnresolved::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 991 · function

```
EAstNodeType uLang::CExprIdentifierUnresolved::GetNodeType() const
```

AST · строки 991–991

```
991 Возвращает EAstNodeType::Identifier_Unresolved
```

<a id="sym-1594250"></a>

## uLang::CExprIdentifierUnresolved::MayHaveAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 992 · function

```
bool uLang::CExprIdentifierUnresolved::MayHaveAttributes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 992–992

```
992 Возвращает true
```

<a id="sym-1594251"></a>

## uLang::CExprIdentifierUnresolved::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 993 · function

```
CUTF8String uLang::CExprIdentifierUnresolved::GetErrorDesc() const
```

Возвращает результат _Symbol.AsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 993–993

```
993 Возвращает _Symbol.AsString()
```

<a id="sym-1594252"></a>

## uLang::CExprIdentifierUnresolved::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 994 · function

```
void uLang::CExprIdentifierUnresolved::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 994–994

```
994 Вызывает CExpressionBase::VisitImmediates(Visitor)
994 Вызывает Visitor.VisitImmediate("Symbol", _Symbol.AsStringView())
```

<a id="sym-1594253"></a>

## uLang::CExprIdentifierClass::CExprIdentifierClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1005 · prototype

```
UE_API uLang::CExprIdentifierClass::CExprIdentifierClass(const CTypeType * Type,TSPtr<CExpressionBase> && Context=nullptr,TSPtr<CExpressionBase> && Qualifier=nullptr)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592468)

<a id="sym-1594254"></a>

## uLang::CExprIdentifierClass::GetTypeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1007 · prototype

```
UE_API const CTypeType * uLang::CExprIdentifierClass::GetTypeType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592469)

<a id="sym-1594255"></a>

## uLang::CExprIdentifierClass::GetClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1008 · prototype

```
UE_API const CClass * uLang::CExprIdentifierClass::GetClass(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592470)

<a id="sym-1594256"></a>

## uLang::CExprIdentifierClass::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1010 · function

```
EAstNodeType uLang::CExprIdentifierClass::GetNodeType() const
```

AST · строки 1010–1010

```
1010 Возвращает EAstNodeType::Identifier_Class
```

<a id="sym-1594257"></a>

## uLang::CExprIdentifierClass::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1011 · prototype

```
UE_API CUTF8String uLang::CExprIdentifierClass::GetErrorDesc() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592471)

<a id="sym-1594258"></a>

## uLang::CExprIdentifierModule::CExprIdentifierModule

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1021 · prototype

```
UE_API uLang::CExprIdentifierModule::CExprIdentifierModule(const CModule * Module,TSPtr<CExpressionBase> && Context=nullptr,TSPtr<CExpressionBase> && Qualifier=nullptr)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592472)

<a id="sym-1594259"></a>

## uLang::CExprIdentifierModule::GetModule

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1023 · prototype

```
UE_API CModule const * uLang::CExprIdentifierModule::GetModule(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592473)

<a id="sym-1594260"></a>

## uLang::CExprIdentifierModule::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1025 · function

```
EAstNodeType uLang::CExprIdentifierModule::GetNodeType() const
```

AST · строки 1025–1025

```
1025 Возвращает EAstNodeType::Identifier_Module
```

<a id="sym-1594261"></a>

## uLang::CExprIdentifierModule::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1026 · function

```
CUTF8String uLang::CExprIdentifierModule::GetErrorDesc() const
```

AST · строки 1026–1026

```
1026 Возвращает "module identifier"
```

<a id="sym-1594262"></a>

## uLang::CExprIdentifierModuleAlias::CExprIdentifierModuleAlias

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1038 · function

```
uLang::CExprIdentifierModuleAlias::CExprIdentifierModuleAlias(const CModuleAlias & ModuleAlias,TSPtr<CExpressionBase> && Context=nullptr,TSPtr<CExpressionBase> && Qualifier=nullptr)
```

AST · строки 1038–1041

```
1039 Инициализирует — : CExprIdentifierBase(Move(Context), Move(Qualifier)) , _ModuleAlias(ModuleAlias)
1041 Пустое тело функции.
```

<a id="sym-1594263"></a>

## uLang::CExprIdentifierModuleAlias::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1043 · function

```
EAstNodeType uLang::CExprIdentifierModuleAlias::GetNodeType() const
```

AST · строки 1043–1043

```
1043 Возвращает EAstNodeType::Identifier_ModuleAlias
```

<a id="sym-1594264"></a>

## uLang::CExprIdentifierModuleAlias::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1044 · function

```
CUTF8String uLang::CExprIdentifierModuleAlias::GetErrorDesc() const
```

AST · строки 1044–1044

```
1044 Возвращает "module alias identifier"
```

<a id="sym-1594265"></a>

## uLang::CExprEnumerationType::CExprEnumerationType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1055 · function

```
uLang::CExprEnumerationType::CExprEnumerationType(const CTypeType * TypeType,TSPtr<CExpressionBase> && Context=nullptr,TSPtr<CExpressionBase> && Qualifier=nullptr)
```

AST · строки 1055–1059

```
1056 Инициализирует — : CExprIdentifierBase(Move(Context), Move(Qualifier))
1058 Вызывает SetResultType(TypeType)
```

<a id="sym-1594266"></a>

## uLang::CExprEnumerationType::GetTypeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1061 · prototype

```
UE_API const CTypeType * uLang::CExprEnumerationType::GetTypeType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592474)

<a id="sym-1594267"></a>

## uLang::CExprEnumerationType::GetEnumeration

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1062 · prototype

```
UE_API const CEnumeration * uLang::CExprEnumerationType::GetEnumeration(const CSemanticProgram & Program) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1594268"></a>

## uLang::CExprEnumerationType::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1064 · function

```
EAstNodeType uLang::CExprEnumerationType::GetNodeType() const
```

AST · строки 1064–1064

```
1064 Возвращает EAstNodeType::Identifier_Enum
```

<a id="sym-1594269"></a>

## uLang::CExprEnumerationType::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1065 · function

```
CUTF8String uLang::CExprEnumerationType::GetErrorDesc() const
```

AST · строки 1065–1065

```
1065 Возвращает "enum type identifier"
```

<a id="sym-1594270"></a>

## uLang::CExprInterfaceType::CExprInterfaceType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1078 · function

```
uLang::CExprInterfaceType::CExprInterfaceType(const CTypeType * TypeType,TSPtr<CExpressionBase> && Context=nullptr,TSPtr<CExpressionBase> && Qualifier=nullptr)
```

AST · строки 1078–1082

```
1079 Инициализирует — : CExprIdentifierBase(Move(Context), Move(Qualifier))
1081 Вызывает SetResultType(TypeType)
```

<a id="sym-1594271"></a>

## uLang::CExprInterfaceType::GetTypeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1084 · function

```
const CTypeType * uLang::CExprInterfaceType::GetTypeType(const CSemanticProgram & Program) const
```

AST · строки 1084–1084

```
1084 Возвращает &GetResultType(Program)->GetNormalType().AsChecked<CTypeType>()
```

<a id="sym-1594272"></a>

## uLang::CExprInterfaceType::GetInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1085 · prototype

```
UE_API const CInterface * uLang::CExprInterfaceType::GetInterface(const CSemanticProgram & Program) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1594273"></a>

## uLang::CExprInterfaceType::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1087 · function

```
EAstNodeType uLang::CExprInterfaceType::GetNodeType() const
```

AST · строки 1087–1087

```
1087 Возвращает EAstNodeType::Identifier_Interface
```

<a id="sym-1594274"></a>

## uLang::CExprInterfaceType::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1088 · function

```
CUTF8String uLang::CExprInterfaceType::GetErrorDesc() const
```

AST · строки 1088–1088

```
1088 Возвращает "interface type identifier"
```

<a id="sym-1594275"></a>

## uLang::CExprIdentifierData::CExprIdentifierData

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1102 · prototype

```
UE_API uLang::CExprIdentifierData::CExprIdentifierData(const CSemanticProgram & Program,const CDataDefinition & DataDefinition,TSPtr<CExpressionBase> Context=nullptr,TSPtr<CExpressionBase> && Qualifier=nullptr)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592477)

<a id="sym-1594276"></a>

## uLang::CExprIdentifierData::GetName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1104 · function

```
const CSymbol & uLang::CExprIdentifierData::GetName() const
```

Возвращает результат _DataDefinition.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1104–1104

```
1104 Возвращает _DataDefinition.GetName()
```

<a id="sym-1594277"></a>

## uLang::CExprIdentifierData::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1106 · function

```
EAstNodeType uLang::CExprIdentifierData::GetNodeType() const
```

AST · строки 1106–1106

```
1106 Возвращает EAstNodeType::Identifier_Data
```

<a id="sym-1594278"></a>

## uLang::CExprIdentifierData::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1107 · function

```
CUTF8String uLang::CExprIdentifierData::GetErrorDesc() const
```

Возвращает результат _DataDefinition.AsNameStringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1107–1107

```
1107 Возвращает _DataDefinition.AsNameStringView()
```

<a id="sym-1594279"></a>

## uLang::CExprIdentifierData::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1108 · prototype

```
UE_API const CTypeBase * uLang::CExprIdentifierData::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592478)

<a id="sym-1594280"></a>

## uLang::CExprIdentifierData::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1109 · function

```
void uLang::CExprIdentifierData::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 1109–1109

```
1109 Вызывает CExpressionBase::VisitImmediates(Visitor)
1109 Вызывает Visitor.VisitImmediate("DataDefinition", _DataDefinition)
```

<a id="sym-1594281"></a>

## uLang::CExprIdentifierTypeAlias::CExprIdentifierTypeAlias

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1122 · prototype

```
UE_API uLang::CExprIdentifierTypeAlias::CExprIdentifierTypeAlias(const CTypeAlias & TypeAlias,TSPtr<CExpressionBase> && Context=nullptr,TSPtr<CExpressionBase> && Qualifier=nullptr)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592480)

<a id="sym-1594282"></a>

## uLang::CExprIdentifierTypeAlias::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1124 · function

```
EAstNodeType uLang::CExprIdentifierTypeAlias::GetNodeType() const
```

AST · строки 1124–1124

```
1124 Возвращает EAstNodeType::Identifier_TypeAlias
```

<a id="sym-1594283"></a>

## uLang::CExprIdentifierTypeAlias::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1125 · function

```
CUTF8String uLang::CExprIdentifierTypeAlias::GetErrorDesc() const
```

AST · строки 1125–1125

```
1125 Возвращает "type alias identifier"
```

<a id="sym-1594284"></a>

## uLang::CExprIdentifierTypeAlias::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1126 · prototype

```
UE_API const CTypeBase * uLang::CExprIdentifierTypeAlias::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592481)

<a id="sym-1594285"></a>

## uLang::CExprIdentifierTypeAlias::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1127 · prototype

```
UE_API void uLang::CExprIdentifierTypeAlias::VisitImmediates(SAstVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592479)

<a id="sym-1594286"></a>

## uLang::CExprIdentifierTypeVariable::CExprIdentifierTypeVariable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1140 · prototype

```
UE_API uLang::CExprIdentifierTypeVariable::CExprIdentifierTypeVariable(const CTypeVariable & TypeVariable,TSPtr<CExpressionBase> && Context=nullptr,TSPtr<CExpressionBase> && Qualifier=nullptr)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592482)

<a id="sym-1594287"></a>

## uLang::CExprIdentifierTypeVariable::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1142 · function

```
EAstNodeType uLang::CExprIdentifierTypeVariable::GetNodeType() const
```

AST · строки 1142–1142

```
1142 Возвращает EAstNodeType::Identifier_TypeVariable
```

<a id="sym-1594288"></a>

## uLang::CExprIdentifierTypeVariable::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1143 · function

```
CUTF8String uLang::CExprIdentifierTypeVariable::GetErrorDesc() const
```

AST · строки 1143–1143

```
1143 Возвращает "type variable identifier"
```

<a id="sym-1594289"></a>

## uLang::CExprIdentifierTypeVariable::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1144 · prototype

```
UE_API void uLang::CExprIdentifierTypeVariable::VisitImmediates(SAstVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592483)

<a id="sym-1594290"></a>

## uLang::CExprIdentifierFunction::CExprIdentifierFunction

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1161 · function

```
uLang::CExprIdentifierFunction::CExprIdentifierFunction(const CFunction & Function,const CTypeBase * ResultType,TSPtr<CExpressionBase> && Context=nullptr,TSPtr<CExpressionBase> && Qualifier=nullptr)
```

AST · строки 1161–1167

```
1166 Инициализирует — : CExprIdentifierFunction(Function, {}, ResultType, nullptr, nullptr, Move(Context), Move(Qualifier), false)
1167 Пустое тело функции.
```

<a id="sym-1594291"></a>

## uLang::CExprIdentifierFunction::CExprIdentifierFunction

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1169 · prototype

```
UE_API uLang::CExprIdentifierFunction::CExprIdentifierFunction(const CFunction & Function,TArray<SInstantiatedTypeVariable> InstTypeVariables,const CTypeBase * ResultType,const CTypeBase * ConstructorNegativeReturnType,CCaptureScope * ConstructorCaptureScope,TSPtr<CExpressionBase> && Context,TSPtr<CExpressionBase> && Qualifier,bool bSuperQualified)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592484)

<a id="sym-1594292"></a>

## uLang::CExprIdentifierFunction::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1179 · function

```
EAstNodeType uLang::CExprIdentifierFunction::GetNodeType() const
```

AST · строки 1179–1179

```
1179 Возвращает EAstNodeType::Identifier_Function
```

<a id="sym-1594293"></a>

## uLang::CExprIdentifierFunction::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1180 · function

```
CUTF8String uLang::CExprIdentifierFunction::GetErrorDesc() const
```

AST · строки 1180–1180

```
1180 Возвращает "function identifier"
```

<a id="sym-1594294"></a>

## uLang::CExprIdentifierFunction::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1181 · prototype

```
UE_API void uLang::CExprIdentifierFunction::VisitImmediates(SAstVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592485)

<a id="sym-1594295"></a>

## uLang::CExprIdentifierOverloadedFunction::CExprIdentifierOverloadedFunction

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1201 · prototype

```
UE_API uLang::CExprIdentifierOverloadedFunction::CExprIdentifierOverloadedFunction(TArray<const CFunction * > && OverloadedFunctions,bool bConstructor,const CSymbol Symbol,const CTypeBase * OverloadedType,TSPtr<CExpressionBase> && Context,TSPtr<CExpressionBase> && Qualifier,const CTypeBase * Type)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592486)

<a id="sym-1594296"></a>

## uLang::CExprIdentifierOverloadedFunction::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1210 · function

```
EAstNodeType uLang::CExprIdentifierOverloadedFunction::GetNodeType() const
```

AST · строки 1210–1210

```
1210 Возвращает EAstNodeType::Identifier_OverloadedFunction
```

<a id="sym-1594297"></a>

## uLang::CExprIdentifierOverloadedFunction::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1211 · function

```
CUTF8String uLang::CExprIdentifierOverloadedFunction::GetErrorDesc() const
```

AST · строки 1211–1211

```
1211 Возвращает "overloaded function identifier"
```

<a id="sym-1594298"></a>

## uLang::CExprIdentifierOverloadedFunction::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1212 · prototype

```
UE_API void uLang::CExprIdentifierOverloadedFunction::VisitImmediates(SAstVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592487)

<a id="sym-1594299"></a>

## uLang::CExprDefinition::CExprDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1225 · function

```
uLang::CExprDefinition::CExprDefinition(TSPtr<CExpressionBase> && Element,TSPtr<CExpressionBase> && ValueDomain,TSPtr<CExpressionBase> && Value,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 1225–1231

```
1226 Инициализирует — : CExpressionBase(VstMappingType)
1228 Если (Element)
1228   Вызывает SetElement(Move(Element.AsRef()))
1229 Если (ValueDomain)
1229   Вызывает SetValueDomain(Move(ValueDomain.AsRef()))
1230 Если (Value)
1230   Вызывает SetValue(Move(Value.AsRef()))
```

<a id="sym-1594300"></a>

## uLang::CExprDefinition::CExprDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1233 · function

```
uLang::CExprDefinition::CExprDefinition(EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 1233–1233

```
1233 Инициализирует — : CExpressionBase(VstMappingType)
1233 Пустое тело функции.
```

<a id="sym-1594301"></a>

## uLang::CExprDefinition::Element

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1235 · function

```
const TSPtr<CExpressionBase> & uLang::CExprDefinition::Element() const
```

Границы Ctags · строки 1235–1235

```
1235 Возвращает _Element
```

<a id="sym-1594302"></a>

## uLang::CExprDefinition::SetElement

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1236 · function

```
void uLang::CExprDefinition::SetElement(TSRef<CExpressionBase> && Element)
```

AST · строки 1236–1236

```
1236 Записывает в _Element значение Move(Element)
```

<a id="sym-1594303"></a>

## uLang::CExprDefinition::TakeElement

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1237 · function

```
TSPtr<CExpressionBase> uLang::CExprDefinition::TakeElement()
```

Возвращает результат Move с аргументами _Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1237–1237

```
1237 Возвращает Move(_Element)
```

<a id="sym-1594304"></a>

## uLang::CExprDefinition::SetName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1239 · function

```
void uLang::CExprDefinition::SetName(CSymbol Name)
```

Выполняет присваивание _Name из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1239–1239

```
1239 Записывает в _Name значение Name
```

<a id="sym-1594305"></a>

## uLang::CExprDefinition::GetName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1240 · function

```
CSymbol uLang::CExprDefinition::GetName() const
```

AST · строки 1240–1240

```
1240 Возвращает _Name
```

<a id="sym-1594306"></a>

## uLang::CExprDefinition::IsNamed

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1241 · function

```
bool uLang::CExprDefinition::IsNamed() const
```

AST · строки 1241–1241

```
1241 Возвращает !_Name.IsNull()
```

<a id="sym-1594307"></a>

## uLang::CExprDefinition::ValueDomain

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1243 · function

```
const TSPtr<CExpressionBase> & uLang::CExprDefinition::ValueDomain() const
```

Границы Ctags · строки 1243–1243

```
1243 Возвращает _ValueDomain
```

<a id="sym-1594308"></a>

## uLang::CExprDefinition::SetValueDomain

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1244 · function

```
void uLang::CExprDefinition::SetValueDomain(TSRef<CExpressionBase> && ValueDomain)
```

AST · строки 1244–1244

```
1244 Записывает в _ValueDomain значение Move(ValueDomain)
```

<a id="sym-1594309"></a>

## uLang::CExprDefinition::TakeValueDomain

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1245 · function

```
TSPtr<CExpressionBase> uLang::CExprDefinition::TakeValueDomain()
```

Возвращает результат Move с аргументами _ValueDomain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1245–1245

```
1245 Возвращает Move(_ValueDomain)
```

<a id="sym-1594310"></a>

## uLang::CExprDefinition::Value

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1247 · function

```
const TSPtr<CExpressionBase> & uLang::CExprDefinition::Value() const
```

Границы Ctags · строки 1247–1247

```
1247 Возвращает _Value
```

<a id="sym-1594311"></a>

## uLang::CExprDefinition::SetValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1248 · function

```
void uLang::CExprDefinition::SetValue(TSRef<CExpressionBase> && Value)
```

AST · строки 1248–1248

```
1248 Записывает в _Value значение Move(Value)
```

<a id="sym-1594312"></a>

## uLang::CExprDefinition::TakeValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1249 · function

```
TSPtr<CExpressionBase> uLang::CExprDefinition::TakeValue()
```

Возвращает результат Move с аргументами _Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1249–1249

```
1249 Возвращает Move(_Value)
```

<a id="sym-1594313"></a>

## uLang::CExprDefinition::CanBePathSegment

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1251 · function

```
bool uLang::CExprDefinition::CanBePathSegment(const TMacroSymbols & MacroSymbols) const
```

AST · строки 1251–1254

```
1253 Возвращает Value() && Value()->CanBePathSegment(MacroSymbols)
```

<a id="sym-1594314"></a>

## uLang::CExprDefinition::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1257 · function

```
EAstNodeType uLang::CExprDefinition::GetNodeType() const
```

AST · строки 1257–1257

```
1257 Возвращает EAstNodeType::Definition
```

<a id="sym-1594315"></a>

## uLang::CExprDefinition::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1258 · function

```
CUTF8String uLang::CExprDefinition::GetErrorDesc() const
```

Возвращает результат CUTF8String с аргументами "definition". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1258–1258

```
1258 Возвращает CUTF8String("definition")
```

<a id="sym-1594316"></a>

## uLang::CExprDefinition::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1259 · function

```
void uLang::CExprDefinition::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 1259–1259

```
1259 Вызывает Visitor.Visit("Element", _Element)
1259 Вызывает Visitor.Visit("ValueDomain", _ValueDomain)
1259 Вызывает Visitor.Visit("Value", _Value)
```

<a id="sym-1594317"></a>

## uLang::CExprDefinition::MayHaveAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1260 · function

```
bool uLang::CExprDefinition::MayHaveAttributes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1260–1260

```
1260 Возвращает true
```

<a id="sym-1594318"></a>

## uLang::CExprDefinition::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1263 · prototype

```
UE_API bool uLang::CExprDefinition::CanFail(const CAstPackage * Package) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592466)

Комментарий исходника

```
CExpressionBase interface.
```

<a id="sym-1594319"></a>

## uLang::CExprDefinition::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1264 · prototype

```
UE_API const CExpressionBase * uLang::CExprDefinition::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592467)

<a id="sym-1594320"></a>

## uLang::operator |

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1281 · function

```
EMacroClauseTag uLang::operator |(EMacroClauseTag A,EMacroClauseTag B)
```

AST · строки 1281–1281

```
1281 Возвращает static_cast<EMacroClauseTag>(static_cast<uint32_t>(A) | static_cast<uint32_t>(B))
```

<a id="sym-1594321"></a>

## uLang::HasAnyTags

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1282 · function

```
bool uLang::HasAnyTags(EMacroClauseTag A,EMacroClauseTag B)
```

AST · строки 1282–1282

```
1282 Возвращает 0 != (static_cast<uint32_t>(A) & static_cast<uint32_t>(B))
```

<a id="sym-1594322"></a>

## uLang::HasAllTags

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1283 · function

```
bool uLang::HasAllTags(EMacroClauseTag A,EMacroClauseTag RequiredTags)
```

AST · строки 1283–1286

```
1285 Возвращает RequiredTags == static_cast<EMacroClauseTag>(static_cast<uint32_t>(A) & static_cast<uint32_t>(RequiredTags))
```

<a id="sym-1594323"></a>

## uLang::MacroClauseTagAsCString

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1287 · function

```
const char * uLang::MacroClauseTagAsCString(EMacroClauseTag Tag)
```

AST · строки 1287–1296

```
1289 Выбор ветви — switch(Tag)
1291   Ветка EMacroClauseTag::None
1291     Возвращает "None"
1292   Ветка EMacroClauseTag::Of
1292     Возвращает "Of"
1293   Ветка EMacroClauseTag::Do
1293     Возвращает "Do"
1294   Ветка default
1294     Вызывает ULANG_UNREACHABLE()
1295 Операция — ;
```

<a id="sym-1594324"></a>

## uLang::MacroClauseFormAsCString

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1297 · function

```
const char * uLang::MacroClauseFormAsCString(Verse::Vst::Clause::EForm Form)
```

AST · строки 1297–1308

```
1299 Выбор ветви — switch(Form)
1301   Ветка Verse::Vst::Clause::EForm::Synthetic
1301     Возвращает "Synthetic"
1302   Ветка Verse::Vst::Clause::EForm::NoSemicolonOrNewline
1302     Возвращает "NoSemicolonOrNewline"
1303   Ветка Verse::Vst::Clause::EForm::HasSemicolonOrNewline
1303     Возвращает "HasSemicolonOrNewline"
1304   Ветка Verse::Vst::Clause::EForm::IsAppendAttributeHolder
1304     Возвращает "IsAppendAttributeHolder"
1305   Ветка Verse::Vst::Clause::EForm::IsPrependAttributeHolder
1305     Возвращает "IsPrependAttributeHolder"
1306   Ветка default
1306     Вызывает ULANG_UNREACHABLE()
1307 Операция — ;
```

<a id="sym-1594325"></a>

## uLang::CExprMacroCall::CClause::CClause

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1322 · function

```
uLang::CExprMacroCall::CClause::CClause(EMacroClauseTag Tag,EForm Form,TArray<TSRef<CExpressionBase>> && Exprs)
```

AST · строки 1322–1326

```
1323 Инициализирует — : _Tag(Tag) , _Form(Form) , _Exprs(Move(Exprs))
1326 Пустое тело функции.
```

<a id="sym-1594326"></a>

## uLang::CExprMacroCall::CClause::Tag

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1328 · function

```
EMacroClauseTag uLang::CExprMacroCall::CClause::Tag() const
```

AST · строки 1328–1328

```
1328 Возвращает _Tag
```

<a id="sym-1594327"></a>

## uLang::CExprMacroCall::CClause::Form

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1329 · function

```
EForm uLang::CExprMacroCall::CClause::Form() const
```

AST · строки 1329–1329

```
1329 Возвращает _Form
```

<a id="sym-1594328"></a>

## uLang::CExprMacroCall::CClause::Exprs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1330 · function

```
TArray<TSRef<CExpressionBase>> const & uLang::CExprMacroCall::CClause::Exprs() const
```

Границы Ctags · строки 1330–1330

```
1330 Возвращает _Exprs
```

<a id="sym-1594329"></a>

## uLang::CExprMacroCall::CClause::Exprs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1331 · function

```
TArray<TSRef<CExpressionBase>> & uLang::CExprMacroCall::CClause::Exprs()
```

Границы Ctags · строки 1331–1331

```
1331 Возвращает _Exprs
```

<a id="sym-1594330"></a>

## uLang::CExprMacroCall::CExprMacroCall

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1342 · function

```
uLang::CExprMacroCall::CExprMacroCall(TSRef<CExpressionBase> && Name,int32_t NumClauses=0)
```

AST · строки 1342–1350

```
1343 Инициализирует — : _Name(Move(Name)) , _Clauses()
1346 Если (NumClauses != 0)
1348   Вызывает _Clauses.Reserve(NumClauses)
```

<a id="sym-1594331"></a>

## uLang::CExprMacroCall::AppendClause

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1352 · function

```
void uLang::CExprMacroCall::AppendClause(CClause && Clause)
```

AST · строки 1352–1355

```
1354 Вызывает _Clauses.Add(Move(Clause))
```

<a id="sym-1594332"></a>

## uLang::CExprMacroCall::Name

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1357 · function

```
TSRef<CExpressionBase> const & uLang::CExprMacroCall::Name() const
```

Границы Ctags · строки 1357–1357

```
1357 Возвращает _Name
```

<a id="sym-1594333"></a>

## uLang::CExprMacroCall::Name

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1358 · function

```
TSRef<CExpressionBase> & uLang::CExprMacroCall::Name()
```

Границы Ctags · строки 1358–1358

```
1358 Возвращает _Name
```

<a id="sym-1594334"></a>

## uLang::CExprMacroCall::SetName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1359 · function

```
void uLang::CExprMacroCall::SetName(TSRef<CExpressionBase> && NewName)
```

AST · строки 1359–1359

```
1359 Записывает в _Name значение Move(NewName)
```

<a id="sym-1594335"></a>

## uLang::CExprMacroCall::TakeName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1361 · function

```
TSRef<CExpressionBase> && uLang::CExprMacroCall::TakeName()
```

Возвращает результат Move с аргументами _Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1361–1361

```
1361 Возвращает Move(_Name)
```

<a id="sym-1594336"></a>

## uLang::CExprMacroCall::Clauses

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1363 · function

```
TArray<CClause> const & uLang::CExprMacroCall::Clauses() const
```

Границы Ctags · строки 1363–1363

```
1363 Возвращает _Clauses
```

<a id="sym-1594337"></a>

## uLang::CExprMacroCall::Clauses

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1364 · function

```
TArray<CClause> & uLang::CExprMacroCall::Clauses()
```

Границы Ctags · строки 1364–1364

```
1364 Возвращает _Clauses
```

<a id="sym-1594338"></a>

## uLang::CExprMacroCall::TakeClauses

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1366 · function

```
TArray<CClause> && uLang::CExprMacroCall::TakeClauses()
```

Возвращает результат Move с аргументами _Clauses. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1366–1366

```
1366 Возвращает Move(_Clauses)
```

<a id="sym-1594339"></a>

## uLang::CExprMacroCall::CanBePathSegment

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1368 · function

```
bool uLang::CExprMacroCall::CanBePathSegment(const TMacroSymbols & MacroSymbols) const
```

AST · строки 1368–1388

```
1369 Объявляет — CSymbol Symbol;
1370 Если (_Name->GetNodeType() == EAstNodeType::Identifier_BuiltInMacro)
1371   Записывает в Symbol значение static_cast<CExprIdentifierBuiltInMacro*>(_Name.Get())->_Symbol
1373 Иначе
1373   Если (_Name->GetNodeType() == EAstNodeType::Identifier_Unresolved)
1375     Записывает в Symbol значение static_cast<CExprIdentifierUnresolved*>(_Name.Get())->_Symbol
1377 Если (!Symbol.IsNull())
1379   Перебор — for (CSymbol MacroSymbol : MacroSymbols)
1381     Если (MacroSymbol == Symbol)
1383       Возвращает true
1387 Возвращает false
```

<a id="sym-1594340"></a>

## uLang::CExprMacroCall::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1391 · function

```
EAstNodeType uLang::CExprMacroCall::GetNodeType() const
```

AST · строки 1391–1391

```
1391 Возвращает EAstNodeType::MacroCall
```

<a id="sym-1594341"></a>

## uLang::CExprMacroCall::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1392 · function

```
CUTF8String uLang::CExprMacroCall::GetErrorDesc() const
```

AST · строки 1392–1392

```
1392 Возвращает "macro invocation"
```

<a id="sym-1594342"></a>

## uLang::CExprMacroCall::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1394 · function

```
void uLang::CExprMacroCall::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 1394–1403

```
1396 Вызывает Visitor.Visit("Name", _Name)
1397 Вызывает Visitor.BeginArray("Clauses", _Clauses.Num())
1398 Перебор — for (const CClause& Clause : _Clauses)
1400   Вызывает Visitor.VisitArray("Exprs", Clause.Exprs())
1402 Вызывает Visitor.EndArray()
```

<a id="sym-1594343"></a>

## uLang::CExprMacroCall::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1404 · function

```
void uLang::CExprMacroCall::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 1404–1414

```
1406 Вызывает CExpressionBase::VisitImmediates(Visitor)
1407 Вызывает Visitor.BeginArray("Clauses", _Clauses.Num())
1408 Перебор — for (const CClause& Clause : _Clauses)
1410   Вызывает Visitor.VisitImmediate("Tag", MacroClauseTagAsCString(Clause.Tag()))
1411   Вызывает Visitor.VisitImmediate("Form", MacroClauseFormAsCString(Clause.Form()))
1413 Вызывает Visitor.EndArray()
```

<a id="sym-1594344"></a>

## uLang::CExprInvocation::CExprInvocation

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1438 · function

```
uLang::CExprInvocation::CExprInvocation(EBracketingStyle CallsiteBracketStyle,TCallee && Callee,TArgument && Argument)
```

AST · строки 1438–1442

```
1439 Инициализирует — : _CallsiteBracketStyle(CallsiteBracketStyle) , _Callee(ForwardArg<TCallee>(Callee)) , _Argument(ForwardArg<TArgument>(Argument))
1442 Пустое тело функции.
```

<a id="sym-1594345"></a>

## uLang::CExprInvocation::CExprInvocation

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1445 · function

```
uLang::CExprInvocation::CExprInvocation(EBracketingStyle CallsiteBracketStyle,TCallee && Callee,TArgument && Argument,const CFunctionType * ResolvedCalleeType,const CTypeBase * ResultType)
```

AST · строки 1445–1454

```
1450 Инициализирует — : CExprInvocation(CallsiteBracketStyle, ForwardArg<TCallee>(Callee), ForwardArg<TArgument>(Argument))
1452 Вызывает SetResolvedCalleeType(ResolvedCalleeType)
1453 Вызывает SetResultType(ResultType)
```

<a id="sym-1594346"></a>

## uLang::CExprInvocation::CExprInvocation

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1456 · function

```
uLang::CExprInvocation::CExprInvocation(TSRef<CExpressionBase> && Argument)
```

AST · строки 1456–1458

```
1457 Инициализирует — : _Argument(Move(Argument))
1458 Пустое тело функции.
```

<a id="sym-1594347"></a>

## uLang::CExprInvocation::CExprInvocation

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1460 · function

```
uLang::CExprInvocation::CExprInvocation(CExprInvocation && Rhs)
```

AST · строки 1460–1464

```
1461 Инициализирует — : _Callee(Move(Rhs._Callee)) , _Argument(Move(Rhs._Argument)) , _ResolvedCalleeType(Rhs._ResolvedCalleeType)
1464 Пустое тело функции.
```

<a id="sym-1594348"></a>

## uLang::CExprInvocation::GetCallee

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1466 · function

```
const TSPtr<CExpressionBase> & uLang::CExprInvocation::GetCallee() const
```

Границы Ctags · строки 1466–1466

```
1466 Возвращает _Callee
```

<a id="sym-1594349"></a>

## uLang::CExprInvocation::TakeCallee

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1467 · function

```
TSPtr<CExpressionBase> && uLang::CExprInvocation::TakeCallee()
```

Возвращает результат Move с аргументами _Callee. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1467–1467

```
1467 Возвращает Move(_Callee)
```

<a id="sym-1594350"></a>

## uLang::CExprInvocation::SetCallee

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1468 · function

```
void uLang::CExprInvocation::SetCallee(TSPtr<CExpressionBase> && Callee)
```

AST · строки 1468–1468

```
1468 Записывает в _Callee значение Move(Callee)
```

<a id="sym-1594351"></a>

## uLang::CExprInvocation::GetArgument

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1470 · function

```
const TSRef<CExpressionBase> & uLang::CExprInvocation::GetArgument() const
```

Границы Ctags · строки 1470–1470

```
1470 Возвращает _Argument
```

<a id="sym-1594352"></a>

## uLang::CExprInvocation::TakeArgument

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1471 · function

```
TSRef<CExpressionBase> && uLang::CExprInvocation::TakeArgument()
```

Возвращает результат Move с аргументами _Argument. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1471–1471

```
1471 Возвращает Move(_Argument)
```

<a id="sym-1594353"></a>

## uLang::CExprInvocation::SetArgument

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1472 · function

```
void uLang::CExprInvocation::SetArgument(TSRef<CExpressionBase> && Arguments)
```

AST · строки 1472–1472

```
1472 Записывает в _Argument значение Move(Arguments)
```

<a id="sym-1594354"></a>

## uLang::CExprInvocation::GetResolvedCalleeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1474 · prototype

```
UE_API const CFunctionType * uLang::CExprInvocation::GetResolvedCalleeType() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592488)

<a id="sym-1594355"></a>

## uLang::CExprInvocation::SetResolvedCalleeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1475 · function

```
void uLang::CExprInvocation::SetResolvedCalleeType(const CFunctionType * ResolvedCalleeType)
```

Выполняет присваивание _ResolvedCalleeType из ResolvedCalleeType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1475–1475

```
1475 Записывает в _ResolvedCalleeType значение ResolvedCalleeType
```

<a id="sym-1594356"></a>

## uLang::CExprInvocation::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1478 · prototype

```
UE_API const CExpressionBase * uLang::CExprInvocation::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592489)

Комментарий исходника

```
Get the function that this invocation calls
```

<a id="sym-1594357"></a>

## uLang::CExprInvocation::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1480 · prototype

```
UE_API bool uLang::CExprInvocation::CanFail(const CAstPackage * Package) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592490)

<a id="sym-1594358"></a>

## uLang::CExprInvocation::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1481 · function

```
EAstNodeType uLang::CExprInvocation::GetNodeType() const
```

AST · строки 1481–1481

```
1481 Возвращает EAstNodeType::Invoke_Invocation
```

<a id="sym-1594359"></a>

## uLang::CExprInvocation::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1482 · function

```
CUTF8String uLang::CExprInvocation::GetErrorDesc() const
```

AST · строки 1482–1482

```
1482 Возвращает "invocation"
```

<a id="sym-1594360"></a>

## uLang::CExprInvocation::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1483 · function

```
void uLang::CExprInvocation::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 1483–1483

```
1483 Вызывает Visitor.Visit("Callee", _Callee)
1483 Вызывает Visitor.Visit("Argument", _Argument)
```

<a id="sym-1594361"></a>

## uLang::CExprInvocation::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1484 · function

```
void uLang::CExprInvocation::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 1484–1501

```
1486 Вызывает CExpressionBase::VisitImmediates(Visitor)
1487 Объявляет — const char* BracketStyleString;
1488 Выбор ветви — switch(_CallsiteBracketStyle)
1490   Ветка EBracketingStyle::Undefined
1490     Записывает в BracketStyleString значение "Undefined"
1490     Выходит из ближайшего цикла или switch — break;
1491   Ветка EBracketingStyle::Parentheses
1491     Записывает в BracketStyleString значение "Parentheses"
1491     Выходит из ближайшего цикла или switch — break;
1492   Ветка EBracketingStyle::SquareBrackets
1492     Записывает в BracketStyleString значение "SquareBrackets"
1492     Выходит из ближайшего цикла или switch — break;
1493   Ветка default
1493     Вызывает ULANG_UNREACHABLE()
1494 Операция — ;
1495 Вызывает Visitor.VisitImmediate("CallsiteBracketStyle", BracketStyleString)
1497 Если (_ResolvedCalleeType)
1499   Вызывает Visitor.VisitImmediate("ResolvedCalleeType", _ResolvedCalleeType)
```

<a id="sym-1594362"></a>

## uLang::GetConstructorInvocationCallee

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1516 · prototype

```
const CExprIdentifierFunction * uLang::GetConstructorInvocationCallee(const CExprInvocation &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592491)

<a id="sym-1594363"></a>

## uLang::GetConstructorInvocationCallee

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1518 · prototype

```
const CExprIdentifierFunction * uLang::GetConstructorInvocationCallee(const CExpressionBase &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592492)

<a id="sym-1594364"></a>

## uLang::IsConstructorInvocation

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1520 · prototype

```
bool uLang::IsConstructorInvocation(const CExprInvocation &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592493)

<a id="sym-1594365"></a>

## uLang::IsConstructorInvocation

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1522 · prototype

```
bool uLang::IsConstructorInvocation(const CExpressionBase &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592494)

<a id="sym-1594366"></a>

## uLang::CExprTupleElement::CExprTupleElement

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1541 · function

```
uLang::CExprTupleElement::CExprTupleElement(CExprInvocation & Invocation)
```

AST · строки 1541–1541

```
1541 Инициализирует — : _TupleExpr(Invocation.TakeCallee()), _ElemIdx(-1)
1541 Вызывает Invocation.GetMappedVstNode()->AddMapping(this)
```

<a id="sym-1594367"></a>

## uLang::CExprTupleElement::CExprTupleElement

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1542 · function

```
uLang::CExprTupleElement::CExprTupleElement(TSPtr<CExpressionBase> TupleExpr,Integer ElemIdx,const Verse::Vst::Node * MappedVstNode)
```

AST · строки 1542–1542

```
1542 Инициализирует — : _TupleExpr(TupleExpr), _ElemIdx(ElemIdx)
1542 Записывает в _MappedVstNode значение MappedVstNode
```

<a id="sym-1594368"></a>

## uLang::CExprTupleElement::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1544 · prototype

```
UE_API bool uLang::CExprTupleElement::CanFail(const CAstPackage * Package) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592495)

<a id="sym-1594369"></a>

## uLang::CExprTupleElement::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1545 · function

```
void uLang::CExprTupleElement::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 1545–1545

```
1545 Вызывает Visitor.Visit("TupleExpr", _TupleExpr)
1545 Вызывает Visitor.Visit("ElemIdxExpr", _ElemIdxExpr)
```

<a id="sym-1594370"></a>

## uLang::CExprTupleElement::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1546 · function

```
void uLang::CExprTupleElement::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 1546–1546

```
1546 Вызывает CExpressionBase::VisitImmediates(Visitor)
1546 Вызывает Visitor.VisitImmediate("ElemIdx", _ElemIdx)
```

<a id="sym-1594371"></a>

## uLang::CExprTupleElement::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1547 · function

```
EAstNodeType uLang::CExprTupleElement::GetNodeType() const
```

AST · строки 1547–1547

```
1547 Возвращает EAstNodeType::Invoke_TupleElement
```

<a id="sym-1594372"></a>

## uLang::CExprTupleElement::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1548 · function

```
CUTF8String uLang::CExprTupleElement::GetErrorDesc() const
```

AST · строки 1548–1548

```
1548 Возвращает "tuple element access"
```

<a id="sym-1594373"></a>

## uLang::CExprTupleElement::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1550 · function

```
const CExpressionBase * uLang::CExprTupleElement::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

AST · строки 1550–1561

```
1552 Если (const CExpressionBase* AsyncExpr = _TupleExpr->FindFirstAsyncSubExpr(Program))
1554   Возвращает AsyncExpr
1556 Если (_ElemIdxExpr)
1558   Возвращает _ElemIdxExpr->FindFirstAsyncSubExpr(Program)
1560 Возвращает nullptr
```

<a id="sym-1594374"></a>

## uLang::CExprAssignment::CExprAssignment

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1573 · function

```
uLang::CExprAssignment::CExprAssignment(EOp Op,TSRef<CExpressionBase> && Lhs,TSRef<CExpressionBase> && Rhs)
```

AST · строки 1573–1575

```
1574 Инициализирует — : _Op(Op), _Lhs(Move(Lhs)), _Rhs(Move(Rhs))
1575 Пустое тело функции.
```

<a id="sym-1594375"></a>

## uLang::CExprAssignment::Op

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1577 · function

```
EOp uLang::CExprAssignment::Op() const
```

AST · строки 1577–1577

```
1577 Возвращает _Op
```

<a id="sym-1594376"></a>

## uLang::CExprAssignment::Lhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1578 · function

```
const TSRef<CExpressionBase> & uLang::CExprAssignment::Lhs() const
```

Границы Ctags · строки 1578–1578

```
1578 Возвращает _Lhs
```

<a id="sym-1594377"></a>

## uLang::CExprAssignment::Rhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1579 · function

```
const TSRef<CExpressionBase> & uLang::CExprAssignment::Rhs() const
```

Границы Ctags · строки 1579–1579

```
1579 Возвращает _Rhs
```

<a id="sym-1594378"></a>

## uLang::CExprAssignment::TakeLhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1581 · function

```
TSRef<CExpressionBase> && uLang::CExprAssignment::TakeLhs()
```

Возвращает результат Move с аргументами _Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1581–1581

```
1581 Возвращает Move(_Lhs)
```

<a id="sym-1594379"></a>

## uLang::CExprAssignment::TakeRhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1582 · function

```
TSRef<CExpressionBase> && uLang::CExprAssignment::TakeRhs()
```

Возвращает результат Move с аргументами _Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1582–1582

```
1582 Возвращает Move(_Rhs)
```

<a id="sym-1594380"></a>

## uLang::CExprAssignment::SetLhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1584 · function

```
void uLang::CExprAssignment::SetLhs(TSRef<CExpressionBase> && Lhs)
```

AST · строки 1584–1584

```
1584 Записывает в _Lhs значение Move(Lhs)
```

<a id="sym-1594381"></a>

## uLang::CExprAssignment::SetRhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1585 · function

```
void uLang::CExprAssignment::SetRhs(TSRef<CExpressionBase> && Rhs)
```

AST · строки 1585–1585

```
1585 Записывает в _Rhs значение Move(Rhs)
```

<a id="sym-1594382"></a>

## uLang::CExprAssignment::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1588 · function

```
const CExpressionBase * uLang::CExprAssignment::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

AST · строки 1588–1588

```
1588 Объявляет — const CExpressionBase* AsyncExpr = _Lhs->FindFirstAsyncSubExpr(Program);
1588 Возвращает AsyncExpr ? AsyncExpr : _Rhs->FindFirstAsyncSubExpr(Program)
```

<a id="sym-1594383"></a>

## uLang::CExprAssignment::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1589 · function

```
EAstNodeType uLang::CExprAssignment::GetNodeType() const
```

AST · строки 1589–1589

```
1589 Возвращает EAstNodeType::Assignment
```

<a id="sym-1594384"></a>

## uLang::CExprAssignment::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1590 · function

```
CUTF8String uLang::CExprAssignment::GetErrorDesc() const
```

AST · строки 1590–1590

```
1590 Возвращает "assignment"
```

<a id="sym-1594385"></a>

## uLang::CExprAssignment::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1592 · function

```
bool uLang::CExprAssignment::CanFail(const CAstPackage * Package) const
```

AST · строки 1592–1592

```
1592 Возвращает _Lhs->CanFail(Package) || _Rhs->CanFail(Package)
```

<a id="sym-1594386"></a>

## uLang::CExprAssignment::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1593 · function

```
void uLang::CExprAssignment::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 1593–1593

```
1593 Вызывает Visitor.Visit("Lhs", _Lhs)
1593 Вызывает Visitor.Visit("Rhs", _Rhs)
```

<a id="sym-1594387"></a>

## uLang::CExprAssignment::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1594 · function

```
void uLang::CExprAssignment::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 1594–1594

```
1594 Вызывает CExpressionBase::VisitImmediates(Visitor)
1594 Вызывает Visitor.VisitImmediate("Op", Verse::Vst::AssignmentOpAsCString(_Op))
```

<a id="sym-1594388"></a>

## uLang::IdentifierOfAssignmentLhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1608 · prototype

```
TOptional<SAssignmentLhsIdentifier> uLang::IdentifierOfAssignmentLhs(const CExprAssignment * Assignment)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592564)

<a id="sym-1594389"></a>

## uLang::HasImplicitClassSelf

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1609 · prototype

```
bool uLang::HasImplicitClassSelf(const CExprIdentifierData * Expr)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592565)

<a id="sym-1594390"></a>

## uLang::IsClassMemberAccess

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1610 · prototype

```
bool uLang::IsClassMemberAccess(const CExprIdentifierData * Expr)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592566)

<a id="sym-1594391"></a>

## uLang::CExprUnaryOp::CExprUnaryOp

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1619 · function

```
uLang::CExprUnaryOp::CExprUnaryOp(TSPtr<CExpressionBase> && Operand,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 1619–1623

```
1620 Инициализирует — : CExpressionBase(VstMappingType)
1622 Вызывает SetOperand(Move(Operand))
```

<a id="sym-1594392"></a>

## uLang::CExprUnaryOp::Operand

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1625 · function

```
const TSPtr<CExpressionBase> & uLang::CExprUnaryOp::Operand() const
```

Границы Ctags · строки 1625–1625

```
1625 Возвращает _Operand
```

<a id="sym-1594393"></a>

## uLang::CExprUnaryOp::TakeOperand

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1626 · function

```
TSPtr<CExpressionBase> && uLang::CExprUnaryOp::TakeOperand()
```

Возвращает результат Move с аргументами _Operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1626–1626

```
1626 Возвращает Move(_Operand)
```

<a id="sym-1594394"></a>

## uLang::CExprUnaryOp::SetOperand

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1627 · function

```
void uLang::CExprUnaryOp::SetOperand(TSPtr<CExpressionBase> && Operand)
```

AST · строки 1627–1627

```
1627 Записывает в _Operand значение Move(Operand)
```

<a id="sym-1594395"></a>

## uLang::CExprUnaryOp::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1629 · function

```
const CExpressionBase * uLang::CExprUnaryOp::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

AST · строки 1629–1629

```
1629 Возвращает _Operand.IsValid() ? _Operand->FindFirstAsyncSubExpr(Program) : nullptr
```

<a id="sym-1594396"></a>

## uLang::CExprUnaryOp::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1630 · function

```
void uLang::CExprUnaryOp::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.Visit с аргументами "Operand", _Operand. Сам вызов записан как отдельная инструкция.

AST · строки 1630–1630

```
1630 Вызывает Visitor.Visit("Operand", _Operand)
```

<a id="sym-1594397"></a>

## uLang::CExprUnaryArithmetic::CExprUnaryArithmetic

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1646 · function

```
uLang::CExprUnaryArithmetic::CExprUnaryArithmetic(EOp Op,TSRef<CExpressionBase> && Rhs)
```

AST · строки 1646–1650

```
1647 Инициализирует — : CExprInvocation(Move(Rhs)) , _Op(Op)
1649 Пустое тело функции.
```

<a id="sym-1594398"></a>

## uLang::CExprUnaryArithmetic::Operand

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1652 · function

```
TSRef<CExpressionBase> uLang::CExprUnaryArithmetic::Operand() const
```

Возвращает результат GetArgument без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1652–1652

```
1652 Возвращает GetArgument()
```

<a id="sym-1594399"></a>

## uLang::CExprUnaryArithmetic::SetOperand

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1653 · function

```
void uLang::CExprUnaryArithmetic::SetOperand(TSRef<CExpressionBase> && NewOperand)
```

AST · строки 1653–1653

```
1653 Вызывает SetArgument(Move(NewOperand))
```

<a id="sym-1594400"></a>

## uLang::CExprUnaryArithmetic::TakeOperand

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1654 · function

```
TSRef<CExpressionBase> && uLang::CExprUnaryArithmetic::TakeOperand()
```

Возвращает результат TakeArgument без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1654–1654

```
1654 Возвращает TakeArgument()
```

<a id="sym-1594401"></a>

## uLang::CExprUnaryArithmetic::Op

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1656 · function

```
EOp uLang::CExprUnaryArithmetic::Op() const
```

AST · строки 1656–1656

```
1656 Возвращает _Op
```

<a id="sym-1594402"></a>

## uLang::CExprUnaryArithmetic::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1659 · function

```
EAstNodeType uLang::CExprUnaryArithmetic::GetNodeType() const
```

AST · строки 1659–1659

```
1659 Возвращает EAstNodeType::Invoke_UnaryArithmetic
```

<a id="sym-1594403"></a>

## uLang::CExprUnaryArithmetic::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1660 · function

```
bool uLang::CExprUnaryArithmetic::CanFail(const CAstPackage * Package) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1660–1660

```
1660 Возвращает false
```

<a id="sym-1594404"></a>

## uLang::CExprUnaryArithmetic::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1661 · function

```
CUTF8String uLang::CExprUnaryArithmetic::GetErrorDesc() const
```

AST · строки 1661–1661

```
1661 Возвращает "unary negation"
```

<a id="sym-1594405"></a>

## uLang::CExprBinaryArithmetic::CExprBinaryArithmetic

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1678 · function

```
uLang::CExprBinaryArithmetic::CExprBinaryArithmetic(EOp Op,TSRef<CExpressionBase> && Argument)
```

AST · строки 1678–1682

```
1679 Инициализирует — : CExprInvocation(Move(Argument)) , _Op(Op)
1681 Пустое тело функции.
```

<a id="sym-1594406"></a>

## uLang::CExprBinaryArithmetic::Op

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1684 · function

```
EOp uLang::CExprBinaryArithmetic::Op() const
```

AST · строки 1684–1684

```
1684 Возвращает _Op
```

<a id="sym-1594407"></a>

## uLang::CExprBinaryArithmetic::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1687 · function

```
EAstNodeType uLang::CExprBinaryArithmetic::GetNodeType() const
```

AST · строки 1687–1687

```
1687 Возвращает EAstNodeType::Invoke_BinaryArithmetic
```

<a id="sym-1594408"></a>

## uLang::CExprBinaryArithmetic::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1688 · function

```
CUTF8String uLang::CExprBinaryArithmetic::GetErrorDesc() const
```

AST · строки 1688–1698

```
1690 Выбор ветви — switch (_Op)
1692   Ветка EOp::Add
1692     Возвращает "binary addition"
1693   Ветка EOp::Sub
1693     Возвращает "binary subtraction"
1694   Ветка EOp::Mul
1694     Возвращает "binary multiplication"
1695   Ветка EOp::Div
1695     Возвращает "binary division"
1696   Ветка default
1696     Вызывает ULANG_UNREACHABLE()
1697 Операция — ;
```

<a id="sym-1594409"></a>

## uLang::CExprBinaryArithmetic::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1699 · function

```
void uLang::CExprBinaryArithmetic::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 1699–1712

```
1701 Вызывает CExpressionBase::VisitImmediates(Visitor)
1702 Объявляет — const char* OpString;
1703 Выбор ветви — switch(_Op)
1705   Ветка EOp::Add
1705     Записывает в OpString значение "Add"
1705     Выходит из ближайшего цикла или switch — break;
1706   Ветка EOp::Sub
1706     Записывает в OpString значение "Sub"
1706     Выходит из ближайшего цикла или switch — break;
1707   Ветка EOp::Mul
1707     Записывает в OpString значение "Mul"
1707     Выходит из ближайшего цикла или switch — break;
1708   Ветка EOp::Div
1708     Записывает в OpString значение "Div"
1708     Выходит из ближайшего цикла или switch — break;
1709   Ветка default
1709     Вызывает ULANG_UNREACHABLE()
1710 Операция — ;
1711 Вызывает Visitor.VisitImmediate("Op", OpString)
```

<a id="sym-1594410"></a>

## uLang::CExprShortCircuitAnd::CExprShortCircuitAnd

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1724 · function

```
uLang::CExprShortCircuitAnd::CExprShortCircuitAnd(TSPtr<CExpressionBase> && Lhs,TSPtr<CExpressionBase> && Rhs)
```

AST · строки 1724–1724

```
1724 Инициализирует — : CExprBinaryOp(Move(Lhs), Move(Rhs))
1724 Пустое тело функции.
```

<a id="sym-1594411"></a>

## uLang::CExprShortCircuitAnd::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1726 · function

```
EAstNodeType uLang::CExprShortCircuitAnd::GetNodeType() const
```

AST · строки 1726–1726

```
1726 Возвращает EAstNodeType::Invoke_ShortCircuitAnd
```

<a id="sym-1594412"></a>

## uLang::CExprShortCircuitAnd::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1727 · function

```
const CTypeBase * uLang::CExprShortCircuitAnd::GetResultType(const CSemanticProgram & Program) const
```

AST · строки 1727–1727

```
1727 Возвращает Rhs()->GetResultType(Program)
```

<a id="sym-1594413"></a>

## uLang::CExprShortCircuitAnd::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1728 · function

```
bool uLang::CExprShortCircuitAnd::CanFail(const CAstPackage * Package) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1728–1728

```
1728 Возвращает true
```

<a id="sym-1594414"></a>

## uLang::CExprShortCircuitAnd::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1729 · function

```
CUTF8String uLang::CExprShortCircuitAnd::GetErrorDesc() const
```

AST · строки 1729–1729

```
1729 Возвращает "logical '&&'"
```

<a id="sym-1594415"></a>

## uLang::CExprShortCircuitOr::CExprShortCircuitOr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1740 · function

```
uLang::CExprShortCircuitOr::CExprShortCircuitOr(TSPtr<CExpressionBase> && Lhs,TSPtr<CExpressionBase> && Rhs,const CTypeBase * JoinType=nullptr)
```

AST · строки 1740–1747

```
1741 Инициализирует — : CExprBinaryOp(Move(Lhs), Move(Rhs))
1743 Если (JoinType != nullptr)
1745   Вызывает SetResultType(JoinType)
```

<a id="sym-1594416"></a>

## uLang::CExprShortCircuitOr::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1749 · function

```
EAstNodeType uLang::CExprShortCircuitOr::GetNodeType() const
```

AST · строки 1749–1749

```
1749 Возвращает EAstNodeType::Invoke_ShortCircuitOr
```

<a id="sym-1594417"></a>

## uLang::CExprShortCircuitOr::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1750 · function

```
bool uLang::CExprShortCircuitOr::CanFail(const CAstPackage * Package) const
```

AST · строки 1750–1750

```
1750 Возвращает Rhs()->CanFail(Package)
```

<a id="sym-1594418"></a>

## uLang::CExprShortCircuitOr::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1751 · function

```
CUTF8String uLang::CExprShortCircuitOr::GetErrorDesc() const
```

AST · строки 1751–1751

```
1751 Возвращает "logical '||'"
```

<a id="sym-1594419"></a>

## uLang::CExprLogicalNot::CExprLogicalNot

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1765 · function

```
uLang::CExprLogicalNot::CExprLogicalNot(TSPtr<CExpressionBase> && Operand)
```

AST · строки 1765–1765

```
1765 Инициализирует — : CExprUnaryOp(Move(Operand))
1765 Пустое тело функции.
```

<a id="sym-1594420"></a>

## uLang::CExprLogicalNot::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1767 · function

```
EAstNodeType uLang::CExprLogicalNot::GetNodeType() const
```

AST · строки 1767–1767

```
1767 Возвращает EAstNodeType::Invoke_LogicalNot
```

<a id="sym-1594421"></a>

## uLang::CExprLogicalNot::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1768 · prototype

```
UE_API const CTypeBase * uLang::CExprLogicalNot::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592496)

<a id="sym-1594422"></a>

## uLang::CExprLogicalNot::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1769 · function

```
bool uLang::CExprLogicalNot::CanFail(const CAstPackage * Package) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1769–1769

```
1769 Возвращает true
```

<a id="sym-1594423"></a>

## uLang::CExprLogicalNot::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1770 · function

```
CUTF8String uLang::CExprLogicalNot::GetErrorDesc() const
```

AST · строки 1770–1770

```
1770 Возвращает "logical 'not'"
```

<a id="sym-1594424"></a>

## uLang::CExprComparison::CExprComparison

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1782 · function

```
uLang::CExprComparison::CExprComparison(EOp Op,TSRef<CExpressionBase> && Argument)
```

AST · строки 1782–1787

```
1783 Инициализирует — : CExprInvocation(Move(Argument)) , _Op(Op)
1786 Записывает в _CallsiteBracketStyle значение CExprInvocation::EBracketingStyle::SquareBrackets
```

<a id="sym-1594425"></a>

## uLang::CExprComparison::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1789 · function

```
EAstNodeType uLang::CExprComparison::GetNodeType() const
```

AST · строки 1789–1789

```
1789 Возвращает EAstNodeType::Invoke_Comparison
```

<a id="sym-1594426"></a>

## uLang::CExprComparison::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1790 · prototype

```
UE_API CUTF8String uLang::CExprComparison::GetErrorDesc() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592497)

<a id="sym-1594427"></a>

## uLang::CExprComparison::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1791 · function

```
void uLang::CExprComparison::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 1791–1791

```
1791 Вызывает CExpressionBase::VisitImmediates(Visitor)
1791 Вызывает Visitor.VisitImmediate("Op", Verse::Vst::BinaryCompareOpAsCString(_Op))
```

<a id="sym-1594428"></a>

## uLang::CExprComparison::Op

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1793 · function

```
EOp uLang::CExprComparison::Op() const
```

AST · строки 1793–1793

```
1793 Возвращает _Op
```

<a id="sym-1594429"></a>

## uLang::CExprQueryValue::CExprQueryValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1807 · function

```
uLang::CExprQueryValue::CExprQueryValue(TSRef<CExpressionBase> && Operand)
```

AST · строки 1807–1811

```
1808 Инициализирует — : CExprInvocation(Move(Operand))
1810 Записывает в _CallsiteBracketStyle значение CExprInvocation::EBracketingStyle::SquareBrackets
```

<a id="sym-1594430"></a>

## uLang::CExprQueryValue::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1813 · function

```
EAstNodeType uLang::CExprQueryValue::GetNodeType() const
```

AST · строки 1813–1813

```
1813 Возвращает EAstNodeType::Invoke_QueryValue
```

<a id="sym-1594431"></a>

## uLang::CExprQueryValue::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1814 · function

```
CUTF8String uLang::CExprQueryValue::GetErrorDesc() const
```

AST · строки 1814–1814

```
1814 Возвращает "postfix '?' operator"
```

<a id="sym-1594432"></a>

## uLang::CExprMakeOption::CExprMakeOption

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1825 · function

```
uLang::CExprMakeOption::CExprMakeOption(const CTypeBase * Type,TSPtr<CExpressionBase> && Operand)
```

AST · строки 1825–1829

```
1826 Инициализирует — : CExprUnaryOp(Move(Operand))
1828 Вызывает SetResultType(Type)
```

<a id="sym-1594433"></a>

## uLang::CExprMakeOption::GetOptionType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1831 · function

```
COptionType const * uLang::CExprMakeOption::GetOptionType(const CSemanticProgram & Program) const
```

AST · строки 1831–1835

```
1833 Объявляет — const CTypeBase* MyResultType = GetResultType(Program);
1834 Возвращает &(MyResultType->GetNormalType().AsChecked<COptionType>())
```

<a id="sym-1594434"></a>

## uLang::CExprMakeOption::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1837 · function

```
EAstNodeType uLang::CExprMakeOption::GetNodeType() const
```

AST · строки 1837–1837

```
1837 Возвращает EAstNodeType::Invoke_MakeOption
```

<a id="sym-1594435"></a>

## uLang::CExprMakeOption::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1838 · function

```
bool uLang::CExprMakeOption::CanFail(const CAstPackage * Package) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1838–1838

```
1838 Возвращает false
```

<a id="sym-1594436"></a>

## uLang::CExprMakeOption::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1839 · function

```
CUTF8String uLang::CExprMakeOption::GetErrorDesc() const
```

AST · строки 1839–1839

```
1839 Возвращает "option value constructor"
```

<a id="sym-1594437"></a>

## uLang::CExprMakeArray::CExprMakeArray

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1850 · function

```
uLang::CExprMakeArray::CExprMakeArray(int32_t ReserveSubExprNum)
```

AST · строки 1850–1850

```
1850 Инициализирует — : CExprCompoundBase(ReserveSubExprNum)
1850 Пустое тело функции.
```

<a id="sym-1594438"></a>

## uLang::CExprMakeArray::GetArrayType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1852 · function

```
const CArrayType * uLang::CExprMakeArray::GetArrayType(const CSemanticProgram & Program) const
```

AST · строки 1852–1855

```
1854 Возвращает &GetResultType(Program)->GetNormalType().AsChecked<CArrayType>()
```

<a id="sym-1594439"></a>

## uLang::CExprMakeArray::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1858 · function

```
EAstNodeType uLang::CExprMakeArray::GetNodeType() const
```

AST · строки 1858–1858

```
1858 Возвращает EAstNodeType::Invoke_MakeArray
```

<a id="sym-1594440"></a>

## uLang::CExprMakeArray::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1859 · function

```
CUTF8String uLang::CExprMakeArray::GetErrorDesc() const
```

AST · строки 1859–1859

```
1859 Возвращает "array value"
```

<a id="sym-1594441"></a>

## uLang::CExprMakeMap::CExprMakeMap

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1870 · function

```
uLang::CExprMakeMap::CExprMakeMap(int32_t ReserveSubExprNum=0)
```

AST · строки 1870–1870

```
1870 Инициализирует — : CExprCompoundBase(ReserveSubExprNum)
1870 Пустое тело функции.
```

<a id="sym-1594442"></a>

## uLang::CExprMakeMap::GetMapType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1872 · function

```
const CMapType * uLang::CExprMakeMap::GetMapType(const CSemanticProgram & Program) const
```

AST · строки 1872–1875

```
1874 Возвращает &GetResultType(Program)->GetNormalType().AsChecked<CMapType>()
```

<a id="sym-1594443"></a>

## uLang::CExprMakeMap::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1878 · function

```
EAstNodeType uLang::CExprMakeMap::GetNodeType() const
```

AST · строки 1878–1878

```
1878 Возвращает EAstNodeType::Invoke_MakeMap
```

<a id="sym-1594444"></a>

## uLang::CExprMakeMap::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1879 · function

```
CUTF8String uLang::CExprMakeMap::GetErrorDesc() const
```

AST · строки 1879–1879

```
1879 Возвращает "map value"
```

<a id="sym-1594445"></a>

## uLang::CExprMakeMap::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1880 · prototype

```
UE_API bool uLang::CExprMakeMap::CanFail(const CAstPackage * Package) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592501)

<a id="sym-1594446"></a>

## uLang::CExprMakeTuple::GetTupleType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1892 · function

```
const CTupleType * uLang::CExprMakeTuple::GetTupleType(const CSemanticProgram & Program) const
```

AST · строки 1892–1895

```
1894 Возвращает &GetResultType(Program)->GetNormalType().AsChecked<CTupleType>()
```

<a id="sym-1594447"></a>

## uLang::CExprMakeTuple::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1898 · function

```
EAstNodeType uLang::CExprMakeTuple::GetNodeType() const
```

AST · строки 1898–1898

```
1898 Возвращает EAstNodeType::Invoke_MakeTuple
```

<a id="sym-1594448"></a>

## uLang::CExprMakeTuple::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1899 · function

```
CUTF8String uLang::CExprMakeTuple::GetErrorDesc() const
```

AST · строки 1899–1899

```
1899 Возвращает "tuple value"
```

<a id="sym-1594449"></a>

## uLang::CExprMakeRange::CExprMakeRange

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1913 · function

```
uLang::CExprMakeRange::CExprMakeRange(TSRef<CExpressionBase> && Lhs,TSRef<CExpressionBase> && Rhs)
```

AST · строки 1913–1916

```
1914 Инициализирует — : _Lhs(Move(Lhs)) , _Rhs(Move(Rhs))
1916 Пустое тело функции.
```

<a id="sym-1594450"></a>

## uLang::CExprMakeRange::SetLhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1918 · function

```
void uLang::CExprMakeRange::SetLhs(TSRef<CExpressionBase> && Lhs)
```

AST · строки 1918–1918

```
1918 Записывает в _Lhs значение Move(Lhs)
```

<a id="sym-1594451"></a>

## uLang::CExprMakeRange::SetRhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1919 · function

```
void uLang::CExprMakeRange::SetRhs(TSRef<CExpressionBase> && Rhs)
```

AST · строки 1919–1919

```
1919 Записывает в _Rhs значение Move(Rhs)
```

<a id="sym-1594452"></a>

## uLang::CExprMakeRange::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1922 · function

```
EAstNodeType uLang::CExprMakeRange::GetNodeType() const
```

AST · строки 1922–1922

```
1922 Возвращает EAstNodeType::Invoke_MakeRange
```

<a id="sym-1594453"></a>

## uLang::CExprMakeRange::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1923 · function

```
bool uLang::CExprMakeRange::CanFail(const CAstPackage * Package) const
```

AST · строки 1923–1923

```
1923 Возвращает _Lhs->CanFail(Package) || _Rhs->CanFail(Package)
```

<a id="sym-1594454"></a>

## uLang::CExprMakeRange::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1924 · function

```
CUTF8String uLang::CExprMakeRange::GetErrorDesc() const
```

AST · строки 1924–1924

```
1924 Возвращает "range constructor"
```

<a id="sym-1594455"></a>

## uLang::CExprMakeRange::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1927 · function

```
void uLang::CExprMakeRange::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 1927–1931

```
1929 Вызывает Visitor.Visit("Lhs", _Lhs)
1930 Вызывает Visitor.Visit("Rhs", _Rhs)
```

<a id="sym-1594456"></a>

## uLang::CExprInvokeType::CExprInvokeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1946 · prototype

```
UE_API uLang::CExprInvokeType::CExprInvokeType(const CTypeBase * NegativeType,const CTypeBase * PositiveType,bool bIsFallible,TSPtr<CExpressionBase> && TypeAst,TSRef<CExpressionBase> && Argument)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592502)

<a id="sym-1594457"></a>

## uLang::CExprInvokeType::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1949 · prototype

```
UE_API const CExpressionBase * uLang::CExprInvokeType::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592503)

Комментарий исходника

```
~ Begin CExpressionBase interface
```

<a id="sym-1594458"></a>

## uLang::CExprInvokeType::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1950 · function

```
bool uLang::CExprInvokeType::CanFail(const CAstPackage * Package) const
```

AST · строки 1950–1950

```
1950 Возвращает _bIsFallible || _Argument->CanFail(Package)
```

<a id="sym-1594459"></a>

## uLang::CExprInvokeType::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1951 · function

```
EAstNodeType uLang::CExprInvokeType::GetNodeType() const
```

AST · строки 1951–1951

```
1951 Возвращает EAstNodeType::Invoke_Type
```

<a id="sym-1594460"></a>

## uLang::CExprInvokeType::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1952 · function

```
CUTF8String uLang::CExprInvokeType::GetErrorDesc() const
```

AST · строки 1952–1952

```
1952 Возвращает "type invocation"
```

<a id="sym-1594461"></a>

## uLang::CExprInvokeType::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1953 · function

```
void uLang::CExprInvokeType::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 1953–1953

```
1953 Вызывает Visitor.Visit("TypeAst", _TypeAst)
1953 Вызывает Visitor.Visit("Argument", _Argument)
```

<a id="sym-1594462"></a>

## uLang::CExprInvokeType::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1954 · function

```
void uLang::CExprInvokeType::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 1954–1959

```
1956 Вызывает CExpressionBase::VisitImmediates(Visitor)
1957 Вызывает Visitor.VisitImmediate("NegativeType", _NegativeType)
1958 Вызывает Visitor.VisitImmediate("bIsFallible", _bIsFallible)
```

<a id="sym-1594463"></a>

## uLang::CExprPointerToReference::CExprPointerToReference

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1970 · function

```
uLang::CExprPointerToReference::CExprPointerToReference(TSRef<CExpressionBase> && Variable,bool bWritable=true)
```

AST · строки 1970–1974

```
1971 Инициализирует — : CExprUnaryOp(Move(Variable)) , _bWritable(bWritable)
1973 Пустое тело функции.
```

<a id="sym-1594464"></a>

## uLang::CExprPointerToReference::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1977 · function

```
bool uLang::CExprPointerToReference::CanFail(const CAstPackage * Package) const
```

AST · строки 1977–1977

```
1977 Возвращает Operand()->CanFail(Package)
```

<a id="sym-1594465"></a>

## uLang::CExprPointerToReference::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1978 · function

```
EAstNodeType uLang::CExprPointerToReference::GetNodeType() const
```

AST · строки 1978–1978

```
1978 Возвращает EAstNodeType::Invoke_PointerToReference
```

<a id="sym-1594466"></a>

## uLang::CExprPointerToReference::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1979 · function

```
CUTF8String uLang::CExprPointerToReference::GetErrorDesc() const
```

AST · строки 1979–1979

```
1979 Возвращает "pointer to reference"
```

<a id="sym-1594467"></a>

## uLang::CExprPointerToReference::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1980 · prototype

```
UE_API const CTypeBase * uLang::CExprPointerToReference::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592504)

<a id="sym-1594468"></a>

## uLang::CExprSet::CExprSet

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1993 · function

```
uLang::CExprSet::CExprSet(bool bIsLive,TSPtr<CExpressionBase> Operand,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 1993–1996

```
1994 Инициализирует — : CExprSet{bIsLive, nullptr, Move(Operand), VstMappingType}
1995 Пустое тело функции.
```

<a id="sym-1594469"></a>

## uLang::CExprSet::CExprSet

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 1998 · function

```
uLang::CExprSet::CExprSet(bool bIsLive,CCaptureControlScope * LiveScope,TSPtr<CExpressionBase> Operand,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 1998–2003

```
1999 Инициализирует — : CExprUnaryOp{Move(Operand), VstMappingType} , _bIsLive{bIsLive} , _LiveScope{LiveScope}
2002 Пустое тело функции.
```

<a id="sym-1594470"></a>

## uLang::CExprSet::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2005 · function

```
EAstNodeType uLang::CExprSet::GetNodeType() const
```

AST · строки 2005–2005

```
2005 Возвращает EAstNodeType::Invoke_Set
```

<a id="sym-1594471"></a>

## uLang::CExprSet::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2006 · function

```
bool uLang::CExprSet::CanFail(const CAstPackage * Package) const
```

AST · строки 2006–2006

```
2006 Возвращает Operand()->CanFail(Package)
```

<a id="sym-1594472"></a>

## uLang::CExprSet::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2007 · function

```
CUTF8String uLang::CExprSet::GetErrorDesc() const
```

AST · строки 2007–2007

```
2007 Возвращает "set"
```

<a id="sym-1594473"></a>

## uLang::CExprNewPointer::CExprNewPointer

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2022 · function

```
uLang::CExprNewPointer::CExprNewPointer(const CPointerType * PointerType,CCaptureControlScope * LiveScope,TSRef<CExpressionBase> Value)
```

AST · строки 2022–2027

```
2023 Инициализирует — : CExpressionBase(PointerType) , _LiveScope(LiveScope) , _Value(Move(Value))
2026 Пустое тело функции.
```

<a id="sym-1594474"></a>

## uLang::CExprNewPointer::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2030 · function

```
bool uLang::CExprNewPointer::CanFail(const CAstPackage * Package) const
```

Возвращает результат _Value->CanFail с аргументами Package. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2030–2030

```
2030 Возвращает _Value->CanFail(Package)
```

<a id="sym-1594475"></a>

## uLang::CExprNewPointer::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2031 · function

```
EAstNodeType uLang::CExprNewPointer::GetNodeType() const
```

AST · строки 2031–2031

```
2031 Возвращает EAstNodeType::Invoke_NewPointer
```

<a id="sym-1594476"></a>

## uLang::CExprNewPointer::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2032 · function

```
CUTF8String uLang::CExprNewPointer::GetErrorDesc() const
```

AST · строки 2032–2032

```
2032 Возвращает "pointer new"
```

<a id="sym-1594477"></a>

## uLang::CExprNewPointer::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2033 · function

```
void uLang::CExprNewPointer::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.Visit с аргументами "Value", _Value. Сам вызов записан как отдельная инструкция.

AST · строки 2033–2033

```
2033 Вызывает Visitor.Visit("Value", _Value)
```

<a id="sym-1594478"></a>

## uLang::CExprNewPointer::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2034 · function

```
const CExpressionBase * uLang::CExprNewPointer::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

Возвращает результат _Value->FindFirstAsyncSubExpr с аргументами Program. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2034–2034

```
2034 Возвращает _Value->FindFirstAsyncSubExpr(Program)
```

<a id="sym-1594479"></a>

## uLang::CExprReferenceToValue::CExprReferenceToValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2044 · prototype

```
UE_API uLang::CExprReferenceToValue::CExprReferenceToValue(TSPtr<CExpressionBase> Operand)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592505)

<a id="sym-1594480"></a>

## uLang::CExprReferenceToValue::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2047 · function

```
bool uLang::CExprReferenceToValue::CanFail(const CAstPackage * Package) const
```

AST · строки 2047–2047

```
2047 Возвращает Operand()->CanFail(Package)
```

<a id="sym-1594481"></a>

## uLang::CExprReferenceToValue::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2048 · function

```
EAstNodeType uLang::CExprReferenceToValue::GetNodeType() const
```

AST · строки 2048–2048

```
2048 Возвращает EAstNodeType::Invoke_ReferenceToValue
```

<a id="sym-1594482"></a>

## uLang::CExprReferenceToValue::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2049 · function

```
CUTF8String uLang::CExprReferenceToValue::GetErrorDesc() const
```

AST · строки 2049–2049

```
2049 Возвращает "convert reference to value"
```

<a id="sym-1594483"></a>

## uLang::CExprCodeBlock::CExprCodeBlock

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2065 · function

```
uLang::CExprCodeBlock::CExprCodeBlock(int32_t ReserveSubExprNum=0)
```

AST · строки 2065–2065

```
2065 Инициализирует — : CExprCompoundBase(ReserveSubExprNum)
2065 Пустое тело функции.
```

<a id="sym-1594484"></a>

## uLang::CExprCodeBlock::CExprCodeBlock

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2066 · function

```
uLang::CExprCodeBlock::CExprCodeBlock(TArray<TSRef<CExpressionBase>> && SubExprs)
```

AST · строки 2066–2066

```
2066 Инициализирует — : CExprCompoundBase(Move(SubExprs))
2066 Пустое тело функции.
```

<a id="sym-1594485"></a>

## uLang::CExprCodeBlock::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2068 · function

```
EAstNodeType uLang::CExprCodeBlock::GetNodeType() const
```

AST · строки 2068–2068

```
2068 Возвращает EAstNodeType::Flow_CodeBlock
```

<a id="sym-1594486"></a>

## uLang::CExprCodeBlock::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2069 · function

```
CUTF8String uLang::CExprCodeBlock::GetErrorDesc() const
```

AST · строки 2069–2069

```
2069 Возвращает "code block"
```

<a id="sym-1594487"></a>

## uLang::CExprCodeBlock::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2070 · prototype

```
UE_API const CTypeBase * uLang::CExprCodeBlock::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592506)

<a id="sym-1594488"></a>

## uLang::CExprLet::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2076 · function

```
EAstNodeType uLang::CExprLet::GetNodeType() const
```

AST · строки 2076–2076

```
2076 Возвращает EAstNodeType::Flow_Let
```

<a id="sym-1594489"></a>

## uLang::CExprLet::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2077 · function

```
CUTF8String uLang::CExprLet::GetErrorDesc() const
```

AST · строки 2077–2077

```
2077 Возвращает "let"
```

<a id="sym-1594490"></a>

## uLang::CExprLet::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2078 · prototype

```
UE_API const CTypeBase * uLang::CExprLet::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592507)

<a id="sym-1594491"></a>

## uLang::CExprReturn::CExprReturn

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2088 · function

```
uLang::CExprReturn::CExprReturn()
```

AST · строки 2088–2088

```
2088 Пустое тело функции.
```

<a id="sym-1594492"></a>

## uLang::CExprReturn::CExprReturn

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2089 · function

```
uLang::CExprReturn::CExprReturn(TSPtr<CExpressionBase> && Result,const CFunction * Function=nullptr)
```

AST · строки 2089–2093

```
2091 Вызывает SetResult(Move(Result))
2092 Вызывает SetFunction(Function)
```

<a id="sym-1594493"></a>

## uLang::CExprReturn::Result

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2095 · function

```
const TSPtr<CExpressionBase> & uLang::CExprReturn::Result() const
```

Границы Ctags · строки 2095–2095

```
2095 Возвращает _Result
```

<a id="sym-1594494"></a>

## uLang::CExprReturn::SetResult

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2096 · function

```
void uLang::CExprReturn::SetResult(TSPtr<CExpressionBase> && Result)
```

AST · строки 2096–2096

```
2096 Записывает в _Result значение Move(Result)
```

<a id="sym-1594495"></a>

## uLang::CExprReturn::Function

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2098 · function

```
const CFunction * uLang::CExprReturn::Function() const
```

AST · строки 2098–2098

```
2098 Возвращает _Function
```

<a id="sym-1594496"></a>

## uLang::CExprReturn::SetFunction

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2099 · function

```
void uLang::CExprReturn::SetFunction(const CFunction * Function)
```

Выполняет присваивание _Function из Function. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2099–2099

```
2099 Записывает в _Function значение Function
```

<a id="sym-1594497"></a>

## uLang::CExprReturn::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2101 · function

```
const CExpressionBase * uLang::CExprReturn::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

AST · строки 2101–2101

```
2101 Возвращает _Result.IsValid() ? _Result->FindFirstAsyncSubExpr(Program) : nullptr
```

<a id="sym-1594498"></a>

## uLang::CExprReturn::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2102 · function

```
bool uLang::CExprReturn::CanFail(const CAstPackage * Package) const
```

AST · строки 2102–2102

```
2102 Возвращает _Result.IsValid() && _Result->CanFail(Package)
```

<a id="sym-1594499"></a>

## uLang::CExprReturn::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2103 · function

```
EAstNodeType uLang::CExprReturn::GetNodeType() const
```

AST · строки 2103–2103

```
2103 Возвращает EAstNodeType::Flow_Return
```

<a id="sym-1594500"></a>

## uLang::CExprReturn::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2104 · function

```
CUTF8String uLang::CExprReturn::GetErrorDesc() const
```

AST · строки 2104–2104

```
2104 Возвращает "return"
```

<a id="sym-1594501"></a>

## uLang::CExprReturn::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2105 · prototype

```
UE_API const CTypeBase * uLang::CExprReturn::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592508)

<a id="sym-1594502"></a>

## uLang::CExprReturn::MayHaveAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2106 · function

```
bool uLang::CExprReturn::MayHaveAttributes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2106–2106

```
2106 Возвращает true
```

<a id="sym-1594503"></a>

## uLang::CExprReturn::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2108 · function

```
void uLang::CExprReturn::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.Visit с аргументами "Result", _Result. Сам вызов записан как отдельная инструкция.

AST · строки 2108–2108

```
2108 Вызывает Visitor.Visit("Result", _Result)
```

<a id="sym-1594504"></a>

## uLang::CExprIf::CExprIf

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2127 · function

```
uLang::CExprIf::CExprIf(TSRef<CExprCodeBlock> && Condition,TSPtr<CExpressionBase> && ThenClause,TSPtr<CExpressionBase> && ElseClause=nullptr)
```

AST · строки 2127–2131

```
2128 Инициализирует — : _Condition(Move(Condition)) , _ThenClause(Move(ThenClause)) , _ElseClause(Move(ElseClause))
2131 Пустое тело функции.
```

<a id="sym-1594505"></a>

## uLang::CExprIf::GetCondition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2133 · function

```
const TSRef<CExprCodeBlock> & uLang::CExprIf::GetCondition() const
```

Границы Ctags · строки 2133–2133

```
2133 Возвращает _Condition
```

<a id="sym-1594506"></a>

## uLang::CExprIf::SetCondition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2134 · function

```
void uLang::CExprIf::SetCondition(TSRef<CExprCodeBlock> && Condition)
```

AST · строки 2134–2134

```
2134 Записывает в _Condition значение Move(Condition)
```

<a id="sym-1594507"></a>

## uLang::CExprIf::GetThenClause

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2136 · function

```
const TSPtr<CExpressionBase> & uLang::CExprIf::GetThenClause() const
```

Границы Ctags · строки 2136–2136

```
2136 Возвращает _ThenClause
```

<a id="sym-1594508"></a>

## uLang::CExprIf::SetThenClause

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2137 · function

```
void uLang::CExprIf::SetThenClause(TSPtr<CExpressionBase> && ThenClause)
```

AST · строки 2137–2137

```
2137 Записывает в _ThenClause значение Move(ThenClause)
```

<a id="sym-1594509"></a>

## uLang::CExprIf::GetElseClause

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2139 · function

```
const TSPtr<CExpressionBase> & uLang::CExprIf::GetElseClause() const
```

Границы Ctags · строки 2139–2139

```
2139 Возвращает _ElseClause
```

<a id="sym-1594510"></a>

## uLang::CExprIf::SetElseClause

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2140 · function

```
void uLang::CExprIf::SetElseClause(TSPtr<CExpressionBase> && ElseClause)
```

AST · строки 2140–2140

```
2140 Записывает в _ElseClause значение Move(ElseClause)
```

<a id="sym-1594511"></a>

## uLang::CExprIf::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2142 · prototype

```
UE_API const CExpressionBase * uLang::CExprIf::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592509)

<a id="sym-1594512"></a>

## uLang::CExprIf::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2143 · prototype

```
UE_API bool uLang::CExprIf::CanFail(const CAstPackage * Package) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592510)

<a id="sym-1594513"></a>

## uLang::CExprIf::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2144 · function

```
EAstNodeType uLang::CExprIf::GetNodeType() const
```

AST · строки 2144–2144

```
2144 Возвращает EAstNodeType::Flow_If
```

<a id="sym-1594514"></a>

## uLang::CExprIf::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2145 · function

```
CUTF8String uLang::CExprIf::GetErrorDesc() const
```

AST · строки 2145–2145

```
2145 Возвращает "if"
```

<a id="sym-1594515"></a>

## uLang::CExprIf::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2146 · function

```
void uLang::CExprIf::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 2146–2146

```
2146 Вызывает Visitor.Visit("Condition", _Condition)
2146 Вызывает Visitor.Visit("ThenClause", _ThenClause)
2146 Вызывает Visitor.Visit("ElseClause", _ElseClause)
```

<a id="sym-1594516"></a>

## uLang::CExprIf::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2147 · function

```
void uLang::CExprIf::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 2147–2147

```
2147 Вызывает CExpressionBase::VisitImmediates(Visitor)
2147 Вызывает Visitor.VisitImmediate("bIsFilter", _bIsFilter)
```

<a id="sym-1594517"></a>

## uLang::CExprIteration::CExprIteration

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2166 · function

```
uLang::CExprIteration::CExprIteration()
```

AST · строки 2166–2166

```
2166 Пустое тело функции.
```

<a id="sym-1594518"></a>

## uLang::CExprIteration::CExprIteration

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2167 · function

```
uLang::CExprIteration::CExprIteration(TSPtr<CExprCodeBlock> && Filters)
```

AST · строки 2167–2167

```
2167 Инициализирует — : _Filters(Move(Filters))
2167 Пустое тело функции.
```

<a id="sym-1594519"></a>

## uLang::CExprIteration::SetBody

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2169 · function

```
void uLang::CExprIteration::SetBody(TSPtr<CExpressionBase> && Body)
```

AST · строки 2169–2169

```
2169 Записывает в _Body значение Move(Body)
```

<a id="sym-1594520"></a>

## uLang::CExprIteration::AddFilter

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2170 · function

```
void uLang::CExprIteration::AddFilter(TSRef<CExpressionBase> && Filter)
```

AST · строки 2170–2173

```
2171 Вызывает ULANG_ENSUREF(_Filters, "Filters must be initialized before calling AddFilter.")
2172 Вызывает _Filters->AppendSubExpr(Filter)
```

<a id="sym-1594521"></a>

## uLang::CExprIteration::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2175 · prototype

```
UE_API const CExpressionBase * uLang::CExprIteration::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592511)

<a id="sym-1594522"></a>

## uLang::CExprIteration::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2176 · function

```
bool uLang::CExprIteration::CanFail(const CAstPackage * Package) const
```

AST · строки 2176–2176

```
2176 Возвращает _Body && _Body->CanFail(Package)
```

<a id="sym-1594523"></a>

## uLang::CExprIteration::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2177 · function

```
EAstNodeType uLang::CExprIteration::GetNodeType() const
```

AST · строки 2177–2177

```
2177 Возвращает EAstNodeType::Flow_Iteration
```

<a id="sym-1594524"></a>

## uLang::CExprIteration::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2178 · function

```
CUTF8String uLang::CExprIteration::GetErrorDesc() const
```

AST · строки 2178–2178

```
2178 Возвращает "for"
```

<a id="sym-1594525"></a>

## uLang::CExprIteration::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2179 · function

```
void uLang::CExprIteration::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 2179–2179

```
2179 Вызывает Visitor.Visit("Filters", _Filters)
2179 Вызывает Visitor.Visit("Body", _Body)
```

<a id="sym-1594526"></a>

## uLang::CExprFirst::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2194 · function

```
bool uLang::CExprFirst::CanFail(const CAstPackage * Package) const
```

AST · строки 2194–2194

```
2194 Возвращает !_Filters || _Filters->CanFail(Package) || (_Body && _Body->CanFail(Package))
```

<a id="sym-1594527"></a>

## uLang::CExprFirst::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2195 · function

```
CUTF8String uLang::CExprFirst::GetErrorDesc() const
```

AST · строки 2195–2195

```
2195 Возвращает "first(:){}"
```

<a id="sym-1594528"></a>

## uLang::CExprFirst::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2196 · function

```
EAstNodeType uLang::CExprFirst::GetNodeType() const
```

AST · строки 2196–2196

```
2196 Возвращает EAstNodeType::Flow_First
```

<a id="sym-1594529"></a>

## uLang::CExprConcurrentIteratedBase::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2205 · function

```
const CExpressionBase * uLang::CExprConcurrentIteratedBase::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2205–2205

```
2205 Возвращает this
```

<a id="sym-1594530"></a>

## uLang::CExprSyncIterated::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2215 · function

```
CUTF8String uLang::CExprSyncIterated::GetErrorDesc() const
```

AST · строки 2215–2215

```
2215 Возвращает "sync(:){}"
```

<a id="sym-1594531"></a>

## uLang::CExprSyncIterated::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2216 · function

```
EAstNodeType uLang::CExprSyncIterated::GetNodeType() const
```

AST · строки 2216–2216

```
2216 Возвращает EAstNodeType::Concurrent_SyncIterated
```

<a id="sym-1594532"></a>

## uLang::CExprRushIterated::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2226 · function

```
CUTF8String uLang::CExprRushIterated::GetErrorDesc() const
```

AST · строки 2226–2226

```
2226 Возвращает "rush(:){}"
```

<a id="sym-1594533"></a>

## uLang::CExprRushIterated::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2227 · function

```
EAstNodeType uLang::CExprRushIterated::GetNodeType() const
```

AST · строки 2227–2227

```
2227 Возвращает EAstNodeType::Concurrent_RushIterated
```

<a id="sym-1594534"></a>

## uLang::CExprRaceIterated::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2237 · function

```
CUTF8String uLang::CExprRaceIterated::GetErrorDesc() const
```

AST · строки 2237–2237

```
2237 Возвращает "race(:){}"
```

<a id="sym-1594535"></a>

## uLang::CExprRaceIterated::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2238 · function

```
EAstNodeType uLang::CExprRaceIterated::GetNodeType() const
```

AST · строки 2238–2238

```
2238 Возвращает EAstNodeType::Concurrent_RaceIterated
```

<a id="sym-1594536"></a>

## uLang::CExprTypeFormer::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2250 · function

```
const CExpressionBase * uLang::CExprTypeFormer::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2250–2250

```
2250 Возвращает nullptr
```

<a id="sym-1594537"></a>

## uLang::CExprTypeFormer::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2251 · function

```
const CTypeBase * uLang::CExprTypeFormer::GetResultType(const CSemanticProgram & Program) const
```

AST · строки 2251–2251

```
2251 Возвращает _TypeType
```

<a id="sym-1594538"></a>

## uLang::CExprTypeFormer::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2252 · function

```
void uLang::CExprTypeFormer::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 2252–2252

```
2252 Вызывает CExpressionBase::VisitImmediates(Visitor)
2252 Вызывает Visitor.VisitImmediate("TypeType", _TypeType)
```

<a id="sym-1594539"></a>

## uLang::CExprUnaryTypeFormer::CExprUnaryTypeFormer

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2260 · function

```
uLang::CExprUnaryTypeFormer::CExprUnaryTypeFormer(TSRef<CExpressionBase> && InnerTypeAst)
```

AST · строки 2260–2260

```
2260 Инициализирует — : _InnerTypeAst(Move(InnerTypeAst))
2260 Пустое тело функции.
```

<a id="sym-1594540"></a>

## uLang::CExprUnaryTypeFormer::GetInnerTypeAst

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2262 · function

```
const TSRef<CExpressionBase> & uLang::CExprUnaryTypeFormer::GetInnerTypeAst() const
```

Границы Ctags · строки 2262–2262

```
2262 Возвращает _InnerTypeAst
```

<a id="sym-1594541"></a>

## uLang::CExprUnaryTypeFormer::SetInnerTypeAst

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2263 · function

```
void uLang::CExprUnaryTypeFormer::SetInnerTypeAst(TSRef<CExpressionBase> && InnerTypeAst)
```

AST · строки 2263–2263

```
2263 Записывает в _InnerTypeAst значение Move(InnerTypeAst)
```

<a id="sym-1594542"></a>

## uLang::CExprUnaryTypeFormer::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2266 · function

```
const CExpressionBase * uLang::CExprUnaryTypeFormer::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

Возвращает результат _InnerTypeAst->FindFirstAsyncSubExpr с аргументами Program. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2266–2266

```
2266 Возвращает _InnerTypeAst->FindFirstAsyncSubExpr(Program)
```

<a id="sym-1594543"></a>

## uLang::CExprUnaryTypeFormer::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2269 · function

```
void uLang::CExprUnaryTypeFormer::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.Visit с аргументами "InnerTypeAst", _InnerTypeAst. Сам вызов записан как отдельная инструкция.

AST · строки 2269–2269

```
2269 Вызывает Visitor.Visit("InnerTypeAst", _InnerTypeAst)
```

<a id="sym-1594544"></a>

## uLang::CExprArrayTypeFormer::CExprArrayTypeFormer

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2281 · function

```
uLang::CExprArrayTypeFormer::CExprArrayTypeFormer(TSRef<CExpressionBase> && InnerTypeAst)
```

AST · строки 2281–2281

```
2281 Инициализирует — : CExprUnaryTypeFormer(Move(InnerTypeAst))
2281 Пустое тело функции.
```

<a id="sym-1594545"></a>

## uLang::CExprArrayTypeFormer::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2283 · function

```
EAstNodeType uLang::CExprArrayTypeFormer::GetNodeType() const
```

AST · строки 2283–2283

```
2283 Возвращает EAstNodeType::Invoke_ArrayFormer
```

<a id="sym-1594546"></a>

## uLang::CExprArrayTypeFormer::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2284 · function

```
CUTF8String uLang::CExprArrayTypeFormer::GetErrorDesc() const
```

AST · строки 2284–2284

```
2284 Возвращает "array type"
```

<a id="sym-1594547"></a>

## uLang::CExprArrayTypeFormer::GetArrayType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2286 · function

```
const CArrayType * uLang::CExprArrayTypeFormer::GetArrayType() const
```

AST · строки 2286–2290

```
2288 Вызывает ULANG_ASSERTF(_TypeType, "GetArrayType called on unanalyzed expression")
2289 Возвращает &_TypeType->PositiveType()->GetNormalType().AsChecked<CArrayType>()
```

<a id="sym-1594548"></a>

## uLang::CExprGeneratorTypeFormer::CExprGeneratorTypeFormer

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2298 · function

```
uLang::CExprGeneratorTypeFormer::CExprGeneratorTypeFormer(TSRef<CExpressionBase> && InnerTypeAst)
```

AST · строки 2298–2298

```
2298 Инициализирует — : CExprUnaryTypeFormer(Move(InnerTypeAst))
2298 Пустое тело функции.
```

<a id="sym-1594549"></a>

## uLang::CExprGeneratorTypeFormer::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2300 · function

```
EAstNodeType uLang::CExprGeneratorTypeFormer::GetNodeType() const
```

AST · строки 2300–2300

```
2300 Возвращает EAstNodeType::Invoke_GeneratorFormer
```

<a id="sym-1594550"></a>

## uLang::CExprGeneratorTypeFormer::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2301 · function

```
CUTF8String uLang::CExprGeneratorTypeFormer::GetErrorDesc() const
```

AST · строки 2301–2301

```
2301 Возвращает "generator(..)"
```

<a id="sym-1594551"></a>

## uLang::CExprGeneratorTypeFormer::GetGeneratorType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2303 · function

```
const CGeneratorType * uLang::CExprGeneratorTypeFormer::GetGeneratorType() const
```

AST · строки 2303–2307

```
2305 Вызывает ULANG_ASSERTF(_TypeType, "GetGeneratorType called on unanalyzed expression")
2306 Возвращает &_TypeType->PositiveType()->GetNormalType().AsChecked<CGeneratorType>()
```

<a id="sym-1594552"></a>

## uLang::CExprMapTypeFormer::CExprMapTypeFormer

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2314 · function

```
uLang::CExprMapTypeFormer::CExprMapTypeFormer(TArray<TSRef<CExpressionBase>> && KeyTypeAsts,TSRef<CExpressionBase> && ValueTypeAst)
```

AST · строки 2314–2318

```
2315 Инициализирует — : CExprTypeFormer() , _KeyTypeAsts(KeyTypeAsts) , _ValueTypeAst(ValueTypeAst)
2318 Пустое тело функции.
```

<a id="sym-1594553"></a>

## uLang::CExprMapTypeFormer::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2320 · function

```
EAstNodeType uLang::CExprMapTypeFormer::GetNodeType() const
```

AST · строки 2320–2320

```
2320 Возвращает EAstNodeType::Invoke_MapFormer
```

<a id="sym-1594554"></a>

## uLang::CExprMapTypeFormer::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2321 · function

```
CUTF8String uLang::CExprMapTypeFormer::GetErrorDesc() const
```

AST · строки 2321–2321

```
2321 Возвращает "map type"
```

<a id="sym-1594555"></a>

## uLang::CExprMapTypeFormer::KeyTypeAsts

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2323 · function

```
const TArray<TSRef<CExpressionBase>> & uLang::CExprMapTypeFormer::KeyTypeAsts() const
```

Границы Ctags · строки 2323–2323

```
2323 Возвращает _KeyTypeAsts
```

<a id="sym-1594556"></a>

## uLang::CExprMapTypeFormer::SetKeyTypeAst

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2324 · function

```
void uLang::CExprMapTypeFormer::SetKeyTypeAst(TSRef<CExpressionBase> && KeyTypeAst,int32_t Index)
```

AST · строки 2324–2324

```
2324 Записывает в _KeyTypeAsts[Index] значение Move(KeyTypeAst)
```

<a id="sym-1594557"></a>

## uLang::CExprMapTypeFormer::ValueTypeAst

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2326 · function

```
const TSRef<CExpressionBase> & uLang::CExprMapTypeFormer::ValueTypeAst() const
```

Границы Ctags · строки 2326–2326

```
2326 Возвращает _ValueTypeAst
```

<a id="sym-1594558"></a>

## uLang::CExprMapTypeFormer::SetValueTypeAst

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2327 · function

```
void uLang::CExprMapTypeFormer::SetValueTypeAst(TSRef<CExpressionBase> && ValueTypeAst)
```

AST · строки 2327–2327

```
2327 Записывает в _ValueTypeAst значение Move(ValueTypeAst)
```

<a id="sym-1594559"></a>

## uLang::CExprMapTypeFormer::GetMapType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2329 · function

```
const CMapType * uLang::CExprMapTypeFormer::GetMapType() const
```

AST · строки 2329–2333

```
2331 Вызывает ULANG_ASSERTF(_TypeType, "GetMapType called on unanalyzed expression")
2332 Возвращает &_TypeType->PositiveType()->GetNormalType().AsChecked<CMapType>()
```

<a id="sym-1594560"></a>

## uLang::CExprMapTypeFormer::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2336 · prototype

```
UE_API const CExpressionBase * uLang::CExprMapTypeFormer::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592498)

Комментарий исходника

```
CExpressionBase interface.
```

<a id="sym-1594561"></a>

## uLang::CExprMapTypeFormer::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2339 · function

```
void uLang::CExprMapTypeFormer::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 2339–2339

```
2339 Вызывает Visitor.VisitArray("KeyTypeAsts", _KeyTypeAsts)
2339 Вызывает Visitor.Visit("ValueTypeAst", _ValueTypeAst)
```

<a id="sym-1594562"></a>

## uLang::CExprOptionTypeFormer::CExprOptionTypeFormer

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2351 · function

```
uLang::CExprOptionTypeFormer::CExprOptionTypeFormer(TSRef<CExpressionBase> && InnerTypeAst)
```

AST · строки 2351–2351

```
2351 Инициализирует — : CExprUnaryTypeFormer(Move(InnerTypeAst))
2351 Пустое тело функции.
```

<a id="sym-1594563"></a>

## uLang::CExprOptionTypeFormer::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2353 · function

```
EAstNodeType uLang::CExprOptionTypeFormer::GetNodeType() const
```

AST · строки 2353–2353

```
2353 Возвращает EAstNodeType::Invoke_OptionFormer
```

<a id="sym-1594564"></a>

## uLang::CExprOptionTypeFormer::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2354 · function

```
CUTF8String uLang::CExprOptionTypeFormer::GetErrorDesc() const
```

AST · строки 2354–2354

```
2354 Возвращает "option type"
```

<a id="sym-1594565"></a>

## uLang::CExprOptionTypeFormer::GetOptionType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2356 · function

```
const COptionType * uLang::CExprOptionTypeFormer::GetOptionType() const
```

AST · строки 2356–2360

```
2358 Вызывает ULANG_ASSERTF(_TypeType, "GetOptionType called on unanalyzed expression")
2359 Возвращает &_TypeType->NegativeType()->GetNormalType().AsChecked<COptionType>()
```

<a id="sym-1594566"></a>

## uLang::CExprSubtype::CExprSubtype

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2367 · function

```
uLang::CExprSubtype::CExprSubtype(TSRef<CExpressionBase> && InnerTypeAst)
```

AST · строки 2367–2367

```
2367 Инициализирует — : CExprUnaryTypeFormer(Move(InnerTypeAst))
2367 Пустое тело функции.
```

<a id="sym-1594567"></a>

## uLang::CExprSubtype::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2369 · function

```
EAstNodeType uLang::CExprSubtype::GetNodeType() const
```

AST · строки 2369–2369

```
2369 Возвращает EAstNodeType::Invoke_Subtype
```

<a id="sym-1594568"></a>

## uLang::CExprSubtype::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2370 · prototype

```
CUTF8String uLang::CExprSubtype::GetErrorDesc() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592499)

<a id="sym-1594569"></a>

## uLang::CExprSubtype::GetSubtypeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2372 · prototype

```
UE_API const CTypeType & uLang::CExprSubtype::GetSubtypeType() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592500)

<a id="sym-1594570"></a>

## uLang::CExprTupleType::CExprTupleType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2382 · function

```
uLang::CExprTupleType::CExprTupleType(int32_t ReserveTypeExprNum=0)
```

Передаёт управление _ElementTypeExprs.Reserve с аргументами ReserveTypeExprNum. Сам вызов записан как отдельная инструкция.

AST · строки 2382–2382

```
2382 Вызывает _ElementTypeExprs.Reserve(ReserveTypeExprNum)
```

<a id="sym-1594571"></a>

## uLang::CExprTupleType::GetElementTypeExprs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2384 · function

```
const TSPtrArray<CExpressionBase> & uLang::CExprTupleType::GetElementTypeExprs() const
```

Границы Ctags · строки 2384–2384

```
2384 Возвращает _ElementTypeExprs
```

<a id="sym-1594572"></a>

## uLang::CExprTupleType::GetElementTypeExprs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2385 · function

```
TSPtrArray<CExpressionBase> & uLang::CExprTupleType::GetElementTypeExprs()
```

Границы Ctags · строки 2385–2385

```
2385 Возвращает _ElementTypeExprs
```

<a id="sym-1594573"></a>

## uLang::CExprTupleType::ReplaceElementTypeExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2386 · function

```
void uLang::CExprTupleType::ReplaceElementTypeExpr(TSPtr<CExpressionBase> && TypeExpr,int32_t Index)
```

AST · строки 2386–2390

```
2388 Вызывает ULANG_ASSERTF(Index >= 0 && Index < _ElementTypeExprs.Num(), "Replacing invalid subexpression index")
2389 Вызывает _ElementTypeExprs.ReplaceAt(Move(TypeExpr), Index)
```

<a id="sym-1594574"></a>

## uLang::CExprTupleType::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2392 · function

```
EAstNodeType uLang::CExprTupleType::GetNodeType() const
```

AST · строки 2392–2392

```
2392 Возвращает EAstNodeType::Invoke_TupleType
```

<a id="sym-1594575"></a>

## uLang::CExprTupleType::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2393 · function

```
CUTF8String uLang::CExprTupleType::GetErrorDesc() const
```

AST · строки 2393–2393

```
2393 Возвращает "tuple(..)"
```

<a id="sym-1594576"></a>

## uLang::CExprTupleType::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2394 · function

```
void uLang::CExprTupleType::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.VisitArray с аргументами "ElemTypeExprs", _ElementTypeExprs. Сам вызов записан как отдельная инструкция.

AST · строки 2394–2394

```
2394 Вызывает Visitor.VisitArray("ElemTypeExprs", _ElementTypeExprs)
```

<a id="sym-1594577"></a>

## uLang::CExprTupleType::GetTupleType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2396 · function

```
const CTupleType * uLang::CExprTupleType::GetTupleType() const
```

AST · строки 2396–2400

```
2398 Вызывает ULANG_ASSERTF(_TypeType, "GetTupleType called on unanalyzed expression")
2399 Возвращает &_TypeType->PositiveType()->GetNormalType().AsChecked<CTupleType>()
```

<a id="sym-1594578"></a>

## uLang::CExprArrow::CExprArrow

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2415 · function

```
uLang::CExprArrow::CExprArrow(TSRef<CExpressionBase> && Domain,TSRef<CExpressionBase> && Range)
```

AST · строки 2415–2418

```
2416 Инициализирует — : _Domain(Move(Domain)) , _Range(Move(Range))
2418 Пустое тело функции.
```

<a id="sym-1594579"></a>

## uLang::CExprArrow::Domain

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2420 · function

```
const TSRef<CExpressionBase> & uLang::CExprArrow::Domain() const
```

Границы Ctags · строки 2420–2420

```
2420 Возвращает _Domain
```

<a id="sym-1594580"></a>

## uLang::CExprArrow::Range

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2421 · function

```
const TSRef<CExpressionBase> & uLang::CExprArrow::Range() const
```

Границы Ctags · строки 2421–2421

```
2421 Возвращает _Range
```

<a id="sym-1594581"></a>

## uLang::CExprArrow::SetDomain

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2423 · function

```
void uLang::CExprArrow::SetDomain(TSRef<CExpressionBase> && NewDomain)
```

AST · строки 2423–2423

```
2423 Записывает в _Domain значение Move(NewDomain)
```

<a id="sym-1594582"></a>

## uLang::CExprArrow::SetRange

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2424 · function

```
void uLang::CExprArrow::SetRange(TSRef<CExpressionBase> && NewRange)
```

AST · строки 2424–2424

```
2424 Записывает в _Range значение Move(NewRange)
```

<a id="sym-1594583"></a>

## uLang::CExprArrow::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2426 · function

```
EAstNodeType uLang::CExprArrow::GetNodeType() const
```

AST · строки 2426–2426

```
2426 Возвращает EAstNodeType::Invoke_Arrow
```

<a id="sym-1594584"></a>

## uLang::CExprArrow::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2427 · function

```
CUTF8String uLang::CExprArrow::GetErrorDesc() const
```

AST · строки 2427–2427

```
2427 Возвращает "function type"
```

<a id="sym-1594585"></a>

## uLang::CExprArrow::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2428 · function

```
void uLang::CExprArrow::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 2428–2428

```
2428 Вызывает Visitor.Visit("Domain", _Domain)
2428 Вызывает Visitor.Visit("Range", _Range)
```

<a id="sym-1594586"></a>

## uLang::CExprArrow::GetFunctionType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2430 · function

```
const CFunctionType * uLang::CExprArrow::GetFunctionType() const
```

AST · строки 2430–2434

```
2432 Вызывает ULANG_ASSERTF(_TypeType, "GetFunctionType called on unanalyzed expression")
2433 Возвращает &_TypeType->PositiveType()->GetNormalType().AsChecked<CFunctionType>()
```

<a id="sym-1594587"></a>

## uLang::CExprArchetypeInstantiation::CExprArchetypeInstantiation

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2448 · prototype

```
UE_API uLang::CExprArchetypeInstantiation::CExprArchetypeInstantiation(TSRef<CExpressionBase> && ClassAst,CExprMacroCall::CClause && BodyAst,const CTypeBase * ResultType,const bool bIsDynamicConcreteType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592520)

<a id="sym-1594588"></a>

## uLang::CExprArchetypeInstantiation::GetClassOrInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2450 · prototype

```
UE_API const CNominalType * uLang::CExprArchetypeInstantiation::GetClassOrInterface(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592521)

<a id="sym-1594589"></a>

## uLang::CExprArchetypeInstantiation::Arguments

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2452 · function

```
const TSRefArray<CExpressionBase> & uLang::CExprArchetypeInstantiation::Arguments() const
```

Границы Ctags · строки 2452–2452

```
2452 Возвращает _Arguments
```

<a id="sym-1594590"></a>

## uLang::CExprArchetypeInstantiation::AppendArgument

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2454 · function

```
int32_t uLang::CExprArchetypeInstantiation::AppendArgument(TSRef<CExpressionBase> && Argument)
```

AST · строки 2454–2457

```
2456 Возвращает _Arguments.Add(Move(Argument))
```

<a id="sym-1594591"></a>

## uLang::CExprArchetypeInstantiation::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2459 · function

```
bool uLang::CExprArchetypeInstantiation::CanFail(const CAstPackage * Package) const
```

AST · строки 2459–2469

```
2461 Перебор — for (const auto& Argument : _Arguments)
2463   Если (Argument->CanFail(Package))
2465     Возвращает true
2468 Возвращает false
```

<a id="sym-1594592"></a>

## uLang::CExprArchetypeInstantiation::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2471 · function

```
EAstNodeType uLang::CExprArchetypeInstantiation::GetNodeType() const
```

AST · строки 2471–2471

```
2471 Возвращает EAstNodeType::Invoke_ArchetypeInstantiation
```

<a id="sym-1594593"></a>

## uLang::CExprArchetypeInstantiation::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2473 · function

```
CUTF8String uLang::CExprArchetypeInstantiation::GetErrorDesc() const
```

AST · строки 2473–2473

```
2473 Возвращает "archetype constructor"
```

<a id="sym-1594594"></a>

## uLang::CExprArchetypeInstantiation::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2475 · function

```
void uLang::CExprArchetypeInstantiation::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 2475–2485

```
2477 Вызывает Visitor.Visit("ClassAst", _ClassAst)
2478 Вызывает Visitor.VisitArray("BodyAstExprs", _BodyAst.Exprs())
2479 Вызывает Visitor.BeginArray("Arguments", _Arguments.Num())
2480 Перебор — for(const TSRef<CExpressionBase>& Argument : _Arguments)
2482   Вызывает Visitor.VisitElement(Argument)
2484 Вызывает Visitor.EndArray()
```

<a id="sym-1594595"></a>

## uLang::CExprArchetypeInstantiation::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2487 · function

```
void uLang::CExprArchetypeInstantiation::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 2487–2492

```
2489 Вызывает CExpressionBase::VisitImmediates(Visitor)
2490 Вызывает Visitor.VisitImmediate("BodyAstTag", MacroClauseTagAsCString(_BodyAst.Tag()))
2491 Вызывает Visitor.VisitImmediate("BodyAstForm", MacroClauseFormAsCString(_BodyAst.Form()))
```

<a id="sym-1594596"></a>

## uLang::CExprConcurrentBlockBase::CExprConcurrentBlockBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2509 · function

```
uLang::CExprConcurrentBlockBase::CExprConcurrentBlockBase(int32_t ReserveSubExprNum=0)
```

AST · строки 2509–2509

```
2509 Инициализирует — : CExprCompoundBase(ReserveSubExprNum)
2509 Пустое тело функции.
```

<a id="sym-1594597"></a>

## uLang::CExprConcurrentBlockBase::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2511 · function

```
const CExpressionBase * uLang::CExprConcurrentBlockBase::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2511–2511

```
2511 Возвращает this
```

<a id="sym-1594598"></a>

## uLang::CExprSync::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2525 · function

```
EAstNodeType uLang::CExprSync::GetNodeType() const
```

AST · строки 2525–2525

```
2525 Возвращает EAstNodeType::Concurrent_Sync
```

<a id="sym-1594599"></a>

## uLang::CExprSync::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2526 · function

```
CUTF8String uLang::CExprSync::GetErrorDesc() const
```

AST · строки 2526–2526

```
2526 Возвращает "sync{}"
```

<a id="sym-1594600"></a>

## uLang::CExprRace::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2540 · function

```
EAstNodeType uLang::CExprRace::GetNodeType() const
```

AST · строки 2540–2540

```
2540 Возвращает EAstNodeType::Concurrent_Race
```

<a id="sym-1594601"></a>

## uLang::CExprRace::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2541 · function

```
CUTF8String uLang::CExprRace::GetErrorDesc() const
```

AST · строки 2541–2541

```
2541 Возвращает "race{}"
```

<a id="sym-1594602"></a>

## uLang::CExprRush::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2556 · function

```
EAstNodeType uLang::CExprRush::GetNodeType() const
```

AST · строки 2556–2556

```
2556 Возвращает EAstNodeType::Concurrent_Rush
```

<a id="sym-1594603"></a>

## uLang::CExprRush::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2557 · function

```
CUTF8String uLang::CExprRush::GetErrorDesc() const
```

AST · строки 2557–2557

```
2557 Возвращает "rush{}"
```

<a id="sym-1594604"></a>

## uLang::CExprSubBlockBase::SetExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2572 · function

```
void uLang::CExprSubBlockBase::SetExpr(TSPtr<CExpressionBase> && Expr)
```

AST · строки 2572–2572

```
2572 Записывает в _BlockExpr значение Move(Expr)
```

<a id="sym-1594605"></a>

## uLang::CExprSubBlockBase::Expr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2573 · function

```
const TSPtr<CExpressionBase> & uLang::CExprSubBlockBase::Expr() const
```

Границы Ctags · строки 2573–2573

```
2573 Возвращает _BlockExpr
```

<a id="sym-1594606"></a>

## uLang::CExprSubBlockBase::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2575 · function

```
const CExpressionBase * uLang::CExprSubBlockBase::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2575–2575

```
2575 Возвращает nullptr
```

<a id="sym-1594607"></a>

## uLang::CExprSubBlockBase::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2576 · function

```
void uLang::CExprSubBlockBase::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.Visit с аргументами "BlockExpr", _BlockExpr. Сам вызов записан как отдельная инструкция.

AST · строки 2576–2576

```
2576 Вызывает Visitor.Visit("BlockExpr", _BlockExpr)
```

<a id="sym-1594608"></a>

## uLang::CExprBranch::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2590 · function

```
EAstNodeType uLang::CExprBranch::GetNodeType() const
```

AST · строки 2590–2590

```
2590 Возвращает EAstNodeType::Concurrent_Branch
```

<a id="sym-1594609"></a>

## uLang::CExprBranch::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2591 · function

```
CUTF8String uLang::CExprBranch::GetErrorDesc() const
```

AST · строки 2591–2591

```
2591 Возвращает "branch"
```

<a id="sym-1594610"></a>

## uLang::CExprSpawn::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2607 · function

```
EAstNodeType uLang::CExprSpawn::GetNodeType() const
```

AST · строки 2607–2607

```
2607 Возвращает EAstNodeType::Concurrent_Spawn
```

<a id="sym-1594611"></a>

## uLang::CExprSpawn::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2608 · function

```
CUTF8String uLang::CExprSpawn::GetErrorDesc() const
```

AST · строки 2608–2608

```
2608 Возвращает "spawn"
```

<a id="sym-1594612"></a>

## uLang::CExprAwait::CExprAwait

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2616 · function

```
uLang::CExprAwait::CExprAwait(int32_t ReserveSubExprNum)
```

AST · строки 2616–2619

```
2617 Инициализирует — : CExprCompoundBase(ReserveSubExprNum)
2618 Пустое тело функции.
```

<a id="sym-1594613"></a>

## uLang::CExprAwait::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2621 · function

```
EAstNodeType uLang::CExprAwait::GetNodeType() const
```

AST · строки 2621–2621

```
2621 Возвращает EAstNodeType::Concurrent_Await
```

<a id="sym-1594614"></a>

## uLang::CExprAwait::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2623 · function

```
CUTF8String uLang::CExprAwait::GetErrorDesc() const
```

AST · строки 2623–2623

```
2623 Возвращает "await"
```

<a id="sym-1594615"></a>

## uLang::CExprAwait::MayHaveAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2625 · function

```
bool uLang::CExprAwait::MayHaveAttributes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2625–2625

```
2625 Возвращает false
```

<a id="sym-1594616"></a>

## uLang::CExprAwait::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2627 · function

```
bool uLang::CExprAwait::CanFail(const CAstPackage * Package) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2627–2627

```
2627 Возвращает false
```

<a id="sym-1594617"></a>

## uLang::CExprAwait::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2629 · function

```
const CExpressionBase * uLang::CExprAwait::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2629–2629

```
2629 Возвращает this
```

<a id="sym-1594618"></a>

## uLang::CExprBatch::CExprBatch

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2635 · function

```
uLang::CExprBatch::CExprBatch(int32_t ReserveSubExprNum)
```

AST · строки 2635–2638

```
2636 Инициализирует — : CExprCompoundBase(ReserveSubExprNum)
2637 Пустое тело функции.
```

<a id="sym-1594619"></a>

## uLang::CExprBatch::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2640 · function

```
EAstNodeType uLang::CExprBatch::GetNodeType() const
```

AST · строки 2640–2640

```
2640 Возвращает EAstNodeType::Concurrent_Batch
```

<a id="sym-1594620"></a>

## uLang::CExprBatch::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2642 · function

```
CUTF8String uLang::CExprBatch::GetErrorDesc() const
```

AST · строки 2642–2642

```
2642 Возвращает "batch"
```

<a id="sym-1594621"></a>

## uLang::CExprBatch::MayHaveAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2644 · function

```
bool uLang::CExprBatch::MayHaveAttributes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2644–2644

```
2644 Возвращает false
```

<a id="sym-1594622"></a>

## uLang::CExprBatch::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2646 · function

```
const CExpressionBase * uLang::CExprBatch::FindFirstAsyncSubExpr(const CSemanticProgram &) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2646–2646

```
2646 Возвращает nullptr
```

<a id="sym-1594623"></a>

## uLang::CExprBinaryAwaitOp::CExprBinaryAwaitOp

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2652 · function

```
uLang::CExprBinaryAwaitOp::CExprBinaryAwaitOp(TSRefArray<CExpressionBase> DomainExprs,TSRefArray<CExpressionBase> RangeExprs)
```

AST · строки 2652–2656

```
2653 Инициализирует — : _DomainExprs(Move(DomainExprs)) , _RangeExprs(Move(RangeExprs))
2655 Пустое тело функции.
```

<a id="sym-1594624"></a>

## uLang::CExprBinaryAwaitOp::CExprBinaryAwaitOp

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2658 · function

```
uLang::CExprBinaryAwaitOp::CExprBinaryAwaitOp(int32_t NumReservedDomainExprs,int32_t NumReservedRangeExprs)
```

AST · строки 2658–2662

```
2660 Вызывает _DomainExprs.Reserve(NumReservedDomainExprs)
2661 Вызывает _RangeExprs.Reserve(NumReservedRangeExprs)
```

<a id="sym-1594625"></a>

## uLang::CExprBinaryAwaitOp::MayHaveAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2664 · function

```
bool uLang::CExprBinaryAwaitOp::MayHaveAttributes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2664–2664

```
2664 Возвращает false
```

<a id="sym-1594626"></a>

## uLang::CExprBinaryAwaitOp::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2666 · function

```
bool uLang::CExprBinaryAwaitOp::CanFail(const CAstPackage * Package) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2666–2666

```
2666 Возвращает false
```

<a id="sym-1594627"></a>

## uLang::CExprBinaryAwaitOp::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2668 · function

```
const CExpressionBase * uLang::CExprBinaryAwaitOp::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

AST · строки 2668–2678

```
2670 Перебор — for (const auto& RangeExpr : _RangeExprs)
2672   Если (const CExpressionBase* FirstAyncSubExpr = RangeExpr->FindFirstAsyncSubExpr(Program))
2674     Возвращает FirstAyncSubExpr
2677 Возвращает nullptr
```

<a id="sym-1594628"></a>

## uLang::CExprBinaryAwaitOp::GetDomainExprs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2680 · function

```
const TSRefArray<CExpressionBase> & uLang::CExprBinaryAwaitOp::GetDomainExprs() const
```

Границы Ctags · строки 2680–2683

```
2682 Возвращает _DomainExprs
```

<a id="sym-1594629"></a>

## uLang::CExprBinaryAwaitOp::GetRangeExprs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2685 · function

```
const TSRefArray<CExpressionBase> & uLang::CExprBinaryAwaitOp::GetRangeExprs() const
```

Границы Ctags · строки 2685–2688

```
2687 Возвращает _RangeExprs
```

<a id="sym-1594630"></a>

## uLang::CExprBinaryAwaitOp::AppendDomainExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2690 · function

```
void uLang::CExprBinaryAwaitOp::AppendDomainExpr(TSRef<CExpressionBase> Expr)
```

AST · строки 2690–2693

```
2692 Вызывает _DomainExprs.Add(Move(Expr))
```

<a id="sym-1594631"></a>

## uLang::CExprBinaryAwaitOp::AppendRangeExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2695 · function

```
void uLang::CExprBinaryAwaitOp::AppendRangeExpr(TSRef<CExpressionBase> Expr)
```

AST · строки 2695–2698

```
2697 Вызывает _RangeExprs.Add(Move(Expr))
```

<a id="sym-1594632"></a>

## uLang::CExprUpon::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2712 · function

```
EAstNodeType uLang::CExprUpon::GetNodeType() const
```

AST · строки 2712–2712

```
2712 Возвращает EAstNodeType::Concurrent_Upon
```

<a id="sym-1594633"></a>

## uLang::CExprUpon::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2714 · function

```
CUTF8String uLang::CExprUpon::GetErrorDesc() const
```

AST · строки 2714–2714

```
2714 Возвращает "upon"
```

<a id="sym-1594634"></a>

## uLang::CExprWhen::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2722 · function

```
EAstNodeType uLang::CExprWhen::GetNodeType() const
```

AST · строки 2722–2722

```
2722 Возвращает EAstNodeType::Concurrent_When
```

<a id="sym-1594635"></a>

## uLang::CExprWhen::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2724 · function

```
CUTF8String uLang::CExprWhen::GetErrorDesc() const
```

AST · строки 2724–2724

```
2724 Возвращает "when"
```

<a id="sym-1594636"></a>

## uLang::CExprLoop::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2736 · function

```
const CExpressionBase * uLang::CExprLoop::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

Возвращает результат _BlockExpr->FindFirstAsyncSubExpr с аргументами Program. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2736–2736

```
2736 Возвращает _BlockExpr->FindFirstAsyncSubExpr(Program)
```

<a id="sym-1594637"></a>

## uLang::CExprLoop::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2737 · function

```
EAstNodeType uLang::CExprLoop::GetNodeType() const
```

AST · строки 2737–2737

```
2737 Возвращает EAstNodeType::Flow_Loop
```

<a id="sym-1594638"></a>

## uLang::CExprLoop::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2738 · function

```
CUTF8String uLang::CExprLoop::GetErrorDesc() const
```

AST · строки 2738–2738

```
2738 Возвращает "loop"
```

<a id="sym-1594639"></a>

## uLang::CExprLoop::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2740 · function

```
bool uLang::CExprLoop::CanFail(const CAstPackage * Package) const
```

Возвращает результат _BlockExpr->CanFail с аргументами Package. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2740–2742

```
2741 Возвращает _BlockExpr->CanFail(Package)
```

<a id="sym-1594640"></a>

## uLang::CExprDefer::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2753 · function

```
const CExpressionBase * uLang::CExprDefer::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

Возвращает результат _BlockExpr->FindFirstAsyncSubExpr с аргументами Program. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2753–2753

```
2753 Возвращает _BlockExpr->FindFirstAsyncSubExpr(Program)
```

<a id="sym-1594641"></a>

## uLang::CExprDefer::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2754 · function

```
EAstNodeType uLang::CExprDefer::GetNodeType() const
```

AST · строки 2754–2754

```
2754 Возвращает EAstNodeType::Flow_Defer
```

<a id="sym-1594642"></a>

## uLang::CExprDefer::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2755 · function

```
CUTF8String uLang::CExprDefer::GetErrorDesc() const
```

AST · строки 2755–2755

```
2755 Возвращает "defer"
```

<a id="sym-1594643"></a>

## uLang::CExprBreak::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2771 · function

```
EAstNodeType uLang::CExprBreak::GetNodeType() const
```

AST · строки 2771–2771

```
2771 Возвращает EAstNodeType::Flow_Break
```

<a id="sym-1594644"></a>

## uLang::CExprBreak::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2772 · function

```
CUTF8String uLang::CExprBreak::GetErrorDesc() const
```

AST · строки 2772–2772

```
2772 Возвращает "break"
```

<a id="sym-1594645"></a>

## uLang::CExprBreak::MayHaveAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2773 · function

```
bool uLang::CExprBreak::MayHaveAttributes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2773–2773

```
2773 Возвращает true
```

<a id="sym-1594646"></a>

## uLang::CExprBreak::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2775 · prototype

```
UE_API const CTypeBase * uLang::CExprBreak::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592522)

<a id="sym-1594647"></a>

## uLang::CMemberDefinitions::CMemberDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2784 · function

```
uLang::CMemberDefinitions::CMemberDefinitions()
```

AST · строки 2784–2784

```
2784 Пустое тело функции.
```

<a id="sym-1594648"></a>

## uLang::CMemberDefinitions::CMemberDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2785 · function

```
uLang::CMemberDefinitions::CMemberDefinitions(TArray<TSRef<CExpressionBase>> && Members)
```

AST · строки 2785–2785

```
2785 Инициализирует — : _Members(Move(Members))
2785 Пустое тело функции.
```

<a id="sym-1594649"></a>

## uLang::CMemberDefinitions::Members

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2787 · function

```
const TArray<TSRef<CExpressionBase>> & uLang::CMemberDefinitions::Members() const
```

Границы Ctags · строки 2787–2787

```
2787 Возвращает _Members
```

<a id="sym-1594650"></a>

## uLang::CMemberDefinitions::SetMembers

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2788 · function

```
void uLang::CMemberDefinitions::SetMembers(TArray<TSRef<CExpressionBase>> && Members)
```

AST · строки 2788–2788

```
2788 Записывает в _Members значение Move(Members)
```

<a id="sym-1594651"></a>

## uLang::CMemberDefinitions::AppendMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2789 · function

```
void uLang::CMemberDefinitions::AppendMember(TSRef<CExpressionBase> && Member)
```

AST · строки 2789–2789

```
2789 Вызывает _Members.Add(Move(Member))
```

<a id="sym-1594652"></a>

## uLang::CMemberDefinitions::PrependMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2790 · function

```
void uLang::CMemberDefinitions::PrependMember(TSRef<CExpressionBase> && Member)
```

AST · строки 2790–2790

```
2790 Вызывает _Members.Insert(Move(Member), 0)
```

<a id="sym-1594653"></a>

## uLang::CMemberDefinitions::SetMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2791 · function

```
void uLang::CMemberDefinitions::SetMember(TSRef<CExpressionBase> && Member,int32_t Index)
```

AST · строки 2791–2791

```
2791 Записывает в _Members[Index] значение Move(Member)
```

<a id="sym-1594654"></a>

## uLang::CMemberDefinitions::VisitMembers

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2793 · function

```
void uLang::CMemberDefinitions::VisitMembers(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.VisitArray с аргументами "Members", _Members. Сам вызов записан как отдельная инструкция.

AST · строки 2793–2793

```
2793 Вызывает Visitor.VisitArray("Members", _Members)
```

<a id="sym-1594655"></a>

## uLang::CExprSnippet::CExprSnippet

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2808 · function

```
uLang::CExprSnippet::CExprSnippet(const CUTF8StringView & Path)
```

AST · строки 2808–2808

```
2808 Инициализирует — : _Path(Path)
2808 Пустое тело функции.
```

<a id="sym-1594656"></a>

## uLang::CExprSnippet::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2810 · function

```
EAstNodeType uLang::CExprSnippet::GetNodeType() const
```

AST · строки 2810–2810

```
2810 Возвращает EAstNodeType::Context_Snippet
```

<a id="sym-1594657"></a>

## uLang::CExprSnippet::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2811 · function

```
CUTF8String uLang::CExprSnippet::GetErrorDesc() const
```

AST · строки 2811–2811

```
2811 Возвращает "snippet"
```

<a id="sym-1594658"></a>

## uLang::CExprSnippet::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2812 · prototype

```
UE_API const CTypeBase * uLang::CExprSnippet::GetResultType(const CSemanticProgram & Program) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1594659"></a>

## uLang::CExprSnippet::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2813 · function

```
void uLang::CExprSnippet::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление VisitMembers с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 2813–2813

```
2813 Вызывает VisitMembers(Visitor)
```

<a id="sym-1594660"></a>

## uLang::CExprSnippet::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2814 · function

```
void uLang::CExprSnippet::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 2814–2814

```
2814 Вызывает CExpressionBase::VisitImmediates(Visitor)
2814 Вызывает Visitor.VisitImmediate("Path", _Path)
```

<a id="sym-1594661"></a>

## uLang::CExprModuleDefinition::CExprModuleDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2827 · function

```
uLang::CExprModuleDefinition::CExprModuleDefinition(const CUTF8StringView & Name,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 2827–2830

```
2828 Инициализирует — : CExpressionBase(VstMappingType) , _Name(Name)
2830 Пустое тело функции.
```

<a id="sym-1594662"></a>

## uLang::CExprModuleDefinition::CExprModuleDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2831 · prototype

```
UE_API uLang::CExprModuleDefinition::CExprModuleDefinition(CModulePart & Module,TArray<TSRef<CExpressionBase>> && Members)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592524)

<a id="sym-1594663"></a>

## uLang::CExprModuleDefinition::~CExprModuleDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2832 · prototype

```
UE_API uLang::CExprModuleDefinition::~CExprModuleDefinition()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592525)

<a id="sym-1594664"></a>

## uLang::CExprModuleDefinition::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2834 · function

```
EAstNodeType uLang::CExprModuleDefinition::GetNodeType() const
```

AST · строки 2834–2834

```
2834 Возвращает EAstNodeType::Definition_Module
```

<a id="sym-1594665"></a>

## uLang::CExprModuleDefinition::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2835 · function

```
CUTF8String uLang::CExprModuleDefinition::GetErrorDesc() const
```

AST · строки 2835–2835

```
2835 Возвращает "module definition"
```

<a id="sym-1594666"></a>

## uLang::CExprModuleDefinition::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2836 · prototype

```
UE_API const CTypeBase * uLang::CExprModuleDefinition::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592526)

<a id="sym-1594667"></a>

## uLang::CExprModuleDefinition::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2837 · function

```
void uLang::CExprModuleDefinition::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление VisitMembers с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 2837–2837

```
2837 Вызывает VisitMembers(Visitor)
```

<a id="sym-1594668"></a>

## uLang::CExprModuleDefinition::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2838 · function

```
void uLang::CExprModuleDefinition::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 2838–2838

```
2838 Вызывает CExpressionBase::VisitImmediates(Visitor)
2838 Вызывает Visitor.VisitImmediate("Name", _Name)
```

<a id="sym-1594669"></a>

## uLang::CExprModuleDefinition::CanBePathSegment

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2839 · function

```
bool uLang::CExprModuleDefinition::CanBePathSegment(const TMacroSymbols & MacroSymbols) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2839–2839

```
2839 Возвращает true
```

<a id="sym-1594670"></a>

## uLang::CExprEnumDefinition::CExprEnumDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2852 · prototype

```
UE_API uLang::CExprEnumDefinition::CExprEnumDefinition(CEnumeration & Enum,TArray<TSRef<CExpressionBase>> && Members,EVstMappingType=EVstMappingType::Ast)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592527)

<a id="sym-1594671"></a>

## uLang::CExprEnumDefinition::~CExprEnumDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2853 · prototype

```
UE_API uLang::CExprEnumDefinition::~CExprEnumDefinition()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592528)

<a id="sym-1594672"></a>

## uLang::CExprEnumDefinition::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2855 · function

```
EAstNodeType uLang::CExprEnumDefinition::GetNodeType() const
```

AST · строки 2855–2855

```
2855 Возвращает EAstNodeType::Definition_Enum
```

<a id="sym-1594673"></a>

## uLang::CExprEnumDefinition::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2856 · function

```
CUTF8String uLang::CExprEnumDefinition::GetErrorDesc() const
```

AST · строки 2856–2856

```
2856 Возвращает "enum definition"
```

<a id="sym-1594674"></a>

## uLang::CExprEnumDefinition::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2857 · prototype

```
UE_API const CTypeBase * uLang::CExprEnumDefinition::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592529)

<a id="sym-1594675"></a>

## uLang::CExprEnumDefinition::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2858 · function

```
void uLang::CExprEnumDefinition::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.VisitArray с аргументами "Members", _Members. Сам вызов записан как отдельная инструкция.

AST · строки 2858–2858

```
2858 Вызывает Visitor.VisitArray("Members", _Members)
```

<a id="sym-1594676"></a>

## uLang::CExprEnumDefinition::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2859 · prototype

```
UE_API void uLang::CExprEnumDefinition::VisitImmediates(SAstVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592530)

<a id="sym-1594677"></a>

## uLang::CExprEnumDefinition::CanBePathSegment

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2860 · function

```
bool uLang::CExprEnumDefinition::CanBePathSegment(const TMacroSymbols & MacroSymbols) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2860–2860

```
2860 Возвращает true
```

<a id="sym-1594678"></a>

## uLang::CExprScopedAccessLevelDefinition::CExprScopedAccessLevelDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2874 · prototype

```
UE_API uLang::CExprScopedAccessLevelDefinition::CExprScopedAccessLevelDefinition(TSRef<CScopedAccessLevelDefinition> & AccessLevelDefinition,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592531)

<a id="sym-1594679"></a>

## uLang::CExprScopedAccessLevelDefinition::~CExprScopedAccessLevelDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2875 · prototype

```
UE_API uLang::CExprScopedAccessLevelDefinition::~CExprScopedAccessLevelDefinition()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592532)

<a id="sym-1594680"></a>

## uLang::CExprScopedAccessLevelDefinition::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2877 · function

```
EAstNodeType uLang::CExprScopedAccessLevelDefinition::GetNodeType() const
```

AST · строки 2877–2877

```
2877 Возвращает EAstNodeType::Definition_ScopedAccessLevel
```

<a id="sym-1594681"></a>

## uLang::CExprScopedAccessLevelDefinition::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2878 · function

```
CUTF8String uLang::CExprScopedAccessLevelDefinition::GetErrorDesc() const
```

AST · строки 2878–2878

```
2878 Возвращает "scoped access level"
```

<a id="sym-1594682"></a>

## uLang::CExprScopedAccessLevelDefinition::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2879 · function

```
void uLang::CExprScopedAccessLevelDefinition::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.VisitArray с аргументами "Scopes", _ScopeReferenceExprs. Сам вызов записан как отдельная инструкция.

AST · строки 2879–2879

```
2879 Вызывает Visitor.VisitArray("Scopes", _ScopeReferenceExprs)
```

<a id="sym-1594683"></a>

## uLang::CExprScopedAccessLevelDefinition::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2880 · prototype

```
UE_API void uLang::CExprScopedAccessLevelDefinition::VisitImmediates(SAstVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592533)

<a id="sym-1594684"></a>

## uLang::CExprInterfaceDefinition::SuperInterfaces

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2891 · function

```
const TArray<TSRef<CExpressionBase>> & uLang::CExprInterfaceDefinition::SuperInterfaces() const
```

Границы Ctags · строки 2891–2891

```
2891 Возвращает _SuperInterfaces
```

<a id="sym-1594685"></a>

## uLang::CExprInterfaceDefinition::SetSuperInterfaces

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2892 · function

```
void uLang::CExprInterfaceDefinition::SetSuperInterfaces(TArray<TSRef<CExpressionBase>> && SuperInterfaces)
```

Выполняет присваивание _SuperInterfaces из SuperInterfaces. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2892–2892

```
2892 Записывает в _SuperInterfaces значение SuperInterfaces
```

<a id="sym-1594686"></a>

## uLang::CExprInterfaceDefinition::SetSuperInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2893 · function

```
void uLang::CExprInterfaceDefinition::SetSuperInterface(TSRef<CExpressionBase> && SuperInterface,int32_t Index)
```

AST · строки 2893–2893

```
2893 Записывает в _SuperInterfaces[Index] значение Move(SuperInterface)
```

<a id="sym-1594687"></a>

## uLang::CExprInterfaceDefinition::CExprInterfaceDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2895 · prototype

```
UE_API uLang::CExprInterfaceDefinition::CExprInterfaceDefinition(CInterface & Interface,TArray<TSRef<CExpressionBase>> && SuperInterfaces,TArray<TSRef<CExpressionBase>> && Members,EVstMappingType=EVstMappingType::Ast)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592534)

<a id="sym-1594688"></a>

## uLang::CExprInterfaceDefinition::CExprInterfaceDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2897 · function

```
uLang::CExprInterfaceDefinition::CExprInterfaceDefinition(CInterface & Interface,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 2897–2899

```
2898 Инициализирует — : CExprInterfaceDefinition(Interface, {}, {}, VstMappingType)
2899 Пустое тело функции.
```

<a id="sym-1594689"></a>

## uLang::CExprInterfaceDefinition::~CExprInterfaceDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2901 · prototype

```
UE_API uLang::CExprInterfaceDefinition::~CExprInterfaceDefinition()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592535)

<a id="sym-1594690"></a>

## uLang::CExprInterfaceDefinition::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2903 · function

```
EAstNodeType uLang::CExprInterfaceDefinition::GetNodeType() const
```

AST · строки 2903–2903

```
2903 Возвращает EAstNodeType::Definition_Interface
```

<a id="sym-1594691"></a>

## uLang::CExprInterfaceDefinition::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2904 · function

```
CUTF8String uLang::CExprInterfaceDefinition::GetErrorDesc() const
```

AST · строки 2904–2904

```
2904 Возвращает "interface definition"
```

<a id="sym-1594692"></a>

## uLang::CExprInterfaceDefinition::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2905 · function

```
void uLang::CExprInterfaceDefinition::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление VisitMembers с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 2905–2905

```
2905 Вызывает VisitMembers(Visitor)
```

<a id="sym-1594693"></a>

## uLang::CExprInterfaceDefinition::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2906 · prototype

```
UE_API void uLang::CExprInterfaceDefinition::VisitImmediates(SAstVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592536)

<a id="sym-1594694"></a>

## uLang::CExprInterfaceDefinition::MayHaveAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2907 · function

```
bool uLang::CExprInterfaceDefinition::MayHaveAttributes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2907–2907

```
2907 Возвращает true
```

<a id="sym-1594695"></a>

## uLang::CExprInterfaceDefinition::CanBePathSegment

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2908 · function

```
bool uLang::CExprInterfaceDefinition::CanBePathSegment(const TMacroSymbols & MacroSymbols) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2908–2908

```
2908 Возвращает true
```

<a id="sym-1594696"></a>

## uLang::CExprClassDefinition::CExprClassDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2922 · prototype

```
UE_API uLang::CExprClassDefinition::CExprClassDefinition(CClass & Class,TArray<TSRef<CExpressionBase>> && SuperTypes,TArray<TSRef<CExpressionBase>> && Members,EVstMappingType=EVstMappingType::Ast)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592537)

<a id="sym-1594697"></a>

## uLang::CExprClassDefinition::CExprClassDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2924 · function

```
uLang::CExprClassDefinition::CExprClassDefinition(CClass & Class,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 2924–2927

```
2925 Инициализирует — : CExprClassDefinition(Class, {}, {}, VstMappingType)
2926 Пустое тело функции.
```

<a id="sym-1594698"></a>

## uLang::CExprClassDefinition::~CExprClassDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2929 · prototype

```
UE_API uLang::CExprClassDefinition::~CExprClassDefinition()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592538)

<a id="sym-1594699"></a>

## uLang::CExprClassDefinition::SuperTypes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2931 · function

```
const TArray<TSRef<CExpressionBase>> & uLang::CExprClassDefinition::SuperTypes() const
```

Границы Ctags · строки 2931–2931

```
2931 Возвращает _SuperTypes
```

<a id="sym-1594700"></a>

## uLang::CExprClassDefinition::SetSuperTypes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2932 · function

```
void uLang::CExprClassDefinition::SetSuperTypes(TArray<TSRef<CExpressionBase>> && SuperTypes)
```

AST · строки 2932–2932

```
2932 Записывает в _SuperTypes значение Move(SuperTypes)
```

<a id="sym-1594701"></a>

## uLang::CExprClassDefinition::SetSuperType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2933 · function

```
void uLang::CExprClassDefinition::SetSuperType(TSRef<CExpressionBase> && SuperType,int32_t Index)
```

AST · строки 2933–2933

```
2933 Записывает в _SuperTypes[Index] значение Move(SuperType)
```

<a id="sym-1594702"></a>

## uLang::CExprClassDefinition::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2935 · function

```
EAstNodeType uLang::CExprClassDefinition::GetNodeType() const
```

AST · строки 2935–2935

```
2935 Возвращает EAstNodeType::Definition_Class
```

<a id="sym-1594703"></a>

## uLang::CExprClassDefinition::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2936 · function

```
CUTF8String uLang::CExprClassDefinition::GetErrorDesc() const
```

AST · строки 2936–2936

```
2936 Возвращает "class definition"
```

<a id="sym-1594704"></a>

## uLang::CExprClassDefinition::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2937 · function

```
void uLang::CExprClassDefinition::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление VisitMembers с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 2937–2937

```
2937 Вызывает VisitMembers(Visitor)
```

<a id="sym-1594705"></a>

## uLang::CExprClassDefinition::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2938 · prototype

```
UE_API void uLang::CExprClassDefinition::VisitImmediates(SAstVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592539)

<a id="sym-1594706"></a>

## uLang::CExprClassDefinition::CanBePathSegment

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2939 · function

```
bool uLang::CExprClassDefinition::CanBePathSegment(const TMacroSymbols & MacroSymbols) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2939–2939

```
2939 Возвращает true
```

<a id="sym-1594707"></a>

## uLang::CExprDataDefinition::CExprDataDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2952 · prototype

```
UE_API uLang::CExprDataDefinition::CExprDataDefinition(const TSRef<CDataDefinition> & DataMember,TSPtr<CExpressionBase> && Element,TSPtr<CExpressionBase> && ValueDomain,TSPtr<CExpressionBase> && Value,EVstMappingType=EVstMappingType::Ast)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592540)

<a id="sym-1594708"></a>

## uLang::CExprDataDefinition::~CExprDataDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2953 · prototype

```
UE_API uLang::CExprDataDefinition::~CExprDataDefinition()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592541)

<a id="sym-1594709"></a>

## uLang::CExprDataDefinition::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2955 · function

```
EAstNodeType uLang::CExprDataDefinition::GetNodeType() const
```

AST · строки 2955–2955

```
2955 Возвращает EAstNodeType::Definition_Data
```

<a id="sym-1594710"></a>

## uLang::CExprDataDefinition::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2956 · function

```
CUTF8String uLang::CExprDataDefinition::GetErrorDesc() const
```

AST · строки 2956–2956

```
2956 Возвращает "data definition"
```

<a id="sym-1594711"></a>

## uLang::CExprDataDefinition::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2957 · prototype

```
UE_API const CTypeBase * uLang::CExprDataDefinition::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592542)

<a id="sym-1594712"></a>

## uLang::CExprDataDefinition::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2958 · function

```
void uLang::CExprDataDefinition::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 2958–2958

```
2958 Вызывает CExpressionBase::VisitImmediates(Visitor)
2958 Вызывает Visitor.VisitImmediate("DataMember", *_DataMember)
```

<a id="sym-1594713"></a>

## uLang::CExprIterationPairDefinition::CExprIterationPairDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2970 · prototype

```
UE_API uLang::CExprIterationPairDefinition::CExprIterationPairDefinition(TSRef<CDataDefinition> && KeyDefinition,TSRef<CDataDefinition> && ValueDefinition,TSPtr<CExpressionBase> && Element,TSPtr<CExpressionBase> && ValueDomain,TSPtr<CExpressionBase> && Value,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592543)

<a id="sym-1594714"></a>

## uLang::CExprIterationPairDefinition::~CExprIterationPairDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2977 · prototype

```
UE_API uLang::CExprIterationPairDefinition::~CExprIterationPairDefinition()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592544)

<a id="sym-1594715"></a>

## uLang::CExprIterationPairDefinition::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2979 · function

```
EAstNodeType uLang::CExprIterationPairDefinition::GetNodeType() const
```

AST · строки 2979–2979

```
2979 Возвращает EAstNodeType::Definition_IterationPair
```

<a id="sym-1594716"></a>

## uLang::CExprIterationPairDefinition::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2980 · function

```
CUTF8String uLang::CExprIterationPairDefinition::GetErrorDesc() const
```

AST · строки 2980–2980

```
2980 Возвращает "iteration pair definition"
```

<a id="sym-1594717"></a>

## uLang::CExprIterationPairDefinition::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2981 · function

```
void uLang::CExprIterationPairDefinition::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 2981–2981

```
2981 Вызывает CExpressionBase::VisitImmediates(Visitor)
2981 Вызывает Visitor.VisitImmediate("KeyDefinition", *_KeyDefinition)
2981 Вызывает Visitor.VisitImmediate("ValueDefinition", *_ValueDefinition)
```

<a id="sym-1594718"></a>

## uLang::CIrArrayAdd::CIrArrayAdd

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2993 · function

```
uLang::CIrArrayAdd::CIrArrayAdd(TSRef<CExpressionBase> && Source)
```

AST · строки 2993–2996

```
2994 Инициализирует — : CExpressionBase(EVstMappingType::Ir) , _Source(Move(Source))
2996 Пустое тело функции.
```

<a id="sym-1594719"></a>

## uLang::CIrArrayAdd::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2998 · function

```
EAstNodeType uLang::CIrArrayAdd::GetNodeType() const
```

AST · строки 2998–2998

```
2998 Возвращает EAstNodeType::Ir_ArrayAdd
```

<a id="sym-1594720"></a>

## uLang::CIrArrayAdd::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 2999 · function

```
CUTF8String uLang::CIrArrayAdd::GetErrorDesc() const
```

AST · строки 2999–2999

```
2999 Возвращает "array add"
```

<a id="sym-1594721"></a>

## uLang::CIrArrayAdd::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3001 · function

```
const CExpressionBase * uLang::CIrArrayAdd::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

Возвращает результат _Source->FindFirstAsyncSubExpr с аргументами Program. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3001–3001

```
3001 Возвращает _Source->FindFirstAsyncSubExpr(Program)
```

<a id="sym-1594722"></a>

## uLang::CIrArrayAdd::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3002 · function

```
bool uLang::CIrArrayAdd::CanFail(const CAstPackage * Package) const
```

Возвращает результат _Source->CanFail с аргументами Package. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3002–3002

```
3002 Возвращает _Source->CanFail(Package)
```

<a id="sym-1594723"></a>

## uLang::CIrArrayAdd::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3003 · function

```
void uLang::CIrArrayAdd::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.Visit с аргументами "Source", _Source. Сам вызов записан как отдельная инструкция.

AST · строки 3003–3003

```
3003 Вызывает Visitor.Visit("Source", _Source)
```

<a id="sym-1594724"></a>

## uLang::CIrMapAdd::CIrMapAdd

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3012 · function

```
uLang::CIrMapAdd::CIrMapAdd(TSRef<CExpressionBase> && Key,TSRef<CExpressionBase> && Value)
```

AST · строки 3012–3017

```
3013 Инициализирует — : CExpressionBase(EVstMappingType::Ir) , _Key(Move(Key)) , _Value(Move(Value))
3016 Пустое тело функции.
```

<a id="sym-1594725"></a>

## uLang::CIrMapAdd::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3019 · function

```
EAstNodeType uLang::CIrMapAdd::GetNodeType() const
```

AST · строки 3019–3019

```
3019 Возвращает EAstNodeType::Ir_MapAdd
```

<a id="sym-1594726"></a>

## uLang::CIrMapAdd::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3020 · function

```
CUTF8String uLang::CIrMapAdd::GetErrorDesc() const
```

AST · строки 3020–3020

```
3020 Возвращает "map add"
```

<a id="sym-1594727"></a>

## uLang::CIrMapAdd::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3021 · prototype

```
UE_API const CExpressionBase * uLang::CIrMapAdd::FindFirstAsyncSubExpr(const CSemanticProgram &) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592512)

<a id="sym-1594728"></a>

## uLang::CIrMapAdd::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3022 · prototype

```
UE_API bool uLang::CIrMapAdd::CanFail(const CAstPackage * Package) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592513)

<a id="sym-1594729"></a>

## uLang::CIrMapAdd::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3023 · prototype

```
UE_API void uLang::CIrMapAdd::VisitChildren(SAstVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592514)

<a id="sym-1594730"></a>

## uLang::CIrArrayUnsafeCall::CIrArrayUnsafeCall

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3032 · function

```
uLang::CIrArrayUnsafeCall::CIrArrayUnsafeCall(TSRef<CExpressionBase> && Callee,TSRef<CExpressionBase> && Arguments)
```

AST · строки 3032–3036

```
3033 Инициализирует — : _Callee(Move(Callee)) , _Argument(Move(Arguments))
3035 Пустое тело функции.
```

<a id="sym-1594731"></a>

## uLang::CIrArrayUnsafeCall::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3038 · function

```
EAstNodeType uLang::CIrArrayUnsafeCall::GetNodeType() const
```

AST · строки 3038–3038

```
3038 Возвращает EAstNodeType::Ir_ArrayUnsafeCall
```

<a id="sym-1594732"></a>

## uLang::CIrArrayUnsafeCall::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3040 · function

```
CUTF8String uLang::CIrArrayUnsafeCall::GetErrorDesc() const
```

AST · строки 3040–3040

```
3040 Возвращает "array unsafe call"
```

<a id="sym-1594733"></a>

## uLang::CIrArrayUnsafeCall::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3042 · function

```
const CExpressionBase * uLang::CIrArrayUnsafeCall::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

Возвращает результат _Callee->FindFirstAsyncSubExpr с аргументами Program. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3042–3045

```
3044 Возвращает _Callee->FindFirstAsyncSubExpr(Program)
```

<a id="sym-1594734"></a>

## uLang::CIrArrayUnsafeCall::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3047 · function

```
bool uLang::CIrArrayUnsafeCall::CanFail(const CAstPackage * Package) const
```

AST · строки 3047–3052

```
3049 Возвращает _Callee->CanFail(Package) || _Argument->CanFail(Package)
```

<a id="sym-1594735"></a>

## uLang::CIrArrayUnsafeCall::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3054 · function

```
void uLang::CIrArrayUnsafeCall::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 3054–3058

```
3056 Вызывает Visitor.Visit("Callee", _Callee)
3057 Вызывает Visitor.Visit("Argument", _Argument)
```

<a id="sym-1594736"></a>

## uLang::CIrConvertToDynamic::CIrConvertToDynamic

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3070 · prototype

```
UE_API uLang::CIrConvertToDynamic::CIrConvertToDynamic(const CTypeBase * ResultType,TSRef<CExpressionBase> && Value)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592515)

<a id="sym-1594737"></a>

## uLang::CIrConvertToDynamic::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3073 · function

```
bool uLang::CIrConvertToDynamic::CanFail(const CAstPackage * Package) const
```

AST · строки 3073–3073

```
3073 Возвращает Operand()->CanFail(Package)
```

<a id="sym-1594738"></a>

## uLang::CIrConvertToDynamic::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3074 · function

```
EAstNodeType uLang::CIrConvertToDynamic::GetNodeType() const
```

AST · строки 3074–3074

```
3074 Возвращает EAstNodeType::Ir_ConvertToDynamic
```

<a id="sym-1594739"></a>

## uLang::CIrConvertToDynamic::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3075 · function

```
CUTF8String uLang::CIrConvertToDynamic::GetErrorDesc() const
```

AST · строки 3075–3075

```
3075 Возвращает "convert value to dynamically typed value"
```

<a id="sym-1594740"></a>

## uLang::CIrDataOfDynamic::CIrDataOfDynamic

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3085 · function

```
uLang::CIrDataOfDynamic::CIrDataOfDynamic(TSRef<CExpressionBase> Operand)
```

AST · строки 3085–3088

```
3086 Инициализирует — : CExprUnaryOp(Move(Operand), EVstMappingType::Ir)
3087 Пустое тело функции.
```

<a id="sym-1594741"></a>

## uLang::CIrDataOfDynamic::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3091 · function

```
bool uLang::CIrDataOfDynamic::CanFail(const CAstPackage * Package) const
```

AST · строки 3091–3091

```
3091 Возвращает Operand()->CanFail(Package)
```

<a id="sym-1594742"></a>

## uLang::CIrDataOfDynamic::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3092 · function

```
EAstNodeType uLang::CIrDataOfDynamic::GetNodeType() const
```

AST · строки 3092–3092

```
3092 Возвращает EAstNodeType::Ir_DataOfDynamic
```

<a id="sym-1594743"></a>

## uLang::CIrDataOfDynamic::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3093 · function

```
CUTF8String uLang::CIrDataOfDynamic::GetErrorDesc() const
```

AST · строки 3093–3093

```
3093 Возвращает "access data pointer of dynamically typed value"
```

<a id="sym-1594744"></a>

## uLang::CIrConvertFromDynamic::CIrConvertFromDynamic

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3103 · prototype

```
UE_API uLang::CIrConvertFromDynamic::CIrConvertFromDynamic(const CTypeBase * ResultType,TSRef<CExpressionBase> && Value)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592516)

<a id="sym-1594745"></a>

## uLang::CIrConvertFromDynamic::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3106 · function

```
bool uLang::CIrConvertFromDynamic::CanFail(const CAstPackage * Package) const
```

AST · строки 3106–3106

```
3106 Возвращает Operand()->CanFail(Package)
```

<a id="sym-1594746"></a>

## uLang::CIrConvertFromDynamic::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3107 · function

```
EAstNodeType uLang::CIrConvertFromDynamic::GetNodeType() const
```

AST · строки 3107–3107

```
3107 Возвращает EAstNodeType::Ir_ConvertFromDynamic
```

<a id="sym-1594747"></a>

## uLang::CIrConvertFromDynamic::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3108 · function

```
CUTF8String uLang::CIrConvertFromDynamic::GetErrorDesc() const
```

AST · строки 3108–3108

```
3108 Возвращает "convert value from dynamically typed value"
```

<a id="sym-1594748"></a>

## uLang::CIrAllOne::CIrAllOne

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3118 · function

```
uLang::CIrAllOne::CIrAllOne(TSRef<CExprCodeBlock> && Iteration,bool bInAll=true)
```

AST · строки 3118–3122

```
3119 Инициализирует — : CExpressionBase(EVstMappingType::Ir) , _bAll(bInAll) , _Iteration(Move(Iteration))
3121 Пустое тело функции.
```

<a id="sym-1594749"></a>

## uLang::CIrAllOne::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3124 · prototype

```
UE_API const CExpressionBase * uLang::CIrAllOne::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592517)

<a id="sym-1594750"></a>

## uLang::CIrAllOne::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3125 · function

```
bool uLang::CIrAllOne::CanFail(const CAstPackage * Package) const
```

AST · строки 3125–3125

```
3125 Возвращает _bCanFail
```

<a id="sym-1594751"></a>

## uLang::CIrAllOne::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3126 · function

```
void uLang::CIrAllOne::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.Visit с аргументами "Iteration", _Iteration. Сам вызов записан как отдельная инструкция.

AST · строки 3126–3128

```
3127 Вызывает Visitor.Visit("Iteration", _Iteration)
```

<a id="sym-1594752"></a>

## uLang::CIrAllOne::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3129 · function

```
void uLang::CIrAllOne::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 3129–3133

```
3131 Вызывает CExpressionBase::VisitImmediates(Visitor)
3132 Вызывает Visitor.VisitImmediate("bGenerateResult", _bGenerateResult)
```

<a id="sym-1594753"></a>

## uLang::CIrAllOne::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3135 · function

```
EAstNodeType uLang::CIrAllOne::GetNodeType() const
```

AST · строки 3135–3135

```
3135 Возвращает EAstNodeType::Ir_AllOne
```

<a id="sym-1594754"></a>

## uLang::CIrAllOne::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3136 · function

```
CUTF8String uLang::CIrAllOne::GetErrorDesc() const
```

AST · строки 3136–3136

```
3136 Возвращает _bAll ? "ir_all" : "ir_one"
```

<a id="sym-1594755"></a>

## uLang::CIrFor::CIrFor

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3153 · function

```
uLang::CIrFor::CIrFor(const TSRef<CDataDefinition> & DataMember,TSPtr<CExpressionBase> && Element,TSPtr<CExpressionBase> && ValueDomain,TSPtr<CExpressionBase> && Value)
```

AST · строки 3153–3157

```
3154 Инициализирует — : CExpressionBase(EVstMappingType::Ir) , _KeyMember() , _DataMember(DataMember) , _Definition(TSRef<CExprDefinition>::New(Move(Element), Move(ValueDomain), Move(Value), EVstMappingType::Ir))
3157 Пустое тело функции.
```

<a id="sym-1594756"></a>

## uLang::CIrFor::CIrFor

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3159 · function

```
uLang::CIrFor::CIrFor(const TSRef<CDataDefinition> & KeyMember,const TSRef<CDataDefinition> & DataMember,TSPtr<CExpressionBase> && Element,TSPtr<CExpressionBase> && ValueDomain,TSPtr<CExpressionBase> && Value)
```

AST · строки 3159–3163

```
3160 Инициализирует — : CExpressionBase(EVstMappingType::Ir) , _KeyMember(KeyMember) , _DataMember(DataMember) , _Definition(TSRef<CExprDefinition>::New(Move(Element), Move(ValueDomain), Move(Value), EVstMappingType::Ir))
3163 Пустое тело функции.
```

<a id="sym-1594757"></a>

## uLang::CIrFor::SetBody

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3166 · function

```
void uLang::CIrFor::SetBody(TSPtr<CExpressionBase> && Body)
```

AST · строки 3166–3166

```
3166 Записывает в _Body значение Move(Body)
```

<a id="sym-1594758"></a>

## uLang::CIrFor::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3168 · prototype

```
UE_API const CExpressionBase * uLang::CIrFor::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592518)

<a id="sym-1594759"></a>

## uLang::CIrFor::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3169 · function

```
bool uLang::CIrFor::CanFail(const CAstPackage * Package) const
```

AST · строки 3169–3169

```
3169 Возвращает _bCanFail
```

<a id="sym-1594760"></a>

## uLang::CIrFor::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3170 · function

```
void uLang::CIrFor::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 3170–3170

```
3170 Вызывает Visitor.Visit("Definition", _Definition)
3170 Вызывает Visitor.Visit("Body", _Body)
```

<a id="sym-1594761"></a>

## uLang::CIrFor::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3171 · function

```
void uLang::CIrFor::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 3171–3179

```
3173 Вызывает CExpressionBase::VisitImmediates(Visitor)
3174 Если (_KeyMember)
3176   Вызывает Visitor.VisitImmediate("KeyMember", *_KeyMember)
3178 Вызывает Visitor.VisitImmediate("DataMember", *_DataMember)
```

<a id="sym-1594762"></a>

## uLang::CIrFor::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3181 · function

```
EAstNodeType uLang::CIrFor::GetNodeType() const
```

AST · строки 3181–3181

```
3181 Возвращает EAstNodeType::Ir_For
```

<a id="sym-1594763"></a>

## uLang::CIrFor::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3182 · function

```
CUTF8String uLang::CIrFor::GetErrorDesc() const
```

AST · строки 3182–3182

```
3182 Возвращает "ir_for"
```

<a id="sym-1594764"></a>

## uLang::CIrIteratedBody::CIrIteratedBody

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3199 · function

```
uLang::CIrIteratedBody::CIrIteratedBody(TSPtr<CExpressionBase> && Body,bool bIsFor=true)
```

AST · строки 3199–3203

```
3200 Инициализирует — : CExpressionBase(EVstMappingType::Ir) , _bIsFor(bIsFor) , _Body(Body)
3202 Пустое тело функции.
```

<a id="sym-1594765"></a>

## uLang::CIrIteratedBody::SetBody

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3205 · function

```
void uLang::CIrIteratedBody::SetBody(TSPtr<CExpressionBase> && Body)
```

AST · строки 3205–3205

```
3205 Записывает в _Body значение Move(Body)
```

<a id="sym-1594766"></a>

## uLang::CIrIteratedBody::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3207 · prototype

```
UE_API const CExpressionBase * uLang::CIrIteratedBody::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592519)

<a id="sym-1594767"></a>

## uLang::CIrIteratedBody::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3208 · function

```
bool uLang::CIrIteratedBody::CanFail(const CAstPackage * Package) const
```

AST · строки 3208–3208

```
3208 Возвращает _Body && _Body->CanFail(Package)
```

<a id="sym-1594768"></a>

## uLang::CIrIteratedBody::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3209 · function

```
void uLang::CIrIteratedBody::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.Visit с аргументами "Body", _Body. Сам вызов записан как отдельная инструкция.

AST · строки 3209–3209

```
3209 Вызывает Visitor.Visit("Body", _Body)
```

<a id="sym-1594769"></a>

## uLang::CIrIteratedBody::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3210 · function

```
void uLang::CIrIteratedBody::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 3210–3210

```
3210 Пустое тело функции.
```

<a id="sym-1594770"></a>

## uLang::CIrIteratedBody::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3212 · function

```
EAstNodeType uLang::CIrIteratedBody::GetNodeType() const
```

AST · строки 3212–3212

```
3212 Возвращает EAstNodeType::Ir_IteratedBody
```

<a id="sym-1594771"></a>

## uLang::CIrIteratedBody::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3213 · function

```
CUTF8String uLang::CIrIteratedBody::GetErrorDesc() const
```

AST · строки 3213–3213

```
3213 Возвращает "ir_iterated_body"
```

<a id="sym-1594772"></a>

## uLang::CExprFunctionDefinition::CExprFunctionDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3229 · prototype

```
UE_API uLang::CExprFunctionDefinition::CExprFunctionDefinition(const TSRef<CFunction> & Function,TSPtr<CExpressionBase> && Element,TSPtr<CExpressionBase> && ValueDomain,TSPtr<CExpressionBase> && Value,EVstMappingType=EVstMappingType::Ast)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592545)

<a id="sym-1594773"></a>

## uLang::CExprFunctionDefinition::~CExprFunctionDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3230 · prototype

```
UE_API uLang::CExprFunctionDefinition::~CExprFunctionDefinition()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592546)

<a id="sym-1594774"></a>

## uLang::CExprFunctionDefinition::HasUserAddedPredictsEffect

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3232 · prototype

```
UE_API bool uLang::CExprFunctionDefinition::HasUserAddedPredictsEffect(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592548)

<a id="sym-1594775"></a>

## uLang::CExprFunctionDefinition::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3234 · function

```
EAstNodeType uLang::CExprFunctionDefinition::GetNodeType() const
```

AST · строки 3234–3234

```
3234 Возвращает EAstNodeType::Definition_Function
```

<a id="sym-1594776"></a>

## uLang::CExprFunctionDefinition::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3235 · function

```
CUTF8String uLang::CExprFunctionDefinition::GetErrorDesc() const
```

AST · строки 3235–3235

```
3235 Возвращает "function definition"
```

<a id="sym-1594777"></a>

## uLang::CExprFunctionDefinition::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3236 · prototype

```
UE_API const CTypeBase * uLang::CExprFunctionDefinition::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592547)

<a id="sym-1594778"></a>

## uLang::CExprTypeAliasDefinition::CExprTypeAliasDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3247 · prototype

```
UE_API uLang::CExprTypeAliasDefinition::CExprTypeAliasDefinition(const TSRef<CTypeAlias> & TypeAlias,TSPtr<CExpressionBase> && Element,TSPtr<CExpressionBase> && ValueDomain,TSPtr<CExpressionBase> && Value,EVstMappingType=EVstMappingType::Ast)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592549)

<a id="sym-1594779"></a>

## uLang::CExprTypeAliasDefinition::~CExprTypeAliasDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3248 · prototype

```
UE_API uLang::CExprTypeAliasDefinition::~CExprTypeAliasDefinition()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592550)

<a id="sym-1594780"></a>

## uLang::CExprTypeAliasDefinition::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3250 · function

```
EAstNodeType uLang::CExprTypeAliasDefinition::GetNodeType() const
```

AST · строки 3250–3250

```
3250 Возвращает EAstNodeType::Definition_TypeAlias
```

<a id="sym-1594781"></a>

## uLang::CExprTypeAliasDefinition::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3251 · function

```
CUTF8String uLang::CExprTypeAliasDefinition::GetErrorDesc() const
```

AST · строки 3251–3251

```
3251 Возвращает "type alias definition"
```

<a id="sym-1594782"></a>

## uLang::CExprUsing::CExprUsing

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3265 · function

```
uLang::CExprUsing::CExprUsing(TSRef<CExpressionBase> && Context)
```

AST · строки 3265–3265

```
3265 Инициализирует — : _Context(Move(Context))
3265 Пустое тело функции.
```

<a id="sym-1594783"></a>

## uLang::CExprUsing::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3267 · function

```
EAstNodeType uLang::CExprUsing::GetNodeType() const
```

AST · строки 3267–3267

```
3267 Возвращает EAstNodeType::Definition_Using
```

<a id="sym-1594784"></a>

## uLang::CExprUsing::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3268 · function

```
CUTF8String uLang::CExprUsing::GetErrorDesc() const
```

AST · строки 3268–3268

```
3268 Возвращает "using"
```

<a id="sym-1594785"></a>

## uLang::CExprUsing::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3269 · prototype

```
UE_API const CTypeBase * uLang::CExprUsing::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592551)

<a id="sym-1594786"></a>

## uLang::CExprUsing::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3270 · function

```
void uLang::CExprUsing::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.Visit с аргументами "Context", _Context. Сам вызов записан как отдельная инструкция.

AST · строки 3270–3270

```
3270 Вызывает Visitor.Visit("Context", _Context)
```

<a id="sym-1594787"></a>

## uLang::CExprUsing::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3271 · prototype

```
UE_API void uLang::CExprUsing::VisitImmediates(SAstVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592552)

<a id="sym-1594788"></a>

## uLang::CExprProfileBlock::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3280 · function

```
EAstNodeType uLang::CExprProfileBlock::GetNodeType() const
```

AST · строки 3280–3280

```
3280 Возвращает EAstNodeType::Flow_ProfileBlock
```

<a id="sym-1594789"></a>

## uLang::CExprProfileBlock::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3281 · function

```
CUTF8String uLang::CExprProfileBlock::GetErrorDesc() const
```

AST · строки 3281–3281

```
3281 Возвращает "profile"
```

<a id="sym-1594790"></a>

## uLang::CExprProfileBlock::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3282 · function

```
const CTypeBase * uLang::CExprProfileBlock::GetResultType(const CSemanticProgram & Program) const
```

Возвращает результат _BlockExpr->GetResultType с аргументами Program. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3282–3282

```
3282 Возвращает _BlockExpr->GetResultType(Program)
```

<a id="sym-1594791"></a>

## uLang::CExprProfileBlock::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3283 · function

```
const CExpressionBase * uLang::CExprProfileBlock::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

Возвращает результат _BlockExpr->FindFirstAsyncSubExpr с аргументами Program. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3283–3283

```
3283 Возвращает _BlockExpr->FindFirstAsyncSubExpr(Program)
```

<a id="sym-1594792"></a>

## uLang::CExprProfileBlock::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3285 · function

```
void uLang::CExprProfileBlock::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 3285–3289

```
3287 Вызывает Visitor.Visit("UserTag", _UserTag)
3288 Вызывает CExprSubBlockBase::VisitImmediates(Visitor)
```

<a id="sym-1594793"></a>

## uLang::CExprProfileBlock::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3291 · function

```
void uLang::CExprProfileBlock::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 3291–3295

```
3293 Вызывает Visitor.Visit("UserTag", _UserTag)
3294 Вызывает CExprSubBlockBase::VisitChildren(Visitor)
```

<a id="sym-1594794"></a>

## uLang::CExprImport::CExprImport

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3315 · prototype

```
UE_API uLang::CExprImport::CExprImport(const TSRef<CModuleAlias> & ModuleAlias,TSRef<CExpressionBase> && Path,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592553)

<a id="sym-1594795"></a>

## uLang::CExprImport::~CExprImport

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3316 · prototype

```
UE_API uLang::CExprImport::~CExprImport()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592554)

<a id="sym-1594796"></a>

## uLang::CExprImport::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3318 · function

```
EAstNodeType uLang::CExprImport::GetNodeType() const
```

AST · строки 3318–3318

```
3318 Возвращает EAstNodeType::Definition_Import
```

<a id="sym-1594797"></a>

## uLang::CExprImport::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3319 · function

```
CUTF8String uLang::CExprImport::GetErrorDesc() const
```

AST · строки 3319–3319

```
3319 Возвращает "import"
```

<a id="sym-1594798"></a>

## uLang::CExprImport::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3320 · prototype

```
UE_API const CTypeBase * uLang::CExprImport::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592555)

<a id="sym-1594799"></a>

## uLang::CExprImport::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3321 · function

```
void uLang::CExprImport::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.Visit с аргументами "Path", _Path. Сам вызов записан как отдельная инструкция.

AST · строки 3321–3321

```
3321 Вызывает Visitor.Visit("Path", _Path)
```

<a id="sym-1594800"></a>

## uLang::CExprImport::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3322 · prototype

```
UE_API void uLang::CExprImport::VisitImmediates(SAstVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592556)

<a id="sym-1594801"></a>

## uLang::CExprWhere::CExprWhere

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3328 · function

```
uLang::CExprWhere::CExprWhere(TSRef<CExpressionBase> && Lhs,TSPtrArray<CExpressionBase> && Rhs)
```

AST · строки 3328–3332

```
3329 Инициализирует — : _Lhs(Move(Lhs)) , _Rhs(Move(Rhs))
3331 Пустое тело функции.
```

<a id="sym-1594802"></a>

## uLang::CExprWhere::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3334 · function

```
EAstNodeType uLang::CExprWhere::GetNodeType() const
```

AST · строки 3334–3334

```
3334 Возвращает EAstNodeType::Definition_Where
```

<a id="sym-1594803"></a>

## uLang::CExprWhere::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3336 · function

```
CUTF8String uLang::CExprWhere::GetErrorDesc() const
```

AST · строки 3336–3336

```
3336 Возвращает "where"
```

<a id="sym-1594804"></a>

## uLang::CExprWhere::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3338 · function

```
void uLang::CExprWhere::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 3338–3342

```
3340 Вызывает Visitor.Visit("Lhs", _Lhs)
3341 Вызывает Visitor.VisitArray("Rhs", _Rhs)
```

<a id="sym-1594805"></a>

## uLang::CExprWhere::Lhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3344 · function

```
const TSPtr<CExpressionBase> & uLang::CExprWhere::Lhs() const
```

Границы Ctags · строки 3344–3347

```
3346 Возвращает _Lhs
```

<a id="sym-1594806"></a>

## uLang::CExprWhere::Rhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3349 · function

```
const TSPtrArray<CExpressionBase> & uLang::CExprWhere::Rhs() const
```

Границы Ctags · строки 3349–3352

```
3351 Возвращает _Rhs
```

<a id="sym-1594807"></a>

## uLang::CExprWhere::Rhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3354 · function

```
TSPtrArray<CExpressionBase> & uLang::CExprWhere::Rhs()
```

Границы Ctags · строки 3354–3357

```
3356 Возвращает _Rhs
```

<a id="sym-1594808"></a>

## uLang::CExprWhere::SetLhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3359 · function

```
void uLang::CExprWhere::SetLhs(TSPtr<CExpressionBase> NewLhs)
```

AST · строки 3359–3362

```
3361 Записывает в _Lhs значение Move(NewLhs)
```

<a id="sym-1594809"></a>

## uLang::CExprWhere::SetRhs

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3364 · function

```
void uLang::CExprWhere::SetRhs(TSPtrArray<CExpressionBase> NewRhs)
```

AST · строки 3364–3367

```
3366 Записывает в _Rhs значение Move(NewRhs)
```

<a id="sym-1594810"></a>

## uLang::CExprVar::CExprVar

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3377 · function

```
uLang::CExprVar::CExprVar(bool bIsLive,TSPtr<CExpressionBase> Operand,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 3377–3381

```
3378 Инициализирует — : CExprUnaryOp{Move(Operand), VstMappingType} , _bIsLive{bIsLive}
3380 Пустое тело функции.
```

<a id="sym-1594811"></a>

## uLang::CExprVar::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3383 · function

```
EAstNodeType uLang::CExprVar::GetNodeType() const
```

AST · строки 3383–3383

```
3383 Возвращает EAstNodeType::Definition_Var
```

<a id="sym-1594812"></a>

## uLang::CExprVar::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3384 · function

```
bool uLang::CExprVar::CanFail(const CAstPackage * Package) const
```

AST · строки 3384–3384

```
3384 Возвращает Operand()->CanFail(Package)
```

<a id="sym-1594813"></a>

## uLang::CExprVar::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3385 · function

```
CUTF8String uLang::CExprVar::GetErrorDesc() const
```

AST · строки 3385–3385

```
3385 Возвращает "var"
```

<a id="sym-1594814"></a>

## uLang::CExprLive::CExprLive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3394 · function

```
uLang::CExprLive::CExprLive(TSPtr<CExpressionBase> Operand,EVstMappingType VstMappingType=EVstMappingType::Ast)
```

AST · строки 3394–3397

```
3395 Инициализирует — : CExprUnaryOp{Move(Operand), VstMappingType}
3396 Пустое тело функции.
```

<a id="sym-1594815"></a>

## uLang::CExprLive::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3399 · function

```
EAstNodeType uLang::CExprLive::GetNodeType() const
```

AST · строки 3399–3399

```
3399 Возвращает EAstNodeType::Definition_Live
```

<a id="sym-1594816"></a>

## uLang::CExprLive::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3400 · function

```
bool uLang::CExprLive::CanFail(const CAstPackage * Package) const
```

AST · строки 3400–3400

```
3400 Возвращает Operand()->CanFail(Package)
```

<a id="sym-1594817"></a>

## uLang::CExprLive::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3401 · function

```
CUTF8String uLang::CExprLive::GetErrorDesc() const
```

AST · строки 3401–3401

```
3401 Возвращает "live"
```

<a id="sym-1594818"></a>

## uLang::CExprMakeNamed::CExprMakeNamed

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3410 · function

```
uLang::CExprMakeNamed::CExprMakeNamed(const CSymbol Name)
```

AST · строки 3410–3413

```
3411 Инициализирует — : _Name(Name)
3412 Пустое тело функции.
```

<a id="sym-1594819"></a>

## uLang::CExprMakeNamed::CExprMakeNamed

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3415 · function

```
uLang::CExprMakeNamed::CExprMakeNamed(const CSymbol Name,TSPtr<CExpressionBase> && NameIdentifier,TSPtr<CExpressionBase> && Argument)
```

AST · строки 3415–3420

```
3416 Инициализирует — : _Name(Name) , _NameIdentifier(Move(NameIdentifier)) , _Value(Move(Argument))
3419 Пустое тело функции.
```

<a id="sym-1594820"></a>

## uLang::CExprMakeNamed::GetName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3422 · function

```
const CSymbol & uLang::CExprMakeNamed::GetName() const
```

Границы Ctags · строки 3422–3422

```
3422 Возвращает _Name
```

<a id="sym-1594821"></a>

## uLang::CExprMakeNamed::GetNameIdentifier

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3423 · function

```
const TSPtr<CExpressionBase> & uLang::CExprMakeNamed::GetNameIdentifier() const
```

Границы Ctags · строки 3423–3423

```
3423 Возвращает _NameIdentifier
```

<a id="sym-1594822"></a>

## uLang::CExprMakeNamed::SetNameIdentifier

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3424 · function

```
void uLang::CExprMakeNamed::SetNameIdentifier(TSPtr<CExpressionBase> NameIdentifier)
```

AST · строки 3424–3424

```
3424 Записывает в _NameIdentifier значение Move(NameIdentifier)
```

<a id="sym-1594823"></a>

## uLang::CExprMakeNamed::GetValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3425 · function

```
const TSPtr<CExpressionBase> & uLang::CExprMakeNamed::GetValue() const
```

Границы Ctags · строки 3425–3425

```
3425 Возвращает _Value
```

<a id="sym-1594824"></a>

## uLang::CExprMakeNamed::SetValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3426 · function

```
void uLang::CExprMakeNamed::SetValue(TSPtr<CExpressionBase> Value)
```

AST · строки 3426–3426

```
3426 Записывает в _Value значение Move(Value)
```

<a id="sym-1594825"></a>

## uLang::CExprMakeNamed::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3427 · function

```
EAstNodeType uLang::CExprMakeNamed::GetNodeType() const
```

AST · строки 3427–3427

```
3427 Возвращает EAstNodeType::Invoke_MakeNamed
```

<a id="sym-1594826"></a>

## uLang::CExprMakeNamed::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3428 · function

```
CUTF8String uLang::CExprMakeNamed::GetErrorDesc() const
```

AST · строки 3428–3428

```
3428 Возвращает "named"
```

<a id="sym-1594827"></a>

## uLang::CExprMakeNamed::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3430 · function

```
void uLang::CExprMakeNamed::VisitChildren(SAstVisitor & Visitor) const
```

AST · строки 3430–3434

```
3432 Вызывает CExpressionBase::VisitChildren(Visitor)
3433 Вызывает Visitor.Visit("Value", _Value)
```

<a id="sym-1594828"></a>

## uLang::CExprMakeNamed::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3436 · function

```
void uLang::CExprMakeNamed::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 3436–3440

```
3438 Вызывает CExpressionBase::VisitImmediates(Visitor)
3439 Вызывает Visitor.VisitImmediate("Name", _Name.AsStringView())
```

<a id="sym-1594829"></a>

## uLang::CExprMakeNamed::FindFirstAsyncSubExpr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3442 · function

```
const CExpressionBase * uLang::CExprMakeNamed::FindFirstAsyncSubExpr(const CSemanticProgram & Program) const
```

AST · строки 3442–3445

```
3444 Возвращает _Value? _Value->FindFirstAsyncSubExpr(Program) : nullptr
```

<a id="sym-1594830"></a>

## uLang::CExprMakeNamed::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3447 · function

```
bool uLang::CExprMakeNamed::CanFail(const CAstPackage * Package) const
```

AST · строки 3447–3450

```
3449 Возвращает _Value? _Value->CanFail(Package) : false
```

<a id="sym-1594831"></a>

## uLang::CAstPackage::CAstPackage

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3501 · function

```
uLang::CAstPackage::CAstPackage(const CUTF8String & Name,const CUTF8String & VersePath,const EVerseScope VerseScope,const EPackageRole Role,const uint32_t EffectiveVerseVersion,const uint32_t UploadedAtFNVersion,const bool bAllowNative,const bool bTreatDefinitionsAsImplicit,const bool bAllowExperimental)
```

AST · строки 3501–3519

```
3510 Инициализирует — : _Name(Name) , _VersePath(VersePath) , _VerseScope(VerseScope) , _Role(Role) , _EffectiveVerseVersion(EffectiveVerseVersion) , _UploadedAtFNVersion(UploadedAtFNVersion) , _bAllowNative(bAllowNative) , _bTreatModulesAsImplicit(bTreatDefinitionsAsImplicit) , _bAllowExperimental(bAllowExperimental)
3519 Пустое тело функции.
```

<a id="sym-1594832"></a>

## uLang::CAstPackage::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3522 · function

```
EAstNodeType uLang::CAstPackage::GetNodeType() const
```

AST · строки 3522–3522

```
3522 Возвращает EAstNodeType::Context_Package
```

<a id="sym-1594833"></a>

## uLang::CAstPackage::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3523 · function

```
CUTF8String uLang::CAstPackage::GetErrorDesc() const
```

AST · строки 3523–3523

```
3523 Возвращает "package"
```

<a id="sym-1594834"></a>

## uLang::CAstPackage::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3524 · function

```
void uLang::CAstPackage::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление VisitMembers с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 3524–3524

```
3524 Вызывает VisitMembers(Visitor)
```

<a id="sym-1594835"></a>

## uLang::CAstPackage::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3525 · prototype

```
UE_API void uLang::CAstPackage::VisitImmediates(SAstVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592557)

<a id="sym-1594836"></a>

## uLang::CAstPackage::CanSeePackage

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3528 · prototype

```
UE_API bool uLang::CAstPackage::CanSeePackage(const CAstPackage & DependencyPackage) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592558)

Комментарий исходника

```
Determine if code in this package can see definitions in a different package.
```

<a id="sym-1594837"></a>

## uLang::CAstPackage::CanSeeDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3531 · prototype

```
UE_API bool uLang::CAstPackage::CanSeeDefinition(const CDefinition & Definition) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592559)

Комментарий исходника

```
Determine if the definition originates from this package or any of our dependencies
```

<a id="sym-1594838"></a>

## uLang::CAstCompilationUnit::Packages

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3541 · function

```
const TSRefArray<CAstPackage> & uLang::CAstCompilationUnit::Packages() const
```

Границы Ctags · строки 3541–3541

```
3541 Возвращает _Packages
```

<a id="sym-1594839"></a>

## uLang::CAstCompilationUnit::ReservePackages

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3542 · function

```
void uLang::CAstCompilationUnit::ReservePackages(int32_t Num)
```

Передаёт управление _Packages.Reserve с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 3542–3542

```
3542 Вызывает _Packages.Reserve(Num)
```

<a id="sym-1594840"></a>

## uLang::CAstCompilationUnit::AppendPackage

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3543 · function

```
void uLang::CAstCompilationUnit::AppendPackage(TSRef<CAstPackage> && Package)
```

AST · строки 3543–3543

```
3543 Вызывает _Packages.Add(Move(Package))
```

<a id="sym-1594841"></a>

## uLang::CAstCompilationUnit::GetRole

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3545 · prototype

```
UE_API EPackageRole uLang::CAstCompilationUnit::GetRole() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592560)

<a id="sym-1594842"></a>

## uLang::CAstCompilationUnit::IsAllowNative

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3546 · prototype

```
UE_API bool uLang::CAstCompilationUnit::IsAllowNative() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592561)

<a id="sym-1594843"></a>

## uLang::CAstCompilationUnit::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3549 · function

```
EAstNodeType uLang::CAstCompilationUnit::GetNodeType() const
```

AST · строки 3549–3549

```
3549 Возвращает EAstNodeType::Context_CompilationUnit
```

<a id="sym-1594844"></a>

## uLang::CAstCompilationUnit::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3550 · function

```
CUTF8String uLang::CAstCompilationUnit::GetErrorDesc() const
```

AST · строки 3550–3550

```
3550 Возвращает "compilation unit"
```

<a id="sym-1594845"></a>

## uLang::CAstCompilationUnit::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3551 · function

```
void uLang::CAstCompilationUnit::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.VisitArray с аргументами "Packages", _Packages. Сам вызов записан как отдельная инструкция.

AST · строки 3551–3551

```
3551 Вызывает Visitor.VisitArray("Packages", _Packages)
```

<a id="sym-1594846"></a>

## uLang::CAstProject::CAstProject

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3567 · function

```
uLang::CAstProject::CAstProject(const CUTF8StringView & Name)
```

AST · строки 3567–3567

```
3567 Инициализирует — : _Name(Name)
3567 Пустое тело функции.
```

<a id="sym-1594847"></a>

## uLang::CAstProject::OrderedCompilationUnits

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3569 · function

```
const TSRefArray<CAstCompilationUnit> & uLang::CAstProject::OrderedCompilationUnits() const
```

Границы Ctags · строки 3569–3569

```
3569 Возвращает _OrderedCompilationUnits
```

<a id="sym-1594848"></a>

## uLang::CAstProject::ReserveCompilationUnits

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3570 · function

```
void uLang::CAstProject::ReserveCompilationUnits(int32_t Num)
```

Передаёт управление _OrderedCompilationUnits.Reserve с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 3570–3570

```
3570 Вызывает _OrderedCompilationUnits.Reserve(Num)
```

<a id="sym-1594849"></a>

## uLang::CAstProject::AppendCompilationUnit

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3571 · function

```
void uLang::CAstProject::AppendCompilationUnit(TSRef<CAstCompilationUnit> && CompilationUnit)
```

AST · строки 3571–3571

```
3571 Вызывает _OrderedCompilationUnits.Add(Move(CompilationUnit))
```

<a id="sym-1594850"></a>

## uLang::CAstProject::FindPackageByName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3573 · prototype

```
UE_API const CAstPackage * uLang::CAstProject::FindPackageByName(const CUTF8String & PackageName) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592562)

<a id="sym-1594851"></a>

## uLang::CAstProject::GetNumPackages

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3574 · prototype

```
UE_API int32_t uLang::CAstProject::GetNumPackages() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592563)

<a id="sym-1594852"></a>

## uLang::CAstProject::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3577 · function

```
EAstNodeType uLang::CAstProject::GetNodeType() const
```

AST · строки 3577–3577

```
3577 Возвращает EAstNodeType::Context_Project
```

<a id="sym-1594853"></a>

## uLang::CAstProject::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3578 · function

```
CUTF8String uLang::CAstProject::GetErrorDesc() const
```

AST · строки 3578–3578

```
3578 Возвращает "project"
```

<a id="sym-1594854"></a>

## uLang::CAstProject::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3579 · function

```
void uLang::CAstProject::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.VisitArray с аргументами "CompilationUnits", _OrderedCompilationUnits. Сам вызов записан как отдельная инструкция.

AST · строки 3579–3579

```
3579 Вызывает Visitor.VisitArray("CompilationUnits", _OrderedCompilationUnits)
```

<a id="sym-1594855"></a>

## uLang::CAstProject::VisitImmediates

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3580 · function

```
void uLang::CAstProject::VisitImmediates(SAstVisitor & Visitor) const
```

AST · строки 3580–3580

```
3580 Вызывает CAstNode::VisitImmediates(Visitor)
3580 Вызывает Visitor.VisitImmediate("Name", _Name)
```

<a id="sym-1594856"></a>

## uLang::TAstFunctionVisitor::TAstFunctionVisitor

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3595 · function

```
uLang::TAstFunctionVisitor::TAstFunctionVisitor(FunctionType && Function)
```

AST · строки 3595–3595

```
3595 Инициализирует — : _Function(ForwardArg<FunctionType>(Function))
3595 Пустое тело функции.
```

<a id="sym-1594857"></a>

## uLang::TAstFunctionVisitor::Visit

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3596 · function

```
void uLang::TAstFunctionVisitor::Visit(const char * FieldName,CAstNode & AstNode)
```

Передаёт управление _Function с аргументами *this, AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 3596–3596

```
3596 Вызывает _Function(*this, AstNode)
```

<a id="sym-1594858"></a>

## uLang::TAstFunctionVisitor::VisitElement

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3597 · function

```
void uLang::TAstFunctionVisitor::VisitElement(CAstNode & AstNode)
```

Передаёт управление _Function с аргументами *this, AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 3597–3597

```
3597 Вызывает _Function(*this, AstNode)
```

<a id="sym-1594859"></a>

## uLang::CAstNode::VisitChildrenLambda

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3601 · function

```
void uLang::CAstNode::VisitChildrenLambda(FunctionType && Function) const
```

AST · строки 3601–3605

```
3603 Объявляет — TAstFunctionVisitor<FunctionType> FunctionVisitor(ForwardArg<FunctionType>(Function));
3604 Вызывает VisitChildren(FunctionVisitor)
```

<a id="sym-1594860"></a>

## uLang::TAsNullableTraitsOf::Cast

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3615 · function

```
TResult uLang::TAsNullableTraitsOf::Cast(TSPtr<CExpressionBase> X)
```

AST · строки 3615–3615

```
3615 Возвращает X.As<TOut>()
```

<a id="sym-1594861"></a>

## uLang::TAsNullableTraitsOf::Cast

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3622 · function

```
TResult uLang::TAsNullableTraitsOf::Cast(TSRef<CExpressionBase> X)
```

AST · строки 3622–3622

```
3622 Возвращает X.As<TOut>()
```

<a id="sym-1594862"></a>

## uLang::TAsNullableTraitsOf::Cast

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3629 · function

```
TResult uLang::TAsNullableTraitsOf::Cast(CExpressionBase * X)
```

AST · строки 3629–3629

```
3629 Возвращает static_cast<TOut*>(X)
```

<a id="sym-1594863"></a>

## uLang::TAsNullableTraitsOf::Cast

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3636 · function

```
TResult uLang::TAsNullableTraitsOf::Cast(const CExpressionBase * X)
```

AST · строки 3636–3636

```
3636 Возвращает static_cast<const TOut*>(X)
```

<a id="sym-1594864"></a>

## uLang::AsNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3643 · function

```
Traits::TResult uLang::AsNullable(TIn Expr)
```

AST с фрагментами · строки 3643–3656

```
3645 Операция — #define VISIT_AST_NODE_TYPE(Name, Class) \ if constexpr (std::is_same_v<TOut, Class>) \ { \ if (Expr && Expr->GetNodeType() == EAstNodeType::Name) \ { \ return Traits::Cast(Expr); \ } \ }
3653 Вызывает VERSE_VISIT_AST_NODE_TYPES(VISIT_AST_NODE_TYPE)
3654 Операция — #undef VISIT_AST_NODE_TYPE
3655 Возвращает nullptr
```

<a id="sym-1594865"></a>

## uLang::AsStringLiteral

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3658 · function

```
const char * uLang::AsStringLiteral(EAstNodeType Node)
```

AST с фрагментами · строки 3658–3664

```
3660 Операция — #define VISIT_AST_NODE_TYPE(Name, Class) if (Node == EAstNodeType::Name) { return #Name; }
3661 Вызывает VERSE_VISIT_AST_NODE_TYPES(VISIT_AST_NODE_TYPE)
3662 Операция — #undef VISIT_AST_NODE_TYPE
3663 Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1594866"></a>

## uLang::AsSubscriptCall

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3668 · prototype

```
UE_API const CExprInvocation * uLang::AsSubscriptCall(const CExpressionBase * Expr,const CSemanticProgram & Program)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592567)

Комментарий исходника

```
if Expr is a CallOp like X[A][B]...[Z] then return Expr as a CExprInvocation, otherwise return
nullptr
```

<a id="sym-1594867"></a>

## uLang::RemoveSubscripts

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Expression.h, строка 3673 · prototype

```
UE_API const CExpressionBase * uLang::RemoveSubscripts(const CExpressionBase * Expr,const CSemanticProgram & Program)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592568)

Комментарий исходника

```
if Expr is X[A][B]...[Z] then return X, otherwise return Expr
```

<a id="sym-1594868"></a>

## uLang::TFilteredDefinitionRange::Iterator::Iterator

Source/Runtime/VerseCompiler/Public/uLang/Semantics/FilteredDefinitionRange.h, строка 23 · function

```
uLang::TFilteredDefinitionRange::Iterator::Iterator(const TSRef<CDefinition> * Current,const TSRef<CDefinition> * End)
```

AST · строки 23–28

```
24 Инициализирует — : _Current(Current) , _End(End)
27 Вызывает FindNext()
```

<a id="sym-1594869"></a>

## uLang::TFilteredDefinitionRange::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/FilteredDefinitionRange.h, строка 30 · function

```
bool uLang::TFilteredDefinitionRange::operator ==(const Iterator & Lhs,const Iterator & Rhs)
```

AST · строки 30–34

```
32 Возвращает Lhs._Current == Rhs._Current && Lhs._End == Rhs._End
```

<a id="sym-1594870"></a>

## uLang::TFilteredDefinitionRange::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/FilteredDefinitionRange.h, строка 36 · function

```
bool uLang::TFilteredDefinitionRange::operator !=(const Iterator & Lhs,const Iterator & Rhs)
```

AST · строки 36–40

```
38 Возвращает Lhs._Current != Rhs._Current || Lhs._End != Rhs._End
```

<a id="sym-1594871"></a>

## uLang::TFilteredDefinitionRange::Iterator::operator ++

Source/Runtime/VerseCompiler/Public/uLang/Semantics/FilteredDefinitionRange.h, строка 42 · function

```
Iterator & uLang::TFilteredDefinitionRange::Iterator::operator ++()
```

Границы Ctags · строки 42–50

```
44 Если (_Current != _End)
46   Операция — ++_Current
47   Вызывает FindNext()
49 Возвращает *this
```

<a id="sym-1594872"></a>

## uLang::TFilteredDefinitionRange::Iterator::operator *

Source/Runtime/VerseCompiler/Public/uLang/Semantics/FilteredDefinitionRange.h, строка 52 · function

```
const TSRef<FilterClass> & uLang::TFilteredDefinitionRange::Iterator::operator *() const
```

Границы Ctags · строки 52–56

```
54 Вызывает ULANG_ASSERTF(_Current != _End && (*_Current)->IsA<FilterClass>(), "Invalid iterator state")
55 Возвращает _Current->As<FilterClass>()
```

<a id="sym-1594873"></a>

## uLang::TFilteredDefinitionRange::Iterator::operator ->

Source/Runtime/VerseCompiler/Public/uLang/Semantics/FilteredDefinitionRange.h, строка 58 · function

```
const FilterClass * uLang::TFilteredDefinitionRange::Iterator::operator ->() const
```

AST · строки 58–62

```
60 Вызывает ULANG_ASSERTF(_Current != _End && (*_Current)->IsA<FilterClass>(), "Invalid iterator state")
61 Возвращает _Current->As<FilterClass>().Get()
```

<a id="sym-1594874"></a>

## uLang::TFilteredDefinitionRange::Iterator::FindNext

Source/Runtime/VerseCompiler/Public/uLang/Semantics/FilteredDefinitionRange.h, строка 68 · function

```
void uLang::TFilteredDefinitionRange::Iterator::FindNext()
```

AST · строки 68–74

```
70 Цикл с условием — while (_Current != _End && !(*_Current)->IsA<FilterClass>())
72   Операция — ++_Current
```

<a id="sym-1594875"></a>

## uLang::TFilteredDefinitionRange::TFilteredDefinitionRange

Source/Runtime/VerseCompiler/Public/uLang/Semantics/FilteredDefinitionRange.h, строка 77 · function

```
uLang::TFilteredDefinitionRange::TFilteredDefinitionRange(const TSRef<CDefinition> * Begin,const TSRef<CDefinition> * End)
```

AST · строки 77–78

```
78 Инициализирует — : _Begin(Begin), _End(End)
78 Пустое тело функции.
```

<a id="sym-1594876"></a>

## uLang::TFilteredDefinitionRange::begin

Source/Runtime/VerseCompiler/Public/uLang/Semantics/FilteredDefinitionRange.h, строка 80 · function

```
Iterator uLang::TFilteredDefinitionRange::begin() const
```

Возвращает результат Iterator с аргументами _Begin, _End. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает Iterator(_Begin, _End)
```

<a id="sym-1594877"></a>

## uLang::TFilteredDefinitionRange::end

Source/Runtime/VerseCompiler/Public/uLang/Semantics/FilteredDefinitionRange.h, строка 81 · function

```
Iterator uLang::TFilteredDefinitionRange::end() const
```

Возвращает результат Iterator с аргументами _End, _End. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает Iterator(_End, _End)
```

<a id="sym-1594878"></a>

## uLang::operator -

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 17 · function

```
EInfinitySign uLang::operator -(EInfinitySign Sign)
```

AST · строки 17–20

```
19 Возвращает Sign == EInfinitySign::Negative ? EInfinitySign::Positive : EInfinitySign::Negative
```

<a id="sym-1594879"></a>

## uLang::TIntOrInfinity::TIntOrInfinity

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 25 · function

```
uLang::TIntOrInfinity::TIntOrInfinity(int64_t InFiniteInt)
```

AST · строки 25–28

```
26 Инициализирует — : MaybeFiniteInt(InFiniteInt)
27 Пустое тело функции.
```

<a id="sym-1594880"></a>

## uLang::TIntOrInfinity::Infinity

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 30 · function

```
TIntOrInfinity uLang::TIntOrInfinity::Infinity()
```

Возвращает результат TIntOrInfinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TIntOrInfinity()
```

<a id="sym-1594881"></a>

## uLang::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 32 · function

```
bool uLang::operator ==(int64_t Lhs,const TIntOrInfinity & Rhs)
```

AST · строки 32–35

```
34 Возвращает Rhs.IsFinite() && Lhs == Rhs.GetFiniteInt()
```

<a id="sym-1594882"></a>

## uLang::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 36 · function

```
bool uLang::operator <(int64_t Lhs,const TIntOrInfinity & Rhs)
```

AST · строки 36–41

```
38 Возвращает Rhs.IsInfinity() ? InfinitySign == EInfinitySign::Positive : Lhs < Rhs.GetFiniteInt()
```

<a id="sym-1594883"></a>

## uLang::operator >

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 42 · function

```
bool uLang::operator >(int64_t Lhs,const TIntOrInfinity & Rhs)
```

AST · строки 42–47

```
44 Возвращает Rhs.IsInfinity() ? InfinitySign == EInfinitySign::Negative : Lhs > Rhs.GetFiniteInt()
```

<a id="sym-1594884"></a>

## uLang::operator <=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 48 · function

```
bool uLang::operator <=(int64_t Lhs,const TIntOrInfinity & Rhs)
```

AST · строки 48–48

```
48 Возвращает Lhs == Rhs || Lhs < Rhs
```

<a id="sym-1594885"></a>

## uLang::operator >=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 49 · function

```
bool uLang::operator >=(int64_t Lhs,const TIntOrInfinity & Rhs)
```

AST · строки 49–49

```
49 Возвращает Lhs == Rhs || Lhs > Rhs
```

<a id="sym-1594886"></a>

## uLang::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 51 · function

```
bool uLang::operator <(const TIntOrInfinity & Lhs,int64_t Rhs)
```

Результат определяет оператор > для левого операнда Rhs и правого операнда Lhs.

AST · строки 51–51

```
51 Возвращает Rhs > Lhs
```

<a id="sym-1594887"></a>

## uLang::operator >

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 52 · function

```
bool uLang::operator >(const TIntOrInfinity & Lhs,int64_t Rhs)
```

Результат определяет оператор < для левого операнда Rhs и правого операнда Lhs.

AST · строки 52–52

```
52 Возвращает Rhs < Lhs
```

<a id="sym-1594888"></a>

## uLang::operator <=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 53 · function

```
bool uLang::operator <=(const TIntOrInfinity & Lhs,int64_t Rhs)
```

AST · строки 53–53

```
53 Возвращает Rhs == Lhs || Rhs > Lhs
```

<a id="sym-1594889"></a>

## uLang::operator >=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 54 · function

```
bool uLang::operator >=(const TIntOrInfinity & Lhs,int64_t Rhs)
```

AST · строки 54–54

```
54 Возвращает Rhs == Lhs || Rhs < Lhs
```

<a id="sym-1594890"></a>

## uLang::TIntOrInfinity::IsInfinity

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 56 · function

```
bool uLang::TIntOrInfinity::IsInfinity() const
```

AST · строки 56–56

```
56 Возвращает !IsFinite()
```

<a id="sym-1594891"></a>

## uLang::TIntOrInfinity::IsFinite

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 57 · function

```
bool uLang::TIntOrInfinity::IsFinite() const
```

Возвращает результат MaybeFiniteInt.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает MaybeFiniteInt.IsSet()
```

<a id="sym-1594892"></a>

## uLang::TIntOrInfinity::GetFiniteInt

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 58 · function

```
int64_t uLang::TIntOrInfinity::GetFiniteInt() const
```

Возвращает результат MaybeFiniteInt.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает MaybeFiniteInt.GetValue()
```

<a id="sym-1594893"></a>

## uLang::TIntOrInfinity::IsSafeToNegate

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 60 · function

```
bool uLang::TIntOrInfinity::IsSafeToNegate() const
```

AST · строки 60–67

```
62 Если (MaybeFiniteInt)
64   Возвращает *MaybeFiniteInt != INT64_MIN
66 Возвращает true
```

<a id="sym-1594894"></a>

## uLang::TIntOrInfinity::TIntOrInfinity

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 72 · function

```
uLang::TIntOrInfinity::TIntOrInfinity()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-1594895"></a>

## uLang::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 81 · function

```
bool uLang::operator ==(const TIntOrInfinity<LhsSign> & Lhs,const TIntOrInfinity<RhsSign> & Rhs)
```

AST · строки 81–91

```
83 Если (Lhs.IsInfinity())
85   Возвращает Rhs.IsInfinity() && LhsSign == RhsSign
87 Иначе
89   Возвращает Rhs.IsFinite() && Lhs.GetFiniteInt() == Rhs.GetFiniteInt()
```

<a id="sym-1594896"></a>

## uLang::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 94 · function

```
bool uLang::operator <(const TIntOrInfinity<LhsSign> & Lhs,const TIntOrInfinity<RhsSign> & Rhs)
```

AST · строки 94–113

```
96 Если (Lhs.IsInfinity() && Rhs.IsInfinity())
98   Возвращает LhsSign == EInfinitySign::Negative && RhsSign == EInfinitySign::Positive
101 Иначе
101   Если (Lhs.IsInfinity())
103     Возвращает LhsSign == EInfinitySign::Negative
105   Иначе
105     Если (Rhs.IsInfinity())
107       Возвращает RhsSign == EInfinitySign::Positive
109     Иначе
111       Возвращает Lhs.GetFiniteInt() < Rhs.GetFiniteInt()
```

<a id="sym-1594897"></a>

## uLang::operator <=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 115 · function

```
bool uLang::operator <=(const TIntOrInfinity<LhsSign> & Lhs,const TIntOrInfinity<RhsSign> & Rhs)
```

AST · строки 115–118

```
117 Возвращает Lhs == Rhs || Lhs < Rhs
```

<a id="sym-1594898"></a>

## uLang::operator >

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 120 · function

```
bool uLang::operator >(const TIntOrInfinity<LhsSign> & Lhs,const TIntOrInfinity<RhsSign> & Rhs)
```

Результат определяет оператор < для левого операнда Rhs и правого операнда Lhs.

AST · строки 120–123

```
122 Возвращает Rhs < Lhs
```

<a id="sym-1594899"></a>

## uLang::operator >=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 125 · function

```
bool uLang::operator >=(const TIntOrInfinity<LhsSign> & Lhs,const TIntOrInfinity<RhsSign> & Rhs)
```

AST · строки 125–128

```
127 Возвращает Lhs == Rhs || Rhs < Lhs
```

<a id="sym-1594900"></a>

## uLang::operator -

Source/Runtime/VerseCompiler/Public/uLang/Semantics/IntOrInfinity.h, строка 131 · function

```
TIntOrInfinity<-OperandSign> uLang::operator -(const TIntOrInfinity<OperandSign> & Operand)
```

AST · строки 131–142

```
133 Если (Operand.IsInfinity())
135   Возвращает TIntOrInfinity<-OperandSign>::Infinity()
137 Иначе
139   Вызывает ULANG_ASSERTF(Operand.GetFiniteInt() != INT64_MIN, "Can't negate INT64_MIN")
140   Возвращает TIntOrInfinity<-OperandSign>(-Operand.GetFiniteInt())
```

<a id="sym-1594901"></a>

## uLang::CModuleAlias::CModuleAlias

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ModuleAlias.h, строка 21 · function

```
uLang::CModuleAlias::CModuleAlias(const CSymbol & Name,CScope & EnclosingScope)
```

AST · строки 21–23

```
22 Инициализирует — : CDefinition(StaticDefinitionKind, EnclosingScope, Name)
23 Пустое тело функции.
```

<a id="sym-1594902"></a>

## uLang::CModuleAlias::Module

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ModuleAlias.h, строка 25 · function

```
const CModule * uLang::CModuleAlias::Module() const
```

AST · строки 25–25

```
25 Возвращает _Module
```

<a id="sym-1594903"></a>

## uLang::CModuleAlias::SetModule

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ModuleAlias.h, строка 26 · function

```
void uLang::CModuleAlias::SetModule(const CModule * Module)
```

Выполняет присваивание _Module из Module. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в _Module значение Module
```

<a id="sym-1594904"></a>

## uLang::CModuleAlias::SetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ModuleAlias.h, строка 29 · function

```
void uLang::CModuleAlias::SetAstNode(CExprImport * AstNode)
```

Передаёт управление CDefinition::SetAstNode с аргументами AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает CDefinition::SetAstNode(AstNode)
```

<a id="sym-1594905"></a>

## uLang::CModuleAlias::GetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ModuleAlias.h, строка 30 · function

```
CExprImport * uLang::CModuleAlias::GetAstNode() const
```

AST · строки 30–30

```
30 Возвращает static_cast<CExprImport*>(CDefinition::GetAstNode())
```

<a id="sym-1594906"></a>

## uLang::CModuleAlias::SetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ModuleAlias.h, строка 32 · function

```
void uLang::CModuleAlias::SetIrNode(CExprImport * AstNode)
```

Передаёт управление CDefinition::SetIrNode с аргументами AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает CDefinition::SetIrNode(AstNode)
```

<a id="sym-1594907"></a>

## uLang::CModuleAlias::GetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ModuleAlias.h, строка 33 · function

```
CExprImport * uLang::CModuleAlias::GetIrNode(bool bForce=false) const
```

AST · строки 33–33

```
33 Возвращает static_cast<CExprImport*>(CDefinition::GetIrNode(bForce))
```

<a id="sym-1594908"></a>

## uLang::CModuleAlias::IsPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ModuleAlias.h, строка 35 · function

```
bool uLang::CModuleAlias::IsPersistenceCompatConstraint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-1594909"></a>

## uLang::CModuleAlias::IsEntitlementCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ModuleAlias.h, строка 37 · function

```
bool uLang::CModuleAlias::IsEntitlementCompatConstraint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1594910"></a>

## uLang::QualifyAllAnalyzedIdentifiers

Source/Runtime/VerseCompiler/Public/uLang/Semantics/QualifierUtils.h, строка 7 · prototype

```
TArray<Verse::Vst::TNodeRef<Verse::Vst::Node>> uLang::QualifyAllAnalyzedIdentifiers(bool bVerbose,const TSRef<CSemanticProgram> & Program,Verse::Vst::TNodeRef<Verse::Vst::Node> & Root)
```

Реализация для этой записи пока не установлена.

<a id="sym-1594911"></a>

## uLang::FindUnresolvedIdentifiers

Source/Runtime/VerseCompiler/Public/uLang/Semantics/QualifierUtils.h, строка 9 · prototype

```
TArray<const CExpressionBase * > uLang::FindUnresolvedIdentifiers(const TSRef<CSemanticProgram> &,const CAstNode & RootNode)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591667)

<a id="sym-1594912"></a>

## uLang::VerifyAllQualified

Source/Runtime/VerseCompiler/Public/uLang/Semantics/QualifierUtils.h, строка 12 · prototype

```
bool uLang::VerifyAllQualified(const TSRef<CSemanticProgram> & Program)
```

Реализация для этой записи пока не установлена.

<a id="sym-1594913"></a>

## uLang::FindResolvedIdentifiersWithoutDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/QualifierUtils.h, строка 14 · prototype

```
TArray<const CExpressionBase * > uLang::FindResolvedIdentifiersWithoutDefinitions(const TSRef<CSemanticProgram> &,const CAstNode & RootNode)
```

[Разбор связанной реализации](symbols-1592.md#sym-1591662)

<a id="sym-1594914"></a>

## uLang::CScopedAccessLevelDefinition::CScopedAccessLevelDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ScopedAccessLevelType.h, строка 26 · prototype

```
UE_API uLang::CScopedAccessLevelDefinition::CScopedAccessLevelDefinition(TOptional<CSymbol> ClassName,CScope & EnclosingScope)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592569)

<a id="sym-1594915"></a>

## uLang::CScopedAccessLevelDefinition::SetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ScopedAccessLevelType.h, строка 32 · prototype

```
UE_API void uLang::CScopedAccessLevelDefinition::SetAstNode(CExprScopedAccessLevelDefinition * AstNode)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592570)

Комментарий исходника

```
CDefinition interface glue.
```

<a id="sym-1594916"></a>

## uLang::CScopedAccessLevelDefinition::GetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ScopedAccessLevelType.h, строка 33 · prototype

```
UE_API CExprScopedAccessLevelDefinition * uLang::CScopedAccessLevelDefinition::GetAstNode() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592571)

<a id="sym-1594917"></a>

## uLang::CScopedAccessLevelDefinition::SetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ScopedAccessLevelType.h, строка 35 · prototype

```
UE_API void uLang::CScopedAccessLevelDefinition::SetIrNode(CExprScopedAccessLevelDefinition * AstNode)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592572)

<a id="sym-1594918"></a>

## uLang::CScopedAccessLevelDefinition::GetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ScopedAccessLevelType.h, строка 36 · prototype

```
UE_API CExprScopedAccessLevelDefinition * uLang::CScopedAccessLevelDefinition::GetIrNode(bool bForce=false) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592573)

<a id="sym-1594919"></a>

## uLang::CScopedAccessLevelDefinition::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/ScopedAccessLevelType.h, строка 38 · prototype

```
UE_API CUTF8String uLang::CScopedAccessLevelDefinition::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592574)

<a id="sym-1594920"></a>

## uLang::CClass::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 64 · function

```
bool uLang::CClass::operator ==(const Key & Left,const Key & Right)
```

Результат определяет оператор == для левого операнда Left._TypeVariableSubstitutions и правого операнда Right._TypeVariableSubstitutions.

AST · строки 64–68

```
66 Возвращает Left._TypeVariableSubstitutions == Right._TypeVariableSubstitutions
```

<a id="sym-1594921"></a>

## uLang::CClass::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 70 · function

```
bool uLang::CClass::operator !=(const Key & Left,const Key & Right)
```

Результат определяет оператор != для левого операнда Left._TypeVariableSubstitutions и правого операнда Right._TypeVariableSubstitutions.

AST · строки 70–74

```
72 Возвращает Left._TypeVariableSubstitutions != Right._TypeVariableSubstitutions
```

<a id="sym-1594922"></a>

## uLang::CClass::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 76 · function

```
bool uLang::CClass::operator <(const Key & Left,const Key & Right)
```

Результат определяет оператор < для левого операнда Left._TypeVariableSubstitutions и правого операнда Right._TypeVariableSubstitutions.

AST · строки 76–79

```
78 Возвращает Left._TypeVariableSubstitutions < Right._TypeVariableSubstitutions
```

<a id="sym-1594923"></a>

## uLang::CClass::operator Key

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 82 · function

```
uLang::CClass::operator Key() const
```

Границы Ctags · строки 82–85

```
84 Возвращает { _TypeVariableSubstitutions }
```

<a id="sym-1594924"></a>

## uLang::CClass::CClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 99 · prototype

```
UE_API uLang::CClass::CClass(CClassDefinition *,CScope & EnclosingScope,CClass * Superclass=nullptr,TArray<CInterface * > && SuperInterfaces={},EStructOrClass=EStructOrClass::Class,SEffectSet ConstructorEffects=EffectSets::ClassAndInterfaceDefault)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592576)

Комментарий исходника

```
Construct a generalized positive class
```

<a id="sym-1594925"></a>

## uLang::CClass::CClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 108 · prototype

```
UE_API uLang::CClass::CClass(CScope * ParentScope,CClassDefinition *,EStructOrClass,CClass * Superclass,TArray<CInterface * > && SuperInterfaces,SEffectSet ConstructorEffects,CClass * GeneralizedClass,TArray<STypeVariableSubstitution>)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592577)

Комментарий исходника

```
Construct a positive class instantiation
```

<a id="sym-1594926"></a>

## uLang::CClass::CClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 119 · prototype

```
UE_API uLang::CClass::CClass(CClass * PositiveClass)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592578)

Комментарий исходника

```
Construct a negative class from a positive class
```

<a id="sym-1594927"></a>

## uLang::CClass::GetTypeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 123 · prototype

```
UE_API const CTypeType * uLang::CClass::GetTypeType() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592580)

<a id="sym-1594928"></a>

## uLang::CClass::SetSuperclass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 125 · prototype

```
UE_API void uLang::CClass::SetSuperclass(CClass * SuperClass)
```

[Разбор связанной реализации](symbols-1595.md#sym-1594991)

<a id="sym-1594929"></a>

## uLang::CClass::IsClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 128 · prototype

```
bool uLang::CClass::IsClass(const CClass & Class) const
```

[Разбор связанной реализации](symbols-1595.md#sym-1594992)

Комментарий исходника

```
Determine if current class is the same class or a subclass of the specified `Class`
```

<a id="sym-1594930"></a>

## uLang::CClass::IsSubclassOf

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 131 · prototype

```
bool uLang::CClass::IsSubclassOf(const CClass & Superclass) const
```

[Разбор связанной реализации](symbols-1595.md#sym-1594993)

Комментарий исходника

```
Determine if current class is a subclass / descendant / child of the specified `Class` (and not the same class!)
```

<a id="sym-1594931"></a>

## uLang::CClass::IsSuperclassOf

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 134 · prototype

```
bool uLang::CClass::IsSuperclassOf(const CClass & Subclass) const
```

[Разбор связанной реализации](symbols-1595.md#sym-1594994)

Комментарий исходника

```
Determine if current class is a superclass / ancestor / parent of the specified `Class` (and not the same class!)
```

<a id="sym-1594932"></a>

## uLang::CClass::ImplementsInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 137 · prototype

```
UE_API bool uLang::CClass::ImplementsInterface(const CInterface & Interface) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592603)

Комментарий исходника

```
Determine if current class implements `Interface`
```

<a id="sym-1594933"></a>

## uLang::CClass::IsStruct

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 140 · function

```
bool uLang::CClass::IsStruct() const
```

Результат определяет оператор == для левого операнда _StructOrClass и правого операнда EStructOrClass::Struct.

AST · строки 140–140

```
140 Возвращает _StructOrClass == EStructOrClass::Struct
```

<a id="sym-1594934"></a>

## uLang::CClass::IsNative

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 142 · function

```
bool uLang::CClass::IsNative() const
```

AST · строки 142–142

```
142 Возвращает Definition()->IsNative()
```

<a id="sym-1594935"></a>

## uLang::CClass::IsNativeRepresentation

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 144 · prototype

```
bool uLang::CClass::IsNativeRepresentation() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592581)

<a id="sym-1594936"></a>

## uLang::CClass::IsAbstract

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 146 · prototype

```
UE_API bool uLang::CClass::IsAbstract() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592582)

<a id="sym-1594937"></a>

## uLang::CClass::IsPersistent

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 148 · prototype

```
UE_API bool uLang::CClass::IsPersistent() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592583)

<a id="sym-1594938"></a>

## uLang::CClass::IsModuleScopedVarWeakMapKey

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 150 · prototype

```
UE_API bool uLang::CClass::IsModuleScopedVarWeakMapKey() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592584)

<a id="sym-1594939"></a>

## uLang::CClass::IsUnique

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 152 · prototype

```
UE_API bool uLang::CClass::IsUnique() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592585)

<a id="sym-1594940"></a>

## uLang::CClass::HasOrInheritsVar

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 154 · prototype

```
UE_API bool uLang::CClass::HasOrInheritsVar(CVisitSet & VisitSet) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592586)

<a id="sym-1594941"></a>

## uLang::CClass::HasOrInheritsVar

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 156 · function

```
bool uLang::CClass::HasOrInheritsVar() const
```

AST · строки 156–160

```
158 Объявляет — CVisitSet VisitSet;
159 Возвращает HasOrInheritsVar(VisitSet)
```

<a id="sym-1594942"></a>

## uLang::CClass::HasConcreteAttribute

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 163 · prototype

```
UE_API bool uLang::CClass::HasConcreteAttribute() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592587)

Комментарий исходника

```
Does this class hold a concrete attribute?
```

<a id="sym-1594943"></a>

## uLang::CClass::FindConcreteBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 166 · prototype

```
UE_API const CClass * uLang::CClass::FindConcreteBase() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592588)

Комментарий исходника

```
Return first class in the inheritance chain that contains the concrete attribute or null
```

<a id="sym-1594944"></a>

## uLang::CClass::FindInitialConcreteBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 169 · prototype

```
UE_API const CClass * uLang::CClass::FindInitialConcreteBase() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592589)

Комментарий исходника

```
Return topmost class in the inheritance chain that contains the concrete attribute or null
```

<a id="sym-1594945"></a>

## uLang::CClass::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 172 · function

```
bool uLang::CClass::IsExplicitlyConcrete() const
```

AST · строки 172–172

```
172 Возвращает FindConcreteBase() != nullptr
```

<a id="sym-1594946"></a>

## uLang::CClass::HasCastableAttribute

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 175 · prototype

```
UE_API bool uLang::CClass::HasCastableAttribute() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592590)

Комментарий исходника

```
Does this class hold a castable attribute?
```

<a id="sym-1594947"></a>

## uLang::CClass::FindExplicitlyCastableBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 178 · prototype

```
UE_API const CNominalType * uLang::CClass::FindExplicitlyCastableBase() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592591)

Комментарий исходника

```
Return first class in the inheritance chain that contains the castable attribute. Otherwise null
```

<a id="sym-1594948"></a>

## uLang::CClass::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 181 · function

```
bool uLang::CClass::IsExplicitlyCastable() const
```

AST · строки 181–181

```
181 Возвращает FindExplicitlyCastableBase() != nullptr
```

<a id="sym-1594949"></a>

## uLang::CClass::HasFinalSuperBaseAttribute

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 184 · prototype

```
UE_API bool uLang::CClass::HasFinalSuperBaseAttribute() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592592)

Комментарий исходника

```
Does this class hold a <final_super_base> attribute?
```

<a id="sym-1594950"></a>

## uLang::CClass::HasFinalSuperAttribute

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 187 · prototype

```
UE_API bool uLang::CClass::HasFinalSuperAttribute() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592593)

Комментарий исходника

```
Does this class hold a <final_super> attribute?
```

<a id="sym-1594951"></a>

## uLang::CClass::GetScopeName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 190 · function

```
CSymbol uLang::CClass::GetScopeName() const
```

AST · строки 190–190

```
190 Возвращает Definition()->GetName()
```

<a id="sym-1594952"></a>

## uLang::CClass::ScopeAsType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 191 · function

```
const CTypeBase * uLang::CClass::ScopeAsType() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 191–191

```
191 Возвращает this
```

<a id="sym-1594953"></a>

## uLang::CClass::ScopeAsDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 192 · function

```
const CDefinition * uLang::CClass::ScopeAsDefinition() const
```

Возвращает результат Definition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает Definition()
```

<a id="sym-1594954"></a>

## uLang::CClass::GetDefaultDefinitionAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 193 · prototype

```
UE_API SAccessLevel uLang::CClass::GetDefaultDefinitionAccessLevel() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592594)

<a id="sym-1594955"></a>

## uLang::CClass::GetNegativeScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 194 · function

```
CScope * uLang::CClass::GetNegativeScope() const
```

AST · строки 194–194

```
194 Возвращает _NegativeClass
```

<a id="sym-1594956"></a>

## uLang::CClass::FindDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 197 · prototype

```
UE_API SmallDefinitionArray uLang::CClass::FindDefinitions(const CSymbol & Name,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet & VisitSet) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592596)

Комментарий исходника

```
CLogicalScope interface.
```

<a id="sym-1594957"></a>

## uLang::CClass::ForAllDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 204 · prototype

```
UE_API void uLang::CClass::ForAllDefinitions(EMemberOrigin Origin,const TFunction<void (const CDefinition &)> & Functor,CVisitSet & VisitSet) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592597)

<a id="sym-1594958"></a>

## uLang::CClass::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 210 · prototype

```
UE_API CUTF8String uLang::CClass::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592595)

Комментарий исходника

```
CTypeBase interface.
```

<a id="sym-1594959"></a>

## uLang::CClass::FindInstanceMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 211 · prototype

```
UE_API SmallDefinitionArray uLang::CClass::FindInstanceMember(const CSymbol & Name,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet & VisitSet) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592598)

<a id="sym-1594960"></a>

## uLang::CClass::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 212 · prototype

```
UE_API EComparability uLang::CClass::GetComparability() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592599)

<a id="sym-1594961"></a>

## uLang::CClass::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 213 · prototype

```
UE_API EComparability uLang::CClass::GetComparability(CVisitSet &) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592600)

<a id="sym-1594962"></a>

## uLang::CClass::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 214 · prototype

```
UE_API bool uLang::CClass::IsPersistable() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592601)

<a id="sym-1594963"></a>

## uLang::CClass::SetRevision

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 215 · prototype

```
void uLang::CClass::SetRevision(SemanticRevision Revision)
```

[Разбор связанной реализации](symbols-1595.md#sym-1594995)

<a id="sym-1594964"></a>

## uLang::CClass::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 216 · function

```
bool uLang::CClass::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 216–216

```
216 Возвращает true
```

<a id="sym-1594965"></a>

## uLang::CClass::CanBePredictsVarDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 217 · function

```
bool uLang::CClass::CanBePredictsVarDataType() const
```

AST · строки 217–217

```
217 Возвращает !IsStruct()
```

<a id="sym-1594966"></a>

## uLang::CClass::Definition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 220 · prototype

```
const CDefinition * uLang::CClass::Definition() const
```

[Разбор связанной реализации](symbols-1595.md#sym-1594990)

Комментарий исходника

```
CNominalType interface.
```

<a id="sym-1594967"></a>

## uLang::CClass::ForEachAncestorClassOrInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 223 · function

```
void uLang::CClass::ForEachAncestorClassOrInterface(const TFunc & Func)
```

AST · строки 223–233

```
225 Перебор — for (CInterface* Interface : _AllInheritedInterfaces)
227   Вызывает Func(Interface, nullptr, Interface)
229 Цикл — for (CClass* Class = _Superclass; Class; Class = Class->_Superclass)
231   Вызывает Func(Class, Class, nullptr)
```

<a id="sym-1594968"></a>

## uLang::CClass::GetAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 235 · prototype

```
const CAttributable & uLang::CClass::GetAttributes() const
```

[Разбор связанной реализации](symbols-1595.md#sym-1594996)

<a id="sym-1594969"></a>

## uLang::CClass::GetAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 236 · prototype

```
CAttributable & uLang::CClass::GetAttributes()
```

[Разбор связанной реализации](symbols-1595.md#sym-1594997)

<a id="sym-1594970"></a>

## uLang::CClass::HasCyclesBroken

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 238 · prototype

```
bool uLang::CClass::HasCyclesBroken() const
```

[Разбор связанной реализации](symbols-1595.md#sym-1594998)

<a id="sym-1594971"></a>

## uLang::CClass::IsParametric

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 240 · function

```
bool uLang::CClass::IsParametric() const
```

AST · строки 240–243

```
242 Возвращает !!(_OwnedNegativeClass ? _TypeVariableSubstitutions : _NegativeClass->_TypeVariableSubstitutions).Num()
```

<a id="sym-1594972"></a>

## uLang::CClass::IsPersonaConstructible

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 245 · prototype

```
UE_API bool uLang::CClass::IsPersonaConstructible() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592602)

<a id="sym-1594973"></a>

## uLang::CClass::IsClassSlowPath

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 249 · prototype

```
UE_API bool uLang::CClass::IsClassSlowPath(const CClass & Class) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592579)

Комментарий исходника

```
The slow-path for `IsClass`, used when `HasCyclesBroken` is false.
```

<a id="sym-1594974"></a>

## uLang::CClassDefinition::CClassDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 258 · function

```
uLang::CClassDefinition::CClassDefinition(const CSymbol & ClassName,CScope & EnclosingScope,CClass * Superclass=nullptr,TArray<CInterface * > && SuperInterfaces={},EStructOrClass StructOrClass=EStructOrClass::Class)
```

AST · строки 258–265

```
263 Инициализирует — : CDefinition(StaticDefinitionKind, EnclosingScope, ClassName) , CClass(this, EnclosingScope, Superclass, Move(SuperInterfaces), StructOrClass)
265 Пустое тело функции.
```

<a id="sym-1594975"></a>

## uLang::CClassDefinition::DerivedConstructorAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 269 · function

```
SAccessLevel uLang::CClassDefinition::DerivedConstructorAccessLevel() const
```

Возвращает результат _ConstructorAccessLevel.Get с аргументами SAccessLevel::EKind::Public. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает _ConstructorAccessLevel.Get(SAccessLevel::EKind::Public)
```

<a id="sym-1594976"></a>

## uLang::CClassDefinition::SetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 275 · prototype

```
UE_API void uLang::CClassDefinition::SetAstNode(CExprClassDefinition * AstNode)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592604)

Комментарий исходника

```
CDefinition interface.
```

<a id="sym-1594977"></a>

## uLang::CClassDefinition::GetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 276 · prototype

```
UE_API CExprClassDefinition * uLang::CClassDefinition::GetAstNode() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592605)

<a id="sym-1594978"></a>

## uLang::CClassDefinition::SetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 278 · prototype

```
UE_API void uLang::CClassDefinition::SetIrNode(CExprClassDefinition * AstNode)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592607)

<a id="sym-1594979"></a>

## uLang::CClassDefinition::GetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 279 · prototype

```
UE_API CExprClassDefinition * uLang::CClassDefinition::GetIrNode(bool bForce=false) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592608)

<a id="sym-1594980"></a>

## uLang::CClassDefinition::DefinitionAsLogicalScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 281 · function

```
const CLogicalScope * uLang::CClassDefinition::DefinitionAsLogicalScopeNullable() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 281–281

```
281 Возвращает this
```

<a id="sym-1594981"></a>

## uLang::CClassDefinition::FindMembersWithPredictsAttribute

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 283 · prototype

```
UE_API TArray<TSRef<CExpressionBase>> uLang::CClassDefinition::FindMembersWithPredictsAttribute(bool bIncludeSupers=false) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592606)

<a id="sym-1594982"></a>

## uLang::CClassDefinition::IsPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 285 · function

```
bool uLang::CClassDefinition::IsPersistenceCompatConstraint() const
```

AST · строки 285–285

```
285 Возвращает _bPersistenceCompatConstraint
```

<a id="sym-1594983"></a>

## uLang::CClassDefinition::MarkPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 287 · prototype

```
UE_API void uLang::CClassDefinition::MarkPersistenceCompatConstraint() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592609)

<a id="sym-1594984"></a>

## uLang::CClassDefinition::IsEntitlementCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 289 · function

```
bool uLang::CClassDefinition::IsEntitlementCompatConstraint() const
```

AST · строки 289–289

```
289 Возвращает _bEntitlementCompatConstraint
```

<a id="sym-1594985"></a>

## uLang::CClassDefinition::MarkEntitlementCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 291 · prototype

```
UE_API void uLang::CClassDefinition::MarkEntitlementCompatConstraint() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592610)

<a id="sym-1594986"></a>

## uLang::CInstantiatedClass::CInstantiatedClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 301 · function

```
uLang::CInstantiatedClass::CInstantiatedClass(CSemanticProgram & Program,const CClass & Class,ETypePolarity Polarity,TArray<STypeVariableSubstitution> Arguments)
```

AST · строки 301–305

```
302 Инициализирует — : CInstantiatedType(Program, Polarity, Move(Arguments)) , _Class(&Class)
304 Пустое тело функции.
```

<a id="sym-1594987"></a>

## uLang::CInstantiatedClass::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 307 · function

```
bool uLang::CInstantiatedClass::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 307–307

```
307 Возвращает true
```

<a id="sym-1594988"></a>

## uLang::CInstantiatedClass::CreateNormalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 310 · prototype

```
UE_API const CNormalType & uLang::CInstantiatedClass::CreateNormalType() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592611)

<a id="sym-1594989"></a>

## uLang::InstantiateClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 317 · prototype

```
CClass * uLang::InstantiateClass(const CClass &,ETypePolarity,const TArray<STypeVariableSubstitution> &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592613)

Комментарий исходника

```
Eagerly instantiate a class.
```

<a id="sym-1594990"></a>

## uLang::CClass::Definition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 324 · function

```
const CDefinition * uLang::CClass::Definition() const
```

AST · строки 324–327

```
326 Возвращает _Definition
```

<a id="sym-1594991"></a>

## uLang::CClass::SetSuperclass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 330 · function

```
void uLang::CClass::SetSuperclass(CClass * Superclass)
```

Выполняет присваивание _Superclass из Superclass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 330–334

```
333 Записывает в _Superclass значение Superclass
```

<a id="sym-1594992"></a>

## uLang::CClass::IsClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 337 · function

```
bool uLang::CClass::IsClass(const CClass & Class) const
```

AST · строки 337–347

```
339 Если (ULANG_LIKELY(HasCyclesBroken()))
341   Возвращает (this == &Class) || this->IsSubclassOf(Class)
343 Иначе
345   Возвращает IsClassSlowPath(Class)
```

<a id="sym-1594993"></a>

## uLang::CClass::IsSubclassOf

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 350 · function

```
bool uLang::CClass::IsSubclassOf(const CClass & Superclass) const
```

AST · строки 350–365

```
352 Объявляет — const CClass* RelatedClass = _Superclass;
354 Цикл с условием — while (RelatedClass)
356   Если (RelatedClass == &Superclass)
358     Возвращает true
361   Записывает в RelatedClass значение RelatedClass->_Superclass
364 Возвращает false
```

<a id="sym-1594994"></a>

## uLang::CClass::IsSuperclassOf

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 368 · function

```
bool uLang::CClass::IsSuperclassOf(const CClass & Subclass) const
```

AST · строки 368–383

```
370 Объявляет — const CClass* RelatedClass = Subclass._Superclass;
372 Цикл с условием — while (RelatedClass)
374   Если (RelatedClass == this)
376     Возвращает true
379   Записывает в RelatedClass значение RelatedClass->_Superclass
382 Возвращает false
```

<a id="sym-1594995"></a>

## uLang::CClass::SetRevision

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 386 · function

```
void uLang::CClass::SetRevision(SemanticRevision Revision)
```

AST · строки 386–400

```
388 Объявляет — CClass* Class = this;
389 Тело цикла — do
391   Вызывает ULANG_ENSUREF(Revision >= Class->GetRevision(), "Revision to be set must not be smaller than existing revisions.")
392   Если (Class->GetRevision() == Revision)
394     Выходит из ближайшего цикла или switch — break;
397   Вызывает Class->CLogicalScope::SetRevision(Revision)
398   Записывает в Class значение Class->_Superclass
389 Условие продолжения — (Class)
```

<a id="sym-1594996"></a>

## uLang::CClass::GetAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 402 · function

```
const CAttributable & uLang::CClass::GetAttributes() const
```

Возвращает результат _Definition->GetAttributes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 402–405

```
404 Возвращает _Definition->GetAttributes()
```

<a id="sym-1594997"></a>

## uLang::CClass::GetAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 407 · function

```
CAttributable & uLang::CClass::GetAttributes()
```

Возвращает результат _Definition->GetAttributes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 407–410

```
409 Возвращает _Definition->GetAttributes()
```

<a id="sym-1594998"></a>

## uLang::CClass::HasCyclesBroken

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticClass.h, строка 412 · function

```
bool uLang::CClass::HasCyclesBroken() const
```

AST · строки 412–415

```
414 Возвращает _Definition->_bHasCyclesBroken
```

<a id="sym-1594999"></a>

## uLang::CEnumerator::CEnumerator

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 38 · prototype

```
UE_API uLang::CEnumerator::CEnumerator(CEnumeration & Enumeration,const CSymbol & Name,int32_t Value)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592614)

<a id="sym-1595000"></a>

## uLang::CEnumerator::AsCode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 40 · prototype

```
UE_API CUTF8String uLang::CEnumerator::AsCode() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592615)

