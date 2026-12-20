# Записи 1595001–1596000

[По модулям](README.md) · [Предыдущий том](symbols-1595.md) · [Следующий том](symbols-1597.md)

<a id="sym-1595001"></a>

## uLang::CEnumerator::SetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 43 · prototype

```
UE_API void uLang::CEnumerator::SetAstNode(CExprEnumLiteral * AstNode)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592616)

Комментарий исходника

```
CDefinition interface.
```

<a id="sym-1595002"></a>

## uLang::CEnumerator::GetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 44 · prototype

```
UE_API CExprEnumLiteral * uLang::CEnumerator::GetAstNode() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592617)

<a id="sym-1595003"></a>

## uLang::CEnumerator::SetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 46 · prototype

```
UE_API void uLang::CEnumerator::SetIrNode(CExprEnumLiteral * AstNode)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592618)

<a id="sym-1595004"></a>

## uLang::CEnumerator::GetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 47 · prototype

```
UE_API CExprEnumLiteral * uLang::CEnumerator::GetIrNode(bool bForce=false) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592619)

<a id="sym-1595005"></a>

## uLang::CEnumerator::IsPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 49 · prototype

```
UE_API bool uLang::CEnumerator::IsPersistenceCompatConstraint() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592620)

<a id="sym-1595006"></a>

## uLang::CEnumerator::IsEntitlementCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 51 · function

```
bool uLang::CEnumerator::IsEntitlementCompatConstraint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1595007"></a>

## uLang::CEnumeration::CEnumeration

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 67 · prototype

```
UE_API uLang::CEnumeration::CEnumeration(const CSymbol & Name,CScope & EnclosingScope)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592621)

<a id="sym-1595008"></a>

## uLang::CEnumeration::CreateEnumerator

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 69 · prototype

```
UE_API CEnumerator & uLang::CEnumeration::CreateEnumerator(const CSymbol & EnumeratorName,int32_t Value)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592622)

<a id="sym-1595009"></a>

## uLang::CEnumeration::FindTypeMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 73 · prototype

```
UE_API SmallDefinitionArray uLang::CEnumeration::FindTypeMember(const CSymbol & Name,EMemberOrigin Origin,const SQualifier & Qualifier,CVisitSet & VisitSet) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592623)

<a id="sym-1595010"></a>

## uLang::CEnumeration::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 74 · function

```
EComparability uLang::CEnumeration::GetComparability() const
```

AST · строки 74–74

```
74 Возвращает EComparability::ComparableAndHashable
```

<a id="sym-1595011"></a>

## uLang::CEnumeration::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 75 · prototype

```
UE_API bool uLang::CEnumeration::IsPersistable() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592624)

<a id="sym-1595012"></a>

## uLang::CEnumeration::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 76 · function

```
bool uLang::CEnumeration::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-1595013"></a>

## uLang::CEnumeration::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 77 · function

```
bool uLang::CEnumeration::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–77

```
77 Возвращает false
```

<a id="sym-1595014"></a>

## uLang::CEnumeration::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 78 · function

```
bool uLang::CEnumeration::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-1595015"></a>

## uLang::CEnumeration::CanBePredictsVarDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 79 · function

```
bool uLang::CEnumeration::CanBePredictsVarDataType() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-1595016"></a>

## uLang::CEnumeration::Definition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 82 · function

```
const CDefinition * uLang::CEnumeration::Definition() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 82–82

```
82 Возвращает this
```

<a id="sym-1595017"></a>

## uLang::CEnumeration::GetScopeName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 85 · function

```
CSymbol uLang::CEnumeration::GetScopeName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает GetName()
```

<a id="sym-1595018"></a>

## uLang::CEnumeration::ScopeAsType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 86 · function

```
const CTypeBase * uLang::CEnumeration::ScopeAsType() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 86–86

```
86 Возвращает this
```

<a id="sym-1595019"></a>

## uLang::CEnumeration::ScopeAsDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 87 · function

```
const CDefinition * uLang::CEnumeration::ScopeAsDefinition() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 87–87

```
87 Возвращает this
```

<a id="sym-1595020"></a>

## uLang::CEnumeration::GetDefaultDefinitionAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 88 · prototype

```
UE_API SAccessLevel uLang::CEnumeration::GetDefaultDefinitionAccessLevel() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592625)

<a id="sym-1595021"></a>

## uLang::CEnumeration::SetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 91 · prototype

```
UE_API void uLang::CEnumeration::SetAstNode(CExprEnumDefinition * AstNode)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592626)

Комментарий исходника

```
CDefinition interface.
```

<a id="sym-1595022"></a>

## uLang::CEnumeration::GetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 92 · prototype

```
UE_API CExprEnumDefinition * uLang::CEnumeration::GetAstNode() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592627)

<a id="sym-1595023"></a>

## uLang::CEnumeration::SetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 94 · prototype

```
UE_API void uLang::CEnumeration::SetIrNode(CExprEnumDefinition * AstNode)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592628)

<a id="sym-1595024"></a>

## uLang::CEnumeration::GetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 95 · prototype

```
UE_API CExprEnumDefinition * uLang::CEnumeration::GetIrNode(bool bForce=false) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592629)

<a id="sym-1595025"></a>

## uLang::CEnumeration::DefinitionAsLogicalScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 97 · function

```
const CLogicalScope * uLang::CEnumeration::DefinitionAsLogicalScopeNullable() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 97–97

```
97 Возвращает this
```

<a id="sym-1595026"></a>

## uLang::CEnumeration::IsPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 99 · function

```
bool uLang::CEnumeration::IsPersistenceCompatConstraint() const
```

Возвращает результат IsPersistable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает IsPersistable()
```

<a id="sym-1595027"></a>

## uLang::CEnumeration::IsEntitlementCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 101 · function

```
bool uLang::CEnumeration::IsEntitlementCompatConstraint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-1595028"></a>

## uLang::CEnumeration::IsOpen

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 103 · function

```
bool uLang::CEnumeration::IsOpen() const
```

AST · строки 103–103

```
103 Возвращает GetOpenness() == EEnumOpenness::Open
```

<a id="sym-1595029"></a>

## uLang::CEnumeration::IsClosed

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 104 · function

```
bool uLang::CEnumeration::IsClosed() const
```

AST · строки 104–104

```
104 Возвращает GetOpenness() == EEnumOpenness::Closed
```

<a id="sym-1595030"></a>

## uLang::CEnumeration::GetOpenness

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticEnumeration.h, строка 113 · prototype

```
UE_API EEnumOpenness uLang::CEnumeration::GetOpenness() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592630)

<a id="sym-1595031"></a>

## uLang::CFunction::CFunction

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 93 · prototype

```
UE_API uLang::CFunction::CFunction(const int32_t Index,const CSymbol & FunctionName,CScope & EnclosingScope)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592631)

<a id="sym-1595032"></a>

## uLang::CFunction::Index

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 95 · prototype

```
UE_API int32_t uLang::CFunction::Index() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592632)

<a id="sym-1595033"></a>

## uLang::CFunction::GetScopeName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 98 · function

```
CSymbol uLang::CFunction::GetScopeName() const
```

Возвращает результат CNamed::GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает CNamed::GetName()
```

<a id="sym-1595034"></a>

## uLang::CFunction::ScopeAsDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 99 · function

```
const CDefinition * uLang::CFunction::ScopeAsDefinition() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 99–99

```
99 Возвращает this
```

<a id="sym-1595035"></a>

## uLang::CFunction::SetOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 102 · function

```
void uLang::CFunction::SetOverriddenDefinition(const CFunction & OverriddenDefinition)
```

Передаёт управление CDefinition::SetOverriddenDefinition с аргументами OverriddenDefinition. Сам вызов записан как отдельная инструкция.

AST · строки 102–102

```
102 Вызывает CDefinition::SetOverriddenDefinition(OverriddenDefinition)
```

<a id="sym-1595036"></a>

## uLang::CFunction::SetOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 103 · function

```
void uLang::CFunction::SetOverriddenDefinition(const CFunction * OverriddenDefinition)
```

Передаёт управление CDefinition::SetOverriddenDefinition с аргументами OverriddenDefinition. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает CDefinition::SetOverriddenDefinition(OverriddenDefinition)
```

<a id="sym-1595037"></a>

## uLang::CFunction::GetOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 104 · function

```
const CFunction * uLang::CFunction::GetOverriddenDefinition() const
```

AST · строки 104–108

```
106 Объявляет — const CDefinition* OverriddenDefinition = CDefinition::GetOverriddenDefinition();
107 Возвращает OverriddenDefinition ? &OverriddenDefinition->AsChecked<CFunction>() : nullptr
```

<a id="sym-1595038"></a>

## uLang::CFunction::GetBaseOverriddenDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 109 · function

```
const CFunction & uLang::CFunction::GetBaseOverriddenDefinition() const
```

Границы Ctags · строки 109–112

```
111 Возвращает CDefinition::GetBaseOverriddenDefinition().AsChecked<CFunction>()
```

<a id="sym-1595039"></a>

## uLang::CFunction::GetBaseCoercedOverriddenFunction

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 114 · function

```
const CFunction & uLang::CFunction::GetBaseCoercedOverriddenFunction() const
```

Границы Ctags · строки 114–131

```
116 Объявляет — const CFunction* I = this;
117 Цикл — for (;;)
119   Если (I->GetPrototypeDefinition()->IsCoercedOverride())
121     Выходит из ближайшего цикла или switch — break;
123   Объявляет — const CFunction* Next = I->GetOverriddenDefinition();
124   Если (!Next)
126     Выходит из ближайшего цикла или switch — break;
128   Записывает в I значение Next
130 Возвращает *I
```

<a id="sym-1595040"></a>

## uLang::CFunction::SetSignature

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 133 · prototype

```
UE_API void uLang::CFunction::SetSignature(SSignature && Signature,SemanticRevision NextRevision)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592633)

<a id="sym-1595041"></a>

## uLang::CFunction::MapSignature

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 134 · prototype

```
UE_API void uLang::CFunction::MapSignature(const CFunctionType & FuncType,SemanticRevision NextRevision)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592634)

<a id="sym-1595042"></a>

## uLang::CFunction::GetBodyAst

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 136 · function

```
TSPtr<CExpressionBase> uLang::CFunction::GetBodyAst() const
```

AST · строки 136–136

```
136 Вызывает ULANG_ASSERTF(!GetIrNode(true), "Called AST function on when IR available")
136 Возвращает GetAstNode() ? GetAstNode()->Value() : nullptr
```

<a id="sym-1595043"></a>

## uLang::CFunction::GetBodyClassDefinitionAst

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 138 · prototype

```
UE_API TSPtr<CExprClassDefinition> uLang::CFunction::GetBodyClassDefinitionAst() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1595044"></a>

## uLang::CFunction::GetBodyInterfaceDefinitionAst

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 140 · prototype

```
UE_API TSPtr<CExprInterfaceDefinition> uLang::CFunction::GetBodyInterfaceDefinitionAst() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1595045"></a>

## uLang::CFunction::GetReturnTypeAst

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 142 · function

```
TSPtr<CExpressionBase> uLang::CFunction::GetReturnTypeAst() const
```

AST · строки 142–142

```
142 Вызывает ULANG_ASSERTF(!GetIrNode(true), "Called AST function on when IR available")
142 Возвращает GetAstNode() ? GetAstNode()->ValueDomain() : nullptr
```

<a id="sym-1595046"></a>

## uLang::CFunction::GetDefineeAst

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 144 · function

```
TSPtr<CExpressionBase> uLang::CFunction::GetDefineeAst() const
```

AST · строки 144–144

```
144 Вызывает ULANG_ASSERTF(!GetIrNode(true), "Called AST function on when IR available")
144 Возвращает GetAstNode() ? GetAstNode()->Element() : nullptr
```

<a id="sym-1595047"></a>

## uLang::CFunction::GetBodyIr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 146 · function

```
CExpressionBase * uLang::CFunction::GetBodyIr() const
```

AST · строки 146–146

```
146 Возвращает GetIrNode()->Value()
```

<a id="sym-1595048"></a>

## uLang::CFunction::GetBodyClassDefinitionIr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 148 · prototype

```
UE_API CExprClassDefinition * uLang::CFunction::GetBodyClassDefinitionIr() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592637)

<a id="sym-1595049"></a>

## uLang::CFunction::GetBodyInterfaceDefinitionIr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 150 · prototype

```
UE_API CExprInterfaceDefinition * uLang::CFunction::GetBodyInterfaceDefinitionIr() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592638)

<a id="sym-1595050"></a>

## uLang::CFunction::GetReturnTypeIr

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 152 · function

```
CExpressionBase * uLang::CFunction::GetReturnTypeIr() const
```

AST · строки 152–152

```
152 Возвращает GetIrNode()->ValueDomain()
```

<a id="sym-1595051"></a>

## uLang::CFunction::GetRevision

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 154 · function

```
SemanticRevision uLang::CFunction::GetRevision() const
```

Возвращает результат CMath::Max с аргументами _SignatureRevision, _BodyRevision. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает CMath::Max(_SignatureRevision, _BodyRevision)
```

<a id="sym-1595052"></a>

## uLang::CFunction::GetSignatureRevision

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 155 · function

```
SemanticRevision uLang::CFunction::GetSignatureRevision() const
```

AST · строки 155–155

```
155 Возвращает _SignatureRevision
```

<a id="sym-1595053"></a>

## uLang::CFunction::GetBodyRevision

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 156 · function

```
SemanticRevision uLang::CFunction::GetBodyRevision() const
```

AST · строки 156–156

```
156 Возвращает _BodyRevision
```

<a id="sym-1595054"></a>

## uLang::CFunction::GetMaybeClassScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 166 · prototype

```
UE_API TOptional<const CClass * > uLang::CFunction::GetMaybeClassScope() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592639)

Комментарий исходника

```
This is a holdover from old semantics, where functions were assumed to be a member of a class.
THIS IS NO LONGER THE CASE, and we should forgo continued use of this function (we use it 
in the few places where this assumption still holds true).

@TODO: SOL-1567, we should never need to explicitly query for a function's class, when 
       functions could belong to a module, interface, other function etc.
```

<a id="sym-1595055"></a>

## uLang::CFunction::GetMaybeModuleScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 167 · prototype

```
UE_API TOptional<const CModule * > uLang::CFunction::GetMaybeModuleScope() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592640)

<a id="sym-1595056"></a>

## uLang::CFunction::GetMaybeContextType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 168 · prototype

```
UE_API TOptional<const CNominalType * > uLang::CFunction::GetMaybeContextType() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592641)

<a id="sym-1595057"></a>

## uLang::CFunction::GetDecoratedName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 171 · prototype

```
UE_API CUTF8String uLang::CFunction::GetDecoratedName(uint16_t StrFlags=uint16_t (EFunctionStringFlag::QualifiedVersion2)) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592642)

Комментарий исходника

```
Returns a decorated name for this function that includes its signature, for use in overloading.
```

<a id="sym-1595058"></a>

## uLang::CFunction::GetQualifier

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 174 · prototype

```
UE_API CUTF8String uLang::CFunction::GetQualifier() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592644)

Комментарий исходника

```
Returns the qualifier in canonical form
```

<a id="sym-1595059"></a>

## uLang::CFunction::MarkCoercion

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 176 · function

```
void uLang::CFunction::MarkCoercion(const CFunction & CoercedFrom)
```

AST · строки 176–176

```
176 Записывает в _CoercedOriginalFunction значение &CoercedFrom
```

<a id="sym-1595060"></a>

## uLang::CFunction::IsCoercion

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 178 · function

```
bool uLang::CFunction::IsCoercion() const
```

Результат определяет оператор != для левого операнда _CoercedOriginalFunction и правого операнда nullptr.

AST · строки 178–178

```
178 Возвращает _CoercedOriginalFunction != nullptr
```

<a id="sym-1595061"></a>

## uLang::CFunction::MarkCoercedOverride

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 180 · function

```
void uLang::CFunction::MarkCoercedOverride()
```

Выполняет присваивание _bCoercedOverride из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–180

```
180 Записывает в _bCoercedOverride значение true
```

<a id="sym-1595062"></a>

## uLang::CFunction::IsCoercedOverride

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 182 · function

```
bool uLang::CFunction::IsCoercedOverride() const
```

AST · строки 182–182

```
182 Возвращает _bCoercedOverride
```

<a id="sym-1595063"></a>

## uLang::CFunction::HasImplementation

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 184 · prototype

```
UE_API bool uLang::CFunction::HasImplementation() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592645)

<a id="sym-1595064"></a>

## uLang::CFunction::IsNative

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 186 · prototype

```
UE_API bool uLang::CFunction::IsNative() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592646)

<a id="sym-1595065"></a>

## uLang::CFunction::IsConstructor

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 188 · prototype

```
UE_API bool uLang::CFunction::IsConstructor() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592647)

<a id="sym-1595066"></a>

## uLang::CFunction::SetPrototypeDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 191 · function

```
void uLang::CFunction::SetPrototypeDefinition(const CFunction & PrototypeDefinition)
```

Передаёт управление CDefinition::SetPrototypeDefinition с аргументами PrototypeDefinition. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает CDefinition::SetPrototypeDefinition(PrototypeDefinition)
```

<a id="sym-1595067"></a>

## uLang::CFunction::GetPrototypeDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 192 · function

```
const CFunction * uLang::CFunction::GetPrototypeDefinition() const
```

AST · строки 192–192

```
192 Возвращает static_cast<const CFunction*>(CDefinition::GetPrototypeDefinition())
```

<a id="sym-1595068"></a>

## uLang::CFunction::SetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 194 · prototype

```
UE_API void uLang::CFunction::SetAstNode(CExprFunctionDefinition * AstNode)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592648)

<a id="sym-1595069"></a>

## uLang::CFunction::GetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 195 · prototype

```
UE_API CExprFunctionDefinition * uLang::CFunction::GetAstNode() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592649)

<a id="sym-1595070"></a>

## uLang::CFunction::SetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 197 · prototype

```
UE_API void uLang::CFunction::SetIrNode(CExprFunctionDefinition * AstNode)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592650)

<a id="sym-1595071"></a>

## uLang::CFunction::GetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 198 · prototype

```
UE_API CExprFunctionDefinition * uLang::CFunction::GetIrNode(bool bForce=false) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592651)

<a id="sym-1595072"></a>

## uLang::CFunction::DefinitionAsLogicalScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 200 · function

```
const CLogicalScope * uLang::CFunction::DefinitionAsLogicalScopeNullable() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 200–200

```
200 Возвращает this
```

<a id="sym-1595073"></a>

## uLang::CFunction::IsPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 202 · function

```
bool uLang::CFunction::IsPersistenceCompatConstraint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–202

```
202 Возвращает false
```

<a id="sym-1595074"></a>

## uLang::CFunction::IsEntitlementCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 204 · function

```
bool uLang::CFunction::IsEntitlementCompatConstraint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 204–204

```
204 Возвращает false
```

<a id="sym-1595075"></a>

## uLang::CFunction::AsScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 206 · function

```
CScope * uLang::CFunction::AsScope()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 206–206

```
206 Возвращает this
```

<a id="sym-1595076"></a>

## uLang::CFunction::GetParentCaptureScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 208 · function

```
CCaptureScope * uLang::CFunction::GetParentCaptureScope() const
```

Возвращает результат _EnclosingScope.GetCaptureScope без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает _EnclosingScope.GetCaptureScope()
```

<a id="sym-1595077"></a>

## uLang::CFunction::GetTrackLinkDependecies

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 215 · function

```
bool uLang::CFunction::GetTrackLinkDependecies() const
```

AST · строки 215–215

```
215 Возвращает _bTrackLinkDependencies
```

<a id="sym-1595078"></a>

## uLang::CFunction::SetTrackLinkDependecies

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 216 · function

```
void uLang::CFunction::SetTrackLinkDependecies(bool bTrackLinkDependecies)
```

Выполняет присваивание _bTrackLinkDependencies из bTrackLinkDependecies. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–216

```
216 Записывает в _bTrackLinkDependencies значение bTrackLinkDependecies
```

<a id="sym-1595079"></a>

## uLang::CFunction::GetDontCall

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 218 · function

```
bool uLang::CFunction::GetDontCall() const
```

AST · строки 218–218

```
218 Возвращает _bDontCall
```

<a id="sym-1595080"></a>

## uLang::CFunction::SetDontCall

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 219 · function

```
void uLang::CFunction::SetDontCall(bool DontCall) const
```

Выполняет присваивание _bDontCall из DontCall. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 219–219

```
219 Записывает в _bDontCall значение DontCall
```

<a id="sym-1595081"></a>

## uLang::CFunction::CanBeCalledFromPredicts

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 221 · prototype

```
UE_API bool uLang::CFunction::CanBeCalledFromPredicts() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592652)

<a id="sym-1595082"></a>

## uLang::CFunction::GetPredictsCoercedOriginalFunction

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 222 · prototype

```
UE_API const CFunction * uLang::CFunction::GetPredictsCoercedOriginalFunction() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592653)

<a id="sym-1595083"></a>

## uLang::CFunction::InstantiateDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 224 · prototype

```
UE_API void uLang::CFunction::InstantiateDefinition(CScope & InstPositiveScope,CScope & InstNegativeScope,const CNormalType & InstType,const TArray<STypeVariableSubstitution> & Substitutions) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592654)

<a id="sym-1595084"></a>

## uLang::CFunction::CreateNegativeDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticFunction.h, строка 225 · prototype

```
UE_API void uLang::CFunction::CreateNegativeDefinition(CScope & NegativeScope) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592655)

<a id="sym-1595085"></a>

## uLang::CInterface::CInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 52 · function

```
uLang::CInterface::CInterface(const CSymbol & Name,CScope & EnclosingScope,const TArray<CInterface * > & SuperInterfaces={},SEffectSet ConstructorEffects=EffectSets::ClassAndInterfaceDefault)
```

AST · строки 52–55

```
53 Инициализирует — : CInterface(EnclosingScope, Name, SuperInterfaces, ConstructorEffects, this, {}, false)
54 Пустое тело функции.
```

<a id="sym-1595086"></a>

## uLang::CInterface::CInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 58 · function

```
uLang::CInterface::CInterface(CScope & EnclosingScope,const CSymbol & Name,const TArray<CInterface * > & SuperInterfaces,SEffectSet ConstructorEffects,CInterface * GeneralizedInterface,TArray<STypeVariableSubstitution> TypeVariableSubstitutions,bool bHasCyclesBroken)
```

AST · строки 58–77

```
66 Инициализирует — : CDefinition(StaticDefinitionKind, EnclosingScope, Name) , CNominalType(StaticTypeKind, EnclosingScope.GetProgram()) , CLogicalScope(CScope::EKind::Interface, &EnclosingScope, EnclosingScope.GetProgram()) , _SuperInterfaces(SuperInterfaces) , _ConstructorEffects(ConstructorEffects) , _GeneralizedInterface(GeneralizedInterface) , _TypeVariableSubstitutions(Move(TypeVariableSubstitutions)) , _OwnedNegativeInterface(TUPtr<CInterface>::New(this)) , _NegativeInterface(_OwnedNegativeInterface.Get()) , _bHasCyclesBroken(bHasCyclesBroken)
76 Пустое тело функции.
```

<a id="sym-1595087"></a>

## uLang::CInterface::CInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 80 · prototype

```
UE_API uLang::CInterface::CInterface(CInterface * PositiveInterface)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592656)

Комментарий исходника

```
Construct a negative interface from a positive interface
```

<a id="sym-1595088"></a>

## uLang::CInterface::DerivedConstructorAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 82 · function

```
SAccessLevel uLang::CInterface::DerivedConstructorAccessLevel() const
```

Возвращает результат _ConstructorAccessLevel.Get с аргументами SAccessLevel::EKind::Public. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает _ConstructorAccessLevel.Get(SAccessLevel::EKind::Public)
```

<a id="sym-1595089"></a>

## uLang::CInterface::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 90 · prototype

```
UE_API CUTF8String uLang::CInterface::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592657)

Комментарий исходника

```
CTypeBase interface.
```

<a id="sym-1595090"></a>

## uLang::CInterface::FindInstanceMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 91 · prototype

```
UE_API SmallDefinitionArray uLang::CInterface::FindInstanceMember(const CSymbol & Name,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet & VisitSet) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592660)

<a id="sym-1595091"></a>

## uLang::CInterface::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 92 · prototype

```
UE_API EComparability uLang::CInterface::GetComparability() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592661)

<a id="sym-1595092"></a>

## uLang::CInterface::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 93 · prototype

```
UE_API EComparability uLang::CInterface::GetComparability(CVisitSet &) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592662)

<a id="sym-1595093"></a>

## uLang::CInterface::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 94 · function

```
bool uLang::CInterface::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-1595094"></a>

## uLang::CInterface::CanBePredictsVarDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 95 · function

```
bool uLang::CInterface::CanBePredictsVarDataType() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-1595095"></a>

## uLang::CInterface::GetScopeName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 98 · function

```
CSymbol uLang::CInterface::GetScopeName() const
```

Возвращает результат CNamed::GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает CNamed::GetName()
```

<a id="sym-1595096"></a>

## uLang::CInterface::ScopeAsType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 99 · function

```
const CTypeBase * uLang::CInterface::ScopeAsType() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 99–99

```
99 Возвращает this
```

<a id="sym-1595097"></a>

## uLang::CInterface::ScopeAsDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 100 · function

```
const CDefinition * uLang::CInterface::ScopeAsDefinition() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 100–100

```
100 Возвращает this
```

<a id="sym-1595098"></a>

## uLang::CInterface::GetNegativeScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 101 · function

```
CScope * uLang::CInterface::GetNegativeScope() const
```

AST · строки 101–101

```
101 Возвращает _NegativeInterface
```

<a id="sym-1595099"></a>

## uLang::CInterface::FindDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 104 · prototype

```
UE_API SmallDefinitionArray uLang::CInterface::FindDefinitions(const CSymbol & Name,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet & VisitSet) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592658)

Комментарий исходника

```
CLogicalScope interface.
```

<a id="sym-1595100"></a>

## uLang::CInterface::ForAllDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 111 · prototype

```
UE_API void uLang::CInterface::ForAllDefinitions(EMemberOrigin Origin,const TFunction<void (const CDefinition &)> & Functor,CVisitSet & VisitSet) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592659)

<a id="sym-1595101"></a>

## uLang::CInterface::Definition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 117 · function

```
const CDefinition * uLang::CInterface::Definition() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 117–117

```
117 Возвращает this
```

<a id="sym-1595102"></a>

## uLang::CInterface::SetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 120 · function

```
void uLang::CInterface::SetAstNode(CExprInterfaceDefinition * AstNode)
```

Передаёт управление CDefinition::SetAstNode с аргументами AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает CDefinition::SetAstNode(AstNode)
```

<a id="sym-1595103"></a>

## uLang::CInterface::GetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 121 · function

```
CExprInterfaceDefinition * uLang::CInterface::GetAstNode() const
```

AST · строки 121–121

```
121 Возвращает static_cast<CExprInterfaceDefinition*>(CDefinition::GetAstNode())
```

<a id="sym-1595104"></a>

## uLang::CInterface::SetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 123 · function

```
void uLang::CInterface::SetIrNode(CExprInterfaceDefinition * AstNode)
```

Передаёт управление CDefinition::SetIrNode с аргументами AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 123–123

```
123 Вызывает CDefinition::SetIrNode(AstNode)
```

<a id="sym-1595105"></a>

## uLang::CInterface::GetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 124 · function

```
CExprInterfaceDefinition * uLang::CInterface::GetIrNode(bool bForce=false) const
```

AST · строки 124–124

```
124 Возвращает static_cast<CExprInterfaceDefinition*>(CDefinition::GetIrNode(bForce))
```

<a id="sym-1595106"></a>

## uLang::CInterface::DefinitionAsLogicalScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 126 · function

```
const CLogicalScope * uLang::CInterface::DefinitionAsLogicalScopeNullable() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 126–126

```
126 Возвращает this
```

<a id="sym-1595107"></a>

## uLang::CInterface::HasCyclesBroken

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 128 · function

```
bool uLang::CInterface::HasCyclesBroken() const
```

AST · строки 128–128

```
128 Возвращает _GeneralizedInterface->_bHasCyclesBroken
```

<a id="sym-1595108"></a>

## uLang::CInterface::IsParametric

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 130 · function

```
bool uLang::CInterface::IsParametric() const
```

AST · строки 130–133

```
132 Возвращает !!(_OwnedNegativeInterface ? _TypeVariableSubstitutions : _NegativeInterface->_TypeVariableSubstitutions).Num()
```

<a id="sym-1595109"></a>

## uLang::CInterface::IsPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 135 · function

```
bool uLang::CInterface::IsPersistenceCompatConstraint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–135

```
135 Возвращает false
```

<a id="sym-1595110"></a>

## uLang::CInterface::IsEntitlementCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 137 · function

```
bool uLang::CInterface::IsEntitlementCompatConstraint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 137–137

```
137 Возвращает false
```

<a id="sym-1595111"></a>

## uLang::CInterface::IsUnique

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 139 · prototype

```
UE_API bool uLang::CInterface::IsUnique() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592663)

<a id="sym-1595112"></a>

## uLang::CInterface::HasOrInheritsVar

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 141 · prototype

```
UE_API bool uLang::CInterface::HasOrInheritsVar(CVisitSet &) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592664)

<a id="sym-1595113"></a>

## uLang::CInterface::HasOrInheritsVar

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 143 · function

```
bool uLang::CInterface::HasOrInheritsVar() const
```

AST · строки 143–147

```
145 Объявляет — CVisitSet VisitSet;
146 Возвращает HasOrInheritsVar(VisitSet)
```

<a id="sym-1595114"></a>

## uLang::CInterface::HasCastableAttribute

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 150 · prototype

```
UE_API bool uLang::CInterface::HasCastableAttribute() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592665)

Комментарий исходника

```
Does this interface hold a castable attribute?
```

<a id="sym-1595115"></a>

## uLang::CInterface::FindExplicitlyCastableBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 153 · prototype

```
UE_API const CNominalType * uLang::CInterface::FindExplicitlyCastableBase() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592666)

Комментарий исходника

```
Return first class in the inheritance chain that contains the castable attribute. Otherwise null
```

<a id="sym-1595116"></a>

## uLang::CInterface::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 155 · function

```
bool uLang::CInterface::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 155–155

```
155 Возвращает false
```

<a id="sym-1595117"></a>

## uLang::CInterface::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 158 · function

```
bool uLang::CInterface::IsExplicitlyCastable() const
```

AST · строки 158–158

```
158 Возвращает FindExplicitlyCastableBase() != nullptr
```

<a id="sym-1595118"></a>

## uLang::CInterface::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 161 · function

```
bool uLang::CInterface::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–161

```
161 Возвращает false
```

<a id="sym-1595119"></a>

## uLang::CInterface::HasFinalSuperBaseAttribute

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 164 · prototype

```
UE_API bool uLang::CInterface::HasFinalSuperBaseAttribute() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592667)

Комментарий исходника

```
Does this interface hold a <final_super_base> attribute?
```

<a id="sym-1595120"></a>

## uLang::CInterface::IsInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 167 · prototype

```
UE_API bool uLang::CInterface::IsInterface(const CInterface & Interface) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592668)

Комментарий исходника

```
Determine if current interface is the same interface or a sub interface of the specified `Interface`
```

<a id="sym-1595121"></a>

## uLang::CInstantiatedInterface::CInstantiatedInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 173 · function

```
uLang::CInstantiatedInterface::CInstantiatedInterface(CSemanticProgram & Program,const CInterface & Interface,ETypePolarity Polarity,TArray<STypeVariableSubstitution> Arguments)
```

AST · строки 173–177

```
174 Инициализирует — : CInstantiatedType(Program, Polarity, Move(Arguments)) , _Interface(&Interface)
176 Пустое тело функции.
```

<a id="sym-1595122"></a>

## uLang::CInstantiatedInterface::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 179 · function

```
bool uLang::CInstantiatedInterface::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–179

```
179 Возвращает false
```

<a id="sym-1595123"></a>

## uLang::CInstantiatedInterface::CreateNormalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 182 · prototype

```
UE_API const CNormalType & uLang::CInstantiatedInterface::CreateNormalType() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592669)

<a id="sym-1595124"></a>

## uLang::InstantiateInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 189 · prototype

```
CInterface * uLang::InstantiateInterface(const CInterface &,ETypePolarity,const TArray<STypeVariableSubstitution> &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592674)

Комментарий исходника

```
Eagerly instantiate an interface.
```

<a id="sym-1595125"></a>

## uLang::InstantiatePositiveInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 194 · prototype

```
CInterface * uLang::InstantiatePositiveInterface(const CInterface &,const TArray<STypeVariableSubstitution> &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592672)

<a id="sym-1595126"></a>

## uLang::InstantiateTypeVariableSubstitutions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 198 · prototype

```
TArray<STypeVariableSubstitution> uLang::InstantiateTypeVariableSubstitutions(const TArray<STypeVariableSubstitution> &,const TArray<STypeVariableSubstitution> &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592673)

<a id="sym-1595127"></a>

## uLang::InstantiatePositiveInterfaces

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 202 · prototype

```
TArray<CInterface * > uLang::InstantiatePositiveInterfaces(const TArray<CInterface * > &,const TArray<STypeVariableSubstitution> &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592675)

<a id="sym-1595128"></a>

## uLang::GetNegativeInterfaces

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticInterface.h, строка 206 · prototype

```
TArray<CInterface * > uLang::GetNegativeInterfaces(const TArray<CInterface * > & Interfaces)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592676)

<a id="sym-1595129"></a>

## uLang::SCachedEffectSetToEffectClassesKey::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 45 · function

```
bool uLang::SCachedEffectSetToEffectClassesKey::operator ==(const SCachedEffectSetToEffectClassesKey & Other) const
```

AST · строки 45–48

```
47 Возвращает Other.TargetEffects == TargetEffects && Other.Default == Default
```

<a id="sym-1595130"></a>

## uLang::GetTypeHash

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 63 · function

```
uint32_t uLang::GetTypeHash(const SCachedEffectSetToEffectClassesKey & Key)
```

AST · строки 63–66

```
65 Возвращает HashCombineFast(GetTypeHash(Key.TargetEffects), GetTypeHash(Key.Default))
```

<a id="sym-1595131"></a>

## uLang::CAstPackageRef::SetAstPackage

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 75 · function

```
void uLang::CAstPackageRef::SetAstPackage(CAstPackage * AstPackage)
```

AST · строки 75–75

```
75 Вызывает ULANG_ASSERTF(!_IrPackage, "Called AST function when IR available")
75 Записывает в _AstPackage значение AstPackage
```

<a id="sym-1595132"></a>

## uLang::CAstPackageRef::GetAstPackage

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 76 · function

```
CAstPackage * uLang::CAstPackageRef::GetAstPackage() const
```

AST · строки 76–76

```
76 Вызывает ULANG_ASSERTF(!_IrPackage, "Called AST function when IR available")
76 Возвращает _AstPackage
```

<a id="sym-1595133"></a>

## uLang::CAstPackageRef::SetIrPackage

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 77 · function

```
void uLang::CAstPackageRef::SetIrPackage(CAstPackage * IrPackage)
```

Выполняет присваивание _IrPackage из IrPackage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в _IrPackage значение IrPackage
```

<a id="sym-1595134"></a>

## uLang::CAstPackageRef::GetIrPackage

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 78 · function

```
CAstPackage * uLang::CAstPackageRef::GetIrPackage() const
```

Выбирает возвращаемое выражение по условию _IrPackage. При истинном условии вычисляется _IrPackage, при ложном — _AstPackage.

AST · строки 78–78

```
78 Возвращает _IrPackage ? _IrPackage : _AstPackage
```

<a id="sym-1595135"></a>

## uLang::CModule::CModule

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 95 · prototype

```
UE_API uLang::CModule::CModule(const CSymbol & Name,CScope & EnclosingScope)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592677)

<a id="sym-1595136"></a>

## uLang::CModule::HasParts

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 98 · function

```
bool uLang::CModule::HasParts() const
```

Возвращает результат _Parts.IsFilled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает _Parts.IsFilled()
```

<a id="sym-1595137"></a>

## uLang::CModule::GetParts

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 99 · function

```
const PartArray & uLang::CModule::GetParts() const
```

Границы Ctags · строки 99–99

```
99 Возвращает _Parts
```

<a id="sym-1595138"></a>

## uLang::CModule::CreatePart

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 100 · prototype

```
UE_API CModulePart & uLang::CModule::CreatePart(CScope * ParentScope,bool bExplicitDefinition)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592678)

<a id="sym-1595139"></a>

## uLang::CModule::IsExplicitDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 101 · prototype

```
UE_API bool uLang::CModule::IsExplicitDefinition() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592679)

<a id="sym-1595140"></a>

## uLang::CModule::GetScopeName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 104 · function

```
CSymbol uLang::CModule::GetScopeName() const
```

Возвращает результат CNamed::GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает CNamed::GetName()
```

<a id="sym-1595141"></a>

## uLang::CModule::ScopeAsType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 105 · function

```
const CTypeBase * uLang::CModule::ScopeAsType() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 105–105

```
105 Возвращает this
```

<a id="sym-1595142"></a>

## uLang::CModule::ScopeAsDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 106 · function

```
const CDefinition * uLang::CModule::ScopeAsDefinition() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 106–106

```
106 Возвращает this
```

<a id="sym-1595143"></a>

## uLang::CModule::FindDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 109 · prototype

```
UE_API SmallDefinitionArray uLang::CModule::FindDefinitions(const CSymbol & Name,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet & VisitSet) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592683)

Комментарий исходника

```
CLogicalScope interface
```

<a id="sym-1595144"></a>

## uLang::CModule::ForAllDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 115 · prototype

```
UE_API void uLang::CModule::ForAllDefinitions(EMemberOrigin,const TFunction<void (const CDefinition &)> &,CVisitSet &) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592684)

<a id="sym-1595145"></a>

## uLang::CModule::FindInstanceMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 118 · prototype

```
UE_API SmallDefinitionArray uLang::CModule::FindInstanceMember(const CSymbol & Name,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet & VisitSet) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592680)

Комментарий исходника

```
CTypeBase interface.
```

<a id="sym-1595146"></a>

## uLang::CModule::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 119 · function

```
bool uLang::CModule::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–119

```
119 Возвращает false
```

<a id="sym-1595147"></a>

## uLang::CModule::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 120 · function

```
bool uLang::CModule::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–120

```
120 Возвращает false
```

<a id="sym-1595148"></a>

## uLang::CModule::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 121 · function

```
bool uLang::CModule::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–121

```
121 Возвращает false
```

<a id="sym-1595149"></a>

## uLang::CModule::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 122 · function

```
bool uLang::CModule::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–122

```
122 Возвращает false
```

<a id="sym-1595150"></a>

## uLang::CModule::Definition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 125 · function

```
const CDefinition * uLang::CModule::Definition() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 125–125

```
125 Возвращает this
```

<a id="sym-1595151"></a>

## uLang::CModule::DefinitionAsLogicalScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 128 · function

```
const CLogicalScope * uLang::CModule::DefinitionAsLogicalScopeNullable() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 128–128

```
128 Возвращает this
```

<a id="sym-1595152"></a>

## uLang::CModule::SetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 129 · function

```
void uLang::CModule::SetAstNode(CExprModuleDefinition * AstNode)
```

Передаёт управление CDefinition::SetAstNode с аргументами AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 129–129

```
129 Вызывает CDefinition::SetAstNode(AstNode)
```

<a id="sym-1595153"></a>

## uLang::CModule::GetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 130 · function

```
CExprModuleDefinition * uLang::CModule::GetAstNode() const
```

AST · строки 130–130

```
130 Возвращает static_cast<CExprModuleDefinition*>(CDefinition::GetAstNode())
```

<a id="sym-1595154"></a>

## uLang::CModule::SetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 131 · function

```
void uLang::CModule::SetIrNode(CExprModuleDefinition * AstNode)
```

Передаёт управление CDefinition::SetIrNode с аргументами AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 131–131

```
131 Вызывает CDefinition::SetIrNode(AstNode)
```

<a id="sym-1595155"></a>

## uLang::CModule::GetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 132 · function

```
CExprModuleDefinition * uLang::CModule::GetIrNode(bool bForce=false) const
```

AST · строки 132–132

```
132 Возвращает static_cast<CExprModuleDefinition*>(CDefinition::GetIrNode(bForce))
```

<a id="sym-1595156"></a>

## uLang::CModule::MarkPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 134 · prototype

```
UE_API void uLang::CModule::MarkPersistenceCompatConstraint() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592681)

<a id="sym-1595157"></a>

## uLang::CModule::IsPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 136 · function

```
bool uLang::CModule::IsPersistenceCompatConstraint() const
```

AST · строки 136–136

```
136 Возвращает _bPersistenceCompatConstraint
```

<a id="sym-1595158"></a>

## uLang::CModule::MarkEntitlementCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 138 · prototype

```
UE_API void uLang::CModule::MarkEntitlementCompatConstraint() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592682)

<a id="sym-1595159"></a>

## uLang::CModule::IsEntitlementCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 140 · function

```
bool uLang::CModule::IsEntitlementCompatConstraint() const
```

AST · строки 140–140

```
140 Возвращает _bEntitlementCompatConstraint
```

<a id="sym-1595160"></a>

## uLang::CModulePart::CModulePart

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 158 · function

```
uLang::CModulePart::CModulePart(CModule & Module,CScope * ParentScope,bool bExplicitDefinition,CSemanticProgram & Program)
```

AST · строки 158–158

```
158 Инициализирует — : CScope(EKind::ModulePart, ParentScope, Program), _Module(Module), _bExplicitDefinition(bExplicitDefinition)
158 Пустое тело функции.
```

<a id="sym-1595161"></a>

## uLang::CModulePart::GetModule

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 161 · function

```
const CModule * uLang::CModulePart::GetModule() const
```

Применяет унарный оператор & к _Module и возвращает результат.

AST · строки 161–161

```
161 Возвращает &_Module
```

<a id="sym-1595162"></a>

## uLang::CModulePart::GetModule

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 162 · function

```
CModule * uLang::CModulePart::GetModule()
```

Применяет унарный оператор & к _Module и возвращает результат.

AST · строки 162–162

```
162 Возвращает &_Module
```

<a id="sym-1595163"></a>

## uLang::CModulePart::IsExplicitDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 163 · function

```
bool uLang::CModulePart::IsExplicitDefinition() const
```

AST · строки 163–163

```
163 Возвращает _bExplicitDefinition
```

<a id="sym-1595164"></a>

## uLang::CModulePart::SetAvailableVersion

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 164 · function

```
void uLang::CModulePart::SetAvailableVersion(TOptional<uint64_t> InAvailableVersion)
```

Выполняет присваивание _AvailableVersion из InAvailableVersion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–164

```
164 Записывает в _AvailableVersion значение InAvailableVersion
```

<a id="sym-1595165"></a>

## uLang::CModulePart::GetAvailableVersion

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 165 · function

```
const TOptional<uint64_t> & uLang::CModulePart::GetAvailableVersion() const
```

Границы Ctags · строки 165–165

```
165 Возвращает _AvailableVersion
```

<a id="sym-1595166"></a>

## uLang::CModulePart::GetScopeName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 168 · function

```
CSymbol uLang::CModulePart::GetScopeName() const
```

Возвращает результат _Module.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает _Module.GetName()
```

<a id="sym-1595167"></a>

## uLang::CModulePart::ScopeAsType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 169 · function

```
const CTypeBase * uLang::CModulePart::ScopeAsType() const
```

Применяет унарный оператор & к _Module и возвращает результат.

AST · строки 169–169

```
169 Возвращает &_Module
```

<a id="sym-1595168"></a>

## uLang::CModulePart::ScopeAsDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 170 · function

```
const CDefinition * uLang::CModulePart::ScopeAsDefinition() const
```

Применяет унарный оператор & к _Module и возвращает результат.

AST · строки 170–170

```
170 Возвращает &_Module
```

<a id="sym-1595169"></a>

## uLang::CModulePart::AsLogicalScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 172 · function

```
const CLogicalScope * uLang::CModulePart::AsLogicalScopeNullable() const
```

Применяет унарный оператор & к _Module и возвращает результат.

AST · строки 172–172

```
172 Возвращает &_Module
```

<a id="sym-1595170"></a>

## uLang::CModulePart::AsLogicalScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 173 · function

```
CLogicalScope * uLang::CModulePart::AsLogicalScopeNullable()
```

Применяет унарный оператор & к _Module и возвращает результат.

AST · строки 173–173

```
173 Возвращает &_Module
```

<a id="sym-1595171"></a>

## uLang::CSnippet::CSnippet

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 187 · function

```
uLang::CSnippet::CSnippet(const CSymbol & Path,CScope * ParentScope,CSemanticProgram & Program)
```

AST · строки 187–187

```
187 Инициализирует — : CScope(EKind::Snippet, ParentScope, Program), CNamed(Path)
187 Пустое тело функции.
```

<a id="sym-1595172"></a>

## uLang::CSnippet::GetScopeName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 190 · function

```
CSymbol uLang::CSnippet::GetScopeName() const
```

Возвращает результат CNamed::GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает CNamed::GetName()
```

<a id="sym-1595173"></a>

## uLang::CIntrinsicSymbols::Initialize

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 199 · prototype

```
UE_API void uLang::CIntrinsicSymbols::Initialize(CSymbolTable &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592685)

<a id="sym-1595174"></a>

## uLang::CIntrinsicSymbols::GetArithmeticOpName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 201 · prototype

```
UE_API CSymbol uLang::CIntrinsicSymbols::GetArithmeticOpName(CExprBinaryArithmetic::EOp) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592686)

<a id="sym-1595175"></a>

## uLang::CIntrinsicSymbols::GetComparisonOpName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 203 · prototype

```
UE_API CSymbol uLang::CIntrinsicSymbols::GetComparisonOpName(CExprComparison::EOp) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592687)

<a id="sym-1595176"></a>

## uLang::CIntrinsicSymbols::GetAssignmentOpName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 205 · prototype

```
UE_API CSymbol uLang::CIntrinsicSymbols::GetAssignmentOpName(CExprAssignment::EOp) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592688)

<a id="sym-1595177"></a>

## uLang::CIntrinsicSymbols::MakeExtensionFieldOpName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 207 · prototype

```
UE_API CUTF8String uLang::CIntrinsicSymbols::MakeExtensionFieldOpName(CSymbol FieldName) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592689)

<a id="sym-1595178"></a>

## uLang::CIntrinsicSymbols::StripExtensionFieldOpName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 208 · prototype

```
UE_API CUTF8StringView uLang::CIntrinsicSymbols::StripExtensionFieldOpName(CSymbol FieldName) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592690)

<a id="sym-1595179"></a>

## uLang::CIntrinsicSymbols::IsOperatorOpName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 210 · prototype

```
UE_API bool uLang::CIntrinsicSymbols::IsOperatorOpName(CSymbol) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592691)

<a id="sym-1595180"></a>

## uLang::CIntrinsicSymbols::IsPrefixOpName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 212 · prototype

```
UE_API bool uLang::CIntrinsicSymbols::IsPrefixOpName(CSymbol) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592692)

<a id="sym-1595181"></a>

## uLang::CIntrinsicSymbols::IsPostfixOpName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 214 · prototype

```
UE_API bool uLang::CIntrinsicSymbols::IsPostfixOpName(CSymbol) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592693)

<a id="sym-1595182"></a>

## uLang::CCompatConstraintRoot::CCompatConstraintRoot

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 267 · function

```
uLang::CCompatConstraintRoot::CCompatConstraintRoot(CSemanticProgram & Program)
```

AST · строки 267–269

```
268 Инициализирует — : CLogicalScope(CScope::EKind::CompatConstraintRoot, nullptr, Program)
269 Пустое тело функции.
```

<a id="sym-1595183"></a>

## uLang::CCompatConstraintRoot::GetScopeName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 272 · function

```
CSymbol uLang::CCompatConstraintRoot::GetScopeName() const
```

AST · строки 272–272

```
272 Возвращает GetSymbols()->AddChecked("CompatConstraintRoot")
```

<a id="sym-1595184"></a>

## uLang::CCompatConstraintRoot::FindDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 274 · prototype

```
UE_API SmallDefinitionArray uLang::CCompatConstraintRoot::FindDefinitions(const CSymbol & Name,EMemberOrigin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet &) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592694)

<a id="sym-1595185"></a>

## uLang::CCompatConstraintRoot::ForAllDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 275 · prototype

```
UE_API void uLang::CCompatConstraintRoot::ForAllDefinitions(EMemberOrigin,const TFunction<void (const CDefinition &)> &,CVisitSet &) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592695)

<a id="sym-1595186"></a>

## uLang::CSemanticProgram::GetTaskFunction

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 334 · prototype

```
UE_API const CFunction * uLang::CSemanticProgram::GetTaskFunction() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592697)

Комментарий исходника

```
Task class
```

<a id="sym-1595187"></a>

## uLang::CSemanticProgram::GetTaskClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 335 · prototype

```
UE_API const CClass * uLang::CSemanticProgram::GetTaskClass() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592698)

<a id="sym-1595188"></a>

## uLang::CSemanticProgram::InstantiateTaskType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 336 · prototype

```
UE_API const CTypeBase * uLang::CSemanticProgram::InstantiateTaskType(const CTypeBase * TypeArgument)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592699)

<a id="sym-1595189"></a>

## uLang::CSemanticProgram::GetLeaderboardClassDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 339 · prototype

```
UE_API const CClassDefinition * uLang::CSemanticProgram::GetLeaderboardClassDefinition() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592700)

Комментарий исходника

```
Leaderboard class
```

<a id="sym-1595190"></a>

## uLang::CSemanticProgram::GetEntitlementClassDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 342 · prototype

```
UE_API const CClassDefinition * uLang::CSemanticProgram::GetEntitlementClassDefinition() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592701)

Комментарий исходника

```
Entitlement class
```

<a id="sym-1595191"></a>

## uLang::CSemanticProgram::TCachedIntrinsicDefinition::TCachedIntrinsicDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 424 · function

```
uLang::CSemanticProgram::TCachedIntrinsicDefinition::TCachedIntrinsicDefinition(CSemanticProgram & Program,CUTF8StringView Path)
```

AST · строки 424–424

```
424 Инициализирует — : _Program(Program), _Path(Path)
424 Пустое тело функции.
```

<a id="sym-1595192"></a>

## uLang::CSemanticProgram::TCachedIntrinsicDefinition::Get

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 425 · function

```
DefinitionType * uLang::CSemanticProgram::TCachedIntrinsicDefinition::Get() const
```

AST · строки 425–433

```
427 Если (!_CachedValue.IsSet())
430   Записывает в _CachedValue значение _Program.FindDefinitionByVersePath<DefinitionType>(_Path)
432 Возвращает *_CachedValue
```

<a id="sym-1595193"></a>

## uLang::CSemanticProgram::GetIrProject

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 562 · function

```
TSPtr<CAstProject> & uLang::CSemanticProgram::GetIrProject()
```

Выбирает возвращаемое выражение по условию _IrProject. При истинном условии вычисляется _IrProject, при ложном — _AstProject.

Границы Ctags · строки 562–562

```
562 Возвращает _IrProject ? _IrProject : _AstProject
```

<a id="sym-1595194"></a>

## uLang::CSemanticProgram::SetIrProject

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 563 · function

```
void uLang::CSemanticProgram::SetIrProject(const TSPtr<CAstProject> & project)
```

Выполняет присваивание _IrProject из project. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 563–563

```
563 Записывает в _IrProject значение project
```

<a id="sym-1595195"></a>

## uLang::CSemanticProgram::CSemanticProgram

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 567 · function

```
uLang::CSemanticProgram::CSemanticProgram()
```

AST · строки 567–569

```
568 Инициализирует — : CLogicalScope(CScope::EKind::Program, nullptr, *this)
569 Пустое тело функции.
```

<a id="sym-1595196"></a>

## uLang::CSemanticProgram::~CSemanticProgram

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 570 · function

```
uLang::CSemanticProgram::~CSemanticProgram()
```

AST · строки 570–578

```
573 Вызывает _IrProject.Reset()
577 Вызывает _AstProject.Reset()
```

<a id="sym-1595197"></a>

## uLang::CSemanticProgram::Initialize

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 580 · prototype

```
UE_API void uLang::CSemanticProgram::Initialize(TSPtr<CSymbolTable> Symbols=TSPtr<CSymbolTable> ())
```

[Разбор связанной реализации](symbols-1593.md#sym-1592696)

<a id="sym-1595198"></a>

## uLang::CSemanticProgram::GetSymbols

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 582 · function

```
const TSPtr<CSymbolTable> & uLang::CSemanticProgram::GetSymbols() const
```

Границы Ctags · строки 582–582

```
582 Возвращает _Symbols
```

<a id="sym-1595199"></a>

## uLang::CSemanticProgram::GetOrCreateSnippet

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 584 · prototype

```
UE_API CSnippet & uLang::CSemanticProgram::GetOrCreateSnippet(const CSymbol & Path,CScope * ParentScope)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592702)

<a id="sym-1595200"></a>

## uLang::CSemanticProgram::FindSnippet

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 585 · prototype

```
UE_API CSnippet * uLang::CSemanticProgram::FindSnippet(const CUTF8StringView & NameStr) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592703)

<a id="sym-1595201"></a>

## uLang::CSemanticProgram::GetOrCreateArrayType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 587 · prototype

```
UE_API CArrayType & uLang::CSemanticProgram::GetOrCreateArrayType(const CTypeBase * ElementType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592704)

<a id="sym-1595202"></a>

## uLang::CSemanticProgram::GetOrCreateGeneratorType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 589 · prototype

```
UE_API CGeneratorType & uLang::CSemanticProgram::GetOrCreateGeneratorType(const CTypeBase * ElementType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592705)

<a id="sym-1595203"></a>

## uLang::CSemanticProgram::GetOrCreateMapType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 591 · prototype

```
UE_API CMapType & uLang::CSemanticProgram::GetOrCreateMapType(const CTypeBase * KeyType,const CTypeBase * ValueType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592706)

<a id="sym-1595204"></a>

## uLang::CSemanticProgram::GetOrCreateWeakMapType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 592 · prototype

```
UE_API CMapType & uLang::CSemanticProgram::GetOrCreateWeakMapType(const CTypeBase & KeyType,const CTypeBase & ValueType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592707)

<a id="sym-1595205"></a>

## uLang::CSemanticProgram::GetOrCreateMapType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 593 · prototype

```
UE_API CMapType & uLang::CSemanticProgram::GetOrCreateMapType(const CTypeBase & KeyType,const CTypeBase & ValueType,bool bWeak)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592708)

<a id="sym-1595206"></a>

## uLang::CSemanticProgram::GetOrCreatePointerType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 595 · prototype

```
UE_API CPointerType & uLang::CSemanticProgram::GetOrCreatePointerType(const CTypeBase * NegativeValueType,const CTypeBase * PositiveValueType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592709)

<a id="sym-1595207"></a>

## uLang::CSemanticProgram::GetOrCreateReferenceType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 597 · prototype

```
UE_API CReferenceType & uLang::CSemanticProgram::GetOrCreateReferenceType(const CTypeBase * NegativeValueType,const CTypeBase * PositiveValueType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592710)

<a id="sym-1595208"></a>

## uLang::CSemanticProgram::GetOrCreateOptionType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 599 · prototype

```
UE_API COptionType & uLang::CSemanticProgram::GetOrCreateOptionType(const CTypeBase * ValueType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592711)

<a id="sym-1595209"></a>

## uLang::CSemanticProgram::GetOrCreateTypeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 601 · prototype

```
UE_API CTypeType & uLang::CSemanticProgram::GetOrCreateTypeType(const CTypeBase * NegativeType,const CTypeBase * PositiveType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592712)

<a id="sym-1595210"></a>

## uLang::CSemanticProgram::GetOrCreateSubtypeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 602 · prototype

```
UE_API CTypeType & uLang::CSemanticProgram::GetOrCreateSubtypeType(const CTypeBase * PositiveType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592713)

<a id="sym-1595211"></a>

## uLang::CSemanticProgram::GetOrCreateCastableType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 604 · prototype

```
CCastableType & uLang::CSemanticProgram::GetOrCreateCastableType(const CTypeBase & SuperType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592714)

<a id="sym-1595212"></a>

## uLang::CSemanticProgram::GetOrCreateConcreteType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 605 · prototype

```
CConcreteType & uLang::CSemanticProgram::GetOrCreateConcreteType(const CTypeBase & SuperType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592715)

<a id="sym-1595213"></a>

## uLang::CSemanticProgram::GetOrCreateTupleType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 607 · prototype

```
UE_API CTupleType & uLang::CSemanticProgram::GetOrCreateTupleType(CTupleType::ElementArray && Elements)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592716)

<a id="sym-1595214"></a>

## uLang::CSemanticProgram::GetOrCreateTupleType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 608 · prototype

```
UE_API CTupleType & uLang::CSemanticProgram::GetOrCreateTupleType(CTupleType::ElementArray && Elements,int32_t FirstNamedIndex)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592717)

<a id="sym-1595215"></a>

## uLang::CSemanticProgram::GetOrCreateNamedType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 612 · prototype

```
UE_API CNamedType & uLang::CSemanticProgram::GetOrCreateNamedType(CSymbol Name,const CTypeBase * ValueType,bool HasValue)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592718)

<a id="sym-1595216"></a>

## uLang::CSemanticProgram::GetOrCreateFunctionType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 616 · prototype

```
UE_API const CFunctionType & uLang::CSemanticProgram::GetOrCreateFunctionType(const CTypeBase & ParamsType,const CTypeBase & ReturnType,SEffectSet Effects=EffectSets::FunctionDefault,bool bClosed=false,TArray<const CTypeVariable * > TypeVariables={},bool ImplicitlySpecialized=false)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592719)

<a id="sym-1595217"></a>

## uLang::CSemanticProgram::GetOrCreateConstrainedIntType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 624 · prototype

```
UE_API const CIntType & uLang::CSemanticProgram::GetOrCreateConstrainedIntType(FIntOrNegativeInfinity Min,FIntOrPositiveInfinity Max)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592720)

<a id="sym-1595218"></a>

## uLang::CSemanticProgram::GetOrCreateConstrainedFloatType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 625 · prototype

```
UE_API const CFloatType & uLang::CSemanticProgram::GetOrCreateConstrainedFloatType(double Min,double Max)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592721)

<a id="sym-1595219"></a>

## uLang::CSemanticProgram::CreateFlowType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 627 · prototype

```
UE_API CFlowType & uLang::CSemanticProgram::CreateFlowType(ETypePolarity)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592722)

<a id="sym-1595220"></a>

## uLang::CSemanticProgram::CreateFlowType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 628 · prototype

```
UE_API CFlowType & uLang::CSemanticProgram::CreateFlowType(ETypePolarity,const CTypeBase *)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592723)

<a id="sym-1595221"></a>

## uLang::CSemanticProgram::CreateNegativeFlowType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 629 · function

```
CFlowType & uLang::CSemanticProgram::CreateNegativeFlowType()
```

Возвращает результат CreateFlowType с аргументами ETypePolarity::Negative, &_anyType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 629–629

```
629 Возвращает CreateFlowType(ETypePolarity::Negative, &_anyType)
```

<a id="sym-1595222"></a>

## uLang::CSemanticProgram::CreatePositiveFlowType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 630 · function

```
CFlowType & uLang::CSemanticProgram::CreatePositiveFlowType()
```

Возвращает результат CreateFlowType с аргументами ETypePolarity::Positive, &_falseType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 630–630

```
630 Возвращает CreateFlowType(ETypePolarity::Positive, &_falseType)
```

<a id="sym-1595223"></a>

## uLang::CSemanticProgram::CreateInstantiatedClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 632 · prototype

```
UE_API CInstantiatedClass & uLang::CSemanticProgram::CreateInstantiatedClass(const CClass &,ETypePolarity,TArray<STypeVariableSubstitution>)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592724)

<a id="sym-1595224"></a>

## uLang::CSemanticProgram::CreateInstantiatedInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 634 · prototype

```
UE_API CInstantiatedInterface & uLang::CSemanticProgram::CreateInstantiatedInterface(const CInterface &,ETypePolarity,TArray<STypeVariableSubstitution>)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592725)

<a id="sym-1595225"></a>

## uLang::CSemanticProgram::CreateExplicitTypeParam

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 643 · prototype

```
UE_API SExplicitTypeParam uLang::CSemanticProgram::CreateExplicitTypeParam(CFunction *,CSymbol DataName,CSymbol TypeName,CSymbol NegativeTypeName,const CTypeType * Type)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592726)

<a id="sym-1595226"></a>

## uLang::CSemanticProgram::AddStandardAccessLevelAttributes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 650 · prototype

```
UE_API void uLang::CSemanticProgram::AddStandardAccessLevelAttributes(CAttributable * NewAccessLevel) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592727)

<a id="sym-1595227"></a>

## uLang::CSemanticProgram::GetDefaultUnknownType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 652 · function

```
const CUnknownType * uLang::CSemanticProgram::GetDefaultUnknownType() const
```

Возвращает результат _DefaultUnknownType.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–652

```
652 Возвращает _DefaultUnknownType.Get()
```

<a id="sym-1595228"></a>

## uLang::CSemanticProgram::FindDefinitionByVersePath

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 656 · function

```
T * uLang::CSemanticProgram::FindDefinitionByVersePath(CUTF8StringView VersePath) const
```

AST · строки 656–660

```
658 Объявляет — CDefinition* Definition = FindDefinitionByVersePathInternal(VersePath);
659 Возвращает Definition ? Definition->AsNullable<T>() : nullptr
```

<a id="sym-1595229"></a>

## uLang::CSemanticProgram::GetNextRevision

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 663 · function

```
SemanticRevision uLang::CSemanticProgram::GetNextRevision() const
```

AST · строки 663–663

```
663 Возвращает GetRevision() + 1
```

<a id="sym-1595230"></a>

## uLang::CSemanticProgram::PopulateCoreAPI

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 667 · prototype

```
UE_API void uLang::CSemanticProgram::PopulateCoreAPI()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592728)

Комментарий исходника

```
Add common classes and bindings
TODO-Verse: This might be always done, though it may be done solely by converting a CSyntaxProgram
```

<a id="sym-1595231"></a>

## uLang::CSemanticProgram::GetScopeName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 670 · function

```
CSymbol uLang::CSemanticProgram::GetScopeName() const
```

Возвращает результат CSymbol без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–670

```
670 Возвращает CSymbol()
```

<a id="sym-1595232"></a>

## uLang::CSemanticProgram::NextFunctionIndex

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 673 · function

```
int32_t uLang::CSemanticProgram::NextFunctionIndex()
```

AST · строки 673–676

```
675 Возвращает _NumFunctions++
```

<a id="sym-1595233"></a>

## uLang::CSemanticProgram::FindEffectDescriptorChecked

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 679 · prototype

```
UE_API const SEffectDescriptor & uLang::CSemanticProgram::FindEffectDescriptorChecked(const CClass * effectKey,uint32_t UploadedAtFNVersion=VerseFN::UploadedAtFNVersion::Latest) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592748)

Комментарий исходника

```
Construct the effects descriptor table against this instance of the program's notion of the effect classes
```

<a id="sym-1595234"></a>

## uLang::CSemanticProgram::GetAllEffectClasses

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 680 · function

```
const TArray<const CClass * > & uLang::CSemanticProgram::GetAllEffectClasses() const
```

Границы Ctags · строки 680–680

```
680 Возвращает _AllEffectClasses
```

<a id="sym-1595235"></a>

## uLang::CSemanticProgram::ConvertEffectClassesToEffectSet

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 682 · prototype

```
UE_API TOptional<SEffectSet> uLang::CSemanticProgram::ConvertEffectClassesToEffectSet(const TArray<const CClass * > & EffectClasses,const SEffectSet & DefaultEffectSet,SConvertEffectClassesToEffectSetError * OutError=nullptr,uint32_t UploadedAtFNVersion=VerseFN::UploadedAtFNVersion::Latest) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592749)

<a id="sym-1595236"></a>

## uLang::CSemanticProgram::ConvertEffectSetToEffectClasses

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 688 · prototype

```
UE_API TOptional<TArray<const CClass * >> uLang::CSemanticProgram::ConvertEffectSetToEffectClasses(const SEffectSet & EffectSet,const SEffectSet & DefaultEffectSet) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592750)

<a id="sym-1595237"></a>

## uLang::CSemanticProgram::GetGlobalDefinitionsBySymbol

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 690 · prototype

```
UE_API const SSymbolDefinitionArray * uLang::CSemanticProgram::GetGlobalDefinitionsBySymbol(CSymbol Symbol) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592755)

<a id="sym-1595238"></a>

## uLang::CSemanticProgram::GetProfileLocusType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 693 · prototype

```
UE_API const CTupleType * uLang::CSemanticProgram::GetProfileLocusType()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592758)

<a id="sym-1595239"></a>

## uLang::CSemanticProgram::GetProfileDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 694 · prototype

```
UE_API const CTupleType * uLang::CSemanticProgram::GetProfileDataType()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592759)

<a id="sym-1595240"></a>

## uLang::CSemanticProgram::PopulateEffectDescriptorTable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 769 · prototype

```
UE_API void uLang::CSemanticProgram::PopulateEffectDescriptorTable()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592744)

<a id="sym-1595241"></a>

## uLang::CSemanticProgram::ValidateEffectDescriptorTable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 770 · prototype

```
UE_API void uLang::CSemanticProgram::ValidateEffectDescriptorTable(const TMap<const CClass *,SEffectDescriptor> & DescriptorTable) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592746)

<a id="sym-1595242"></a>

## uLang::CSemanticProgram::FindDefinitionByVersePathInternal

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 771 · prototype

```
UE_API CDefinition * uLang::CSemanticProgram::FindDefinitionByVersePathInternal(CUTF8StringView VersePath) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592756)

<a id="sym-1595243"></a>

## uLang::CSemanticProgram::GetEffectDescriptorTableForVersion

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticProgram.h, строка 772 · prototype

```
UE_API const TMap<const CClass *,SEffectDescriptor> & uLang::CSemanticProgram::GetEffectDescriptorTableForVersion(uint32_t UploadedAtFNVersion) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592747)

<a id="sym-1595244"></a>

## uLang::SResolvedDefinition::SResolvedDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 59 · function

```
uLang::SResolvedDefinition::SResolvedDefinition(CDefinition * Definition)
```

AST · строки 59–59

```
59 Инициализирует — : _Definition(Definition), _Context(nullptr)
59 Пустое тело функции.
```

<a id="sym-1595245"></a>

## uLang::SResolvedDefinition::SResolvedDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 60 · function

```
uLang::SResolvedDefinition::SResolvedDefinition(CDefinition * Definition,const CDataDefinition * Context)
```

AST · строки 60–60

```
60 Инициализирует — : _Definition(Definition), _Context(Context)
60 Пустое тело функции.
```

<a id="sym-1595246"></a>

## uLang::CScope::KindToCString

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 91 · prototype

```
UE_API const char * uLang::CScope::KindToCString(EKind Kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1595247"></a>

## uLang::CScope::CScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 93 · function

```
uLang::CScope::CScope(EKind Kind,CScope * Parent,CSemanticProgram & Program)
```

AST · строки 93–93

```
93 Инициализирует — : _Kind(Kind), _Parent(Parent), _Program(Program)
93 Пустое тело функции.
```

<a id="sym-1595248"></a>

## uLang::CScope::~CScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 94 · prototype

```
UE_API uLang::CScope::~CScope()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592760)

<a id="sym-1595249"></a>

## uLang::CScope::CScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 97 · prototype

```
uLang::CScope::CScope(const CScope &)
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1595250"></a>

## uLang::CScope::CScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 98 · prototype

```
uLang::CScope::CScope(CScope &&)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1595251"></a>

## uLang::CScope::GetScopeName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 100 · prototype

```
CSymbol uLang::CScope::GetScopeName() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595252"></a>

## uLang::CScope::ScopeAsType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 101 · function

```
const CTypeBase * uLang::CScope::ScopeAsType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 101–101

```
101 Возвращает nullptr
```

<a id="sym-1595253"></a>

## uLang::CScope::ScopeAsDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 102 · function

```
const CDefinition * uLang::CScope::ScopeAsDefinition() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 102–102

```
102 Возвращает nullptr
```

<a id="sym-1595254"></a>

## uLang::CScope::GetDefaultDefinitionAccessLevel

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 104 · function

```
SAccessLevel uLang::CScope::GetDefaultDefinitionAccessLevel() const
```

AST · строки 104–104

```
104 Возвращает SAccessLevel::EKind::Internal
```

<a id="sym-1595255"></a>

## uLang::CScope::GetKind

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 106 · function

```
EKind uLang::CScope::GetKind() const
```

AST · строки 106–106

```
106 Возвращает _Kind
```

<a id="sym-1595256"></a>

## uLang::CScope::GetParentScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 107 · function

```
CScope * uLang::CScope::GetParentScope() const
```

AST · строки 107–107

```
107 Возвращает _Parent
```

<a id="sym-1595257"></a>

## uLang::CScope::GetScopeOfKind

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 108 · prototype

```
UE_API CScope * uLang::CScope::GetScopeOfKind(EKind)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592762)

<a id="sym-1595258"></a>

## uLang::CScope::GetScopeOfKind

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 109 · prototype

```
UE_API const CScope * uLang::CScope::GetScopeOfKind(EKind) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592763)

<a id="sym-1595259"></a>

## uLang::CScope::GetScopePath

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 111 · prototype

```
UE_API void uLang::CScope::GetScopePath(uLang::CUTF8StringBuilder & OutBuilder,uLang::UTF8Char SeparatorChar='.',EPathMode Mode=EPathMode::Default) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592764)

<a id="sym-1595260"></a>

## uLang::CScope::GetScopePath

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 112 · prototype

```
UE_API CUTF8String uLang::CScope::GetScopePath(uLang::UTF8Char SeparatorChar='.',EPathMode Mode=EPathMode::Default) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592765)

<a id="sym-1595261"></a>

## uLang::CScope::GetModule

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 113 · prototype

```
UE_API const CModule * uLang::CScope::GetModule() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592766)

<a id="sym-1595262"></a>

## uLang::CScope::GetModule

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 114 · prototype

```
UE_API CModule * uLang::CScope::GetModule()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592767)

<a id="sym-1595263"></a>

## uLang::CScope::GetModulePart

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 115 · prototype

```
UE_API const CModulePart * uLang::CScope::GetModulePart() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592768)

<a id="sym-1595264"></a>

## uLang::CScope::GetModulePart

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 116 · prototype

```
UE_API CModulePart * uLang::CScope::GetModulePart()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592769)

<a id="sym-1595265"></a>

## uLang::CScope::GetPackage

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 117 · prototype

```
UE_API CAstPackage * uLang::CScope::GetPackage() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592770)

<a id="sym-1595266"></a>

## uLang::CScope::GetCompilationUnit

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 118 · prototype

```
UE_API CAstCompilationUnit * uLang::CScope::GetCompilationUnit() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592771)

<a id="sym-1595267"></a>

## uLang::CScope::GetSnippet

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 119 · prototype

```
UE_API const CSnippet * uLang::CScope::GetSnippet() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592772)

<a id="sym-1595268"></a>

## uLang::CScope::GetCaptureScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 120 · prototype

```
UE_API CCaptureScope * uLang::CScope::GetCaptureScope()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592774)

<a id="sym-1595269"></a>

## uLang::CScope::GetCaptureScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 121 · prototype

```
UE_API const CCaptureScope * uLang::CScope::GetCaptureScope() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592775)

<a id="sym-1595270"></a>

## uLang::CScope::GetSymbols

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 122 · prototype

```
UE_API const TSPtr<CSymbolTable> & uLang::CScope::GetSymbols() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592776)

<a id="sym-1595271"></a>

## uLang::CScope::GetProgram

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 123 · function

```
CSemanticProgram & uLang::CScope::GetProgram() const
```

Границы Ctags · строки 123–123

```
123 Возвращает _Program
```

<a id="sym-1595272"></a>

## uLang::CScope::GetParametricTypeScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 126 · prototype

```
UE_API const CScope & uLang::CScope::GetParametricTypeScope() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592777)

Комментарий исходника

```
If this is a parametric type, get the scope of those parameters; otherwise returns this scope.
```

<a id="sym-1595273"></a>

## uLang::CScope::GetLogicalScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 129 · prototype

```
UE_API const CLogicalScope & uLang::CScope::GetLogicalScope() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592778)

Комментарий исходника

```
Get the innermost logical scope that is or contains this scope.
```

<a id="sym-1595274"></a>

## uLang::CScope::GetLogicalScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 130 · function

```
CLogicalScope & uLang::CScope::GetLogicalScope()
```

Границы Ctags · строки 130–130

```
130 Возвращает const_cast<CLogicalScope&>(static_cast<const CScope*>(this)->GetLogicalScope())
```

<a id="sym-1595275"></a>

## uLang::CScope::AsLogicalScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 133 · function

```
const CLogicalScope * uLang::CScope::AsLogicalScopeNullable() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 133–133

```
133 Возвращает nullptr
```

<a id="sym-1595276"></a>

## uLang::CScope::AsLogicalScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 134 · function

```
CLogicalScope * uLang::CScope::AsLogicalScopeNullable()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 134–134

```
134 Возвращает nullptr
```

<a id="sym-1595277"></a>

## uLang::CScope::IsLogicalScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 136 · function

```
bool uLang::CScope::IsLogicalScope() const
```

AST · строки 136–136

```
136 Возвращает AsLogicalScopeNullable() != nullptr
```

<a id="sym-1595278"></a>

## uLang::CScope::GetEnclosingClassOrInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 138 · function

```
const CLogicalScope * uLang::CScope::GetEnclosingClassOrInterface() const
```

AST · строки 138–138

```
138 Возвращает const_cast<CScope*>(this)->GetEnclosingClassOrInterface()
```

<a id="sym-1595279"></a>

## uLang::CScope::GetEnclosingClassOrInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 139 · prototype

```
UE_API CLogicalScope * uLang::CScope::GetEnclosingClassOrInterface()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592779)

<a id="sym-1595280"></a>

## uLang::CScope::GetNegativeScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 141 · function

```
CScope * uLang::CScope::GetNegativeScope() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 141–141

```
141 Возвращает nullptr
```

<a id="sym-1595281"></a>

## uLang::CScope::IsSameOrChildOf

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 144 · prototype

```
UE_API bool uLang::CScope::IsSameOrChildOf(const CScope * Other) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592781)

Комментарий исходника

```
Check if this module is the same or a child of another
```

<a id="sym-1595282"></a>

## uLang::CScope::IsControlScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 147 · function

```
bool uLang::CScope::IsControlScope() const
```

AST · строки 147–147

```
147 Возвращает _Kind == Cases<EKind::Function, EKind::ControlScope>
```

<a id="sym-1595283"></a>

## uLang::CScope::IsInsideTypeScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 150 · prototype

```
UE_API bool uLang::CScope::IsInsideTypeScope() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592782)

Комментарий исходника

```
Determines if inside a type scope, ignoring control scope
```

<a id="sym-1595284"></a>

## uLang::CScope::IsModuleOrSnippet

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 153 · function

```
bool uLang::CScope::IsModuleOrSnippet() const
```

AST · строки 153–153

```
153 Возвращает GetKind() == Cases<EKind::Module, EKind::ModulePart, EKind::Snippet>
```

<a id="sym-1595285"></a>

## uLang::CScope::IsBuiltInScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 156 · prototype

```
UE_API bool uLang::CScope::IsBuiltInScope() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592783)

Комментарий исходника

```
Determines if the definitions in this scope are built-in.
```

<a id="sym-1595286"></a>

## uLang::CScope::CreateModule

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 158 · prototype

```
UE_API CModule & uLang::CScope::CreateModule(const CSymbol & ModuleName)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592784)

<a id="sym-1595287"></a>

## uLang::CScope::CreateClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 159 · prototype

```
UE_API CClassDefinition & uLang::CScope::CreateClass(const CSymbol & ClassName,CClass * Superclass=nullptr,TArray<CInterface * > && SuperInterfaces={},EStructOrClass StructOrClass=EStructOrClass::Class)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592785)

<a id="sym-1595288"></a>

## uLang::CScope::CreateEnumeration

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 160 · prototype

```
UE_API CEnumeration & uLang::CScope::CreateEnumeration(const CSymbol & EnumerationName)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592788)

<a id="sym-1595289"></a>

## uLang::CScope::CreateInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 161 · prototype

```
UE_API CInterface & uLang::CScope::CreateInterface(const CSymbol & InterfaceName,const TArray<CInterface * > & SuperInterfaces={})
```

[Разбор связанной реализации](symbols-1593.md#sym-1592787)

<a id="sym-1595290"></a>

## uLang::CScope::CreateFunction

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 162 · prototype

```
UE_API TSRef<CFunction> uLang::CScope::CreateFunction(const CSymbol FunctionName)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592789)

<a id="sym-1595291"></a>

## uLang::CScope::CreateDataDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 163 · prototype

```
UE_API TSRef<CDataDefinition> uLang::CScope::CreateDataDefinition(const CSymbol VarName)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592790)

<a id="sym-1595292"></a>

## uLang::CScope::CreateDataDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 164 · prototype

```
UE_API TSRef<CDataDefinition> uLang::CScope::CreateDataDefinition(const CSymbol VarName,const CTypeBase * Type)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592791)

<a id="sym-1595293"></a>

## uLang::CScope::CreateTypeAlias

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 165 · prototype

```
UE_API TSRef<CTypeAlias> uLang::CScope::CreateTypeAlias(const CSymbol Name)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592792)

<a id="sym-1595294"></a>

## uLang::CScope::CreateTypeVariable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 166 · prototype

```
UE_API TSRef<CTypeVariable> uLang::CScope::CreateTypeVariable(const CSymbol Name,const CTypeBase * NegativeType,const CTypeBase * PositiveType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592793)

<a id="sym-1595295"></a>

## uLang::CScope::CreateModuleAlias

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 167 · prototype

```
UE_API TSRef<CModuleAlias> uLang::CScope::CreateModuleAlias(const CSymbol Name)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592794)

<a id="sym-1595296"></a>

## uLang::CScope::CreateScopedAccessLevelDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 168 · prototype

```
UE_API TSRef<CScopedAccessLevelDefinition> uLang::CScope::CreateScopedAccessLevelDefinition(TOptional<CSymbol> ClassName)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592786)

<a id="sym-1595297"></a>

## uLang::CScope::AddUsingScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 171 · function

```
void uLang::CScope::AddUsingScope(const CLogicalScope * UsingScope)
```

Передаёт управление _UsingScopes.AddUnique с аргументами UsingScope. Сам вызов записан как отдельная инструкция.

AST · строки 171–171

```
171 Вызывает _UsingScopes.AddUnique(UsingScope)
```

<a id="sym-1595298"></a>

## uLang::CScope::GetUsingScopes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 172 · function

```
const TArray<const CLogicalScope * > & uLang::CScope::GetUsingScopes() const
```

Границы Ctags · строки 172–172

```
172 Возвращает _UsingScopes
```

<a id="sym-1595299"></a>

## uLang::CScope::AddUsingInstance

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 175 · prototype

```
UE_API const CDataDefinition * uLang::CScope::AddUsingInstance(const CDataDefinition * UsingContext)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592795)

Комментарий исходника

```
Add a local context to infer from a using declaration - return nullptr if added and conflicting context if type/value domain was already previously added
```

<a id="sym-1595300"></a>

## uLang::CScope::GetUsingInstances

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 176 · function

```
const TArray<const CDataDefinition * > & uLang::CScope::GetUsingInstances() const
```

Границы Ctags · строки 176–176

```
176 Возвращает _UsingInstances
```

<a id="sym-1595301"></a>

## uLang::CScope::ResolvedDefnsAppend

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 178 · prototype

```
UE_API void uLang::CScope::ResolvedDefnsAppend(SResolvedDefinitionArray * ResolvedDefns,const SmallDefinitionArray & Definitions)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592796)

<a id="sym-1595302"></a>

## uLang::CScope::ResolvedDefnsAppendWithContext

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 179 · prototype

```
UE_API void uLang::CScope::ResolvedDefnsAppendWithContext(SResolvedDefinitionArray * ResolvedDefns,const SmallDefinitionArray & Definitions,const CDataDefinition * Context)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592797)

<a id="sym-1595303"></a>

## uLang::CScope::ResolveDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 182 · prototype

```
UE_API SResolvedDefinitionArray uLang::CScope::ResolveDefinition(const CSymbol & Name,const SQualifier & Qualifier=SQualifier::Unknown (),const CAstPackage * ContextPackage=nullptr) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592798)

Комментарий исходника

```
Look for a definition in this scope and all parent scopes and aliases
```

<a id="sym-1595304"></a>

## uLang::CScope::CreateNestedControlScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 184 · prototype

```
UE_API TSRef<CControlScope> uLang::CScope::CreateNestedControlScope()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592799)

<a id="sym-1595305"></a>

## uLang::CScope::CreateNestedCaptureControlScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 186 · prototype

```
TSRef<CCaptureControlScope> uLang::CScope::CreateNestedCaptureControlScope()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592800)

<a id="sym-1595306"></a>

## uLang::CScope::GetNestedControlScopes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 188 · function

```
const TSRefArray<CControlScope> & uLang::CScope::GetNestedControlScopes() const
```

Границы Ctags · строки 188–188

```
188 Возвращает _NestedControlScopes
```

<a id="sym-1595307"></a>

## uLang::CScope::CreateNestedTypeScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 190 · prototype

```
UE_API TSRef<CTypeScope> uLang::CScope::CreateNestedTypeScope()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592801)

<a id="sym-1595308"></a>

## uLang::CScope::IsAuthoredByEpic

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 193 · prototype

```
UE_API bool uLang::CScope::IsAuthoredByEpic() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592810)

Комментарий исходника

```
Determines whether this scope was authored by Epic
```

<a id="sym-1595309"></a>

## uLang::CScope::CanAccessEpicInternal

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 197 · prototype

```
UE_API bool uLang::CScope::CanAccessEpicInternal() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592812)

Комментарий исходника

```
Determines whether this scope can access Epic-internal definitions.
This differs from IsAuthoredByEpic by allowing packages with Scope=InternalUser to access epic-internal definitions.
```

<a id="sym-1595310"></a>

## uLang::CScope::CanAccess

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 209 · prototype

```
UE_API bool uLang::CScope::CanAccess(const CDefinition & Definition,const SAccessLevel & DefinitionAccessLevel) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592807)

Комментарий исходника

```
Returns whether some definition is accessible from this scope.
When checking accessibility, you probably want to use CDefinition::IsAccessibleFrom
instead of this.
```

<a id="sym-1595311"></a>

## uLang::CScope::GetScopeOfKind

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 234 · prototype

```
T * uLang::CScope::GetScopeOfKind(T * This,EKind Kind)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592761)

<a id="sym-1595312"></a>

## uLang::CScope::GetCaptureScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 237 · prototype

```
T * uLang::CScope::GetCaptureScope(U * This)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592773)

<a id="sym-1595313"></a>

## uLang::CLogicalScope::CLogicalScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 247 · function

```
uLang::CLogicalScope::CLogicalScope(EKind Kind,CScope * Parent,CSemanticProgram & Program)
```

AST · строки 247–247

```
247 Инициализирует — : CScope(Kind, Parent, Program)
247 Пустое тело функции.
```

<a id="sym-1595314"></a>

## uLang::CLogicalScope::~CLogicalScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 248 · prototype

```
UE_API uLang::CLogicalScope::~CLogicalScope()
```

[Разбор связанной реализации](symbols-1593.md#sym-1592815)

<a id="sym-1595315"></a>

## uLang::CLogicalScope::CLogicalScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 251 · prototype

```
uLang::CLogicalScope::CLogicalScope(const CLogicalScope &)
```

Явное объявление · строки 251–251

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1595316"></a>

## uLang::CLogicalScope::CLogicalScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 252 · prototype

```
uLang::CLogicalScope::CLogicalScope(CLogicalScope &&)
```

Явное объявление · строки 252–252

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1595317"></a>

## uLang::CLogicalScope::IterateRecurseLogicalScopes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 255 · prototype

```
UE_API EIterateResult uLang::CLogicalScope::IterateRecurseLogicalScopes(const TFunction<EVisitResult (const CLogicalScope &)> & Functor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592816)

Комментарий исходника

```
Iterates through all the logical scopes nested inside this scope
```

<a id="sym-1595318"></a>

## uLang::CLogicalScope::IterateRecurseLogicalScopes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 256 · prototype

```
UE_API EIterateResult uLang::CLogicalScope::IterateRecurseLogicalScopes(TFunction<EVisitResult (const CLogicalScope &)> && Functor) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592817)

<a id="sym-1595319"></a>

## uLang::CLogicalScope::GetDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 258 · function

```
const TArray<TSRef<CDefinition>> & uLang::CLogicalScope::GetDefinitions() const
```

Границы Ctags · строки 258–258

```
258 Возвращает _Definitions
```

<a id="sym-1595320"></a>

## uLang::CLogicalScope::GetDefinitionNameMap

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 259 · function

```
TMap<CSymbol,SmallDefinitionArray> & uLang::CLogicalScope::GetDefinitionNameMap()
```

Границы Ctags · строки 259–259

```
259 Возвращает _DefinitionNameMap
```

<a id="sym-1595321"></a>

## uLang::CLogicalScope::GetDefinitionsOfKind

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 262 · prototype

```
TFilteredDefinitionRange<FilterClass> uLang::CLogicalScope::GetDefinitionsOfKind() const
```

[Разбор связанной реализации](symbols-1596.md#sym-1595340)

<a id="sym-1595322"></a>

## uLang::CLogicalScope::FindDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 264 · prototype

```
UE_API SmallDefinitionArray uLang::CLogicalScope::FindDefinitions(const CSymbol & Name,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet & VisitSet) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592818)

<a id="sym-1595323"></a>

## uLang::CLogicalScope::FindDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 271 · function

```
SmallDefinitionArray uLang::CLogicalScope::FindDefinitions(const CSymbol & Name,EMemberOrigin Origin=EMemberOrigin::InheritedOrOriginal,const SQualifier & Qualifier=SQualifier::Unknown (),const CAstPackage * ContextPackage=nullptr) const
```

AST · строки 271–279

```
277 Объявляет — CVisitSet VisitSet;
278 Возвращает FindDefinitions(Name, Origin, Qualifier, ContextPackage, VisitSet)
```

<a id="sym-1595324"></a>

## uLang::CLogicalScope::ForAllDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 281 · prototype

```
UE_API void uLang::CLogicalScope::ForAllDefinitions(EMemberOrigin Origin,const TFunction<void (const CDefinition &)> & Functor,CVisitSet & VisitSet) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592819)

<a id="sym-1595325"></a>

## uLang::CLogicalScope::ForAllDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 286 · function

```
void uLang::CLogicalScope::ForAllDefinitions(EMemberOrigin Origin,const TFunction<void (const CDefinition &)> & Functor) const
```

AST · строки 286–292

```
290 Объявляет — CVisitSet VisitSet;
291 Вызывает ForAllDefinitions(Origin, Functor, VisitSet)
```

<a id="sym-1595326"></a>

## uLang::CLogicalScope::FindFirstDefinitionOfKind

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 295 · prototype

```
FilterClass * uLang::CLogicalScope::FindFirstDefinitionOfKind(const CSymbol & Name,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet & VisitSet) const
```

[Разбор связанной реализации](symbols-1596.md#sym-1595341)

<a id="sym-1595327"></a>

## uLang::CLogicalScope::FindFirstDefinitionOfKind

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 303 · function

```
FilterClass * uLang::CLogicalScope::FindFirstDefinitionOfKind(const CSymbol & Name,EMemberOrigin Origin=EMemberOrigin::InheritedOrOriginal,const SQualifier & Qualifier=SQualifier::Unknown (),const CAstPackage * ContextPackage=nullptr) const
```

AST · строки 303–311

```
309 Объявляет — CVisitSet VisitSet;
310 Возвращает FindFirstDefinitionOfKind<FilterClass>(Name, Origin, Qualifier, ContextPackage, VisitSet)
```

<a id="sym-1595328"></a>

## uLang::CLogicalScope::SetRevision

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 313 · prototype

```
UE_API void uLang::CLogicalScope::SetRevision(SemanticRevision Revision)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592820)

<a id="sym-1595329"></a>

## uLang::CLogicalScope::GetRevision

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 314 · function

```
SemanticRevision uLang::CLogicalScope::GetRevision() const
```

AST · строки 314–314

```
314 Возвращает _CumulativeRevision
```

<a id="sym-1595330"></a>

## uLang::CLogicalScope::TryMarkVisited

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 318 · function

```
bool uLang::CLogicalScope::TryMarkVisited(CVisitSet & VisitSet) const
```

Возвращает результат VisitSet.TryVisit с аргументами _LastVisitKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает VisitSet.TryVisit(_LastVisitKey)
```

<a id="sym-1595331"></a>

## uLang::CLogicalScope::AllocateNextDefinitionOrdinal

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 324 · function

```
int32_t uLang::CLogicalScope::AllocateNextDefinitionOrdinal()
```

AST · строки 324–327

```
326 Возвращает _NextDefinitionOrdinal++
```

<a id="sym-1595332"></a>

## uLang::CLogicalScope::FindOverrideFor

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 330 · prototype

```
UE_API const CDefinition * uLang::CLogicalScope::FindOverrideFor(const CDefinition & Definition) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592821)

Комментарий исходника

```
Get the matching override definition in this class for the argument, if there is any
```

<a id="sym-1595333"></a>

## uLang::CLogicalScope::AsLogicalScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 333 · function

```
const CLogicalScope * uLang::CLogicalScope::AsLogicalScopeNullable() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 333–333

```
333 Возвращает this
```

<a id="sym-1595334"></a>

## uLang::CLogicalScope::AsLogicalScopeNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 334 · function

```
CLogicalScope * uLang::CLogicalScope::AsLogicalScopeNullable()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 334–334

```
334 Возвращает this
```

<a id="sym-1595335"></a>

## uLang::CLogicalScope::AsQualifier

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 336 · prototype

```
UE_API SQualifier uLang::CLogicalScope::AsQualifier() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592822)

<a id="sym-1595336"></a>

## uLang::CLogicalScope::AddDefinitionToLogicalScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 340 · prototype

```
void uLang::CLogicalScope::AddDefinitionToLogicalScope(TSRef<CDefinition> && NewDefinition)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592823)

<a id="sym-1595337"></a>

## uLang::CLogicalScope::HasVar

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 342 · prototype

```
UE_API bool uLang::CLogicalScope::HasVar() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592824)

<a id="sym-1595338"></a>

## uLang::CLogicalScope::InstantiateMembers

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 344 · prototype

```
UE_API void uLang::CLogicalScope::InstantiateMembers(CLogicalScope & InstantiatedPositiveScope,CLogicalScope & InstantiatedNegativeScope,const CNormalType & InstantiatedType,const TArray<STypeVariableSubstitution> & Substitutions) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592825)

<a id="sym-1595339"></a>

## uLang::CLogicalScope::SetNegativeMemberTypes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 350 · prototype

```
UE_API void uLang::CLogicalScope::SetNegativeMemberTypes(CLogicalScope & InstantiatedNegativeScope) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592826)

<a id="sym-1595340"></a>

## uLang::CLogicalScope::GetDefinitionsOfKind

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 374 · function

```
TFilteredDefinitionRange<FilterClass> uLang::CLogicalScope::GetDefinitionsOfKind() const
```

AST · строки 374–377

```
376 Возвращает TFilteredDefinitionRange<FilterClass>(_Definitions.begin(), _Definitions.end())
```

<a id="sym-1595341"></a>

## uLang::CLogicalScope::FindFirstDefinitionOfKind

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticScope.h, строка 380 · function

```
FilterClass * uLang::CLogicalScope::FindFirstDefinitionOfKind(const CSymbol & Name,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet & VisitSet) const
```

AST · строки 380–391

```
382 Объявляет — SmallDefinitionArray Definitions = FindDefinitions(Name, Origin, Qualifier, ContextPackage, VisitSet);
383 Перебор — for (CDefinition* Definition : Definitions)
385   Если (FilterClass* Result = Definition->AsNullable<FilterClass>())
387     Возвращает Result
390 Возвращает nullptr
```

<a id="sym-1595342"></a>

## uLang::TypeKindAsCString

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 97 · prototype

```
const char * uLang::TypeKindAsCString(ETypeKind Type)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592827)

<a id="sym-1595343"></a>

## uLang::ULANG_ENUM_BIT_FLAGS

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 132 · prototype

```
uLang::ULANG_ENUM_BIT_FLAGS(ETypeConstraintFlags,inline)
```

[Одноимённые определения макроса](macros.md#macro-2001)

<a id="sym-1595344"></a>

## uLang::GetConstraintTypeAsCString

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 134 · prototype

```
const char * uLang::GetConstraintTypeAsCString(ETypeConstraintFlags TypeConstraints,bool bIsSubtype)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592828)

<a id="sym-1595345"></a>

## uLang::CTypeBase::CTypeBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 140 · function

```
uLang::CTypeBase::CTypeBase(CSemanticProgram & Program)
```

AST · строки 140–140

```
140 Инициализирует — : _Program(Program)
140 Пустое тело функции.
```

<a id="sym-1595346"></a>

## uLang::CTypeBase::~CTypeBase

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 141 · prototype

```
uLang::CTypeBase::~CTypeBase()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1595347"></a>

## uLang::CTypeBase::GetProgram

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 143 · function

```
CSemanticProgram & uLang::CTypeBase::GetProgram() const
```

Границы Ctags · строки 143–143

```
143 Возвращает _Program
```

<a id="sym-1595348"></a>

## uLang::CTypeBase::GetNormalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 146 · prototype

```
const CNormalType & uLang::CTypeBase::GetNormalType() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595349"></a>

## uLang::CTypeBase::AsNamedType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 148 · function

```
CNamedType * uLang::CTypeBase::AsNamedType()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 148–148

```
148 Возвращает nullptr
```

<a id="sym-1595350"></a>

## uLang::CTypeBase::AsNamedType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 150 · function

```
const CNamedType * uLang::CTypeBase::AsNamedType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 150–150

```
150 Возвращает nullptr
```

<a id="sym-1595351"></a>

## uLang::CTypeBase::AsFlowType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 152 · function

```
CFlowType * uLang::CTypeBase::AsFlowType()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 152–152

```
152 Возвращает nullptr
```

<a id="sym-1595352"></a>

## uLang::CTypeBase::AsFlowType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 154 · function

```
const CFlowType * uLang::CTypeBase::AsFlowType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 154–154

```
154 Возвращает nullptr
```

<a id="sym-1595353"></a>

## uLang::CTypeBase::AsAliasType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 156 · function

```
const CAliasType * uLang::CTypeBase::AsAliasType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 156–156

```
156 Возвращает nullptr
```

<a id="sym-1595354"></a>

## uLang::CTypeBase::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 158 · prototype

```
bool uLang::CTypeBase::CanBeCustomAccessorDataType() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595355"></a>

## uLang::CTypeBase::CanBePredictsVarDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 160 · function

```
bool uLang::CTypeBase::CanBePredictsVarDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–160

```
160 Возвращает false
```

<a id="sym-1595356"></a>

## uLang::CTypeBase::AsCode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 167 · function

```
CUTF8String uLang::CTypeBase::AsCode(ETypeSyntaxPrecedence OuterPrecedence=ETypeSyntaxPrecedence::Min,ETypeStringFlag Flag=ETypeStringFlag::Simple) const
```

AST · строки 167–171

```
169 Объявляет — TArray<const CFlowType*> VisitedFlowTypes;
170 Возвращает AsCodeRecursive(OuterPrecedence, VisitedFlowTypes, false, Flag)
```

<a id="sym-1595357"></a>

## uLang::CTypeBase::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 173 · prototype

```
CUTF8String uLang::CTypeBase::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595358"></a>

## uLang::CTypeBase::AsParamsCode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 182 · function

```
CUTF8String uLang::CTypeBase::AsParamsCode(ETypeSyntaxPrecedence OuterPrecedence=ETypeSyntaxPrecedence::Min,ETypeStringFlag Flag=ETypeStringFlag::Simple) const
```

AST · строки 182–186

```
184 Объявляет — TArray<const CFlowType*> VisitedFlowTypes;
185 Возвращает AsParamsCode(OuterPrecedence, VisitedFlowTypes, true, Flag)
```

<a id="sym-1595359"></a>

## uLang::CTypeBase::AsParamsCode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 188 · function

```
CUTF8String uLang::CTypeBase::AsParamsCode(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool WithColon,ETypeStringFlag Flag=ETypeStringFlag::Simple) const
```

AST · строки 188–197

```
190 Объявляет — CUTF8StringBuilder DestCode;
191 Если (WithColon)
193   Вызывает DestCode.Append(":")
195 Вызывает DestCode.Append(AsCodeRecursive(OuterPrecedence, VisitedFlowTypes, false, Flag))
196 Возвращает DestCode.MoveToString()
```

<a id="sym-1595360"></a>

## uLang::CTypeBase::AsLinkableCode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 202 · function

```
CUTF8String uLang::CTypeBase::AsLinkableCode() const
```

AST · строки 202–206

```
204 Объявляет — TArray<const CFlowType*> VisitedFlowTypes;
205 Возвращает AsCodeRecursive(ETypeSyntaxPrecedence::Min, VisitedFlowTypes, true, ETypeStringFlag::Simple)
```

<a id="sym-1595361"></a>

## uLang::CNormalType::CNormalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 233 · function

```
uLang::CNormalType::CNormalType(ETypeKind Kind,CSemanticProgram & Program)
```

AST · строки 233–233

```
233 Инициализирует — : CTypeBase(Program), _Kind(Kind)
233 Пустое тело функции.
```

<a id="sym-1595362"></a>

## uLang::CNormalType::GetKind

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 235 · function

```
ETypeKind uLang::CNormalType::GetKind() const
```

AST · строки 235–235

```
235 Возвращает _Kind
```

<a id="sym-1595363"></a>

## uLang::CNormalType::AsChecked

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 238 · function

```
TType & uLang::CNormalType::AsChecked()
```

Границы Ctags · строки 238–238

```
238 Вызывает ULANG_ASSERTF(IsA<TType>(), "Failed to cast Type.")
238 Возвращает *static_cast<TType*>(this)
```

<a id="sym-1595364"></a>

## uLang::CNormalType::AsChecked

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 241 · function

```
TType const & uLang::CNormalType::AsChecked() const
```

Границы Ctags · строки 241–241

```
241 Вызывает ULANG_ASSERTF(IsA<TType>(), "Failed to cast Type.")
241 Возвращает *static_cast<const TType*>(this)
```

<a id="sym-1595365"></a>

## uLang::CNormalType::IsA

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 244 · function

```
bool uLang::CNormalType::IsA() const
```

Результат определяет оператор == для левого операнда _Kind и правого операнда TType::StaticTypeKind.

AST · строки 244–244

```
244 Возвращает _Kind == TType::StaticTypeKind
```

<a id="sym-1595366"></a>

## uLang::CNormalType::AsNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 247 · function

```
TType * uLang::CNormalType::AsNullable()
```

AST · строки 247–247

```
247 Возвращает IsA<TType>() ? static_cast<TType*>(this) : nullptr
```

<a id="sym-1595367"></a>

## uLang::CNormalType::AsNullable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 250 · function

```
TType const * uLang::CNormalType::AsNullable() const
```

AST · строки 250–250

```
250 Возвращает IsA<TType>() ? static_cast<TType const*>(this) : nullptr
```

<a id="sym-1595368"></a>

## uLang::CNormalType::GetReferenceValueType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 256 · function

```
const CTypeBase * uLang::CNormalType::GetReferenceValueType() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 256–256

```
256 Возвращает this
```

<a id="sym-1595369"></a>

## uLang::CNormalType::GetInnerType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 261 · function

```
const CTypeBase * uLang::CNormalType::GetInnerType() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 261–261

```
261 Возвращает this
```

<a id="sym-1595370"></a>

## uLang::CNormalType::AsNominalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 264 · function

```
const CNominalType * uLang::CNormalType::AsNominalType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 264–264

```
264 Возвращает nullptr
```

<a id="sym-1595371"></a>

## uLang::CNormalType::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 267 · function

```
EComparability uLang::CNormalType::GetComparability() const
```

AST · строки 267–267

```
267 Возвращает EComparability::Incomparable
```

<a id="sym-1595372"></a>

## uLang::CNormalType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 270 · prototype

```
bool uLang::CNormalType::IsPersistable() const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595373"></a>

## uLang::CNormalType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 272 · prototype

```
bool uLang::CNormalType::IsExplicitlyCastable() const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595374"></a>

## uLang::CNormalType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 274 · prototype

```
bool uLang::CNormalType::IsExplicitlyConcrete() const
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595375"></a>

## uLang::CNormalType::FindInstanceMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 279 · prototype

```
UE_API SmallDefinitionArray uLang::CNormalType::FindInstanceMember(const CSymbol & MemberName,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage=nullptr) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592829)

Комментарий исходника

```
Look up a member in this type.
```

<a id="sym-1595376"></a>

## uLang::CNormalType::FindInstanceMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 280 · function

```
SmallDefinitionArray uLang::CNormalType::FindInstanceMember(const CSymbol & MemberName,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet & VisitSet) const
```

AST · строки 280–280

```
280 Возвращает {}
```

<a id="sym-1595377"></a>

## uLang::CNormalType::FindTypeMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 281 · prototype

```
UE_API SmallDefinitionArray uLang::CNormalType::FindTypeMember(const CSymbol & MemberName,EMemberOrigin Origin,const SQualifier & Qualifier) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592830)

<a id="sym-1595378"></a>

## uLang::CNormalType::FindTypeMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 282 · function

```
SmallDefinitionArray uLang::CNormalType::FindTypeMember(const CSymbol & MemberName,EMemberOrigin Origin,const SQualifier & Qualifier,CVisitSet & VisitSet) const
```

AST · строки 282–282

```
282 Возвращает {}
```

<a id="sym-1595379"></a>

## uLang::CNormalType::GetNormalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 285 · function

```
const CNormalType & uLang::CNormalType::GetNormalType() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 285–285

```
285 Возвращает *this
```

<a id="sym-1595380"></a>

## uLang::CGlobalType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 299 · function

```
CUTF8String uLang::CGlobalType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

AST · строки 299–314

```
301 Если (Kind == ETypeKind::False)
301   Возвращает "false"
302 Иначе
302   Если (Kind == ETypeKind::True)
302     Возвращает "true"
303   Иначе
303     Если (Kind == ETypeKind::Void)
303       Возвращает "void"
304     Иначе
304       Если (Kind == ETypeKind::Any)
304         Возвращает "any"
305       Иначе
305         Если (Kind == ETypeKind::Comparable)
305           Возвращает "comparable"
306         Иначе
306           Если (Kind == ETypeKind::Logic)
306             Возвращает "logic"
307           Иначе
307             Если (Kind == ETypeKind::Rational)
307               Возвращает "rational"
308             Иначе
308               Если (Kind == ETypeKind::Char8)
308                 Возвращает "char"
309               Иначе
309                 Если (Kind == ETypeKind::Char32)
309                   Возвращает "char32"
310                 Иначе
310                   Если (Kind == ETypeKind::Path)
310                     Возвращает "path"
311                   Иначе
311                     Если (Kind == ETypeKind::Range)
311                       Возвращает "$range"
312                     Иначе
312                       Если (Kind == ETypeKind::Persistable)
312                         Возвращает "persistable"
313                       Иначе
313                         Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1595381"></a>

## uLang::CGlobalType::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 317 · function

```
EComparability uLang::CGlobalType::GetComparability() const
```

AST · строки 317–336

```
319 Если (Kind == ETypeKind::Comparable || Kind == ETypeKind::Logic || Kind == ETypeKind::Rational || Kind == ETypeKind::Char8 || Kind == ETypeKind::Char32 || Kind == ETypeKind::False)
326   Возвращает EComparability::ComparableAndHashable
328 Иначе
328   Если (Kind == ETypeKind::True || Kind == ETypeKind::Void)
330     Возвращает EComparability::Comparable
332   Иначе
334     Возвращает EComparability::Incomparable
```

<a id="sym-1595382"></a>

## uLang::CGlobalType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 338 · function

```
bool uLang::CGlobalType::IsPersistable() const
```

AST · строки 338–346

```
340 Возвращает Kind == Cases< ETypeKind::Void, ETypeKind::Logic, ETypeKind::Char8, ETypeKind::Char32, ETypeKind::Persistable>
```

<a id="sym-1595383"></a>

## uLang::CGlobalType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 348 · function

```
bool uLang::CGlobalType::IsExplicitlyCastable() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда ETypeKind::False.

AST · строки 348–351

```
350 Возвращает Kind == ETypeKind::False
```

<a id="sym-1595384"></a>

## uLang::CGlobalType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 353 · function

```
bool uLang::CGlobalType::IsExplicitlyConcrete() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда ETypeKind::False.

AST · строки 353–356

```
355 Возвращает Kind == ETypeKind::False
```

<a id="sym-1595385"></a>

## uLang::CGlobalType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 358 · function

```
bool uLang::CGlobalType::CanBeCustomAccessorDataType() const
```

AST · строки 358–366

```
360 Возвращает Kind == Cases< ETypeKind::Logic, ETypeKind::Rational, ETypeKind::Char8, ETypeKind::Char32 >
```

<a id="sym-1595386"></a>

## uLang::CGlobalType::CanBePredictsVarDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 368 · function

```
bool uLang::CGlobalType::CanBePredictsVarDataType() const
```

AST · строки 368–373

```
370 Возвращает Kind == Cases< ETypeKind::Logic >
```

<a id="sym-1595387"></a>

## uLang::CGlobalType::CGlobalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 376 · function

```
uLang::CGlobalType::CGlobalType(CSemanticProgram & Program)
```

AST · строки 376–376

```
376 Инициализирует — : CNormalType(StaticTypeKind, Program)
376 Пустое тело функции.
```

<a id="sym-1595388"></a>

## uLang::CTypeType::CTypeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 399 · function

```
uLang::CTypeType::CTypeType(CSemanticProgram & Program,const CTypeBase * NegativeType,const CTypeBase * PositiveType)
```

AST · строки 399–404

```
400 Инициализирует — : CNormalType(StaticTypeKind, Program) , _NegativeType(NegativeType) , _PositiveType(PositiveType)
403 Пустое тело функции.
```

<a id="sym-1595389"></a>

## uLang::CTypeType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 406 · prototype

```
UE_API CUTF8String uLang::CTypeType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592835)

<a id="sym-1595390"></a>

## uLang::CTypeType::FindInstanceMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 408 · function

```
SmallDefinitionArray uLang::CTypeType::FindInstanceMember(const CSymbol & MemberName,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet & VisitSet) const
```

AST · строки 408–416

```
415 Возвращает PositiveType()->GetNormalType().FindTypeMember(MemberName, Origin, Qualifier, VisitSet)
```

<a id="sym-1595391"></a>

## uLang::CTypeType::NegativeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 418 · function

```
const CTypeBase * uLang::CTypeType::NegativeType() const
```

AST · строки 418–418

```
418 Возвращает _NegativeType
```

<a id="sym-1595392"></a>

## uLang::CTypeType::PositiveType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 420 · function

```
const CTypeBase * uLang::CTypeType::PositiveType() const
```

AST · строки 420–420

```
420 Возвращает _PositiveType
```

<a id="sym-1595393"></a>

## uLang::CTypeType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 422 · function

```
bool uLang::CTypeType::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 422–422

```
422 Возвращает false
```

<a id="sym-1595394"></a>

## uLang::CTypeType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 424 · function

```
bool uLang::CTypeType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 424–424

```
424 Возвращает false
```

<a id="sym-1595395"></a>

## uLang::CTypeType::IsCastableSubtype

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 426 · function

```
bool uLang::CTypeType::IsCastableSubtype() const
```

AST · строки 426–426

```
426 Возвращает _PositiveType->GetNormalType().IsExplicitlyCastable()
```

<a id="sym-1595396"></a>

## uLang::CTypeType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 428 · function

```
bool uLang::CTypeType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 428–428

```
428 Возвращает false
```

<a id="sym-1595397"></a>

## uLang::CTypeType::IsConcreteSubtype

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 430 · function

```
bool uLang::CTypeType::IsConcreteSubtype() const
```

AST · строки 430–430

```
430 Возвращает _PositiveType->GetNormalType().IsExplicitlyConcrete()
```

<a id="sym-1595398"></a>

## uLang::CTypeType::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 437 · function

```
bool uLang::CTypeType::operator ==(const Key & Left,const Key & Right)
```

AST · строки 437–442

```
439 Возвращает Left.NegativeType == Right.NegativeType && Left.PositiveType == Right.PositiveType
```

<a id="sym-1595399"></a>

## uLang::CTypeType::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 444 · function

```
bool uLang::CTypeType::operator !=(const Key & Left,const Key & Right)
```

AST · строки 444–449

```
446 Возвращает Left.NegativeType != Right.NegativeType || Left.PositiveType != Right.PositiveType
```

<a id="sym-1595400"></a>

## uLang::CTypeType::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 451 · function

```
bool uLang::CTypeType::operator <(const Key & Left,const Key & Right)
```

AST · строки 451–458

```
453 Если (Left.NegativeType == Right.NegativeType)
455   Возвращает Left.PositiveType < Right.PositiveType
457 Возвращает Left.NegativeType < Right.NegativeType
```

<a id="sym-1595401"></a>

## uLang::CTypeType::operator Key

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 461 · function

```
uLang::CTypeType::operator Key() const
```

Границы Ctags · строки 461–464

```
463 Возвращает {_NegativeType, _PositiveType}
```

<a id="sym-1595402"></a>

## uLang::CTypeType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 466 · function

```
bool uLang::CTypeType::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 466–466

```
466 Возвращает false
```

<a id="sym-1595403"></a>

## uLang::CCastableType::CCastableType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 478 · function

```
uLang::CCastableType::CCastableType(CSemanticProgram & Program,const CTypeBase & SuperType)
```

AST · строки 478–481

```
479 Инициализирует — : CNormalType(StaticTypeKind, Program), _SuperType(&SuperType)
480 Пустое тело функции.
```

<a id="sym-1595404"></a>

## uLang::CCastableType::GetInnerType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 483 · function

```
const CTypeBase * uLang::CCastableType::GetInnerType() const
```

AST · строки 483–486

```
485 Возвращает _SuperType->GetNormalType().GetInnerType()
```

<a id="sym-1595405"></a>

## uLang::CCastableType::SuperType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 488 · function

```
const CTypeBase & uLang::CCastableType::SuperType() const
```

Границы Ctags · строки 488–491

```
490 Возвращает *_SuperType
```

<a id="sym-1595406"></a>

## uLang::CCastableType::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 498 · function

```
bool uLang::CCastableType::operator ==(const Key & Left,const Key & Right)
```

Результат определяет оператор == для левого операнда Left.SuperType и правого операнда Right.SuperType.

AST · строки 498–501

```
500 Возвращает Left.SuperType == Right.SuperType
```

<a id="sym-1595407"></a>

## uLang::CCastableType::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 503 · function

```
bool uLang::CCastableType::operator !=(const Key & Left,const Key & Right)
```

Результат определяет оператор != для левого операнда Left.SuperType и правого операнда Right.SuperType.

AST · строки 503–506

```
505 Возвращает Left.SuperType != Right.SuperType
```

<a id="sym-1595408"></a>

## uLang::CCastableType::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 508 · function

```
bool uLang::CCastableType::operator <(const Key & Left,const Key & Right)
```

Результат определяет оператор < для левого операнда Left.SuperType и правого операнда Right.SuperType.

AST · строки 508–511

```
510 Возвращает Left.SuperType < Right.SuperType
```

<a id="sym-1595409"></a>

## uLang::CCastableType::operator Key

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 514 · function

```
uLang::CCastableType::operator Key() const
```

Границы Ctags · строки 514–514

```
514 Возвращает {_SuperType}
```

<a id="sym-1595410"></a>

## uLang::CCastableType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 516 · function

```
CUTF8String uLang::CCastableType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

Возвращает результат _SuperType->AsCodeRecursive с аргументами OuterPrecedence, VisitedFlowTypes, bLinkable, Flag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–523

```
522 Возвращает _SuperType->AsCodeRecursive(OuterPrecedence, VisitedFlowTypes, bLinkable, Flag)
```

<a id="sym-1595411"></a>

## uLang::CCastableType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 525 · function

```
bool uLang::CCastableType::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 525–525

```
525 Возвращает false
```

<a id="sym-1595412"></a>

## uLang::CCastableType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 527 · function

```
bool uLang::CCastableType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 527–527

```
527 Возвращает true
```

<a id="sym-1595413"></a>

## uLang::CCastableType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 529 · function

```
bool uLang::CCastableType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 529–529

```
529 Возвращает false
```

<a id="sym-1595414"></a>

## uLang::CCastableType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 531 · function

```
bool uLang::CCastableType::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 531–531

```
531 Возвращает false
```

<a id="sym-1595415"></a>

## uLang::CCastableType::FindInstanceMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 533 · function

```
SmallDefinitionArray uLang::CCastableType::FindInstanceMember(const CSymbol & MemberName,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet & VisitSet) const
```

AST · строки 533–536

```
535 Возвращает _SuperType->GetNormalType().FindInstanceMember(MemberName, Origin, Qualifier, ContextPackage, VisitSet)
```

<a id="sym-1595416"></a>

## uLang::CCastableType::FindTypeMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 537 · function

```
SmallDefinitionArray uLang::CCastableType::FindTypeMember(const CSymbol & MemberName,EMemberOrigin Origin,const SQualifier & Qualifier,CVisitSet & VisitSet) const
```

AST · строки 537–540

```
539 Возвращает _SuperType->GetNormalType().FindTypeMember(MemberName, Origin, Qualifier, VisitSet)
```

<a id="sym-1595417"></a>

## uLang::CConcreteType::CConcreteType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 551 · function

```
uLang::CConcreteType::CConcreteType(CSemanticProgram & Program,const CTypeBase & SuperType)
```

AST · строки 551–554

```
552 Инициализирует — : CNormalType(StaticTypeKind, Program), _SuperType(&SuperType)
553 Пустое тело функции.
```

<a id="sym-1595418"></a>

## uLang::CConcreteType::GetInnerType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 556 · function

```
const CTypeBase * uLang::CConcreteType::GetInnerType() const
```

AST · строки 556–559

```
558 Возвращает _SuperType->GetNormalType().GetInnerType()
```

<a id="sym-1595419"></a>

## uLang::CConcreteType::SuperType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 561 · function

```
const CTypeBase & uLang::CConcreteType::SuperType() const
```

Границы Ctags · строки 561–564

```
563 Возвращает *_SuperType
```

<a id="sym-1595420"></a>

## uLang::CConcreteType::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 571 · function

```
bool uLang::CConcreteType::operator ==(const Key & Left,const Key & Right)
```

Результат определяет оператор == для левого операнда Left.SuperType и правого операнда Right.SuperType.

AST · строки 571–574

```
573 Возвращает Left.SuperType == Right.SuperType
```

<a id="sym-1595421"></a>

## uLang::CConcreteType::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 576 · function

```
bool uLang::CConcreteType::operator !=(const Key & Left,const Key & Right)
```

Результат определяет оператор != для левого операнда Left.SuperType и правого операнда Right.SuperType.

AST · строки 576–579

```
578 Возвращает Left.SuperType != Right.SuperType
```

<a id="sym-1595422"></a>

## uLang::CConcreteType::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 581 · function

```
bool uLang::CConcreteType::operator <(const Key & Left,const Key & Right)
```

Результат определяет оператор < для левого операнда Left.SuperType и правого операнда Right.SuperType.

AST · строки 581–584

```
583 Возвращает Left.SuperType < Right.SuperType
```

<a id="sym-1595423"></a>

## uLang::CConcreteType::operator Key

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 587 · function

```
uLang::CConcreteType::operator Key() const
```

Границы Ctags · строки 587–587

```
587 Возвращает { _SuperType }
```

<a id="sym-1595424"></a>

## uLang::CConcreteType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 589 · function

```
CUTF8String uLang::CConcreteType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

Возвращает результат _SuperType->AsCodeRecursive с аргументами OuterPrecedence, VisitedFlowTypes, bLinkable, Flag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–596

```
595 Возвращает _SuperType->AsCodeRecursive(OuterPrecedence, VisitedFlowTypes, bLinkable, Flag)
```

<a id="sym-1595425"></a>

## uLang::CConcreteType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 598 · function

```
bool uLang::CConcreteType::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 598–598

```
598 Возвращает false
```

<a id="sym-1595426"></a>

## uLang::CConcreteType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 600 · function

```
bool uLang::CConcreteType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 600–600

```
600 Возвращает false
```

<a id="sym-1595427"></a>

## uLang::CConcreteType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 602 · function

```
bool uLang::CConcreteType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 602–602

```
602 Возвращает true
```

<a id="sym-1595428"></a>

## uLang::CConcreteType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 604 · function

```
bool uLang::CConcreteType::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 604–604

```
604 Возвращает false
```

<a id="sym-1595429"></a>

## uLang::CConcreteType::FindInstanceMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 606 · function

```
SmallDefinitionArray uLang::CConcreteType::FindInstanceMember(const CSymbol & MemberName,EMemberOrigin Origin,const SQualifier & Qualifier,const CAstPackage * ContextPackage,CVisitSet & VisitSet) const
```

AST · строки 606–609

```
608 Возвращает _SuperType->GetNormalType().FindInstanceMember(MemberName, Origin, Qualifier, ContextPackage, VisitSet)
```

<a id="sym-1595430"></a>

## uLang::CConcreteType::FindTypeMember

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 610 · function

```
SmallDefinitionArray uLang::CConcreteType::FindTypeMember(const CSymbol & MemberName,EMemberOrigin Origin,const SQualifier & Qualifier,CVisitSet & VisitSet) const
```

AST · строки 610–613

```
612 Возвращает _SuperType->GetNormalType().FindTypeMember(MemberName, Origin, Qualifier, VisitSet)
```

<a id="sym-1595431"></a>

## uLang::CNominalType::CNominalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 624 · function

```
uLang::CNominalType::CNominalType(ETypeKind Kind,CSemanticProgram & Program)
```

AST · строки 624–624

```
624 Инициализирует — : CNormalType(Kind, Program)
624 Пустое тело функции.
```

<a id="sym-1595432"></a>

## uLang::CNominalType::Definition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 626 · prototype

```
const CDefinition * uLang::CNominalType::Definition() const
```

Явное объявление · строки 626–626

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595433"></a>

## uLang::CNominalType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 629 · prototype

```
UE_API CUTF8String uLang::CNominalType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592831)

Комментарий исходника

```
CTypeBase interface.
```

<a id="sym-1595434"></a>

## uLang::CNominalType::AsNominalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 632 · function

```
const CNominalType * uLang::CNominalType::AsNominalType() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 632–632

```
632 Возвращает this
```

<a id="sym-1595435"></a>

## uLang::CInvariantValueType::CInvariantValueType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 638 · function

```
uLang::CInvariantValueType::CInvariantValueType(ETypeKind Kind,CSemanticProgram & Program,const CTypeBase * NegativeValueType,const CTypeBase * PositiveValueType)
```

AST · строки 638–643

```
639 Инициализирует — : CNormalType(Kind, Program) , _NegativeValueType(NegativeValueType) , _PositiveValueType(PositiveValueType)
642 Пустое тело функции.
```

<a id="sym-1595436"></a>

## uLang::CInvariantValueType::NegativeValueType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 645 · function

```
const CTypeBase * uLang::CInvariantValueType::NegativeValueType() const
```

AST · строки 645–645

```
645 Возвращает _NegativeValueType
```

<a id="sym-1595437"></a>

## uLang::CInvariantValueType::PositiveValueType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 647 · function

```
const CTypeBase * uLang::CInvariantValueType::PositiveValueType() const
```

AST · строки 647–647

```
647 Возвращает _PositiveValueType
```

<a id="sym-1595438"></a>

## uLang::CInvariantValueType::GetInnerType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 650 · function

```
const CTypeBase * uLang::CInvariantValueType::GetInnerType() const
```

AST · строки 650–650

```
650 Возвращает PositiveValueType()->GetNormalType().GetInnerType()
```

<a id="sym-1595439"></a>

## uLang::CInvariantValueType::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 657 · function

```
bool uLang::CInvariantValueType::operator ==(const Key & Left,const Key & Right)
```

AST · строки 657–662

```
659 Возвращает Left.NegativeValueType == Right.NegativeValueType && Left.PositiveValueType == Right.PositiveValueType
```

<a id="sym-1595440"></a>

## uLang::CInvariantValueType::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 664 · function

```
bool uLang::CInvariantValueType::operator !=(const Key & Left,const Key & Right)
```

AST · строки 664–669

```
666 Возвращает Left.NegativeValueType != Right.NegativeValueType || Left.PositiveValueType != Right.PositiveValueType
```

<a id="sym-1595441"></a>

## uLang::CInvariantValueType::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 671 · function

```
bool uLang::CInvariantValueType::operator <(const Key & Left,const Key & Right)
```

AST · строки 671–682

```
673 Если (Left.NegativeValueType < Right.NegativeValueType)
675   Возвращает true
677 Если (Right.NegativeValueType < Left.NegativeValueType)
679   Возвращает false
681 Возвращает Left.PositiveValueType < Right.PositiveValueType
```

<a id="sym-1595442"></a>

## uLang::CInvariantValueType::operator Key

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 685 · function

```
uLang::CInvariantValueType::operator Key() const
```

Границы Ctags · строки 685–688

```
687 Возвращает {_NegativeValueType, _PositiveValueType}
```

<a id="sym-1595443"></a>

## uLang::CPointerType::CPointerType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 703 · prototype

```
UE_API uLang::CPointerType::CPointerType(CSemanticProgram &,const CTypeBase * NegativeValueType,const CTypeBase * PositiveValueType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592832)

<a id="sym-1595444"></a>

## uLang::CPointerType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 706 · function

```
CUTF8String uLang::CPointerType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

AST · строки 706–711

```
708 Возвращает CUTF8String( "^%s", PositiveValueType()->AsCodeRecursive(ETypeSyntaxPrecedence::Call, VisitedFlowTypes, bLinkable, Flag).AsCString())
```

<a id="sym-1595445"></a>

## uLang::CPointerType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 713 · function

```
bool uLang::CPointerType::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 713–713

```
713 Возвращает false
```

<a id="sym-1595446"></a>

## uLang::CPointerType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 715 · function

```
bool uLang::CPointerType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 715–715

```
715 Возвращает false
```

<a id="sym-1595447"></a>

## uLang::CPointerType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 717 · function

```
bool uLang::CPointerType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 717–717

```
717 Возвращает false
```

<a id="sym-1595448"></a>

## uLang::CPointerType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 719 · function

```
bool uLang::CPointerType::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 719–719

```
719 Возвращает false
```

<a id="sym-1595449"></a>

## uLang::CReferenceType::CReferenceType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 730 · prototype

```
UE_API uLang::CReferenceType::CReferenceType(CSemanticProgram &,const CTypeBase * NegativeValueType,const CTypeBase * PositiveValueType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592833)

<a id="sym-1595450"></a>

## uLang::CReferenceType::GetReferenceValueType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 733 · function

```
const CTypeBase * uLang::CReferenceType::GetReferenceValueType() const
```

Возвращает результат PositiveValueType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–733

```
733 Возвращает PositiveValueType()
```

<a id="sym-1595451"></a>

## uLang::CReferenceType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 736 · function

```
CUTF8String uLang::CReferenceType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

AST · строки 736–741

```
738 Возвращает CUTF8String( "ref %s", PositiveValueType()->AsCodeRecursive(ETypeSyntaxPrecedence::Call, VisitedFlowTypes, bLinkable, Flag).AsCString())
```

<a id="sym-1595452"></a>

## uLang::CReferenceType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 743 · function

```
bool uLang::CReferenceType::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 743–743

```
743 Возвращает false
```

<a id="sym-1595453"></a>

## uLang::CReferenceType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 745 · function

```
bool uLang::CReferenceType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 745–745

```
745 Возвращает false
```

<a id="sym-1595454"></a>

## uLang::CReferenceType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 747 · function

```
bool uLang::CReferenceType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 747–747

```
747 Возвращает false
```

<a id="sym-1595455"></a>

## uLang::CReferenceType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 749 · function

```
bool uLang::CReferenceType::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 749–749

```
749 Возвращает false
```

<a id="sym-1595456"></a>

## uLang::CValueType::CValueType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 758 · function

```
uLang::CValueType::CValueType(ETypeKind Kind,CSemanticProgram & Program,const CTypeBase * ValueType)
```

AST · строки 758–758

```
758 Инициализирует — : CNormalType(Kind, Program), _ValueType(ValueType)
758 Пустое тело функции.
```

<a id="sym-1595457"></a>

## uLang::CValueType::GetInnerType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 761 · function

```
const CTypeBase * uLang::CValueType::GetInnerType() const
```

AST · строки 761–761

```
761 Возвращает _ValueType->GetNormalType().GetInnerType()
```

<a id="sym-1595458"></a>

## uLang::CValueType::operator CTypeBase const*

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 764 · function

```
uLang::CValueType::operator CTypeBase const*() const
```

Границы Ctags · строки 764–764

```
764 Возвращает _ValueType
```

<a id="sym-1595459"></a>

## uLang::COptionType::COptionType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 778 · prototype

```
UE_API uLang::COptionType::COptionType(CSemanticProgram & Program,const CTypeBase * ValueType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592834)

<a id="sym-1595460"></a>

## uLang::COptionType::GetValueType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 780 · function

```
const CTypeBase * uLang::COptionType::GetValueType() const
```

AST · строки 780–780

```
780 Возвращает _ValueType
```

<a id="sym-1595461"></a>

## uLang::COptionType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 783 · function

```
CUTF8String uLang::COptionType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

AST · строки 783–786

```
785 Возвращает CUTF8String("?%s", _ValueType->AsCodeRecursive(ETypeSyntaxPrecedence::Call, VisitedFlowTypes, bLinkable, Flag).AsCString())
```

<a id="sym-1595462"></a>

## uLang::COptionType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 788 · function

```
bool uLang::COptionType::CanBeCustomAccessorDataType() const
```

AST · строки 788–788

```
788 Возвращает GetValueType()->GetNormalType().CanBeCustomAccessorDataType()
```

<a id="sym-1595463"></a>

## uLang::COptionType::CanBePredictsVarDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 789 · function

```
bool uLang::COptionType::CanBePredictsVarDataType() const
```

AST · строки 789–789

```
789 Возвращает GetValueType()->GetNormalType().CanBePredictsVarDataType()
```

<a id="sym-1595464"></a>

## uLang::COptionType::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 792 · function

```
EComparability uLang::COptionType::GetComparability() const
```

AST · строки 792–792

```
792 Возвращает _ValueType->GetNormalType().GetComparability()
```

<a id="sym-1595465"></a>

## uLang::COptionType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 793 · function

```
bool uLang::COptionType::IsPersistable() const
```

AST · строки 793–793

```
793 Возвращает _ValueType->GetNormalType().IsPersistable()
```

<a id="sym-1595466"></a>

## uLang::COptionType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 794 · function

```
bool uLang::COptionType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 794–794

```
794 Возвращает false
```

<a id="sym-1595467"></a>

## uLang::COptionType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 795 · function

```
bool uLang::COptionType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 795–795

```
795 Возвращает false
```

<a id="sym-1595468"></a>

## uLang::CArrayType::CArrayType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 806 · function

```
uLang::CArrayType::CArrayType(CSemanticProgram & Program,const CTypeBase * ElementType)
```

AST · строки 806–808

```
807 Инициализирует — : CValueType(ETypeKind::Array, Program, ElementType)
808 Пустое тело функции.
```

<a id="sym-1595469"></a>

## uLang::CArrayType::GetElementType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 810 · function

```
const CTypeBase * uLang::CArrayType::GetElementType() const
```

AST · строки 810–810

```
810 Возвращает _ValueType
```

<a id="sym-1595470"></a>

## uLang::CArrayType::IsStringType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 813 · function

```
bool uLang::CArrayType::IsStringType() const
```

AST · строки 813–816

```
815 Возвращает GetElementType()->GetNormalType().IsA<CChar8Type>()
```

<a id="sym-1595471"></a>

## uLang::CArrayType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 819 · function

```
CUTF8String uLang::CArrayType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

AST · строки 819–822

```
821 Возвращает CUTF8String("[]%s", GetElementType()->AsCodeRecursive(ETypeSyntaxPrecedence::Call, VisitedFlowTypes, bLinkable, Flag).AsCString())
```

<a id="sym-1595472"></a>

## uLang::CArrayType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 823 · function

```
bool uLang::CArrayType::CanBeCustomAccessorDataType() const
```

Возвращает результат _ValueType->CanBeCustomAccessorDataType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 823–823

```
823 Возвращает _ValueType->CanBeCustomAccessorDataType()
```

<a id="sym-1595473"></a>

## uLang::CArrayType::CanBePredictsVarDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 824 · function

```
bool uLang::CArrayType::CanBePredictsVarDataType() const
```

AST · строки 824–824

```
824 Возвращает GetElementType()->GetNormalType().CanBePredictsVarDataType()
```

<a id="sym-1595474"></a>

## uLang::CArrayType::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 827 · function

```
EComparability uLang::CArrayType::GetComparability() const
```

AST · строки 827–844

```
829 Если (IsStringType())
833   Возвращает EComparability::ComparableAndHashable
835 Иначе
835   Если (GetElementType()->GetNormalType().GetComparability() != EComparability::Incomparable)
838     Возвращает EComparability::Comparable
840   Иначе
842     Возвращает EComparability::Incomparable
```

<a id="sym-1595475"></a>

## uLang::CArrayType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 846 · function

```
bool uLang::CArrayType::IsPersistable() const
```

AST · строки 846–849

```
848 Возвращает GetElementType()->GetNormalType().IsPersistable()
```

<a id="sym-1595476"></a>

## uLang::CArrayType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 851 · function

```
bool uLang::CArrayType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 851–854

```
853 Возвращает false
```

<a id="sym-1595477"></a>

## uLang::CArrayType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 856 · function

```
bool uLang::CArrayType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 856–859

```
858 Возвращает false
```

<a id="sym-1595478"></a>

## uLang::CGeneratorType::CGeneratorType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 870 · function

```
uLang::CGeneratorType::CGeneratorType(CSemanticProgram & Program,const CTypeBase * ElementType)
```

AST · строки 870–872

```
871 Инициализирует — : CValueType(ETypeKind::Generator, Program, ElementType)
872 Пустое тело функции.
```

<a id="sym-1595479"></a>

## uLang::CGeneratorType::GetElementType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 874 · function

```
const CTypeBase * uLang::CGeneratorType::GetElementType() const
```

AST · строки 874–874

```
874 Возвращает _ValueType
```

<a id="sym-1595480"></a>

## uLang::CGeneratorType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 877 · function

```
CUTF8String uLang::CGeneratorType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

AST · строки 877–880

```
879 Возвращает CUTF8String("generator(%s)", GetElementType()->AsCodeRecursive(ETypeSyntaxPrecedence::Call, VisitedFlowTypes, bLinkable, Flag).AsCString())
```

<a id="sym-1595481"></a>

## uLang::CGeneratorType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 882 · function

```
bool uLang::CGeneratorType::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 882–882

```
882 Возвращает false
```

<a id="sym-1595482"></a>

## uLang::CGeneratorType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 884 · function

```
bool uLang::CGeneratorType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 884–884

```
884 Возвращает false
```

<a id="sym-1595483"></a>

## uLang::CGeneratorType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 886 · function

```
bool uLang::CGeneratorType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 886–886

```
886 Возвращает false
```

<a id="sym-1595484"></a>

## uLang::CGeneratorType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 888 · function

```
bool uLang::CGeneratorType::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 888–888

```
888 Возвращает false
```

<a id="sym-1595485"></a>

## uLang::CMapType::CMapType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 899 · function

```
uLang::CMapType::CMapType(CSemanticProgram & Program,const CTypeBase & KeyType,const CTypeBase & ValueType,bool bWeak)
```

AST · строки 899–905

```
900 Инициализирует — : CNormalType(ETypeKind::Map, Program) , _KeyType(&KeyType) , _ValueType(&ValueType) , _bWeak(bWeak)
904 Пустое тело функции.
```

<a id="sym-1595486"></a>

## uLang::CMapType::GetKeyType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 907 · function

```
const CTypeBase * uLang::CMapType::GetKeyType() const
```

AST · строки 907–910

```
909 Возвращает _KeyType
```

<a id="sym-1595487"></a>

## uLang::CMapType::GetValueType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 912 · function

```
const CTypeBase * uLang::CMapType::GetValueType() const
```

AST · строки 912–915

```
914 Возвращает _ValueType
```

<a id="sym-1595488"></a>

## uLang::CMapType::IsWeak

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 917 · function

```
bool uLang::CMapType::IsWeak() const
```

AST · строки 917–920

```
919 Возвращает _bWeak
```

<a id="sym-1595489"></a>

## uLang::CMapType::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 922 · function

```
EComparability uLang::CMapType::GetComparability() const
```

AST · строки 922–935

```
924 Если (!_bWeak && GetKeyType()->GetNormalType().GetComparability() != EComparability::Incomparable && GetValueType()->GetNormalType().GetComparability() != EComparability::Incomparable)
929   Возвращает EComparability::Comparable
931 Иначе
933   Возвращает EComparability::Incomparable
```

<a id="sym-1595490"></a>

## uLang::CMapType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 937 · function

```
bool uLang::CMapType::IsPersistable() const
```

AST · строки 937–943

```
939 Возвращает !_bWeak && GetKeyType()->GetNormalType().IsPersistable() && GetValueType()->GetNormalType().IsPersistable()
```

<a id="sym-1595491"></a>

## uLang::CMapType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 945 · function

```
bool uLang::CMapType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 945–948

```
947 Возвращает false
```

<a id="sym-1595492"></a>

## uLang::CMapType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 950 · function

```
bool uLang::CMapType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 950–953

```
952 Возвращает false
```

<a id="sym-1595493"></a>

## uLang::CMapType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 956 · function

```
CUTF8String uLang::CMapType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

AST · строки 956–969

```
958 Если (_bWeak)
960   Возвращает CUTF8String( "weak_map(%s, %s)", GetKeyType()->AsCodeRecursive(ETypeSyntaxPrecedence::Min, VisitedFlowTypes, bLinkable, Flag).AsCString(), GetValueType()->AsCodeRecursive(ETypeSyntaxPrecedence::Min, VisitedFlowTypes, bLinkable, Flag).AsCString())
965 Возвращает CUTF8String( "[%s]%s", GetKeyType()->AsCodeRecursive(ETypeSyntaxPrecedence::Min, VisitedFlowTypes, bLinkable, Flag).AsCString(), GetValueType()->AsCodeRecursive(ETypeSyntaxPrecedence::Call, VisitedFlowTypes, bLinkable, Flag).AsCString())
```

<a id="sym-1595494"></a>

## uLang::CMapType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 971 · function

```
bool uLang::CMapType::CanBeCustomAccessorDataType() const
```

Возвращает результат _ValueType->CanBeCustomAccessorDataType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–971

```
971 Возвращает _ValueType->CanBeCustomAccessorDataType()
```

<a id="sym-1595495"></a>

## uLang::CMapType::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 979 · function

```
bool uLang::CMapType::operator ==(const SKey & Left,const SKey & Right)
```

AST · строки 979–982

```
981 Возвращает Left._KeyType == Right._KeyType && Left._ValueType == Right._ValueType && Left._bWeak == Right._bWeak
```

<a id="sym-1595496"></a>

## uLang::CMapType::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 984 · function

```
bool uLang::CMapType::operator !=(const SKey & Left,const SKey & Right)
```

AST · строки 984–987

```
986 Возвращает !(Left == Right)
```

<a id="sym-1595497"></a>

## uLang::CMapType::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 989 · function

```
bool uLang::CMapType::operator <(const SKey & Left,const SKey & Right)
```

AST · строки 989–1008

```
991 Если (Left._KeyType < Right._KeyType)
993   Возвращает true
995 Если (Right._KeyType < Left._KeyType)
997   Возвращает false
999 Если (Left._ValueType < Right._ValueType)
1001   Возвращает true
1003 Если (Right._ValueType < Left._ValueType)
1005   Возвращает false
1007 Возвращает Left._bWeak < Right._bWeak
```

<a id="sym-1595498"></a>

## uLang::CMapType::operator SKey

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1011 · function

```
uLang::CMapType::operator SKey() const
```

Границы Ctags · строки 1011–1014

```
1013 Возвращает SKey{_KeyType, _ValueType, _bWeak}
```

<a id="sym-1595499"></a>

## uLang::CTupleType::CTupleType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1029 · function

```
uLang::CTupleType::CTupleType(CSemanticProgram & Program,ElementArray && Elements,int32_t FirstNamedIndex)
```

AST · строки 1029–1033

```
1030 Инициализирует — : CNormalType(ETypeKind::Tuple, Program) , _Elements(Move(Elements)) , _FirstNamedIndex(FirstNamedIndex)
1033 Пустое тело функции.
```

<a id="sym-1595500"></a>

## uLang::CTupleType::TryMarkVisited

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1035 · function

```
bool uLang::CTupleType::TryMarkVisited(CVisitSet & VisitSet) const
```

Возвращает результат VisitSet.TryVisit с аргументами _LastVisitKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1035–1035

```
1035 Возвращает VisitSet.TryVisit(_LastVisitKey)
```

<a id="sym-1595501"></a>

## uLang::CTupleType::Num

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1037 · function

```
int32_t uLang::CTupleType::Num() const
```

Возвращает результат _Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1037–1037

```
1037 Возвращает _Elements.Num()
```

<a id="sym-1595502"></a>

## uLang::CTupleType::operator []

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1038 · function

```
const CTypeBase * uLang::CTupleType::operator [](int32_t Index) const
```

Возвращает результат индексирования _Elements значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа _Elements.

AST · строки 1038–1038

```
1038 Возвращает _Elements[Index]
```

<a id="sym-1595503"></a>

## uLang::CTupleType::GetElements

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1039 · function

```
const ElementArray & uLang::CTupleType::GetElements() const
```

Границы Ctags · строки 1039–1039

```
1039 Возвращает _Elements
```

<a id="sym-1595504"></a>

## uLang::CTupleType::ElementsWithSortedNames

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1040 · prototype

```
UE_API ElementArray uLang::CTupleType::ElementsWithSortedNames() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592841)

<a id="sym-1595505"></a>

## uLang::CTupleType::FindNamedType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1042 · prototype

```
UE_API const CNamedType * uLang::CTupleType::FindNamedType(CSymbol Name) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592843)

<a id="sym-1595506"></a>

## uLang::CTupleType::GetFirstNamedIndex

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1044 · function

```
int32_t uLang::CTupleType::GetFirstNamedIndex() const
```

AST · строки 1044–1044

```
1044 Возвращает _FirstNamedIndex
```

<a id="sym-1595507"></a>

## uLang::CTupleType::NumNonNamedElements

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1045 · function

```
int32_t uLang::CTupleType::NumNonNamedElements() const
```

Возвращает результат GetFirstNamedIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1045–1045

```
1045 Возвращает GetFirstNamedIndex()
```

<a id="sym-1595508"></a>

## uLang::CTupleType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1048 · prototype

```
UE_API CUTF8String uLang::CTupleType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592836)

Комментарий исходника

```
CTypeBase interface.
```

<a id="sym-1595509"></a>

## uLang::CTupleType::AsParamsCode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1049 · prototype

```
UE_API CUTF8String uLang::CTupleType::AsParamsCode(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool WithColon,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592837)

<a id="sym-1595510"></a>

## uLang::CTupleType::AsParamsCode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1050 · prototype

```
UE_API CUTF8String uLang::CTupleType::AsParamsCode(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool WithColon,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592838)

<a id="sym-1595511"></a>

## uLang::CTupleType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1051 · function

```
bool uLang::CTupleType::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1051–1051

```
1051 Возвращает false
```

<a id="sym-1595512"></a>

## uLang::CTupleType::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1054 · prototype

```
UE_API EComparability uLang::CTupleType::GetComparability() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592839)

Комментарий исходника

```
CNormalType interface.
```

<a id="sym-1595513"></a>

## uLang::CTupleType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1055 · prototype

```
UE_API bool uLang::CTupleType::IsPersistable() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592840)

<a id="sym-1595514"></a>

## uLang::CTupleType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1056 · function

```
bool uLang::CTupleType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1056–1056

```
1056 Возвращает false
```

<a id="sym-1595515"></a>

## uLang::CTupleType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1057 · function

```
bool uLang::CTupleType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1057–1057

```
1057 Возвращает false
```

<a id="sym-1595516"></a>

## uLang::CFunctionType::CFunctionType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1075 · function

```
uLang::CFunctionType::CFunctionType(CSemanticProgram & Program,const CTypeBase & ParamsType,const CTypeBase & ReturnType,const SEffectSet Effects,bool bClosed,TArray<const CTypeVariable * > && TypeVariables={},bool bImplicitlySpecialized=false)
```

AST · строки 1075–1095

```
1083 Инициализирует — : CNormalType(ETypeKind::Function, Program) , _ParamsType(&ParamsType) , _ReturnType(ReturnType) , _Effects(Effects) , _bClosed(bClosed) , _TypeVariables(Move(TypeVariables)) , _bImplicitlySpecialized(bImplicitlySpecialized)
1091 Перебор — for (const CTypeVariable* TypeVariable : _TypeVariables)
1093   Вызывает ULANG_ASSERT(TypeVariable)
```

<a id="sym-1595517"></a>

## uLang::CFunctionType::GetParamsType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1097 · function

```
const CTypeBase & uLang::CFunctionType::GetParamsType() const
```

Границы Ctags · строки 1097–1097

```
1097 Возвращает *_ParamsType
```

<a id="sym-1595518"></a>

## uLang::CFunctionType::GetReturnType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1098 · function

```
const CTypeBase & uLang::CFunctionType::GetReturnType() const
```

Границы Ctags · строки 1098–1098

```
1098 Возвращает _ReturnType
```

<a id="sym-1595519"></a>

## uLang::CFunctionType::GetEffects

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1099 · function

```
SEffectSet uLang::CFunctionType::GetEffects() const
```

AST · строки 1099–1099

```
1099 Возвращает _Effects
```

<a id="sym-1595520"></a>

## uLang::CFunctionType::IsClosed

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1100 · function

```
bool uLang::CFunctionType::IsClosed() const
```

AST · строки 1100–1100

```
1100 Возвращает _bClosed
```

<a id="sym-1595521"></a>

## uLang::CFunctionType::ImplicitlySpecialized

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1101 · function

```
bool uLang::CFunctionType::ImplicitlySpecialized() const
```

AST · строки 1101–1101

```
1101 Возвращает _bImplicitlySpecialized
```

<a id="sym-1595522"></a>

## uLang::CFunctionType::GetTypeVariables

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1102 · function

```
const TArray<const CTypeVariable * > & uLang::CFunctionType::GetTypeVariables() const
```

Границы Ctags · строки 1102–1102

```
1102 Возвращает _TypeVariables
```

<a id="sym-1595523"></a>

## uLang::CFunctionType::GetOrCreateParamType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1104 · prototype

```
UE_API const CTypeBase * uLang::CFunctionType::GetOrCreateParamType(CSemanticProgram &,CTupleType::ElementArray && ParamTypes)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592845)

<a id="sym-1595524"></a>

## uLang::CFunctionType::GetOrCreateParamType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1106 · prototype

```
UE_API const CTypeBase * uLang::CFunctionType::GetOrCreateParamType(CSemanticProgram &,CTupleType::ElementArray && ParamTypes,int32_t FirstNamedIndex)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592846)

<a id="sym-1595525"></a>

## uLang::CFunctionType::AsParamTypes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1108 · function

```
ParamTypes uLang::CFunctionType::AsParamTypes(CTypeBase const * const & Type)
```

AST · строки 1108–1115

```
1110 Если (const CTupleType* TupleType = Type->GetNormalType().AsNullable<CTupleType>())
1112   Возвращает ParamTypes(TupleType->GetElements())
1114 Возвращает SingletonRangeView(Type)
```

<a id="sym-1595526"></a>

## uLang::CFunctionType::GetParamTypes

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1117 · function

```
ParamTypes uLang::CFunctionType::GetParamTypes() const
```

Возвращает результат AsParamTypes с аргументами _ParamsType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1117–1120

```
1119 Возвращает AsParamTypes(_ParamsType)
```

<a id="sym-1595527"></a>

## uLang::CFunctionType::BuildTypeVariableCode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1122 · prototype

```
UE_API void uLang::CFunctionType::BuildTypeVariableCode(CUTF8StringBuilder & Builder,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592847)

<a id="sym-1595528"></a>

## uLang::CFunctionType::BuildTypeVariableCode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1123 · function

```
void uLang::CFunctionType::BuildTypeVariableCode(CUTF8StringBuilder & Builder,ETypeStringFlag Flag=ETypeStringFlag::Simple) const
```

AST · строки 1123–1127

```
1125 Объявляет — TArray<const CFlowType*> VisitedFlowTypes;
1126 Вызывает BuildTypeVariableCode(Builder, VisitedFlowTypes, false, Flag)
```

<a id="sym-1595529"></a>

## uLang::CFunctionType::BuildEffectAttributeCode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1129 · prototype

```
UE_API void uLang::CFunctionType::BuildEffectAttributeCode(CUTF8StringBuilder & Builder) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592848)

<a id="sym-1595530"></a>

## uLang::CFunctionType::BuildParameterBlockCode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1130 · prototype

```
UE_API void uLang::CFunctionType::BuildParameterBlockCode(CUTF8StringBuilder & Builder,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592849)

<a id="sym-1595531"></a>

## uLang::CFunctionType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1133 · prototype

```
UE_API CUTF8String uLang::CFunctionType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592850)

Комментарий исходника

```
CTypeBase interface.
```

<a id="sym-1595532"></a>

## uLang::CFunctionType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1135 · function

```
bool uLang::CFunctionType::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1135–1135

```
1135 Возвращает false
```

<a id="sym-1595533"></a>

## uLang::CFunctionType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1137 · function

```
bool uLang::CFunctionType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1137–1137

```
1137 Возвращает false
```

<a id="sym-1595534"></a>

## uLang::CFunctionType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1139 · function

```
bool uLang::CFunctionType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1139–1139

```
1139 Возвращает false
```

<a id="sym-1595535"></a>

## uLang::CFunctionType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1141 · function

```
bool uLang::CFunctionType::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1141–1141

```
1141 Возвращает false
```

<a id="sym-1595536"></a>

## uLang::CFunctionType::CanBeCalledFromPredicts

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1143 · prototype

```
UE_API bool uLang::CFunctionType::CanBeCalledFromPredicts() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592851)

<a id="sym-1595537"></a>

## uLang::FlipPolarity

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1156 · function

```
ETypePolarity uLang::FlipPolarity(ETypePolarity Polarity)
```

AST · строки 1156–1164

```
1158 Выбор ветви — switch (Polarity)
1160   Ветка ETypePolarity::Negative
1160     Возвращает ETypePolarity::Positive
1161   Ветка ETypePolarity::Positive
1161     Возвращает ETypePolarity::Negative
1162   Ветка default
1162     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1595538"></a>

## uLang::CFlowType::CFlowType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1169 · function

```
uLang::CFlowType::CFlowType(CSemanticProgram & Program,ETypePolarity Polarity,const CTypeBase * Child)
```

AST · строки 1169–1174

```
1170 Инициализирует — : CTypeBase(Program) , _Polarity(Polarity) , _Child(Child)
1173 Пустое тело функции.
```

<a id="sym-1595539"></a>

## uLang::CFlowType::Polarity

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1176 · prototype

```
UE_API ETypePolarity uLang::CFlowType::Polarity() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592855)

<a id="sym-1595540"></a>

## uLang::CFlowType::GetChild

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1178 · prototype

```
UE_API const CTypeBase * uLang::CFlowType::GetChild() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592856)

<a id="sym-1595541"></a>

## uLang::CFlowType::SetChild

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1180 · prototype

```
UE_API void uLang::CFlowType::SetChild(const CTypeBase *) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592857)

<a id="sym-1595542"></a>

## uLang::CFlowType::FlowEdges

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1182 · function

```
TSet<const CFlowType * > & uLang::CFlowType::FlowEdges() const
```

Границы Ctags · строки 1182–1185

```
1184 Возвращает _FlowEdges
```

<a id="sym-1595543"></a>

## uLang::CFlowType::AddFlowEdge

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1187 · prototype

```
UE_API void uLang::CFlowType::AddFlowEdge(const CFlowType *) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592858)

<a id="sym-1595544"></a>

## uLang::CFlowType::EmptyFlowEdges

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1189 · prototype

```
UE_API void uLang::CFlowType::EmptyFlowEdges() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592859)

<a id="sym-1595545"></a>

## uLang::CFlowType::GetNormalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1191 · prototype

```
UE_API const CNormalType & uLang::CFlowType::GetNormalType() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592868)

<a id="sym-1595546"></a>

## uLang::CFlowType::AsFlowType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1193 · function

```
CFlowType * uLang::CFlowType::AsFlowType()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1193–1193

```
1193 Возвращает this
```

<a id="sym-1595547"></a>

## uLang::CFlowType::AsFlowType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1195 · function

```
const CFlowType * uLang::CFlowType::AsFlowType() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1195–1195

```
1195 Возвращает this
```

<a id="sym-1595548"></a>

## uLang::CFlowType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1197 · prototype

```
UE_API CUTF8String uLang::CFlowType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592869)

<a id="sym-1595549"></a>

## uLang::CFlowType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1199 · function

```
bool uLang::CFlowType::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1199–1199

```
1199 Возвращает false
```

<a id="sym-1595550"></a>

## uLang::STypeVariableSubstitution::STypeVariableSubstitution

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1213 · function

```
uLang::STypeVariableSubstitution::STypeVariableSubstitution(const CTypeVariable * TypeVariable,const CTypeBase * NegativeType,const CTypeBase * PositiveType)
```

AST · строки 1213–1218

```
1214 Инициализирует — : _TypeVariable(TypeVariable) , _NegativeType(NegativeType) , _PositiveType(PositiveType)
1217 Пустое тело функции.
```

<a id="sym-1595551"></a>

## uLang::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1220 · function

```
bool uLang::operator ==(const STypeVariableSubstitution & Left,const STypeVariableSubstitution & Right)
```

AST · строки 1220–1226

```
1222 Возвращает Left._TypeVariable == Right._TypeVariable && Left._NegativeType == Right._NegativeType && Left._PositiveType == Right._PositiveType
```

<a id="sym-1595552"></a>

## uLang::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1228 · function

```
bool uLang::operator <(const STypeVariableSubstitution & Left,const STypeVariableSubstitution & Right)
```

AST · строки 1228–1249

```
1230 Если (Left._TypeVariable < Right._TypeVariable)
1232   Возвращает true
1234 Иначе
1234   Если (Right._TypeVariable < Left._TypeVariable)
1236     Возвращает false
1239 Если (Left._NegativeType < Right._NegativeType)
1241   Возвращает true
1243 Иначе
1243   Если (Right._NegativeType < Left._NegativeType)
1245     Возвращает false
1248 Возвращает Left._PositiveType < Right._PositiveType
```

<a id="sym-1595553"></a>

## uLang::SInstantiatedTypeVariable::SInstantiatedTypeVariable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1257 · function

```
uLang::SInstantiatedTypeVariable::SInstantiatedTypeVariable(const CTypeBase * NegativeType,const CTypeBase * PositiveType)
```

AST · строки 1257–1261

```
1258 Инициализирует — : _NegativeType(NegativeType) , _PositiveType(PositiveType)
1260 Пустое тело функции.
```

<a id="sym-1595554"></a>

## uLang::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1263 · function

```
bool uLang::operator ==(const SInstantiatedTypeVariable & Left,const SInstantiatedTypeVariable & Right)
```

AST · строки 1263–1268

```
1265 Возвращает Left._NegativeType == Right._NegativeType && Left._PositiveType == Right._PositiveType
```

<a id="sym-1595555"></a>

## uLang::CInstantiatedType::GetNormalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1275 · function

```
const CNormalType & uLang::CInstantiatedType::GetNormalType() const
```

Границы Ctags · строки 1275–1282

```
1277 Если (!_NormalType)
1279   Записывает в _NormalType значение &CreateNormalType()
1281 Возвращает *_NormalType
```

<a id="sym-1595556"></a>

## uLang::CInstantiatedType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1285 · function

```
CUTF8String uLang::CInstantiatedType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

AST · строки 1285–1288

```
1287 Возвращает GetNormalType().AsCodeRecursive(OuterPrecedence, VisitedFlowTypes, bLinkable, Flag)
```

<a id="sym-1595557"></a>

## uLang::CInstantiatedType::CInstantiatedType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1291 · function

```
uLang::CInstantiatedType::CInstantiatedType(CSemanticProgram & Program,ETypePolarity Polarity,TArray<STypeVariableSubstitution> Arguments)
```

AST · строки 1291–1296

```
1292 Инициализирует — : CTypeBase(Program) , _Polarity(Polarity) , _Substitutions(Move(Arguments))
1295 Пустое тело функции.
```

<a id="sym-1595558"></a>

## uLang::CInstantiatedType::~CInstantiatedType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1298 · prototype

```
uLang::CInstantiatedType::~CInstantiatedType()
```

Явное объявление · строки 1298–1298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1595559"></a>

## uLang::CInstantiatedType::CreateNormalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1300 · prototype

```
const CNormalType & uLang::CInstantiatedType::CreateNormalType() const
```

Явное объявление · строки 1300–1300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595560"></a>

## uLang::CInstantiatedType::GetPolarity

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1302 · function

```
ETypePolarity uLang::CInstantiatedType::GetPolarity() const
```

AST · строки 1302–1302

```
1302 Возвращает _Polarity
```

<a id="sym-1595561"></a>

## uLang::CInstantiatedType::GetSubstitutions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1304 · function

```
const TArray<STypeVariableSubstitution> & uLang::CInstantiatedType::GetSubstitutions() const
```

Границы Ctags · строки 1304–1304

```
1304 Возвращает _Substitutions
```

<a id="sym-1595562"></a>

## uLang::CNamedType::CNamedType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1319 · function

```
uLang::CNamedType::CNamedType(CSemanticProgram & Program,CSymbol Name,const CTypeBase * ValueType,bool HasDefault)
```

AST · строки 1319–1324

```
1320 Инициализирует — : CValueType(ETypeKind::Named, Program, ValueType) , _Name(Name) , _HasValue(HasDefault)
1323 Пустое тело функции.
```

<a id="sym-1595563"></a>

## uLang::CNamedType::GetName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1326 · function

```
CSymbol uLang::CNamedType::GetName() const
```

AST · строки 1326–1326

```
1326 Возвращает _Name
```

<a id="sym-1595564"></a>

## uLang::CNamedType::GetValueType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1328 · function

```
const CTypeBase * uLang::CNamedType::GetValueType() const
```

AST · строки 1328–1328

```
1328 Возвращает _ValueType
```

<a id="sym-1595565"></a>

## uLang::CNamedType::HasValue

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1330 · function

```
bool uLang::CNamedType::HasValue() const
```

AST · строки 1330–1330

```
1330 Возвращает _HasValue
```

<a id="sym-1595566"></a>

## uLang::CNamedType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1332 · prototype

```
UE_API CUTF8String uLang::CNamedType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592870)

<a id="sym-1595567"></a>

## uLang::CNamedType::ToTupleType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1334 · prototype

```
UE_API const CTupleType & uLang::CNamedType::ToTupleType() const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592871)

<a id="sym-1595568"></a>

## uLang::CNamedType::AsNamedType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1336 · function

```
CNamedType * uLang::CNamedType::AsNamedType()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1336–1336

```
1336 Возвращает this
```

<a id="sym-1595569"></a>

## uLang::CNamedType::AsNamedType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1338 · function

```
const CNamedType * uLang::CNamedType::AsNamedType() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1338–1338

```
1338 Возвращает this
```

<a id="sym-1595570"></a>

## uLang::CNamedType::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1346 · function

```
bool uLang::CNamedType::operator ==(const Key & Left,const Key & Right)
```

AST · строки 1346–1352

```
1348 Возвращает Left.Name == Right.Name && Left.ValueType == Right.ValueType && Left.HasValue == Right.HasValue
```

<a id="sym-1595571"></a>

## uLang::CNamedType::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1354 · function

```
bool uLang::CNamedType::operator !=(const Key & Left,const Key & Right)
```

AST · строки 1354–1360

```
1356 Возвращает Left.Name != Right.Name || Left.ValueType != Right.ValueType || Left.HasValue != Right.HasValue
```

<a id="sym-1595572"></a>

## uLang::CNamedType::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1362 · function

```
bool uLang::CNamedType::operator <(const Key & Left,const Key & Right)
```

AST · строки 1362–1381

```
1364 Если (Left.Name < Right.Name)
1366   Возвращает true
1368 Если (Right.Name < Left.Name)
1370   Возвращает false
1372 Если (Left.ValueType < Right.ValueType)
1374   Возвращает true
1376 Если (Right.ValueType < Left.ValueType)
1378   Возвращает false
1380 Возвращает Left.HasValue < Right.HasValue
```

<a id="sym-1595573"></a>

## uLang::CNamedType::operator Key

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1384 · function

```
uLang::CNamedType::operator Key() const
```

Границы Ctags · строки 1384–1387

```
1386 Возвращает {_Name, _ValueType, _HasValue}
```

<a id="sym-1595574"></a>

## uLang::CNamedType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1389 · function

```
bool uLang::CNamedType::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1389–1389

```
1389 Возвращает false
```

<a id="sym-1595575"></a>

## uLang::CNamedType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1391 · function

```
bool uLang::CNamedType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1391–1391

```
1391 Возвращает false
```

<a id="sym-1595576"></a>

## uLang::CNamedType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1393 · function

```
bool uLang::CNamedType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1393–1393

```
1393 Возвращает false
```

<a id="sym-1595577"></a>

## uLang::CNamedType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1395 · function

```
bool uLang::CNamedType::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1395–1395

```
1395 Возвращает false
```

<a id="sym-1595578"></a>

## uLang::CIntType::CIntType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1407 · function

```
uLang::CIntType::CIntType(CSemanticProgram & Program,const FIntOrNegativeInfinity & Min,const FIntOrPositiveInfinity & Max)
```

AST · строки 1407–1412

```
1408 Инициализирует — : CNormalType(StaticTypeKind, Program) , _MinInclusive(Min) , _MaxInclusive(Max)
1411 Пустое тело функции.
```

<a id="sym-1595579"></a>

## uLang::CIntType::GetMin

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1414 · function

```
const FIntOrNegativeInfinity & uLang::CIntType::GetMin() const
```

Границы Ctags · строки 1414–1414

```
1414 Возвращает _MinInclusive
```

<a id="sym-1595580"></a>

## uLang::CIntType::GetMax

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1415 · function

```
const FIntOrPositiveInfinity & uLang::CIntType::GetMax() const
```

Границы Ctags · строки 1415–1415

```
1415 Возвращает _MaxInclusive
```

<a id="sym-1595581"></a>

## uLang::CIntType::IsInhabitable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1417 · function

```
bool uLang::CIntType::IsInhabitable() const
```

AST · строки 1417–1417

```
1417 Возвращает GetMin() <= GetMax()
```

<a id="sym-1595582"></a>

## uLang::CIntType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1419 · prototype

```
UE_API CUTF8String uLang::CIntType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592852)

<a id="sym-1595583"></a>

## uLang::CIntType::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1421 · function

```
EComparability uLang::CIntType::GetComparability() const
```

AST · строки 1421–1421

```
1421 Возвращает EComparability::ComparableAndHashable
```

<a id="sym-1595584"></a>

## uLang::CIntType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1423 · function

```
bool uLang::CIntType::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1423–1423

```
1423 Возвращает true
```

<a id="sym-1595585"></a>

## uLang::CIntType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1424 · function

```
bool uLang::CIntType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1424–1424

```
1424 Возвращает false
```

<a id="sym-1595586"></a>

## uLang::CIntType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1425 · function

```
bool uLang::CIntType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1425–1425

```
1425 Возвращает false
```

<a id="sym-1595587"></a>

## uLang::CIntType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1427 · function

```
bool uLang::CIntType::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1427–1427

```
1427 Возвращает true
```

<a id="sym-1595588"></a>

## uLang::CIntType::CanBePredictsVarDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1428 · function

```
bool uLang::CIntType::CanBePredictsVarDataType() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1428–1428

```
1428 Возвращает true
```

<a id="sym-1595589"></a>

## uLang::CIntType::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1435 · function

```
bool uLang::CIntType::operator ==(const Key & Left,const Key & Right)
```

AST · строки 1435–1439

```
1437 Возвращает (Left._MinInclusive == Right._MinInclusive) && (Left._MaxInclusive == Right._MaxInclusive)
```

<a id="sym-1595590"></a>

## uLang::CIntType::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1441 · function

```
bool uLang::CIntType::operator !=(const Key & Left,const Key & Right)
```

AST · строки 1441–1445

```
1443 Возвращает (Left._MinInclusive != Right._MinInclusive) || (Left._MaxInclusive != Right._MaxInclusive)
```

<a id="sym-1595591"></a>

## uLang::CIntType::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1447 · function

```
bool uLang::CIntType::operator <(const Key & Left,const Key & Right)
```

AST · строки 1447–1459

```
1449 Если (Left._MinInclusive < Right._MinInclusive)
1451   Возвращает true
1453 Иначе
1453   Если (Right._MinInclusive < Left._MinInclusive)
1455     Возвращает false
1458 Возвращает Left._MaxInclusive < Right._MaxInclusive
```

<a id="sym-1595592"></a>

## uLang::CIntType::operator Key

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1462 · function

```
uLang::CIntType::operator Key() const
```

Границы Ctags · строки 1462–1465

```
1464 Возвращает { _MinInclusive, _MaxInclusive }
```

<a id="sym-1595593"></a>

## uLang::CFloatType::CFloatType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1479 · function

```
uLang::CFloatType::CFloatType(CSemanticProgram & Program,double Min,double Max,int64_t MinRanking,int64_t MaxRanking)
```

AST · строки 1479–1486

```
1480 Инициализирует — : CNormalType(StaticTypeKind, Program) , _MinInclusive(Min) , _MaxInclusive(Max) , _MinRanking(MinRanking) , _MaxRanking(MaxRanking)
1485 Пустое тело функции.
```

<a id="sym-1595594"></a>

## uLang::CFloatType::GetMin

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1488 · function

```
double uLang::CFloatType::GetMin() const
```

AST · строки 1488–1488

```
1488 Возвращает _MinInclusive
```

<a id="sym-1595595"></a>

## uLang::CFloatType::GetMax

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1489 · function

```
double uLang::CFloatType::GetMax() const
```

AST · строки 1489–1489

```
1489 Возвращает _MaxInclusive
```

<a id="sym-1595596"></a>

## uLang::CFloatType::MinRanking

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1490 · function

```
int64_t uLang::CFloatType::MinRanking() const
```

AST · строки 1490–1490

```
1490 Возвращает _MinRanking
```

<a id="sym-1595597"></a>

## uLang::CFloatType::MaxRanking

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1491 · function

```
int64_t uLang::CFloatType::MaxRanking() const
```

AST · строки 1491–1491

```
1491 Возвращает _MaxRanking
```

<a id="sym-1595598"></a>

## uLang::CFloatType::IsInhabitable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1493 · function

```
bool uLang::CFloatType::IsInhabitable() const
```

Результат определяет оператор <= для левого операнда _MinRanking и правого операнда _MaxRanking.

AST · строки 1493–1493

```
1493 Возвращает _MinRanking <= _MaxRanking
```

<a id="sym-1595599"></a>

## uLang::CFloatType::IsIntrinsicFloatType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1494 · function

```
bool uLang::CFloatType::IsIntrinsicFloatType() const
```

AST · строки 1494–1494

```
1494 Возвращает std::isnan(GetMax()) && GetMin() == -INFINITY
```

<a id="sym-1595600"></a>

## uLang::CFloatType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1497 · prototype

```
UE_API CUTF8String uLang::CFloatType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

[Разбор связанной реализации](symbols-1593.md#sym-1592853)

Комментарий исходника

```
The only reason we preserve the "original" doubles is for AsCode.
```

<a id="sym-1595601"></a>

## uLang::CFloatType::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1499 · function

```
EComparability uLang::CFloatType::GetComparability() const
```

AST · строки 1499–1499

```
1499 Возвращает EComparability::ComparableAndHashable
```

<a id="sym-1595602"></a>

## uLang::CFloatType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1500 · function

```
bool uLang::CFloatType::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1500–1500

```
1500 Возвращает true
```

<a id="sym-1595603"></a>

## uLang::CFloatType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1501 · function

```
bool uLang::CFloatType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1501–1501

```
1501 Возвращает false
```

<a id="sym-1595604"></a>

## uLang::CFloatType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1502 · function

```
bool uLang::CFloatType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1502–1502

```
1502 Возвращает false
```

<a id="sym-1595605"></a>

## uLang::CFloatType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1504 · function

```
bool uLang::CFloatType::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1504–1504

```
1504 Возвращает true
```

<a id="sym-1595606"></a>

## uLang::CFloatType::CanBePredictsVarDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1505 · function

```
bool uLang::CFloatType::CanBePredictsVarDataType() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1505–1505

```
1505 Возвращает true
```

<a id="sym-1595607"></a>

## uLang::CFloatType::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1512 · function

```
bool uLang::CFloatType::operator ==(const Key & Left,const Key & Right)
```

AST · строки 1512–1516

```
1514 Возвращает (Left._MinRanking == Right._MinRanking) && (Left._MaxRanking == Right._MaxRanking)
```

<a id="sym-1595608"></a>

## uLang::CFloatType::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1518 · function

```
bool uLang::CFloatType::operator !=(const Key & Left,const Key & Right)
```

AST · строки 1518–1522

```
1520 Возвращает (Left._MinRanking != Right._MinRanking) || (Left._MaxRanking != Right._MaxRanking)
```

<a id="sym-1595609"></a>

## uLang::CFloatType::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1524 · function

```
bool uLang::CFloatType::operator <(const Key & Left,const Key & Right)
```

AST · строки 1524–1536

```
1526 Если (Left._MinRanking < Right._MinRanking)
1528   Возвращает true
1530 Иначе
1530   Если (Right._MinRanking < Left._MinRanking)
1532     Возвращает false
1535 Возвращает Left._MaxRanking < Right._MaxRanking
```

<a id="sym-1595610"></a>

## uLang::CFloatType::operator Key

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1539 · function

```
uLang::CFloatType::operator Key() const
```

Границы Ctags · строки 1539–1542

```
1541 Возвращает { _MinRanking, _MaxRanking }
```

<a id="sym-1595611"></a>

## uLang::CTypeBase::CUniqueTupleTypeWithPointeeEquality::CUniqueTupleTypeWithPointeeEquality

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1554 · function

```
uLang::CTypeBase::CUniqueTupleTypeWithPointeeEquality::CUniqueTupleTypeWithPointeeEquality(CtorArgsType &&...CtorArgs)
```

AST · строки 1554–1556

```
1554 Инициализирует — : Payload(TUPtr<CTupleType>::New(uLang::ForwardArg<CtorArgsType>(CtorArgs)...))
1555 Пустое тело функции.
```

<a id="sym-1595612"></a>

## uLang::CTypeBase::CUniqueTupleTypeWithPointeeEquality::operator CTupleType&

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1558 · function

```
uLang::CTypeBase::CUniqueTupleTypeWithPointeeEquality::operator CTupleType&() const
```

Границы Ctags · строки 1558–1561

```
1560 Возвращает *Payload
```

<a id="sym-1595613"></a>

## uLang::CTypeBase::CUniqueTupleTypeWithPointeeEquality::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1563 · function

```
bool uLang::CTypeBase::CUniqueTupleTypeWithPointeeEquality::operator ==(const CUniqueTupleTypeWithPointeeEquality & Other) const
```

AST · строки 1563–1568

```
1565 Возвращает Other.Payload->GetElements() == Payload->GetElements() && Other.Payload->GetFirstNamedIndex() == Payload->GetFirstNamedIndex()
```

<a id="sym-1595614"></a>

## uLang::CTypeBase::GetTypeHash

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1570 · function

```
uint32_t uLang::CTypeBase::GetTypeHash(const CUniqueTupleTypeWithPointeeEquality & TupleType)
```

AST · строки 1570–1580

```
1572 Объявляет — uint32_t SmooshedHash = TupleType.Payload->GetFirstNamedIndex();
1574 Перебор — for (const CTypeBase* const Element : TupleType.Payload->GetElements())
1576   Записывает в SmooshedHash значение HashCombineFast(SmooshedHash, GetTypeHash(Element))
1579 Возвращает SmooshedHash
```

<a id="sym-1595615"></a>

## uLang::CTypeBase::CUniqueFunctionTypeWithPointeeEquality::CUniqueFunctionTypeWithPointeeEquality

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1589 · function

```
uLang::CTypeBase::CUniqueFunctionTypeWithPointeeEquality::CUniqueFunctionTypeWithPointeeEquality(CtorArgsType &&...CtorArgs)
```

AST · строки 1589–1591

```
1589 Инициализирует — : Payload(TUPtr<CFunctionType>::New(uLang::ForwardArg<CtorArgsType>(CtorArgs)...))
1590 Пустое тело функции.
```

<a id="sym-1595616"></a>

## uLang::CTypeBase::CUniqueFunctionTypeWithPointeeEquality::operator CFunctionType&

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1593 · function

```
uLang::CTypeBase::CUniqueFunctionTypeWithPointeeEquality::operator CFunctionType&() const
```

Границы Ctags · строки 1593–1596

```
1595 Возвращает *Payload
```

<a id="sym-1595617"></a>

## uLang::CTypeBase::CUniqueFunctionTypeWithPointeeEquality::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1598 · function

```
bool uLang::CTypeBase::CUniqueFunctionTypeWithPointeeEquality::operator ==(const CUniqueFunctionTypeWithPointeeEquality & Other) const
```

AST · строки 1598–1607

```
1600 Возвращает Other.Payload->GetEffects() == Payload->GetEffects() && Other.Payload->IsClosed() == Payload->IsClosed() && &Other.Payload->GetParamsType() == &Payload->GetParamsType() && &Other.Payload->GetReturnType() == &Payload->GetReturnType() && Other.Payload->GetTypeVariables() == Payload->GetTypeVariables() && Other.Payload->ImplicitlySpecialized() == Payload->ImplicitlySpecialized()
```

<a id="sym-1595618"></a>

## uLang::CTypeBase::GetTypeHash

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1609 · function

```
uint32_t uLang::CTypeBase::GetTypeHash(const CUniqueFunctionTypeWithPointeeEquality & FunctionType)
```

AST · строки 1609–1628

```
1611 Объявляет — const uint32_t Hashes[] = { GetTypeHash(FunctionType.Payload->GetEffects()), GetTypeHash(FunctionType.Payload->IsClosed()), GetTypeHash(&FunctionType.Payload->GetParamsType()), GetTypeHash(&FunctionType.Payload->GetReturnType()), GetTypeHash(FunctionType.Payload->GetTypeVariables()), GetTypeHash(FunctionType.Payload->ImplicitlySpecialized()), };
1620 Объявляет — uint32_t SmooshedHash = 0;
1622 Перебор — for (const uint32_t Hash : Hashes)
1624   Записывает в SmooshedHash значение HashCombineFast(SmooshedHash, Hash)
1627 Возвращает SmooshedHash
```

<a id="sym-1595619"></a>

## uLang::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1640 · function

```
bool uLang::operator ==(const TPair & Left,const TPair & Right)
```

AST · строки 1640–1643

```
1642 Возвращает Left.First == Right.First && Left.Second == Right.Second
```

<a id="sym-1595620"></a>

## uLang::operator <

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1651 · function

```
bool uLang::operator <(const STypeVariablePolarity & Left,const STypeVariablePolarity & Right)
```

AST · строки 1651–1662

```
1653 Если (Left.TypeVariable < Right.TypeVariable)
1655   Возвращает true
1657 Если (Right.TypeVariable < Left.TypeVariable)
1659   Возвращает false
1661 Возвращает Left.Polarity < Right.Polarity
```

<a id="sym-1595621"></a>

## uLang::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1672 · function

```
bool uLang::operator ==(const SNormalTypePolarity & Left,const SNormalTypePolarity & Right)
```

AST · строки 1672–1675

```
1674 Возвращает Left.NormalType == Right.NormalType && Left.Polarity == Right.Polarity
```

<a id="sym-1595622"></a>

## uLang::SemanticTypeUtils::AsSingleClass

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1683 · prototype

```
const CClass * uLang::SemanticTypeUtils::AsSingleClass(const CNormalType & NegativeType,const CNormalType & PositiveType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592872)

<a id="sym-1595623"></a>

## uLang::SemanticTypeUtils::AsSingleInterface

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1685 · prototype

```
const CInterface * uLang::SemanticTypeUtils::AsSingleInterface(const CNormalType & NegativeType,const CNormalType & PositiveType)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592873)

<a id="sym-1595624"></a>

## uLang::SemanticTypeUtils::Instantiate

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1687 · prototype

```
TArray<STypeVariableSubstitution> uLang::SemanticTypeUtils::Instantiate(const TArray<const CTypeVariable * > & TypeVariables,const uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592880)

<a id="sym-1595625"></a>

## uLang::SemanticTypeUtils::Substitute

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1689 · prototype

```
const CTypeBase * uLang::SemanticTypeUtils::Substitute(const CTypeBase &,ETypePolarity Polarity,const TArray<STypeVariableSubstitution> & InstTypeVariables)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592875)

<a id="sym-1595626"></a>

## uLang::SemanticTypeUtils::Instantiate

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1691 · prototype

```
const CFunctionType * uLang::SemanticTypeUtils::Instantiate(const CFunctionType * FunctionType,const uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592881)

<a id="sym-1595627"></a>

## uLang::SemanticTypeUtils::Canonicalize

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1696 · prototype

```
const CTypeBase & uLang::SemanticTypeUtils::Canonicalize(const CTypeBase &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592893)

Комментарий исходника

```
Replace all types with equivalent representations with a single
canonical type - the type used when emitting code.  In particular,
type variables are erased.
```

<a id="sym-1595628"></a>

## uLang::SemanticTypeUtils::Canonicalize

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1698 · prototype

```
const CTypeBase & uLang::SemanticTypeUtils::Canonicalize(const CTypeBase &,ETypePolarity)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592894)

<a id="sym-1595629"></a>

## uLang::SemanticTypeUtils::Canonicalize

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1700 · prototype

```
const CFunctionType & uLang::SemanticTypeUtils::Canonicalize(const CFunctionType &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592897)

<a id="sym-1595630"></a>

## uLang::SemanticTypeUtils::Canonicalize

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1702 · prototype

```
const CFunctionType & uLang::SemanticTypeUtils::Canonicalize(const CFunctionType &,ETypePolarity)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592898)

<a id="sym-1595631"></a>

## uLang::SemanticTypeUtils::Canonicalize

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1704 · prototype

```
const CTupleType & uLang::SemanticTypeUtils::Canonicalize(const CTupleType &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592895)

<a id="sym-1595632"></a>

## uLang::SemanticTypeUtils::Canonicalize

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1706 · prototype

```
const CTupleType & uLang::SemanticTypeUtils::Canonicalize(const CTupleType &,ETypePolarity)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592896)

<a id="sym-1595633"></a>

## uLang::SemanticTypeUtils::AsPolarity

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1708 · prototype

```
const CTypeBase & uLang::SemanticTypeUtils::AsPolarity(const CTypeBase &,const TArray<SInstantiatedTypeVariable> &,ETypePolarity)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592905)

<a id="sym-1595634"></a>

## uLang::SemanticTypeUtils::AsPositive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1709 · prototype

```
const CTypeBase & uLang::SemanticTypeUtils::AsPositive(const CTypeBase &,const TArray<SInstantiatedTypeVariable> &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592906)

<a id="sym-1595635"></a>

## uLang::SemanticTypeUtils::AsNegative

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1710 · prototype

```
const CTypeBase & uLang::SemanticTypeUtils::AsNegative(const CTypeBase &,const TArray<SInstantiatedTypeVariable> &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592907)

<a id="sym-1595636"></a>

## uLang::SemanticTypeUtils::Constrain

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1713 · prototype

```
bool uLang::SemanticTypeUtils::Constrain(const CTypeBase * PositiveType1,const CTypeBase * NegativeType2,const uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592957)

Комментарий исходника

```
Constrain `PositiveType1` to be a subtype of `NegativeType2`
```

<a id="sym-1595637"></a>

## uLang::SemanticTypeUtils::IsSubtype

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1716 · prototype

```
bool uLang::SemanticTypeUtils::IsSubtype(const CTypeBase * PositiveType1,const CTypeBase * PositiveType2,const uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592958)

Комментарий исходника

```
Determine if `PositiveType1` is a subtype of `PositiveType2`
```

<a id="sym-1595638"></a>

## uLang::SemanticTypeUtils::IsEquivalent

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1719 · prototype

```
bool uLang::SemanticTypeUtils::IsEquivalent(const CTypeBase * PositiveType1,const CTypeBase * PositiveType2,const uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592959)

Комментарий исходника

```
Determine if `PositiveType1` is equivalent to `PositiveType2`
```

<a id="sym-1595639"></a>

## uLang::SemanticTypeUtils::Matches

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1722 · prototype

```
bool uLang::SemanticTypeUtils::Matches(const CTypeBase * PositiveType1,const CTypeBase * NegativeType2,const uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592960)

Комментарий исходника

```
Determine if argument `PositiveType1` is a match for parameter `NegativeType2`
```

<a id="sym-1595640"></a>

## uLang::SemanticTypeUtils::SkipIdentityFlowType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1724 · prototype

```
const CTypeBase & uLang::SemanticTypeUtils::SkipIdentityFlowType(const CFlowType &,ETypePolarity,const uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592964)

<a id="sym-1595641"></a>

## uLang::SemanticTypeUtils::SkipIdentityFlowType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1726 · prototype

```
const CTypeBase & uLang::SemanticTypeUtils::SkipIdentityFlowType(const CTypeBase &,ETypePolarity,const uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592965)

<a id="sym-1595642"></a>

## uLang::SemanticTypeUtils::SkipEmptyFlowType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1728 · prototype

```
const CTypeBase & uLang::SemanticTypeUtils::SkipEmptyFlowType(const CTypeBase &)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592966)

<a id="sym-1595643"></a>

## uLang::SemanticTypeUtils::Join

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1731 · prototype

```
const CTypeBase * uLang::SemanticTypeUtils::Join(const CTypeBase * Type1,const CTypeBase * Type2,const uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592979)

Комментарий исходника

```
Compute the join of Type1 and Type2: the "least" type that contains all values contained by either Type1 or Type2.
```

<a id="sym-1595644"></a>

## uLang::SemanticTypeUtils::Meet

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1734 · prototype

```
const CTypeBase * uLang::SemanticTypeUtils::Meet(const CTypeBase * Type1,const CTypeBase * Type2,const uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1593.md#sym-1592990)

Комментарий исходника

```
Compute the meet of Type1 and Type2: the "greatest" type that contains only values contained by both Type1 and Type2.
```

<a id="sym-1595645"></a>

## uLang::SemanticTypeUtils::AreDomainsDistinct

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1737 · prototype

```
bool uLang::SemanticTypeUtils::AreDomainsDistinct(const CTypeBase * DomainType1,const CTypeBase * DomainType2,const uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593013)

Комментарий исходника

```
Determine whether there two types are distinct; i.e. that there are no values that are members of both types.
```

<a id="sym-1595646"></a>

## uLang::SemanticTypeUtils::IsUnknownType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1739 · prototype

```
bool uLang::SemanticTypeUtils::IsUnknownType(const CTypeBase * Type)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593015)

<a id="sym-1595647"></a>

## uLang::SemanticTypeUtils::IsAttributeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1741 · prototype

```
bool uLang::SemanticTypeUtils::IsAttributeType(const CTypeBase * Type)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593016)

<a id="sym-1595648"></a>

## uLang::SemanticTypeUtils::ForEachType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1743 · prototype

```
void uLang::SemanticTypeUtils::ForEachType(const CTypeBase *,ETypePolarity,const TFunction<void (const CTypeBase *,ETypePolarity)> &)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593017)

<a id="sym-1595649"></a>

## uLang::SemanticTypeUtils::ForEachTypeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1747 · prototype

```
void uLang::SemanticTypeUtils::ForEachTypeRecursive(TArray<TPair<const CTypeBase *,ETypePolarity>> & Visited,const CTypeBase *,ETypePolarity,const TFunction<void (const CTypeBase *,ETypePolarity)> &)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593020)

<a id="sym-1595650"></a>

## uLang::SemanticTypeUtils::ForEachTypeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1752 · prototype

```
void uLang::SemanticTypeUtils::ForEachTypeRecursive(const CTypeBase *,ETypePolarity,const TFunction<void (const CTypeBase *,ETypePolarity)> &)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593021)

<a id="sym-1595651"></a>

## uLang::SemanticTypeUtils::VisitAllDefinitions

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1756 · prototype

```
void uLang::SemanticTypeUtils::VisitAllDefinitions(const CTypeBase * Type,const CAstPackage * VisitorPackage,const TFunction<void (const CDefinition &,const CSymbol &)> & Functor)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593022)

<a id="sym-1595652"></a>

## uLang::SemanticTypeUtils::ForEachDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1761 · prototype

```
void uLang::SemanticTypeUtils::ForEachDataType(const CTypeBase *,const TFunction<void (const CTypeBase *)> &)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593023)

Комментарий исходника

```
Apply a function to each immediately possibly contained value's type.
Note for `CFunctionType`, the function is not applied, as values of a
given function type do not contain parameter or result values.
```

<a id="sym-1595653"></a>

## uLang::SemanticTypeUtils::ForEachDataTypeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1765 · prototype

```
void uLang::SemanticTypeUtils::ForEachDataTypeRecursive(const CTypeBase *,const TFunction<void (const CTypeBase *)> &)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593026)

Комментарий исходника

```
`ForEachDataType`, but recursive, and depth-first, top-down, including
the immediately passed type.
```

<a id="sym-1595654"></a>

## uLang::SemanticTypeUtils::IsStringType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1768 · function

```
bool uLang::SemanticTypeUtils::IsStringType(const CNormalType & NormalType)
```

AST · строки 1768–1772

```
1770 Возвращает NormalType.IsA<CArrayType>() && NormalType.AsChecked<CArrayType>().IsStringType()
```

<a id="sym-1595655"></a>

## uLang::SemanticTypeUtils::IsMessageType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1775 · prototype

```
bool uLang::SemanticTypeUtils::IsMessageType(const CTypeBase *,uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593029)

Комментарий исходника

```
Returns whether the type is a localizable message type
```

<a id="sym-1595656"></a>

## uLang::SemanticTypeUtils::IsAgentTypeExclusive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1778 · prototype

```
bool uLang::SemanticTypeUtils::IsAgentTypeExclusive(const CTypeBase * Type)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593032)

Комментарий исходника

```
Returns whether the type is agent
```

<a id="sym-1595657"></a>

## uLang::SemanticTypeUtils::IsLeaderboardType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1781 · prototype

```
bool uLang::SemanticTypeUtils::IsLeaderboardType(const CTypeBase *,uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593030)

Комментарий исходника

```
Returns whether the type is a leaderboard type
```

<a id="sym-1595658"></a>

## uLang::SemanticTypeUtils::IsEntitlementType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1784 · prototype

```
bool uLang::SemanticTypeUtils::IsEntitlementType(const CTypeBase *,uint32_t UploadedAtFnVersion)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593031)

Комментарий исходника

```
Returns whether the type is an entitlement type
```

<a id="sym-1595659"></a>

## uLang::SemanticTypeUtils::IsEditableToCMessage

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1797 · prototype

```
const char * uLang::SemanticTypeUtils::IsEditableToCMessage(EIsEditable IsEditable)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593028)

<a id="sym-1595660"></a>

## uLang::SemanticTypeUtils::IsEditableType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1798 · prototype

```
EIsEditable uLang::SemanticTypeUtils::IsEditableType(const uLang::CTypeBase * Type,const CAstPackage * ContextPackage)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593033)

<a id="sym-1595661"></a>

## uLang::SemanticTypeUtils::IsEditableClassType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1799 · prototype

```
EIsEditable uLang::SemanticTypeUtils::IsEditableClassType(const uLang::CTypeBase * Type)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593034)

<a id="sym-1595662"></a>

## uLang::SemanticTypeUtils::RemovePointer

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1801 · prototype

```
const CTypeBase * uLang::SemanticTypeUtils::RemovePointer(const CTypeBase * Type,ETypePolarity Polarity)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593035)

<a id="sym-1595663"></a>

## uLang::SemanticTypeUtils::RemoveReference

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1802 · prototype

```
const CTypeBase * uLang::SemanticTypeUtils::RemoveReference(const CTypeBase * Type,ETypePolarity Polarity)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593036)

<a id="sym-1595664"></a>

## uLang::SemanticTypeUtils::StripCastableAndConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1803 · prototype

```
const CTypeBase & uLang::SemanticTypeUtils::StripCastableAndConcrete(const CTypeBase &,ETypeConstraintFlags &)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593037)

<a id="sym-1595665"></a>

## uLang::SemanticTypeUtils::StripVariableAndConstraints

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1804 · prototype

```
const CNormalType & uLang::SemanticTypeUtils::StripVariableAndConstraints(const CNormalType &)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593038)

<a id="sym-1595666"></a>

## uLang::SemanticTypeUtils::StripVariableAndConstraints

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1805 · prototype

```
const CNormalType & uLang::SemanticTypeUtils::StripVariableAndConstraints(const CNormalType &,ETypeConstraintFlags & OutConstraintFlags)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593039)

<a id="sym-1595667"></a>

## uLang::SemanticTypeUtils::EnclosingClassOfDataDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1806 · prototype

```
CClassDefinition * uLang::SemanticTypeUtils::EnclosingClassOfDataDefinition(const CDataDefinition * Def)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593040)

<a id="sym-1595668"></a>

## uLang::SemanticTypeUtils::DecayReference

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1808 · prototype

```
const CTypeBase * uLang::SemanticTypeUtils::DecayReference(const CTypeBase *)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593041)

<a id="sym-1595669"></a>

## uLang::SemanticTypeUtils::DecayReference

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1809 · prototype

```
const CTypeBase * uLang::SemanticTypeUtils::DecayReference(const CTypeBase &)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593042)

<a id="sym-1595670"></a>

## uLang::SemanticTypeUtils::FillTypeVariablePolarities

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1811 · prototype

```
void uLang::SemanticTypeUtils::FillTypeVariablePolarities(const CTypeBase *,ETypePolarity,STypeVariablePolarities &)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593044)

<a id="sym-1595671"></a>

## uLang::SemanticTypeUtils::FillTypeVariablePolaritiesImpl

Source/Runtime/VerseCompiler/Public/uLang/Semantics/SemanticTypes.h, строка 1815 · prototype

```
void uLang::SemanticTypeUtils::FillTypeVariablePolaritiesImpl(const CTypeBase *,ETypePolarity,STypeVariablePolarities &,TArray<SNormalTypePolarity> & Visited)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593043)

<a id="sym-1595672"></a>

## uLang::SSignature::SSignature

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 22 · function

```
uLang::SSignature::SSignature(const CFunctionType & FunctionType,ParamDefinitions && Params)
```

AST · строки 22–25

```
23 Инициализирует — : _FunctionType(&FunctionType) , _Params(Move(Params))
25 Пустое тело функции.
```

<a id="sym-1595673"></a>

## uLang::SSignature::SSignature

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 29 · prototype

```
uLang::SSignature::SSignature()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1595674"></a>

## uLang::SSignature::SetFunctionType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 31 · function

```
void uLang::SSignature::SetFunctionType(const CFunctionType * FunctionType)
```

Выполняет присваивание _FunctionType из FunctionType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в _FunctionType значение FunctionType
```

<a id="sym-1595675"></a>

## uLang::SSignature::SetParams

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 32 · function

```
void uLang::SSignature::SetParams(ParamDefinitions && Params)
```

AST · строки 32–32

```
32 Записывает в _Params значение Move(Params)
```

<a id="sym-1595676"></a>

## uLang::SSignature::EmptyParams

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 33 · function

```
void uLang::SSignature::EmptyParams()
```

Передаёт управление _Params.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает _Params.Empty()
```

<a id="sym-1595677"></a>

## uLang::SSignature::HasParams

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 35 · function

```
bool uLang::SSignature::HasParams() const
```

AST · строки 35–38

```
37 Возвращает !_Params.IsEmpty()
```

<a id="sym-1595678"></a>

## uLang::SSignature::NumParams

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 40 · function

```
int32_t uLang::SSignature::NumParams() const
```

Возвращает результат _Params.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает _Params.Num()
```

<a id="sym-1595679"></a>

## uLang::SSignature::GetParams

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 45 · function

```
const ParamDefinitions & uLang::SSignature::GetParams() const
```

Границы Ctags · строки 45–48

```
47 Возвращает _Params
```

<a id="sym-1595680"></a>

## uLang::SSignature::GetParamType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 50 · function

```
const CTypeBase * uLang::SSignature::GetParamType(int32_t ParamIndex) const
```

AST · строки 50–58

```
52 Объявляет — const CTypeBase& ParamsType = _FunctionType->GetParamsType();
53 Если (const CTupleType* TupleParamsType = ParamsType.GetNormalType().AsNullable<CTupleType>())
55   Возвращает (*TupleParamsType)[ParamIndex]
57 Возвращает &ParamsType
```

<a id="sym-1595681"></a>

## uLang::SSignature::GetParamsType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 60 · function

```
const CTypeBase * uLang::SSignature::GetParamsType() const
```

AST · строки 60–65

```
62 Возвращает ULANG_ENSUREF(_FunctionType, "Querying for a params type, when the function type has not been set.") ? &_FunctionType->GetParamsType() : nullptr
```

<a id="sym-1595682"></a>

## uLang::SSignature::GetReturnType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 67 · function

```
const CTypeBase * uLang::SSignature::GetReturnType() const
```

AST · строки 67–72

```
69 Возвращает ULANG_ENSUREF(_FunctionType, "Querying for a return type, when the function type has not been set.") ? &_FunctionType->GetReturnType() : nullptr
```

<a id="sym-1595683"></a>

## uLang::SSignature::GetFunctionType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 74 · function

```
const CFunctionType * uLang::SSignature::GetFunctionType() const
```

AST · строки 74–77

```
76 Возвращает _FunctionType
```

<a id="sym-1595684"></a>

## uLang::SSignature::GetEffects

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 79 · function

```
SEffectSet uLang::SSignature::GetEffects() const
```

AST · строки 79–82

```
81 Возвращает ULANG_ENSUREF(_FunctionType, "Querying for function type flags, when the function type has not been set.") ? _FunctionType->GetEffects() : EffectSets::FunctionDefault
```

<a id="sym-1595685"></a>

## uLang::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 84 · function

```
bool uLang::operator ==(const SSignature & Left,const SSignature & Right)
```

AST · строки 84–87

```
86 Возвращает Left._FunctionType == Right._FunctionType && Left._Params == Right._Params
```

<a id="sym-1595686"></a>

## uLang::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Semantics/Signature.h, строка 89 · function

```
bool uLang::operator !=(const SSignature & Left,const SSignature & Right)
```

AST · строки 89–92

```
91 Возвращает !(Left == Right)
```

<a id="sym-1595687"></a>

## uLang::CAliasType::CAliasType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 22 · function

```
uLang::CAliasType::CAliasType(CTypeAlias & Definition,const CTypeBase * AliasedType)
```

AST · строки 22–23

```
22 Инициализирует — : CTypeBase(AliasedType->GetProgram()), _Definition(Definition), _AliasedType(AliasedType)
23 Пустое тело функции.
```

<a id="sym-1595688"></a>

## uLang::CAliasType::GetDefinition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 25 · function

```
CTypeAlias & uLang::CAliasType::GetDefinition() const
```

Границы Ctags · строки 25–25

```
25 Возвращает _Definition
```

<a id="sym-1595689"></a>

## uLang::CAliasType::GetAliasedType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 26 · function

```
const CTypeBase * uLang::CAliasType::GetAliasedType() const
```

AST · строки 26–26

```
26 Возвращает _AliasedType
```

<a id="sym-1595690"></a>

## uLang::CAliasType::GetNormalType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 29 · function

```
const CNormalType & uLang::CAliasType::GetNormalType() const
```

Возвращает результат _AliasedType->GetNormalType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–32

```
31 Возвращает _AliasedType->GetNormalType()
```

<a id="sym-1595691"></a>

## uLang::CAliasType::AsAliasType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 34 · function

```
const CAliasType * uLang::CAliasType::AsAliasType() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 34–37

```
36 Возвращает this
```

<a id="sym-1595692"></a>

## uLang::CAliasType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 39 · function

```
bool uLang::CAliasType::CanBeCustomAccessorDataType() const
```

Возвращает результат _AliasedType->CanBeCustomAccessorDataType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает _AliasedType->CanBeCustomAccessorDataType()
```

<a id="sym-1595693"></a>

## uLang::CAliasType::CanBePredictsVarDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 40 · function

```
bool uLang::CAliasType::CanBePredictsVarDataType() const
```

Возвращает результат _AliasedType->CanBePredictsVarDataType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает _AliasedType->CanBePredictsVarDataType()
```

<a id="sym-1595694"></a>

## uLang::CAliasType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 42 · function

```
CUTF8String uLang::CAliasType::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

Возвращает результат _AliasedType->AsCodeRecursive с аргументами OuterPrecedence, VisitedFlowTypes, bLinkable, Flag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает _AliasedType->AsCodeRecursive(OuterPrecedence, VisitedFlowTypes, bLinkable, Flag)
```

<a id="sym-1595695"></a>

## uLang::CTypeAlias::CTypeAlias

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 59 · function

```
uLang::CTypeAlias::CTypeAlias(const CSymbol & Name,CScope & EnclosingScope)
```

AST · строки 59–62

```
60 Инициализирует — : CDefinition(StaticDefinitionKind, EnclosingScope, Name)
61 Пустое тело функции.
```

<a id="sym-1595696"></a>

## uLang::CTypeAlias::IsInitialized

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 64 · function

```
bool uLang::CTypeAlias::IsInitialized() const
```

Результат определяет оператор != для левого операнда _TypeType и правого операнда nullptr.

AST · строки 64–67

```
66 Возвращает _TypeType != nullptr
```

<a id="sym-1595697"></a>

## uLang::CTypeAlias::GetTypeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 69 · function

```
const CTypeType * uLang::CTypeAlias::GetTypeType() const
```

AST · строки 69–72

```
71 Возвращает _TypeType
```

<a id="sym-1595698"></a>

## uLang::CTypeAlias::GetType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 74 · function

```
const CTypeBase * uLang::CTypeAlias::GetType() const
```

AST · строки 74–81

```
76 Если (!_PositiveAliasType)
78   Возвращает nullptr
80 Возвращает _PositiveAliasType.Get()
```

<a id="sym-1595699"></a>

## uLang::CTypeAlias::GetPositiveAliasedType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 83 · function

```
const CTypeBase * uLang::CTypeAlias::GetPositiveAliasedType() const
```

AST · строки 83–87

```
85 Вызывает ULANG_ASSERT(_PositiveAliasType)
86 Возвращает _PositiveAliasType->GetAliasedType()
```

<a id="sym-1595700"></a>

## uLang::CTypeAlias::InitType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 89 · function

```
void uLang::CTypeAlias::InitType(const CTypeBase * NegativeAliasedType,const CTypeBase * PositiveAliasedType)
```

AST · строки 89–100

```
91 Вызывает ULANG_ASSERT(!_TypeType)
92 Записывает в _PositiveAliasType значение TURef<CAliasType>::New(*this, PositiveAliasedType)
93 Объявляет — const CAliasType* NegativeAliasType = _PositiveAliasType.Get();
94 Если (PositiveAliasedType != NegativeAliasedType)
96   Записывает в _NegativeAliasType значение TURef<CAliasType>::New(*this, NegativeAliasedType)
97   Записывает в NegativeAliasType значение _NegativeAliasType.Get()
99 Записывает в _TypeType значение &_EnclosingScope.GetProgram().GetOrCreateTypeType(NegativeAliasType, _PositiveAliasType.Get())
```

<a id="sym-1595701"></a>

## uLang::CTypeAlias::SetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 103 · function

```
void uLang::CTypeAlias::SetAstNode(CExprTypeAliasDefinition * AstNode)
```

Передаёт управление CDefinition::SetAstNode с аргументами AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает CDefinition::SetAstNode(AstNode)
```

<a id="sym-1595702"></a>

## uLang::CTypeAlias::GetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 104 · function

```
CExprTypeAliasDefinition * uLang::CTypeAlias::GetAstNode() const
```

AST · строки 104–104

```
104 Возвращает static_cast<CExprTypeAliasDefinition*>(CDefinition::GetAstNode())
```

<a id="sym-1595703"></a>

## uLang::CTypeAlias::SetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 106 · function

```
void uLang::CTypeAlias::SetIrNode(CExprTypeAliasDefinition * AstNode)
```

Передаёт управление CDefinition::SetIrNode с аргументами AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает CDefinition::SetIrNode(AstNode)
```

<a id="sym-1595704"></a>

## uLang::CTypeAlias::GetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 107 · function

```
CExprTypeAliasDefinition * uLang::CTypeAlias::GetIrNode(bool bForce=false) const
```

AST · строки 107–107

```
107 Возвращает static_cast<CExprTypeAliasDefinition*>(CDefinition::GetIrNode(bForce))
```

<a id="sym-1595705"></a>

## uLang::CTypeAlias::IsPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 109 · function

```
bool uLang::CTypeAlias::IsPersistenceCompatConstraint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-1595706"></a>

## uLang::CTypeAlias::IsEntitlementCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 111 · function

```
bool uLang::CTypeAlias::IsEntitlementCompatConstraint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–111

```
111 Возвращает false
```

<a id="sym-1595707"></a>

## uLang::CTypeAlias::GetPath

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 113 · function

```
void uLang::CTypeAlias::GetPath(uLang::CUTF8StringBuilder & OutBuilder,const uLang::UTF8Char SeparatorChar,const uLang::EPathMode Mode) const
```

AST · строки 113–125

```
115 Вызывает OutBuilder.Reset()
116 Вызывает _EnclosingScope.GetScopePath(OutBuilder, SeparatorChar, Mode)
117 Если (OutBuilder.IsEmpty())
119   Вызывает OutBuilder.AppendFormat("%s", AsNameCString())
121 Иначе
123   Вызывает OutBuilder.AppendFormat("%c%s", SeparatorChar, AsNameCString())
```

<a id="sym-1595708"></a>

## uLang::CTypeAlias::GetPath

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeAlias.h, строка 127 · function

```
CUTF8String uLang::CTypeAlias::GetPath(const uLang::UTF8Char SeparatorChar,const uLang::EPathMode Mode) const
```

AST · строки 127–132

```
129 Объявляет — CUTF8StringBuilder Path;
130 Вызывает GetPath(Path, SeparatorChar, Mode)
131 Возвращает Path.MoveToString()
```

<a id="sym-1595709"></a>

## uLang::CTypeScope::CTypeScope

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeScope.h, строка 18 · function

```
uLang::CTypeScope::CTypeScope(CScope & EnclosingScope)
```

AST · строки 18–20

```
19 Инициализирует — : CLogicalScope(CScope::EKind::Type, &EnclosingScope, EnclosingScope.GetProgram())
20 Пустое тело функции.
```

<a id="sym-1595710"></a>

## uLang::CTypeScope::GetScopeName

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeScope.h, строка 23 · function

```
CSymbol uLang::CTypeScope::GetScopeName() const
```

Возвращает результат CSymbol без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает CSymbol()
```

<a id="sym-1595711"></a>

## uLang::CTypeVariable::CTypeVariable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 47 · function

```
uLang::CTypeVariable::CTypeVariable(const CSymbol & Name,const CTypeBase * NegativeType,const CTypeBase * PositiveType,CScope & EnclosingScope)
```

AST · строки 47–53

```
48 Инициализирует — : CDefinition{StaticDefinitionKind, EnclosingScope, Name} , CNominalType{StaticTypeKind, EnclosingScope.GetProgram()} , _NegativeType{NegativeType} , _PositiveType{PositiveType}
52 Пустое тело функции.
```

<a id="sym-1595712"></a>

## uLang::CTypeVariable::GetNegativeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 55 · function

```
const CTypeBase * uLang::CTypeVariable::GetNegativeType() const
```

AST · строки 55–55

```
55 Возвращает _NegativeType
```

<a id="sym-1595713"></a>

## uLang::CTypeVariable::SetNegativeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 56 · function

```
void uLang::CTypeVariable::SetNegativeType(const CTypeBase * NegativeType)
```

Выполняет присваивание _NegativeType из NegativeType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в _NegativeType значение NegativeType
```

<a id="sym-1595714"></a>

## uLang::CTypeVariable::GetPositiveType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 58 · function

```
const CTypeBase * uLang::CTypeVariable::GetPositiveType() const
```

AST · строки 58–58

```
58 Возвращает _PositiveType
```

<a id="sym-1595715"></a>

## uLang::CTypeVariable::SetPositiveType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 59 · function

```
void uLang::CTypeVariable::SetPositiveType(const CTypeBase * PositiveType)
```

Выполняет присваивание _PositiveType из PositiveType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в _PositiveType значение PositiveType
```

<a id="sym-1595716"></a>

## uLang::CTypeVariable::GetComparability

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 61 · function

```
EComparability uLang::CTypeVariable::GetComparability() const
```

AST · строки 61–65

```
63 Объявляет — const CTypeType* TypeType = GetPositiveType() ? GetPositiveType()->GetNormalType().AsNullable<CTypeType>() : nullptr;
64 Возвращает TypeType ? TypeType->PositiveType()->GetNormalType().GetComparability() : EComparability::Incomparable
```

<a id="sym-1595717"></a>

## uLang::CTypeVariable::Definition

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 68 · function

```
const CDefinition * uLang::CTypeVariable::Definition() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 68–68

```
68 Возвращает this
```

<a id="sym-1595718"></a>

## uLang::CTypeVariable::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 71 · function

```
CUTF8String uLang::CTypeVariable::AsCodeRecursive(ETypeSyntaxPrecedence OuterPrecedence,TArray<const CFlowType * > & VisitedFlowTypes,bool bLinkable,ETypeStringFlag Flag) const
```

AST · строки 71–74

```
73 Возвращает _ExplicitParam ? _ExplicitParam->_ImplicitParam->AsNameStringView() : AsNameStringView()
```

<a id="sym-1595719"></a>

## uLang::CTypeVariable::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 75 · function

```
bool uLang::CTypeVariable::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-1595720"></a>

## uLang::CTypeVariable::SetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 78 · function

```
void uLang::CTypeVariable::SetAstNode(CExprDefinition * AstNode)
```

Передаёт управление CDefinition::SetAstNode с аргументами AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает CDefinition::SetAstNode(AstNode)
```

<a id="sym-1595721"></a>

## uLang::CTypeVariable::GetAstNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 79 · function

```
CExprDefinition * uLang::CTypeVariable::GetAstNode() const
```

AST · строки 79–79

```
79 Возвращает static_cast<CExprDefinition*>(CDefinition::GetAstNode())
```

<a id="sym-1595722"></a>

## uLang::CTypeVariable::SetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 81 · function

```
void uLang::CTypeVariable::SetIrNode(CExprDefinition * AstNode)
```

Передаёт управление CDefinition::SetIrNode с аргументами AstNode. Сам вызов записан как отдельная инструкция.

AST · строки 81–81

```
81 Вызывает CDefinition::SetIrNode(AstNode)
```

<a id="sym-1595723"></a>

## uLang::CTypeVariable::GetIrNode

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 82 · function

```
CExprDefinition * uLang::CTypeVariable::GetIrNode(bool bForce=false) const
```

AST · строки 82–82

```
82 Возвращает static_cast<CExprDefinition*>(CDefinition::GetIrNode(bForce))
```

<a id="sym-1595724"></a>

## uLang::CTypeVariable::IsPersistenceCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 84 · function

```
bool uLang::CTypeVariable::IsPersistenceCompatConstraint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-1595725"></a>

## uLang::CTypeVariable::IsEntitlementCompatConstraint

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 86 · function

```
bool uLang::CTypeVariable::IsEntitlementCompatConstraint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–86

```
86 Возвращает false
```

<a id="sym-1595726"></a>

## uLang::CTypeVariable::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 88 · function

```
bool uLang::CTypeVariable::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–88

```
88 Возвращает false
```

<a id="sym-1595727"></a>

## uLang::CTypeVariable::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 90 · function

```
bool uLang::CTypeVariable::IsExplicitlyCastable() const
```

AST · строки 90–106

```
92 Если (!_PositiveType)
94   Возвращает false
96 Объявляет — const CTypeType* TypeType = _PositiveType->GetNormalType().AsNullable<CTypeType>();
97 Если (!TypeType)
99   Возвращает false
101 Если (TypeType->IsCastableSubtype())
103   Возвращает true
105 Возвращает false
```

<a id="sym-1595728"></a>

## uLang::CTypeVariable::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/TypeVariable.h, строка 108 · function

```
bool uLang::CTypeVariable::IsExplicitlyConcrete() const
```

AST · строки 108–124

```
110 Если (!_PositiveType)
112   Возвращает false
114 Объявляет — const CTypeType* TypeType = _PositiveType->GetNormalType().AsNullable<CTypeType>();
115 Если (!TypeType)
117   Возвращает false
119 Если (TypeType->IsConcreteSubtype())
121   Возвращает true
123 Возвращает false
```

<a id="sym-1595729"></a>

## uLang::CUnknownType::CUnknownType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 27 · function

```
uLang::CUnknownType::CUnknownType(const CSymbol & Name,CScope & EnclosingScope)
```

AST · строки 27–27

```
27 Инициализирует — : CNormalType(ETypeKind::Unknown, EnclosingScope.GetProgram()), _Name(Name)
27 Пустое тело функции.
```

<a id="sym-1595730"></a>

## uLang::CUnknownType::AsCodeRecursive

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 29 · function

```
CUTF8String uLang::CUnknownType::AsCodeRecursive(ETypeSyntaxPrecedence,TArray<const CFlowType * > &,bool bLinkable,ETypeStringFlag Flag) const
```

AST · строки 29–29

```
29 Возвращает "$unknown"
```

<a id="sym-1595731"></a>

## uLang::CUnknownType::IsPersistable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 31 · function

```
bool uLang::CUnknownType::IsPersistable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1595732"></a>

## uLang::CUnknownType::IsExplicitlyCastable

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 33 · function

```
bool uLang::CUnknownType::IsExplicitlyCastable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-1595733"></a>

## uLang::CUnknownType::IsExplicitlyConcrete

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 35 · function

```
bool uLang::CUnknownType::IsExplicitlyConcrete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1595734"></a>

## uLang::CUnknownType::CanBeCustomAccessorDataType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 37 · function

```
bool uLang::CUnknownType::CanBeCustomAccessorDataType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1595735"></a>

## uLang::CExprError::CExprError

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 49 · prototype

```
UE_API uLang::CExprError::CExprError(TUPtr<CUnknownType> && ExprType=nullptr,bool bCanFail=false)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593045)

<a id="sym-1595736"></a>

## uLang::CExprError::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 51 · function

```
EAstNodeType uLang::CExprError::GetNodeType() const
```

AST · строки 51–51

```
51 Возвращает EAstNodeType::Error_
```

<a id="sym-1595737"></a>

## uLang::CExprError::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 52 · function

```
CUTF8String uLang::CExprError::GetErrorDesc() const
```

AST · строки 52–52

```
52 Возвращает "error"
```

<a id="sym-1595738"></a>

## uLang::CExprError::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 53 · prototype

```
UE_API const CTypeBase * uLang::CExprError::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593046)

<a id="sym-1595739"></a>

## uLang::CExprError::CanFail

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 54 · function

```
bool uLang::CExprError::CanFail(const CAstPackage * Package) const
```

AST · строки 54–54

```
54 Возвращает _bCanFail
```

<a id="sym-1595740"></a>

## uLang::CExprError::AppendChild

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 58 · function

```
void uLang::CExprError::AppendChild(TSPtr<CAstNode> && Child)
```

AST · строки 58–58

```
58 Вызывает _UnknownChildren.Add(Move(Child))
```

<a id="sym-1595741"></a>

## uLang::CExprError::VisitChildren

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 60 · function

```
void uLang::CExprError::VisitChildren(SAstVisitor & Visitor) const
```

Передаёт управление Visitor.VisitArray с аргументами "UnknownChildren", _UnknownChildren. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает Visitor.VisitArray("UnknownChildren", _UnknownChildren)
```

<a id="sym-1595742"></a>

## uLang::CExprPlaceholder::CExprPlaceholder

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 74 · prototype

```
UE_API uLang::CExprPlaceholder::CExprPlaceholder(TUPtr<CUnknownType> && ExprType=nullptr)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593047)

<a id="sym-1595743"></a>

## uLang::CExprPlaceholder::GetNodeType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 76 · function

```
EAstNodeType uLang::CExprPlaceholder::GetNodeType() const
```

AST · строки 76–76

```
76 Возвращает EAstNodeType::Placeholder_
```

<a id="sym-1595744"></a>

## uLang::CExprPlaceholder::GetErrorDesc

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 77 · function

```
CUTF8String uLang::CExprPlaceholder::GetErrorDesc() const
```

AST · строки 77–77

```
77 Возвращает "placeholder"
```

<a id="sym-1595745"></a>

## uLang::CExprPlaceholder::GetResultType

Source/Runtime/VerseCompiler/Public/uLang/Semantics/UnknownType.h, строка 78 · prototype

```
UE_API const CTypeBase * uLang::CExprPlaceholder::GetResultType(const CSemanticProgram & Program) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593048)

<a id="sym-1595746"></a>

## uLang::CVisitSet::TryVisit

Source/Runtime/VerseCompiler/Public/uLang/Semantics/VisitSet.h, строка 16 · function

```
bool uLang::CVisitSet::TryVisit(const CVisitKey & Key)
```

AST · строки 16–24

```
18 Если (!Set.Find(&Key))
20   Вызывает Set.Insert(&Key)
21   Возвращает true
23 Возвращает false
```

<a id="sym-1595747"></a>

## uLang::IFileSystem::~IFileSystem

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 21 · prototype

```
uLang::IFileSystem::~IFileSystem()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1595748"></a>

## uLang::IFileSystem::IterateDirectory

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 29 · prototype

```
bool uLang::IFileSystem::IterateDirectory(const char * Directory,bool bRecurse,const CFileDirectoryVisitor & Visitor,bool bIsVisitorThreadSafe=false)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595749"></a>

## uLang::IFileSystem::FileRead

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 37 · prototype

```
bool uLang::IFileSystem::FileRead(const char * FilePath,const CFileMemAllocator & Allocator)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595750"></a>

## uLang::IFileSystem::FileWrite

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 38 · prototype

```
bool uLang::IFileSystem::FileWrite(const char * FilePath,const char * Output,const size_t ByteSize,const EWriteFlags WriteFlags=EWriteFlags::None)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595751"></a>

## uLang::IFileSystem::DeleteFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 39 · prototype

```
bool uLang::IFileSystem::DeleteFile(const char * FilePath)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595752"></a>

## uLang::IFileSystem::IsFileNewer

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 40 · prototype

```
bool uLang::IFileSystem::IsFileNewer(const char * FilePath,const char * ComparisonPath)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595753"></a>

## uLang::IFileSystem::CopyFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 41 · prototype

```
bool uLang::IFileSystem::CopyFile(const char * SourcePath,const char * DestinationPath)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595754"></a>

## uLang::IFileSystem::DoesFileExist

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 42 · prototype

```
bool uLang::IFileSystem::DoesFileExist(const char * FilePath)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595755"></a>

## uLang::IFileSystem::GetFilenameOnDisk

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 43 · prototype

```
bool uLang::IFileSystem::GetFilenameOnDisk(const char * FilePath,CUTF8String & OutFilenameOnDisk)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595756"></a>

## uLang::IFileSystem::CreateDirectory

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 44 · prototype

```
bool uLang::IFileSystem::CreateDirectory(const char * DirPath)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595757"></a>

## uLang::IFileSystem::DeleteDirectory

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 45 · prototype

```
bool uLang::IFileSystem::DeleteDirectory(const char * DirPath)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595758"></a>

## uLang::IFileSystem::DoesDirectoryExist

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 46 · prototype

```
bool uLang::IFileSystem::DoesDirectoryExist(const char * DirPath)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595759"></a>

## uLang::IFileSystem::FindTempDir

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 55 · prototype

```
bool uLang::IFileSystem::FindTempDir(CUTF8String & OutDir) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595760"></a>

## uLang::IFileSystem::MakeTempFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 64 · prototype

```
bool uLang::IFileSystem::MakeTempFile(CUTF8String & OutFilename)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595761"></a>

## uLang::IFileSystem::GetCurrentWorkingDirectory

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 66 · prototype

```
bool uLang::IFileSystem::GetCurrentWorkingDirectory(CUTF8String & OutWorkingDirectory)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595762"></a>

## uLang::IFileSystem::SetCurrentWorkingDirectory

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 71 · function

```
bool uLang::IFileSystem::SetCurrentWorkingDirectory(const char * DirPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-1595763"></a>

## uLang::IFileSystem::IsReadOnly

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 76 · prototype

```
bool uLang::IFileSystem::IsReadOnly(const char * Filename)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595764"></a>

## uLang::IFileSystem::SetReadOnly

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IFileSystem.h, строка 77 · prototype

```
bool uLang::IFileSystem::SetReadOnly(const char * Filename,const bool bReadOnly)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595765"></a>

## uLang::SIndexedSourceText::CalculateOffsetForLine

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/IndexedSourceText.h, строка 16 · prototype

```
int64_t uLang::SIndexedSourceText::CalculateOffsetForLine(const int32_t TargetLine) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593049)

<a id="sym-1595766"></a>

## uLang::ToString

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/PackageRole.h, строка 34 · function

```
const char * uLang::ToString(EPackageRole Role)
```

AST · строки 34–45

```
36 Выбор ветви — switch (Role)
38   Ветка EPackageRole::Source
38     Возвращает "Source"
39   Ветка EPackageRole::External
39     Возвращает "External"
40   Ветка EPackageRole::GeneralCompatConstraint
40     Возвращает "GeneralCompatConstraint"
41   Ветка EPackageRole::PersistenceCompatConstraint
41     Возвращает "PersistenceCompatConstraint"
42   Ветка EPackageRole::PersistenceSoftCompatConstraint
42     Возвращает "PersistenceSoftCompatConstraint"
43   Ветка default
43     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1595767"></a>

## uLang::ToPackageRole

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/PackageRole.h, строка 47 · function

```
TOptional<EPackageRole> uLang::ToPackageRole(const CUTF8StringView & String)
```

AST · строки 47–73

```
49 Если (String == "Source")
51   Возвращает {EPackageRole::Source}
53 Иначе
53   Если (String == "External")
55     Возвращает {EPackageRole::External}
57   Иначе
57     Если (String == "GeneralCompatConstraint")
59       Возвращает {EPackageRole::GeneralCompatConstraint}
61     Иначе
61       Если (String == "PersistenceCompatConstraint")
63         Возвращает {EPackageRole::PersistenceCompatConstraint}
65       Иначе
65         Если (String == "PersistenceSoftCompatConstraint")
67           Возвращает {EPackageRole::PersistenceSoftCompatConstraint}
69         Иначе
71           Возвращает {}
```

<a id="sym-1595768"></a>

## uLang::CSourceDataSnippet::CSourceDataSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceDataProject.h, строка 16 · function

```
uLang::CSourceDataSnippet::CSourceDataSnippet(CUTF8String && Path,CUTF8String && Text)
```

AST · строки 16–19

```
17 Инициализирует — : _Path(Move(Path)) , _Text(Move(Text))
19 Пустое тело функции.
```

<a id="sym-1595769"></a>

## uLang::CSourceDataSnippet::GetPath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceDataProject.h, строка 22 · function

```
CUTF8String uLang::CSourceDataSnippet::GetPath() const
```

AST · строки 22–22

```
22 Возвращает _Path
```

<a id="sym-1595770"></a>

## uLang::CSourceDataSnippet::SetPath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceDataProject.h, строка 23 · function

```
void uLang::CSourceDataSnippet::SetPath(const CUTF8String & Path)
```

Выполняет присваивание _Path из Path. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в _Path значение Path
```

<a id="sym-1595771"></a>

## uLang::CSourceDataSnippet::GetText

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceDataProject.h, строка 24 · function

```
TOptional<CUTF8String> uLang::CSourceDataSnippet::GetText() const
```

AST · строки 24–24

```
24 Возвращает _Text
```

<a id="sym-1595772"></a>

## uLang::CSourceDataSnippet::GetVst

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceDataProject.h, строка 25 · function

```
TOptional<Verse::Vst::TNodeRef<Verse::Vst::Snippet>> uLang::CSourceDataSnippet::GetVst() const
```

AST · строки 25–25

```
25 Возвращает _Vst
```

<a id="sym-1595773"></a>

## uLang::CSourceDataSnippet::SetVst

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceDataProject.h, строка 26 · function

```
void uLang::CSourceDataSnippet::SetVst(Verse::Vst::TNodeRef<Verse::Vst::Snippet> Snippet)
```

Выполняет присваивание _Vst из Snippet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в _Vst значение Snippet
```

<a id="sym-1595774"></a>

## uLang::CSourceDataPackage::CSourceDataPackage

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceDataProject.h, строка 43 · function

```
uLang::CSourceDataPackage::CSourceDataPackage(const CUTF8String & Name,const CUTF8String & DirPath,const CSourcePackage::SSettings & Settings)
```

AST · строки 43–48

```
44 Инициализирует — : CSourcePackage(Name, TSRef<CSourceModule>::New("")) , _DirPath(DirPath)
47 Записывает в _Settings значение Settings
```

<a id="sym-1595775"></a>

## uLang::CSourceDataPackage::GetDirPath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceDataProject.h, строка 50 · function

```
const CUTF8String & uLang::CSourceDataPackage::GetDirPath() const
```

Границы Ctags · строки 50–50

```
50 Возвращает _DirPath
```

<a id="sym-1595776"></a>

## uLang::CSourceDataPackage::GetOrigin

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceDataProject.h, строка 51 · function

```
EOrigin uLang::CSourceDataPackage::GetOrigin() const
```

AST · строки 51–51

```
51 Возвращает EOrigin::Memory
```

<a id="sym-1595777"></a>

## uLang::CSourceFileSnippet::CSourceFileSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 20 · function

```
uLang::CSourceFileSnippet::CSourceFileSnippet(CUTF8String && FilePath,const TSRef<IFileSystem> & FileSystem)
```

AST · строки 20–25

```
21 Инициализирует — : _FilePath(Move(FilePath)) , _FileSystem(FileSystem)
24 Вызывает ClearLineIndexCache()
```

<a id="sym-1595778"></a>

## uLang::CSourceFileSnippet::GetPath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 31 · function

```
CUTF8String uLang::CSourceFileSnippet::GetPath() const
```

AST · строки 31–31

```
31 Возвращает _FilePath
```

<a id="sym-1595779"></a>

## uLang::CSourceFileSnippet::SetPath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 32 · function

```
void uLang::CSourceFileSnippet::SetPath(const CUTF8String & Path)
```

Выполняет присваивание _FilePath из Path. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в _FilePath значение Path
```

<a id="sym-1595780"></a>

## uLang::CSourceFileSnippet::GetText

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 33 · prototype

```
TOptional<CUTF8String> uLang::CSourceFileSnippet::GetText() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593050)

<a id="sym-1595781"></a>

## uLang::CSourceFileSnippet::GetVst

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 34 · function

```
TOptional<Verse::Vst::TNodeRef<Verse::Vst::Snippet>> uLang::CSourceFileSnippet::GetVst() const
```

AST · строки 34–34

```
34 Возвращает _Vst
```

<a id="sym-1595782"></a>

## uLang::CSourceFileSnippet::SetVst

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 35 · function

```
void uLang::CSourceFileSnippet::SetVst(Verse::Vst::TNodeRef<Verse::Vst::Snippet> Snippet)
```

Выполняет присваивание _Vst из Snippet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в _Vst значение Snippet
```

<a id="sym-1595783"></a>

## uLang::CSourceFileSnippet::GetFilePath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 38 · function

```
const CUTF8StringView & uLang::CSourceFileSnippet::GetFilePath() const
```

Границы Ctags · строки 38–38

```
38 Возвращает _FilePath
```

<a id="sym-1595784"></a>

## uLang::CSourceFileSnippet::HasModifiedText

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 40 · function

```
bool uLang::CSourceFileSnippet::HasModifiedText() const
```

Возвращает результат _ModifiedText.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает _ModifiedText.IsSet()
```

<a id="sym-1595785"></a>

## uLang::CSourceFileSnippet::GetModifiedText

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 41 · function

```
const CUTF8StringView & uLang::CSourceFileSnippet::GetModifiedText() const
```

Границы Ctags · строки 41–41

```
41 Возвращает *_ModifiedText
```

<a id="sym-1595786"></a>

## uLang::CSourceFileSnippet::SetModifiedText

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 42 · function

```
void uLang::CSourceFileSnippet::SetModifiedText(const CUTF8StringView & Text)
```

Выполняет присваивание _ModifiedText из Text. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в _ModifiedText значение Text
```

<a id="sym-1595787"></a>

## uLang::CSourceFileSnippet::UnsetModifiedText

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 43 · function

```
void uLang::CSourceFileSnippet::UnsetModifiedText()
```

Выполняет присваивание _ModifiedText из EResult::Unspecified. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в _ModifiedText значение EResult::Unspecified
```

<a id="sym-1595788"></a>

## uLang::CSourceFileSnippet::operator const CUTF8String&

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 45 · function

```
uLang::CSourceFileSnippet::operator const CUTF8String&() const
```

Границы Ctags · строки 45–45

```
45 Возвращает _FilePath
```

<a id="sym-1595789"></a>

## uLang::CSourceFileSnippet::GetIndexedSourceText

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 47 · prototype

```
TOptional<SIndexedSourceText> uLang::CSourceFileSnippet::GetIndexedSourceText()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593052)

<a id="sym-1595790"></a>

## uLang::CSourceFileSnippet::MarkDirty

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 51 · function

```
void uLang::CSourceFileSnippet::MarkDirty(int32_t MinDeadLine)
```

AST · строки 51–55

```
53 Вызывает TruncateLineIndexCache(MinDeadLine)
54 Операция — _SnippetVersion++
```

<a id="sym-1595791"></a>

## uLang::CSourceFileSnippet::IsSnippetValid

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 57 · function

```
bool uLang::CSourceFileSnippet::IsSnippetValid(Verse::Vst::Snippet & Snippet) const
```

Результат определяет оператор == для левого операнда _SnippetVersion и правого операнда Snippet._SnippetVersion.

AST · строки 57–57

```
57 Возвращает _SnippetVersion == Snippet._SnippetVersion
```

<a id="sym-1595792"></a>

## uLang::CSourceFileSnippet::GetSourceVersion

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 58 · function

```
uint64_t uLang::CSourceFileSnippet::GetSourceVersion() const
```

AST · строки 58–58

```
58 Возвращает _SnippetVersion
```

<a id="sym-1595793"></a>

## uLang::CSourceFileSnippet::ClearLineIndexCache

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 61 · function

```
void uLang::CSourceFileSnippet::ClearLineIndexCache()
```

Передаёт управление _LineIndexCache.SetNumZeroed с аргументами 1, false. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает _LineIndexCache.SetNumZeroed(1, false)
```

<a id="sym-1595794"></a>

## uLang::CSourceFileSnippet::TruncateLineIndexCache

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 62 · function

```
void uLang::CSourceFileSnippet::TruncateLineIndexCache(int32_t DeadLine)
```

AST · строки 62–62

```
62 Записывает в DeadLine значение std::max(DeadLine, 1)
62 Если (DeadLine < _LineIndexCache.Num())
62   Вызывает _LineIndexCache.SetNum(DeadLine, false)
```

<a id="sym-1595795"></a>

## uLang::CSourceFileModule::CSourceFileModule

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 80 · function

```
uLang::CSourceFileModule::CSourceFileModule(const CUTF8StringView & ModuleName,const CUTF8StringView & ModuleFilePath)
```

AST · строки 80–82

```
81 Инициализирует — : CSourceModule(ModuleName), _FilePath(ModuleFilePath)
82 Пустое тело функции.
```

<a id="sym-1595796"></a>

## uLang::CSourceFileModule::CSourceFileModule

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 83 · function

```
uLang::CSourceFileModule::CSourceFileModule(const CUTF8StringView & ModuleName,CUTF8String && ModuleFilePath)
```

AST · строки 83–85

```
84 Инициализирует — : CSourceModule(ModuleName), _FilePath(Move(ModuleFilePath))
85 Пустое тело функции.
```

<a id="sym-1595797"></a>

## uLang::CSourceFileModule::GetFilePath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 87 · function

```
const CUTF8String & uLang::CSourceFileModule::GetFilePath() const
```

Границы Ctags · строки 87–87

```
87 Возвращает _FilePath
```

<a id="sym-1595798"></a>

## uLang::CSourceFileModule::GetDirPath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 88 · prototype

```
CUTF8StringView uLang::CSourceFileModule::GetDirPath() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593053)

<a id="sym-1595799"></a>

## uLang::CSourceFileModule::FindSubmodule

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 90 · prototype

```
TOptional<TSRef<CSourceFileModule>> uLang::CSourceFileModule::FindSubmodule(const CUTF8StringView & ModuleName) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593054)

<a id="sym-1595800"></a>

## uLang::CSourceFileModule::FindOrAddSubmodule

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 91 · prototype

```
TSRef<CSourceFileModule> uLang::CSourceFileModule::FindOrAddSubmodule(const CUTF8StringView & ModuleName,const CUTF8StringView & DirPath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593055)

<a id="sym-1595801"></a>

## uLang::CSourceFileModule::FindSnippetByFilePath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 93 · prototype

```
TOptional<TSRef<CSourceFileSnippet>> uLang::CSourceFileModule::FindSnippetByFilePath(const CUTF8StringView & FilePath,bool bRecursive) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593056)

<a id="sym-1595802"></a>

## uLang::CSourceFileModule::AddSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 94 · function

```
void uLang::CSourceFileModule::AddSnippet(const uLang::TSRef<ISourceSnippet> & Snippet)
```

Передаёт управление CSourceModule::AddSnippet с аргументами Snippet. Сам вызов записан как отдельная инструкция.

AST · строки 94–94

```
94 Вызывает CSourceModule::AddSnippet(Snippet)
```

<a id="sym-1595803"></a>

## uLang::CSourceFileModule::RemoveSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 95 · function

```
bool uLang::CSourceFileModule::RemoveSnippet(const uLang::TSRef<ISourceSnippet> & Snippet,bool bRecursive)
```

Возвращает результат CSourceModule::RemoveSnippet с аргументами Snippet, bRecursive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает CSourceModule::RemoveSnippet(Snippet, bRecursive)
```

<a id="sym-1595804"></a>

## uLang::CSourceFilePackage::CSourceFilePackage

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 114 · prototype

```
uLang::CSourceFilePackage::CSourceFilePackage(const CUTF8String & PackageFilePath,const TSRef<IFileSystem> & FileSystem,const TSRef<CDiagnostics> & Diagnostics)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593062)

<a id="sym-1595805"></a>

## uLang::CSourceFilePackage::CSourceFilePackage

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 115 · prototype

```
uLang::CSourceFilePackage::CSourceFilePackage(const SPackageDesc & PackageDesc,const TSRef<IFileSystem> & FileSystem,const TSRef<CDiagnostics> & Diagnostics)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593063)

<a id="sym-1595806"></a>

## uLang::CSourceFilePackage::GetDirPath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 117 · function

```
const CUTF8String & uLang::CSourceFilePackage::GetDirPath() const
```

Границы Ctags · строки 117–117

```
117 Возвращает _DirPath
```

<a id="sym-1595807"></a>

## uLang::CSourceFilePackage::GetFilePath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 118 · function

```
const CUTF8String & uLang::CSourceFilePackage::GetFilePath() const
```

Границы Ctags · строки 118–118

```
118 Возвращает _PackageFilePath
```

<a id="sym-1595808"></a>

## uLang::CSourceFilePackage::GetOrigin

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 119 · function

```
EOrigin uLang::CSourceFilePackage::GetOrigin() const
```

AST · строки 119–119

```
119 Возвращает EOrigin::FileSystem
```

<a id="sym-1595809"></a>

## uLang::CSourceFilePackage::GetModuleForFilePath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 121 · prototype

```
CSourceFileModule * uLang::CSourceFilePackage::GetModuleForFilePath(const CUTF8StringView & FilePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593064)

<a id="sym-1595810"></a>

## uLang::CSourceFilePackage::FindSnippetByFilePath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 122 · prototype

```
TOptional<TSRef<CSourceFileSnippet>> uLang::CSourceFilePackage::FindSnippetByFilePath(const CUTF8StringView & FilePath) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593066)

<a id="sym-1595811"></a>

## uLang::CSourceFilePackage::AddSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 123 · prototype

```
TOptional<TSRef<CSourceFileSnippet>> uLang::CSourceFilePackage::AddSnippet(const CUTF8StringView & FilePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593067)

<a id="sym-1595812"></a>

## uLang::CSourceFilePackage::RemoveSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 124 · prototype

```
bool uLang::CSourceFilePackage::RemoveSnippet(const CUTF8StringView & FilePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593068)

<a id="sym-1595813"></a>

## uLang::CSourceFilePackage::ReadPackageFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 127 · prototype

```
void uLang::CSourceFilePackage::ReadPackageFile(const CUTF8String & PackageFilePath,const TSRef<CDiagnostics> & Diagnostics)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593069)

<a id="sym-1595814"></a>

## uLang::CSourceFilePackage::ResolveModuleForRelativeVersePath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 128 · prototype

```
TSRef<CSourceFileModule> uLang::CSourceFilePackage::ResolveModuleForRelativeVersePath(const CUTF8String & RelativeVersePath,const TSRef<CDiagnostics> & Diagnostics) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593071)

<a id="sym-1595815"></a>

## uLang::CSourceFilePackage::GatherPackageSourceFiles

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 129 · prototype

```
void uLang::CSourceFilePackage::GatherPackageSourceFiles(const CUTF8String & PackageFilePath,const TSRef<IFileSystem> & FileSystem,const TSRef<CDiagnostics> & Diagnostics)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593073)

<a id="sym-1595816"></a>

## uLang::CSourceFileProject::CSourceFileProject

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 147 · prototype

```
uLang::CSourceFileProject::CSourceFileProject(const CUTF8String & ProjectFilePath,const TSRef<IFileSystem> & FileSystem,const TSRef<CDiagnostics> & Diagnostics)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593080)

Комментарий исходника

```
This ctor will load the vproject given a path
```

<a id="sym-1595817"></a>

## uLang::CSourceFileProject::CSourceFileProject

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 152 · prototype

```
uLang::CSourceFileProject::CSourceFileProject(const CUTF8String & Name,const TSRef<IFileSystem> & FileSystem,const TArray<SPackageDesc> & Packages,const TSRef<CDiagnostics> & Diagnostics,const bool bValkyrieSource)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593082)

Комментарий исходника

```
This ctor will create vproject given the path and packages
```

<a id="sym-1595818"></a>

## uLang::CSourceFileProject::GetFilePath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 154 · function

```
const CUTF8String & uLang::CSourceFileProject::GetFilePath() const
```

Границы Ctags · строки 154–154

```
154 Возвращает _FilePath
```

<a id="sym-1595819"></a>

## uLang::CSourceFileProject::WriteProjectFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 156 · prototype

```
bool uLang::CSourceFileProject::WriteProjectFile(const CUTF8String & ProjectFilePath,const TSRef<CDiagnostics> & Diagnostics)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593083)

<a id="sym-1595820"></a>

## uLang::CSourceFileProject::WriteVSCodeWorkspaceFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 157 · prototype

```
bool uLang::CSourceFileProject::WriteVSCodeWorkspaceFile(const CUTF8String & WorkspaceFilePath,const CUTF8String & ProjectFilePath,const TSRef<CDiagnostics> & Diagnostics)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593084)

<a id="sym-1595821"></a>

## uLang::CSourceFileProject::FindSnippetByFilePath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 159 · prototype

```
TOptional<TSRef<CSourceFileSnippet>> uLang::CSourceFileProject::FindSnippetByFilePath(const CUTF8StringView & FilePath) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593085)

<a id="sym-1595822"></a>

## uLang::CSourceFileProject::AddSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 160 · prototype

```
TOptional<TSRef<CSourceFileSnippet>> uLang::CSourceFileProject::AddSnippet(const CUTF8StringView & FilePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593086)

<a id="sym-1595823"></a>

## uLang::CSourceFileProject::RemoveSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 161 · prototype

```
bool uLang::CSourceFileProject::RemoveSnippet(const CUTF8StringView & FilePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593087)

<a id="sym-1595824"></a>

## uLang::CSourceFileProject::IsSnippetFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 163 · prototype

```
bool uLang::CSourceFileProject::IsSnippetFile(const CUTF8StringView & FilePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593088)

<a id="sym-1595825"></a>

## uLang::CSourceFileProject::IsModuleFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 164 · prototype

```
bool uLang::CSourceFileProject::IsModuleFile(const CUTF8StringView & FilePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593089)

<a id="sym-1595826"></a>

## uLang::CSourceFileProject::IsPackageFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 165 · prototype

```
bool uLang::CSourceFileProject::IsPackageFile(const CUTF8StringView & FilePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593090)

<a id="sym-1595827"></a>

## uLang::CSourceFileProject::IsProjectFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 166 · prototype

```
bool uLang::CSourceFileProject::IsProjectFile(const CUTF8StringView & FilePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593091)

<a id="sym-1595828"></a>

## uLang::CSourceFileProject::IsValidModuleName

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 167 · prototype

```
bool uLang::CSourceFileProject::IsValidModuleName(const CUTF8StringView & ModuleName)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593092)

<a id="sym-1595829"></a>

## uLang::CSourceFileProject::IsValidSnippetFileName

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceFileProject.h, строка 168 · prototype

```
bool uLang::CSourceFileProject::IsValidSnippetFileName(const CUTF8StringView & FileName)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593093)

<a id="sym-1595830"></a>

## uLang::ISourceSnippet::~ISourceSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 24 · prototype

```
uLang::ISourceSnippet::~ISourceSnippet()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1595831"></a>

## uLang::ISourceSnippet::GetPath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 29 · prototype

```
CUTF8String uLang::ISourceSnippet::GetPath() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595832"></a>

## uLang::ISourceSnippet::SetPath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 30 · prototype

```
void uLang::ISourceSnippet::SetPath(const CUTF8String & Path)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595833"></a>

## uLang::ISourceSnippet::GetText

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 37 · prototype

```
TOptional<CUTF8String> uLang::ISourceSnippet::GetText() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595834"></a>

## uLang::ISourceSnippet::GetVst

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 44 · prototype

```
TOptional<Verse::Vst::TNodeRef<Verse::Vst::Snippet>> uLang::ISourceSnippet::GetVst() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595835"></a>

## uLang::ISourceSnippet::SetVst

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 45 · prototype

```
void uLang::ISourceSnippet::SetVst(Verse::Vst::TNodeRef<Verse::Vst::Snippet> Snippet)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1595836"></a>

## uLang::ISourceSnippet::IsSnippetValid

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 51 · function

```
bool uLang::ISourceSnippet::IsSnippetValid(Verse::Vst::Snippet & Snippet) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1595837"></a>

## uLang::ISourceSnippet::GetSourceVersion

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 52 · function

```
uint64_t uLang::ISourceSnippet::GetSourceVersion() const
```

AST · строки 52–52

```
52 Возвращает 0
```

<a id="sym-1595838"></a>

## uLang::CSourceModule::CSourceModule

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 69 · function

```
uLang::CSourceModule::CSourceModule(const CUTF8StringView & Name)
```

AST · строки 69–69

```
69 Инициализирует — : _Name(Name)
69 Пустое тело функции.
```

<a id="sym-1595839"></a>

## uLang::CSourceModule::~CSourceModule

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 70 · prototype

```
uLang::CSourceModule::~CSourceModule()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1595840"></a>

## uLang::CSourceModule::GetName

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 72 · function

```
const CUTF8String & uLang::CSourceModule::GetName() const
```

Границы Ctags · строки 72–72

```
72 Возвращает _Name
```

<a id="sym-1595841"></a>

## uLang::CSourceModule::GetFilePath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 73 · function

```
const CUTF8String & uLang::CSourceModule::GetFilePath() const
```

Возвращает результат CUTF8String::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–73

```
73 Возвращает CUTF8String::GetEmpty()
```

<a id="sym-1595842"></a>

## uLang::CSourceModule::GetNameFromFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 74 · prototype

```
CUTF8StringView uLang::CSourceModule::GetNameFromFile() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593094)

<a id="sym-1595843"></a>

## uLang::CSourceModule::GetNameFromFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 75 · prototype

```
CUTF8StringView uLang::CSourceModule::GetNameFromFile(const CUTF8StringView & ModuleFilePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593095)

<a id="sym-1595844"></a>

## uLang::CSourceModule::FindSubmodule

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 77 · prototype

```
TOptional<TSRef<CSourceModule>> uLang::CSourceModule::FindSubmodule(const CUTF8StringView & ModuleName) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593096)

<a id="sym-1595845"></a>

## uLang::CSourceModule::AddSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 79 · prototype

```
void uLang::CSourceModule::AddSnippet(const uLang::TSRef<ISourceSnippet> & Snippet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1595846"></a>

## uLang::CSourceModule::RemoveSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 80 · prototype

```
bool uLang::CSourceModule::RemoveSnippet(const uLang::TSRef<ISourceSnippet> & Snippet,bool bRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1595847"></a>

## uLang::CSourceModule::VisitAll

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 86 · prototype

```
bool uLang::CSourceModule::VisitAll(FunctionType && Lambda) const
```

[Разбор связанной реализации](symbols-1596.md#sym-1595890)

Комментарий исходника

```
Visit this module and all its submodules
Lambda returns true to continue visiting, false to terminate search
Returns true if all modules have been visited, false if search was terminated early
```

<a id="sym-1595848"></a>

## uLang::CSourceModule::VisitAll

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 88 · prototype

```
bool uLang::CSourceModule::VisitAll(FunctionType && Lambda)
```

[Разбор связанной реализации](symbols-1596.md#sym-1595891)

<a id="sym-1595849"></a>

## uLang::CSourceModule::operator ==

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 91 · function

```
bool uLang::CSourceModule::operator ==(const CUTF8StringView & Name) const
```

Результат определяет оператор == для левого операнда _Name и правого операнда Name.

AST · строки 91–91

```
91 Возвращает _Name == Name
```

<a id="sym-1595850"></a>

## uLang::CSourcePackage::SSettings::GetUploadedAtFNVersion

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 122 · function

```
uint32_t uLang::CSourcePackage::SSettings::GetUploadedAtFNVersion(uint32_t Default) const
```

Возвращает результат _UploadedAtFNVersion.Get с аргументами Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает _UploadedAtFNVersion.Get(Default)
```

<a id="sym-1595851"></a>

## uLang::CSourcePackage::SSettings::GenerateFingerprint

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 127 · function

```
void uLang::CSourcePackage::SSettings::GenerateFingerprint(TSRef<ISolFingerprintGenerator> & Generator) const
```

AST · строки 127–173

```
129 Вызывает Generator->Update(_VersePath.AsCString(), _VersePath.ByteLen(), "SSettings::_VersePath")
130 Вызывает Generator->Update(&_VerseScope, sizeof(_VerseScope), "SSettings::_VerseScope")
135 Если (_VerseVersion.IsSet())
137   Объявляет — uint32_t VerseVersion = *_VerseVersion;
138   Вызывает Generator->Update(&VerseVersion, sizeof(VerseVersion), "SSettings::_VerseVersion")
141 Если (_UploadedAtFNVersion.IsSet())
143   Объявляет — uint32_t UploadVersion = *_UploadedAtFNVersion;
144   Вызывает Generator->Update(&UploadVersion, sizeof(UploadVersion), "SSettings::_UploadedAtFNVersion")
147 Вызывает Generator->Update(&_bTreatModulesAsImplicit, sizeof(_bTreatModulesAsImplicit), "SSettings::_bTreatModulesAsImplicit")
149 Объявляет — TArray<const uLang::CUTF8String*> Dependencies;
150 Перебор — for (const uLang::CUTF8String& Dependency : _DependencyPackages)
152   Вызывает Dependencies.Add(&Dependency)
154 Вызывает Algo::Sort(Dependencies, [](const uLang::CUTF8String* LHS, const uLang::CUTF8String* RHS) -> bool { return strcmp(LHS->AsCString(), RHS->AsCString()) < 0; })
159 Перебор — for (const uLang::CUTF8String* Dependency : Dependencies)
161   Вызывает Generator->Update(Dependency->AsCString(), Dependency->ByteLen(), "SSettings::_DependencyPackages[]")
164 Если (_VniDestDir.IsSet())
166   Объявляет — const CUTF8String& VniDestDir = *_VniDestDir;
167   Вызывает Generator->Update(VniDestDir.AsCString(), VniDestDir.ByteLen(), "SSettings::_VniDestDir")
169 Вызывает Generator->Update(&_bAllowExperimental, sizeof(_bAllowExperimental), "SSettings::_bAllowExperimental")
170 Вызывает Generator->Update(&_bEnableSceneGraph, sizeof(_bEnableSceneGraph), "SSettings::_bEnableSceneGraph")
171 Вызывает Generator->Update(&_bEnableSceneGraphAnimation, sizeof(_bEnableSceneGraphAnimation), "SSettings::_bEnableSceneGraphAnimation")
172 Вызывает Generator->Update(&_bDefsInClassesInAssetManifests, sizeof(_bDefsInClassesInAssetManifests), "SSettings::_bDefsInClassesInAssetManifests")
```

<a id="sym-1595852"></a>

## uLang::CSourcePackage::SSettings::GenerateFingerprint::__anon9d6e38100102

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 155 · function

```
bool uLang::CSourcePackage::SSettings::GenerateFingerprint::__anon9d6e38100102(const uLang::CUTF8String* LHS, const uLang::CUTF8String* RHS)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — []
156 Возвращает strcmp(LHS->AsCString(), RHS->AsCString()) < 0
```

<a id="sym-1595853"></a>

## uLang::CSourcePackage::SVersionedDigest::GenerateFingerprint

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 182 · function

```
void uLang::CSourcePackage::SVersionedDigest::GenerateFingerprint(TSRef<ISolFingerprintGenerator> & Generator) const
```

AST · строки 182–209

```
184 Если (_Snippet.IsValid())
186   Объявляет — uLang::TOptional<uLang::CUTF8String> Text = _Snippet->GetText();
187   Если (Text.IsSet())
189     Вызывает Generator->Update(Text->AsCString(), Text->ByteLen(), uLang::CUTF8String("SVersionedDigest::_Snippet - %s", _Snippet->GetPath().AsCString()).AsCString())
193 Вызывает Generator->Update(&_EffectiveVerseVersion, sizeof(_EffectiveVerseVersion), "SVersionedDigest::_EffectiveVerseVersion")
195 Объявляет — TArray<const uLang::CUTF8String*> Dependencies;
196 Перебор — for (const uLang::CUTF8String& Dependency : _DependencyPackages)
198   Вызывает Dependencies.Add(&Dependency)
200 Вызывает Algo::Sort(Dependencies, [](const uLang::CUTF8String* LHS, const uLang::CUTF8String* RHS) -> bool { return strcmp(LHS->AsCString(), RHS->AsCString()) < 0; })
205 Перебор — for (const uLang::CUTF8String* Dependency : Dependencies)
207   Вызывает Generator->Update(Dependency->AsCString(), Dependency->ByteLen(), "SVersionedDigest::_DependencyPackages[]")
```

<a id="sym-1595854"></a>

## uLang::CSourcePackage::SVersionedDigest::GenerateFingerprint::__anon9d6e38100202

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 201 · function

```
bool uLang::CSourcePackage::SVersionedDigest::GenerateFingerprint::__anon9d6e38100202(const uLang::CUTF8String* LHS, const uLang::CUTF8String* RHS)
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — []
202 Возвращает strcmp(LHS->AsCString(), RHS->AsCString()) < 0
```

<a id="sym-1595855"></a>

## uLang::CSourcePackage::CSourcePackage

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 231 · function

```
uLang::CSourcePackage::CSourcePackage(const CUTF8StringView & Name,const TSRef<CSourceModule> & RootModule)
```

AST · строки 231–231

```
231 Инициализирует — : _RootModule(RootModule), _Name(Name)
231 Пустое тело функции.
```

<a id="sym-1595856"></a>

## uLang::CSourcePackage::~CSourcePackage

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 232 · prototype

```
uLang::CSourcePackage::~CSourcePackage()
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1595857"></a>

## uLang::CSourcePackage::GetName

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 234 · function

```
const CUTF8String & uLang::CSourcePackage::GetName() const
```

Границы Ctags · строки 234–234

```
234 Возвращает _Name
```

<a id="sym-1595858"></a>

## uLang::CSourcePackage::GetSettings

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 235 · function

```
const SSettings & uLang::CSourcePackage::GetSettings() const
```

Границы Ctags · строки 235–235

```
235 Возвращает _Settings
```

<a id="sym-1595859"></a>

## uLang::CSourcePackage::GetOrigin

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 236 · function

```
EOrigin uLang::CSourcePackage::GetOrigin() const
```

AST · строки 236–236

```
236 Возвращает EOrigin::Unknown
```

<a id="sym-1595860"></a>

## uLang::CSourcePackage::GetDirPath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 237 · function

```
const CUTF8String & uLang::CSourcePackage::GetDirPath() const
```

Возвращает результат CUTF8String::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 237–237

```
237 Возвращает CUTF8String::GetEmpty()
```

<a id="sym-1595861"></a>

## uLang::CSourcePackage::GetFilePath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 238 · function

```
const CUTF8String & uLang::CSourcePackage::GetFilePath() const
```

Возвращает результат CUTF8String::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 238–238

```
238 Возвращает CUTF8String::GetEmpty()
```

<a id="sym-1595862"></a>

## uLang::CSourcePackage::GetNumSnippets

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 239 · prototype

```
int32_t uLang::CSourcePackage::GetNumSnippets() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593100)

<a id="sym-1595863"></a>

## uLang::CSourcePackage::GetFingerprint

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 240 · function

```
const FSolFingerprint & uLang::CSourcePackage::GetFingerprint() const
```

Границы Ctags · строки 240–240

```
240 Возвращает _Fingerprint
```

<a id="sym-1595864"></a>

## uLang::CSourcePackage::GenerateFingerprint

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 242 · prototype

```
void uLang::CSourcePackage::GenerateFingerprint(TSRef<ISolFingerprintGenerator> & Generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1595865"></a>

## uLang::CSourcePackage::SetName

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 244 · function

```
void uLang::CSourcePackage::SetName(const CUTF8StringView & NewName)
```

Выполняет присваивание _Name из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 244–244

```
244 Записывает в _Name значение NewName
```

<a id="sym-1595866"></a>

## uLang::CSourcePackage::SetVersePath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 245 · function

```
void uLang::CSourcePackage::SetVersePath(const CUTF8StringView & VersePath)
```

Выполняет присваивание _Settings._VersePath из VersePath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–245

```
245 Записывает в _Settings._VersePath значение VersePath
```

<a id="sym-1595867"></a>

## uLang::CSourcePackage::SetVerseScope

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 246 · function

```
void uLang::CSourcePackage::SetVerseScope(const EVerseScope VerseScope)
```

Выполняет присваивание _Settings._VerseScope из VerseScope. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–246

```
246 Записывает в _Settings._VerseScope значение VerseScope
```

<a id="sym-1595868"></a>

## uLang::CSourcePackage::SetVerseVersion

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 247 · function

```
void uLang::CSourcePackage::SetVerseVersion(const TOptional<uint32_t> VerseVersion)
```

Выполняет присваивание _Settings._VerseVersion из VerseVersion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–247

```
247 Записывает в _Settings._VerseVersion значение VerseVersion
```

<a id="sym-1595869"></a>

## uLang::CSourcePackage::SetAllowExperimental

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 248 · function

```
void uLang::CSourcePackage::SetAllowExperimental(const bool bAllowExperimental)
```

Выполняет присваивание _Settings._bAllowExperimental из bAllowExperimental. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–248

```
248 Записывает в _Settings._bAllowExperimental значение bAllowExperimental
```

<a id="sym-1595870"></a>

## uLang::CSourcePackage::SetRole

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 249 · function

```
void uLang::CSourcePackage::SetRole(const EPackageRole Role)
```

Выполняет присваивание _Settings._Role из Role. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–249

```
249 Записывает в _Settings._Role значение Role
```

<a id="sym-1595871"></a>

## uLang::CSourcePackage::SetTreatDefinitionsAsImplicit

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 250 · function

```
void uLang::CSourcePackage::SetTreatDefinitionsAsImplicit(bool bTreatAsImplicit)
```

Выполняет присваивание _Settings._bTreatModulesAsImplicit из bTreatAsImplicit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–250

```
250 Записывает в _Settings._bTreatModulesAsImplicit значение bTreatAsImplicit
```

<a id="sym-1595872"></a>

## uLang::CSourcePackage::SetFingerprint

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 251 · function

```
void uLang::CSourcePackage::SetFingerprint(FSolFingerprint Fingerprint)
```

Выполняет присваивание _Fingerprint из Fingerprint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–251

```
251 Записывает в _Fingerprint значение Fingerprint
```

<a id="sym-1595873"></a>

## uLang::CSourcePackage::SetDependencyPackages

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 252 · prototype

```
void uLang::CSourcePackage::SetDependencyPackages(TArray<CUTF8String> && PackageNames)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593102)

<a id="sym-1595874"></a>

## uLang::CSourcePackage::AddDependencyPackage

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 253 · prototype

```
void uLang::CSourcePackage::AddDependencyPackage(const CUTF8StringView & PackageName)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593103)

<a id="sym-1595875"></a>

## uLang::CSourcePackage::TruncateVniDestDir

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 254 · prototype

```
void uLang::CSourcePackage::TruncateVniDestDir()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593104)

<a id="sym-1595876"></a>

## uLang::CSourcePackage::RemoveSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 256 · prototype

```
bool uLang::CSourcePackage::RemoveSnippet(const uLang::TSRef<ISourceSnippet> & Snippet)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593105)

<a id="sym-1595877"></a>

## uLang::CSourceProject::CSourceProject

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 292 · function

```
uLang::CSourceProject::CSourceProject(const CUTF8StringView & Name)
```

AST · строки 292–292

```
292 Инициализирует — : _Name(Name)
292 Пустое тело функции.
```

<a id="sym-1595878"></a>

## uLang::CSourceProject::CSourceProject

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 294 · prototype

```
uLang::CSourceProject::CSourceProject(const CSourceProject & Other)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593109)

Комментарий исходника

```
Construct from other project by making a shallow copy
```

<a id="sym-1595879"></a>

## uLang::CSourceProject::~CSourceProject

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 295 · prototype

```
uLang::CSourceProject::~CSourceProject()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1595880"></a>

## uLang::CSourceProject::GetName

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 297 · function

```
const CUTF8String & uLang::CSourceProject::GetName() const
```

Границы Ctags · строки 297–297

```
297 Возвращает _Name
```

<a id="sym-1595881"></a>

## uLang::CSourceProject::GetFilePath

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 298 · function

```
const CUTF8String & uLang::CSourceProject::GetFilePath() const
```

Возвращает результат CUTF8String::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 298–298

```
298 Возвращает CUTF8String::GetEmpty()
```

<a id="sym-1595882"></a>

## uLang::CSourceProject::GetNumSnippets

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 299 · prototype

```
int32_t uLang::CSourceProject::GetNumSnippets() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593110)

<a id="sym-1595883"></a>

## uLang::CSourceProject::FindPackage

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 301 · prototype

```
const SPackage * uLang::CSourceProject::FindPackage(const CUTF8StringView & PackageName,const CUTF8StringView & PackageVersePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1595884"></a>

## uLang::CSourceProject::FindOrAddPackage

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 302 · prototype

```
const SPackage & uLang::CSourceProject::FindOrAddPackage(const CUTF8StringView & PackageName,const CUTF8StringView & PackageVersePath)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 175](symbols-1594.md#sym-1593114)

<a id="sym-1595885"></a>

## uLang::CSourceProject::AddSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 303 · prototype

```
void uLang::CSourceProject::AddSnippet(const uLang::TSRef<ISourceSnippet> & Snippet,const CUTF8StringView & PackageName,const CUTF8StringView & PackageVersePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593114)

<a id="sym-1595886"></a>

## uLang::CSourceProject::RemoveSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 304 · prototype

```
bool uLang::CSourceProject::RemoveSnippet(const uLang::TSRef<ISourceSnippet> & Snippet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1595887"></a>

## uLang::CSourceProject::TruncateVniDestDirs

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 306 · prototype

```
void uLang::CSourceProject::TruncateVniDestDirs()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593116)

<a id="sym-1595888"></a>

## uLang::CSourceProject::PopulateTransitiveDependencyMap

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 308 · prototype

```
void uLang::CSourceProject::PopulateTransitiveDependencyMap(uLang::TMap<const CSourcePackage *,uLang::TArray<const CSourcePackage * >> & OutMap)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593117)

<a id="sym-1595889"></a>

## uLang::CSourceProject::GeneratePackageFingerprints

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 309 · prototype

```
void uLang::CSourceProject::GeneratePackageFingerprints(TSRef<ISolFingerprintGenerator> & Generator)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593120)

<a id="sym-1595890"></a>

## uLang::CSourceModule::VisitAll

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 321 · function

```
bool uLang::CSourceModule::VisitAll(FunctionType && Lambda) const
```

AST · строки 321–337

```
323 Если (!Lambda(*this))
325   Возвращает false
328 Перебор — for (const TSRef<CSourceModule>& Submodule : _Submodules)
330   Если (!Submodule->VisitAll(Lambda))
332     Возвращает false
336 Возвращает true
```

<a id="sym-1595891"></a>

## uLang::CSourceModule::VisitAll

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProject.h, строка 339 · function

```
bool uLang::CSourceModule::VisitAll(FunctionType && Lambda)
```

AST · строки 339–355

```
341 Если (!Lambda(*this))
343   Возвращает false
346 Перебор — for (const TSRef<CSourceModule>& Submodule : _Submodules)
348   Если (!Submodule->VisitAll(Lambda))
350     Возвращает false
354 Возвращает true
```

<a id="sym-1595892"></a>

## uLang::CSourceProjectWriter::CSourceProjectWriter

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProjectWriter.h, строка 68 · function

```
uLang::CSourceProjectWriter::CSourceProjectWriter(const TSRef<IFileSystem> & FileSystem,const TSRef<CDiagnostics> & Diagnostics)
```

AST · строки 68–71

```
69 Инициализирует — : _FileSystem(FileSystem) , _Diagnostics(Diagnostics)
71 Пустое тело функции.
```

<a id="sym-1595893"></a>

## uLang::CSourceProjectWriter::WriteProject

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProjectWriter.h, строка 77 · prototype

```
bool uLang::CSourceProjectWriter::WriteProject(const CSourceProject & Project,const CUTF8String & DestinationDir,CUTF8String * ResultProjectFilePath=nullptr,const EWriteFlags WriteFlags=EWriteFlags::All) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593134)

Комментарий исходника

```
Write the entire given source project to disk
If ResultProjectFilePath is given, a vproject file will be generated and the path to it returned
```

<a id="sym-1595894"></a>

## uLang::CSourceProjectWriter::WriteProjectFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProjectWriter.h, строка 85 · prototype

```
bool uLang::CSourceProjectWriter::WriteProjectFile(const SProjectDesc & ProjectDesc,const CUTF8String & ProjectFilePath) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593135)

Комментарий исходника

```
Write only a vproject file to the given file path
```

<a id="sym-1595895"></a>

## uLang::CSourceProjectWriter::WriteVSCodeWorkspaceFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProjectWriter.h, строка 90 · prototype

```
bool uLang::CSourceProjectWriter::WriteVSCodeWorkspaceFile(const SWorkspaceDesc & WorkspaceDesc,const CUTF8String & WorkspaceFilePath) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593136)

Комментарий исходника

```
Write a .code-workspace file to the given file path
```

<a id="sym-1595896"></a>

## uLang::CSourceProjectWriter::GetProjectDesc

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProjectWriter.h, строка 95 · prototype

```
SProjectDesc uLang::CSourceProjectWriter::GetProjectDesc(const CSourceProject & Project)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593137)

Комментарий исходника

```
Derive a project desc from a source project
```

<a id="sym-1595897"></a>

## uLang::CSourceProjectWriter::GetWorkspaceDesc

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProjectWriter.h, строка 100 · prototype

```
SWorkspaceDesc uLang::CSourceProjectWriter::GetWorkspaceDesc(const CSourceProject & Project,const CUTF8String & ProjectFilePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593138)

Комментарий исходника

```
Derive a workspace desc from a source project
```

<a id="sym-1595898"></a>

## uLang::CSourceProjectWriter::WritePackage

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProjectWriter.h, строка 107 · prototype

```
bool uLang::CSourceProjectWriter::WritePackage(const CSourcePackage & Package,const CUTF8String & DestinationDir,const EWriteFlags WriteFlags,SPackageDesc * OutPackageDesc=nullptr) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593131)

Комментарий исходника

```
Write a given source package to disk.
```

<a id="sym-1595899"></a>

## uLang::CSourceProjectWriter::WriteSourceSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProjectWriter.h, строка 112 · prototype

```
bool uLang::CSourceProjectWriter::WriteSourceSnippet(const CSourceModule & Module,const TSRef<ISourceSnippet> & Snippet,const CUTF8String & ContainingDir) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593141)

Комментарий исходника

```
Write a single snippet to the given directory
```

<a id="sym-1595900"></a>

## uLang::CSourceProjectWriter::WriteDigestSnippet

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProjectWriter.h, строка 117 · prototype

```
bool uLang::CSourceProjectWriter::WriteDigestSnippet(const TSRef<ISourceSnippet> & Snippet,const CUTF8String & ContainingDir,const CUTF8String & FlatPackageName) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593142)

Комментарий исходника

```
Write a single digest-snippet to the given directory
```

<a id="sym-1595901"></a>

## uLang::CSourceProjectWriter::WriteSnippetInternal

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProjectWriter.h, строка 119 · prototype

```
bool uLang::CSourceProjectWriter::WriteSnippetInternal(const TSRef<ISourceSnippet> & Snippet,const CUTF8String & Path) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593140)

<a id="sym-1595902"></a>

## uLang::CSourceProjectWriter::WriteJSONFile

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/SourceProjectWriter.h, строка 125 · prototype

```
bool uLang::CSourceProjectWriter::WriteJSONFile(const T & Object,bool (* ToJSON)(const T & Value,JSONDocument * JSON),EDiagnostic SerializationError,const CUTF8String & DestinationPath) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593143)

Комментарий исходника

```
Serialize to JSON and write a given struct of type T to a file
```

<a id="sym-1595903"></a>

## VerseFN::UploadedAtFNVersion::CheckSuperQualifiers

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 17 · function

```
bool VerseFN::UploadedAtFNVersion::CheckSuperQualifiers(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 2810.

AST · строки 17–17

```
17 Возвращает CurrentVersion >= 2810
```

<a id="sym-1595904"></a>

## VerseFN::UploadedAtFNVersion::EnforceDontMixCommaAndSemicolonInBlocks

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 18 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceDontMixCommaAndSemicolonInBlocks(const uint32_t CurrentVersion)
```

Результат определяет оператор == для левого операнда CurrentVersion и правого операнда 2820.

AST · строки 18–18

```
18 Возвращает CurrentVersion == 2820
```

<a id="sym-1595905"></a>

## VerseFN::UploadedAtFNVersion::EnableGenerators

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 19 · function

```
bool VerseFN::UploadedAtFNVersion::EnableGenerators(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 2930.

AST · строки 19–19

```
19 Возвращает CurrentVersion >= 2930
```

<a id="sym-1595906"></a>

## VerseFN::UploadedAtFNVersion::EnableFinalSpecifierFixes

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 20 · function

```
bool VerseFN::UploadedAtFNVersion::EnableFinalSpecifierFixes(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 2930.

AST · строки 20–20

```
20 Возвращает CurrentVersion >= 2930
```

<a id="sym-1595907"></a>

## VerseFN::UploadedAtFNVersion::EnableNamedParametersForLocalize

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 21 · function

```
bool VerseFN::UploadedAtFNVersion::EnableNamedParametersForLocalize(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 2930.

AST · строки 21–21

```
21 Возвращает CurrentVersion >= 2930
```

<a id="sym-1595908"></a>

## VerseFN::UploadedAtFNVersion::EnableProfileMacro

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 22 · function

```
bool VerseFN::UploadedAtFNVersion::EnableProfileMacro(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 2930.

AST · строки 22–22

```
22 Возвращает CurrentVersion >= 2930
```

<a id="sym-1595909"></a>

## VerseFN::UploadedAtFNVersion::EnforceUnambiguousEnumerators

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 23 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceUnambiguousEnumerators(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3000.

AST · строки 23–23

```
23 Возвращает CurrentVersion >= 3000
```

<a id="sym-1595910"></a>

## VerseFN::UploadedAtFNVersion::StricterCheckForDefaultInConcreteClasses

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 24 · function

```
bool VerseFN::UploadedAtFNVersion::StricterCheckForDefaultInConcreteClasses(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3000.

AST · строки 24–24

```
24 Возвращает CurrentVersion >= 3000
```

<a id="sym-1595911"></a>

## VerseFN::UploadedAtFNVersion::SortSourceFilesLexicographically

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 25 · function

```
bool VerseFN::UploadedAtFNVersion::SortSourceFilesLexicographically(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3010.

AST · строки 25–25

```
25 Возвращает CurrentVersion >= 3010
```

<a id="sym-1595912"></a>

## VerseFN::UploadedAtFNVersion::DeprecateVariesEffect

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 26 · function

```
bool VerseFN::UploadedAtFNVersion::DeprecateVariesEffect(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3100.

AST · строки 26–26

```
26 Возвращает CurrentVersion >= 3100
```

<a id="sym-1595913"></a>

## VerseFN::UploadedAtFNVersion::ConcurrencyAddScope

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 27 · function

```
bool VerseFN::UploadedAtFNVersion::ConcurrencyAddScope(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3100.

AST · строки 27–27

```
27 Возвращает CurrentVersion >= 3100
```

<a id="sym-1595914"></a>

## VerseFN::UploadedAtFNVersion::DecidesEffectNoLongerImpliesComputes

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 28 · function

```
bool VerseFN::UploadedAtFNVersion::DecidesEffectNoLongerImpliesComputes(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3100.

AST · строки 28–28

```
28 Возвращает CurrentVersion >= 3100
```

<a id="sym-1595915"></a>

## VerseFN::UploadedAtFNVersion::StricterEditableOverrideCheck

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 29 · function

```
bool VerseFN::UploadedAtFNVersion::StricterEditableOverrideCheck(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3200.

AST · строки 29–29

```
29 Возвращает CurrentVersion >= 3200
```

<a id="sym-1595916"></a>

## VerseFN::UploadedAtFNVersion::OptionTypeDoesntIgnoreValueHashability

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 30 · function

```
bool VerseFN::UploadedAtFNVersion::OptionTypeDoesntIgnoreValueHashability(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3100.

AST · строки 30–30

```
30 Возвращает CurrentVersion >= 3100
```

<a id="sym-1595917"></a>

## VerseFN::UploadedAtFNVersion::SortSourceSubmodulesLexicographically

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 31 · function

```
bool VerseFN::UploadedAtFNVersion::SortSourceSubmodulesLexicographically(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3200.

AST · строки 31–31

```
31 Возвращает CurrentVersion >= 3200
```

<a id="sym-1595918"></a>

## VerseFN::UploadedAtFNVersion::EnforceSnippetNameValidity

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 32 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceSnippetNameValidity(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3200.

AST · строки 32–32

```
32 Возвращает CurrentVersion >= 3200
```

<a id="sym-1595919"></a>

## VerseFN::UploadedAtFNVersion::EnableCastableSubtype

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 33 · function

```
bool VerseFN::UploadedAtFNVersion::EnableCastableSubtype(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3200.

AST · строки 33–33

```
33 Возвращает CurrentVersion >= 3200
```

<a id="sym-1595920"></a>

## VerseFN::UploadedAtFNVersion::EnforceCorrectQualifiedNames

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 34 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceCorrectQualifiedNames(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3300.

AST · строки 34–34

```
34 Возвращает CurrentVersion >= 3300
```

<a id="sym-1595921"></a>

## VerseFN::UploadedAtFNVersion::StrictConstructorFunctionInvocation

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 35 · function

```
bool VerseFN::UploadedAtFNVersion::StrictConstructorFunctionInvocation(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3300.

AST · строки 35–35

```
35 Возвращает CurrentVersion >= 3300
```

<a id="sym-1595922"></a>

## VerseFN::UploadedAtFNVersion::EnforceUECaseInsensitiveNames

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 36 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceUECaseInsensitiveNames(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3300.

AST · строки 36–36

```
36 Возвращает CurrentVersion >= 3300
```

<a id="sym-1595923"></a>

## VerseFN::UploadedAtFNVersion::AttributesRequireComputes

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 37 · function

```
bool VerseFN::UploadedAtFNVersion::AttributesRequireComputes(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3300.

AST · строки 37–37

```
37 Возвращает CurrentVersion >= 3300
```

<a id="sym-1595924"></a>

## VerseFN::UploadedAtFNVersion::DisallowNonClassEditableSubtypes

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 38 · function

```
bool VerseFN::UploadedAtFNVersion::DisallowNonClassEditableSubtypes(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3400.

AST · строки 38–38

```
38 Возвращает CurrentVersion >= 3400
```

<a id="sym-1595925"></a>

## VerseFN::UploadedAtFNVersion::DetectInaccessibleTypeDependenciesLate

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 39 · function

```
bool VerseFN::UploadedAtFNVersion::DetectInaccessibleTypeDependenciesLate(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3400.

AST · строки 39–39

```
39 Возвращает CurrentVersion >= 3400
```

<a id="sym-1595926"></a>

## VerseFN::UploadedAtFNVersion::DisallowInstanceInAttributeExpression

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 40 · function

```
bool VerseFN::UploadedAtFNVersion::DisallowInstanceInAttributeExpression(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3410.

AST · строки 40–40

```
40 Возвращает CurrentVersion >= 3410
```

<a id="sym-1595927"></a>

## VerseFN::UploadedAtFNVersion::EnforceConcreteInterfaceData

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 41 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceConcreteInterfaceData(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3420.

AST · строки 41–41

```
41 Возвращает CurrentVersion >= 3420
```

<a id="sym-1595928"></a>

## VerseFN::UploadedAtFNVersion::PersistableClassesMustNotImplementInterfaces

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 42 · function

```
bool VerseFN::UploadedAtFNVersion::PersistableClassesMustNotImplementInterfaces(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3430.

AST · строки 42–42

```
42 Возвращает CurrentVersion >= 3430
```

<a id="sym-1595929"></a>

## VerseFN::UploadedAtFNVersion::RelaxInstancedReferenceSemantics

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 43 · function

```
bool VerseFN::UploadedAtFNVersion::RelaxInstancedReferenceSemantics(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3600.

AST · строки 43–43

```
43 Возвращает CurrentVersion >= 3600
```

<a id="sym-1595930"></a>

## VerseFN::UploadedAtFNVersion::DisallowSetExprOutsideAssignment

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 44 · function

```
bool VerseFN::UploadedAtFNVersion::DisallowSetExprOutsideAssignment(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3500.

AST · строки 44–44

```
44 Возвращает CurrentVersion >= 3500
```

<a id="sym-1595931"></a>

## VerseFN::UploadedAtFNVersion::EnforceNoReservedWordsAsEnumerators

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 45 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceNoReservedWordsAsEnumerators(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3430.

AST · строки 45–45

```
45 Возвращает CurrentVersion >= 3430
```

<a id="sym-1595932"></a>

## VerseFN::UploadedAtFNVersion::AllowEnumeratorsToAliasBuiltinDefinitions

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 46 · function

```
bool VerseFN::UploadedAtFNVersion::AllowEnumeratorsToAliasBuiltinDefinitions(const uint32_t CurrentVersion)
```

Результат определяет оператор < для левого операнда CurrentVersion и правого операнда 3430.

AST · строки 46–46

```
46 Возвращает CurrentVersion < 3430
```

<a id="sym-1595933"></a>

## VerseFN::UploadedAtFNVersion::DetectInaccessibleTypeArguments

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 47 · function

```
bool VerseFN::UploadedAtFNVersion::DetectInaccessibleTypeArguments(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3600.

AST · строки 47–47

```
47 Возвращает CurrentVersion >= 3600
```

<a id="sym-1595934"></a>

## VerseFN::UploadedAtFNVersion::EnforceTupleElementExprFallibility

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 48 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceTupleElementExprFallibility(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3600.

AST · строки 48–48

```
48 Возвращает CurrentVersion >= 3600
```

<a id="sym-1595935"></a>

## VerseFN::UploadedAtFNVersion::LocalQualifiers

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 49 · function

```
bool VerseFN::UploadedAtFNVersion::LocalQualifiers(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3600.

AST · строки 49–49

```
49 Возвращает CurrentVersion >= 3600
```

<a id="sym-1595936"></a>

## VerseFN::UploadedAtFNVersion::AllowRedirectorReflection

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 50 · function

```
bool VerseFN::UploadedAtFNVersion::AllowRedirectorReflection(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3800.

AST · строки 50–50

```
50 Возвращает CurrentVersion >= 3800
```

<a id="sym-1595937"></a>

## VerseFN::UploadedAtFNVersion::EnforceCastableSubtype

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 51 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceCastableSubtype(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3700.

AST · строки 51–51

```
51 Возвращает CurrentVersion >= 3700
```

<a id="sym-1595938"></a>

## VerseFN::UploadedAtFNVersion::ImprovedCheckForIncorrectUseOfLocal

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 52 · function

```
bool VerseFN::UploadedAtFNVersion::ImprovedCheckForIncorrectUseOfLocal(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3700.

AST · строки 52–52

```
52 Возвращает CurrentVersion >= 3700
```

<a id="sym-1595939"></a>

## VerseFN::UploadedAtFNVersion::ImprovedCheckForIncorrectUseOfLocalized

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 53 · function

```
bool VerseFN::UploadedAtFNVersion::ImprovedCheckForIncorrectUseOfLocalized(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3700.

AST · строки 53–53

```
53 Возвращает CurrentVersion >= 3700
```

<a id="sym-1595940"></a>

## VerseFN::UploadedAtFNVersion::EnableConcreteSubtype

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 54 · function

```
bool VerseFN::UploadedAtFNVersion::EnableConcreteSubtype(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3700.

AST · строки 54–54

```
54 Возвращает CurrentVersion >= 3700
```

<a id="sym-1595941"></a>

## VerseFN::UploadedAtFNVersion::EnableAwaitMacro

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 55 · function

```
bool VerseFN::UploadedAtFNVersion::EnableAwaitMacro(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3700.

AST · строки 55–55

```
55 Возвращает CurrentVersion >= 3700
```

<a id="sym-1595942"></a>

## VerseFN::UploadedAtFNVersion::EnforceCastableTag

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 56 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceCastableTag(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3700.

AST · строки 56–56

```
56 Возвращает CurrentVersion >= 3700
```

<a id="sym-1595943"></a>

## VerseFN::UploadedAtFNVersion::ForcePublicInternalTransformsOnTransformComponent

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 57 · function

```
bool VerseFN::UploadedAtFNVersion::ForcePublicInternalTransformsOnTransformComponent(const uint32_t CurrentVersion)
```

Результат определяет оператор < для левого операнда CurrentVersion и правого операнда 3630.

AST · строки 57–57

```
57 Возвращает CurrentVersion < 3630
```

<a id="sym-1595944"></a>

## VerseFN::UploadedAtFNVersion::EnforceConvergesInDefaultInitializers

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 58 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceConvergesInDefaultInitializers(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3730.

AST · строки 58–58

```
58 Возвращает CurrentVersion >= 3730
```

<a id="sym-1595945"></a>

## VerseFN::UploadedAtFNVersion::ScopeDefinitionsToDefaultInitializers

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 59 · function

```
bool VerseFN::UploadedAtFNVersion::ScopeDefinitionsToDefaultInitializers(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3730.

AST · строки 59–59

```
59 Возвращает CurrentVersion >= 3730
```

<a id="sym-1595946"></a>

## VerseFN::UploadedAtFNVersion::AgentInheritsFromEntity

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 60 · function

```
bool VerseFN::UploadedAtFNVersion::AgentInheritsFromEntity(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3800.

AST · строки 60–60

```
60 Возвращает CurrentVersion >= 3800
```

<a id="sym-1595947"></a>

## VerseFN::UploadedAtFNVersion::EnforceAllInitializersBeforeDelegatingConstructor

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 61 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceAllInitializersBeforeDelegatingConstructor(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3750.

AST · строки 61–61

```
61 Возвращает CurrentVersion >= 3750
```

<a id="sym-1595948"></a>

## VerseFN::UploadedAtFNVersion::FixAllowReadsInComputesDefaultExpressions

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 62 · function

```
bool VerseFN::UploadedAtFNVersion::FixAllowReadsInComputesDefaultExpressions(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3910.

AST · строки 62–62

```
62 Возвращает CurrentVersion >= 3910
```

<a id="sym-1595949"></a>

## VerseFN::UploadedAtFNVersion::EnforceAuroraMessageMaxLength

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 63 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceAuroraMessageMaxLength(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 3930.

AST · строки 63–63

```
63 Возвращает CurrentVersion >= 3930
```

<a id="sym-1595950"></a>

## VerseFN::UploadedAtFNVersion::DisallowGlobalInstancesOfInterfaceVars

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 64 · function

```
bool VerseFN::UploadedAtFNVersion::DisallowGlobalInstancesOfInterfaceVars(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 4000.

AST · строки 64–64

```
64 Возвращает CurrentVersion >= 4000
```

<a id="sym-1595951"></a>

## VerseFN::UploadedAtFNVersion::EnableBatchMacro

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 65 · function

```
bool VerseFN::UploadedAtFNVersion::EnableBatchMacro(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 4000.

AST · строки 65–65

```
65 Возвращает CurrentVersion >= 4000
```

<a id="sym-1595952"></a>

## VerseFN::UploadedAtFNVersion::EnforceInterfaceConstructionEffects

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 66 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceInterfaceConstructionEffects(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 4000.

AST · строки 66–66

```
66 Возвращает CurrentVersion >= 4000
```

<a id="sym-1595953"></a>

## VerseFN::UploadedAtFNVersion::EnforceInterfaceDataMustBeInitializedOrAccessible

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 67 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceInterfaceDataMustBeInitializedOrAccessible(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 4000.

AST · строки 67–67

```
67 Возвращает CurrentVersion >= 4000
```

<a id="sym-1595954"></a>

## VerseFN::UploadedAtFNVersion::FixOverrideOfParametricFinalFields

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 68 · function

```
bool VerseFN::UploadedAtFNVersion::FixOverrideOfParametricFinalFields(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 4000.

AST · строки 68–68

```
68 Возвращает CurrentVersion >= 4000
```

<a id="sym-1595955"></a>

## VerseFN::UploadedAtFNVersion::FixSubtypingIgnoringInheritedFields

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 69 · function

```
bool VerseFN::UploadedAtFNVersion::FixSubtypingIgnoringInheritedFields(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда FixSubtypingIgnoringInheritedFieldsVersion.

AST · строки 69–69

```
69 Возвращает CurrentVersion >= FixSubtypingIgnoringInheritedFieldsVersion
```

<a id="sym-1595956"></a>

## VerseFN::UploadedAtFNVersion::DisableParametricTypeEffectSpecifiers

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 70 · function

```
bool VerseFN::UploadedAtFNVersion::DisableParametricTypeEffectSpecifiers(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 4000.

AST · строки 70–70

```
70 Возвращает CurrentVersion >= 4000
```

<a id="sym-1595957"></a>

## VerseFN::UploadedAtFNVersion::IfWithVerseInputUpgrade

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 71 · function

```
bool VerseFN::UploadedAtFNVersion::IfWithVerseInputUpgrade(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 4000.

AST · строки 71–71

```
71 Возвращает CurrentVersion >= 4000
```

<a id="sym-1595958"></a>

## VerseFN::UploadedAtFNVersion::DisallowEditableInstancesOfTypeVariables

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 72 · function

```
bool VerseFN::UploadedAtFNVersion::DisallowEditableInstancesOfTypeVariables(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 4100.

AST · строки 72–72

```
72 Возвращает CurrentVersion >= 4100
```

<a id="sym-1595959"></a>

## VerseFN::UploadedAtFNVersion::RejectCaseInsensitiveOverrides

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 73 · function

```
bool VerseFN::UploadedAtFNVersion::RejectCaseInsensitiveOverrides(const uint32_t CurrentVersion)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-1595960"></a>

## VerseFN::UploadedAtFNVersion::EnableCastableConcreteSubtype

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 74 · function

```
bool VerseFN::UploadedAtFNVersion::EnableCastableConcreteSubtype(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 4000.

AST · строки 74–74

```
74 Возвращает CurrentVersion >= 4000
```

<a id="sym-1595961"></a>

## VerseFN::UploadedAtFNVersion::EnforceEffects

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 75 · function

```
bool VerseFN::UploadedAtFNVersion::EnforceEffects(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 4000.

AST · строки 75–75

```
75 Возвращает CurrentVersion >= 4000
```

<a id="sym-1595962"></a>

## VerseFN::UploadedAtFNVersion::EnableFirstMacro

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/UploadedAtFNVersion.h, строка 76 · function

```
bool VerseFN::UploadedAtFNVersion::EnableFirstMacro(const uint32_t CurrentVersion)
```

Результат определяет оператор >= для левого операнда CurrentVersion и правого операнда 4100.

AST · строки 76–76

```
76 Возвращает CurrentVersion >= 4100
```

<a id="sym-1595963"></a>

## uLang::IsPublicScope

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/VerseScope.h, строка 21 · function

```
bool uLang::IsPublicScope(EVerseScope VerseScope)
```

AST · строки 21–31

```
23 Выбор ветви — switch (VerseScope)
25   Ветка EVerseScope::PublicAPI
26   Ветка EVerseScope::PublicUser
26     Возвращает true
27   Ветка EVerseScope::InternalAPI
28   Ветка EVerseScope::InternalUser
28     Возвращает false
29   Ветка default
29     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1595964"></a>

## uLang::ToString

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/VerseScope.h, строка 33 · function

```
const char * uLang::ToString(EVerseScope VerseScope)
```

AST · строки 33–43

```
35 Выбор ветви — switch (VerseScope)
37   Ветка EVerseScope::PublicAPI
37     Возвращает "PublicAPI"
38   Ветка EVerseScope::InternalAPI
38     Возвращает "InternalAPI"
39   Ветка EVerseScope::PublicUser
39     Возвращает "PublicUser"
40   Ветка EVerseScope::InternalUser
40     Возвращает "InternalUser"
41   Ветка default
41     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1595965"></a>

## uLang::ToVerseScope

Source/Runtime/VerseCompiler/Public/uLang/SourceProject/VerseScope.h, строка 45 · function

```
TOptional<EVerseScope> uLang::ToVerseScope(const CUTF8StringView & String)
```

AST · строки 45–67

```
47 Если (String == "PublicAPI")
49   Возвращает { EVerseScope::PublicAPI }
51 Иначе
51   Если (String == "InternalAPI")
53     Возвращает { EVerseScope::InternalAPI }
55   Иначе
55     Если (String == "PublicUser")
57       Возвращает { EVerseScope::PublicUser }
59     Иначе
59       Если (String == "InternalUser")
61         Возвращает { EVerseScope::InternalUser }
63       Иначе
65         Возвращает {}
```

<a id="sym-1595966"></a>

## Verse::Vst::TNodePtrG::TNodePtrG

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 48 · function

```
Verse::Vst::TNodePtrG::TNodePtrG(TMutableNodeType * InObject)
```

AST · строки 48–51

```
48 Инициализирует — : _Object(InObject)
50 Если (InObject)
50   Вызывает InObject->Reference()
```

<a id="sym-1595967"></a>

## Verse::Vst::TNodePtrG::ReleaseObject

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 53 · function

```
void Verse::Vst::TNodePtrG::ReleaseObject()
```

AST · строки 53–60

```
55 Если (_Object->Dereference())
57   Вызывает _Object->~TMutableNodeType()
58   Вызывает AllocatorType::Deallocate(_Object)
```

<a id="sym-1595968"></a>

## Verse::Vst::TNodePtrG::TNodePtrG

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 67 · function

```
Verse::Vst::TNodePtrG::TNodePtrG(const TNodePtrG & Other)
```

AST · строки 67–67

```
67 Инициализирует — : _Object(Other._Object)
67 Если (_Object)
67   Вызывает _Object->Reference()
```

<a id="sym-1595969"></a>

## Verse::Vst::TNodePtrG::TNodePtrG

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 70 · function

```
requires (std::is_convertible_v<OtherNodeType *,NodeType * > && (AllowNull||!OtherAllowNull)) Verse::Vst::TNodePtrG::TNodePtrG(const TNodePtrG<OtherNodeType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other)
```

AST · строки 70–71

```
71 Инициализирует — : _Object(Other._Object)
71 Если (_Object)
71   Вызывает _Object->Reference()
```

<a id="sym-1595970"></a>

## Verse::Vst::TNodePtrG::TNodePtrG

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 74 · function

```
Verse::Vst::TNodePtrG::TNodePtrG(TNodePtrG && Other)
```

AST · строки 74–74

```
74 Инициализирует — : _Object(Other._Object)
74 Записывает в Other._Object значение nullptr
```

<a id="sym-1595971"></a>

## Verse::Vst::TNodePtrG::TNodePtrG

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 77 · function

```
requires (std::is_convertible_v<OtherNodeType *,NodeType * > && (AllowNull||!OtherAllowNull)) Verse::Vst::TNodePtrG::TNodePtrG(TNodePtrG<OtherNodeType,OtherAllowNull,AllocatorType,AllocatorArgsType...> && Other)
```

AST · строки 77–78

```
78 Инициализирует — : _Object(Other._Object)
78 Записывает в Other._Object значение nullptr
```

<a id="sym-1595972"></a>

## Verse::Vst::TNodePtrG::TNodePtrG

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 81 · function

```
Verse::Vst::TNodePtrG::TNodePtrG()
```

AST · строки 81–81

```
81 Инициализирует — : _Object(nullptr)
81 Операция — static_assert(AllowNull, "Cannot default-construct a non-null TNodePtrG.");
```

<a id="sym-1595973"></a>

## Verse::Vst::TNodePtrG::TNodePtrG

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 82 · function

```
Verse::Vst::TNodePtrG::TNodePtrG(uLang::NullPtrType)
```

AST · строки 82–82

```
82 Инициализирует — : _Object(nullptr)
82 Операция — static_assert(AllowNull, "Cannot construct a non-null TNodePtrG from nullptr.");
```

<a id="sym-1595974"></a>

## Verse::Vst::TNodePtrG::~TNodePtrG

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 84 · function

```
Verse::Vst::TNodePtrG::~TNodePtrG()
```

AST · строки 84–84

```
84 Если (_Object)
84   Вызывает ReleaseObject()
```

<a id="sym-1595975"></a>

## Verse::Vst::TNodePtrG::New

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 88 · function

```
TNodePtrG Verse::Vst::TNodePtrG::New(CtorArgsType &&...CtorArgs)
```

AST · строки 88–93

```
90 Объявляет — TMutableNodeType* Object = new(AllocatorType{}) TMutableNodeType(uLang::ForwardArg<CtorArgsType>(CtorArgs)...);
91 Вызывает ULANG_ASSERT(Object)
92 Возвращает TNodePtrG(Object)
```

<a id="sym-1595976"></a>

## Verse::Vst::TNodePtrG::MakeSharedFromThis

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 95 · function

```
TNodePtrG Verse::Vst::TNodePtrG::MakeSharedFromThis(const NodeType * const Node)
```

AST · строки 95–100

```
97 Вызывает ULANG_ASSERTF(AllowNull || Node, "MakeSharedFromThis cannot create a non-null TNodePtrG from nullptr")
98 Вызывает ULANG_ASSERTF(!Node || Node->GetRefCount() > 0, "MakeSharedFromThis called on a Node that is not already managed by a TNodePtrG")
99 Возвращает TNodePtrG(const_cast<TMutableNodeType*>(Node))
```

<a id="sym-1595977"></a>

## Verse::Vst::TNodePtrG::operator =

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 103 · function

```
TNodePtrG & Verse::Vst::TNodePtrG::operator =(const TNodePtrG & Other)
```

Границы Ctags · строки 103–112

```
105 Если (_Object != Other._Object)
107   Если (Other._Object)
107     Вызывает Other._Object->Reference()
108   Если (_Object)
108     Вызывает ReleaseObject()
109   Записывает в _Object значение Other._Object
111 Возвращает *this
```

<a id="sym-1595978"></a>

## Verse::Vst::TNodePtrG::operator =

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 115 · function

```
requires (std::is_convertible_v<OtherNodeType *,NodeType * > && (AllowNull||!OtherAllowNull))TNodePtrG & Verse::Vst::TNodePtrG::operator =(const TNodePtrG<OtherNodeType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other)
```

Границы Ctags · строки 115–124

```
117 Если (_Object != Other._Object)
119   Если (Other._Object)
119     Вызывает Other._Object->Reference()
120   Если (_Object)
120     Вызывает ReleaseObject()
121   Записывает в _Object значение Other._Object
123 Возвращает *this
```

<a id="sym-1595979"></a>

## Verse::Vst::TNodePtrG::operator =

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 127 · function

```
TNodePtrG & Verse::Vst::TNodePtrG::operator =(TNodePtrG && Other)
```

Границы Ctags · строки 127–136

```
129 Если (this != &Other)
131   Если (_Object)
131     Вызывает ReleaseObject()
132   Записывает в _Object значение Other._Object
133   Записывает в Other._Object значение nullptr
135 Возвращает *this
```

<a id="sym-1595980"></a>

## Verse::Vst::TNodePtrG::operator =

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 140 · function

```
requires (std::is_convertible_v<OtherNodeType *,NodeType * > && (AllowNull||!OtherAllowNull))TNodePtrG & Verse::Vst::TNodePtrG::operator =(TNodePtrG<OtherNodeType,OtherAllowNull,AllocatorType,AllocatorArgsType...> && Other)
```

Границы Ctags · строки 140–146

```
142 Если (_Object)
142   Вызывает ReleaseObject()
143 Записывает в _Object значение Other._Object
144 Записывает в Other._Object значение nullptr
145 Возвращает *this
```

<a id="sym-1595981"></a>

## Verse::Vst::TNodePtrG::operator =

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 149 · function

```
TNodePtrG & Verse::Vst::TNodePtrG::operator =(uLang::NullPtrType)
```

Границы Ctags · строки 149–149

```
149 Операция — static_assert(AllowNull, "Cannot assign null to non-null TNodePtrG.");
149 Если (_Object)
149   Вызывает ReleaseObject()
149   Записывает в _Object значение nullptr
149 Возвращает *this
```

<a id="sym-1595982"></a>

## Verse::Vst::TNodePtrG::operator ->

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 152 · function

```
NodeType * Verse::Vst::TNodePtrG::operator ->() const
```

AST · строки 152–152

```
152 Вызывает ULANG_ASSERT(AllowNull || _Object)
152 Возвращает _Object
```

<a id="sym-1595983"></a>

## Verse::Vst::TNodePtrG::operator *

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 153 · function

```
NodeType & Verse::Vst::TNodePtrG::operator *() const
```

Границы Ctags · строки 153–153

```
153 Вызывает ULANG_ASSERT(_Object)
153 Возвращает *static_cast<NodeType*>(_Object)
```

<a id="sym-1595984"></a>

## Verse::Vst::TNodePtrG::Get

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 154 · function

```
NodeType * Verse::Vst::TNodePtrG::Get() const
```

AST · строки 154–154

```
154 Вызывает ULANG_ASSERT(AllowNull || _Object)
154 Возвращает _Object
```

<a id="sym-1595985"></a>

## Verse::Vst::TNodePtrG::operator NodeType*

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 155 · function

```
Verse::Vst::TNodePtrG::operator NodeType*() const
```

Границы Ctags · строки 155–155

```
155 Возвращает _Object
```

<a id="sym-1595986"></a>

## Verse::Vst::TNodePtrG::Reset

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 156 · function

```
void Verse::Vst::TNodePtrG::Reset()
```

AST · строки 156–156

```
156 Если (_Object)
156   Вызывает ReleaseObject()
156   Записывает в _Object значение nullptr
```

<a id="sym-1595987"></a>

## Verse::Vst::TNodePtrG::IsValid

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 157 · function

```
bool Verse::Vst::TNodePtrG::IsValid() const
```

Результат определяет оператор != для левого операнда _Object и правого операнда nullptr.

AST · строки 157–157

```
157 Возвращает _Object != nullptr
```

<a id="sym-1595988"></a>

## Verse::Vst::TNodePtrG::operator bool

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 160 · function

```
Verse::Vst::TNodePtrG::operator bool() const
```

Результат определяет оператор != для левого операнда _Object и правого операнда nullptr.

Границы Ctags · строки 160–160

```
160 Возвращает _Object != nullptr
```

<a id="sym-1595989"></a>

## Verse::Vst::TNodePtrG::operator !

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 161 · function

```
bool Verse::Vst::TNodePtrG::operator !() const
```

Результат определяет оператор == для левого операнда _Object и правого операнда nullptr.

AST · строки 161–161

```
161 Возвращает _Object == nullptr
```

<a id="sym-1595990"></a>

## Verse::Vst::TNodePtrG::As

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 165 · function

```
TNodePtrG<OtherNodeType,AllowNull,AllocatorType,AllocatorArgsType...> & Verse::Vst::TNodePtrG::As()
```

Границы Ctags · строки 165–165

```
165 Возвращает reinterpret_cast<TNodePtrG<OtherNodeType, AllowNull, AllocatorType, AllocatorArgsType...>&>(*this)
```

<a id="sym-1595991"></a>

## Verse::Vst::TNodePtrG::As

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 167 · function

```
const TNodePtrG<OtherNodeType,AllowNull,AllocatorType,AllocatorArgsType...> & Verse::Vst::TNodePtrG::As() const
```

Границы Ctags · строки 167–167

```
167 Возвращает reinterpret_cast<const TNodePtrG<OtherNodeType, AllowNull, AllocatorType, AllocatorArgsType...>&>(*this)
```

<a id="sym-1595992"></a>

## Verse::Vst::TNodePtrG::AsRef

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 170 · function

```
TNodePtrG<NodeType,false,AllocatorType,AllocatorArgsType...> & Verse::Vst::TNodePtrG::AsRef()
```

Границы Ctags · строки 170–175

```
172 Операция — static_assert(AllowNull, "Unnecessary AsRef on non-null TNodePtrG!");
173 Вызывает ULANG_ASSERTF(_Object, "Converting null TNodePtr to TNodeRef!")
174 Возвращает reinterpret_cast<TNodePtrG<NodeType, false, AllocatorType, AllocatorArgsType...>&>(*this)
```

<a id="sym-1595993"></a>

## Verse::Vst::TNodePtrG::AsRef

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 177 · function

```
const TNodePtrG<NodeType,false,AllocatorType,AllocatorArgsType...> & Verse::Vst::TNodePtrG::AsRef() const
```

Границы Ctags · строки 177–182

```
179 Операция — static_assert(AllowNull, "Unnecessary AsRef on non-null TNodePtrG!");
180 Вызывает ULANG_ASSERTF(_Object, "Converting null TNodePtr to TNodeRef!")
181 Возвращает reinterpret_cast<const TNodePtrG<NodeType, false, AllocatorType, AllocatorArgsType...>&>(*this)
```

<a id="sym-1595994"></a>

## Verse::Vst::TNodePtrG::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 185 · function

```
bool Verse::Vst::TNodePtrG::operator ==(uLang::NullPtrType) const
```

Результат определяет оператор == для левого операнда _Object и правого операнда nullptr.

AST · строки 185–185

```
185 Возвращает _Object == nullptr
```

<a id="sym-1595995"></a>

## Verse::Vst::TNodePtrG::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 186 · function

```
bool Verse::Vst::TNodePtrG::operator !=(uLang::NullPtrType) const
```

Результат определяет оператор != для левого операнда _Object и правого операнда nullptr.

AST · строки 186–186

```
186 Возвращает _Object != nullptr
```

<a id="sym-1595996"></a>

## Verse::Vst::TNodePtrG::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 187 · function

```
bool Verse::Vst::TNodePtrG::operator ==(NodeType * Other) const
```

Результат определяет оператор == для левого операнда _Object и правого операнда Other.

AST · строки 187–187

```
187 Возвращает _Object == Other
```

<a id="sym-1595997"></a>

## Verse::Vst::TNodePtrG::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 188 · function

```
bool Verse::Vst::TNodePtrG::operator !=(NodeType * Other) const
```

Результат определяет оператор != для левого операнда _Object и правого операнда Other.

AST · строки 188–188

```
188 Возвращает _Object != Other
```

<a id="sym-1595998"></a>

## Verse::Vst::TNodePtrG::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 189 · function

```
bool Verse::Vst::TNodePtrG::operator ==(const TNodePtrG & Other) const
```

Результат определяет оператор == для левого операнда _Object и правого операнда Other._Object.

AST · строки 189–189

```
189 Возвращает _Object == Other._Object
```

<a id="sym-1595999"></a>

## Verse::Vst::TNodePtrG::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 190 · function

```
bool Verse::Vst::TNodePtrG::operator !=(const TNodePtrG & Other) const
```

Результат определяет оператор != для левого операнда _Object и правого операнда Other._Object.

AST · строки 190–190

```
190 Возвращает _Object != Other._Object
```

<a id="sym-1596000"></a>

## Verse::Vst::TNodePtrG::operator ==

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 192 · function

```
bool Verse::Vst::TNodePtrG::operator ==(const TNodePtrG<OtherNodeType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other) const
```

Результат определяет оператор == для левого операнда _Object и правого операнда Other._Object.

AST · строки 192–192

```
192 Возвращает _Object == Other._Object
```

