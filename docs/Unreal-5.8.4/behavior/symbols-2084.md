# Записи 2083001–2084000

[По модулям](README.md) · [Предыдущий том](symbols-2083.md) · [Следующий том](symbols-2085.md)

<a id="sym-2083001"></a>

## ast_node::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 87 · prototype

```
ir_rvalue * ast_node::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Комментарий исходника

```
Convert the AST node to the high-level intermediate representation
```

<a id="sym-2083002"></a>

## ast_node::get_location

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 98 · function

```
struct:YYLTYPE ast_node::get_location(void) const
```

AST · строки 98–109

```
100 Объявляет — struct YYLTYPE locp;
102 Записывает в locp.source_file значение this->location.source_file
103 Записывает в locp.first_line значение this->location.line
104 Записывает в locp.first_column значение this->location.column
105 Записывает в locp.last_line значение locp.first_line
106 Записывает в locp.last_column значение locp.first_column
108 Возвращает locp
```

<a id="sym-2083003"></a>

## ast_node::set_location

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 116 · function

```
void ast_node::set_location(const struct YYLTYPE & locp)
```

AST · строки 116–121

```
118 Записывает в this->location.source_file значение locp.source_file
119 Записывает в this->location.line значение locp.first_line
120 Записывает в this->location.column значение locp.first_column
```

<a id="sym-2083004"></a>

## ast_node::print_attributes

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 126 · prototype

```
void ast_node::print_attributes() const
```

Комментарий исходника

```
Print attributes attached to a node.
```

<a id="sym-2083005"></a>

## ast_node::GetSourceLocation

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 138 · function

```
SSourceLocation ast_node::GetSourceLocation(const _mesa_glsl_parse_state * State) const
```

AST · строки 138–145

```
140 Объявляет — SSourceLocation Location;
141 Записывает в Location.SourceFile значение location.source_file ? location.source_file : (State->current_source_file ? State->current_source_file : State->base_source_file)
142 Записывает в Location.Line значение location.line
143 Записывает в Location.Column значение location.column
144 Возвращает Location
```

<a id="sym-2083006"></a>

## ast_node::ast_node

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 158 · prototype

```
ast_node::ast_node(void)
```

Комментарий исходника

```
The only constructor is protected so that only derived class objects can
be created.
```

<a id="sym-2083007"></a>

## ast_expression::ast_expression

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 232 · prototype

```
ast_expression::ast_expression(int oper,ast_expression *,ast_expression *,ast_expression *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083008"></a>

## ast_expression::ast_expression

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 235 · function

```
ast_expression::ast_expression(const char * identifier)
```

AST · строки 235–243

```
235 Инициализирует — : oper(ast_identifier)
238 Записывает в subexpressions[0] значение NULL
239 Записывает в subexpressions[1] значение NULL
240 Записывает в subexpressions[2] значение NULL
241 Записывает в primary_expression.identifier значение identifier
242 Записывает в this->non_lvalue_description значение NULL
```

<a id="sym-2083009"></a>

## ast_expression::operator_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 245 · prototype

```
const char * ast_expression::operator_string(enum ast_operators op)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083010"></a>

## ast_expression::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 247 · prototype

```
ir_rvalue * ast_expression::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083011"></a>

## ast_expression::initializer_hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 254 · prototype

```
ir_rvalue * ast_expression::initializer_hir(exec_list * instructions,_mesa_glsl_parse_state * state,const glsl_type * initializer_type)
```

Комментарий исходника

```
Initializers are provided with the type they are initializing. Initializers
that are simple expressions don't require that the type be known.
```

<a id="sym-2083012"></a>

## ast_expression::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 256 · prototype

```
void ast_expression::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083013"></a>

## ast_expression_bin::ast_expression_bin

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 295 · prototype

```
ast_expression_bin::ast_expression_bin(int oper,ast_expression *,ast_expression *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083014"></a>

## ast_expression_bin::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 297 · prototype

```
void ast_expression_bin::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083015"></a>

## ast_function_expression::ast_function_expression

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 306 · function

```
ast_function_expression::ast_function_expression(ast_expression * callee)
```

AST · строки 306–312

```
307 Инициализирует — : ast_expression(ast_function_call, callee, NULL, NULL), cons(false)
310 Пустое тело функции.
```

<a id="sym-2083016"></a>

## ast_function_expression::ast_function_expression

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 314 · function

```
ast_function_expression::ast_function_expression(class ast_type_specifier * type)
```

AST · строки 314–320

```
315 Инициализирует — : ast_expression(ast_function_call, (ast_expression *)type, NULL, NULL), cons(true)
318 Пустое тело функции.
```

<a id="sym-2083017"></a>

## ast_function_expression::is_constructor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 322 · function

```
bool ast_function_expression::is_constructor() const
```

AST · строки 322–325

```
324 Возвращает cons
```

<a id="sym-2083018"></a>

## ast_function_expression::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 327 · prototype

```
ir_rvalue * ast_function_expression::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083019"></a>

## ast_initializer_list_expression::ast_initializer_list_expression

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 344 · function

```
ast_initializer_list_expression::ast_initializer_list_expression()
```

AST · строки 344–347

```
345 Инициализирует — : ast_expression(ast_initializer_list, NULL, NULL, NULL)
346 Пустое тело функции.
```

<a id="sym-2083020"></a>

## ast_initializer_list_expression::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 349 · prototype

```
ir_rvalue * ast_initializer_list_expression::hir(exec_list * instructions,_mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083021"></a>

## ast_initializer_list_expression::initializer_hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 351 · prototype

```
ir_rvalue * ast_initializer_list_expression::initializer_hir(exec_list * instructions,_mesa_glsl_parse_state * state,const glsl_type * initializer_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083022"></a>

## ast_compound_statement::ast_compound_statement

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 369 · prototype

```
ast_compound_statement::ast_compound_statement(int new_scope,ast_node * statements)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083023"></a>

## ast_compound_statement::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 370 · prototype

```
void ast_compound_statement::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083024"></a>

## ast_compound_statement::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 372 · prototype

```
ir_rvalue * ast_compound_statement::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083025"></a>

## ast_declaration::ast_declaration

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 382 · prototype

```
ast_declaration::ast_declaration(const char * identifier,int is_array,ast_expression * array_size,ast_expression * initializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083026"></a>

## ast_declaration::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 384 · prototype

```
void ast_declaration::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083027"></a>

## ast_type_qualifier::has_interpolation

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 473 · prototype

```
bool ast_type_qualifier::has_interpolation() const
```

Комментарий исходника

```
Return true if and only if an interpolation qualifier is present.
```

<a id="sym-2083028"></a>

## ast_type_qualifier::interpolation_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 485 · prototype

```
const char * ast_type_qualifier::interpolation_string() const
```

Комментарий исходника

```
\brief Return string representation of interpolation qualifier.

If an interpolation qualifier is present, then return that qualifier's
string representation. Otherwise, return null. For example, if the
noperspective bit is set, then this returns "noperspective".

If multiple interpolation qualifiers are somehow present, then the
returned string is undefined but not null.
```

<a id="sym-2083029"></a>

## ast_struct_specifier::ast_struct_specifier

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 491 · prototype

```
ast_struct_specifier::ast_struct_specifier(const char * identifier,ast_node * declarator_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083030"></a>

## ast_struct_specifier::ast_struct_specifier

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 493 · prototype

```
ast_struct_specifier::ast_struct_specifier(const char * identifier,const char * parent,ast_node * declarator_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083031"></a>

## ast_struct_specifier::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 495 · prototype

```
void ast_struct_specifier::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083032"></a>

## ast_struct_specifier::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 497 · prototype

```
ir_rvalue * ast_struct_specifier::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083033"></a>

## ast_cbuffer_declaration::ast_cbuffer_declaration

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 508 · prototype

```
ast_cbuffer_declaration::ast_cbuffer_declaration(const char * identifier,ast_node * declarator_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083034"></a>

## ast_cbuffer_declaration::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 509 · prototype

```
void ast_cbuffer_declaration::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083035"></a>

## ast_cbuffer_declaration::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 511 · prototype

```
ir_rvalue * ast_cbuffer_declaration::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083036"></a>

## ast_type_specifier::ast_type_specifier

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 522 · function

```
ast_type_specifier::ast_type_specifier(const char * name)
```

AST · строки 522–528

```
523 Инициализирует — : type_name(name), inner_type(NULL), structure(NULL), texture_ms_num_samples(1), patch_size(0), is_array(false), is_unsized_array(0), array_size(NULL), is_precision_statement(false), precision(ast_precision_none)
526 Пустое тело функции.
```

<a id="sym-2083037"></a>

## ast_type_specifier::ast_type_specifier

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 532 · function

```
ast_type_specifier::ast_type_specifier(const char * name,const char * inner_type_name)
```

AST · строки 532–538

```
533 Инициализирует — : type_name(name), inner_type(inner_type_name), structure(NULL), texture_ms_num_samples(1), patch_size(0), is_array(false), is_unsized_array(0), array_size(NULL), is_precision_statement(false), precision(ast_precision_none)
536 Пустое тело функции.
```

<a id="sym-2083038"></a>

## ast_type_specifier::ast_type_specifier

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 541 · function

```
ast_type_specifier::ast_type_specifier(const char * name,ast_struct_specifier * inner_type)
```

AST · строки 541–547

```
542 Инициализирует — : type_name(name), inner_type(nullptr), structure(NULL), InnerStructure(inner_type), texture_ms_num_samples(1), patch_size(0), is_array(false), is_unsized_array(0), array_size(NULL), is_precision_statement(false), precision(ast_precision_none)
545 Пустое тело функции.
```

<a id="sym-2083039"></a>

## ast_type_specifier::ast_type_specifier

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 550 · function

```
ast_type_specifier::ast_type_specifier(ast_struct_specifier * s)
```

AST · строки 550–556

```
551 Инициализирует — : type_name(s->name), inner_type(NULL), structure(s), texture_ms_num_samples(1), patch_size(0), is_array(false), is_unsized_array(0), array_size(NULL), is_precision_statement(false), precision(ast_precision_none)
554 Пустое тело функции.
```

<a id="sym-2083040"></a>

## ast_type_specifier::glsl_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 558 · prototype

```
const struct glsl_type * ast_type_specifier::glsl_type(const char ** name,struct _mesa_glsl_parse_state * state) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083041"></a>

## ast_type_specifier::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 562 · prototype

```
void ast_type_specifier::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083042"></a>

## ast_type_specifier::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 564 · prototype

```
ir_rvalue * ast_type_specifier::hir(exec_list *,struct _mesa_glsl_parse_state *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083043"></a>

## ast_type_specifier::IsStructuredOrRWStructuredBuffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 584 · function

```
bool ast_type_specifier::IsStructuredOrRWStructuredBuffer() const
```

AST · строки 584–590

```
586 Вызывает check(type_name)
587 Объявляет — const bool bStructuredBuffer = !strcmp(this->type_name, "StructuredBuffer");
588 Объявляет — const bool bRWStructuredBuffer = !strcmp(this->type_name, "RWStructuredBuffer");
589 Возвращает bStructuredBuffer || bRWStructuredBuffer
```

<a id="sym-2083044"></a>

## ast_fully_specified_type::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 598 · prototype

```
void ast_fully_specified_type::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083045"></a>

## ast_fully_specified_type::has_qualifiers

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 599 · prototype

```
bool ast_fully_specified_type::has_qualifiers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083046"></a>

## ast_declarator_list::ast_declarator_list

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 609 · prototype

```
ast_declarator_list::ast_declarator_list(ast_fully_specified_type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083047"></a>

## ast_declarator_list::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 610 · prototype

```
void ast_declarator_list::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083048"></a>

## ast_declarator_list::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 612 · prototype

```
ir_rvalue * ast_declarator_list::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083049"></a>

## ast_parameter_declarator::ast_parameter_declarator

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 633 · function

```
ast_parameter_declarator::ast_parameter_declarator()
```

AST · строки 633–640

```
635 Записывает в this->identifier значение NULL
636 Записывает в this->semantic значение NULL
637 Записывает в this->is_array значение false
638 Записывает в this->array_size значение 0
639 Записывает в this->default_value значение 0
```

<a id="sym-2083050"></a>

## ast_parameter_declarator::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 642 · prototype

```
void ast_parameter_declarator::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083051"></a>

## ast_parameter_declarator::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 644 · prototype

```
ir_rvalue * ast_parameter_declarator::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083052"></a>

## ast_parameter_declarator::parameters_to_hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 654 · prototype

```
void ast_parameter_declarator::parameters_to_hir(exec_list * ast_parameters,bool formal,exec_list * ir_parameters,unsigned * num_params,exec_list * ir_defaults,unsigned * num_defaults,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083053"></a>

## ast_function::ast_function

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 675 · prototype

```
ast_function::ast_function(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083054"></a>

## ast_function::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 677 · prototype

```
void ast_function::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083055"></a>

## ast_function::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 679 · prototype

```
ir_rvalue * ast_function::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083056"></a>

## ast_expression_statement::ast_expression_statement

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 716 · prototype

```
ast_expression_statement::ast_expression_statement(ast_expression *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083057"></a>

## ast_expression_statement::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 717 · prototype

```
void ast_expression_statement::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083058"></a>

## ast_expression_statement::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 719 · prototype

```
ir_rvalue * ast_expression_statement::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083059"></a>

## ast_case_label::ast_case_label

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 729 · prototype

```
ast_case_label::ast_case_label(ast_expression * test_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083060"></a>

## ast_case_label::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 730 · prototype

```
void ast_case_label::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083061"></a>

## ast_case_label::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 732 · prototype

```
ir_rvalue * ast_case_label::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083062"></a>

## ast_case_label_list::ast_case_label_list

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 745 · prototype

```
ast_case_label_list::ast_case_label_list(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083063"></a>

## ast_case_label_list::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 746 · prototype

```
void ast_case_label_list::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083064"></a>

## ast_case_label_list::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 748 · prototype

```
ir_rvalue * ast_case_label_list::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083065"></a>

## ast_case_statement::ast_case_statement

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 761 · prototype

```
ast_case_statement::ast_case_statement(ast_case_label_list * labels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083066"></a>

## ast_case_statement::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 762 · prototype

```
void ast_case_statement::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083067"></a>

## ast_case_statement::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 764 · prototype

```
ir_rvalue * ast_case_statement::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083068"></a>

## ast_case_statement_list::ast_case_statement_list

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 779 · prototype

```
ast_case_statement_list::ast_case_statement_list(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083069"></a>

## ast_case_statement_list::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 780 · prototype

```
void ast_case_statement_list::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083070"></a>

## ast_case_statement_list::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 782 · prototype

```
ir_rvalue * ast_case_statement_list::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083071"></a>

## ast_case_statement_list::sortlabels

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 785 · prototype

```
void ast_case_statement_list::sortlabels()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083072"></a>

## ast_switch_body::ast_switch_body

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 797 · prototype

```
ast_switch_body::ast_switch_body(ast_case_statement_list * stmts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083073"></a>

## ast_switch_body::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 798 · prototype

```
void ast_switch_body::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083074"></a>

## ast_switch_body::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 800 · prototype

```
ir_rvalue * ast_switch_body::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083075"></a>

## ast_selection_statement::ast_selection_statement

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 810 · prototype

```
ast_selection_statement::ast_selection_statement(ast_expression * condition,ast_node * then_statement,ast_node * else_statement)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083076"></a>

## ast_selection_statement::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 813 · prototype

```
void ast_selection_statement::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083077"></a>

## ast_selection_statement::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 815 · prototype

```
ir_rvalue * ast_selection_statement::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083078"></a>

## ast_switch_statement::ast_switch_statement

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 827 · prototype

```
ast_switch_statement::ast_switch_statement(ast_expression * test_expression,ast_node * body)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083079"></a>

## ast_switch_statement::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 829 · prototype

```
void ast_switch_statement::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083080"></a>

## ast_switch_statement::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 831 · prototype

```
ir_rvalue * ast_switch_statement::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083081"></a>

## ast_switch_statement::test_to_hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 838 · prototype

```
void ast_switch_statement::test_to_hir(exec_list *,struct _mesa_glsl_parse_state *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083082"></a>

## ast_iteration_statement::ast_iteration_statement

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 844 · prototype

```
ast_iteration_statement::ast_iteration_statement(int mode,ast_node * init,ast_node * condition,ast_expression * rest_expression,ast_node * body)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083083"></a>

## ast_iteration_statement::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 847 · prototype

```
void ast_iteration_statement::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083084"></a>

## ast_iteration_statement::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 849 · prototype

```
ir_rvalue * ast_iteration_statement::hir(exec_list *,struct _mesa_glsl_parse_state *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083085"></a>

## ast_iteration_statement::condition_to_hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 872 · prototype

```
void ast_iteration_statement::condition_to_hir(class ir_loop *,struct _mesa_glsl_parse_state *)
```

Комментарий исходника

```
Generate IR from the condition of a loop

This is factored out of ::hir because some loops have the condition
test at the top (for and while), and others have it at the end (do-while).
```

<a id="sym-2083086"></a>

## ast_jump_statement::ast_jump_statement

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 879 · prototype

```
ast_jump_statement::ast_jump_statement(int mode,ast_expression * return_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083087"></a>

## ast_jump_statement::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 880 · prototype

```
void ast_jump_statement::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083088"></a>

## ast_jump_statement::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 882 · prototype

```
ir_rvalue * ast_jump_statement::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083089"></a>

## ast_function_definition::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 901 · prototype

```
void ast_function_definition::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083090"></a>

## ast_function_definition::hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 904 · prototype

```
ir_rvalue * ast_function_definition::hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083091"></a>

## ast_function_definition::convert_attribute_args

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 914 · prototype

```
bool ast_function_definition::convert_attribute_args(ast_attribute * attrib,Type * results,const int expected_arg_count,const char * expected_type,bool (glsl_type::* type_check)(void)const,struct _mesa_glsl_parse_state * state) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083092"></a>

## ast_function_definition::convert_enum_attribute_args

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 918 · prototype

```
void ast_function_definition::convert_enum_attribute_args(ast_attribute * attrib,T & result,const char ** strings,const T * values,const size_t num_values,struct _mesa_glsl_parse_state * state) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083093"></a>

## ast_attribute_arg::ast_attribute_arg

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 930 · function

```
ast_attribute_arg::ast_attribute_arg(const char * arg)
```

AST · строки 930–933

```
930 Инициализирует — : is_string(true)
932 Записывает в argument.string_argument значение arg
```

<a id="sym-2083094"></a>

## ast_attribute_arg::ast_attribute_arg

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 935 · function

```
ast_attribute_arg::ast_attribute_arg(ast_expression * exp)
```

AST · строки 935–938

```
935 Инициализирует — : is_string(false)
937 Записывает в argument.exp_argument значение exp
```

<a id="sym-2083095"></a>

## ast_attribute_arg::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 940 · prototype

```
void ast_attribute_arg::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083096"></a>

## ast_attribute::ast_attribute

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 957 · function

```
ast_attribute::ast_attribute(const char * name)
```

AST · строки 957–959

```
957 Инициализирует — : attribute_name(name)
958 Пустое тело функции.
```

<a id="sym-2083097"></a>

## ast_attribute::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 962 · prototype

```
void ast_attribute::print(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083098"></a>

## _mesa_ast_to_hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 971 · prototype

```
void _mesa_ast_to_hir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083099"></a>

## _mesa_ast_print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 973 · prototype

```
void _mesa_ast_print(struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083100"></a>

## _mesa_ast_field_selection_to_hir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 975 · prototype

```
ir_rvalue * _mesa_ast_field_selection_to_hir(const ast_expression * expr,exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083101"></a>

## emit_function

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 978 · prototype

```
void emit_function(_mesa_glsl_parse_state * state,ir_function * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083102"></a>

## convert_component

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 980 · prototype

```
ir_rvalue * convert_component(ir_rvalue * src,const glsl_type * desired_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083103"></a>

## exec_node::operator new

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 82 · function

```
void * exec_node::operator new(size_t size,void * ctx)
```

AST · строки 82–90

```
84 Объявляет — void *node;
86 Записывает в node значение ralloc_size(ctx, size)
89 Возвращает node
```

<a id="sym-2083104"></a>

## exec_node::operator delete

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 94 · function

```
void exec_node::operator delete(void * node)
```

Передаёт управление ralloc_free с аргументами node. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает ralloc_free(node)
```

<a id="sym-2083105"></a>

## exec_node::exec_node

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 99 · function

```
exec_node::exec_node()
```

AST · строки 99–102

```
99 Инициализирует — : next(nullptr), prev(nullptr)
100 Пустое тело функции.
```

<a id="sym-2083106"></a>

## exec_node::get_next

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 104 · function

```
const exec_node * exec_node::get_next() const
```

AST · строки 104–107

```
106 Возвращает next
```

<a id="sym-2083107"></a>

## exec_node::get_next

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 109 · function

```
exec_node * exec_node::get_next()
```

AST · строки 109–112

```
111 Возвращает next
```

<a id="sym-2083108"></a>

## exec_node::get_prev

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 114 · function

```
const exec_node * exec_node::get_prev() const
```

AST · строки 114–117

```
116 Возвращает prev
```

<a id="sym-2083109"></a>

## exec_node::get_prev

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 119 · function

```
exec_node * exec_node::get_prev()
```

AST · строки 119–122

```
121 Возвращает prev
```

<a id="sym-2083110"></a>

## exec_node::remove

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 124 · function

```
void exec_node::remove()
```

AST · строки 124–133

```
126 Вызывает check(next)
127 Записывает в next->prev значение prev
128 Вызывает check(prev)
129 Записывает в prev->next значение next
131 Записывает в next значение nullptr
132 Записывает в prev значение nullptr
```

<a id="sym-2083111"></a>

## exec_node::self_link

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 140 · function

```
void exec_node::self_link()
```

AST · строки 140–144

```
142 Записывает в next значение this
143 Записывает в prev значение this
```

<a id="sym-2083112"></a>

## exec_node::insert_after

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 149 · function

```
void exec_node::insert_after(exec_node * after)
```

AST · строки 149–157

```
151 Записывает в after->next значение this->next
152 Записывает в after->prev значение this
154 Вызывает check(this->next)
155 Записывает в this->next->prev значение after
156 Записывает в this->next значение after
```

<a id="sym-2083113"></a>

## exec_node::insert_before

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 161 · function

```
void exec_node::insert_before(exec_node * before)
```

AST · строки 161–169

```
163 Записывает в before->next значение this
164 Записывает в before->prev значение this->prev
166 Вызывает check(this->prev)
167 Записывает в this->prev->next значение before
168 Записывает в this->prev значение before
```

<a id="sym-2083114"></a>

## exec_node::insert_before

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 174 · prototype

```
void exec_node::insert_before(struct exec_list * before)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083144)

Комментарий исходника

```
Insert another list in the list before the current node
```

<a id="sym-2083115"></a>

## exec_node::replace_with

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 179 · function

```
void exec_node::replace_with(exec_node * replacement)
```

AST · строки 179–188

```
181 Записывает в replacement->prev значение this->prev
182 Записывает в replacement->next значение this->next
184 Вызывает check(this->prev)
185 Записывает в this->prev->next значение replacement
186 Вызывает check(this->next)
187 Записывает в this->next->prev значение replacement
```

<a id="sym-2083116"></a>

## exec_node::is_tail_sentinel

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 193 · function

```
bool exec_node::is_tail_sentinel() const
```

Результат определяет оператор == для левого операнда this->next и правого операнда nullptr.

AST · строки 193–196

```
195 Возвращает this->next == nullptr
```

<a id="sym-2083117"></a>

## exec_node::is_head_sentinel

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 201 · function

```
bool exec_node::is_head_sentinel() const
```

Результат определяет оператор == для левого операнда this->prev и правого операнда nullptr.

AST · строки 201–204

```
203 Возвращает this->prev == nullptr
```

<a id="sym-2083118"></a>

## exec_node::check_invariants

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 206 · function

```
bool exec_node::check_invariants() const
```

AST · строки 206–217

```
208 Если (prev && prev->next != this)
210   Возвращает false
212 Если (next && next->prev != this)
214   Возвращает false
216 Возвращает true
```

<a id="sym-2083119"></a>

## iterator::next

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 250 · function

```
void iterator::next()
```

AST · строки 250–252

```
251 Пустое тело функции.
```

<a id="sym-2083120"></a>

## iterator::get

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 254 · function

```
void * iterator::get()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 254–257

```
256 Возвращает nullptr
```

<a id="sym-2083121"></a>

## iterator::has_next

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 259 · function

```
bool iterator::has_next() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 259–262

```
261 Возвращает false
```

<a id="sym-2083122"></a>

## exec_list_iterator::exec_list_iterator

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 267 · function

```
exec_list_iterator::exec_list_iterator(exec_node * n)
```

AST · строки 267–270

```
267 Инициализирует — : node(n), _next(n->next)
268 Пустое тело функции.
```

<a id="sym-2083123"></a>

## exec_list_iterator::next

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 272 · function

```
void exec_list_iterator::next()
```

AST · строки 272–276

```
274 Записывает в node значение _next
275 Записывает в _next значение node->next
```

<a id="sym-2083124"></a>

## exec_list_iterator::remove

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 278 · function

```
void exec_list_iterator::remove()
```

Передаёт управление node->remove без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает node->remove()
```

<a id="sym-2083125"></a>

## exec_list_iterator::get

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 283 · function

```
exec_node * exec_list_iterator::get()
```

AST · строки 283–286

```
285 Возвращает node
```

<a id="sym-2083126"></a>

## exec_list_iterator::has_next

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 288 · function

```
bool exec_list_iterator::has_next() const
```

Результат определяет оператор != для левого операнда _next и правого операнда nullptr.

AST · строки 288–291

```
290 Возвращает _next != nullptr
```

<a id="sym-2083127"></a>

## exec_list::operator new

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 311 · function

```
void * exec_list::operator new(size_t size,void * ctx)
```

AST · строки 311–319

```
313 Объявляет — void *node;
315 Записывает в node значение ralloc_size(ctx, size)
318 Возвращает node
```

<a id="sym-2083128"></a>

## exec_list::operator delete

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 323 · function

```
void exec_list::operator delete(void * node)
```

Передаёт управление ralloc_free с аргументами node. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает ralloc_free(node)
```

<a id="sym-2083129"></a>

## exec_list::exec_list

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 328 · function

```
exec_list::exec_list()
```

Передаёт управление make_empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает make_empty()
```

<a id="sym-2083130"></a>

## exec_list::make_empty

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 333 · function

```
void exec_list::make_empty()
```

AST · строки 333–338

```
335 Записывает в head значение (exec_node *) & tail
336 Записывает в tail значение nullptr
337 Записывает в tail_pred значение (exec_node *) & head
```

<a id="sym-2083131"></a>

## exec_list::is_empty

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 340 · function

```
bool exec_list::is_empty() const
```

AST · строки 340–356

```
355 Возвращает *((volatile exec_node **)&head) == (exec_node *) &tail
```

<a id="sym-2083132"></a>

## exec_list::get_head

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 358 · function

```
const exec_node * exec_list::get_head() const
```

AST · строки 358–361

```
360 Возвращает !is_empty() ? head : nullptr
```

<a id="sym-2083133"></a>

## exec_list::get_head

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 363 · function

```
exec_node * exec_list::get_head()
```

AST · строки 363–366

```
365 Возвращает !is_empty() ? head : nullptr
```

<a id="sym-2083134"></a>

## exec_list::get_tail

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 368 · function

```
const exec_node * exec_list::get_tail() const
```

AST · строки 368–371

```
370 Возвращает !is_empty() ? tail_pred : nullptr
```

<a id="sym-2083135"></a>

## exec_list::get_tail

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 373 · function

```
exec_node * exec_list::get_tail()
```

AST · строки 373–376

```
375 Возвращает !is_empty() ? tail_pred : nullptr
```

<a id="sym-2083136"></a>

## exec_list::push_head

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 378 · function

```
void exec_list::push_head(exec_node * n)
```

AST · строки 378–385

```
380 Записывает в n->next значение head
381 Записывает в n->prev значение (exec_node *) &head
383 Записывает в n->next->prev значение n
384 Записывает в head значение n
```

<a id="sym-2083137"></a>

## exec_list::push_tail

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 387 · function

```
void exec_list::push_tail(exec_node * n)
```

AST · строки 387–394

```
389 Записывает в n->next значение (exec_node *) &tail
390 Записывает в n->prev значение tail_pred
392 Записывает в n->prev->next значение n
393 Записывает в tail_pred значение n
```

<a id="sym-2083138"></a>

## exec_list::push_degenerate_list_at_head

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 396 · function

```
void exec_list::push_degenerate_list_at_head(exec_node * n)
```

AST · строки 396–404

```
400 Записывает в n->prev->next значение head
401 Записывает в head->prev значение n->prev
402 Записывает в n->prev значение (exec_node *) &head
403 Записывает в head значение n
```

<a id="sym-2083139"></a>

## exec_list::pop_head

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 414 · function

```
exec_node * exec_list::pop_head()
```

AST · строки 414–421

```
416 Объявляет — exec_node *const n = this->get_head();
417 Если (n != nullptr)
418   Вызывает n->remove()
420 Возвращает n
```

<a id="sym-2083140"></a>

## exec_list::move_nodes_to

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 426 · function

```
void exec_list::move_nodes_to(exec_list * target)
```

AST · строки 426–440

```
428 Если (is_empty())
429   Вызывает target->make_empty()
430 Иначе
431   Записывает в target->head значение head
432   Записывает в target->tail значение nullptr
433   Записывает в target->tail_pred значение tail_pred
435   Записывает в target->head->prev значение (exec_node *) &target->head
436   Записывает в target->tail_pred->next значение (exec_node *) &target->tail
438   Вызывает make_empty()
```

<a id="sym-2083141"></a>

## exec_list::append_list

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 446 · function

```
void exec_list::append_list(exec_list * source)
```

AST · строки 446–464

```
448 Если (source->is_empty())
449   Завершает вызов без значения
453 Записывает в this->tail_pred->next значение source->head
454 Записывает в source->head->prev значение this->tail_pred
458 Записывает в this->tail_pred значение source->tail_pred
459 Записывает в this->tail_pred->next значение (exec_node *) &this->tail
463 Вызывает source->make_empty()
```

<a id="sym-2083142"></a>

## exec_list::iterator

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 466 · function

```
exec_list_iterator exec_list::iterator()
```

Возвращает результат exec_list_iterator с аргументами head. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–469

```
468 Возвращает exec_list_iterator(head)
```

<a id="sym-2083143"></a>

## exec_list::iterator

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 471 · function

```
exec_list_iterator exec_list::iterator() const
```

AST · строки 471–474

```
473 Возвращает exec_list_iterator((exec_node *) head)
```

<a id="sym-2083144"></a>

## exec_node::insert_before

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 480 · function

```
void exec_node::insert_before(exec_list * before)
```

AST · строки 480–492

```
482 Если (before->is_empty())
483   Завершает вызов без значения
485 Записывает в before->tail_pred->next значение this
486 Записывает в before->head->prev значение this->prev
488 Записывает в this->prev->next значение before->head
489 Записывает в this->prev значение before->tail_pred
491 Вызывает before->make_empty()
```

<a id="sym-2083145"></a>

## check_list_integrity

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/cclist.h, строка 525 · function

```
bool check_list_integrity(exec_list * list)
```

AST с фрагментами · строки 525–536

```
527 Вызывает foreach_iter(exec_list_iterator, iter, *list)
529 Объявляет — exec_node *node = (exec_node *)iter.get();
530 Если (node->check_invariants() == false)
532   Возвращает false
535 Возвращает true
```

<a id="sym-2083146"></a>

## glcpp_restart

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 280 · prototype

```
void glcpp_restart(FILE * input_file,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083204)

<a id="sym-2083147"></a>

## glcpp__switch_to_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 281 · prototype

```
void glcpp__switch_to_buffer(YY_BUFFER_STATE new_buffer,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083205)

<a id="sym-2083148"></a>

## glcpp__create_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 282 · prototype

```
YY_BUFFER_STATE glcpp__create_buffer(FILE * file,int size,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083207)

<a id="sym-2083149"></a>

## glcpp__delete_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 283 · prototype

```
void glcpp__delete_buffer(YY_BUFFER_STATE b,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083208)

<a id="sym-2083150"></a>

## glcpp__flush_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 284 · prototype

```
void glcpp__flush_buffer(YY_BUFFER_STATE b,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083210)

<a id="sym-2083151"></a>

## glcpp_push_buffer_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 285 · prototype

```
void glcpp_push_buffer_state(YY_BUFFER_STATE new_buffer,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083211)

<a id="sym-2083152"></a>

## glcpp_pop_buffer_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 286 · prototype

```
void glcpp_pop_buffer_state(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083212)

<a id="sym-2083153"></a>

## glcpp_ensure_buffer_stack

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 288 · prototype

```
void glcpp_ensure_buffer_stack(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083213)

<a id="sym-2083154"></a>

## glcpp__load_buffer_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 289 · prototype

```
void glcpp__load_buffer_state(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083206)

<a id="sym-2083155"></a>

## glcpp__init_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 290 · prototype

```
void glcpp__init_buffer(YY_BUFFER_STATE b,FILE * file,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083209)

<a id="sym-2083156"></a>

## glcpp__scan_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 294 · prototype

```
YY_BUFFER_STATE glcpp__scan_buffer(char * base,yy_size_t size,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083214)

<a id="sym-2083157"></a>

## glcpp__scan_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 295 · prototype

```
YY_BUFFER_STATE glcpp__scan_string(yyconst char * yy_str,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083215)

<a id="sym-2083158"></a>

## glcpp__scan_bytes

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 296 · prototype

```
YY_BUFFER_STATE glcpp__scan_bytes(yyconst char * bytes,int len,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083216)

<a id="sym-2083159"></a>

## glcpp_alloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 298 · prototype

```
void * glcpp_alloc(yy_size_t,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083245)

<a id="sym-2083160"></a>

## glcpp_realloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 299 · prototype

```
void * glcpp_realloc(void *,yy_size_t,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083246)

<a id="sym-2083161"></a>

## glcpp_free

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 300 · prototype

```
void glcpp_free(void *,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083247)

<a id="sym-2083162"></a>

## yy_get_previous_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 337 · prototype

```
yy_state_type yy_get_previous_state(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083200)

<a id="sym-2083163"></a>

## yy_try_NUL_trans

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 338 · prototype

```
yy_state_type yy_try_NUL_trans(yy_state_type current_state,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083201)

<a id="sym-2083164"></a>

## yy_get_next_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 339 · prototype

```
int yy_get_next_buffer(yyscan_t yyscanner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083165"></a>

## yy_fatal_error

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 340 · prototype

```
void yy_fatal_error(yyconst char msg[],yyscan_t yyscanner)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2318](symbols-2084.md#sym-2083229) · [строка 2333](symbols-2084.md#sym-2083230) · [строка 3699](symbols-2084.md#sym-2083560) · [строка 3714](symbols-2084.md#sym-2083561)

<a id="sym-2083166"></a>

## glcpp_get_column

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 626 · prototype

```
int glcpp_get_column(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083223)

Комментарий исходника

```
Flex annoyingly generates some functions without making them
static. Let's declare them here.
```

<a id="sym-2083167"></a>

## glcpp_set_column

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 627 · prototype

```
void glcpp_set_column(int column_no,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083230)

<a id="sym-2083168"></a>

## yy_init_globals

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 714 · prototype

```
int yy_init_globals(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083241)

<a id="sym-2083169"></a>

## glcpp_lex_init

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 722 · prototype

```
int glcpp_lex_init(yyscan_t * scanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083239)

<a id="sym-2083170"></a>

## glcpp_lex_init_extra

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 724 · prototype

```
int glcpp_lex_init_extra(YY_EXTRA_TYPE user_defined,yyscan_t * scanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083240)

<a id="sym-2083171"></a>

## glcpp_lex_destroy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 729 · prototype

```
int glcpp_lex_destroy(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083242)

<a id="sym-2083172"></a>

## glcpp_get_debug

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 731 · prototype

```
int glcpp_get_debug(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083233)

<a id="sym-2083173"></a>

## glcpp_set_debug

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 733 · prototype

```
void glcpp_set_debug(int debug_flag,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083234)

<a id="sym-2083174"></a>

## glcpp_get_extra

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 735 · prototype

```
YY_EXTRA_TYPE glcpp_get_extra(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083221)

<a id="sym-2083175"></a>

## glcpp_set_extra

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 737 · prototype

```
void glcpp_set_extra(YY_EXTRA_TYPE user_defined,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083228)

<a id="sym-2083176"></a>

## glcpp_get_in

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 739 · prototype

```
FILE * glcpp_get_in(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083224)

<a id="sym-2083177"></a>

## glcpp_set_in

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 741 · prototype

```
void glcpp_set_in(FILE * in_str,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083231)

<a id="sym-2083178"></a>

## glcpp_get_out

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 743 · prototype

```
FILE * glcpp_get_out(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083225)

<a id="sym-2083179"></a>

## glcpp_set_out

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 745 · prototype

```
void glcpp_set_out(FILE * out_str,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083232)

<a id="sym-2083180"></a>

## glcpp_get_leng

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 747 · prototype

```
int glcpp_get_leng(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083226)

<a id="sym-2083181"></a>

## glcpp_get_text

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 749 · prototype

```
char * glcpp_get_text(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083227)

<a id="sym-2083182"></a>

## glcpp_get_lineno

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 751 · prototype

```
int glcpp_get_lineno(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083222)

<a id="sym-2083183"></a>

## glcpp_set_lineno

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 753 · prototype

```
void glcpp_set_lineno(int line_number,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083229)

<a id="sym-2083184"></a>

## glcpp_get_lval

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 755 · prototype

```
YYSTYPE * glcpp_get_lval(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083235)

<a id="sym-2083185"></a>

## glcpp_set_lval

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 757 · prototype

```
void glcpp_set_lval(YYSTYPE * yylval_param,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083236)

<a id="sym-2083186"></a>

## glcpp_get_lloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 759 · prototype

```
YYLTYPE * glcpp_get_lloc(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083237)

<a id="sym-2083187"></a>

## glcpp_set_lloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 761 · prototype

```
void glcpp_set_lloc(YYLTYPE * yylloc_param,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083238)

<a id="sym-2083188"></a>

## glcpp_wrap

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 769 · prototype

```
int glcpp_wrap(yyscan_t yyscanner)
```

[Одноимённые определения макроса](macros.md#macro-2302)

<a id="sym-2083189"></a>

## glcpp_wrap

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 771 · prototype

```
int glcpp_wrap(yyscan_t yyscanner)
```

[Одноимённые определения макроса](macros.md#macro-2302)

<a id="sym-2083190"></a>

## yyunput

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 775 · prototype

```
void yyunput(int c,char * buf_ptr,yyscan_t yyscanner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083191"></a>

## yy_flex_strncpy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 778 · prototype

```
void yy_flex_strncpy(char *,yyconst char *,int,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083243)

<a id="sym-2083192"></a>

## yy_flex_strlen

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 782 · prototype

```
int yy_flex_strlen(yyconst char *,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083244)

<a id="sym-2083193"></a>

## yyinput

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 788 · prototype

```
int yyinput(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083203)

<a id="sym-2083194"></a>

## input

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 790 · prototype

```
int input(yyscan_t yyscanner)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1778](symbols-2084.md#sym-2083203) · [строка 3199](symbols-2084.md#sym-2083537)

<a id="sym-2083195"></a>

## yy_push_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 795 · prototype

```
void yy_push_state(int new_state,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083217)

<a id="sym-2083196"></a>

## yy_pop_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 797 · prototype

```
void yy_pop_state(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083218)

<a id="sym-2083197"></a>

## yy_top_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 799 · prototype

```
int yy_top_state(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083219)

<a id="sym-2083198"></a>

## glcpp_lex

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 876 · prototype

```
int glcpp_lex(YYSTYPE * yylval_param,YYLTYPE * yylloc_param,yyscan_t yyscanner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083199"></a>

## glcpp_restart

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 1598 · prototype

```
glcpp_restart(yyin,yyscanner)
```

Вхождение вызова · строки 1598–1598

```
1598 В теле другой функции вызывается glcpp_restart(yyin ,yyscanner). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2083200"></a>

## yy_get_previous_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 1631 · function

```
yy_state_type yy_get_previous_state(yyscan_t yyscanner)
```

AST · строки 1631–1657

```
1633 Объявляет — register yy_state_type yy_current_state;
1634 Объявляет — register char *yy_cp;
1635 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
1637 Записывает в yy_current_state значение yyg->yy_start
1638 Обновляет yy_current_state операцией += с YY_AT_BOL()
1640 Записывает в yyg->yy_state_ptr значение yyg->yy_state_buf
1641 Записывает в *yyg->yy_state_ptr++ значение yy_current_state
1643 Цикл — for ( yy_cp = yyg->yytext_ptr + YY_MORE_ADJ; yy_cp < yyg->yy_c_buf_p; ++yy_cp )
1645   Объявляет — register YY_CHAR yy_c = (*yy_cp ? yy_ec[YY_SC_TO_UI(*yy_cp)] : 1);
1646   Цикл с условием — while ( yy_chk[yy_base[yy_current_state] + yy_c] != yy_current_state )
1648     Записывает в yy_current_state значение (int) yy_def[yy_current_state]
1649     Если ( yy_current_state >= 151 )
1650       Записывает в yy_c значение yy_meta[(unsigned int) yy_c]
1652   Записывает в yy_current_state значение yy_nxt[yy_base[yy_current_state] + (unsigned int) yy_c]
1653   Записывает в *yyg->yy_state_ptr++ значение yy_current_state
1656 Возвращает yy_current_state
```

<a id="sym-2083201"></a>

## yy_try_NUL_trans

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 1664 · function

```
yy_state_type yy_try_NUL_trans(yy_state_type yy_current_state,yyscan_t yyscanner)
```

AST · строки 1664–1682

```
1666 Объявляет — register int yy_is_jam;
1667 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
1669 Объявляет — register YY_CHAR yy_c = 1;
1670 Цикл с условием — while ( yy_chk[yy_base[yy_current_state] + yy_c] != yy_current_state )
1672   Записывает в yy_current_state значение (int) yy_def[yy_current_state]
1673   Если ( yy_current_state >= 151 )
1674     Записывает в yy_c значение yy_meta[(unsigned int) yy_c]
1676 Записывает в yy_current_state значение yy_nxt[yy_base[yy_current_state] + (unsigned int) yy_c]
1677 Записывает в yy_is_jam значение (yy_current_state == 150)
1678 Если ( ! yy_is_jam )
1679   Записывает в *yyg->yy_state_ptr++ значение yy_current_state
1681 Возвращает yy_is_jam ? 0 : yy_current_state
```

<a id="sym-2083202"></a>

## yyunput

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 1684 · function

```
void yyunput(int c,register char * yy_bp,yyscan_t yyscanner)
```

AST · строки 1684–1720

```
1686 Объявляет — register char *yy_cp;
1687 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
1689 Записывает в yy_cp значение yyg->yy_c_buf_p
1692 Записывает в *yy_cp значение yyg->yy_hold_char
1694 Если ( yy_cp < YY_CURRENT_BUFFER_LVALUE->yy_ch_buf + 2 )
1697   Объявляет — register int number_to_move = yyg->yy_n_chars + 2;
1698   Объявляет — register char *dest = &YY_CURRENT_BUFFER_LVALUE->yy_ch_buf[ YY_CURRENT_BUFFER_LVALUE->yy_buf_size + 2];
1700   Объявляет — register char *source = &YY_CURRENT_BUFFER_LVALUE->yy_ch_buf[number_to_move];
1703   Цикл с условием — while ( source > YY_CURRENT_BUFFER_LVALUE->yy_ch_buf )
1704     Записывает в *--dest значение *--source
1706   Обновляет yy_cp операцией += с (int) (dest - source)
1707   Обновляет yy_bp операцией += с (int) (dest - source)
1708   Записывает в YY_CURRENT_BUFFER_LVALUE->yy_n_chars значение yyg->yy_n_chars = YY_CURRENT_BUFFER_LVALUE->yy_buf_size
1711   Если ( yy_cp < YY_CURRENT_BUFFER_LVALUE->yy_ch_buf + 2 )
1712     Вызывает YY_FATAL_ERROR( "flex scanner push-back overflow" )
1715 Записывает в *--yy_cp значение (char) c
1717 Записывает в yyg->yytext_ptr значение yy_bp
1718 Записывает в yyg->yy_hold_char значение *yy_cp
1719 Записывает в yyg->yy_c_buf_p значение yy_cp
```

<a id="sym-2083203"></a>

## yyinput

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 1724 · function

```
int yyinput(yyscan_t yyscanner)
```

AST · строки 1724–1796

```
1730 Объявляет — int c;
1731 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
1733 Записывает в *yyg->yy_c_buf_p значение yyg->yy_hold_char
1735 Если ( *yyg->yy_c_buf_p == YY_END_OF_BUFFER_CHAR )
1741   Если ( yyg->yy_c_buf_p < &YY_CURRENT_BUFFER_LVALUE->yy_ch_buf[yyg->yy_n_chars] )
1743     Записывает в *yyg->yy_c_buf_p значение '\0'
1745   Иначе
1747     Объявляет — int offset = yyg->yy_c_buf_p - yyg->yytext_ptr;
1748     Операция — ++yyg->yy_c_buf_p
1750     Выбор ветви — switch ( yy_get_next_buffer( yyscanner ) )
1752       Ветка EOB_ACT_LAST_MATCH
1764         Вызывает glcpp_restart(yyin ,yyscanner)
1768       Ветка EOB_ACT_END_OF_FILE
1770         Если ( glcpp_wrap(yyscanner ) )
1771           Возвращает EOF
1773         Если ( ! yyg->yy_did_buffer_switch_on_eof )
1774           Операция — YY_NEW_FILE
1775         Ветка препроцессора — #ifdef __cplusplus
1776           Возвращает yyinput(yyscanner)
1777           Ветка препроцессора — #else
1778             Возвращает input(yyscanner)
1782       Ветка EOB_ACT_CONTINUE_SCAN
1783         Записывает в yyg->yy_c_buf_p значение yyg->yytext_ptr + offset
1784         Выходит из ближайшего цикла или switch — break;
1789 Записывает в c значение *(unsigned char *) yyg->yy_c_buf_p
1790 Записывает в *yyg->yy_c_buf_p значение '\0'
1791 Записывает в yyg->yy_hold_char значение *++yyg->yy_c_buf_p
1793 Записывает в YY_CURRENT_BUFFER_LVALUE->yy_at_bol значение (c == '\n')
1795 Возвращает c
```

<a id="sym-2083204"></a>

## glcpp_restart

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 1804 · function

```
void glcpp_restart(FILE * input_file,yyscan_t yyscanner)
```

AST · строки 1804–1816

```
1806 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
1808 Если ( ! YY_CURRENT_BUFFER )
1809   Вызывает glcpp_ensure_buffer_stack (yyscanner)
1810   Записывает в YY_CURRENT_BUFFER_LVALUE значение glcpp__create_buffer(yyin,YY_BUF_SIZE ,yyscanner)
1814 Вызывает glcpp__init_buffer(YY_CURRENT_BUFFER,input_file ,yyscanner)
1815 Вызывает glcpp__load_buffer_state(yyscanner )
```

<a id="sym-2083205"></a>

## glcpp__switch_to_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 1822 · function

```
void glcpp__switch_to_buffer(YY_BUFFER_STATE new_buffer,yyscan_t yyscanner)
```

AST · строки 1822–1852

```
1824 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
1831 Вызывает glcpp_ensure_buffer_stack (yyscanner)
1832 Если ( YY_CURRENT_BUFFER == new_buffer )
1833   Завершает вызов без значения
1835 Если ( YY_CURRENT_BUFFER )
1838   Записывает в *yyg->yy_c_buf_p значение yyg->yy_hold_char
1839   Записывает в YY_CURRENT_BUFFER_LVALUE->yy_buf_pos значение yyg->yy_c_buf_p
1840   Записывает в YY_CURRENT_BUFFER_LVALUE->yy_n_chars значение yyg->yy_n_chars
1843 Записывает в YY_CURRENT_BUFFER_LVALUE значение new_buffer
1844 Вызывает glcpp__load_buffer_state(yyscanner )
1851 Записывает в yyg->yy_did_buffer_switch_on_eof значение 1
```

<a id="sym-2083206"></a>

## glcpp__load_buffer_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 1854 · function

```
void glcpp__load_buffer_state(yyscan_t yyscanner)
```

AST · строки 1854–1861

```
1856 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
1857 Записывает в yyg->yy_n_chars значение YY_CURRENT_BUFFER_LVALUE->yy_n_chars
1858 Записывает в yyg->yytext_ptr значение yyg->yy_c_buf_p = YY_CURRENT_BUFFER_LVALUE->yy_buf_pos
1859 Записывает в yyin значение YY_CURRENT_BUFFER_LVALUE->yy_input_file
1860 Записывает в yyg->yy_hold_char значение *yyg->yy_c_buf_p
```

<a id="sym-2083207"></a>

## glcpp__create_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 1869 · function

```
YY_BUFFER_STATE glcpp__create_buffer(FILE * file,int size,yyscan_t yyscanner)
```

AST · строки 1869–1891

```
1871 Объявляет — YY_BUFFER_STATE b;
1873 Записывает в b значение (YY_BUFFER_STATE) glcpp_alloc(sizeof( struct yy_buffer_state ) ,yyscanner )
1874 Если ( ! b )
1875   Вызывает YY_FATAL_ERROR( "out of dynamic memory in glcpp__create_buffer()" )
1877 Записывает в b->yy_buf_size значение size
1882 Записывает в b->yy_ch_buf значение (char *) glcpp_alloc(b->yy_buf_size + 2 ,yyscanner )
1883 Если ( ! b->yy_ch_buf )
1884   Вызывает YY_FATAL_ERROR( "out of dynamic memory in glcpp__create_buffer()" )
1886 Записывает в b->yy_is_our_buffer значение 1
1888 Вызывает glcpp__init_buffer(b,file ,yyscanner)
1890 Возвращает b
```

<a id="sym-2083208"></a>

## glcpp__delete_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 1897 · function

```
void glcpp__delete_buffer(YY_BUFFER_STATE b,yyscan_t yyscanner)
```

AST · строки 1897–1911

```
1899 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
1901 Если ( ! b )
1902   Завершает вызов без значения
1904 Если ( b == YY_CURRENT_BUFFER )
1905   Записывает в YY_CURRENT_BUFFER_LVALUE значение (YY_BUFFER_STATE) 0
1907 Если ( b->yy_is_our_buffer )
1908   Вызывает glcpp_free((void *) b->yy_ch_buf ,yyscanner )
1910 Вызывает glcpp_free((void *) b ,yyscanner )
```

<a id="sym-2083209"></a>

## glcpp__init_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 1917 · function

```
void glcpp__init_buffer(YY_BUFFER_STATE b,FILE * file,yyscan_t yyscanner)
```

AST · строки 1917–1940

```
1920 Объявляет — int oerrno = errno;
1921 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
1923 Вызывает glcpp__flush_buffer(b ,yyscanner)
1925 Записывает в b->yy_input_file значение file
1926 Записывает в b->yy_fill_buffer значение 1
1932 Если (b != YY_CURRENT_BUFFER)
1933   Записывает в b->yy_bs_lineno значение 1
1934   Записывает в b->yy_bs_column значение 0
1937 Записывает в b->yy_is_interactive значение 0
1939 Записывает в errno значение oerrno
```

<a id="sym-2083210"></a>

## glcpp__flush_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 1946 · function

```
void glcpp__flush_buffer(YY_BUFFER_STATE b,yyscan_t yyscanner)
```

AST · строки 1946–1968

```
1948 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
1949 Если ( ! b )
1950   Завершает вызов без значения
1952 Записывает в b->yy_n_chars значение 0
1958 Записывает в b->yy_ch_buf[0] значение YY_END_OF_BUFFER_CHAR
1959 Записывает в b->yy_ch_buf[1] значение YY_END_OF_BUFFER_CHAR
1961 Записывает в b->yy_buf_pos значение &b->yy_ch_buf[0]
1963 Записывает в b->yy_at_bol значение 1
1964 Записывает в b->yy_buffer_status значение YY_BUFFER_NEW
1966 Если ( b == YY_CURRENT_BUFFER )
1967   Вызывает glcpp__load_buffer_state(yyscanner )
```

<a id="sym-2083211"></a>

## glcpp_push_buffer_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 1976 · function

```
void glcpp_push_buffer_state(YY_BUFFER_STATE new_buffer,yyscan_t yyscanner)
```

AST · строки 1976–2001

```
1978 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
1979 Если (new_buffer == NULL)
1980   Завершает вызов без значения
1982 Вызывает glcpp_ensure_buffer_stack(yyscanner)
1985 Если ( YY_CURRENT_BUFFER )
1988   Записывает в *yyg->yy_c_buf_p значение yyg->yy_hold_char
1989   Записывает в YY_CURRENT_BUFFER_LVALUE->yy_buf_pos значение yyg->yy_c_buf_p
1990   Записывает в YY_CURRENT_BUFFER_LVALUE->yy_n_chars значение yyg->yy_n_chars
1994 Если (YY_CURRENT_BUFFER)
1995   Операция — yyg->yy_buffer_stack_top++
1996 Записывает в YY_CURRENT_BUFFER_LVALUE значение new_buffer
1999 Вызывает glcpp__load_buffer_state(yyscanner )
2000 Записывает в yyg->yy_did_buffer_switch_on_eof значение 1
```

<a id="sym-2083212"></a>

## glcpp_pop_buffer_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2007 · function

```
void glcpp_pop_buffer_state(yyscan_t yyscanner)
```

AST · строки 2007–2022

```
2009 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2010 Если (!YY_CURRENT_BUFFER)
2011   Завершает вызов без значения
2013 Вызывает glcpp__delete_buffer(YY_CURRENT_BUFFER ,yyscanner)
2014 Записывает в YY_CURRENT_BUFFER_LVALUE значение NULL
2015 Если (yyg->yy_buffer_stack_top > 0)
2016   Операция — --yyg->yy_buffer_stack_top
2018 Если (YY_CURRENT_BUFFER)
2019   Вызывает glcpp__load_buffer_state(yyscanner )
2020   Записывает в yyg->yy_did_buffer_switch_on_eof значение 1
```

<a id="sym-2083213"></a>

## glcpp_ensure_buffer_stack

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2027 · function

```
void glcpp_ensure_buffer_stack(yyscan_t yyscanner)
```

AST · строки 2027–2069

```
2029 Объявляет — int num_to_alloc;
2030 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2032 Если (!yyg->yy_buffer_stack)
2038   Записывает в num_to_alloc значение 1
2039   Записывает в yyg->yy_buffer_stack значение (struct yy_buffer_state**)glcpp_alloc (num_to_alloc * sizeof(struct yy_buffer_state*) , yyscanner)
2042   Если ( ! yyg->yy_buffer_stack )
2043     Вызывает YY_FATAL_ERROR( "out of dynamic memory in glcpp_ensure_buffer_stack()" )
2045   Вызывает memset(yyg->yy_buffer_stack, 0, num_to_alloc * sizeof(struct yy_buffer_state*))
2047   Записывает в yyg->yy_buffer_stack_max значение num_to_alloc
2048   Записывает в yyg->yy_buffer_stack_top значение 0
2049   Завершает вызов без значения
2052 Если (yyg->yy_buffer_stack_top >= (yyg->yy_buffer_stack_max) - 1)
2055   Объявляет — int grow_size = 8 /* arbitrary grow size */;
2057   Записывает в num_to_alloc значение yyg->yy_buffer_stack_max + grow_size
2058   Записывает в yyg->yy_buffer_stack значение (struct yy_buffer_state**)glcpp_realloc (yyg->yy_buffer_stack, num_to_alloc * sizeof(struct yy_buffer_state*) , yyscanner)
2062   Если ( ! yyg->yy_buffer_stack )
2063     Вызывает YY_FATAL_ERROR( "out of dynamic memory in glcpp_ensure_buffer_stack()" )
2066   Вызывает memset(yyg->yy_buffer_stack + yyg->yy_buffer_stack_max, 0, grow_size * sizeof(struct yy_buffer_state*))
2067   Записывает в yyg->yy_buffer_stack_max значение num_to_alloc
```

<a id="sym-2083214"></a>

## glcpp__scan_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2077 · function

```
YY_BUFFER_STATE glcpp__scan_buffer(char * base,yy_size_t size,yyscan_t yyscanner)
```

AST · строки 2077–2104

```
2079 Объявляет — YY_BUFFER_STATE b;
2081 Если ( size < 2 || base[size-2] != YY_END_OF_BUFFER_CHAR || base[size-1] != YY_END_OF_BUFFER_CHAR )
2085   Возвращает 0
2087 Записывает в b значение (YY_BUFFER_STATE) glcpp_alloc(sizeof( struct yy_buffer_state ) ,yyscanner )
2088 Если ( ! b )
2089   Вызывает YY_FATAL_ERROR( "out of dynamic memory in glcpp__scan_buffer()" )
2091 Записывает в b->yy_buf_size значение size - 2
2092 Записывает в b->yy_buf_pos значение b->yy_ch_buf = base
2093 Записывает в b->yy_is_our_buffer значение 0
2094 Записывает в b->yy_input_file значение 0
2095 Записывает в b->yy_n_chars значение b->yy_buf_size
2096 Записывает в b->yy_is_interactive значение 0
2097 Записывает в b->yy_at_bol значение 1
2098 Записывает в b->yy_fill_buffer значение 0
2099 Записывает в b->yy_buffer_status значение YY_BUFFER_NEW
2101 Вызывает glcpp__switch_to_buffer(b ,yyscanner )
2103 Возвращает b
```

<a id="sym-2083215"></a>

## glcpp__scan_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2114 · function

```
YY_BUFFER_STATE glcpp__scan_string(yyconst char * yystr,yyscan_t yyscanner)
```

AST · строки 2114–2118

```
2117 Возвращает glcpp__scan_bytes(yystr,strlen(yystr) ,yyscanner)
```

<a id="sym-2083216"></a>

## glcpp__scan_bytes

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2127 · function

```
YY_BUFFER_STATE glcpp__scan_bytes(yyconst char * yybytes,int _yybytes_len,yyscan_t yyscanner)
```

AST · строки 2127–2155

```
2129 Объявляет — YY_BUFFER_STATE b;
2130 Объявляет — char *buf;
2131 Объявляет — yy_size_t n;
2132 Объявляет — int i;
2135 Записывает в n значение _yybytes_len + 2
2136 Записывает в buf значение (char *) glcpp_alloc(n ,yyscanner )
2137 Если ( ! buf )
2138   Вызывает YY_FATAL_ERROR( "out of dynamic memory in glcpp__scan_bytes()" )
2140 Цикл — for ( i = 0; i < _yybytes_len; ++i )
2141   Записывает в buf[i] значение yybytes[i]
2143 Записывает в buf[_yybytes_len] значение buf[_yybytes_len+1] = YY_END_OF_BUFFER_CHAR
2145 Записывает в b значение glcpp__scan_buffer(buf,n ,yyscanner)
2146 Если ( ! b )
2147   Вызывает YY_FATAL_ERROR( "bad buffer in glcpp__scan_bytes()" )
2152 Записывает в b->yy_is_our_buffer значение 1
2154 Возвращает b
```

<a id="sym-2083217"></a>

## yy_push_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2157 · function

```
void yy_push_state(int new_state,yyscan_t yyscanner)
```

AST · строки 2157–2180

```
2159 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2160 Если ( yyg->yy_start_stack_ptr >= yyg->yy_start_stack_depth )
2162   Объявляет — yy_size_t new_size;
2164   Обновляет yyg->yy_start_stack_depth операцией += с YY_START_STACK_INCR
2165   Записывает в new_size значение yyg->yy_start_stack_depth * sizeof( int )
2167   Если ( ! yyg->yy_start_stack )
2168     Записывает в yyg->yy_start_stack значение (int *) glcpp_alloc(new_size ,yyscanner )
2170   Иначе
2171     Записывает в yyg->yy_start_stack значение (int *) glcpp_realloc((void *) yyg->yy_start_stack,new_size ,yyscanner )
2173   Если ( ! yyg->yy_start_stack )
2174     Вызывает YY_FATAL_ERROR( "out of memory expanding start-condition stack" )
2177 Записывает в yyg->yy_start_stack[yyg->yy_start_stack_ptr++] значение YY_START
2179 Вызывает BEGIN(new_state)
```

<a id="sym-2083218"></a>

## yy_pop_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2182 · function

```
void yy_pop_state(yyscan_t yyscanner)
```

AST · строки 2182–2189

```
2184 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2185 Если ( --yyg->yy_start_stack_ptr < 0 )
2186   Вызывает YY_FATAL_ERROR( "start-condition stack underflow" )
2188 Вызывает BEGIN(yyg->yy_start_stack[yyg->yy_start_stack_ptr])
```

<a id="sym-2083219"></a>

## yy_top_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2191 · function

```
int yy_top_state(yyscan_t yyscanner)
```

AST · строки 2191–2195

```
2193 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2194 Возвращает yyg->yy_start_stack[yyg->yy_start_stack_ptr - 1]
```

<a id="sym-2083220"></a>

## yy_fatal_error

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2201 · function

```
void yy_fatal_error(yyconst char * msg,yyscan_t yyscanner)
```

AST · строки 2201–2205

```
2203 Операция — (void) fprintf( stderr, "%s\n", msg )
2204 Вызывает exit( YY_EXIT_FAILURE )
```

<a id="sym-2083221"></a>

## glcpp_get_extra

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2229 · function

```
YY_EXTRA_TYPE glcpp_get_extra(yyscan_t yyscanner)
```

AST · строки 2229–2233

```
2231 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2232 Возвращает yyextra
```

<a id="sym-2083222"></a>

## glcpp_get_lineno

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2238 · function

```
int glcpp_get_lineno(yyscan_t yyscanner)
```

AST · строки 2238–2246

```
2240 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2242 Если (! YY_CURRENT_BUFFER)
2243   Возвращает 0
2245 Возвращает yylineno
```

<a id="sym-2083223"></a>

## glcpp_get_column

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2251 · function

```
int glcpp_get_column(yyscan_t yyscanner)
```

AST · строки 2251–2259

```
2253 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2255 Если (! YY_CURRENT_BUFFER)
2256   Возвращает 0
2258 Возвращает yycolumn
```

<a id="sym-2083224"></a>

## glcpp_get_in

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2264 · function

```
FILE * glcpp_get_in(yyscan_t yyscanner)
```

AST · строки 2264–2268

```
2266 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2267 Возвращает yyin
```

<a id="sym-2083225"></a>

## glcpp_get_out

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2273 · function

```
FILE * glcpp_get_out(yyscan_t yyscanner)
```

AST · строки 2273–2277

```
2275 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2276 Возвращает yyout
```

<a id="sym-2083226"></a>

## glcpp_get_leng

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2282 · function

```
int glcpp_get_leng(yyscan_t yyscanner)
```

AST · строки 2282–2286

```
2284 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2285 Возвращает yyleng
```

<a id="sym-2083227"></a>

## glcpp_get_text

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2292 · function

```
char * glcpp_get_text(yyscan_t yyscanner)
```

AST · строки 2292–2296

```
2294 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2295 Возвращает yytext
```

<a id="sym-2083228"></a>

## glcpp_set_extra

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2302 · function

```
void glcpp_set_extra(YY_EXTRA_TYPE user_defined,yyscan_t yyscanner)
```

AST · строки 2302–2306

```
2304 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2305 Записывает в yyextra значение user_defined
```

<a id="sym-2083229"></a>

## glcpp_set_lineno

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2312 · function

```
void glcpp_set_lineno(int line_number,yyscan_t yyscanner)
```

AST · строки 2312–2321

```
2314 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2317 Если (! YY_CURRENT_BUFFER )
2318   Вызывает yy_fatal_error( "glcpp_set_lineno called with no buffer" , yyscanner)
2320 Записывает в yylineno значение line_number
```

<a id="sym-2083230"></a>

## glcpp_set_column

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2327 · function

```
void glcpp_set_column(int column_no,yyscan_t yyscanner)
```

AST · строки 2327–2336

```
2329 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2332 Если (! YY_CURRENT_BUFFER )
2333   Вызывает yy_fatal_error( "glcpp_set_column called with no buffer" , yyscanner)
2335 Записывает в yycolumn значение column_no
```

<a id="sym-2083231"></a>

## glcpp_set_in

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2344 · function

```
void glcpp_set_in(FILE * in_str,yyscan_t yyscanner)
```

AST · строки 2344–2348

```
2346 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2347 Записывает в yyin значение in_str
```

<a id="sym-2083232"></a>

## glcpp_set_out

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2350 · function

```
void glcpp_set_out(FILE * out_str,yyscan_t yyscanner)
```

AST · строки 2350–2354

```
2352 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2353 Записывает в yyout значение out_str
```

<a id="sym-2083233"></a>

## glcpp_get_debug

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2356 · function

```
int glcpp_get_debug(yyscan_t yyscanner)
```

AST · строки 2356–2360

```
2358 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2359 Возвращает yy_flex_debug
```

<a id="sym-2083234"></a>

## glcpp_set_debug

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2362 · function

```
void glcpp_set_debug(int bdebug,yyscan_t yyscanner)
```

AST · строки 2362–2366

```
2364 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2365 Записывает в yy_flex_debug значение bdebug
```

<a id="sym-2083235"></a>

## glcpp_get_lval

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2370 · function

```
YYSTYPE * glcpp_get_lval(yyscan_t yyscanner)
```

AST · строки 2370–2374

```
2372 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2373 Возвращает yylval
```

<a id="sym-2083236"></a>

## glcpp_set_lval

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2376 · function

```
void glcpp_set_lval(YYSTYPE * yylval_param,yyscan_t yyscanner)
```

AST · строки 2376–2380

```
2378 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2379 Записывает в yylval значение yylval_param
```

<a id="sym-2083237"></a>

## glcpp_get_lloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2382 · function

```
YYLTYPE * glcpp_get_lloc(yyscan_t yyscanner)
```

AST · строки 2382–2386

```
2384 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2385 Возвращает yylloc
```

<a id="sym-2083238"></a>

## glcpp_set_lloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2388 · function

```
void glcpp_set_lloc(YYLTYPE * yylloc_param,yyscan_t yyscanner)
```

AST · строки 2388–2392

```
2390 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2391 Записывает в yylloc значение yylloc_param
```

<a id="sym-2083239"></a>

## glcpp_lex_init

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2401 · function

```
int glcpp_lex_init(yyscan_t * ptr_yy_globals)
```

AST · строки 2401–2420

```
2404 Если (ptr_yy_globals == NULL)
2405   Записывает в errno значение EINVAL
2406   Возвращает 1
2409 Записывает в *ptr_yy_globals значение (yyscan_t) glcpp_alloc ( sizeof( struct yyguts_t ), NULL )
2411 Если (*ptr_yy_globals == NULL)
2412   Записывает в errno значение ENOMEM
2413   Возвращает 1
2417 Вызывает memset(*ptr_yy_globals,0x00,sizeof(struct yyguts_t))
2419 Возвращает yy_init_globals ( *ptr_yy_globals )
```

<a id="sym-2083240"></a>

## glcpp_lex_init_extra

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2430 · function

```
int glcpp_lex_init_extra(YY_EXTRA_TYPE yy_user_defined,yyscan_t * ptr_yy_globals)
```

AST · строки 2430–2456

```
2433 Объявляет — struct yyguts_t dummy_yyguts;
2435 Вызывает glcpp_set_extra (yy_user_defined, &dummy_yyguts)
2437 Если (ptr_yy_globals == NULL)
2438   Записывает в errno значение EINVAL
2439   Возвращает 1
2442 Записывает в *ptr_yy_globals значение (yyscan_t) glcpp_alloc ( sizeof( struct yyguts_t ), &dummy_yyguts )
2444 Если (*ptr_yy_globals == NULL)
2445   Записывает в errno значение ENOMEM
2446   Возвращает 1
2451 Вызывает memset(*ptr_yy_globals,0x00,sizeof(struct yyguts_t))
2453 Вызывает glcpp_set_extra (yy_user_defined, *ptr_yy_globals)
2455 Возвращает yy_init_globals ( *ptr_yy_globals )
```

<a id="sym-2083241"></a>

## yy_init_globals

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2458 · function

```
int yy_init_globals(yyscan_t yyscanner)
```

AST · строки 2458–2494

```
2460 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2465 Записывает в yyg->yy_buffer_stack значение 0
2466 Записывает в yyg->yy_buffer_stack_top значение 0
2467 Записывает в yyg->yy_buffer_stack_max значение 0
2468 Записывает в yyg->yy_c_buf_p значение (char *) 0
2469 Записывает в yyg->yy_init значение 0
2470 Записывает в yyg->yy_start значение 0
2472 Записывает в yyg->yy_start_stack_ptr значение 0
2473 Записывает в yyg->yy_start_stack_depth значение 0
2474 Записывает в yyg->yy_start_stack значение NULL
2476 Записывает в yyg->yy_state_buf значение 0
2477 Записывает в yyg->yy_state_ptr значение 0
2478 Записывает в yyg->yy_full_match значение 0
2479 Записывает в yyg->yy_lp значение 0
2482 Ветка препроцессора — #ifdef YY_STDINIT
2483   Записывает в yyin значение stdin
2484   Записывает в yyout значение stdout
2485   Ветка препроцессора — #else
2486     Записывает в yyin значение (FILE *) 0
2487     Записывает в yyout значение (FILE *) 0
2493 Возвращает 0
```

<a id="sym-2083242"></a>

## glcpp_lex_destroy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2497 · function

```
int glcpp_lex_destroy(yyscan_t yyscanner)
```

AST · строки 2497–2527

```
2499 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
2502 Цикл с условием — while(YY_CURRENT_BUFFER)
2503   Вызывает glcpp__delete_buffer(YY_CURRENT_BUFFER ,yyscanner )
2504   Записывает в YY_CURRENT_BUFFER_LVALUE значение NULL
2505   Вызывает glcpp_pop_buffer_state(yyscanner)
2509 Вызывает glcpp_free(yyg->yy_buffer_stack ,yyscanner)
2510 Записывает в yyg->yy_buffer_stack значение NULL
2513 Вызывает glcpp_free(yyg->yy_start_stack ,yyscanner )
2514 Записывает в yyg->yy_start_stack значение NULL
2516 Вызывает glcpp_free ( yyg->yy_state_buf , yyscanner)
2517 Записывает в yyg->yy_state_buf значение NULL
2521 Вызывает yy_init_globals( yyscanner)
2524 Вызывает glcpp_free ( yyscanner , yyscanner )
2525 Записывает в yyscanner значение NULL
2526 Возвращает 0
```

<a id="sym-2083243"></a>

## yy_flex_strncpy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2534 · function

```
void yy_flex_strncpy(char * s1,yyconst char * s2,int n,yyscan_t yyscanner)
```

AST · строки 2534–2539

```
2536 Объявляет — register int i;
2537 Цикл — for ( i = 0; i < n; ++i )
2538   Записывает в s1[i] значение s2[i]
```

<a id="sym-2083244"></a>

## yy_flex_strlen

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2543 · function

```
int yy_flex_strlen(yyconst char * s,yyscan_t yyscanner)
```

AST · строки 2543–2550

```
2545 Объявляет — register int n;
2546 Цикл — for ( n = 0; s[n]; ++n )
2547   Операция — ;
2549 Возвращает n
```

<a id="sym-2083245"></a>

## glcpp_alloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2553 · function

```
void * glcpp_alloc(yy_size_t size,yyscan_t yyscanner)
```

AST · строки 2553–2556

```
2555 Возвращает (void *) malloc( size )
```

<a id="sym-2083246"></a>

## glcpp_realloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2558 · function

```
void * glcpp_realloc(void * ptr,yy_size_t size,yyscan_t yyscanner)
```

AST · строки 2558–2568

```
2567 Возвращает (void *) realloc( (char *) ptr, size )
```

<a id="sym-2083247"></a>

## glcpp_free

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2570 · function

```
void glcpp_free(void * ptr,yyscan_t yyscanner)
```

AST · строки 2570–2573

```
2572 Вызывает free( (char *) ptr )
```

<a id="sym-2083248"></a>

## glcpp_lex_set_source_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-lex.inl, строка 2582 · function

```
void glcpp_lex_set_source_string(glcpp_parser_t * parser,const char * shader)
```

Передаёт управление glcpp__scan_string с аргументами shader,parser->scanner. Сам вызов записан как отдельная инструкция.

AST · строки 2582–2585

```
2584 Вызывает glcpp__scan_string(shader,parser->scanner)
```

<a id="sym-2083249"></a>

## yyerror

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 108 · prototype

```
void yyerror(YYLTYPE * locp,glcpp_parser_t * parser,const char * error)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083317)

<a id="sym-2083250"></a>

## _define_object_macro

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 111 · prototype

```
void _define_object_macro(glcpp_parser_t * parser,YYLTYPE * loc,const char * macro,token_list_t * replacements)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083335)

<a id="sym-2083251"></a>

## _define_function_macro

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 117 · prototype

```
void _define_function_macro(glcpp_parser_t * parser,YYLTYPE * loc,const char * macro,string_list_t * parameters,token_list_t * replacements)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083336)

<a id="sym-2083252"></a>

## _string_list_create

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 124 · prototype

```
string_list_t * _string_list_create(void * ctx)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083296)

<a id="sym-2083253"></a>

## _string_list_append_item

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 127 · prototype

```
void _string_list_append_item(string_list_t * list,const char * str)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083297)

<a id="sym-2083254"></a>

## _string_list_contains

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 130 · prototype

```
int _string_list_contains(string_list_t * list,const char * member,int * index)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083298)

<a id="sym-2083255"></a>

## _string_list_length

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 133 · prototype

```
int _string_list_length(string_list_t * list)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083299)

<a id="sym-2083256"></a>

## _string_list_equal

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 136 · prototype

```
int _string_list_equal(string_list_t * a,string_list_t * b)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083300)

<a id="sym-2083257"></a>

## _argument_list_create

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 139 · prototype

```
argument_list_t * _argument_list_create(void * ctx)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083301)

<a id="sym-2083258"></a>

## _argument_list_append

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 142 · prototype

```
void _argument_list_append(argument_list_t * list,token_list_t * argument)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083302)

<a id="sym-2083259"></a>

## _argument_list_length

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 145 · prototype

```
int _argument_list_length(argument_list_t * list)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083303)

<a id="sym-2083260"></a>

## _argument_list_member_at

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 148 · prototype

```
token_list_t * _argument_list_member_at(argument_list_t * list,int index)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083304)

<a id="sym-2083261"></a>

## _token_create_str

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 152 · prototype

```
token_t * _token_create_str(void * ctx,int type,char * str)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083305)

<a id="sym-2083262"></a>

## _token_create_ival

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 155 · prototype

```
token_t * _token_create_ival(void * ctx,int type,int ival)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083306)

<a id="sym-2083263"></a>

## _token_list_create

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 158 · prototype

```
token_list_t * _token_list_create(void * ctx)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083307)

<a id="sym-2083264"></a>

## _token_list_append

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 161 · prototype

```
void _token_list_append(token_list_t * list,token_t * token)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083308)

<a id="sym-2083265"></a>

## _token_list_append_list

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 164 · prototype

```
void _token_list_append_list(token_list_t * list,token_list_t * tail)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083309)

<a id="sym-2083266"></a>

## _token_list_equal_ignoring_space

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 167 · prototype

```
int _token_list_equal_ignoring_space(token_list_t * a,token_list_t * b)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083313)

<a id="sym-2083267"></a>

## _parser_active_list_push

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 170 · prototype

```
void _parser_active_list_push(glcpp_parser_t * parser,const char * identifier,token_node_t * marker)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083328)

<a id="sym-2083268"></a>

## _parser_active_list_pop

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 175 · prototype

```
void _parser_active_list_pop(glcpp_parser_t * parser)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083329)

<a id="sym-2083269"></a>

## _parser_active_list_contains

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 178 · prototype

```
int _parser_active_list_contains(glcpp_parser_t * parser,const char * identifier)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083330)

<a id="sym-2083270"></a>

## _glcpp_parser_expand_if

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 181 · prototype

```
void _glcpp_parser_expand_if(glcpp_parser_t * parser,int type,token_list_t * list)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083324)

<a id="sym-2083271"></a>

## _glcpp_parser_expand_token_list

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 184 · prototype

```
void _glcpp_parser_expand_token_list(glcpp_parser_t * parser,token_list_t * list)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083331)

<a id="sym-2083272"></a>

## _glcpp_parser_print_expanded_token_list

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 188 · prototype

```
void _glcpp_parser_print_expanded_token_list(glcpp_parser_t * parser,token_list_t * list)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083332)

<a id="sym-2083273"></a>

## _glcpp_parser_skip_stack_push_if

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 192 · prototype

```
void _glcpp_parser_skip_stack_push_if(glcpp_parser_t * parser,YYLTYPE * loc,int condition)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083339)

<a id="sym-2083274"></a>

## _glcpp_parser_skip_stack_change_if

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 196 · prototype

```
void _glcpp_parser_skip_stack_change_if(glcpp_parser_t * parser,YYLTYPE * loc,const char * type,int condition)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083340)

<a id="sym-2083275"></a>

## _glcpp_parser_skip_stack_pop

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 200 · prototype

```
void _glcpp_parser_skip_stack_pop(glcpp_parser_t * parser,YYLTYPE * loc)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083341)

<a id="sym-2083276"></a>

## glcpp_parser_lex

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 205 · prototype

```
int glcpp_parser_lex(YYSTYPE * yylval,YYLTYPE * yylloc,glcpp_parser_t * parser)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083337)

<a id="sym-2083277"></a>

## glcpp_parser_lex_from

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 208 · prototype

```
void glcpp_parser_lex_from(glcpp_parser_t * parser,token_list_t * list)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083338)

<a id="sym-2083278"></a>

## add_builtin_define

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 211 · prototype

```
void add_builtin_define(glcpp_parser_t * parser,const char * name,int value)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083318)

<a id="sym-2083279"></a>

## YYID

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 379 · function

```
int YYID(int yyi)
```

Границы Ctags · строки 379–387

```
386 Возвращает yyi
```

<a id="sym-2083280"></a>

## malloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 446 · prototype

```
void * malloc(YYSIZE_T)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083281"></a>

## free

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 453 · prototype

```
void free(void *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2572](symbols-2084.md#sym-2083247) · [строка 3945](symbols-2084.md#sym-2083578)

<a id="sym-2083282"></a>

## yy_symbol_value_print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1071 · function

```
void yy_symbol_value_print(FILE * yyoutput,int yytype,YYSTYPE const * const yyvaluep,YYLTYPE const * const yylocationp,glcpp_parser_t * parser)
```

Границы Ctags · строки 1071–1097

```
1082 Если (!yyvaluep)
1083   Завершает вызов без значения
1084 Вызывает YYUSE (yylocationp)
1085 Вызывает YYUSE (parser)
1086 Ветка препроцессора — # ifdef YYPRINT
1087   Если (yytype < YYNTOKENS)
1088     Вызывает YYPRINT (yyoutput, yytoknum[yytype], *yyvaluep)
1089   Ветка препроцессора — # else
1090     Вызывает YYUSE (yyoutput)
1092 Выбор ветви — switch (yytype)
1094   Ветка default
1095     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2083283"></a>

## yy_symbol_print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1107 · function

```
void yy_symbol_print(FILE * yyoutput,int yytype,YYSTYPE const * const yyvaluep,YYLTYPE const * const yylocationp,glcpp_parser_t * parser)
```

Границы Ctags · строки 1107–1127

```
1118 Если (yytype < YYNTOKENS)
1119   Вызывает YYFPRINTF (yyoutput, "token %s (", yytname[yytype])
1120 Иначе
1121   Вызывает YYFPRINTF (yyoutput, "nterm %s (", yytname[yytype])
1123 Вызывает YY_LOCATION_PRINT (yyoutput, *yylocationp)
1124 Вызывает YYFPRINTF (yyoutput, ": ")
1125 Вызывает yy_symbol_value_print (yyoutput, yytype, yyvaluep, yylocationp, parser)
1126 Вызывает YYFPRINTF (yyoutput, ")")
```

<a id="sym-2083284"></a>

## yy_stack_print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1137 · function

```
void yy_stack_print(yytype_int16 * yybottom,yytype_int16 * yytop)
```

Границы Ctags · строки 1137–1152

```
1145 Вызывает YYFPRINTF (stderr, "Stack now")
1146 Цикл — for (; yybottom <= yytop; yybottom++)
1148   Объявляет — int yybot = *yybottom;
1149   Вызывает YYFPRINTF (stderr, " %d", yybot)
1151 Вызывает YYFPRINTF (stderr, "\n")
```

<a id="sym-2083285"></a>

## yy_reduce_print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1168 · function

```
void yy_reduce_print(YYSTYPE * yyvsp,YYLTYPE * yylsp,int yyrule,glcpp_parser_t * parser)
```

Границы Ctags · строки 1168–1192

```
1178 Объявляет — int yynrhs = yyr2[yyrule];
1179 Объявляет — int yyi;
1180 Объявляет — unsigned long int yylno = yyrline[yyrule];
1181 Вызывает YYFPRINTF (stderr, "Reducing stack by rule %d (line %lu):\n", yyrule - 1, yylno)
1184 Цикл — for (yyi = 0; yyi < yynrhs; yyi++)
1186   Вызывает YYFPRINTF (stderr, "   $%d = ", yyi + 1)
1187   Вызывает yy_symbol_print (stderr, yyrhs[yyprhs[yyrule] + yyi], &(yyvsp[(yyi + 1) - (yynrhs)]) , &(yylsp[(yyi + 1) - (yynrhs)]) , parser)
1190   Вызывает YYFPRINTF (stderr, "\n")
```

<a id="sym-2083286"></a>

## yystrlen

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1238 · function

```
YYSIZE_T yystrlen(const char * yystr)
```

Границы Ctags · строки 1238–1249

```
1245 Объявляет — YYSIZE_T yylen;
1246 Цикл — for (yylen = 0; yystr[yylen]; yylen++)
1247   Переходит к следующей итерации — continue;
1248 Возвращает yylen
```

<a id="sym-2083287"></a>

## yystpcpy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1262 · function

```
char * yystpcpy(char * yydest,const char * yysrc)
```

Границы Ctags · строки 1262–1277

```
1270 Объявляет — char *yyd = yydest;
1271 Объявляет — const char *yys = yysrc;
1273 Цикл с условием — while ((*yyd++ = *yys++) != '\0')
1274   Переходит к следующей итерации — continue;
1276 Возвращает yyd - 1
```

<a id="sym-2083288"></a>

## yytnamerr

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1290 · function

```
YYSIZE_T yytnamerr(char * yyres,const char * yystr)
```

AST · строки 1290–1326

```
1292 Если (*yystr == '"')
1294   Объявляет — YYSIZE_T yyn = 0;
1295   Объявляет — char const *yyp = yystr;
1297   Цикл — for (;;)
1298     Выбор ветви — switch (*++yyp)
1300       Ветка '\''
1301       Ветка ','
1302         Переходит к метке — goto do_not_strip_quotes;
1304       Ветка '\\'
1305         Если (*++yyp != '\\')
1306           Переходит к метке — goto do_not_strip_quotes;
1308       Ветка default
1309         Если (yyres)
1310           Записывает в yyres[yyn] значение *yyp
1311         Операция — yyn++
1312         Выходит из ближайшего цикла или switch — break;
1314       Ветка '"'
1315         Если (yyres)
1316           Записывает в yyres[yyn] значение '\0'
1317         Возвращает yyn
1319   Операция — do_not_strip_quotes: ;
1322 Если (! yyres)
1323   Возвращает yystrlen (yystr)
1325 Возвращает yystpcpy (yyres, yystr) - yyres
```

<a id="sym-2083289"></a>

## yysyntax_error

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1338 · function

```
int yysyntax_error(YYSIZE_T * yymsg_alloc,char ** yymsg,yytype_int16 * yyssp,int yytoken)
```

AST · строки 1338–1463

```
1341 Объявляет — YYSIZE_T yysize0 = yytnamerr (0, yytname[yytoken]);
1342 Объявляет — YYSIZE_T yysize = yysize0;
1343 Объявляет — YYSIZE_T yysize1;
1344 Операция — enum { YYERROR_VERBOSE_ARGS_MAXIMUM = 5 }
1346 Объявляет — const char *yyformat = 0;
1348 Объявляет — char const *yyarg[YYERROR_VERBOSE_ARGS_MAXIMUM];
1351 Объявляет — int yycount = 0;
1380 Если (yytoken != YYEMPTY)
1382   Объявляет — int yyn = yypact[*yyssp];
1383   Записывает в yyarg[yycount++] значение yytname[yytoken]
1384   Если (!yypact_value_is_default (yyn))
1389     Объявляет — int yyxbegin = yyn < 0 ? -yyn : 0;
1391     Объявляет — int yychecklim = YYLAST - yyn + 1;
1392     Объявляет — int yyxend = yychecklim < YYNTOKENS ? yychecklim : YYNTOKENS;
1393     Объявляет — int yyx;
1395     Цикл — for (yyx = yyxbegin; yyx < yyxend; ++yyx)
1396       Если (yycheck[yyx + yyn] == yyx && yyx != YYTERROR && !yytable_value_is_error (yytable[yyx + yyn]))
1399         Если (yycount == YYERROR_VERBOSE_ARGS_MAXIMUM)
1401           Записывает в yycount значение 1
1402           Записывает в yysize значение yysize0
1403           Выходит из ближайшего цикла или switch — break;
1405         Записывает в yyarg[yycount++] значение yytname[yyx]
1406         Записывает в yysize1 значение yysize + yytnamerr (0, yytname[yyx])
1407         Если (! (yysize <= yysize1 && yysize1 <= YYSTACK_ALLOC_MAXIMUM))
1409           Возвращает 2
1410         Записывает в yysize значение yysize1
1415 Выбор ветви — switch (yycount)
1417   Операция — # define YYCASE_(N, S) \ case N: \ yyformat = S; \ break
1421   Вызывает YYCASE_(0, YY_("syntax error"))
1422   Вызывает YYCASE_(1, YY_("syntax error, unexpected %s"))
1423   Вызывает YYCASE_(2, YY_("syntax error, unexpected %s, expecting %s"))
1424   Вызывает YYCASE_(3, YY_("syntax error, unexpected %s, expecting %s or %s"))
1425   Вызывает YYCASE_(4, YY_("syntax error, unexpected %s, expecting %s or %s or %s"))
1426   Вызывает YYCASE_(5, YY_("syntax error, unexpected %s, expecting %s or %s or %s or %s"))
1427   Операция — # undef YYCASE_
1430 Записывает в yysize1 значение yysize + yystrlen (yyformat)
1431 Если (! (yysize <= yysize1 && yysize1 <= YYSTACK_ALLOC_MAXIMUM))
1432   Возвращает 2
1433 Записывает в yysize значение yysize1
1435 Если (*yymsg_alloc < yysize)
1437   Записывает в *yymsg_alloc значение 2 * yysize
1438   Если (! (yysize <= *yymsg_alloc && *yymsg_alloc <= YYSTACK_ALLOC_MAXIMUM))
1440     Записывает в *yymsg_alloc значение YYSTACK_ALLOC_MAXIMUM
1441   Возвращает 1
1448 Объявляет — char *yyp = *yymsg;
1449 Объявляет — int yyi = 0;
1450 Цикл с условием — while ((*yyp = *yyformat) != '\0')
1451   Если (*yyp == '%' && yyformat[1] == 's' && yyi < yycount)
1453     Обновляет yyp операцией += с yytnamerr (yyp, yyarg[yyi++])
1454     Обновляет yyformat операцией += с 2
1456   Иначе
1458     Операция — yyp++
1459     Операция — yyformat++
1462 Возвращает 0
```

<a id="sym-2083290"></a>

## yydestruct

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1474 · function

```
void yydestruct(const char * yymsg,int yytype,YYSTYPE * yyvaluep,YYLTYPE * yylocationp,glcpp_parser_t * parser)
```

Границы Ctags · строки 1474–1499

```
1485 Вызывает YYUSE (yyvaluep)
1486 Вызывает YYUSE (yylocationp)
1487 Вызывает YYUSE (parser)
1489 Если (!yymsg)
1490   Записывает в yymsg значение "Deleting"
1491 Вызывает YY_SYMBOL_PRINT (yymsg, yytype, yyvaluep, yylocationp)
1493 Выбор ветви — switch (yytype)
1496   Ветка default
1497     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2083291"></a>

## yyparse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1505 · prototype

```
int yyparse(void * YYPARSE_PARAM)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083295)

<a id="sym-2083292"></a>

## yyparse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1507 · prototype

```
int yyparse()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3499](symbols-2084.md#sym-2083320)

<a id="sym-2083293"></a>

## yyparse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1511 · prototype

```
int yyparse(glcpp_parser_t * parser)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3499](symbols-2084.md#sym-2083320)

<a id="sym-2083294"></a>

## yyparse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1513 · prototype

```
int yyparse()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3499](symbols-2084.md#sym-2083320)

<a id="sym-2083295"></a>

## yyparse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 1526 · function

```
int yyparse(void * YYPARSE_PARAM)
```

Границы Ctags · строки 1526–2927

```
1545 Объявляет — int yychar;
1548 Объявляет — YYSTYPE yylval;
1551 Объявляет — YYLTYPE yylloc;
1554 Объявляет — int yynerrs;
1556 Объявляет — int yystate;
1558 Объявляет — int yyerrstatus;
1569 Объявляет — yytype_int16 yyssa[YYINITDEPTH];
1570 Объявляет — yytype_int16 *yyss;
1571 Объявляет — yytype_int16 *yyssp;
1574 Объявляет — YYSTYPE yyvsa[YYINITDEPTH];
1575 Объявляет — YYSTYPE *yyvs;
1576 Объявляет — YYSTYPE *yyvsp;
1579 Объявляет — YYLTYPE yylsa[YYINITDEPTH];
1580 Объявляет — YYLTYPE *yyls;
1581 Объявляет — YYLTYPE *yylsp;
1584 Объявляет — YYLTYPE yyerror_range[3];
1586 Объявляет — YYSIZE_T yystacksize;
1588 Объявляет — int yyn;
1589 Объявляет — int yyresult;
1591 Объявляет — int yytoken;
1594 Объявляет — YYSTYPE yyval;
1595 Объявляет — YYLTYPE yyloc;
1597 Ветка препроцессора — #if YYERROR_VERBOSE
1599   Объявляет — char yymsgbuf[128];
1600   Объявляет — char *yymsg = yymsgbuf;
1601   Объявляет — YYSIZE_T yymsg_alloc = sizeof yymsgbuf;
1604 Операция — #define YYPOPSTACK(N) (yyvsp -= (N), yyssp -= (N), yylsp -= (N))
1608 Объявляет — int yylen = 0;
1610 Записывает в yytoken значение 0
1611 Записывает в yyss значение yyssa
1612 Записывает в yyvs значение yyvsa
1613 Записывает в yyls значение yylsa
1614 Записывает в yystacksize значение YYINITDEPTH
1616 Вызывает YYDPRINTF ((stderr, "Starting parse\n"))
1618 Записывает в yystate значение 0
1619 Записывает в yyerrstatus значение 0
1620 Записывает в yynerrs значение 0
1621 Записывает в yychar значение YYEMPTY
1627 Записывает в yyssp значение yyss
1628 Записывает в yyvsp значение yyvs
1629 Записывает в yylsp значение yyls
1631 Ветка препроцессора — #if defined YYLTYPE_IS_TRIVIAL && YYLTYPE_IS_TRIVIAL
1633   Записывает в yylloc.first_line значение yylloc.last_line = 1
1634   Записывает в yylloc.first_column значение yylloc.last_column = 1
1640 Операция — #line 150 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1642 Записывает в yylloc.first_line значение 1
1643 Записывает в yylloc.first_column значение 1
1644 Записывает в yylloc.last_line значение 1
1645 Записывает в yylloc.last_column значение 1
1646 Записывает в yylloc.source значение 0
1650 Операция — #line 1651 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl"
1651 Записывает в yylsp[0] значение yylloc
1653 Переходит к метке — goto yysetstate;
1658 Операция — yynewstate: /* In all cases, when you get here, the value and location stacks have just been pushed. So pushing a state here evens the stacks. */ yyssp++;
1663 Операция — yysetstate: *yyssp = yystate;
1666 Если (yyss + yystacksize - 1 <= yyssp)
1669   Объявляет — YYSIZE_T yysize = yyssp - yyss + 1;
1671   Ветка препроцессора — #ifdef yyoverflow
1676     Объявляет — YYSTYPE *yyvs1 = yyvs;
1677     Объявляет — yytype_int16 *yyss1 = yyss;
1678     Объявляет — YYLTYPE *yyls1 = yyls;
1684     Вызывает yyoverflow (YY_("memory exhausted"), &yyss1, yysize * sizeof (*yyssp), &yyvs1, yysize * sizeof (*yyvsp), &yyls1, yysize * sizeof (*yylsp), &yystacksize)
1690     Записывает в yyls значение yyls1
1691     Записывает в yyss значение yyss1
1692     Записывает в yyvs значение yyvs1
1694     Ветка препроцессора — #else /* no yyoverflow */
1695       Ветка препроцессора — # ifndef YYSTACK_RELOCATE
1696         Переходит к метке — goto yyexhaustedlab;
1697         Ветка препроцессора — # else
1699           Если (YYMAXDEPTH <= yystacksize)
1700             Переходит к метке — goto yyexhaustedlab;
1701           Обновляет yystacksize операцией *= с 2
1702           Если (YYMAXDEPTH < yystacksize)
1703             Записывает в yystacksize значение YYMAXDEPTH
1706           Объявляет — yytype_int16 *yyss1 = yyss;
1707           Объявляет — union yyalloc *yyptr = (union yyalloc *) YYSTACK_ALLOC (YYSTACK_BYTES (yystacksize));
1709           Если (! yyptr)
1710             Переходит к метке — goto yyexhaustedlab;
1711           Вызывает YYSTACK_RELOCATE (yyss_alloc, yyss)
1712           Вызывает YYSTACK_RELOCATE (yyvs_alloc, yyvs)
1713           Вызывает YYSTACK_RELOCATE (yyls_alloc, yyls)
1714           Операция — # undef YYSTACK_RELOCATE
1715           Если (yyss1 != yyssa)
1716             Вызывает YYSTACK_FREE (yyss1)
1721   Записывает в yyssp значение yyss + yysize - 1
1722   Записывает в yyvsp значение yyvs + yysize - 1
1723   Записывает в yylsp значение yyls + yysize - 1
1725   Вызывает YYDPRINTF ((stderr, "Stack size increased to %lu\n", (unsigned long int) yystacksize))
1728   Если (yyss + yystacksize - 1 <= yyssp)
1729     Операция — YYABORT
1732 Вызывает YYDPRINTF ((stderr, "Entering state %d\n", yystate))
1734 Если (yystate == YYFINAL)
1735   Операция — YYACCEPT
1737 Переходит к метке — goto yybackup;
1742 Операция — yybackup: /* Do appropriate processing given the current state. Read a lookahead token if we need one and don't already have one. */ /* First try to decide what to do without reference to lookahead token. */ yyn = yypact[yystate];
1749 Если (yypact_value_is_default (yyn))
1750   Переходит к метке — goto yydefault;
1755 Если (yychar == YYEMPTY)
1757   Вызывает YYDPRINTF ((stderr, "Reading a token: "))
1758   Записывает в yychar значение YYLEX
1761 Если (yychar <= YYEOF)
1763   Записывает в yychar значение yytoken = YYEOF
1764   Вызывает YYDPRINTF ((stderr, "Now at end of input.\n"))
1766 Иначе
1768   Записывает в yytoken значение YYTRANSLATE (yychar)
1769   Вызывает YY_SYMBOL_PRINT ("Next token is", yytoken, &yylval, &yylloc)
1774 Обновляет yyn операцией += с yytoken
1775 Если (yyn < 0 || YYLAST < yyn || yycheck[yyn] != yytoken)
1776   Переходит к метке — goto yydefault;
1777 Записывает в yyn значение yytable[yyn]
1778 Если (yyn <= 0)
1780   Если (yytable_value_is_error (yyn))
1781     Переходит к метке — goto yyerrlab;
1782   Записывает в yyn значение -yyn
1783   Переходит к метке — goto yyreduce;
1788 Если (yyerrstatus)
1789   Операция — yyerrstatus--
1792 Вызывает YY_SYMBOL_PRINT ("Shifting", yytoken, &yylval, &yylloc)
1795 Записывает в yychar значение YYEMPTY
1797 Записывает в yystate значение yyn
1798 Записывает в *++yyvsp значение yylval
1799 Записывает в *++yylsp значение yylloc
1800 Переходит к метке — goto yynewstate;
1806 Операция — yydefault: yyn = yydefact[yystate];
1808 Если (yyn == 0)
1809   Переходит к метке — goto yyerrlab;
1810 Переходит к метке — goto yyreduce;
1816 Операция — yyreduce: /* yyn is the number of a rule to reduce with. */ yylen = yyr2[yyn];
1828 Записывает в yyval значение yyvsp[1-yylen]
1831 Вызывает YYLLOC_DEFAULT (yyloc, (yylsp - yylen), yylen)
1832 Вызывает YY_REDUCE_PRINT (yyn)
1833 Выбор ветви — switch (yyn)
1835   Ветка 4
1838   Операция — #line 189 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1840   Вызывает ralloc_asprintf_rewrite_tail (&parser->output, &parser->output_length, "\n")
1842   Выходит из ближайшего цикла или switch — break;
1844   Ветка 5
1847   Операция — #line 192 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1849   Вызывает _glcpp_parser_print_expanded_token_list (parser, (yyvsp[(1) - (1)].token_list))
1850   Вызывает ralloc_asprintf_rewrite_tail (&parser->output, &parser->output_length, "\n")
1851   Вызывает ralloc_free ((yyvsp[(1) - (1)].token_list))
1853   Выходит из ближайшего цикла или switch — break;
1855   Ветка 8
1858   Операция — #line 202 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1860   Вызывает _glcpp_parser_skip_stack_push_if (parser, & (yylsp[(1) - (3)]), (yyvsp[(2) - (3)].ival))
1862   Выходит из ближайшего цикла или switch — break;
1864   Ветка 9
1867   Операция — #line 205 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1869   Вызывает _glcpp_parser_skip_stack_change_if (parser, & (yylsp[(1) - (3)]), "elif", (yyvsp[(2) - (3)].ival))
1871   Выходит из ближайшего цикла или switch — break;
1873   Ветка 10
1876   Операция — #line 211 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1878   Вызывает _define_object_macro (parser, & (yylsp[(2) - (4)]), (yyvsp[(2) - (4)].str), (yyvsp[(3) - (4)].token_list))
1880   Выходит из ближайшего цикла или switch — break;
1882   Ветка 11
1885   Операция — #line 214 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1887   Вызывает _define_function_macro (parser, & (yylsp[(2) - (6)]), (yyvsp[(2) - (6)].str), NULL, (yyvsp[(5) - (6)].token_list))
1889   Выходит из ближайшего цикла или switch — break;
1891   Ветка 12
1894   Операция — #line 217 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1896   Вызывает _define_function_macro (parser, & (yylsp[(2) - (7)]), (yyvsp[(2) - (7)].str), (yyvsp[(4) - (7)].string_list), (yyvsp[(6) - (7)].token_list))
1898   Выходит из ближайшего цикла или switch — break;
1900   Ветка 13
1903   Операция — #line 220 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1905   Объявляет — macro_t* macro = (macro_t*)hash_table_find(parser->defines, (yyvsp[(2) - (3)].str));
1906   Если (macro)
1907     Вызывает hash_table_remove (parser->defines, (yyvsp[(2) - (3)].str))
1908     Вызывает ralloc_free (macro)
1910   Вызывает ralloc_free ((yyvsp[(2) - (3)].str))
1912   Выходит из ближайшего цикла или switch — break;
1914   Ветка 14
1917   Операция — #line 228 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1926   Если (parser->skip_stack == NULL || parser->skip_stack->type == SKIP_NO_SKIP)
1929     Вызывает _glcpp_parser_expand_if (parser, IF_EXPANDED, (yyvsp[(2) - (3)].token_list))
1931   Иначе
1933     Вызывает _glcpp_parser_skip_stack_push_if (parser, & (yylsp[(1) - (3)]), 0)
1934     Записывает в parser->skip_stack->type значение SKIP_TO_ENDIF
1937   Выходит из ближайшего цикла или switch — break;
1939   Ветка 15
1942   Операция — #line 247 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1946   Если (parser->skip_stack == NULL || parser->skip_stack->type == SKIP_NO_SKIP)
1949     Вызывает glcpp_error(& (yylsp[(1) - (2)]), parser, "#if with no expression")
1951   Вызывает _glcpp_parser_skip_stack_push_if (parser, & (yylsp[(1) - (2)]), 0)
1953   Выходит из ближайшего цикла или switch — break;
1955   Ветка 16
1958   Операция — #line 257 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1960   Объявляет — macro_t* macro = (macro_t*)hash_table_find(parser->defines, (yyvsp[(2) - (4)].str));
1961   Вызывает ralloc_free ((yyvsp[(2) - (4)].str))
1962   Вызывает _glcpp_parser_skip_stack_push_if (parser, & (yylsp[(1) - (4)]), macro != NULL)
1964   Выходит из ближайшего цикла или switch — break;
1966   Ветка 17
1969   Операция — #line 262 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1971   Объявляет — macro_t* macro = (macro_t*)hash_table_find(parser->defines, (yyvsp[(2) - (4)].str));
1972   Вызывает ralloc_free ((yyvsp[(2) - (4)].str))
1973   Вызывает _glcpp_parser_skip_stack_push_if (parser, & (yylsp[(1) - (4)]), macro == NULL)
1975   Выходит из ближайшего цикла или switch — break;
1977   Ветка 18
1980   Операция — #line 267 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
1989   Если (parser->skip_stack && parser->skip_stack->type == SKIP_TO_ELSE)
1992     Вызывает _glcpp_parser_expand_if (parser, ELIF_EXPANDED, (yyvsp[(2) - (3)].token_list))
1994   Иначе
1996     Вызывает _glcpp_parser_skip_stack_change_if (parser, & (yylsp[(1) - (3)]), "elif", 0)
2000   Выходит из ближайшего цикла или switch — break;
2002   Ветка 19
2005   Операция — #line 286 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2009   Если (parser->skip_stack && parser->skip_stack->type == SKIP_TO_ELSE)
2012     Вызывает glcpp_error(& (yylsp[(1) - (2)]), parser, "#elif with no expression")
2014   Иначе
2016     Вызывает _glcpp_parser_skip_stack_change_if (parser, & (yylsp[(1) - (2)]), "elif", 0)
2018     Вызывает glcpp_warning(& (yylsp[(1) - (2)]), parser, "ignoring illegal #elif without expression")
2021   Выходит из ближайшего цикла или switch — break;
2023   Ветка 20
2026   Операция — #line 301 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2028   Вызывает _glcpp_parser_skip_stack_change_if (parser, & (yylsp[(1) - (2)]), "else", 1)
2030   Выходит из ближайшего цикла или switch — break;
2032   Ветка 21
2035   Операция — #line 304 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2037   Вызывает _glcpp_parser_skip_stack_pop (parser, & (yylsp[(1) - (2)]))
2039   Выходит из ближайшего цикла или switch — break;
2041   Ветка 22
2044   Операция — #line 307 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2046   Объявляет — macro_t* macro = (macro_t*)hash_table_find(parser->defines, "__VERSION__");
2047   Если (macro)
2048     Вызывает hash_table_remove (parser->defines, "__VERSION__")
2049     Вызывает ralloc_free (macro)
2051   Вызывает add_builtin_define (parser, "__VERSION__", (yyvsp[(2) - (3)].ival))
2053   Если ((yyvsp[(2) - (3)].ival) == 100)
2054     Вызывает add_builtin_define (parser, "GL_ES", 1)
2061   Если ((yyvsp[(2) - (3)].ival) >= 130 || (yyvsp[(2) - (3)].ival) == 100)
2062     Вызывает add_builtin_define (parser, "GL_FRAGMENT_PRECISION_HIGH", 1)
2064   Вызывает ralloc_asprintf_rewrite_tail (&parser->output, &parser->output_length, "#version %I64i", (yyvsp[(2) - (3)].ival))
2066   Выходит из ближайшего цикла или switch — break;
2068   Ветка 24
2071   Операция — #line 332 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2073   Если (strlen ((yyvsp[(1) - (1)].str)) >= 3 && strncmp ((yyvsp[(1) - (1)].str), "0x", 2) == 0)
2074     Записывает в (yyval.ival) значение strtoll ((yyvsp[(1) - (1)].str) + 2, NULL, 16)
2075   Иначе
2075     Если ((yyvsp[(1) - (1)].str)[0] == '0')
2076       Записывает в (yyval.ival) значение strtoll ((yyvsp[(1) - (1)].str), NULL, 8)
2077     Иначе
2078       Записывает в (yyval.ival) значение strtoll ((yyvsp[(1) - (1)].str), NULL, 10)
2081   Выходит из ближайшего цикла или switch — break;
2083   Ветка 25
2086   Операция — #line 341 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2088   Записывает в (yyval.ival) значение (yyvsp[(1) - (1)].ival)
2090   Выходит из ближайшего цикла или switch — break;
2092   Ветка 27
2095   Операция — #line 347 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2097   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) || (yyvsp[(3) - (3)].ival)
2099   Выходит из ближайшего цикла или switch — break;
2101   Ветка 28
2104   Операция — #line 350 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2106   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) && (yyvsp[(3) - (3)].ival)
2108   Выходит из ближайшего цикла или switch — break;
2110   Ветка 29
2113   Операция — #line 353 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2115   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) | (yyvsp[(3) - (3)].ival)
2117   Выходит из ближайшего цикла или switch — break;
2119   Ветка 30
2122   Операция — #line 356 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2124   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) ^ (yyvsp[(3) - (3)].ival)
2126   Выходит из ближайшего цикла или switch — break;
2128   Ветка 31
2131   Операция — #line 359 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2133   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) & (yyvsp[(3) - (3)].ival)
2135   Выходит из ближайшего цикла или switch — break;
2137   Ветка 32
2140   Операция — #line 362 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2142   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) != (yyvsp[(3) - (3)].ival)
2144   Выходит из ближайшего цикла или switch — break;
2146   Ветка 33
2149   Операция — #line 365 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2151   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) == (yyvsp[(3) - (3)].ival)
2153   Выходит из ближайшего цикла или switch — break;
2155   Ветка 34
2158   Операция — #line 368 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2160   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) >= (yyvsp[(3) - (3)].ival)
2162   Выходит из ближайшего цикла или switch — break;
2164   Ветка 35
2167   Операция — #line 371 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2169   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) <= (yyvsp[(3) - (3)].ival)
2171   Выходит из ближайшего цикла или switch — break;
2173   Ветка 36
2176   Операция — #line 374 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2178   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) > (yyvsp[(3) - (3)].ival)
2180   Выходит из ближайшего цикла или switch — break;
2182   Ветка 37
2185   Операция — #line 377 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2187   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) < (yyvsp[(3) - (3)].ival)
2189   Выходит из ближайшего цикла или switch — break;
2191   Ветка 38
2194   Операция — #line 380 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2196   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) >> (yyvsp[(3) - (3)].ival)
2198   Выходит из ближайшего цикла или switch — break;
2200   Ветка 39
2203   Операция — #line 383 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2205   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) << (yyvsp[(3) - (3)].ival)
2207   Выходит из ближайшего цикла или switch — break;
2209   Ветка 40
2212   Операция — #line 386 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2214   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) - (yyvsp[(3) - (3)].ival)
2216   Выходит из ближайшего цикла или switch — break;
2218   Ветка 41
2221   Операция — #line 389 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2223   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) + (yyvsp[(3) - (3)].ival)
2225   Выходит из ближайшего цикла или switch — break;
2227   Ветка 42
2230   Операция — #line 392 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2232   Если ((yyvsp[(3) - (3)].ival) == 0)
2233     Вызывает yyerror (& (yylsp[(1) - (3)]), parser, "zero modulus in preprocessor directive")
2235   Иначе
2236     Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) % (yyvsp[(3) - (3)].ival)
2239   Выходит из ближайшего цикла или switch — break;
2241   Ветка 43
2244   Операция — #line 400 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2246   Если ((yyvsp[(3) - (3)].ival) == 0)
2247     Вызывает yyerror (& (yylsp[(1) - (3)]), parser, "division by 0 in preprocessor directive")
2249   Иначе
2250     Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) / (yyvsp[(3) - (3)].ival)
2253   Выходит из ближайшего цикла или switch — break;
2255   Ветка 44
2258   Операция — #line 408 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2260   Записывает в (yyval.ival) значение (yyvsp[(1) - (3)].ival) * (yyvsp[(3) - (3)].ival)
2262   Выходит из ближайшего цикла или switch — break;
2264   Ветка 45
2267   Операция — #line 411 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2269   Записывает в (yyval.ival) значение ! (yyvsp[(2) - (2)].ival)
2271   Выходит из ближайшего цикла или switch — break;
2273   Ветка 46
2276   Операция — #line 414 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2278   Записывает в (yyval.ival) значение ~ (yyvsp[(2) - (2)].ival)
2280   Выходит из ближайшего цикла или switch — break;
2282   Ветка 47
2285   Операция — #line 417 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2287   Записывает в (yyval.ival) значение - (yyvsp[(2) - (2)].ival)
2289   Выходит из ближайшего цикла или switch — break;
2291   Ветка 48
2294   Операция — #line 420 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2296   Записывает в (yyval.ival) значение + (yyvsp[(2) - (2)].ival)
2298   Выходит из ближайшего цикла или switch — break;
2300   Ветка 49
2303   Операция — #line 423 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2305   Записывает в (yyval.ival) значение (yyvsp[(2) - (3)].ival)
2307   Выходит из ближайшего цикла или switch — break;
2309   Ветка 50
2312   Операция — #line 429 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2314   Записывает в (yyval.string_list) значение _string_list_create (parser)
2315   Вызывает _string_list_append_item ((yyval.string_list), (yyvsp[(1) - (1)].str))
2318   Выходит из ближайшего цикла или switch — break;
2320   Ветка 51
2323   Операция — #line 434 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2325   Записывает в (yyval.string_list) значение (yyvsp[(1) - (3)].string_list)
2326   Вызывает _string_list_append_item ((yyval.string_list), (yyvsp[(3) - (3)].str))
2329   Выходит из ближайшего цикла или switch — break;
2331   Ветка 52
2334   Операция — #line 442 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2335   Записывает в (yyval.token_list) значение NULL
2336   Выходит из ближайшего цикла или switch — break;
2338   Ветка 54
2341   Операция — #line 447 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2343   Вызывает yyerror (& (yylsp[(1) - (2)]), parser, "Invalid tokens after #")
2345   Выходит из ближайшего цикла или switch — break;
2347   Ветка 55
2350   Операция — #line 453 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2351   Записывает в (yyval.token_list) значение NULL
2352   Выходит из ближайшего цикла или switch — break;
2354   Ветка 58
2357   Операция — #line 459 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2359   Вызывает glcpp_warning(&(yylsp[(1) - (1)]), parser, "extra tokens at end of directive")
2361   Выходит из ближайшего цикла или switch — break;
2363   Ветка 59
2366   Операция — #line 466 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2368   Объявляет — int v = hash_table_find(parser->defines, (yyvsp[(2) - (2)].str)) ? 1 : 0;
2369   Записывает в (yyval.token) значение _token_create_ival (parser, INTEGER, v)
2371   Выходит из ближайшего цикла или switch — break;
2373   Ветка 60
2376   Операция — #line 470 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2378   Объявляет — int v = hash_table_find(parser->defines, (yyvsp[(3) - (4)].str)) ? 1 : 0;
2379   Записывает в (yyval.token) значение _token_create_ival (parser, INTEGER, v)
2381   Выходит из ближайшего цикла или switch — break;
2383   Ветка 62
2386   Операция — #line 479 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2388   Записывает в (yyval.token_list) значение _token_list_create (parser)
2389   Вызывает _token_list_append ((yyval.token_list), (yyvsp[(1) - (1)].token))
2391   Выходит из ближайшего цикла или switch — break;
2393   Ветка 63
2396   Операция — #line 483 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2398   Записывает в (yyval.token_list) значение (yyvsp[(1) - (2)].token_list)
2399   Вызывает _token_list_append ((yyval.token_list), (yyvsp[(2) - (2)].token))
2401   Выходит из ближайшего цикла или switch — break;
2403   Ветка 64
2406   Операция — #line 490 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2408   Записывает в parser->space_tokens значение 1
2409   Записывает в (yyval.token_list) значение _token_list_create (parser)
2410   Вызывает _token_list_append ((yyval.token_list), (yyvsp[(1) - (1)].token))
2412   Выходит из ближайшего цикла или switch — break;
2414   Ветка 65
2417   Операция — #line 495 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2419   Записывает в (yyval.token_list) значение (yyvsp[(1) - (2)].token_list)
2420   Вызывает _token_list_append ((yyval.token_list), (yyvsp[(2) - (2)].token))
2422   Выходит из ближайшего цикла или switch — break;
2424   Ветка 66
2427   Операция — #line 502 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2429   Записывает в (yyval.token) значение _token_create_str (parser, IDENTIFIER, (yyvsp[(1) - (1)].str))
2430   Записывает в (yyval.token)->location значение yylloc
2432   Выходит из ближайшего цикла или switch — break;
2434   Ветка 67
2437   Операция — #line 506 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2439   Записывает в (yyval.token) значение _token_create_str (parser, INTEGER_STRING, (yyvsp[(1) - (1)].str))
2440   Записывает в (yyval.token)->location значение yylloc
2442   Выходит из ближайшего цикла или switch — break;
2444   Ветка 68
2447   Операция — #line 510 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2449   Записывает в (yyval.token) значение _token_create_ival (parser, (yyvsp[(1) - (1)].ival), (yyvsp[(1) - (1)].ival))
2450   Записывает в (yyval.token)->location значение yylloc
2452   Выходит из ближайшего цикла или switch — break;
2454   Ветка 69
2457   Операция — #line 514 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2459   Записывает в (yyval.token) значение _token_create_str (parser, OTHER, (yyvsp[(1) - (1)].str))
2460   Записывает в (yyval.token)->location значение yylloc
2462   Выходит из ближайшего цикла или switch — break;
2464   Ветка 70
2467   Операция — #line 518 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2469   Записывает в (yyval.token) значение _token_create_ival (parser, SPACE, SPACE)
2470   Записывает в (yyval.token)->location значение yylloc
2472   Выходит из ближайшего цикла или switch — break;
2474   Ветка 71
2477   Операция — #line 525 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2478   Записывает в (yyval.ival) значение '['
2479   Выходит из ближайшего цикла или switch — break;
2481   Ветка 72
2484   Операция — #line 526 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2485   Записывает в (yyval.ival) значение ']'
2486   Выходит из ближайшего цикла или switch — break;
2488   Ветка 73
2491   Операция — #line 527 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2492   Записывает в (yyval.ival) значение '('
2493   Выходит из ближайшего цикла или switch — break;
2495   Ветка 74
2498   Операция — #line 528 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2499   Записывает в (yyval.ival) значение ')'
2500   Выходит из ближайшего цикла или switch — break;
2502   Ветка 75
2505   Операция — #line 529 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2506   Записывает в (yyval.ival) значение '{'
2507   Выходит из ближайшего цикла или switch — break;
2509   Ветка 76
2512   Операция — #line 530 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2513   Записывает в (yyval.ival) значение '}'
2514   Выходит из ближайшего цикла или switch — break;
2516   Ветка 77
2519   Операция — #line 531 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2520   Записывает в (yyval.ival) значение '.'
2521   Выходит из ближайшего цикла или switch — break;
2523   Ветка 78
2526   Операция — #line 532 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2527   Записывает в (yyval.ival) значение '&'
2528   Выходит из ближайшего цикла или switch — break;
2530   Ветка 79
2533   Операция — #line 533 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2534   Записывает в (yyval.ival) значение '*'
2535   Выходит из ближайшего цикла или switch — break;
2537   Ветка 80
2540   Операция — #line 534 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2541   Записывает в (yyval.ival) значение '+'
2542   Выходит из ближайшего цикла или switch — break;
2544   Ветка 81
2547   Операция — #line 535 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2548   Записывает в (yyval.ival) значение '-'
2549   Выходит из ближайшего цикла или switch — break;
2551   Ветка 82
2554   Операция — #line 536 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2555   Записывает в (yyval.ival) значение '~'
2556   Выходит из ближайшего цикла или switch — break;
2558   Ветка 83
2561   Операция — #line 537 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2562   Записывает в (yyval.ival) значение '!'
2563   Выходит из ближайшего цикла или switch — break;
2565   Ветка 84
2568   Операция — #line 538 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2569   Записывает в (yyval.ival) значение '/'
2570   Выходит из ближайшего цикла или switch — break;
2572   Ветка 85
2575   Операция — #line 539 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2576   Записывает в (yyval.ival) значение '%'
2577   Выходит из ближайшего цикла или switch — break;
2579   Ветка 86
2582   Операция — #line 540 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2583   Записывает в (yyval.ival) значение LEFT_SHIFT
2584   Выходит из ближайшего цикла или switch — break;
2586   Ветка 87
2589   Операция — #line 541 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2590   Записывает в (yyval.ival) значение RIGHT_SHIFT
2591   Выходит из ближайшего цикла или switch — break;
2593   Ветка 88
2596   Операция — #line 542 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2597   Записывает в (yyval.ival) значение '<'
2598   Выходит из ближайшего цикла или switch — break;
2600   Ветка 89
2603   Операция — #line 543 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2604   Записывает в (yyval.ival) значение '>'
2605   Выходит из ближайшего цикла или switch — break;
2607   Ветка 90
2610   Операция — #line 544 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2611   Записывает в (yyval.ival) значение LESS_OR_EQUAL
2612   Выходит из ближайшего цикла или switch — break;
2614   Ветка 91
2617   Операция — #line 545 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2618   Записывает в (yyval.ival) значение GREATER_OR_EQUAL
2619   Выходит из ближайшего цикла или switch — break;
2621   Ветка 92
2624   Операция — #line 546 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2625   Записывает в (yyval.ival) значение EQUAL
2626   Выходит из ближайшего цикла или switch — break;
2628   Ветка 93
2631   Операция — #line 547 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2632   Записывает в (yyval.ival) значение NOT_EQUAL
2633   Выходит из ближайшего цикла или switch — break;
2635   Ветка 94
2638   Операция — #line 548 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2639   Записывает в (yyval.ival) значение '^'
2640   Выходит из ближайшего цикла или switch — break;
2642   Ветка 95
2645   Операция — #line 549 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2646   Записывает в (yyval.ival) значение '|'
2647   Выходит из ближайшего цикла или switch — break;
2649   Ветка 96
2652   Операция — #line 550 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2653   Записывает в (yyval.ival) значение AND
2654   Выходит из ближайшего цикла или switch — break;
2656   Ветка 97
2659   Операция — #line 551 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2660   Записывает в (yyval.ival) значение OR
2661   Выходит из ближайшего цикла или switch — break;
2663   Ветка 98
2666   Операция — #line 552 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2667   Записывает в (yyval.ival) значение ';'
2668   Выходит из ближайшего цикла или switch — break;
2670   Ветка 99
2673   Операция — #line 553 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2674   Записывает в (yyval.ival) значение ','
2675   Выходит из ближайшего цикла или switch — break;
2677   Ветка 100
2680   Операция — #line 554 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2681   Записывает в (yyval.ival) значение '='
2682   Выходит из ближайшего цикла или switch — break;
2684   Ветка 101
2687   Операция — #line 555 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.y"
2688   Записывает в (yyval.ival) значение PASTE
2689   Выходит из ближайшего цикла или switch — break;
2694   Операция — #line 2695 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl"
2695   Ветка default
2695     Выходит из ближайшего цикла или switch — break;
2708 Вызывает YY_SYMBOL_PRINT ("-> $$ =", yyr1[yyn], &yyval, &yyloc)
2710 Вызывает YYPOPSTACK (yylen)
2711 Записывает в yylen значение 0
2712 Вызывает YY_STACK_PRINT (yyss, yyssp)
2714 Записывает в *++yyvsp значение yyval
2715 Записывает в *++yylsp значение yyloc
2721 Записывает в yyn значение yyr1[yyn]
2723 Записывает в yystate значение yypgoto[yyn - YYNTOKENS] + *yyssp
2724 Если (0 <= yystate && yystate <= YYLAST && yycheck[yystate] == *yyssp)
2725   Записывает в yystate значение yytable[yystate]
2726 Иначе
2727   Записывает в yystate значение yydefgoto[yyn - YYNTOKENS]
2729 Переходит к метке — goto yynewstate;
2735 Операция — yyerrlab: /* Make sure we have latest lookahead translation. See comments at user semantic actions for why this is necessary. */ yytoken = yychar == YYEMPTY ? YYEMPTY : YYTRANSLATE (yychar);
2741 Если (!yyerrstatus)
2743   Операция — ++yynerrs
2744   Ветка препроцессора — #if ! YYERROR_VERBOSE
2745     Вызывает yyerror (&yylloc, parser, YY_("syntax error"))
2746     Ветка препроцессора — #else
2747       Операция — # define YYSYNTAX_ERROR yysyntax_error (&yymsg_alloc, &yymsg, \ yyssp, yytoken)
2750       Объявляет — char const *yymsgp = YY_("syntax error");
2751       Объявляет — int yysyntax_error_status;
2752       Записывает в yysyntax_error_status значение YYSYNTAX_ERROR
2753       Если (yysyntax_error_status == 0)
2754         Записывает в yymsgp значение yymsg
2755       Иначе
2755         Если (yysyntax_error_status == 1)
2757           Если (yymsg != yymsgbuf)
2758             Вызывает YYSTACK_FREE (yymsg)
2759           Записывает в yymsg значение (char *) YYSTACK_ALLOC (yymsg_alloc)
2760           Если (!yymsg)
2762             Записывает в yymsg значение yymsgbuf
2763             Записывает в yymsg_alloc значение sizeof yymsgbuf
2764             Записывает в yysyntax_error_status значение 2
2766           Иначе
2768             Записывает в yysyntax_error_status значение YYSYNTAX_ERROR
2769             Записывает в yymsgp значение yymsg
2772       Вызывает yyerror (&yylloc, parser, yymsgp)
2773       Если (yysyntax_error_status == 2)
2774         Переходит к метке — goto yyexhaustedlab;
2776       Операция — # undef YYSYNTAX_ERROR
2780 Записывает в yyerror_range[1] значение yylloc
2782 Если (yyerrstatus == 3)
2787   Если (yychar <= YYEOF)
2790     Если (yychar == YYEOF)
2791       Операция — YYABORT
2793   Иначе
2795     Вызывает yydestruct ("Error: discarding", yytoken, &yylval, &yylloc, parser)
2797     Записывает в yychar значение YYEMPTY
2803 Переходит к метке — goto yyerrlab1;
2809 Операция — yyerrorlab: /* Pacify compilers like GCC when the user code never invokes YYERROR and the label yyerrorlab therefore never appears in user code. */ if (/*CONSTCOND*/ 0) goto yyerrorlab;
2817 Записывает в yyerror_range[1] значение yylsp[1-yylen]
2820 Вызывает YYPOPSTACK (yylen)
2821 Записывает в yylen значение 0
2822 Вызывает YY_STACK_PRINT (yyss, yyssp)
2823 Записывает в yystate значение *yyssp
2824 Переходит к метке — goto yyerrlab1;
2830 Операция — yyerrlab1: yyerrstatus = 3;
2833 Цикл — for (;;)
2835   Записывает в yyn значение yypact[yystate]
2836   Если (!yypact_value_is_default (yyn))
2838     Обновляет yyn операцией += с YYTERROR
2839     Если (0 <= yyn && yyn <= YYLAST && yycheck[yyn] == YYTERROR)
2841       Записывает в yyn значение yytable[yyn]
2842       Если (0 < yyn)
2843         Выходит из ближайшего цикла или switch — break;
2848   Если (yyssp == yyss)
2849     Операция — YYABORT
2851   Записывает в yyerror_range[1] значение *yylsp
2852   Вызывает yydestruct ("Error: popping", yystos[yystate], yyvsp, yylsp, parser)
2854   Вызывает YYPOPSTACK (1)
2855   Записывает в yystate значение *yyssp
2856   Вызывает YY_STACK_PRINT (yyss, yyssp)
2859 Записывает в *++yyvsp значение yylval
2861 Записывает в yyerror_range[2] значение yylloc
2864 Вызывает YYLLOC_DEFAULT (yyloc, yyerror_range, 2)
2865 Записывает в *++yylsp значение yyloc
2868 Вызывает YY_SYMBOL_PRINT ("Shifting", yystos[yyn], yyvsp, yylsp)
2870 Записывает в yystate значение yyn
2871 Переходит к метке — goto yynewstate;
2877 Операция — yyacceptlab: yyresult = 0;
2879 Переходит к метке — goto yyreturn;
2884 Операция — yyabortlab: yyresult = 1;
2886 Переходит к метке — goto yyreturn;
2888 Ветка препроцессора — #if !defined(yyoverflow) || YYERROR_VERBOSE
2892   Операция — yyexhaustedlab: yyerror (&yylloc, parser, YY_("memory exhausted"));
2894   Записывает в yyresult значение 2
2898 Операция — yyreturn: if (yychar != YYEMPTY) { /* Make sure we have latest lookahead translation. See comments at user semantic actions for why this is necessary. */ yytoken = YYTRANSLATE (yychar); yydestruct ("Cleanup: discarding lookahead", yytoken, &yylval, &yylloc, parser); }
2909 Вызывает YYPOPSTACK (yylen)
2910 Вызывает YY_STACK_PRINT (yyss, yyssp)
2911 Цикл с условием — while (yyssp != yyss)
2913   Вызывает yydestruct ("Cleanup: popping", yystos[*yyssp], yyvsp, yylsp, parser)
2915   Вызывает YYPOPSTACK (1)
2917 Ветка препроцессора — #ifndef yyoverflow
2918   Если (yyss != yyssa)
2919     Вызывает YYSTACK_FREE (yyss)
2921 Ветка препроцессора — #if YYERROR_VERBOSE
2922   Если (yymsg != yymsgbuf)
2923     Вызывает YYSTACK_FREE (yymsg)
2926 Возвращает YYID (yyresult)
```

<a id="sym-2083296"></a>

## _string_list_create

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 2936 · function

```
string_list_t * _string_list_create(void * ctx)
```

AST · строки 2936–2945

```
2938 Объявляет — string_list_t *list;
2940 Записывает в list значение ralloc (ctx, string_list_t)
2941 Записывает в list->head значение NULL
2942 Записывает в list->tail значение NULL
2944 Возвращает list
```

<a id="sym-2083297"></a>

## _string_list_append_item

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 2948 · function

```
void _string_list_append_item(string_list_t * list,const char * str)
```

AST · строки 2948–2964

```
2950 Объявляет — string_node_t *node;
2952 Записывает в node значение ralloc (list, string_node_t)
2953 Записывает в node->str значение ralloc_strdup (node, str)
2955 Записывает в node->next значение NULL
2957 Если (list->head == NULL)
2958   Записывает в list->head значение node
2959 Иначе
2960   Записывает в list->tail->next значение node
2963 Записывает в list->tail значение node
```

<a id="sym-2083298"></a>

## _string_list_contains

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 2967 · function

```
int _string_list_contains(string_list_t * list,const char * member,int * index)
```

AST · строки 2967–2984

```
2969 Объявляет — string_node_t *node;
2970 Объявляет — int i;
2972 Если (list == NULL)
2973   Возвращает 0
2975 Цикл — for (i = 0, node = list->head; node; i++, node = node->next)
2976   Если (strcmp (node->str, member) == 0)
2977     Если (index)
2978       Записывает в *index значение i
2979     Возвращает 1
2983 Возвращает 0
```

<a id="sym-2083299"></a>

## _string_list_length

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 2987 · function

```
int _string_list_length(string_list_t * list)
```

AST · строки 2987–2999

```
2989 Объявляет — int length = 0;
2990 Объявляет — string_node_t *node;
2992 Если (list == NULL)
2993   Возвращает 0
2995 Цикл — for (node = list->head; node; node = node->next)
2996   Операция — length++
2998 Возвращает length
```

<a id="sym-2083300"></a>

## _string_list_equal

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3002 · function

```
int _string_list_equal(string_list_t * a,string_list_t * b)
```

AST · строки 3002–3024

```
3004 Объявляет — string_node_t *node_a, *node_b;
3006 Если (a == NULL && b == NULL)
3007   Возвращает 1
3009 Если (a == NULL || b == NULL)
3010   Возвращает 0
3012 Цикл — for (node_a = a->head, node_b = b->head; node_a && node_b; node_a = node_a->next, node_b = node_b->next)
3016   Если (strcmp (node_a->str, node_b->str))
3017     Возвращает 0
3023 Возвращает node_a == node_b
```

<a id="sym-2083301"></a>

## _argument_list_create

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3027 · function

```
argument_list_t * _argument_list_create(void * ctx)
```

AST · строки 3027–3036

```
3029 Объявляет — argument_list_t *list;
3031 Записывает в list значение ralloc (ctx, argument_list_t)
3032 Записывает в list->head значение NULL
3033 Записывает в list->tail значение NULL
3035 Возвращает list
```

<a id="sym-2083302"></a>

## _argument_list_append

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3039 · function

```
void _argument_list_append(argument_list_t * list,token_list_t * argument)
```

AST · строки 3039–3055

```
3041 Объявляет — argument_node_t *node;
3043 Записывает в node значение ralloc (list, argument_node_t)
3044 Записывает в node->argument значение argument
3046 Записывает в node->next значение NULL
3048 Если (list->head == NULL)
3049   Записывает в list->head значение node
3050 Иначе
3051   Записывает в list->tail->next значение node
3054 Записывает в list->tail значение node
```

<a id="sym-2083303"></a>

## _argument_list_length

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3058 · function

```
int _argument_list_length(argument_list_t * list)
```

AST · строки 3058–3070

```
3060 Объявляет — int length = 0;
3061 Объявляет — argument_node_t *node;
3063 Если (list == NULL)
3064   Возвращает 0
3066 Цикл — for (node = list->head; node; node = node->next)
3067   Операция — length++
3069 Возвращает length
```

<a id="sym-2083304"></a>

## _argument_list_member_at

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3073 · function

```
token_list_t * _argument_list_member_at(argument_list_t * list,int index)
```

AST · строки 3073–3092

```
3075 Объявляет — argument_node_t *node;
3076 Объявляет — int i;
3078 Если (list == NULL)
3079   Возвращает NULL
3081 Записывает в node значение list->head
3082 Цикл — for (i = 0; i < index; i++)
3083   Записывает в node значение node->next
3084   Если (node == NULL)
3085     Выходит из ближайшего цикла или switch — break;
3088 Если (node)
3089   Возвращает node->argument
3091 Возвращает NULL
```

<a id="sym-2083305"></a>

## _token_create_str

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3096 · function

```
token_t * _token_create_str(void * ctx,int type,char * str)
```

AST · строки 3096–3107

```
3098 Объявляет — token_t *token;
3100 Записывает в token значение ralloc (ctx, token_t)
3101 Записывает в token->type значение type
3102 Записывает в token->value.str значение str
3106 Возвращает token
```

<a id="sym-2083306"></a>

## _token_create_ival

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3110 · function

```
token_t * _token_create_ival(void * ctx,int type,int ival)
```

AST · строки 3110–3119

```
3112 Объявляет — token_t *token;
3114 Записывает в token значение ralloc (ctx, token_t)
3115 Записывает в token->type значение type
3116 Записывает в token->value.ival значение ival
3118 Возвращает token
```

<a id="sym-2083307"></a>

## _token_list_create

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3122 · function

```
token_list_t * _token_list_create(void * ctx)
```

AST · строки 3122–3132

```
3124 Объявляет — token_list_t *list;
3126 Записывает в list значение ralloc (ctx, token_list_t)
3127 Записывает в list->head значение NULL
3128 Записывает в list->tail значение NULL
3129 Записывает в list->non_space_tail значение NULL
3131 Возвращает list
```

<a id="sym-2083308"></a>

## _token_list_append

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3135 · function

```
void _token_list_append(token_list_t * list,token_t * token)
```

AST · строки 3135–3152

```
3137 Объявляет — token_node_t *node;
3139 Записывает в node значение ralloc (list, token_node_t)
3140 Записывает в node->token значение token
3141 Записывает в node->next значение NULL
3143 Если (list->head == NULL)
3144   Записывает в list->head значение node
3145 Иначе
3146   Записывает в list->tail->next значение node
3149 Записывает в list->tail значение node
3150 Если (token->type != SPACE)
3151   Записывает в list->non_space_tail значение node
```

<a id="sym-2083309"></a>

## _token_list_append_list

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3155 · function

```
void _token_list_append_list(token_list_t * list,token_list_t * tail)
```

AST · строки 3155–3168

```
3157 Если (tail == NULL || tail->head == NULL)
3158   Завершает вызов без значения
3160 Если (list->head == NULL)
3161   Записывает в list->head значение tail->head
3162 Иначе
3163   Записывает в list->tail->next значение tail->head
3166 Записывает в list->tail значение tail->tail
3167 Записывает в list->non_space_tail значение tail->non_space_tail
```

<a id="sym-2083310"></a>

## _token_list_copy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3171 · function

```
token_list_t * _token_list_copy(void * ctx,token_list_t * other)
```

AST · строки 3171–3187

```
3173 Объявляет — token_list_t *copy;
3174 Объявляет — token_node_t *node;
3176 Если (other == NULL)
3177   Возвращает NULL
3179 Записывает в copy значение _token_list_create (ctx)
3180 Цикл — for (node = other->head; node; node = node->next)
3181   Объявляет — token_t *new_token = ralloc (copy, token_t);
3182   Записывает в *new_token значение *node->token
3183   Вызывает _token_list_append (copy, new_token)
3186 Возвращает copy
```

<a id="sym-2083311"></a>

## _token_list_trim_trailing_space

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3190 · function

```
void _token_list_trim_trailing_space(token_list_t * list)
```

AST · строки 3190–3205

```
3192 Объявляет — token_node_t *tail, *next;
3194 Если (list->non_space_tail)
3195   Записывает в tail значение list->non_space_tail->next
3196   Записывает в list->non_space_tail->next значение NULL
3197   Записывает в list->tail значение list->non_space_tail
3199   Цикл с условием — while (tail)
3200     Записывает в next значение tail->next
3201     Вызывает ralloc_free (tail)
3202     Записывает в tail значение next
```

<a id="sym-2083312"></a>

## _token_list_is_empty_ignoring_space

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3208 · function

```
int _token_list_is_empty_ignoring_space(token_list_t * l)
```

AST · строки 3208–3220

```
3210 Объявляет — token_node_t *n;
3212 Если (l == NULL)
3213   Возвращает 1
3215 Записывает в n значение l->head
3216 Цикл с условием — while (n != NULL && n->token->type == SPACE)
3217   Записывает в n значение n->next
3219 Возвращает n == NULL
```

<a id="sym-2083313"></a>

## _token_list_equal_ignoring_space

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3223 · function

```
int _token_list_equal_ignoring_space(token_list_t * a,token_list_t * b)
```

AST · строки 3223–3281

```
3225 Объявляет — token_node_t *node_a, *node_b;
3227 Если (a == NULL || b == NULL)
3228   Объявляет — int a_empty = _token_list_is_empty_ignoring_space(a);
3229   Объявляет — int b_empty = _token_list_is_empty_ignoring_space(b);
3230   Возвращает a_empty == b_empty
3233 Записывает в node_a значение a->head
3234 Записывает в node_b значение b->head
3236 Цикл с условием — while (1)
3238   Если (node_a == NULL && node_b == NULL)
3239     Выходит из ближайшего цикла или switch — break;
3241   Если (node_a == NULL || node_b == NULL)
3242     Возвращает 0
3244   Если (node_a->token->type == SPACE)
3245     Записывает в node_a значение node_a->next
3246     Переходит к следующей итерации — continue;
3249   Если (node_b->token->type == SPACE)
3250     Записывает в node_b значение node_b->next
3251     Переходит к следующей итерации — continue;
3254   Если (node_a->token->type != node_b->token->type)
3255     Возвращает 0
3257   Выбор ветви — switch (node_a->token->type)
3258     Ветка INTEGER
3259       Если (node_a->token->value.ival != node_b->token->value.ival)
3262         Возвращает 0
3264       Выходит из ближайшего цикла или switch — break;
3265     Ветка IDENTIFIER
3266     Ветка INTEGER_STRING
3267     Ветка OTHER
3268       Если (strcmp (node_a->token->value.str, node_b->token->value.str))
3271         Возвращает 0
3273       Выходит из ближайшего цикла или switch — break;
3276   Записывает в node_a значение node_a->next
3277   Записывает в node_b значение node_b->next
3280 Возвращает 1
```

<a id="sym-2083314"></a>

## _token_print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3284 · function

```
void _token_print(char ** out,size_t * len,token_t * token)
```

AST · строки 3284–3340

```
3286 Если (token->type < 256)
3287   Вызывает ralloc_asprintf_rewrite_tail (out, len, "%c", token->type)
3288   Завершает вызов без значения
3291 Выбор ветви — switch (token->type)
3292   Ветка INTEGER
3293     Вызывает ralloc_asprintf_rewrite_tail (out, len, "%I64i", token->value.ival)
3294     Выходит из ближайшего цикла или switch — break;
3295   Ветка IDENTIFIER
3296   Ветка INTEGER_STRING
3297   Ветка OTHER
3298     Вызывает ralloc_asprintf_rewrite_tail (out, len, "%s", token->value.str)
3299     Выходит из ближайшего цикла или switch — break;
3300   Ветка SPACE
3301     Вызывает ralloc_asprintf_rewrite_tail (out, len, " ")
3302     Выходит из ближайшего цикла или switch — break;
3303   Ветка LEFT_SHIFT
3304     Вызывает ralloc_asprintf_rewrite_tail (out, len, "<<")
3305     Выходит из ближайшего цикла или switch — break;
3306   Ветка RIGHT_SHIFT
3307     Вызывает ralloc_asprintf_rewrite_tail (out, len, ">>")
3308     Выходит из ближайшего цикла или switch — break;
3309   Ветка LESS_OR_EQUAL
3310     Вызывает ralloc_asprintf_rewrite_tail (out, len, "<=")
3311     Выходит из ближайшего цикла или switch — break;
3312   Ветка GREATER_OR_EQUAL
3313     Вызывает ralloc_asprintf_rewrite_tail (out, len, ">=")
3314     Выходит из ближайшего цикла или switch — break;
3315   Ветка EQUAL
3316     Вызывает ralloc_asprintf_rewrite_tail (out, len, "==")
3317     Выходит из ближайшего цикла или switch — break;
3318   Ветка NOT_EQUAL
3319     Вызывает ralloc_asprintf_rewrite_tail (out, len, "!=")
3320     Выходит из ближайшего цикла или switch — break;
3321   Ветка AND
3322     Вызывает ralloc_asprintf_rewrite_tail (out, len, "&&")
3323     Выходит из ближайшего цикла или switch — break;
3324   Ветка OR
3325     Вызывает ralloc_asprintf_rewrite_tail (out, len, "||")
3326     Выходит из ближайшего цикла или switch — break;
3327   Ветка PASTE
3328     Вызывает ralloc_asprintf_rewrite_tail (out, len, "##")
3329     Выходит из ближайшего цикла или switch — break;
3330   Ветка COMMA_FINAL
3331     Вызывает ralloc_asprintf_rewrite_tail (out, len, ",")
3332     Выходит из ближайшего цикла или switch — break;
3333   Ветка PLACEHOLDER
3335     Выходит из ближайшего цикла или switch — break;
3336   Ветка default
3337     Вызывает check(!"Error: Don't know how to print token.")
3338     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2083315"></a>

## _token_paste

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3349 · function

```
token_t * _token_paste(glcpp_parser_t * parser,token_t * token,token_t * other)
```

AST · строки 3349–3428

```
3351 Объявляет — token_t *combined = NULL;
3354 Если (other->type == PLACEHOLDER)
3355   Возвращает token
3358 Если (token->type == PLACEHOLDER)
3359   Возвращает other
3363 Выбор ветви — switch (token->type)
3364   Ветка '<'
3365     Если (other->type == '<')
3366       Записывает в combined значение _token_create_ival (token, LEFT_SHIFT, LEFT_SHIFT)
3367     Иначе
3367       Если (other->type == '=')
3368         Записывает в combined значение _token_create_ival (token, LESS_OR_EQUAL, LESS_OR_EQUAL)
3369     Выходит из ближайшего цикла или switch — break;
3370   Ветка '>'
3371     Если (other->type == '>')
3372       Записывает в combined значение _token_create_ival (token, RIGHT_SHIFT, RIGHT_SHIFT)
3373     Иначе
3373       Если (other->type == '=')
3374         Записывает в combined значение _token_create_ival (token, GREATER_OR_EQUAL, GREATER_OR_EQUAL)
3375     Выходит из ближайшего цикла или switch — break;
3376   Ветка '='
3377     Если (other->type == '=')
3378       Записывает в combined значение _token_create_ival (token, EQUAL, EQUAL)
3379     Выходит из ближайшего цикла или switch — break;
3380   Ветка '!'
3381     Если (other->type == '=')
3382       Записывает в combined значение _token_create_ival (token, NOT_EQUAL, NOT_EQUAL)
3383     Выходит из ближайшего цикла или switch — break;
3384   Ветка '&'
3385     Если (other->type == '&')
3386       Записывает в combined значение _token_create_ival (token, AND, AND)
3387     Выходит из ближайшего цикла или switch — break;
3388   Ветка '|'
3389     Если (other->type == '|')
3390       Записывает в combined значение _token_create_ival (token, OR, OR)
3391     Выходит из ближайшего цикла или switch — break;
3394 Если (combined != NULL)
3396   Записывает в combined->location значение token->location
3397   Возвращает combined
3408 Если ((token->type == IDENTIFIER || token->type == OTHER || token->type == INTEGER_STRING) && (other->type == IDENTIFIER || other->type == OTHER || other->type == INTEGER_STRING))
3411   Объявляет — char *str;
3413   Записывает в str значение ralloc_asprintf (token, "%s%s", token->value.str, other->value.str)
3415   Записывает в combined значение _token_create_str (token, token->type, str)
3416   Записывает в combined->location значение token->location
3417   Возвращает combined
3420 Вызывает glcpp_error (&token->location, parser, "")
3421 Вызывает ralloc_asprintf_rewrite_tail (&parser->info_log, &parser->info_log_length, "Pasting \"")
3422 Вызывает _token_print (&parser->info_log, &parser->info_log_length, token)
3423 Вызывает ralloc_asprintf_rewrite_tail (&parser->info_log, &parser->info_log_length, "\" and \"")
3424 Вызывает _token_print (&parser->info_log, &parser->info_log_length, other)
3425 Вызывает ralloc_asprintf_rewrite_tail (&parser->info_log, &parser->info_log_length, "\" does not give a valid preprocessing token.\n")
3427 Возвращает token
```

<a id="sym-2083316"></a>

## _token_list_print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3431 · function

```
void _token_list_print(glcpp_parser_t * parser,token_list_t * list)
```

AST · строки 3431–3440

```
3433 Объявляет — token_node_t *node;
3435 Если (list == NULL)
3436   Завершает вызов без значения
3438 Цикл — for (node = list->head; node; node = node->next)
3439   Вызывает _token_print (&parser->output, &parser->output_length, node->token)
```

<a id="sym-2083317"></a>

## yyerror

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3443 · function

```
void yyerror(YYLTYPE * locp,glcpp_parser_t * parser,const char * error)
```

Передаёт управление glcpp_error с аргументами locp, parser, "%s", error. Сам вызов записан как отдельная инструкция.

AST · строки 3443–3446

```
3445 Вызывает glcpp_error(locp, parser, "%s", error)
```

<a id="sym-2083318"></a>

## add_builtin_define

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3448 · function

```
void add_builtin_define(glcpp_parser_t * parser,const char * name,int value)
```

AST · строки 3448–3459

```
3451 Объявляет — token_t *tok;
3452 Объявляет — token_list_t *list;
3454 Записывает в tok значение _token_create_ival (parser, INTEGER, value)
3456 Записывает в list значение _token_list_create(parser)
3457 Вызывает _token_list_append(list, tok)
3458 Вызывает _define_object_macro(parser, NULL, name, list)
```

<a id="sym-2083319"></a>

## glcpp_parser_create

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3462 · function

```
glcpp_parser_t * glcpp_parser_create(void)
```

AST · строки 3462–3494

```
3464 Объявляет — glcpp_parser_t *parser;
3465 Объявляет — int language_version;
3467 Записывает в parser значение ralloc (NULL, glcpp_parser_t)
3469 Вызывает glcpp_lex_init_extra (parser, &parser->scanner)
3470 Записывает в parser->defines значение hash_table_ctor (32, hash_table_string_hash, hash_table_string_compare)
3472 Записывает в parser->active значение NULL
3473 Записывает в parser->lexing_if значение 0
3474 Записывает в parser->space_tokens значение 1
3475 Записывает в parser->newline_as_space значение 0
3476 Записывает в parser->in_control_line значение 0
3477 Записывает в parser->paren_count значение 0
3479 Записывает в parser->skip_stack значение NULL
3481 Записывает в parser->lex_from_list значение NULL
3482 Записывает в parser->lex_from_node значение NULL
3484 Записывает в parser->output значение ralloc_strdup(parser, "")
3485 Записывает в parser->output_length значение 0
3486 Записывает в parser->info_log значение ralloc_strdup(parser, "")
3487 Записывает в parser->info_log_length значение 0
3488 Записывает в parser->error значение 0
3490 Записывает в language_version значение 110
3491 Вызывает add_builtin_define(parser, "__VERSION__", language_version)
3493 Возвращает parser
```

<a id="sym-2083320"></a>

## glcpp_parser_parse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3497 · function

```
int glcpp_parser_parse(glcpp_parser_t * parser)
```

AST · строки 3497–3500

```
3499 Возвращает yyparse (parser)
```

<a id="sym-2083321"></a>

## glcpp_parser_destroy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3503 · function

```
void glcpp_parser_destroy(glcpp_parser_t * parser)
```

AST · строки 3503–3508

```
3505 Вызывает glcpp_lex_destroy (parser->scanner)
3506 Вызывает hash_table_dtor (parser->defines)
3507 Вызывает ralloc_free (parser)
```

<a id="sym-2083322"></a>

## _arguments_parse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3541 · function

```
function_status_t _arguments_parse(argument_list_t * arguments,token_node_t * node,token_node_t ** last)
```

AST · строки 3541–3598

```
3545 Объявляет — token_list_t *argument;
3546 Объявляет — int paren_count;
3548 Записывает в node значение node->next
3551 Цикл с условием — while (node && node->token->type == SPACE)
3552   Записывает в node значение node->next
3554 Если (node == NULL || node->token->type != '(')
3555   Возвращает FUNCTION_NOT_A_FUNCTION
3557 Записывает в node значение node->next
3559 Записывает в argument значение _token_list_create (arguments)
3560 Вызывает _argument_list_append (arguments, argument)
3562 Цикл — for (paren_count = 1; node; node = node->next)
3563   Если (node->token->type == '(')
3565     Операция — paren_count++
3567   Иначе
3567     Если (node->token->type == ')')
3569       Операция — paren_count--
3570       Если (paren_count == 0)
3571         Выходит из ближайшего цикла или switch — break;
3574   Если (node->token->type == ',' && paren_count == 1)
3577     Вызывает _token_list_trim_trailing_space (argument)
3578     Записывает в argument значение _token_list_create (arguments)
3579     Вызывает _argument_list_append (arguments, argument)
3581   Иначе
3582     Если (argument->head == NULL)
3585       Если (node->token->type == SPACE)
3586         Переходит к следующей итерации — continue;
3588     Вызывает _token_list_append (argument, node->token)
3592 Если (paren_count)
3593   Возвращает FUNCTION_UNBALANCED_PARENTHESES
3595 Записывает в *last значение node
3597 Возвращает FUNCTION_STATUS_SUCCESS
```

<a id="sym-2083323"></a>

## _token_list_create_with_one_space

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3601 · function

```
token_list_t * _token_list_create_with_one_space(void * ctx)
```

AST · строки 3601–3611

```
3603 Объявляет — token_list_t *list;
3604 Объявляет — token_t *space;
3606 Записывает в list значение _token_list_create (ctx)
3607 Записывает в space значение _token_create_ival (list, SPACE, SPACE)
3608 Вызывает _token_list_append (list, space)
3610 Возвращает list
```

<a id="sym-2083324"></a>

## _glcpp_parser_expand_if

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3614 · function

```
void _glcpp_parser_expand_if(glcpp_parser_t * parser,int type,token_list_t * list)
```

AST · строки 3614–3625

```
3616 Объявляет — token_list_t *expanded;
3617 Объявляет — token_t *token;
3619 Записывает в expanded значение _token_list_create (parser)
3620 Записывает в token значение _token_create_ival (parser, type, type)
3621 Вызывает _token_list_append (expanded, token)
3622 Вызывает _glcpp_parser_expand_token_list (parser, list)
3623 Вызывает _token_list_append_list (expanded, list)
3624 Вызывает glcpp_parser_lex_from (parser, expanded)
```

<a id="sym-2083325"></a>

## _glcpp_parser_apply_pastes

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3628 · function

```
void _glcpp_parser_apply_pastes(glcpp_parser_t * parser,token_list_t * list)
```

AST · строки 3628–3667

```
3630 Объявляет — token_node_t *node;
3632 Записывает в node значение list->head
3633 Цикл с условием — while (node)
3635   Объявляет — token_node_t *next_non_space;
3638   Записывает в next_non_space значение node->next
3639   Цикл с условием — while (next_non_space && next_non_space->token->type == SPACE)
3640     Записывает в next_non_space значение next_non_space->next
3642   Если (next_non_space == NULL)
3643     Выходит из ближайшего цикла или switch — break;
3645   Если (next_non_space->token->type != PASTE)
3646     Записывает в node значение next_non_space
3647     Переходит к следующей итерации — continue;
3651   Записывает в next_non_space значение next_non_space->next
3652   Цикл с условием — while (next_non_space && next_non_space->token->type == SPACE)
3653     Записывает в next_non_space значение next_non_space->next
3655   Если (next_non_space == NULL)
3656     Вызывает yyerror (&node->token->location, parser, "'##' cannot appear at either end of a macro expansion\n")
3657     Завершает вызов без значения
3660   Записывает в node->token значение _token_paste (parser, node->token, next_non_space->token)
3661   Записывает в node->next значение next_non_space->next
3662   Если (next_non_space == list->tail)
3663     Записывает в list->tail значение node
3666 Записывает в list->non_space_tail значение list->tail
```

<a id="sym-2083326"></a>

## _glcpp_parser_expand_function

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3687 · function

```
token_list_t * _glcpp_parser_expand_function(glcpp_parser_t * parser,token_node_t * node,token_node_t ** last)
```

AST · строки 3687–3783

```
3692 Объявляет — macro_t* macro;
3693 Объявляет — const char *identifier;
3694 Объявляет — argument_list_t *arguments;
3695 Объявляет — function_status_t status;
3696 Объявляет — token_list_t *substituted;
3697 Объявляет — int parameter_index;
3699 Записывает в identifier значение node->token->value.str
3701 Записывает в macro значение (macro_t*)hash_table_find(parser->defines, identifier)
3703 Вызывает check (macro->is_function)
3705 Записывает в arguments значение _argument_list_create (parser)
3706 Записывает в status значение _arguments_parse (arguments, node, last)
3708 Выбор ветви — switch (status)
3709   Ветка FUNCTION_STATUS_SUCCESS
3710     Выходит из ближайшего цикла или switch — break;
3711   Ветка FUNCTION_NOT_A_FUNCTION
3712     Возвращает NULL
3713   Ветка FUNCTION_UNBALANCED_PARENTHESES
3714     Вызывает glcpp_error (&node->token->location, parser, "Macro %s call has unbalanced parentheses\n", identifier)
3715     Возвращает NULL
3719 Если (macro->replacements == NULL)
3720   Вызывает ralloc_free (arguments)
3721   Возвращает _token_list_create_with_one_space (parser)
3724 Если (! ((_argument_list_length (arguments) == _string_list_length (macro->parameters)) || (_string_list_length (macro->parameters) == 0 && _argument_list_length (arguments) == 1 && arguments->head->argument->head == NULL)))
3730   Вызывает glcpp_error (&node->token->location, parser, "Error: macro %s invoked with %d arguments (expected %d)\n", identifier, _argument_list_length (arguments), _string_list_length (macro->parameters))
3735   Возвращает NULL
3739 Записывает в substituted значение _token_list_create (arguments)
3741 Цикл — for (node = macro->replacements->head; node; node = node->next)
3743   Если (node->token->type == IDENTIFIER && _string_list_contains (macro->parameters, node->token->value.str, &parameter_index))
3748     Объявляет — token_list_t *argument;
3749     Записывает в argument значение _argument_list_member_at (arguments, parameter_index)
3754     Если (argument->head)
3755       Объявляет — token_list_t *expanded_argument;
3756       Записывает в expanded_argument значение _token_list_copy (parser, argument)
3758       Вызывает _glcpp_parser_expand_token_list (parser, expanded_argument)
3760       Вызывает _token_list_append_list (substituted, expanded_argument)
3762     Иначе
3763       Объявляет — token_t *new_token;
3765       Записывает в new_token значение _token_create_ival (substituted, PLACEHOLDER, PLACEHOLDER)
3768       Вызывает _token_list_append (substituted, new_token)
3770   Иначе
3771     Вызывает _token_list_append (substituted, node->token)
3778 Вызывает _token_list_trim_trailing_space (substituted)
3780 Вызывает _glcpp_parser_apply_pastes (parser, substituted)
3782 Возвращает substituted
```

<a id="sym-2083327"></a>

## _glcpp_parser_expand_node

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3801 · function

```
token_list_t * _glcpp_parser_expand_node(glcpp_parser_t * parser,token_node_t * node,token_node_t ** last)
```

AST · строки 3801–3863

```
3805 Объявляет — token_t *token = node->token;
3806 Объявляет — const char *identifier;
3807 Объявляет — macro_t* macro;
3810 Если (token->type != IDENTIFIER)
3814   Если (token->type == ',')
3815     Записывает в token->type значение COMMA_FINAL
3816     Записывает в token->value.ival значение COMMA_FINAL
3819   Возвращает NULL
3823 Записывает в identifier значение token->value.str
3824 Записывает в macro значение (macro_t*)hash_table_find(parser->defines, identifier)
3827 Если (macro == NULL)
3828   Возвращает NULL
3832 Если (_parser_active_list_contains (parser, identifier))
3836   Объявляет — char *str;
3837   Объявляет — token_list_t *expansion;
3838   Объявляет — token_t *final;
3840   Записывает в str значение ralloc_strdup (parser, token->value.str)
3841   Записывает в final значение _token_create_str (parser, OTHER, str)
3842   Записывает в expansion значение _token_list_create (parser)
3843   Вызывает _token_list_append (expansion, final)
3844   Записывает в *last значение node
3845   Возвращает expansion
3848 Если (! macro->is_function)
3850   Объявляет — token_list_t *replacement;
3851   Записывает в *last значение node
3854   Если (macro->replacements == NULL)
3855     Возвращает _token_list_create_with_one_space (parser)
3857   Записывает в replacement значение _token_list_copy (parser, macro->replacements)
3858   Вызывает _glcpp_parser_apply_pastes (parser, replacement)
3859   Возвращает replacement
3862 Возвращает _glcpp_parser_expand_function (parser, node, last)
```

<a id="sym-2083328"></a>

## _parser_active_list_push

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3873 · function

```
void _parser_active_list_push(glcpp_parser_t * parser,const char * identifier,token_node_t * marker)
```

AST · строки 3873–3885

```
3877 Объявляет — active_list_t *node;
3879 Записывает в node значение ralloc (parser->active, active_list_t)
3880 Записывает в node->identifier значение ralloc_strdup (node, identifier)
3881 Записывает в node->marker значение marker
3882 Записывает в node->next значение parser->active
3884 Записывает в parser->active значение node
```

<a id="sym-2083329"></a>

## _parser_active_list_pop

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3888 · function

```
void _parser_active_list_pop(glcpp_parser_t * parser)
```

AST · строки 3888–3901

```
3890 Объявляет — active_list_t *node = parser->active;
3892 Если (node == NULL)
3893   Записывает в parser->active значение NULL
3894   Завершает вызов без значения
3897 Записывает в node значение parser->active->next
3898 Вызывает ralloc_free (parser->active)
3900 Записывает в parser->active значение node
```

<a id="sym-2083330"></a>

## _parser_active_list_contains

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3904 · function

```
int _parser_active_list_contains(glcpp_parser_t * parser,const char * identifier)
```

AST · строки 3904–3916

```
3906 Объявляет — active_list_t *node;
3908 Если (parser->active == NULL)
3909   Возвращает 0
3911 Цикл — for (node = parser->active; node; node = node->next)
3912   Если (strcmp (node->identifier, identifier) == 0)
3913     Возвращает 1
3915 Возвращает 0
```

<a id="sym-2083331"></a>

## _glcpp_parser_expand_token_list

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3924 · function

```
void _glcpp_parser_expand_token_list(glcpp_parser_t * parser,token_list_t * list)
```

AST · строки 3924–3992

```
3927 Объявляет — token_node_t *node_prev;
3928 Объявляет — token_node_t *node, *last = NULL;
3929 Объявляет — token_list_t *expansion;
3930 Объявляет — active_list_t *active_initial = parser->active;
3932 Если (list == NULL)
3933   Завершает вызов без значения
3935 Вызывает _token_list_trim_trailing_space (list)
3937 Записывает в node_prev значение NULL
3938 Записывает в node значение list->head
3940 Цикл с условием — while (node)
3942   Цикл с условием — while (parser->active && parser->active->marker == node)
3943     Вызывает _parser_active_list_pop (parser)
3945   Записывает в expansion значение _glcpp_parser_expand_node (parser, node, &last)
3946   Если (expansion)
3947     Объявляет — token_node_t *n;
3949     Цикл — for (n = node; n != last->next; n = n->next)
3950       Цикл с условием — while (parser->active && parser->active->marker == n)
3953         Вызывает _parser_active_list_pop (parser)
3956     Вызывает _parser_active_list_push (parser, node->token->value.str, last->next)
3963     Если (expansion->head)
3964       Если (node_prev)
3965         Записывает в node_prev->next значение expansion->head
3966       Иначе
3967         Записывает в list->head значение expansion->head
3968       Записывает в expansion->tail->next значение last->next
3969       Если (last == list->tail)
3970         Записывает в list->tail значение expansion->tail
3971     Иначе
3972       Если (node_prev)
3973         Записывает в node_prev->next значение last->next
3974       Иначе
3975         Записывает в list->head значение last->next
3976       Если (last == list->tail)
3977         Записывает в list->tail значение NULL
3979   Иначе
3980     Записывает в node_prev значение node
3982   Записывает в node значение node_prev ? node_prev->next : list->head
3988 Цикл с условием — while (parser->active && parser->active != active_initial)
3989   Вызывает _parser_active_list_pop (parser)
3991 Записывает в list->non_space_tail значение list->tail
```

<a id="sym-2083332"></a>

## _glcpp_parser_print_expanded_token_list

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 3995 · function

```
void _glcpp_parser_print_expanded_token_list(glcpp_parser_t * parser,token_list_t * list)
```

AST · строки 3995–4006

```
3998 Если (list == NULL)
3999   Завершает вызов без значения
4001 Вызывает _glcpp_parser_expand_token_list (parser, list)
4003 Вызывает _token_list_trim_trailing_space (list)
4005 Вызывает _token_list_print (parser, list)
```

<a id="sym-2083333"></a>

## _check_for_reserved_macro_name

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 4009 · function

```
void _check_for_reserved_macro_name(glcpp_parser_t * parser,YYLTYPE * loc,const char * identifier)
```

AST · строки 4009–4021

```
4015 Если (strstr(identifier, "__"))
4016   Вызывает glcpp_error (loc, parser, "Macro names containing \"__\" are reserved.\n")
4018 Если (strncmp(identifier, "GL_", 3) == 0)
4019   Вызывает glcpp_error (loc, parser, "Macro names starting with \"GL_\" are reserved.\n")
```

<a id="sym-2083334"></a>

## _macro_equal

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 4024 · function

```
int _macro_equal(macro_t * a,macro_t * b)
```

AST · строки 4024–4036

```
4026 Если (a->is_function != b->is_function)
4027   Возвращает 0
4029 Если (a->is_function)
4030   Если (! _string_list_equal (a->parameters, b->parameters))
4031     Возвращает 0
4034 Возвращает _token_list_equal_ignoring_space (a->replacements, b->replacements)
```

<a id="sym-2083335"></a>

## _define_object_macro

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 4039 · function

```
void _define_object_macro(glcpp_parser_t * parser,YYLTYPE * loc,const char * identifier,token_list_t * replacements)
```

AST · строки 4039–4068

```
4044 Объявляет — macro_t* macro, *previous;
4046 Если (loc != NULL)
4047   Вызывает _check_for_reserved_macro_name(parser, loc, identifier)
4049 Записывает в macro значение ralloc (parser, macro_t)
4051 Записывает в macro->is_function значение 0
4052 Записывает в macro->parameters значение NULL
4053 Записывает в macro->identifier значение ralloc_strdup (macro, identifier)
4054 Записывает в macro->replacements значение replacements
4057 Записывает в previous значение (macro_t*)hash_table_find(parser->defines, identifier)
4058 Если (previous)
4059   Если (_macro_equal (macro, previous))
4060     Вызывает ralloc_free (macro)
4061     Завершает вызов без значения
4063   Вызывает glcpp_error (loc, parser, "Redefinition of macro %s\n", identifier)
4067 Вызывает hash_table_insert (parser->defines, macro, identifier)
```

<a id="sym-2083336"></a>

## _define_function_macro

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 4071 · function

```
void _define_function_macro(glcpp_parser_t * parser,YYLTYPE * loc,const char * identifier,string_list_t * parameters,token_list_t * replacements)
```

AST · строки 4071–4100

```
4077 Объявляет — macro_t* macro, *previous;
4079 Вызывает _check_for_reserved_macro_name(parser, loc, identifier)
4081 Записывает в macro значение ralloc (parser, macro_t)
4085 Записывает в macro->is_function значение 1
4086 Записывает в macro->parameters значение parameters
4087 Записывает в macro->identifier значение ralloc_strdup (macro, identifier)
4088 Записывает в macro->replacements значение replacements
4089 Записывает в previous значение (macro_t*)hash_table_find(parser->defines, identifier)
4090 Если (previous)
4091   Если (_macro_equal (macro, previous))
4092     Вызывает ralloc_free (macro)
4093     Завершает вызов без значения
4095   Вызывает glcpp_error (loc, parser, "Redefinition of macro %s\n", identifier)
4099 Вызывает hash_table_insert (parser->defines, macro, identifier)
```

<a id="sym-2083337"></a>

## glcpp_parser_lex

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 4103 · function

```
int glcpp_parser_lex(YYSTYPE * yylval,YYLTYPE * yylloc,glcpp_parser_t * parser)
```

AST · строки 4103–4179

```
4105 Объявляет — token_node_t *node;
4106 Объявляет — int ret;
4108 Если (parser->lex_from_list == NULL)
4109   Записывает в ret значение glcpp_lex (yylval, yylloc, parser->scanner)
4123   Если (parser->newline_as_space)
4125     Если (ret == '(')
4126       Операция — parser->paren_count++
4127     Иначе
4127       Если (ret == ')')
4128         Операция — parser->paren_count--
4129         Если (parser->paren_count == 0)
4130           Записывает в parser->newline_as_space значение 0
4131       Иначе
4131         Если (ret == NEWLINE)
4132           Записывает в ret значение SPACE
4133         Иначе
4133           Если (ret != SPACE)
4134             Если (parser->paren_count == 0)
4135               Записывает в parser->newline_as_space значение 0
4138   Иначе
4138     Если (parser->in_control_line)
4140       Если (ret == NEWLINE)
4141         Записывает в parser->in_control_line значение 0
4143     Иначе
4143       Если (ret == HASH_DEFINE_OBJ || ret == HASH_DEFINE_FUNC || ret == HASH_UNDEF || ret == HASH_IF || ret == HASH_IFDEF || ret == HASH_IFNDEF || ret == HASH_ELIF || ret == HASH_ELSE || ret == HASH_ENDIF || ret == HASH)
4149         Записывает в parser->in_control_line значение 1
4151       Иначе
4151         Если (ret == IDENTIFIER)
4153           Объявляет — macro_t* macro;
4154           Записывает в macro значение (macro_t*)hash_table_find(parser->defines, yylval->str)
4156           Если (macro && macro->is_function)
4157             Записывает в parser->newline_as_space значение 1
4158             Записывает в parser->paren_count значение 0
4162   Возвращает ret
4165 Записывает в node значение parser->lex_from_node
4167 Если (node == NULL)
4168   Вызывает ralloc_free (parser->lex_from_list)
4169   Записывает в parser->lex_from_list значение NULL
4170   Возвращает NEWLINE
4173 Записывает в *yylval значение node->token->value
4174 Записывает в ret значение node->token->type
4176 Записывает в parser->lex_from_node значение node->next
4178 Возвращает ret
```

<a id="sym-2083338"></a>

## glcpp_parser_lex_from

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 4182 · function

```
void glcpp_parser_lex_from(glcpp_parser_t * parser,token_list_t * list)
```

AST · строки 4182–4206

```
4184 Объявляет — token_node_t *node;
4186 Вызывает check (parser->lex_from_list == NULL)
4189 Записывает в parser->lex_from_list значение _token_list_create (parser)
4191 Цикл — for (node = list->head; node; node = node->next)
4192   Если (node->token->type == SPACE)
4193     Переходит к следующей итерации — continue;
4194   Вызывает _token_list_append (parser->lex_from_list, node->token)
4197 Вызывает ralloc_free (list)
4199 Записывает в parser->lex_from_node значение parser->lex_from_list->head
4202 Если (parser->lex_from_node == NULL)
4203   Вызывает ralloc_free (parser->lex_from_list)
4204   Записывает в parser->lex_from_list значение NULL
```

<a id="sym-2083339"></a>

## _glcpp_parser_skip_stack_push_if

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 4209 · function

```
void _glcpp_parser_skip_stack_push_if(glcpp_parser_t * parser,YYLTYPE * loc,int condition)
```

AST · строки 4209–4232

```
4212 Объявляет — skip_type_t current = SKIP_NO_SKIP;
4213 Объявляет — skip_node_t *node;
4215 Если (parser->skip_stack)
4216   Записывает в current значение parser->skip_stack->type
4218 Записывает в node значение ralloc (parser, skip_node_t)
4219 Записывает в node->loc значение *loc
4221 Если (current == SKIP_NO_SKIP)
4222   Если (condition)
4223     Записывает в node->type значение SKIP_NO_SKIP
4224   Иначе
4225     Записывает в node->type значение SKIP_TO_ELSE
4226 Иначе
4227   Записывает в node->type значение SKIP_TO_ENDIF
4230 Записывает в node->next значение parser->skip_stack
4231 Записывает в parser->skip_stack значение node
```

<a id="sym-2083340"></a>

## _glcpp_parser_skip_stack_change_if

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 4235 · function

```
void _glcpp_parser_skip_stack_change_if(glcpp_parser_t * parser,YYLTYPE * loc,const char * type,int condition)
```

AST · строки 4235–4249

```
4238 Если (parser->skip_stack == NULL)
4239   Вызывает glcpp_error (loc, parser, "%s without #if\n", type)
4240   Завершает вызов без значения
4243 Если (parser->skip_stack->type == SKIP_TO_ELSE)
4244   Если (condition)
4245     Записывает в parser->skip_stack->type значение SKIP_NO_SKIP
4246 Иначе
4247   Записывает в parser->skip_stack->type значение SKIP_TO_ENDIF
```

<a id="sym-2083341"></a>

## _glcpp_parser_skip_stack_pop

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp-parse.inl, строка 4252 · function

```
void _glcpp_parser_skip_stack_pop(glcpp_parser_t * parser,YYLTYPE * loc)
```

AST · строки 4252–4264

```
4254 Объявляет — skip_node_t *node;
4256 Если (parser->skip_stack == NULL)
4257   Вызывает glcpp_error (loc, parser, "#endif without #if\n")
4258   Завершает вызов без значения
4261 Записывает в node значение parser->skip_stack
4262 Записывает в parser->skip_stack значение node->next
4263 Вызывает ralloc_free (node)
```

<a id="sym-2083342"></a>

## glcpp_parser_classify_token

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp.h, строка 132 · prototype

```
token_class_t glcpp_parser_classify_token(glcpp_parser_t * parser,const char * identifier,int * parameter_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083343"></a>

## glcpp_parser_create

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp.h, строка 189 · prototype

```
glcpp_parser_t * glcpp_parser_create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083344"></a>

## glcpp_parser_parse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp.h, строка 192 · prototype

```
int glcpp_parser_parse(glcpp_parser_t * parser)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083320)

<a id="sym-2083345"></a>

## glcpp_parser_destroy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp.h, строка 195 · prototype

```
void glcpp_parser_destroy(glcpp_parser_t * parser)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083321)

<a id="sym-2083346"></a>

## preprocess

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp.h, строка 198 · prototype

```
int preprocess(void * ralloc_ctx,const char ** shader,char ** info_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083347"></a>

## glcpp_error

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp.h, строка 203 · prototype

```
void glcpp_error(YYLTYPE * locp,glcpp_parser_t * parser,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1949](symbols-2084.md#sym-2083295) · [строка 3420](symbols-2084.md#sym-2083315) · [строка 3445](symbols-2084.md#sym-2083317) · [строка 3714](symbols-2084.md#sym-2083326)

<a id="sym-2083348"></a>

## glcpp_warning

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp.h, строка 206 · prototype

```
void glcpp_warning(YYLTYPE * locp,glcpp_parser_t * parser,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2018](symbols-2084.md#sym-2083295)

<a id="sym-2083349"></a>

## glcpp_lex_init_extra

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp.h, строка 211 · prototype

```
int glcpp_lex_init_extra(glcpp_parser_t * parser,yyscan_t * scanner)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3469](symbols-2084.md#sym-2083319)

<a id="sym-2083350"></a>

## glcpp_lex_set_source_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp.h, строка 214 · prototype

```
void glcpp_lex_set_source_string(glcpp_parser_t * parser,const char * shader)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083248)

<a id="sym-2083351"></a>

## glcpp_lex

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp.h, строка 217 · prototype

```
int glcpp_lex(YYSTYPE * lvalp,YYLTYPE * llocp,yyscan_t scanner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083352"></a>

## glcpp_lex_destroy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp.h, строка 220 · prototype

```
int glcpp_lex_destroy(yyscan_t scanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083242)

<a id="sym-2083353"></a>

## yyparse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glcpp.h, строка 225 · prototype

```
int yyparse(glcpp_parser_t * parser)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3499](symbols-2084.md#sym-2083320)

<a id="sym-2083354"></a>

## ir_variable_compare::operator () 

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 48 · prototype

```
bool ir_variable_compare::operator () (const ir_variable * const & lhs,const ir_variable * const & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083355"></a>

## glsl_uniform_block::alloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 62 · function

```
glsl_uniform_block * glsl_uniform_block::alloc(void * mem_ctx,unsigned num)
```

AST · строки 62–68

```
64 Объявляет — size_t block_size = sizeof(glsl_uniform_block)+ (num - 1) * sizeof(ir_variable*);
65 Объявляет — glsl_uniform_block *block = (glsl_uniform_block*)rzalloc_size(mem_ctx, block_size);
66 Записывает в block->num_vars значение num
67 Возвращает block
```

<a id="sym-2083356"></a>

## SCBuffer::AddMember

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 91 · prototype

```
void SCBuffer::AddMember(const struct glsl_type * field_type,ir_variable * var)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083357"></a>

## SCBuffer::CalculateMemberInfo

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 93 · prototype

```
void SCBuffer::CalculateMemberInfo(unsigned & SizeInFloats,unsigned & StartOffset,const struct glsl_type * field_type,unsigned * OutLastRowElement=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083358"></a>

## SCBuffer::Find

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 95 · function

```
TCBufferMembers::iterator SCBuffer::Find(ir_variable * Var)
```

AST · строки 95–106

```
97 Цикл — for (TCBufferMembers::iterator Iter = Members.begin(); Iter != Members.end(); ++Iter)
99   Если (Iter->Var == Var)
101     Возвращает Iter
105 Возвращает Members.end()
```

<a id="sym-2083359"></a>

## SCBuffer::Contains

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 108 · function

```
bool SCBuffer::Contains(ir_variable * Var)
```

AST · строки 108–111

```
110 Возвращает Find(Var) != Members.end()
```

<a id="sym-2083360"></a>

## ConvertArrayTypeToIndex

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 136 · function

```
int ConvertArrayTypeToIndex(EArrayType Type)
```

AST · строки 136–159

```
138 Выбор ветви — switch (Type)
140   Ветка EArrayType_FloatHighp
141     Возвращает EArrayType_Index_FloatHighp
142   Ветка EArrayType_FloatMediump
143     Возвращает EArrayType_Index_FloatMediump
144   Ветка EArrayType_FloatLowp
145     Возвращает EArrayType_Index_FloatLowp
146   Ветка EArrayType_Int
147     Возвращает EArrayType_Index_Int
148   Ветка EArrayType_UInt
149     Возвращает EArrayType_Index_UInt
150   Ветка EArrayType_Sampler
151     Возвращает EArrayType_Index_Sampler
152   Ветка EArrayType_Image
153     Возвращает EArrayType_Index_Image
154   Ветка default
155     Выходит из ближайшего цикла или switch — break;
158 Возвращает EArrayType_Index_FloatHighp
```

<a id="sym-2083361"></a>

## GetArrayCharFromPrecisionType

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 161 · function

```
int GetArrayCharFromPrecisionType(glsl_base_type Type,bool bAssertIfNotFound)
```

AST · строки 161–194

```
163 Выбор ветви — switch (Type)
165   Ветка GLSL_TYPE_FLOAT
166     Возвращает EArrayType_FloatHighp
168   Ветка GLSL_TYPE_HALF
169     Возвращает EArrayType_FloatMediump
171   Ветка GLSL_TYPE_INT
172     Возвращает EArrayType_Int
174   Ветка GLSL_TYPE_UINT
175   Ветка GLSL_TYPE_BOOL
176     Возвращает EArrayType_UInt
178   Ветка GLSL_TYPE_SAMPLER
179     Возвращает EArrayType_Sampler
181   Ветка GLSL_TYPE_IMAGE
182     Возвращает EArrayType_Image
184   Ветка default
185     Выходит из ближайшего цикла или switch — break;
188 Если (bAssertIfNotFound)
193 Возвращает 0
```

<a id="sym-2083362"></a>

## glsl_packed_uniform::glsl_packed_uniform

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 215 · function

```
glsl_packed_uniform::glsl_packed_uniform()
```

AST · строки 215–218

```
215 Инициализирует — : Name("<INVALID>"), offset(0), num_components(0), CB_PackedSampler(""), OffsetIntoCBufferInFloats(0), SizeInFloats(0)
217 Пустое тело функции.
```

<a id="sym-2083363"></a>

## glsl_variable_tag_from_parser_target

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 231 · function

```
const char * glsl_variable_tag_from_parser_target(const _mesa_glsl_parser_targets target)
```

AST · строки 231–243

```
233 Выбор ветви — switch (target)
235   Ветка vertex_shader
235     Возвращает "v"
236   Ветка geometry_shader
236     Возвращает "g"
237   Ветка fragment_shader
237     Возвращает "p"
238   Ветка tessellation_control_shader
238     Возвращает "h"
239   Ветка tessellation_evaluation_shader
239     Возвращает "d"
240   Ветка compute_shader
240     Возвращает "c"
241   Ветка default
241     Возвращает "invalid_parser_target"
```

<a id="sym-2083364"></a>

## glsl_switch_state::glsl_switch_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 261 · function

```
glsl_switch_state::glsl_switch_state()
```

AST · строки 261–270

```
261 Инициализирует — : test_var(nullptr), is_fallthru_var(nullptr), is_break_var(nullptr), switch_nesting_ast(nullptr), labels_ht(nullptr), previous_default(nullptr), is_switch_innermost(false)
269 Пустое тело функции.
```

<a id="sym-2083365"></a>

## _mesa_glsl_parse_state::_mesa_glsl_parse_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 276 · prototype

```
_mesa_glsl_parse_state::_mesa_glsl_parse_state(void * mem_ctx,_mesa_glsl_parser_targets target,struct ILanguageSpec * InBackendLanguage,int glsl_version)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083366"></a>

## _mesa_glsl_parse_state::operator new

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 284 · function

```
void * _mesa_glsl_parse_state::operator new(size_t size,void * ctx)
```

AST · строки 284–290

```
286 Объявляет — void *mem = rzalloc_size(ctx, size);
289 Возвращает mem
```

<a id="sym-2083367"></a>

## _mesa_glsl_parse_state::operator delete

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 294 · function

```
void _mesa_glsl_parse_state::operator delete(void * mem)
```

Передаёт управление ralloc_free с аргументами mem. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает ralloc_free(mem)
```

<a id="sym-2083368"></a>

## _mesa_glsl_parse_state::AddUserStruct

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 299 · prototype

```
bool _mesa_glsl_parse_state::AddUserStruct(const glsl_type * Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083369"></a>

## _mesa_glsl_parse_state::FindCBufferByName

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 389 · prototype

```
SCBuffer * _mesa_glsl_parse_state::FindCBufferByName(bool bFlattenStructure,const char * CBName)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083370"></a>

## _mesa_glsl_parse_state::FindOffsetIntoCBufferInFloats

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 390 · prototype

```
void _mesa_glsl_parse_state::FindOffsetIntoCBufferInFloats(bool bFlattenStructure,const char * CBName,const char * Member,unsigned & OffsetInCBInFloats,unsigned & SizeInFloats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083371"></a>

## _mesa_glsl_parse_state::FindPackedSamplerEntry

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 391 · prototype

```
const glsl_packed_uniform * _mesa_glsl_parse_state::FindPackedSamplerEntry(const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083372"></a>

## _mesa_glsl_error

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 436 · prototype

```
void _mesa_glsl_error(YYLTYPE * locp,_mesa_glsl_parse_state * state,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1193](symbols-2084.md#sym-2083506) · [строка 122](symbols-2084.md#sym-2083582) · [строка 6555](symbols-2084.md#sym-2083599)

<a id="sym-2083373"></a>

## _mesa_glsl_error

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 438 · prototype

```
void _mesa_glsl_error(_mesa_glsl_parse_state * state,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1193](symbols-2084.md#sym-2083506) · [строка 122](symbols-2084.md#sym-2083582) · [строка 6555](symbols-2084.md#sym-2083599)

<a id="sym-2083374"></a>

## _mesa_glsl_warning

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 446 · prototype

```
void _mesa_glsl_warning(const YYLTYPE * locp,_mesa_glsl_parse_state * state,const char * fmt,...)
```

Употребления имени в той же области · [строка 1196](symbols-2084.md#sym-2083506)

Комментарий исходника

```
Emit a warning to the shader log

\sa _mesa_glsl_error
```

<a id="sym-2083375"></a>

## _mesa_glsl_warning

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 449 · prototype

```
void _mesa_glsl_warning(_mesa_glsl_parse_state * state,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1196](symbols-2084.md#sym-2083506)

<a id="sym-2083376"></a>

## _mesa_glsl_lexer_ctor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 452 · prototype

```
void _mesa_glsl_lexer_ctor(struct _mesa_glsl_parse_state * state,const char * string)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083377"></a>

## _mesa_glsl_lexer_dtor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 455 · prototype

```
void _mesa_glsl_lexer_dtor(struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083378"></a>

## _mesa_glsl_lex

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 458 · prototype

```
int _mesa_glsl_lex(union YYSTYPE * yylval,YYLTYPE * yylloc,void * scanner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083379"></a>

## _mesa_glsl_parse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 461 · prototype

```
int _mesa_glsl_parse(struct _mesa_glsl_parse_state *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083380"></a>

## _mesa_hlsl_lexer_ctor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 463 · prototype

```
void _mesa_hlsl_lexer_ctor(struct _mesa_glsl_parse_state * state,const char * string)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083580)

<a id="sym-2083381"></a>

## _mesa_hlsl_lexer_dtor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 466 · prototype

```
void _mesa_hlsl_lexer_dtor(struct _mesa_glsl_parse_state * state)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083581)

<a id="sym-2083382"></a>

## _mesa_hlsl_lex

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 468 · prototype

```
int _mesa_hlsl_lex(union YYSTYPE * yylval,YYLTYPE * yylloc,void * scanner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083383"></a>

## _mesa_hlsl_parse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 471 · prototype

```
int _mesa_hlsl_parse(struct _mesa_glsl_parse_state *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083384"></a>

## _mesa_glsl_shader_target_name

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 476 · prototype

```
const char * _mesa_glsl_shader_target_name(enum _mesa_glsl_parser_targets target)
```

Комментарий исходника

```
Get the textual name of the specified shader target
```

<a id="sym-2083385"></a>

## preprocess

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_parser_extras.h, строка 485 · prototype

```
int preprocess(void * ctx,const char ** shader,char ** info_log)
```

Комментарий исходника

```
These definitions apply to C and C++
```

<a id="sym-2083386"></a>

## glsl_symbol_table::_glsl_symbol_table_destructor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 50 · function

```
void glsl_symbol_table::_glsl_symbol_table_destructor(glsl_symbol_table * table)
```

AST · строки 50–53

```
52 Вызывает table->~glsl_symbol_table()
```

<a id="sym-2083387"></a>

## glsl_symbol_table::operator new

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 58 · function

```
void * glsl_symbol_table::operator new(size_t size,void * ctx)
```

AST · строки 58–68

```
60 Объявляет — void *table;
62 Записывает в table значение ralloc_size(ctx, size)
65 Вызывает ralloc_set_destructor(table, (void (*)(void*)) _glsl_symbol_table_destructor)
67 Возвращает table
```

<a id="sym-2083388"></a>

## glsl_symbol_table::operator delete

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 73 · function

```
void glsl_symbol_table::operator delete(void * table)
```

AST · строки 73–77

```
75 Вызывает ralloc_set_destructor(table, NULL)
76 Вызывает ralloc_free(table)
```

<a id="sym-2083389"></a>

## glsl_symbol_table::glsl_symbol_table

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 79 · prototype

```
glsl_symbol_table::glsl_symbol_table()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083390"></a>

## glsl_symbol_table::~glsl_symbol_table

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 80 · prototype

```
glsl_symbol_table::~glsl_symbol_table()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083391"></a>

## glsl_symbol_table::push_scope

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 84 · prototype

```
void glsl_symbol_table::push_scope()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083392"></a>

## glsl_symbol_table::pop_scope

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 85 · prototype

```
void glsl_symbol_table::pop_scope()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083393"></a>

## glsl_symbol_table::name_declared_this_scope

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 90 · prototype

```
bool glsl_symbol_table::name_declared_this_scope(const char * name)
```

Комментарий исходника

```
Determine whether a name was declared at the current scope
```

<a id="sym-2083394"></a>

## glsl_symbol_table::add_variable

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 100 · prototype

```
bool glsl_symbol_table::add_variable(ir_variable * v)
```

Комментарий исходника

```
@{
```

<a id="sym-2083395"></a>

## glsl_symbol_table::add_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 101 · prototype

```
bool glsl_symbol_table::add_type(const char * name,const glsl_type * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083396"></a>

## glsl_symbol_table::add_function

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 102 · prototype

```
bool glsl_symbol_table::add_function(ir_function * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083397"></a>

## glsl_symbol_table::add_global_function

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 108 · prototype

```
void glsl_symbol_table::add_global_function(ir_function * f)
```

Комментарий исходника

```
Add an function at global scope without checking for scoping conflicts.
```

<a id="sym-2083398"></a>

## glsl_symbol_table::get_variable

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 114 · prototype

```
ir_variable * glsl_symbol_table::get_variable(const char * name)
```

Комментарий исходника

```
@{
```

<a id="sym-2083399"></a>

## glsl_symbol_table::get_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 115 · prototype

```
const glsl_type * glsl_symbol_table::get_type(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083400"></a>

## glsl_symbol_table::get_function

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 116 · prototype

```
ir_function * glsl_symbol_table::get_function(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083401"></a>

## glsl_symbol_table::get_entry

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_symbol_table.h, строка 120 · prototype

```
symbol_table_entry * glsl_symbol_table::get_entry(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083402"></a>

## _mesa_glsl_initialize_types

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 40 · prototype

```
void _mesa_glsl_initialize_types(struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3696](symbols-2084.md#sym-2083599)

<a id="sym-2083403"></a>

## _mesa_glsl_release_types

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 42 · prototype

```
void _mesa_glsl_release_types(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083404"></a>

## glsl_type::SetTransientContext

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 114 · function

```
void glsl_type::SetTransientContext(void * ParseState)
```

Выполняет присваивание mem_ctx из ParseState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в mem_ctx значение ParseState
```

<a id="sym-2083405"></a>

## glsl_type::operator new

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 134 · function

```
void * glsl_type::operator new(size_t size)
```

AST · строки 134–148

```
136 Если (!glsl_type::mem_ctx)
139   Вызывает check(glsl_type::mem_ctx)
142 Объявляет — void *type;
144 Записывает в type значение ralloc_size(glsl_type::mem_ctx, size)
147 Возвращает type
```

<a id="sym-2083406"></a>

## glsl_type::operator delete

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 152 · function

```
void glsl_type::operator delete(void * type)
```

Передаёт управление ralloc_free с аргументами type. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает ralloc_free(type)
```

<a id="sym-2083407"></a>

## glsl_type::get_base_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 249 · prototype

```
const glsl_type * glsl_type::get_base_type() const
```

Комментарий исходника

```
For numeric and boolean derived types returns the basic scalar type

If the type is a numeric or boolean scalar, vector, or matrix type,
this function gets the scalar type of the individual components.  For
all other types, including arrays of numeric or boolean types, the
error type is returned.
```

<a id="sym-2083408"></a>

## glsl_type::get_scalar_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 260 · prototype

```
const glsl_type * glsl_type::get_scalar_type() const
```

Комментарий исходника

```
Get the basic scalar type which this type aggregates.

If the type is a numeric or boolean scalar, vector, or matrix, or an
array of any of those, this function gets the scalar type of the
individual components.  For structs and arrays of structs, this function
returns the struct type.  For samplers and arrays of samplers, this
function returns the sampler type.
```

<a id="sym-2083409"></a>

## glsl_type::element_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 269 · function

```
const glsl_type * glsl_type::element_type() const
```

AST · строки 269–272

```
271 Возвращает is_array() ? fields.array : NULL
```

<a id="sym-2083410"></a>

## glsl_type::get_instance

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 277 · prototype

```
const glsl_type * glsl_type::get_instance(unsigned base_type,unsigned rows,unsigned columns)
```

Комментарий исходника

```
Get the instance of a built-in scalar, vector, or matrix type
```

<a id="sym-2083411"></a>

## glsl_type::get_templated_instance

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 283 · prototype

```
const glsl_type * glsl_type::get_templated_instance(const glsl_type * base,const char * name,int num_samples,int patch_size)
```

Комментарий исходника

```
Get the instance of a sampler, image, or outputstream type.
```

<a id="sym-2083412"></a>

## glsl_type::GetByteAddressBufferInstance

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 286 · prototype

```
const glsl_type * glsl_type::GetByteAddressBufferInstance(const char * TypeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083413"></a>

## glsl_type::GetStructuredBufferInstance

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 287 · prototype

```
const glsl_type * glsl_type::GetStructuredBufferInstance(const char * TypeName,const glsl_type * InnerType)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083414"></a>

## glsl_type::get_array_instance

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 292 · prototype

```
const glsl_type * glsl_type::get_array_instance(const glsl_type * base,unsigned elements)
```

Комментарий исходника

```
Get the instance of an array type
```

<a id="sym-2083415"></a>

## glsl_type::get_record_instance

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 298 · prototype

```
const glsl_type * glsl_type::get_record_instance(const glsl_struct_field * fields,unsigned num_fields,const char * name)
```

Комментарий исходника

```
Get the instance of a record type
```

<a id="sym-2083416"></a>

## glsl_type::components

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 305 · function

```
unsigned glsl_type::components() const
```

AST · строки 305–308

```
307 Возвращает vector_elements * matrix_columns
```

<a id="sym-2083417"></a>

## glsl_type::component_slots

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 316 · prototype

```
unsigned glsl_type::component_slots() const
```

Комментарий исходника

```
Calculate the number of components slots required to hold this type

This is used to determine how many uniform or varying locations a type
might occupy.
```

<a id="sym-2083418"></a>

## glsl_type::can_implicitly_convert_to

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 352 · prototype

```
bool glsl_type::can_implicitly_convert_to(const glsl_type * desired) const
```

Комментарий исходника

```
\brief Can this type be implicitly converted to another?

\return True if the types are identical or if this type can be converted
        to \c desired according to Section 4.1.10 of the GLSL spec.

\verbatim
From page 25 (31 of the pdf) of the GLSL 1.50 spec, Section 4.1.10
Implicit Conversions:

    In some situations, an expression and its type will be implicitly
    converted to a different type. The following table shows all allowed
    implicit conversions:

    Type of expression | Can be implicitly converted to
    --------------------------------------------------
    int                  float
    uint

    ivec2                vec2
    uvec2

    ivec3                vec3
    uvec3

    ivec4                vec4
    uvec4

    There are no implicit array or structure conversions. For example,
    an array of int cannot be implicitly converted to an array of float.
    There are no implicit conversions between signed and unsigned
    integers.
\endverbatim
```

<a id="sym-2083419"></a>

## glsl_type::is_scalar

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 357 · function

```
bool glsl_type::is_scalar() const
```

AST · строки 357–362

```
359 Возвращает (vector_elements == 1) && (base_type >= GLSL_TYPE_UINT) && (base_type <= GLSL_TYPE_BOOL)
```

<a id="sym-2083420"></a>

## glsl_type::is_vector

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 367 · function

```
bool glsl_type::is_vector() const
```

AST · строки 367–373

```
369 Возвращает (vector_elements > 1) && (matrix_columns == 1) && (base_type >= GLSL_TYPE_UINT) && (base_type <= GLSL_TYPE_BOOL)
```

<a id="sym-2083421"></a>

## glsl_type::is_matrix

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 378 · function

```
bool glsl_type::is_matrix() const
```

AST · строки 378–382

```
381 Возвращает (matrix_columns > 1) && is_float()
```

<a id="sym-2083422"></a>

## glsl_type::is_numeric

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 387 · function

```
bool glsl_type::is_numeric() const
```

AST · строки 387–390

```
389 Возвращает (base_type >= GLSL_TYPE_UINT) && (base_type <= GLSL_TYPE_FLOAT)
```

<a id="sym-2083423"></a>

## glsl_type::is_integer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 395 · function

```
bool glsl_type::is_integer() const
```

AST · строки 395–398

```
397 Возвращает (base_type == GLSL_TYPE_UINT) || (base_type == GLSL_TYPE_INT)
```

<a id="sym-2083424"></a>

## glsl_type::is_float

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 403 · function

```
bool glsl_type::is_float() const
```

AST · строки 403–406

```
405 Возвращает base_type == GLSL_TYPE_FLOAT || base_type == GLSL_TYPE_HALF
```

<a id="sym-2083425"></a>

## glsl_type::is_boolean

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 411 · function

```
bool glsl_type::is_boolean() const
```

Результат определяет оператор == для левого операнда base_type и правого операнда GLSL_TYPE_BOOL.

AST · строки 411–414

```
413 Возвращает base_type == GLSL_TYPE_BOOL
```

<a id="sym-2083426"></a>

## glsl_type::is_sampler

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 419 · function

```
bool glsl_type::is_sampler() const
```

Результат определяет оператор == для левого операнда base_type и правого операнда GLSL_TYPE_SAMPLER.

AST · строки 419–422

```
421 Возвращает base_type == GLSL_TYPE_SAMPLER
```

<a id="sym-2083427"></a>

## glsl_type::IsSamplerState

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 427 · function

```
bool glsl_type::IsSamplerState() const
```

Результат определяет оператор == для левого операнда base_type и правого операнда GLSL_TYPE_SAMPLER_STATE.

AST · строки 427–430

```
429 Возвращает base_type == GLSL_TYPE_SAMPLER_STATE
```

<a id="sym-2083428"></a>

## glsl_type::is_outputstream

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 435 · function

```
bool glsl_type::is_outputstream() const
```

Результат определяет оператор == для левого операнда base_type и правого операнда GLSL_TYPE_OUTPUTSTREAM.

AST · строки 435–438

```
437 Возвращает base_type == GLSL_TYPE_OUTPUTSTREAM
```

<a id="sym-2083429"></a>

## glsl_type::is_image

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 443 · function

```
bool glsl_type::is_image() const
```

Результат определяет оператор == для левого операнда base_type и правого операнда GLSL_TYPE_IMAGE.

AST · строки 443–446

```
445 Возвращает base_type == GLSL_TYPE_IMAGE
```

<a id="sym-2083430"></a>

## glsl_type::is_inputpatch

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 452 · function

```
bool glsl_type::is_inputpatch() const
```

Результат определяет оператор == для левого операнда base_type и правого операнда GLSL_TYPE_INPUTPATCH.

AST · строки 452–455

```
454 Возвращает base_type == GLSL_TYPE_INPUTPATCH
```

<a id="sym-2083431"></a>

## glsl_type::is_outputpatch

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 462 · function

```
bool glsl_type::is_outputpatch() const
```

Результат определяет оператор == для левого операнда base_type и правого операнда GLSL_TYPE_OUTPUTPATCH.

AST · строки 462–465

```
464 Возвращает base_type == GLSL_TYPE_OUTPUTPATCH
```

<a id="sym-2083432"></a>

## glsl_type::is_patch

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 467 · function

```
bool glsl_type::is_patch() const
```

AST · строки 467–470

```
469 Возвращает is_inputpatch() || is_outputpatch()
```

<a id="sym-2083433"></a>

## glsl_type::contains_sampler

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 475 · prototype

```
bool glsl_type::contains_sampler() const
```

Комментарий исходника

```
Query whether or not type is a sampler, or for struct and array
types, contains a sampler.
```

<a id="sym-2083434"></a>

## glsl_type::get_shadow_sampler_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 480 · prototype

```
const glsl_type * glsl_type::get_shadow_sampler_type() const
```

Комментарий исходника

```
If this is a sampler state type, returns an equivalent type for shadow comparisons.
```

<a id="sym-2083435"></a>

## glsl_type::is_array

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 485 · function

```
bool glsl_type::is_array() const
```

Результат определяет оператор == для левого операнда base_type и правого операнда GLSL_TYPE_ARRAY.

AST · строки 485–488

```
487 Возвращает base_type == GLSL_TYPE_ARRAY
```

<a id="sym-2083436"></a>

## glsl_type::is_record

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 493 · function

```
bool glsl_type::is_record() const
```

Результат определяет оператор == для левого операнда base_type и правого операнда GLSL_TYPE_STRUCT.

AST · строки 493–496

```
495 Возвращает base_type == GLSL_TYPE_STRUCT
```

<a id="sym-2083437"></a>

## glsl_type::is_void

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 501 · function

```
bool glsl_type::is_void() const
```

Результат определяет оператор == для левого операнда base_type и правого операнда GLSL_TYPE_VOID.

AST · строки 501–504

```
503 Возвращает base_type == GLSL_TYPE_VOID
```

<a id="sym-2083438"></a>

## glsl_type::is_error

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 509 · function

```
bool glsl_type::is_error() const
```

Результат определяет оператор == для левого операнда base_type и правого операнда GLSL_TYPE_ERROR.

AST · строки 509–512

```
511 Возвращает base_type == GLSL_TYPE_ERROR
```

<a id="sym-2083439"></a>

## glsl_type::row_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 521 · function

```
const glsl_type * glsl_type::row_type() const
```

AST · строки 521–526

```
523 Возвращает is_matrix() ? get_instance(base_type, matrix_columns, 1) : error_type
```

<a id="sym-2083440"></a>

## glsl_type::column_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 535 · function

```
const glsl_type * glsl_type::column_type() const
```

AST · строки 535–540

```
537 Возвращает is_matrix() ? get_instance(base_type, vector_elements, 1) : error_type
```

<a id="sym-2083441"></a>

## glsl_type::field_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 550 · prototype

```
const glsl_type * glsl_type::field_type(const char * name) const
```

Комментарий исходника

```
Get the type of a structure field

\return
Pointer to the type of the named field.  If the type is not a structure
or the named field does not exist, \c glsl_type::error_type is returned.
```

<a id="sym-2083442"></a>

## glsl_type::field_index

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 556 · prototype

```
int glsl_type::field_index(const char * name) const
```

Комментарий исходника

```
Get the location of a filed within a record type
```

<a id="sym-2083443"></a>

## glsl_type::array_size

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 567 · function

```
int glsl_type::array_size() const
```

AST · строки 567–570

```
569 Возвращает is_array() ? length : -1
```

<a id="sym-2083444"></a>

## glsl_type::patch_size

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 572 · function

```
int glsl_type::patch_size() const
```

AST · строки 572–575

```
574 Возвращает is_patch() ? patch_length : -1
```

<a id="sym-2083445"></a>

## glsl_type::add_structure_member

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 584 · prototype

```
void glsl_type::add_structure_member(const glsl_struct_field * field)
```

Комментарий исходника

```
Add structure member, in place

This should probably also fix record_types hash, but since I can only add the member late on,
I don't want to mess with glsl_type* pointers to type which could become invalid if I did this.
Use with understanding that get_record_instance() will get this one when asked for unchanged one.
```

<a id="sym-2083446"></a>

## glsl_type::replace_structure_member

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 593 · prototype

```
void glsl_type::replace_structure_member(int memberIndex,const glsl_struct_field * new_field)
```

Комментарий исходника

```
Replace structure member, in place

This should probably also fix record_types hash, but since I can only replace the member late on,
I don't want to mess with glsl_type* pointers to type which could become invalid if I did this.
Use with understanding that get_record_instance() will get this one when asked for unchanged one.
```

<a id="sym-2083447"></a>

## glsl_type::init_ralloc_type_ctx

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 606 · prototype

```
void glsl_type::init_ralloc_type_ctx(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083448"></a>

## glsl_type::glsl_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 609 · prototype

```
glsl_type::glsl_type(glsl_base_type base_type,unsigned vector_elements,unsigned matrix_columns,const char * name,const char * InHlslName)
```

Комментарий исходника

```
Constructor for vector and matrix types
```

<a id="sym-2083449"></a>

## glsl_type::glsl_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 614 · prototype

```
glsl_type::glsl_type(enum glsl_sampler_dim dim,bool shadow,bool array,bool multisample,int samples,bool is_sampler_buffer,const struct glsl_type * type,const char * name,const char * InHlslName)
```

Комментарий исходника

```
Constructor for sampler types
```

<a id="sym-2083450"></a>

## glsl_type::glsl_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 620 · prototype

```
glsl_type::glsl_type(enum glsl_outputstream_type output_stream_type,const struct glsl_type * type,const char * name)
```

Комментарий исходника

```
Constructor for outputstream types
```

<a id="sym-2083451"></a>

## glsl_type::glsl_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 625 · prototype

```
glsl_type::glsl_type(enum glsl_base_type patch_type,unsigned patch_size,const struct glsl_type * type,const char * name)
```

Комментарий исходника

```
Constructor for input and output patch types
```

<a id="sym-2083452"></a>

## glsl_type::glsl_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 631 · prototype

```
glsl_type::glsl_type(enum glsl_sampler_dim dim,bool array,bool is_sampler_buffer,bool is_shader_storage_buffer,const struct glsl_type * type,const char * name,const char * InHlslName)
```

Комментарий исходника

```
Constructor for image types
```

<a id="sym-2083453"></a>

## glsl_type::glsl_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 636 · prototype

```
glsl_type::glsl_type(const glsl_struct_field * fields,unsigned num_fields,const char * name)
```

Комментарий исходника

```
Constructor for record types
```

<a id="sym-2083454"></a>

## glsl_type::glsl_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 640 · prototype

```
glsl_type::glsl_type(const glsl_type * array,unsigned length)
```

Комментарий исходника

```
Constructor for array types
```

<a id="sym-2083455"></a>

## glsl_type::record_key_compare

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 665 · prototype

```
int glsl_type::record_key_compare(const void * a,const void * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083456"></a>

## glsl_type::record_key_hash

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 666 · prototype

```
unsigned glsl_type::record_key_hash(const void * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083457"></a>

## glsl_type::generate_100ES_types

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 696 · prototype

```
void glsl_type::generate_100ES_types(glsl_symbol_table *)
```

Комментарий исходника

```
@{
```

<a id="sym-2083458"></a>

## glsl_type::generate_110_types

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 697 · prototype

```
void glsl_type::generate_110_types(glsl_symbol_table *,bool add_deprecated)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083459"></a>

## glsl_type::generate_120_types

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 698 · prototype

```
void glsl_type::generate_120_types(glsl_symbol_table *,bool add_deprecated)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083460"></a>

## glsl_type::generate_130_types

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 699 · prototype

```
void glsl_type::generate_130_types(glsl_symbol_table *,bool add_deprecated)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083461"></a>

## glsl_type::generate_140_types

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 700 · prototype

```
void glsl_type::generate_140_types(glsl_symbol_table *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083462"></a>

## glsl_struct_field::glsl_struct_field

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 726 · function

```
glsl_struct_field::glsl_struct_field(const struct glsl_type * InType=NULL,const char * InName=NULL)
```

AST · строки 726–735

```
726 Инициализирует — : type(InType), name(InName)
730 Записывает в semantic значение NULL
731 Записывает в centroid значение 0
732 Записывает в interpolation значение 0
733 Записывает в geometryinput значение 0
734 Записывает в patchconstant значение 0
```

<a id="sym-2083463"></a>

## SSourceLocation::SSourceLocation

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 744 · function

```
SSourceLocation::SSourceLocation()
```

AST · строки 744–744

```
744 Инициализирует — : SourceFile("<unknown>"), Line(0), Column(0)
744 Пустое тело функции.
```

<a id="sym-2083464"></a>

## glsl_tessellation_info::glsl_tessellation_info

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/glsl_types.h, строка 749 · function

```
glsl_tessellation_info::glsl_tessellation_info()
```

AST · строки 749–757

```
750 Инициализирует — : domain(GLSL_DOMAIN_NONE) , outputtopology(GLSL_OUTPUTTOPOLOGY_NONE) , partitioning(GLSL_PARTITIONING_NONE) , maxtessfactor(0) , outputcontrolpoints(0) , patchconstantfunc(0)
756 Пустое тело функции.
```

<a id="sym-2083465"></a>

## hash_table_ctor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 70 · prototype

```
struct:hash_table * hash_table_ctor(unsigned num_buckets,hash_func_t hash,hash_compare_func_t compare)
```

Комментарий исходника

```
Hash table constructor

Creates a hash table with the specified number of buckets.  The supplied
\c hash and \c compare routines are used when adding elements to the table
and when searching for elements in the table.

\param num_buckets  Number of buckets (bins) in the hash table.
\param hash         Function used to compute hash value of input keys.
\param compare      Function used to compare keys.
```

<a id="sym-2083466"></a>

## hash_table_dtor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 80 · prototype

```
void hash_table_dtor(struct hash_table * ht)
```

Комментарий исходника

```
Release all memory associated with a hash table

\warning
This function cannot release memory occupied either by keys or data.
```

<a id="sym-2083467"></a>

## hash_table_dtor_FreeData

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 83 · prototype

```
void hash_table_dtor_FreeData(struct hash_table * ht)
```

Комментарий исходника

```
Same as above but calls free() on the data on each node
```

<a id="sym-2083468"></a>

## hash_table_clear

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 91 · prototype

```
void hash_table_clear(struct hash_table * ht)
```

Комментарий исходника

```
Flush all entries from a hash table

\param ht  Table to be cleared of its entries.
```

<a id="sym-2083469"></a>

## hash_table_find

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 105 · prototype

```
void * hash_table_find(struct hash_table * ht,const void * key)
```

Комментарий исходника

```
Search a hash table for a specific element

\param ht   Table to be searched
\param key  Key of the desired element

\return
The \c data value supplied to \c hash_table_insert when the element with
the matching key was added.  If no matching key exists in the table,
\c NULL is returned.
```

<a id="sym-2083470"></a>

## hash_table_insert

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 122 · prototype

```
void hash_table_insert(struct hash_table * ht,void * data,const void * key)
```

Комментарий исходника

```
Add an element to a hash table

\warning
If \c key is already in the hash table, it will be added again.  Future
calls to \c hash_table_find and \c hash_table_remove will return or remove,
repsectively, the most recently added instance of \c key.

\warning
The value passed by \c key is kept in the hash table and is used by later
calls to \c hash_table_find.

\sa hash_table_replace
```

<a id="sym-2083471"></a>

## hash_table_replace

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 135 · prototype

```
void hash_table_replace(struct hash_table * ht,void * data,const void * key)
```

Комментарий исходника

```
Add an element to a hash table with replacement

\warning
If \c key is already in the hash table, \c data will \b replace the most
recently inserted \c data (see the warning in \c hash_table_insert) for
that key.

\sa hash_table_insert
```

<a id="sym-2083472"></a>

## hash_table_remove

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 141 · prototype

```
void hash_table_remove(struct hash_table * ht,const void * key)
```

Комментарий исходника

```
Remove a specific element from a hash table.
```

<a id="sym-2083473"></a>

## hash_table_string_hash

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 154 · prototype

```
unsigned hash_table_string_hash(const void * key)
```

Комментарий исходника

```
Compute hash value of a string

Computes the hash value of a string using the DJB2 algorithm developed by
Professor Daniel J. Bernstein.  It was published on comp.lang.c once upon
a time.  I was unable to find the original posting in the archives.

\param key  Pointer to a NUL terminated string to be hashed.

\sa hash_table_string_compare
```

<a id="sym-2083474"></a>

## hash_table_pointer_hash

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 179 · prototype

```
unsigned hash_table_pointer_hash(const void * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083475"></a>

## hash_table_pointer_compare

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 188 · prototype

```
int hash_table_pointer_compare(const void * key1,const void * key2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083476"></a>

## hash_table_call_foreach

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 191 · prototype

```
void hash_table_call_foreach(struct hash_table * ht,void (* callback)(const void * key,void * data,void * closure),void * closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083477"></a>

## string_to_uint_map_ctor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 198 · prototype

```
struct:string_to_uint_map * string_to_uint_map_ctor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083478"></a>

## string_to_uint_map_dtor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 201 · prototype

```
void string_to_uint_map_dtor(struct string_to_uint_map *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083479"></a>

## string_to_uint_map::string_to_uint_map

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 213 · function

```
string_to_uint_map::string_to_uint_map()
```

AST · строки 213–217

```
215 Записывает в this->ht значение hash_table_ctor(0, hash_table_string_hash, hash_table_string_compare)
```

<a id="sym-2083480"></a>

## string_to_uint_map::~string_to_uint_map

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 219 · function

```
string_to_uint_map::~string_to_uint_map()
```

AST · строки 219–223

```
221 Вызывает hash_table_call_foreach(this->ht, delete_key, NULL)
222 Вызывает hash_table_dtor(this->ht)
```

<a id="sym-2083481"></a>

## string_to_uint_map::clear

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 228 · function

```
void string_to_uint_map::clear()
```

Передаёт управление hash_table_clear с аргументами this->ht. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает hash_table_clear(this->ht)
```

<a id="sym-2083482"></a>

## string_to_uint_map::get

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 243 · function

```
bool string_to_uint_map::get(unsigned & value,const char * key)
```

AST · строки 243–253

```
245 Объявляет — const intptr_t v = (intptr_t) hash_table_find(this->ht, (const void *) key);
248 Если (v == 0)
249   Возвращает false
251 Записывает в value значение (unsigned)(v - 1)
252 Возвращает true
```

<a id="sym-2083483"></a>

## string_to_uint_map::put

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 255 · prototype

```
void string_to_uint_map::put(unsigned value,const char * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083484"></a>

## string_to_uint_map::delete_key

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hash_table.h, строка 258 · function

```
void string_to_uint_map::delete_key(const void * key,void * data,void * closure)
```

AST · строки 258–264

```
260 Операция — (void)data
261 Операция — (void)closure
263 Вызывает free((char *)key)
```

<a id="sym-2083485"></a>

## _mesa_hlsl_restart

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 280 · prototype

```
void _mesa_hlsl_restart(FILE * input_file,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083538)

<a id="sym-2083486"></a>

## _mesa_hlsl__switch_to_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 281 · prototype

```
void _mesa_hlsl__switch_to_buffer(YY_BUFFER_STATE new_buffer,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083539)

<a id="sym-2083487"></a>

## _mesa_hlsl__create_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 282 · prototype

```
YY_BUFFER_STATE _mesa_hlsl__create_buffer(FILE * file,int size,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083541)

<a id="sym-2083488"></a>

## _mesa_hlsl__delete_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 283 · prototype

```
void _mesa_hlsl__delete_buffer(YY_BUFFER_STATE b,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083542)

<a id="sym-2083489"></a>

## _mesa_hlsl__flush_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 284 · prototype

```
void _mesa_hlsl__flush_buffer(YY_BUFFER_STATE b,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083544)

<a id="sym-2083490"></a>

## _mesa_hlsl_push_buffer_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 285 · prototype

```
void _mesa_hlsl_push_buffer_state(YY_BUFFER_STATE new_buffer,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083545)

<a id="sym-2083491"></a>

## _mesa_hlsl_pop_buffer_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 286 · prototype

```
void _mesa_hlsl_pop_buffer_state(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083546)

<a id="sym-2083492"></a>

## _mesa_hlsl_ensure_buffer_stack

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 288 · prototype

```
void _mesa_hlsl_ensure_buffer_stack(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083547)

<a id="sym-2083493"></a>

## _mesa_hlsl__load_buffer_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 289 · prototype

```
void _mesa_hlsl__load_buffer_state(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083540)

<a id="sym-2083494"></a>

## _mesa_hlsl__init_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 290 · prototype

```
void _mesa_hlsl__init_buffer(YY_BUFFER_STATE b,FILE * file,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083543)

<a id="sym-2083495"></a>

## _mesa_hlsl__scan_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 294 · prototype

```
YY_BUFFER_STATE _mesa_hlsl__scan_buffer(char * base,yy_size_t size,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083548)

<a id="sym-2083496"></a>

## _mesa_hlsl__scan_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 295 · prototype

```
YY_BUFFER_STATE _mesa_hlsl__scan_string(yyconst char * yy_str,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083549)

<a id="sym-2083497"></a>

## _mesa_hlsl__scan_bytes

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 296 · prototype

```
YY_BUFFER_STATE _mesa_hlsl__scan_bytes(yyconst char * bytes,int len,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083550)

<a id="sym-2083498"></a>

## _mesa_hlsl_alloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 298 · prototype

```
void * _mesa_hlsl_alloc(yy_size_t,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083576)

<a id="sym-2083499"></a>

## _mesa_hlsl_realloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 299 · prototype

```
void * _mesa_hlsl_realloc(void *,yy_size_t,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083577)

<a id="sym-2083500"></a>

## _mesa_hlsl_free

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 300 · prototype

```
void _mesa_hlsl_free(void *,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083578)

<a id="sym-2083501"></a>

## yy_get_previous_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 337 · prototype

```
yy_state_type yy_get_previous_state(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083535)

<a id="sym-2083502"></a>

## yy_try_NUL_trans

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 338 · prototype

```
yy_state_type yy_try_NUL_trans(yy_state_type current_state,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083536)

<a id="sym-2083503"></a>

## yy_get_next_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 339 · prototype

```
int yy_get_next_buffer(yyscan_t yyscanner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083504"></a>

## yy_fatal_error

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 340 · prototype

```
void yy_fatal_error(yyconst char msg[],yyscan_t yyscanner)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2318](symbols-2084.md#sym-2083229) · [строка 2333](symbols-2084.md#sym-2083230) · [строка 3699](symbols-2084.md#sym-2083560) · [строка 3714](symbols-2084.md#sym-2083561)

<a id="sym-2083505"></a>

## classify_identifier

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1117 · prototype

```
int classify_identifier(struct _mesa_glsl_parse_state *,const char *)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083579)

<a id="sym-2083506"></a>

## literal_integer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1171 · function

```
int literal_integer(char * text,int len,struct _mesa_glsl_parse_state * state,YYSTYPE * lval,YYLTYPE * lloc,int base)
```

AST · строки 1171–1209

```
1174 Объявляет — bool is_uint = (text[len - 1] == 'u' || text[len - 1] == 'U');
1176 Объявляет — const char *digits = text;
1179 Если (base == 16)
1180   Обновляет digits операцией += с 2
1182 Ветка препроцессора — #ifdef _MSC_VER
1183   Объявляет — unsigned __int64 value = _strtoui64(digits, NULL, base);
1184   Ветка препроцессора — #else
1185     Объявляет — unsigned long long value = strtoull(digits, NULL, base);
1188 Записывает в lval->n значение (int)value
1190 Если (value > UINT_MAX)
1192   Если (state->language_version >= 130)
1193     Вызывает _mesa_glsl_error(lloc, state, "Literal value '%s' out of range", text)
1195   Иначе
1196     Вызывает _mesa_glsl_warning(lloc, state, "Literal value '%s' out of range", text)
1199 Иначе
1199   Если (base == 10 && !is_uint && (unsigned)value > (unsigned)INT_MAX + 1)
1204     Вызывает _mesa_glsl_warning(lloc, state, "Signed literal value '%s' is interpreted as %d", text, lval->n)
1208 Возвращает is_uint ? UINTCONSTANT : INTCONSTANT
```

<a id="sym-2083507"></a>

## yy_init_globals

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1261 · prototype

```
int yy_init_globals(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083572)

<a id="sym-2083508"></a>

## _mesa_hlsl_lex_init

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1269 · prototype

```
int _mesa_hlsl_lex_init(yyscan_t * scanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083570)

<a id="sym-2083509"></a>

## _mesa_hlsl_lex_init_extra

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1271 · prototype

```
int _mesa_hlsl_lex_init_extra(YY_EXTRA_TYPE user_defined,yyscan_t * scanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083571)

<a id="sym-2083510"></a>

## _mesa_hlsl_lex_destroy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1276 · prototype

```
int _mesa_hlsl_lex_destroy(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083573)

<a id="sym-2083511"></a>

## _mesa_hlsl_get_debug

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1278 · prototype

```
int _mesa_hlsl_get_debug(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083564)

<a id="sym-2083512"></a>

## _mesa_hlsl_set_debug

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1280 · prototype

```
void _mesa_hlsl_set_debug(int debug_flag,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083565)

<a id="sym-2083513"></a>

## _mesa_hlsl_get_extra

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1282 · prototype

```
YY_EXTRA_TYPE _mesa_hlsl_get_extra(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083552)

<a id="sym-2083514"></a>

## _mesa_hlsl_set_extra

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1284 · prototype

```
void _mesa_hlsl_set_extra(YY_EXTRA_TYPE user_defined,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083559)

<a id="sym-2083515"></a>

## _mesa_hlsl_get_in

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1286 · prototype

```
FILE * _mesa_hlsl_get_in(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083555)

<a id="sym-2083516"></a>

## _mesa_hlsl_set_in

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1288 · prototype

```
void _mesa_hlsl_set_in(FILE * in_str,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083562)

<a id="sym-2083517"></a>

## _mesa_hlsl_get_out

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1290 · prototype

```
FILE * _mesa_hlsl_get_out(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083556)

<a id="sym-2083518"></a>

## _mesa_hlsl_set_out

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1292 · prototype

```
void _mesa_hlsl_set_out(FILE * out_str,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083563)

<a id="sym-2083519"></a>

## _mesa_hlsl_get_leng

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1294 · prototype

```
int _mesa_hlsl_get_leng(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083557)

<a id="sym-2083520"></a>

## _mesa_hlsl_get_text

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1296 · prototype

```
char * _mesa_hlsl_get_text(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083558)

<a id="sym-2083521"></a>

## _mesa_hlsl_get_lineno

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1298 · prototype

```
int _mesa_hlsl_get_lineno(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083553)

<a id="sym-2083522"></a>

## _mesa_hlsl_set_lineno

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1300 · prototype

```
void _mesa_hlsl_set_lineno(int line_number,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083560)

<a id="sym-2083523"></a>

## _mesa_hlsl_get_lval

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1302 · prototype

```
YYSTYPE * _mesa_hlsl_get_lval(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083566)

<a id="sym-2083524"></a>

## _mesa_hlsl_set_lval

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1304 · prototype

```
void _mesa_hlsl_set_lval(YYSTYPE * yylval_param,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083567)

<a id="sym-2083525"></a>

## _mesa_hlsl_get_lloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1306 · prototype

```
YYLTYPE * _mesa_hlsl_get_lloc(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083568)

<a id="sym-2083526"></a>

## _mesa_hlsl_set_lloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1308 · prototype

```
void _mesa_hlsl_set_lloc(YYLTYPE * yylloc_param,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083569)

<a id="sym-2083527"></a>

## _mesa_hlsl_wrap

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1316 · prototype

```
int _mesa_hlsl_wrap(yyscan_t yyscanner)
```

[Одноимённые определения макроса](macros.md#macro-2260)

<a id="sym-2083528"></a>

## _mesa_hlsl_wrap

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1318 · prototype

```
int _mesa_hlsl_wrap(yyscan_t yyscanner)
```

[Одноимённые определения макроса](macros.md#macro-2260)

<a id="sym-2083529"></a>

## yy_flex_strncpy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1323 · prototype

```
void yy_flex_strncpy(char *,yyconst char *,int,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083574)

<a id="sym-2083530"></a>

## yy_flex_strlen

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1327 · prototype

```
int yy_flex_strlen(yyconst char *,yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083575)

<a id="sym-2083531"></a>

## yyinput

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1333 · prototype

```
int yyinput(yyscan_t yyscanner)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083537)

<a id="sym-2083532"></a>

## input

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1335 · prototype

```
int input(yyscan_t yyscanner)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1778](symbols-2084.md#sym-2083203) · [строка 3199](symbols-2084.md#sym-2083537)

<a id="sym-2083533"></a>

## _mesa_hlsl_lex

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 1415 · prototype

```
int _mesa_hlsl_lex(YYSTYPE * yylval_param,YYLTYPE * yylloc_param,yyscan_t yyscanner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083534"></a>

## _mesa_hlsl_restart

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3052 · prototype

```
_mesa_hlsl_restart(yyin,yyscanner)
```

Вхождение вызова · строки 3052–3052

```
3052 В теле другой функции вызывается _mesa_hlsl_restart(yyin ,yyscanner). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2083535"></a>

## yy_get_previous_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3085 · function

```
yy_state_type yy_get_previous_state(yyscan_t yyscanner)
```

AST · строки 3085–3112

```
3087 Объявляет — register yy_state_type yy_current_state;
3088 Объявляет — register char *yy_cp;
3089 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3091 Записывает в yy_current_state значение yyg->yy_start
3092 Обновляет yy_current_state операцией += с YY_AT_BOL()
3094 Цикл — for ( yy_cp = yyg->yytext_ptr + YY_MORE_ADJ; yy_cp < yyg->yy_c_buf_p; ++yy_cp )
3096   Объявляет — register YY_CHAR yy_c = (*yy_cp ? yy_ec[YY_SC_TO_UI(*yy_cp)] : 1);
3097   Если ( yy_accept[yy_current_state] )
3099     Записывает в yyg->yy_last_accepting_state значение yy_current_state
3100     Записывает в yyg->yy_last_accepting_cpos значение yy_cp
3102   Цикл с условием — while ( yy_chk[yy_base[yy_current_state] + yy_c] != yy_current_state )
3104     Записывает в yy_current_state значение (int) yy_def[yy_current_state]
3105     Если ( yy_current_state >= 995 )
3106       Записывает в yy_c значение yy_meta[(unsigned int) yy_c]
3108   Записывает в yy_current_state значение yy_nxt[yy_base[yy_current_state] + (unsigned int) yy_c]
3111 Возвращает yy_current_state
```

<a id="sym-2083536"></a>

## yy_try_NUL_trans

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3119 · function

```
yy_state_type yy_try_NUL_trans(yy_state_type yy_current_state,yyscan_t yyscanner)
```

AST · строки 3119–3141

```
3121 Объявляет — register int yy_is_jam;
3122 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3123 Объявляет — register char *yy_cp = yyg->yy_c_buf_p;
3125 Объявляет — register YY_CHAR yy_c = 1;
3126 Если ( yy_accept[yy_current_state] )
3128   Записывает в yyg->yy_last_accepting_state значение yy_current_state
3129   Записывает в yyg->yy_last_accepting_cpos значение yy_cp
3131 Цикл с условием — while ( yy_chk[yy_base[yy_current_state] + yy_c] != yy_current_state )
3133   Записывает в yy_current_state значение (int) yy_def[yy_current_state]
3134   Если ( yy_current_state >= 995 )
3135     Записывает в yy_c значение yy_meta[(unsigned int) yy_c]
3137 Записывает в yy_current_state значение yy_nxt[yy_base[yy_current_state] + (unsigned int) yy_c]
3138 Записывает в yy_is_jam значение (yy_current_state == 994)
3140 Возвращает yy_is_jam ? 0 : yy_current_state
```

<a id="sym-2083537"></a>

## yyinput

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3145 · function

```
int yyinput(yyscan_t yyscanner)
```

AST · строки 3145–3217

```
3151 Объявляет — int c;
3152 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3154 Записывает в *yyg->yy_c_buf_p значение yyg->yy_hold_char
3156 Если ( *yyg->yy_c_buf_p == YY_END_OF_BUFFER_CHAR )
3162   Если ( yyg->yy_c_buf_p < &YY_CURRENT_BUFFER_LVALUE->yy_ch_buf[yyg->yy_n_chars] )
3164     Записывает в *yyg->yy_c_buf_p значение '\0'
3166   Иначе
3168     Объявляет — int offset = yyg->yy_c_buf_p - yyg->yytext_ptr;
3169     Операция — ++yyg->yy_c_buf_p
3171     Выбор ветви — switch ( yy_get_next_buffer( yyscanner ) )
3173       Ветка EOB_ACT_LAST_MATCH
3185         Вызывает _mesa_hlsl_restart(yyin ,yyscanner)
3189       Ветка EOB_ACT_END_OF_FILE
3191         Если ( _mesa_hlsl_wrap(yyscanner ) )
3192           Возвращает EOF
3194         Если ( ! yyg->yy_did_buffer_switch_on_eof )
3195           Операция — YY_NEW_FILE
3196         Ветка препроцессора — #ifdef __cplusplus
3197           Возвращает yyinput(yyscanner)
3198           Ветка препроцессора — #else
3199             Возвращает input(yyscanner)
3203       Ветка EOB_ACT_CONTINUE_SCAN
3204         Записывает в yyg->yy_c_buf_p значение yyg->yytext_ptr + offset
3205         Выходит из ближайшего цикла или switch — break;
3210 Записывает в c значение *(unsigned char *) yyg->yy_c_buf_p
3211 Записывает в *yyg->yy_c_buf_p значение '\0'
3212 Записывает в yyg->yy_hold_char значение *++yyg->yy_c_buf_p
3214 Записывает в YY_CURRENT_BUFFER_LVALUE->yy_at_bol значение (c == '\n')
3216 Возвращает c
```

<a id="sym-2083538"></a>

## _mesa_hlsl_restart

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3225 · function

```
void _mesa_hlsl_restart(FILE * input_file,yyscan_t yyscanner)
```

AST · строки 3225–3237

```
3227 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3229 Если ( ! YY_CURRENT_BUFFER )
3230   Вызывает _mesa_hlsl_ensure_buffer_stack (yyscanner)
3231   Записывает в YY_CURRENT_BUFFER_LVALUE значение _mesa_hlsl__create_buffer(yyin,YY_BUF_SIZE ,yyscanner)
3235 Вызывает _mesa_hlsl__init_buffer(YY_CURRENT_BUFFER,input_file ,yyscanner)
3236 Вызывает _mesa_hlsl__load_buffer_state(yyscanner )
```

<a id="sym-2083539"></a>

## _mesa_hlsl__switch_to_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3243 · function

```
void _mesa_hlsl__switch_to_buffer(YY_BUFFER_STATE new_buffer,yyscan_t yyscanner)
```

AST · строки 3243–3273

```
3245 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3252 Вызывает _mesa_hlsl_ensure_buffer_stack (yyscanner)
3253 Если ( YY_CURRENT_BUFFER == new_buffer )
3254   Завершает вызов без значения
3256 Если ( YY_CURRENT_BUFFER )
3259   Записывает в *yyg->yy_c_buf_p значение yyg->yy_hold_char
3260   Записывает в YY_CURRENT_BUFFER_LVALUE->yy_buf_pos значение yyg->yy_c_buf_p
3261   Записывает в YY_CURRENT_BUFFER_LVALUE->yy_n_chars значение yyg->yy_n_chars
3264 Записывает в YY_CURRENT_BUFFER_LVALUE значение new_buffer
3265 Вызывает _mesa_hlsl__load_buffer_state(yyscanner )
3272 Записывает в yyg->yy_did_buffer_switch_on_eof значение 1
```

<a id="sym-2083540"></a>

## _mesa_hlsl__load_buffer_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3275 · function

```
void _mesa_hlsl__load_buffer_state(yyscan_t yyscanner)
```

AST · строки 3275–3282

```
3277 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3278 Записывает в yyg->yy_n_chars значение YY_CURRENT_BUFFER_LVALUE->yy_n_chars
3279 Записывает в yyg->yytext_ptr значение yyg->yy_c_buf_p = YY_CURRENT_BUFFER_LVALUE->yy_buf_pos
3280 Записывает в yyin значение YY_CURRENT_BUFFER_LVALUE->yy_input_file
3281 Записывает в yyg->yy_hold_char значение *yyg->yy_c_buf_p
```

<a id="sym-2083541"></a>

## _mesa_hlsl__create_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3290 · function

```
YY_BUFFER_STATE _mesa_hlsl__create_buffer(FILE * file,int size,yyscan_t yyscanner)
```

AST · строки 3290–3312

```
3292 Объявляет — YY_BUFFER_STATE b;
3294 Записывает в b значение (YY_BUFFER_STATE) _mesa_hlsl_alloc(sizeof( struct yy_buffer_state ) ,yyscanner )
3295 Если ( ! b )
3296   Вызывает YY_FATAL_ERROR( "out of dynamic memory in _mesa_hlsl__create_buffer()" )
3298 Записывает в b->yy_buf_size значение size
3303 Записывает в b->yy_ch_buf значение (char *) _mesa_hlsl_alloc(b->yy_buf_size + 2 ,yyscanner )
3304 Если ( ! b->yy_ch_buf )
3305   Вызывает YY_FATAL_ERROR( "out of dynamic memory in _mesa_hlsl__create_buffer()" )
3307 Записывает в b->yy_is_our_buffer значение 1
3309 Вызывает _mesa_hlsl__init_buffer(b,file ,yyscanner)
3311 Возвращает b
```

<a id="sym-2083542"></a>

## _mesa_hlsl__delete_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3318 · function

```
void _mesa_hlsl__delete_buffer(YY_BUFFER_STATE b,yyscan_t yyscanner)
```

AST · строки 3318–3332

```
3320 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3322 Если ( ! b )
3323   Завершает вызов без значения
3325 Если ( b == YY_CURRENT_BUFFER )
3326   Записывает в YY_CURRENT_BUFFER_LVALUE значение (YY_BUFFER_STATE) 0
3328 Если ( b->yy_is_our_buffer )
3329   Вызывает _mesa_hlsl_free((void *) b->yy_ch_buf ,yyscanner )
3331 Вызывает _mesa_hlsl_free((void *) b ,yyscanner )
```

<a id="sym-2083543"></a>

## _mesa_hlsl__init_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3338 · function

```
void _mesa_hlsl__init_buffer(YY_BUFFER_STATE b,FILE * file,yyscan_t yyscanner)
```

AST · строки 3338–3361

```
3341 Объявляет — int oerrno = errno;
3342 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3344 Вызывает _mesa_hlsl__flush_buffer(b ,yyscanner)
3346 Записывает в b->yy_input_file значение file
3347 Записывает в b->yy_fill_buffer значение 1
3353 Если (b != YY_CURRENT_BUFFER)
3354   Записывает в b->yy_bs_lineno значение 1
3355   Записывает в b->yy_bs_column значение 0
3358 Записывает в b->yy_is_interactive значение 0
3360 Записывает в errno значение oerrno
```

<a id="sym-2083544"></a>

## _mesa_hlsl__flush_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3367 · function

```
void _mesa_hlsl__flush_buffer(YY_BUFFER_STATE b,yyscan_t yyscanner)
```

AST · строки 3367–3389

```
3369 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3370 Если ( ! b )
3371   Завершает вызов без значения
3373 Записывает в b->yy_n_chars значение 0
3379 Записывает в b->yy_ch_buf[0] значение YY_END_OF_BUFFER_CHAR
3380 Записывает в b->yy_ch_buf[1] значение YY_END_OF_BUFFER_CHAR
3382 Записывает в b->yy_buf_pos значение &b->yy_ch_buf[0]
3384 Записывает в b->yy_at_bol значение 1
3385 Записывает в b->yy_buffer_status значение YY_BUFFER_NEW
3387 Если ( b == YY_CURRENT_BUFFER )
3388   Вызывает _mesa_hlsl__load_buffer_state(yyscanner )
```

<a id="sym-2083545"></a>

## _mesa_hlsl_push_buffer_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3397 · function

```
void _mesa_hlsl_push_buffer_state(YY_BUFFER_STATE new_buffer,yyscan_t yyscanner)
```

AST · строки 3397–3422

```
3399 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3400 Если (new_buffer == NULL)
3401   Завершает вызов без значения
3403 Вызывает _mesa_hlsl_ensure_buffer_stack(yyscanner)
3406 Если ( YY_CURRENT_BUFFER )
3409   Записывает в *yyg->yy_c_buf_p значение yyg->yy_hold_char
3410   Записывает в YY_CURRENT_BUFFER_LVALUE->yy_buf_pos значение yyg->yy_c_buf_p
3411   Записывает в YY_CURRENT_BUFFER_LVALUE->yy_n_chars значение yyg->yy_n_chars
3415 Если (YY_CURRENT_BUFFER)
3416   Операция — yyg->yy_buffer_stack_top++
3417 Записывает в YY_CURRENT_BUFFER_LVALUE значение new_buffer
3420 Вызывает _mesa_hlsl__load_buffer_state(yyscanner )
3421 Записывает в yyg->yy_did_buffer_switch_on_eof значение 1
```

<a id="sym-2083546"></a>

## _mesa_hlsl_pop_buffer_state

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3428 · function

```
void _mesa_hlsl_pop_buffer_state(yyscan_t yyscanner)
```

AST · строки 3428–3443

```
3430 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3431 Если (!YY_CURRENT_BUFFER)
3432   Завершает вызов без значения
3434 Вызывает _mesa_hlsl__delete_buffer(YY_CURRENT_BUFFER ,yyscanner)
3435 Записывает в YY_CURRENT_BUFFER_LVALUE значение NULL
3436 Если (yyg->yy_buffer_stack_top > 0)
3437   Операция — --yyg->yy_buffer_stack_top
3439 Если (YY_CURRENT_BUFFER)
3440   Вызывает _mesa_hlsl__load_buffer_state(yyscanner )
3441   Записывает в yyg->yy_did_buffer_switch_on_eof значение 1
```

<a id="sym-2083547"></a>

## _mesa_hlsl_ensure_buffer_stack

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3448 · function

```
void _mesa_hlsl_ensure_buffer_stack(yyscan_t yyscanner)
```

AST · строки 3448–3490

```
3450 Объявляет — int num_to_alloc;
3451 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3453 Если (!yyg->yy_buffer_stack)
3459   Записывает в num_to_alloc значение 1
3460   Записывает в yyg->yy_buffer_stack значение (struct yy_buffer_state**)_mesa_hlsl_alloc (num_to_alloc * sizeof(struct yy_buffer_state*) , yyscanner)
3463   Если ( ! yyg->yy_buffer_stack )
3464     Вызывает YY_FATAL_ERROR( "out of dynamic memory in _mesa_hlsl_ensure_buffer_stack()" )
3466   Вызывает memset(yyg->yy_buffer_stack, 0, num_to_alloc * sizeof(struct yy_buffer_state*))
3468   Записывает в yyg->yy_buffer_stack_max значение num_to_alloc
3469   Записывает в yyg->yy_buffer_stack_top значение 0
3470   Завершает вызов без значения
3473 Если (yyg->yy_buffer_stack_top >= (yyg->yy_buffer_stack_max) - 1)
3476   Объявляет — int grow_size = 8 /* arbitrary grow size */;
3478   Записывает в num_to_alloc значение yyg->yy_buffer_stack_max + grow_size
3479   Записывает в yyg->yy_buffer_stack значение (struct yy_buffer_state**)_mesa_hlsl_realloc (yyg->yy_buffer_stack, num_to_alloc * sizeof(struct yy_buffer_state*) , yyscanner)
3483   Если ( ! yyg->yy_buffer_stack )
3484     Вызывает YY_FATAL_ERROR( "out of dynamic memory in _mesa_hlsl_ensure_buffer_stack()" )
3487   Вызывает memset(yyg->yy_buffer_stack + yyg->yy_buffer_stack_max, 0, grow_size * sizeof(struct yy_buffer_state*))
3488   Записывает в yyg->yy_buffer_stack_max значение num_to_alloc
```

<a id="sym-2083548"></a>

## _mesa_hlsl__scan_buffer

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3498 · function

```
YY_BUFFER_STATE _mesa_hlsl__scan_buffer(char * base,yy_size_t size,yyscan_t yyscanner)
```

AST · строки 3498–3525

```
3500 Объявляет — YY_BUFFER_STATE b;
3502 Если ( size < 2 || base[size-2] != YY_END_OF_BUFFER_CHAR || base[size-1] != YY_END_OF_BUFFER_CHAR )
3506   Возвращает 0
3508 Записывает в b значение (YY_BUFFER_STATE) _mesa_hlsl_alloc(sizeof( struct yy_buffer_state ) ,yyscanner )
3509 Если ( ! b )
3510   Вызывает YY_FATAL_ERROR( "out of dynamic memory in _mesa_hlsl__scan_buffer()" )
3512 Записывает в b->yy_buf_size значение size - 2
3513 Записывает в b->yy_buf_pos значение b->yy_ch_buf = base
3514 Записывает в b->yy_is_our_buffer значение 0
3515 Записывает в b->yy_input_file значение 0
3516 Записывает в b->yy_n_chars значение b->yy_buf_size
3517 Записывает в b->yy_is_interactive значение 0
3518 Записывает в b->yy_at_bol значение 1
3519 Записывает в b->yy_fill_buffer значение 0
3520 Записывает в b->yy_buffer_status значение YY_BUFFER_NEW
3522 Вызывает _mesa_hlsl__switch_to_buffer(b ,yyscanner )
3524 Возвращает b
```

<a id="sym-2083549"></a>

## _mesa_hlsl__scan_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3535 · function

```
YY_BUFFER_STATE _mesa_hlsl__scan_string(yyconst char * yystr,yyscan_t yyscanner)
```

AST · строки 3535–3539

```
3538 Возвращает _mesa_hlsl__scan_bytes(yystr,strlen(yystr) ,yyscanner)
```

<a id="sym-2083550"></a>

## _mesa_hlsl__scan_bytes

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3548 · function

```
YY_BUFFER_STATE _mesa_hlsl__scan_bytes(yyconst char * yybytes,int _yybytes_len,yyscan_t yyscanner)
```

AST · строки 3548–3576

```
3550 Объявляет — YY_BUFFER_STATE b;
3551 Объявляет — char *buf;
3552 Объявляет — yy_size_t n;
3553 Объявляет — int i;
3556 Записывает в n значение _yybytes_len + 2
3557 Записывает в buf значение (char *) _mesa_hlsl_alloc(n ,yyscanner )
3558 Если ( ! buf )
3559   Вызывает YY_FATAL_ERROR( "out of dynamic memory in _mesa_hlsl__scan_bytes()" )
3561 Цикл — for ( i = 0; i < _yybytes_len; ++i )
3562   Записывает в buf[i] значение yybytes[i]
3564 Записывает в buf[_yybytes_len] значение buf[_yybytes_len+1] = YY_END_OF_BUFFER_CHAR
3566 Записывает в b значение _mesa_hlsl__scan_buffer(buf,n ,yyscanner)
3567 Если ( ! b )
3568   Вызывает YY_FATAL_ERROR( "bad buffer in _mesa_hlsl__scan_bytes()" )
3573 Записывает в b->yy_is_our_buffer значение 1
3575 Возвращает b
```

<a id="sym-2083551"></a>

## yy_fatal_error

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3582 · function

```
void yy_fatal_error(yyconst char * msg,yyscan_t yyscanner)
```

AST · строки 3582–3586

```
3584 Операция — (void) fprintf( stderr, "%s\n", msg )
3585 Вызывает exit( YY_EXIT_FAILURE )
```

<a id="sym-2083552"></a>

## _mesa_hlsl_get_extra

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3610 · function

```
YY_EXTRA_TYPE _mesa_hlsl_get_extra(yyscan_t yyscanner)
```

AST · строки 3610–3614

```
3612 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3613 Возвращает yyextra
```

<a id="sym-2083553"></a>

## _mesa_hlsl_get_lineno

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3619 · function

```
int _mesa_hlsl_get_lineno(yyscan_t yyscanner)
```

AST · строки 3619–3627

```
3621 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3623 Если (! YY_CURRENT_BUFFER)
3624   Возвращает 0
3626 Возвращает yylineno
```

<a id="sym-2083554"></a>

## _mesa_hlsl_get_column

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3632 · function

```
int _mesa_hlsl_get_column(yyscan_t yyscanner)
```

AST · строки 3632–3640

```
3634 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3636 Если (! YY_CURRENT_BUFFER)
3637   Возвращает 0
3639 Возвращает yycolumn
```

<a id="sym-2083555"></a>

## _mesa_hlsl_get_in

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3645 · function

```
FILE * _mesa_hlsl_get_in(yyscan_t yyscanner)
```

AST · строки 3645–3649

```
3647 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3648 Возвращает yyin
```

<a id="sym-2083556"></a>

## _mesa_hlsl_get_out

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3654 · function

```
FILE * _mesa_hlsl_get_out(yyscan_t yyscanner)
```

AST · строки 3654–3658

```
3656 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3657 Возвращает yyout
```

<a id="sym-2083557"></a>

## _mesa_hlsl_get_leng

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3663 · function

```
int _mesa_hlsl_get_leng(yyscan_t yyscanner)
```

AST · строки 3663–3667

```
3665 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3666 Возвращает yyleng
```

<a id="sym-2083558"></a>

## _mesa_hlsl_get_text

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3673 · function

```
char * _mesa_hlsl_get_text(yyscan_t yyscanner)
```

AST · строки 3673–3677

```
3675 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3676 Возвращает yytext
```

<a id="sym-2083559"></a>

## _mesa_hlsl_set_extra

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3683 · function

```
void _mesa_hlsl_set_extra(YY_EXTRA_TYPE user_defined,yyscan_t yyscanner)
```

AST · строки 3683–3687

```
3685 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3686 Записывает в yyextra значение user_defined
```

<a id="sym-2083560"></a>

## _mesa_hlsl_set_lineno

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3693 · function

```
void _mesa_hlsl_set_lineno(int line_number,yyscan_t yyscanner)
```

AST · строки 3693–3702

```
3695 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3698 Если (! YY_CURRENT_BUFFER )
3699   Вызывает yy_fatal_error( "_mesa_hlsl_set_lineno called with no buffer" , yyscanner)
3701 Записывает в yylineno значение line_number
```

<a id="sym-2083561"></a>

## _mesa_hlsl_set_column

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3708 · function

```
void _mesa_hlsl_set_column(int column_no,yyscan_t yyscanner)
```

AST · строки 3708–3717

```
3710 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3713 Если (! YY_CURRENT_BUFFER )
3714   Вызывает yy_fatal_error( "_mesa_hlsl_set_column called with no buffer" , yyscanner)
3716 Записывает в yycolumn значение column_no
```

<a id="sym-2083562"></a>

## _mesa_hlsl_set_in

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3725 · function

```
void _mesa_hlsl_set_in(FILE * in_str,yyscan_t yyscanner)
```

AST · строки 3725–3729

```
3727 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3728 Записывает в yyin значение in_str
```

<a id="sym-2083563"></a>

## _mesa_hlsl_set_out

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3731 · function

```
void _mesa_hlsl_set_out(FILE * out_str,yyscan_t yyscanner)
```

AST · строки 3731–3735

```
3733 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3734 Записывает в yyout значение out_str
```

<a id="sym-2083564"></a>

## _mesa_hlsl_get_debug

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3737 · function

```
int _mesa_hlsl_get_debug(yyscan_t yyscanner)
```

AST · строки 3737–3741

```
3739 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3740 Возвращает yy_flex_debug
```

<a id="sym-2083565"></a>

## _mesa_hlsl_set_debug

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3743 · function

```
void _mesa_hlsl_set_debug(int bdebug,yyscan_t yyscanner)
```

AST · строки 3743–3747

```
3745 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3746 Записывает в yy_flex_debug значение bdebug
```

<a id="sym-2083566"></a>

## _mesa_hlsl_get_lval

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3751 · function

```
YYSTYPE * _mesa_hlsl_get_lval(yyscan_t yyscanner)
```

AST · строки 3751–3755

```
3753 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3754 Возвращает yylval
```

<a id="sym-2083567"></a>

## _mesa_hlsl_set_lval

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3757 · function

```
void _mesa_hlsl_set_lval(YYSTYPE * yylval_param,yyscan_t yyscanner)
```

AST · строки 3757–3761

```
3759 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3760 Записывает в yylval значение yylval_param
```

<a id="sym-2083568"></a>

## _mesa_hlsl_get_lloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3763 · function

```
YYLTYPE * _mesa_hlsl_get_lloc(yyscan_t yyscanner)
```

AST · строки 3763–3767

```
3765 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3766 Возвращает yylloc
```

<a id="sym-2083569"></a>

## _mesa_hlsl_set_lloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3769 · function

```
void _mesa_hlsl_set_lloc(YYLTYPE * yylloc_param,yyscan_t yyscanner)
```

AST · строки 3769–3773

```
3771 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3772 Записывает в yylloc значение yylloc_param
```

<a id="sym-2083570"></a>

## _mesa_hlsl_lex_init

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3782 · function

```
int _mesa_hlsl_lex_init(yyscan_t * ptr_yy_globals)
```

AST · строки 3782–3801

```
3785 Если (ptr_yy_globals == NULL)
3786   Записывает в errno значение EINVAL
3787   Возвращает 1
3790 Записывает в *ptr_yy_globals значение (yyscan_t) _mesa_hlsl_alloc ( sizeof( struct yyguts_t ), NULL )
3792 Если (*ptr_yy_globals == NULL)
3793   Записывает в errno значение ENOMEM
3794   Возвращает 1
3798 Вызывает memset(*ptr_yy_globals,0x00,sizeof(struct yyguts_t))
3800 Возвращает yy_init_globals ( *ptr_yy_globals )
```

<a id="sym-2083571"></a>

## _mesa_hlsl_lex_init_extra

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3811 · function

```
int _mesa_hlsl_lex_init_extra(YY_EXTRA_TYPE yy_user_defined,yyscan_t * ptr_yy_globals)
```

AST · строки 3811–3837

```
3814 Объявляет — struct yyguts_t dummy_yyguts;
3816 Вызывает _mesa_hlsl_set_extra (yy_user_defined, &dummy_yyguts)
3818 Если (ptr_yy_globals == NULL)
3819   Записывает в errno значение EINVAL
3820   Возвращает 1
3823 Записывает в *ptr_yy_globals значение (yyscan_t) _mesa_hlsl_alloc ( sizeof( struct yyguts_t ), &dummy_yyguts )
3825 Если (*ptr_yy_globals == NULL)
3826   Записывает в errno значение ENOMEM
3827   Возвращает 1
3832 Вызывает memset(*ptr_yy_globals,0x00,sizeof(struct yyguts_t))
3834 Вызывает _mesa_hlsl_set_extra (yy_user_defined, *ptr_yy_globals)
3836 Возвращает yy_init_globals ( *ptr_yy_globals )
```

<a id="sym-2083572"></a>

## yy_init_globals

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3839 · function

```
int yy_init_globals(yyscan_t yyscanner)
```

AST · строки 3839–3870

```
3841 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3846 Записывает в yyg->yy_buffer_stack значение 0
3847 Записывает в yyg->yy_buffer_stack_top значение 0
3848 Записывает в yyg->yy_buffer_stack_max значение 0
3849 Записывает в yyg->yy_c_buf_p значение (char *) 0
3850 Записывает в yyg->yy_init значение 0
3851 Записывает в yyg->yy_start значение 0
3853 Записывает в yyg->yy_start_stack_ptr значение 0
3854 Записывает в yyg->yy_start_stack_depth значение 0
3855 Записывает в yyg->yy_start_stack значение NULL
3858 Ветка препроцессора — #ifdef YY_STDINIT
3859   Записывает в yyin значение stdin
3860   Записывает в yyout значение stdout
3861   Ветка препроцессора — #else
3862     Записывает в yyin значение (FILE *) 0
3863     Записывает в yyout значение (FILE *) 0
3869 Возвращает 0
```

<a id="sym-2083573"></a>

## _mesa_hlsl_lex_destroy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3873 · function

```
int _mesa_hlsl_lex_destroy(yyscan_t yyscanner)
```

AST · строки 3873–3900

```
3875 Объявляет — struct yyguts_t * yyg = (struct yyguts_t*)yyscanner;
3878 Цикл с условием — while(YY_CURRENT_BUFFER)
3879   Вызывает _mesa_hlsl__delete_buffer(YY_CURRENT_BUFFER ,yyscanner )
3880   Записывает в YY_CURRENT_BUFFER_LVALUE значение NULL
3881   Вызывает _mesa_hlsl_pop_buffer_state(yyscanner)
3885 Вызывает _mesa_hlsl_free(yyg->yy_buffer_stack ,yyscanner)
3886 Записывает в yyg->yy_buffer_stack значение NULL
3889 Вызывает _mesa_hlsl_free(yyg->yy_start_stack ,yyscanner )
3890 Записывает в yyg->yy_start_stack значение NULL
3894 Вызывает yy_init_globals( yyscanner)
3897 Вызывает _mesa_hlsl_free ( yyscanner , yyscanner )
3898 Записывает в yyscanner значение NULL
3899 Возвращает 0
```

<a id="sym-2083574"></a>

## yy_flex_strncpy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3907 · function

```
void yy_flex_strncpy(char * s1,yyconst char * s2,int n,yyscan_t yyscanner)
```

AST · строки 3907–3912

```
3909 Объявляет — register int i;
3910 Цикл — for ( i = 0; i < n; ++i )
3911   Записывает в s1[i] значение s2[i]
```

<a id="sym-2083575"></a>

## yy_flex_strlen

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3916 · function

```
int yy_flex_strlen(yyconst char * s,yyscan_t yyscanner)
```

AST · строки 3916–3923

```
3918 Объявляет — register int n;
3919 Цикл — for ( n = 0; s[n]; ++n )
3920   Операция — ;
3922 Возвращает n
```

<a id="sym-2083576"></a>

## _mesa_hlsl_alloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3926 · function

```
void * _mesa_hlsl_alloc(yy_size_t size,yyscan_t yyscanner)
```

AST · строки 3926–3929

```
3928 Возвращает (void *) malloc( size )
```

<a id="sym-2083577"></a>

## _mesa_hlsl_realloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3931 · function

```
void * _mesa_hlsl_realloc(void * ptr,yy_size_t size,yyscan_t yyscanner)
```

AST · строки 3931–3941

```
3940 Возвращает (void *) realloc( (char *) ptr, size )
```

<a id="sym-2083578"></a>

## _mesa_hlsl_free

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3943 · function

```
void _mesa_hlsl_free(void * ptr,yyscan_t yyscanner)
```

AST · строки 3943–3946

```
3945 Вызывает free( (char *) ptr )
```

<a id="sym-2083579"></a>

## classify_identifier

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3955 · function

```
int classify_identifier(struct _mesa_glsl_parse_state * state,const char * name)
```

AST · строки 3955–3963

```
3957 Если (state->symbols->get_variable(name) || state->symbols->get_function(name))
3958   Возвращает IDENTIFIER
3959 Иначе
3959   Если (state->symbols->get_type(name))
3960     Возвращает TYPE_IDENTIFIER
3961   Иначе
3962     Возвращает NEW_IDENTIFIER
```

<a id="sym-2083580"></a>

## _mesa_hlsl_lexer_ctor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3966 · function

```
void _mesa_hlsl_lexer_ctor(struct _mesa_glsl_parse_state * state,const char * string)
```

AST · строки 3966–3970

```
3968 Вызывает _mesa_hlsl_lex_init_extra(state,& state->scanner)
3969 Вызывает _mesa_hlsl__scan_string(string,state->scanner)
```

<a id="sym-2083581"></a>

## _mesa_hlsl_lexer_dtor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_lexer.inl, строка 3973 · function

```
void _mesa_hlsl_lexer_dtor(struct _mesa_glsl_parse_state * state)
```

Передаёт управление _mesa_hlsl_lex_destroy с аргументами state->scanner. Сам вызов записан как отдельная инструкция.

AST · строки 3973–3976

```
3975 Вызывает _mesa_hlsl_lex_destroy(state->scanner)
```

<a id="sym-2083582"></a>

## yyerror

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 120 · function

```
void yyerror(YYLTYPE * loc,_mesa_glsl_parse_state * st,const char * msg)
```

Передаёт управление _mesa_glsl_error с аргументами loc, st, "%s", msg. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает _mesa_glsl_error(loc, st, "%s", msg)
```

<a id="sym-2083583"></a>

## YYID

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 527 · function

```
int YYID(int yyi)
```

Границы Ctags · строки 527–535

```
534 Возвращает yyi
```

<a id="sym-2083584"></a>

## malloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 594 · prototype

```
void * malloc(YYSIZE_T)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083585"></a>

## free

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 601 · prototype

```
void free(void *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2572](symbols-2084.md#sym-2083247) · [строка 3945](symbols-2084.md#sym-2083578)

<a id="sym-2083586"></a>

## yy_symbol_value_print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 2927 · function

```
void yy_symbol_value_print(FILE * yyoutput,int yytype,YYSTYPE const * const yyvaluep,YYLTYPE const * const yylocationp,struct _mesa_glsl_parse_state * state)
```

Границы Ctags · строки 2927–2953

```
2938 Если (!yyvaluep)
2939   Завершает вызов без значения
2940 Вызывает YYUSE (yylocationp)
2941 Вызывает YYUSE (state)
2942 Ветка препроцессора — # ifdef YYPRINT
2943   Если (yytype < YYNTOKENS)
2944     Вызывает YYPRINT (yyoutput, yytoknum[yytype], *yyvaluep)
2945   Ветка препроцессора — # else
2946     Вызывает YYUSE (yyoutput)
2948 Выбор ветви — switch (yytype)
2950   Ветка default
2951     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2083587"></a>

## yy_symbol_print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 2963 · function

```
void yy_symbol_print(FILE * yyoutput,int yytype,YYSTYPE const * const yyvaluep,YYLTYPE const * const yylocationp,struct _mesa_glsl_parse_state * state)
```

Границы Ctags · строки 2963–2983

```
2974 Если (yytype < YYNTOKENS)
2975   Вызывает YYFPRINTF (yyoutput, "token %s (", yytname[yytype])
2976 Иначе
2977   Вызывает YYFPRINTF (yyoutput, "nterm %s (", yytname[yytype])
2979 Вызывает YY_LOCATION_PRINT (yyoutput, *yylocationp)
2980 Вызывает YYFPRINTF (yyoutput, ": ")
2981 Вызывает yy_symbol_value_print (yyoutput, yytype, yyvaluep, yylocationp, state)
2982 Вызывает YYFPRINTF (yyoutput, ")")
```

<a id="sym-2083588"></a>

## yy_stack_print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 2993 · function

```
void yy_stack_print(yytype_int16 * yybottom,yytype_int16 * yytop)
```

Границы Ctags · строки 2993–3008

```
3001 Вызывает YYFPRINTF (stderr, "Stack now")
3002 Цикл — for (; yybottom <= yytop; yybottom++)
3004   Объявляет — int yybot = *yybottom;
3005   Вызывает YYFPRINTF (stderr, " %d", yybot)
3007 Вызывает YYFPRINTF (stderr, "\n")
```

<a id="sym-2083589"></a>

## yy_reduce_print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 3024 · function

```
void yy_reduce_print(YYSTYPE * yyvsp,YYLTYPE * yylsp,int yyrule,struct _mesa_glsl_parse_state * state)
```

Границы Ctags · строки 3024–3048

```
3034 Объявляет — int yynrhs = yyr2[yyrule];
3035 Объявляет — int yyi;
3036 Объявляет — unsigned long int yylno = yyrline[yyrule];
3037 Вызывает YYFPRINTF (stderr, "Reducing stack by rule %d (line %lu):\n", yyrule - 1, yylno)
3040 Цикл — for (yyi = 0; yyi < yynrhs; yyi++)
3042   Вызывает YYFPRINTF (stderr, "   $%d = ", yyi + 1)
3043   Вызывает yy_symbol_print (stderr, yyrhs[yyprhs[yyrule] + yyi], &(yyvsp[(yyi + 1) - (yynrhs)]) , &(yylsp[(yyi + 1) - (yynrhs)]) , state)
3046   Вызывает YYFPRINTF (stderr, "\n")
```

<a id="sym-2083590"></a>

## yystrlen

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 3094 · function

```
YYSIZE_T yystrlen(const char * yystr)
```

Границы Ctags · строки 3094–3105

```
3101 Объявляет — YYSIZE_T yylen;
3102 Цикл — for (yylen = 0; yystr[yylen]; yylen++)
3103   Переходит к следующей итерации — continue;
3104 Возвращает yylen
```

<a id="sym-2083591"></a>

## yystpcpy

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 3118 · function

```
char * yystpcpy(char * yydest,const char * yysrc)
```

Границы Ctags · строки 3118–3133

```
3126 Объявляет — char *yyd = yydest;
3127 Объявляет — const char *yys = yysrc;
3129 Цикл с условием — while ((*yyd++ = *yys++) != '\0')
3130   Переходит к следующей итерации — continue;
3132 Возвращает yyd - 1
```

<a id="sym-2083592"></a>

## yytnamerr

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 3146 · function

```
YYSIZE_T yytnamerr(char * yyres,const char * yystr)
```

AST · строки 3146–3182

```
3148 Если (*yystr == '"')
3150   Объявляет — YYSIZE_T yyn = 0;
3151   Объявляет — char const *yyp = yystr;
3153   Цикл — for (;;)
3154     Выбор ветви — switch (*++yyp)
3156       Ветка '\''
3157       Ветка ','
3158         Переходит к метке — goto do_not_strip_quotes;
3160       Ветка '\\'
3161         Если (*++yyp != '\\')
3162           Переходит к метке — goto do_not_strip_quotes;
3164       Ветка default
3165         Если (yyres)
3166           Записывает в yyres[yyn] значение *yyp
3167         Операция — yyn++
3168         Выходит из ближайшего цикла или switch — break;
3170       Ветка '"'
3171         Если (yyres)
3172           Записывает в yyres[yyn] значение '\0'
3173         Возвращает yyn
3175   Операция — do_not_strip_quotes: ;
3178 Если (! yyres)
3179   Возвращает yystrlen (yystr)
3181 Возвращает yystpcpy (yyres, yystr) - yyres
```

<a id="sym-2083593"></a>

## yysyntax_error

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 3194 · function

```
int yysyntax_error(YYSIZE_T * yymsg_alloc,char ** yymsg,yytype_int16 * yyssp,int yytoken)
```

AST · строки 3194–3319

```
3197 Объявляет — YYSIZE_T yysize0 = yytnamerr (0, yytname[yytoken]);
3198 Объявляет — YYSIZE_T yysize = yysize0;
3199 Объявляет — YYSIZE_T yysize1;
3200 Операция — enum { YYERROR_VERBOSE_ARGS_MAXIMUM = 5 }
3202 Объявляет — const char *yyformat = 0;
3204 Объявляет — char const *yyarg[YYERROR_VERBOSE_ARGS_MAXIMUM];
3207 Объявляет — int yycount = 0;
3236 Если (yytoken != YYEMPTY)
3238   Объявляет — int yyn = yypact[*yyssp];
3239   Записывает в yyarg[yycount++] значение yytname[yytoken]
3240   Если (!yypact_value_is_default (yyn))
3245     Объявляет — int yyxbegin = yyn < 0 ? -yyn : 0;
3247     Объявляет — int yychecklim = YYLAST - yyn + 1;
3248     Объявляет — int yyxend = yychecklim < YYNTOKENS ? yychecklim : YYNTOKENS;
3249     Объявляет — int yyx;
3251     Цикл — for (yyx = yyxbegin; yyx < yyxend; ++yyx)
3252       Если (yycheck[yyx + yyn] == yyx && yyx != YYTERROR && !yytable_value_is_error (yytable[yyx + yyn]))
3255         Если (yycount == YYERROR_VERBOSE_ARGS_MAXIMUM)
3257           Записывает в yycount значение 1
3258           Записывает в yysize значение yysize0
3259           Выходит из ближайшего цикла или switch — break;
3261         Записывает в yyarg[yycount++] значение yytname[yyx]
3262         Записывает в yysize1 значение yysize + yytnamerr (0, yytname[yyx])
3263         Если (! (yysize <= yysize1 && yysize1 <= YYSTACK_ALLOC_MAXIMUM))
3265           Возвращает 2
3266         Записывает в yysize значение yysize1
3271 Выбор ветви — switch (yycount)
3273   Операция — # define YYCASE_(N, S) \ case N: \ yyformat = S; \ break
3277   Вызывает YYCASE_(0, YY_("syntax error"))
3278   Вызывает YYCASE_(1, YY_("syntax error, unexpected %s"))
3279   Вызывает YYCASE_(2, YY_("syntax error, unexpected %s, expecting %s"))
3280   Вызывает YYCASE_(3, YY_("syntax error, unexpected %s, expecting %s or %s"))
3281   Вызывает YYCASE_(4, YY_("syntax error, unexpected %s, expecting %s or %s or %s"))
3282   Вызывает YYCASE_(5, YY_("syntax error, unexpected %s, expecting %s or %s or %s or %s"))
3283   Операция — # undef YYCASE_
3286 Записывает в yysize1 значение yysize + yystrlen (yyformat)
3287 Если (! (yysize <= yysize1 && yysize1 <= YYSTACK_ALLOC_MAXIMUM))
3288   Возвращает 2
3289 Записывает в yysize значение yysize1
3291 Если (*yymsg_alloc < yysize)
3293   Записывает в *yymsg_alloc значение 2 * yysize
3294   Если (! (yysize <= *yymsg_alloc && *yymsg_alloc <= YYSTACK_ALLOC_MAXIMUM))
3296     Записывает в *yymsg_alloc значение YYSTACK_ALLOC_MAXIMUM
3297   Возвращает 1
3304 Объявляет — char *yyp = *yymsg;
3305 Объявляет — int yyi = 0;
3306 Цикл с условием — while ((*yyp = *yyformat) != '\0')
3307   Если (*yyp == '%' && yyformat[1] == 's' && yyi < yycount)
3309     Обновляет yyp операцией += с yytnamerr (yyp, yyarg[yyi++])
3310     Обновляет yyformat операцией += с 2
3312   Иначе
3314     Операция — yyp++
3315     Операция — yyformat++
3318 Возвращает 0
```

<a id="sym-2083594"></a>

## yydestruct

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 3330 · function

```
void yydestruct(const char * yymsg,int yytype,YYSTYPE * yyvaluep,YYLTYPE * yylocationp,struct _mesa_glsl_parse_state * state)
```

Границы Ctags · строки 3330–3355

```
3341 Вызывает YYUSE (yyvaluep)
3342 Вызывает YYUSE (yylocationp)
3343 Вызывает YYUSE (state)
3345 Если (!yymsg)
3346   Записывает в yymsg значение "Deleting"
3347 Вызывает YY_SYMBOL_PRINT (yymsg, yytype, yyvaluep, yylocationp)
3349 Выбор ветви — switch (yytype)
3352   Ветка default
3353     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2083595"></a>

## yyparse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 3361 · prototype

```
int yyparse(void * YYPARSE_PARAM)
```

[Разбор связанной реализации](symbols-2084.md#sym-2083599)

<a id="sym-2083596"></a>

## yyparse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 3363 · prototype

```
int yyparse()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3499](symbols-2084.md#sym-2083320)

<a id="sym-2083597"></a>

## yyparse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 3367 · prototype

```
int yyparse(struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3499](symbols-2084.md#sym-2083320)

<a id="sym-2083598"></a>

## yyparse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 3369 · prototype

```
int yyparse()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3499](symbols-2084.md#sym-2083320)

<a id="sym-2083599"></a>

## yyparse

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl, строка 3382 · function

```
int yyparse(void * YYPARSE_PARAM)
```

Границы Ctags · строки 3382–7335

```
3401 Объявляет — int yychar;
3404 Объявляет — YYSTYPE yylval;
3407 Объявляет — YYLTYPE yylloc;
3410 Объявляет — int yynerrs;
3412 Объявляет — int yystate;
3414 Объявляет — int yyerrstatus;
3425 Объявляет — yytype_int16 yyssa[YYINITDEPTH];
3426 Объявляет — yytype_int16 *yyss;
3427 Объявляет — yytype_int16 *yyssp;
3430 Объявляет — YYSTYPE yyvsa[YYINITDEPTH];
3431 Объявляет — YYSTYPE *yyvs;
3432 Объявляет — YYSTYPE *yyvsp;
3435 Объявляет — YYLTYPE yylsa[YYINITDEPTH];
3436 Объявляет — YYLTYPE *yyls;
3437 Объявляет — YYLTYPE *yylsp;
3440 Объявляет — YYLTYPE yyerror_range[3];
3442 Объявляет — YYSIZE_T yystacksize;
3444 Объявляет — int yyn;
3445 Объявляет — int yyresult;
3447 Объявляет — int yytoken;
3450 Объявляет — YYSTYPE yyval;
3451 Объявляет — YYLTYPE yyloc;
3453 Ветка препроцессора — #if YYERROR_VERBOSE
3455   Объявляет — char yymsgbuf[128];
3456   Объявляет — char *yymsg = yymsgbuf;
3457   Объявляет — YYSIZE_T yymsg_alloc = sizeof yymsgbuf;
3460 Операция — #define YYPOPSTACK(N) (yyvsp -= (N), yyssp -= (N), yylsp -= (N))
3464 Объявляет — int yylen = 0;
3466 Записывает в yytoken значение 0
3467 Записывает в yyss значение yyssa
3468 Записывает в yyvs значение yyvsa
3469 Записывает в yyls значение yylsa
3470 Записывает в yystacksize значение YYINITDEPTH
3472 Вызывает YYDPRINTF ((stderr, "Starting parse\n"))
3474 Записывает в yystate значение 0
3475 Записывает в yyerrstatus значение 0
3476 Записывает в yynerrs значение 0
3477 Записывает в yychar значение YYEMPTY
3483 Записывает в yyssp значение yyss
3484 Записывает в yyvsp значение yyvs
3485 Записывает в yylsp значение yyls
3487 Ветка препроцессора — #if defined YYLTYPE_IS_TRIVIAL && YYLTYPE_IS_TRIVIAL
3489   Записывает в yylloc.first_line значение yylloc.last_line = 1
3490   Записывает в yylloc.first_column значение yylloc.last_column = 1
3496 Операция — #line 53 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3498 Записывает в yylloc.first_line значение 1
3499 Записывает в yylloc.first_column значение 1
3500 Записывает в yylloc.last_line значение 1
3501 Записывает в yylloc.last_column значение 1
3502 Записывает в yylloc.source_file значение 0
3506 Операция — #line 3507 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl"
3507 Записывает в yylsp[0] значение yylloc
3509 Переходит к метке — goto yysetstate;
3514 Операция — yynewstate: /* In all cases, when you get here, the value and location stacks have just been pushed. So pushing a state here evens the stacks. */ yyssp++;
3519 Операция — yysetstate: *yyssp = yystate;
3522 Если (yyss + yystacksize - 1 <= yyssp)
3525   Объявляет — YYSIZE_T yysize = yyssp - yyss + 1;
3527   Ветка препроцессора — #ifdef yyoverflow
3532     Объявляет — YYSTYPE *yyvs1 = yyvs;
3533     Объявляет — yytype_int16 *yyss1 = yyss;
3534     Объявляет — YYLTYPE *yyls1 = yyls;
3540     Вызывает yyoverflow (YY_("memory exhausted"), &yyss1, yysize * sizeof (*yyssp), &yyvs1, yysize * sizeof (*yyvsp), &yyls1, yysize * sizeof (*yylsp), &yystacksize)
3546     Записывает в yyls значение yyls1
3547     Записывает в yyss значение yyss1
3548     Записывает в yyvs значение yyvs1
3550     Ветка препроцессора — #else /* no yyoverflow */
3551       Ветка препроцессора — # ifndef YYSTACK_RELOCATE
3552         Переходит к метке — goto yyexhaustedlab;
3553         Ветка препроцессора — # else
3555           Если (YYMAXDEPTH <= yystacksize)
3556             Переходит к метке — goto yyexhaustedlab;
3557           Обновляет yystacksize операцией *= с 2
3558           Если (YYMAXDEPTH < yystacksize)
3559             Записывает в yystacksize значение YYMAXDEPTH
3562           Объявляет — yytype_int16 *yyss1 = yyss;
3563           Объявляет — union yyalloc *yyptr = (union yyalloc *) YYSTACK_ALLOC (YYSTACK_BYTES (yystacksize));
3565           Если (! yyptr)
3566             Переходит к метке — goto yyexhaustedlab;
3567           Вызывает YYSTACK_RELOCATE (yyss_alloc, yyss)
3568           Вызывает YYSTACK_RELOCATE (yyvs_alloc, yyvs)
3569           Вызывает YYSTACK_RELOCATE (yyls_alloc, yyls)
3570           Операция — # undef YYSTACK_RELOCATE
3571           Если (yyss1 != yyssa)
3572             Вызывает YYSTACK_FREE (yyss1)
3577   Записывает в yyssp значение yyss + yysize - 1
3578   Записывает в yyvsp значение yyvs + yysize - 1
3579   Записывает в yylsp значение yyls + yysize - 1
3581   Вызывает YYDPRINTF ((stderr, "Stack size increased to %lu\n", (unsigned long int) yystacksize))
3584   Если (yyss + yystacksize - 1 <= yyssp)
3585     Операция — YYABORT
3588 Вызывает YYDPRINTF ((stderr, "Entering state %d\n", yystate))
3590 Если (yystate == YYFINAL)
3591   Операция — YYACCEPT
3593 Переходит к метке — goto yybackup;
3598 Операция — yybackup: /* Do appropriate processing given the current state. Read a lookahead token if we need one and don't already have one. */ /* First try to decide what to do without reference to lookahead token. */ yyn = yypact[yystate];
3605 Если (yypact_value_is_default (yyn))
3606   Переходит к метке — goto yydefault;
3611 Если (yychar == YYEMPTY)
3613   Вызывает YYDPRINTF ((stderr, "Reading a token: "))
3614   Записывает в yychar значение YYLEX
3617 Если (yychar <= YYEOF)
3619   Записывает в yychar значение yytoken = YYEOF
3620   Вызывает YYDPRINTF ((stderr, "Now at end of input.\n"))
3622 Иначе
3624   Записывает в yytoken значение YYTRANSLATE (yychar)
3625   Вызывает YY_SYMBOL_PRINT ("Next token is", yytoken, &yylval, &yylloc)
3630 Обновляет yyn операцией += с yytoken
3631 Если (yyn < 0 || YYLAST < yyn || yycheck[yyn] != yytoken)
3632   Переходит к метке — goto yydefault;
3633 Записывает в yyn значение yytable[yyn]
3634 Если (yyn <= 0)
3636   Если (yytable_value_is_error (yyn))
3637     Переходит к метке — goto yyerrlab;
3638   Записывает в yyn значение -yyn
3639   Переходит к метке — goto yyreduce;
3644 Если (yyerrstatus)
3645   Операция — yyerrstatus--
3648 Вызывает YY_SYMBOL_PRINT ("Shifting", yytoken, &yylval, &yylloc)
3651 Записывает в yychar значение YYEMPTY
3653 Записывает в yystate значение yyn
3654 Записывает в *++yyvsp значение yylval
3655 Записывает в *++yylsp значение yylloc
3656 Переходит к метке — goto yynewstate;
3662 Операция — yydefault: yyn = yydefact[yystate];
3664 Если (yyn == 0)
3665   Переходит к метке — goto yyerrlab;
3666 Переходит к метке — goto yyreduce;
3672 Операция — yyreduce: /* yyn is the number of a rule to reduce with. */ yylen = yyr2[yyn];
3684 Записывает в yyval значение yyvsp[1-yylen]
3687 Вызывает YYLLOC_DEFAULT (yyloc, (yylsp - yylen), yylen)
3688 Вызывает YY_REDUCE_PRINT (yyn)
3689 Выбор ветви — switch (yyn)
3691   Ветка 2
3694   Операция — #line 286 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3696   Вызывает _mesa_glsl_initialize_types(state)
3698   Выходит из ближайшего цикла или switch — break;
3700   Ветка 3
3703   Операция — #line 290 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3705   Операция — delete state->symbols
3706   Записывает в state->symbols значение new(ralloc_parent(state)) glsl_symbol_table
3707   Вызывает _mesa_glsl_initialize_types(state)
3709   Выходит из ближайшего цикла или switch — break;
3711   Ветка 7
3714   Операция — #line 305 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3719   Если ((yyvsp[(1) - (1)].node) != NULL)
3720     Вызывает state->translation_unit.push_tail(& (yyvsp[(1) - (1)].node)->link)
3722   Выходит из ближайшего цикла или switch — break;
3724   Ветка 8
3727   Операция — #line 313 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3732   Если ((yyvsp[(2) - (2)].node) != NULL)
3733     Вызывает state->translation_unit.push_tail(& (yyvsp[(2) - (2)].node)->link)
3735   Выходит из ближайшего цикла или switch — break;
3737   Ветка 11
3740   Операция — #line 329 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3742   Объявляет — void *ctx = state;
3743   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_identifier, NULL, NULL, NULL)
3744   Вызывает (yyval.expression)->set_location(yylloc)
3745   Записывает в (yyval.expression)->primary_expression.identifier значение (yyvsp[(1) - (1)].identifier)
3747   Выходит из ближайшего цикла или switch — break;
3749   Ветка 12
3752   Операция — #line 336 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3754   Объявляет — void *ctx = state;
3755   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_int_constant, NULL, NULL, NULL)
3756   Вызывает (yyval.expression)->set_location(yylloc)
3757   Записывает в (yyval.expression)->primary_expression.int_constant значение (yyvsp[(1) - (1)].n)
3759   Выходит из ближайшего цикла или switch — break;
3761   Ветка 13
3764   Операция — #line 343 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3766   Объявляет — void *ctx = state;
3767   Записывает в (yyval.expression) значение new(ctx) ast_expression(state->bGenerateES ? ast_int_constant : ast_uint_constant, NULL, NULL, NULL)
3768   Вызывает (yyval.expression)->set_location(yylloc)
3769   Если (state->bGenerateES)
3771     Записывает в (yyval.expression)->primary_expression.int_constant значение (yyvsp[(1) - (1)].n)
3773   Иначе
3775     Записывает в (yyval.expression)->primary_expression.uint_constant значение (yyvsp[(1) - (1)].n)
3778   Выходит из ближайшего цикла или switch — break;
3780   Ветка 14
3783   Операция — #line 357 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3785   Объявляет — void *ctx = state;
3786   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_float_constant, NULL, NULL, NULL)
3787   Вызывает (yyval.expression)->set_location(yylloc)
3788   Записывает в (yyval.expression)->primary_expression.float_constant значение (yyvsp[(1) - (1)].real)
3790   Выходит из ближайшего цикла или switch — break;
3792   Ветка 15
3795   Операция — #line 364 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3797   Объявляет — void *ctx = state;
3798   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_bool_constant, NULL, NULL, NULL)
3799   Вызывает (yyval.expression)->set_location(yylloc)
3800   Записывает в (yyval.expression)->primary_expression.bool_constant значение (yyvsp[(1) - (1)].n)
3802   Выходит из ближайшего цикла или switch — break;
3804   Ветка 16
3807   Операция — #line 371 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3809   Записывает в (yyval.expression) значение (yyvsp[(2) - (3)].expression)
3811   Выходит из ближайшего цикла или switch — break;
3813   Ветка 18
3816   Операция — #line 379 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3818   Объявляет — void *ctx = state;
3819   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_array_index, (yyvsp[(1) - (4)].expression), (yyvsp[(3) - (4)].expression), NULL)
3820   Вызывает (yyval.expression)->set_location(yylloc)
3822   Выходит из ближайшего цикла или switch — break;
3824   Ветка 19
3827   Операция — #line 385 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3829   Записывает в (yyval.expression) значение (yyvsp[(1) - (1)].expression)
3831   Выходит из ближайшего цикла или switch — break;
3833   Ветка 20
3836   Операция — #line 389 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3838   Объявляет — void *ctx = state;
3839   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_field_selection, (yyvsp[(1) - (3)].expression), NULL, NULL)
3840   Вызывает (yyval.expression)->set_location(yylloc)
3841   Записывает в (yyval.expression)->primary_expression.identifier значение (yyvsp[(3) - (3)].identifier)
3843   Выходит из ближайшего цикла или switch — break;
3845   Ветка 21
3848   Операция — #line 396 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3850   Объявляет — void *ctx = state;
3851   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_post_inc, (yyvsp[(1) - (2)].expression), NULL, NULL)
3852   Вызывает (yyval.expression)->set_location(yylloc)
3854   Выходит из ближайшего цикла или switch — break;
3856   Ветка 22
3859   Операция — #line 402 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3861   Объявляет — void *ctx = state;
3862   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_post_dec, (yyvsp[(1) - (2)].expression), NULL, NULL)
3863   Вызывает (yyval.expression)->set_location(yylloc)
3865   Выходит из ближайшего цикла или switch — break;
3867   Ветка 26
3870   Операция — #line 420 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3872   Объявляет — void *ctx = state;
3873   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_field_selection, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression), NULL)
3874   Вызывает (yyval.expression)->set_location(yylloc)
3876   Выходит из ближайшего цикла или switch — break;
3878   Ветка 31
3881   Операция — #line 439 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3883   Записывает в (yyval.expression) значение (yyvsp[(1) - (2)].expression)
3884   Вызывает (yyval.expression)->set_location(yylloc)
3885   Вызывает (yyval.expression)->expressions.push_tail(& (yyvsp[(2) - (2)].expression)->link)
3887   Выходит из ближайшего цикла или switch — break;
3889   Ветка 32
3892   Операция — #line 445 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3894   Записывает в (yyval.expression) значение (yyvsp[(1) - (3)].expression)
3895   Вызывает (yyval.expression)->set_location(yylloc)
3896   Вызывает (yyval.expression)->expressions.push_tail(& (yyvsp[(3) - (3)].expression)->link)
3898   Выходит из ближайшего цикла или switch — break;
3900   Ветка 34
3903   Операция — #line 461 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3905   Объявляет — void *ctx = state;
3906   Записывает в (yyval.expression) значение new(ctx) ast_function_expression((yyvsp[(1) - (1)].type_specifier))
3907   Вызывает (yyval.expression)->set_location(yylloc)
3909   Выходит из ближайшего цикла или switch — break;
3911   Ветка 35
3914   Операция — #line 467 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3916   Объявляет — void *ctx = state;
3917   Объявляет — ast_expression *callee = new(ctx) ast_expression((yyvsp[(1) - (1)].identifier));
3918   Записывает в (yyval.expression) значение new(ctx) ast_function_expression(callee)
3919   Вызывает (yyval.expression)->set_location(yylloc)
3921   Выходит из ближайшего цикла или switch — break;
3923   Ветка 36
3926   Операция — #line 474 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3928   Объявляет — void *ctx = state;
3929   Объявляет — ast_expression *callee = new(ctx) ast_expression((yyvsp[(1) - (1)].identifier));
3930   Записывает в (yyval.expression) значение new(ctx) ast_function_expression(callee)
3931   Вызывает (yyval.expression)->set_location(yylloc)
3933   Выходит из ближайшего цикла или switch — break;
3935   Ветка 41
3938   Операция — #line 494 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3940   Записывает в (yyval.expression) значение (yyvsp[(1) - (2)].expression)
3941   Вызывает (yyval.expression)->set_location(yylloc)
3942   Вызывает (yyval.expression)->expressions.push_tail(& (yyvsp[(2) - (2)].expression)->link)
3944   Выходит из ближайшего цикла или switch — break;
3946   Ветка 42
3949   Операция — #line 500 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3951   Записывает в (yyval.expression) значение (yyvsp[(1) - (3)].expression)
3952   Вызывает (yyval.expression)->set_location(yylloc)
3953   Вызывает (yyval.expression)->expressions.push_tail(& (yyvsp[(3) - (3)].expression)->link)
3955   Выходит из ближайшего цикла или switch — break;
3957   Ветка 43
3960   Операция — #line 512 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3962   Объявляет — void *ctx = state;
3963   Объявляет — ast_expression *callee = new(ctx) ast_expression((yyvsp[(1) - (2)].identifier));
3964   Записывает в (yyval.expression) значение new(ctx) ast_function_expression(callee)
3965   Вызывает (yyval.expression)->set_location(yylloc)
3967   Выходит из ближайшего цикла или switch — break;
3969   Ветка 45
3972   Операция — #line 524 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3974   Объявляет — void *ctx = state;
3975   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_pre_inc, (yyvsp[(2) - (2)].expression), NULL, NULL)
3976   Вызывает (yyval.expression)->set_location(yylloc)
3978   Выходит из ближайшего цикла или switch — break;
3980   Ветка 46
3983   Операция — #line 530 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3985   Объявляет — void *ctx = state;
3986   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_pre_dec, (yyvsp[(2) - (2)].expression), NULL, NULL)
3987   Вызывает (yyval.expression)->set_location(yylloc)
3989   Выходит из ближайшего цикла или switch — break;
3991   Ветка 47
3994   Операция — #line 536 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
3996   Объявляет — void *ctx = state;
3997   Записывает в (yyval.expression) значение new(ctx) ast_expression((yyvsp[(1) - (2)].n), (yyvsp[(2) - (2)].expression), NULL, NULL)
3998   Вызывает (yyval.expression)->set_location(yylloc)
4000   Выходит из ближайшего цикла или switch — break;
4002   Ветка 48
4005   Операция — #line 542 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4007   Объявляет — void *ctx = state;
4008   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_type_cast, (yyvsp[(4) - (4)].expression), NULL, NULL)
4009   Записывает в (yyval.expression)->primary_expression.type_specifier значение (yyvsp[(2) - (4)].type_specifier)
4010   Вызывает (yyval.expression)->set_location(yylloc)
4012   Выходит из ближайшего цикла или switch — break;
4014   Ветка 49
4017   Операция — #line 549 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4019   Объявляет — void *ctx = state;
4020   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_type_cast, (yyvsp[(5) - (5)].expression), NULL, NULL)
4021   Записывает в (yyval.expression)->primary_expression.type_specifier значение (yyvsp[(3) - (5)].type_specifier)
4022   Вызывает (yyval.expression)->set_location(yylloc)
4024   Выходит из ближайшего цикла или switch — break;
4026   Ветка 50
4029   Операция — #line 556 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4031   Объявляет — void *ctx = state;
4032   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_type_cast, (yyvsp[(5) - (5)].expression), NULL, NULL)
4033   Записывает в (yyval.expression)->primary_expression.type_specifier значение (yyvsp[(2) - (5)].type_specifier)
4034   Вызывает (yyval.expression)->set_location(yylloc)
4036   Выходит из ближайшего цикла или switch — break;
4038   Ветка 51
4041   Операция — #line 566 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4042   Записывает в (yyval.n) значение ast_plus
4043   Выходит из ближайшего цикла или switch — break;
4045   Ветка 52
4048   Операция — #line 567 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4049   Записывает в (yyval.n) значение ast_neg
4050   Выходит из ближайшего цикла или switch — break;
4052   Ветка 53
4055   Операция — #line 568 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4056   Записывает в (yyval.n) значение ast_logic_not
4057   Выходит из ближайшего цикла или switch — break;
4059   Ветка 54
4062   Операция — #line 569 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4063   Записывает в (yyval.n) значение ast_bit_not
4064   Выходит из ближайшего цикла или switch — break;
4066   Ветка 56
4069   Операция — #line 575 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4071   Объявляет — void *ctx = state;
4072   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_mul, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4073   Вызывает (yyval.expression)->set_location(yylloc)
4075   Выходит из ближайшего цикла или switch — break;
4077   Ветка 57
4080   Операция — #line 581 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4082   Объявляет — void *ctx = state;
4083   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_div, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4084   Вызывает (yyval.expression)->set_location(yylloc)
4086   Выходит из ближайшего цикла или switch — break;
4088   Ветка 58
4091   Операция — #line 587 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4093   Объявляет — void *ctx = state;
4094   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_mod, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4095   Вызывает (yyval.expression)->set_location(yylloc)
4097   Выходит из ближайшего цикла или switch — break;
4099   Ветка 60
4102   Операция — #line 597 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4104   Объявляет — void *ctx = state;
4105   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_add, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4106   Вызывает (yyval.expression)->set_location(yylloc)
4108   Выходит из ближайшего цикла или switch — break;
4110   Ветка 61
4113   Операция — #line 603 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4115   Объявляет — void *ctx = state;
4116   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_sub, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4117   Вызывает (yyval.expression)->set_location(yylloc)
4119   Выходит из ближайшего цикла или switch — break;
4121   Ветка 63
4124   Операция — #line 613 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4126   Объявляет — void *ctx = state;
4127   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_lshift, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4128   Вызывает (yyval.expression)->set_location(yylloc)
4130   Выходит из ближайшего цикла или switch — break;
4132   Ветка 64
4135   Операция — #line 619 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4137   Объявляет — void *ctx = state;
4138   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_rshift, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4139   Вызывает (yyval.expression)->set_location(yylloc)
4141   Выходит из ближайшего цикла или switch — break;
4143   Ветка 66
4146   Операция — #line 629 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4148   Объявляет — void *ctx = state;
4149   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_less, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4150   Вызывает (yyval.expression)->set_location(yylloc)
4152   Выходит из ближайшего цикла или switch — break;
4154   Ветка 67
4157   Операция — #line 635 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4159   Объявляет — void *ctx = state;
4160   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_greater, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4161   Вызывает (yyval.expression)->set_location(yylloc)
4163   Выходит из ближайшего цикла или switch — break;
4165   Ветка 68
4168   Операция — #line 641 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4170   Объявляет — void *ctx = state;
4171   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_lequal, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4172   Вызывает (yyval.expression)->set_location(yylloc)
4174   Выходит из ближайшего цикла или switch — break;
4176   Ветка 69
4179   Операция — #line 647 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4181   Объявляет — void *ctx = state;
4182   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_gequal, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4183   Вызывает (yyval.expression)->set_location(yylloc)
4185   Выходит из ближайшего цикла или switch — break;
4187   Ветка 71
4190   Операция — #line 657 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4192   Объявляет — void *ctx = state;
4193   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_equal, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4194   Вызывает (yyval.expression)->set_location(yylloc)
4196   Выходит из ближайшего цикла или switch — break;
4198   Ветка 72
4201   Операция — #line 663 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4203   Объявляет — void *ctx = state;
4204   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_nequal, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4205   Вызывает (yyval.expression)->set_location(yylloc)
4207   Выходит из ближайшего цикла или switch — break;
4209   Ветка 74
4212   Операция — #line 673 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4214   Объявляет — void *ctx = state;
4215   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_bit_and, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4216   Вызывает (yyval.expression)->set_location(yylloc)
4218   Выходит из ближайшего цикла или switch — break;
4220   Ветка 76
4223   Операция — #line 683 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4225   Объявляет — void *ctx = state;
4226   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_bit_xor, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4227   Вызывает (yyval.expression)->set_location(yylloc)
4229   Выходит из ближайшего цикла или switch — break;
4231   Ветка 78
4234   Операция — #line 693 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4236   Объявляет — void *ctx = state;
4237   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_bit_or, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4238   Вызывает (yyval.expression)->set_location(yylloc)
4240   Выходит из ближайшего цикла или switch — break;
4242   Ветка 80
4245   Операция — #line 703 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4247   Объявляет — void *ctx = state;
4248   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_logic_and, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4249   Вызывает (yyval.expression)->set_location(yylloc)
4251   Выходит из ближайшего цикла или switch — break;
4253   Ветка 82
4256   Операция — #line 713 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4258   Объявляет — void *ctx = state;
4259   Записывает в (yyval.expression) значение new(ctx) ast_expression_bin(ast_logic_or, (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression))
4260   Вызывает (yyval.expression)->set_location(yylloc)
4262   Выходит из ближайшего цикла или switch — break;
4264   Ветка 84
4267   Операция — #line 723 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4269   Объявляет — void *ctx = state;
4270   Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_conditional, (yyvsp[(1) - (5)].expression), (yyvsp[(3) - (5)].expression), (yyvsp[(5) - (5)].expression))
4271   Вызывает (yyval.expression)->set_location(yylloc)
4273   Выходит из ближайшего цикла или switch — break;
4275   Ветка 86
4278   Операция — #line 733 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4280   Объявляет — void *ctx = state;
4281   Записывает в (yyval.expression) значение new(ctx) ast_expression((yyvsp[(2) - (3)].n), (yyvsp[(1) - (3)].expression), (yyvsp[(3) - (3)].expression), NULL)
4282   Вызывает (yyval.expression)->set_location(yylloc)
4284   Выходит из ближайшего цикла или switch — break;
4286   Ветка 87
4289   Операция — #line 741 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4290   Записывает в (yyval.n) значение ast_assign
4291   Выходит из ближайшего цикла или switch — break;
4293   Ветка 88
4296   Операция — #line 742 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4297   Записывает в (yyval.n) значение ast_mul_assign
4298   Выходит из ближайшего цикла или switch — break;
4300   Ветка 89
4303   Операция — #line 743 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4304   Записывает в (yyval.n) значение ast_div_assign
4305   Выходит из ближайшего цикла или switch — break;
4307   Ветка 90
4310   Операция — #line 744 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4311   Записывает в (yyval.n) значение ast_mod_assign
4312   Выходит из ближайшего цикла или switch — break;
4314   Ветка 91
4317   Операция — #line 745 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4318   Записывает в (yyval.n) значение ast_add_assign
4319   Выходит из ближайшего цикла или switch — break;
4321   Ветка 92
4324   Операция — #line 746 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4325   Записывает в (yyval.n) значение ast_sub_assign
4326   Выходит из ближайшего цикла или switch — break;
4328   Ветка 93
4331   Операция — #line 747 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4332   Записывает в (yyval.n) значение ast_ls_assign
4333   Выходит из ближайшего цикла или switch — break;
4335   Ветка 94
4338   Операция — #line 748 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4339   Записывает в (yyval.n) значение ast_rs_assign
4340   Выходит из ближайшего цикла или switch — break;
4342   Ветка 95
4345   Операция — #line 749 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4346   Записывает в (yyval.n) значение ast_and_assign
4347   Выходит из ближайшего цикла или switch — break;
4349   Ветка 96
4352   Операция — #line 750 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4353   Записывает в (yyval.n) значение ast_xor_assign
4354   Выходит из ближайшего цикла или switch — break;
4356   Ветка 97
4359   Операция — #line 751 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4360   Записывает в (yyval.n) значение ast_or_assign
4361   Выходит из ближайшего цикла или switch — break;
4363   Ветка 98
4366   Операция — #line 756 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4368   Записывает в (yyval.expression) значение (yyvsp[(1) - (1)].expression)
4370   Выходит из ближайшего цикла или switch — break;
4372   Ветка 99
4375   Операция — #line 760 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4377   Объявляет — void *ctx = state;
4378   Если ((yyvsp[(1) - (3)].expression)->oper != ast_sequence)
4379     Записывает в (yyval.expression) значение new(ctx) ast_expression(ast_sequence, NULL, NULL, NULL)
4380     Вызывает (yyval.expression)->set_location(yylloc)
4381     Вызывает (yyval.expression)->expressions.push_tail(& (yyvsp[(1) - (3)].expression)->link)
4382   Иначе
4383     Записывает в (yyval.expression) значение (yyvsp[(1) - (3)].expression)
4386   Вызывает (yyval.expression)->expressions.push_tail(& (yyvsp[(3) - (3)].expression)->link)
4388   Выходит из ближайшего цикла или switch — break;
4390   Ветка 101
4393   Операция — #line 780 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4395   Вызывает state->symbols->pop_scope()
4396   Записывает в (yyval.function) значение (yyvsp[(1) - (2)].function)
4398   Выходит из ближайшего цикла или switch — break;
4400   Ветка 102
4403   Операция — #line 788 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4405   Записывает в (yyval.node) значение (yyvsp[(1) - (1)].function)
4407   Выходит из ближайшего цикла или switch — break;
4409   Ветка 103
4412   Операция — #line 792 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4414   Записывает в (yyval.node) значение (yyvsp[(1) - (2)].declarator_list)
4416   Выходит из ближайшего цикла или switch — break;
4418   Ветка 104
4421   Операция — #line 796 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4423   Записывает в (yyval.node) значение (yyvsp[(1) - (1)].declarator_list)
4425   Выходит из ближайшего цикла или switch — break;
4427   Ветка 105
4430   Операция — #line 803 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4433   Выходит из ближайшего цикла или switch — break;
4435   Ветка 106
4438   Операция — #line 806 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4440   Записывает в (yyval.function) значение (yyvsp[(1) - (4)].function)
4441   Записывает в (yyval.function)->return_semantic значение (yyvsp[(4) - (4)].identifier)
4443   Выходит из ближайшего цикла или switch — break;
4445   Ветка 109
4448   Операция — #line 819 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4450   Записывает в (yyval.function) значение (yyvsp[(1) - (2)].function)
4451   Вызывает (yyval.function)->parameters.push_tail(& (yyvsp[(2) - (2)].parameter_declarator)->link)
4453   Выходит из ближайшего цикла или switch — break;
4455   Ветка 110
4458   Операция — #line 824 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4460   Записывает в (yyval.function) значение (yyvsp[(1) - (3)].function)
4461   Вызывает (yyval.function)->parameters.push_tail(& (yyvsp[(3) - (3)].parameter_declarator)->link)
4463   Выходит из ближайшего цикла или switch — break;
4465   Ветка 111
4468   Операция — #line 832 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4470   Объявляет — void *ctx = state;
4471   Записывает в (yyval.function) значение new(ctx) ast_function()
4472   Вызывает (yyval.function)->set_location(yylloc)
4473   Записывает в (yyval.function)->return_type значение (yyvsp[(1) - (3)].fully_specified_type)
4474   Записывает в (yyval.function)->identifier значение (yyvsp[(2) - (3)].identifier)
4476   Вызывает state->symbols->add_function(new(state) ir_function((yyvsp[(2) - (3)].identifier)))
4477   Вызывает state->symbols->push_scope()
4479   Выходит из ближайшего цикла или switch — break;
4481   Ветка 112
4484   Операция — #line 843 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4486   Объявляет — void *ctx = state;
4487   Записывает в (yyval.function) значение new(ctx) ast_function()
4488   Вызывает (yyval.function)->set_location(yylloc)
4489   Записывает в (yyval.function)->return_type значение (yyvsp[(2) - (4)].fully_specified_type)
4490   Записывает в (yyval.function)->identifier значение (yyvsp[(3) - (4)].identifier)
4492   Вызывает state->symbols->add_function(new(state) ir_function((yyvsp[(3) - (4)].identifier)))
4493   Вызывает state->symbols->push_scope()
4495   Выходит из ближайшего цикла или switch — break;
4497   Ветка 113
4500   Операция — #line 857 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4502   Объявляет — void *ctx = state;
4503   Записывает в (yyval.parameter_declarator) значение new(ctx) ast_parameter_declarator()
4504   Вызывает (yyval.parameter_declarator)->set_location(yylloc)
4505   Записывает в (yyval.parameter_declarator)->type значение new(ctx) ast_fully_specified_type()
4506   Вызывает (yyval.parameter_declarator)->type->set_location(yylloc)
4507   Записывает в (yyval.parameter_declarator)->type->specifier значение (yyvsp[(1) - (2)].type_specifier)
4508   Записывает в (yyval.parameter_declarator)->identifier значение (yyvsp[(2) - (2)].identifier)
4510   Выходит из ближайшего цикла или switch — break;
4512   Ветка 114
4515   Операция — #line 867 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4517   Объявляет — void *ctx = state;
4518   Записывает в (yyval.parameter_declarator) значение new(ctx) ast_parameter_declarator()
4519   Вызывает (yyval.parameter_declarator)->set_location(yylloc)
4520   Записывает в (yyval.parameter_declarator)->type значение new(ctx) ast_fully_specified_type()
4521   Вызывает (yyval.parameter_declarator)->type->set_location(yylloc)
4522   Записывает в (yyval.parameter_declarator)->type->specifier значение (yyvsp[(1) - (4)].type_specifier)
4523   Записывает в (yyval.parameter_declarator)->identifier значение (yyvsp[(2) - (4)].identifier)
4524   Записывает в (yyval.parameter_declarator)->default_value значение (yyvsp[(4) - (4)].expression)
4526   Выходит из ближайшего цикла или switch — break;
4528   Ветка 115
4531   Операция — #line 878 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4533   Объявляет — void *ctx = state;
4534   Записывает в (yyval.parameter_declarator) значение new(ctx) ast_parameter_declarator()
4535   Вызывает (yyval.parameter_declarator)->set_location(yylloc)
4536   Записывает в (yyval.parameter_declarator)->type значение new(ctx) ast_fully_specified_type()
4537   Вызывает (yyval.parameter_declarator)->type->set_location(yylloc)
4538   Записывает в (yyval.parameter_declarator)->type->specifier значение (yyvsp[(1) - (4)].type_specifier)
4539   Записывает в (yyval.parameter_declarator)->identifier значение (yyvsp[(2) - (4)].identifier)
4540   Записывает в (yyval.parameter_declarator)->semantic значение (yyvsp[(4) - (4)].identifier)
4542   Выходит из ближайшего цикла или switch — break;
4544   Ветка 116
4547   Операция — #line 889 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4549   Объявляет — void *ctx = state;
4550   Записывает в (yyval.parameter_declarator) значение new(ctx) ast_parameter_declarator()
4551   Вызывает (yyval.parameter_declarator)->set_location(yylloc)
4552   Записывает в (yyval.parameter_declarator)->type значение new(ctx) ast_fully_specified_type()
4553   Вызывает (yyval.parameter_declarator)->type->set_location(yylloc)
4554   Записывает в (yyval.parameter_declarator)->type->specifier значение (yyvsp[(1) - (2)].type_specifier)
4555   Записывает в (yyval.parameter_declarator)->identifier значение (yyvsp[(2) - (2)].declaration)->identifier
4556   Записывает в (yyval.parameter_declarator)->is_array значение true
4557   Записывает в (yyval.parameter_declarator)->array_size значение (yyvsp[(2) - (2)].declaration)->array_size
4559   Выходит из ближайшего цикла или switch — break;
4561   Ветка 117
4564   Операция — #line 901 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4566   Объявляет — void *ctx = state;
4567   Записывает в (yyval.parameter_declarator) значение new(ctx) ast_parameter_declarator()
4568   Вызывает (yyval.parameter_declarator)->set_location(yylloc)
4569   Записывает в (yyval.parameter_declarator)->type значение new(ctx) ast_fully_specified_type()
4570   Вызывает (yyval.parameter_declarator)->type->set_location(yylloc)
4571   Записывает в (yyval.parameter_declarator)->type->specifier значение (yyvsp[(1) - (7)].type_specifier)
4572   Записывает в (yyval.parameter_declarator)->identifier значение (yyvsp[(2) - (7)].identifier)
4573   Записывает в (yyval.parameter_declarator)->is_array значение true
4574   Записывает в (yyval.parameter_declarator)->array_size значение (yyvsp[(4) - (7)].expression)
4575   Записывает в (yyval.parameter_declarator)->semantic значение (yyvsp[(7) - (7)].identifier)
4577   Выходит из ближайшего цикла или switch — break;
4579   Ветка 118
4582   Операция — #line 917 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4584   Обновляет (yyvsp[(1) - (3)].type_qualifier).flags.i операцией |= с (yyvsp[(2) - (3)].type_qualifier).flags.i
4586   Записывает в (yyval.parameter_declarator) значение (yyvsp[(3) - (3)].parameter_declarator)
4587   Записывает в (yyval.parameter_declarator)->type->qualifier значение (yyvsp[(1) - (3)].type_qualifier)
4589   Выходит из ближайшего цикла или switch — break;
4591   Ветка 119
4594   Операция — #line 924 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4596   Обновляет (yyvsp[(1) - (3)].type_qualifier).flags.i операцией |= с (yyvsp[(2) - (3)].type_qualifier).flags.i
4598   Записывает в (yyval.parameter_declarator) значение (yyvsp[(3) - (3)].parameter_declarator)
4599   Записывает в (yyval.parameter_declarator)->type->qualifier значение (yyvsp[(1) - (3)].type_qualifier)
4601   Выходит из ближайшего цикла или switch — break;
4603   Ветка 120
4606   Операция — #line 931 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4608   Обновляет (yyvsp[(1) - (4)].type_qualifier).flags.i операцией |= с (yyvsp[(2) - (4)].type_qualifier).flags.i
4609   Обновляет (yyvsp[(1) - (4)].type_qualifier).flags.i операцией |= с (yyvsp[(3) - (4)].type_qualifier).flags.i
4611   Записывает в (yyval.parameter_declarator) значение (yyvsp[(4) - (4)].parameter_declarator)
4612   Записывает в (yyval.parameter_declarator)->type->qualifier значение (yyvsp[(1) - (4)].type_qualifier)
4614   Выходит из ближайшего цикла или switch — break;
4616   Ветка 121
4619   Операция — #line 939 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4621   Записывает в (yyval.parameter_declarator) значение (yyvsp[(2) - (2)].parameter_declarator)
4622   Записывает в (yyval.parameter_declarator)->type->qualifier значение (yyvsp[(1) - (2)].type_qualifier)
4624   Выходит из ближайшего цикла или switch — break;
4626   Ветка 122
4629   Операция — #line 944 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4631   Записывает в (yyval.parameter_declarator) значение (yyvsp[(2) - (2)].parameter_declarator)
4632   Записывает в (yyval.parameter_declarator)->type->qualifier значение (yyvsp[(1) - (2)].type_qualifier)
4634   Выходит из ближайшего цикла или switch — break;
4636   Ветка 124
4639   Операция — #line 950 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4641   Объявляет — void *ctx = state;
4642   Обновляет (yyvsp[(1) - (3)].type_qualifier).flags.i операцией |= с (yyvsp[(2) - (3)].type_qualifier).flags.i
4644   Записывает в (yyval.parameter_declarator) значение new(ctx) ast_parameter_declarator()
4645   Вызывает (yyval.parameter_declarator)->set_location(yylloc)
4646   Записывает в (yyval.parameter_declarator)->type значение new(ctx) ast_fully_specified_type()
4647   Записывает в (yyval.parameter_declarator)->type->qualifier значение (yyvsp[(1) - (3)].type_qualifier)
4648   Записывает в (yyval.parameter_declarator)->type->specifier значение (yyvsp[(3) - (3)].type_specifier)
4650   Выходит из ближайшего цикла или switch — break;
4652   Ветка 125
4655   Операция — #line 961 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4657   Объявляет — void *ctx = state;
4658   Записывает в (yyval.parameter_declarator) значение new(ctx) ast_parameter_declarator()
4659   Вызывает (yyval.parameter_declarator)->set_location(yylloc)
4660   Записывает в (yyval.parameter_declarator)->type значение new(ctx) ast_fully_specified_type()
4661   Записывает в (yyval.parameter_declarator)->type->qualifier значение (yyvsp[(1) - (2)].type_qualifier)
4662   Записывает в (yyval.parameter_declarator)->type->specifier значение (yyvsp[(2) - (2)].type_specifier)
4664   Выходит из ближайшего цикла или switch — break;
4666   Ветка 126
4669   Операция — #line 973 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4671   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
4672   Записывает в (yyval.type_qualifier).flags.q.in значение 1
4674   Выходит из ближайшего цикла или switch — break;
4676   Ветка 127
4679   Операция — #line 978 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4681   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
4682   Записывает в (yyval.type_qualifier).flags.q.out значение 1
4684   Выходит из ближайшего цикла или switch — break;
4686   Ветка 128
4689   Операция — #line 983 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4691   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
4692   Записывает в (yyval.type_qualifier).flags.q.in значение 1
4693   Записывает в (yyval.type_qualifier).flags.q.out значение 1
4695   Выходит из ближайшего цикла или switch — break;
4697   Ветка 129
4700   Операция — #line 989 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4702   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
4703   Записывает в (yyval.type_qualifier).flags.q.in значение 1
4704   Записывает в (yyval.type_qualifier).flags.q.out значение 1
4706   Выходит из ближайшего цикла или switch — break;
4708   Ветка 130
4711   Операция — #line 995 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4713   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
4714   Записывает в (yyval.type_qualifier).flags.q.in значение 1
4715   Записывает в (yyval.type_qualifier).flags.q.out значение 1
4717   Выходит из ближайшего цикла или switch — break;
4719   Ветка 131
4722   Операция — #line 1001 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4724   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
4725   Записывает в (yyval.type_qualifier).flags.q.gs_point значение 1
4727   Выходит из ближайшего цикла или switch — break;
4729   Ветка 132
4732   Операция — #line 1006 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4734   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
4735   Записывает в (yyval.type_qualifier).flags.q.gs_line значение 1
4737   Выходит из ближайшего цикла или switch — break;
4739   Ветка 133
4742   Операция — #line 1011 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4744   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
4745   Записывает в (yyval.type_qualifier).flags.q.gs_triangle значение 1
4747   Выходит из ближайшего цикла или switch — break;
4749   Ветка 134
4752   Операция — #line 1016 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4754   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
4755   Записывает в (yyval.type_qualifier).flags.q.gs_lineadj значение 1
4757   Выходит из ближайшего цикла или switch — break;
4759   Ветка 135
4762   Операция — #line 1021 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4764   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
4765   Записывает в (yyval.type_qualifier).flags.q.gs_triangleadj значение 1
4767   Выходит из ближайшего цикла или switch — break;
4769   Ветка 138
4772   Операция — #line 1034 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4774   Объявляет — void *ctx = state;
4775   Объявляет — ast_declaration *decl = new(ctx) ast_declaration((yyvsp[(3) - (3)].identifier), false, NULL, NULL);
4776   Вызывает decl->set_location(yylloc)
4778   Записывает в (yyval.declarator_list) значение (yyvsp[(1) - (3)].declarator_list)
4779   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4780   Вызывает state->symbols->add_variable(new(state) ir_variable(NULL, (yyvsp[(3) - (3)].identifier), ir_var_auto))
4782   Выходит из ближайшего цикла или switch — break;
4784   Ветка 139
4787   Операция — #line 1044 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4789   Объявляет — void *ctx = state;
4790   Объявляет — ast_declaration *decl = new(ctx) ast_declaration((yyvsp[(3) - (5)].identifier), true, NULL, NULL);
4791   Вызывает decl->set_location(yylloc)
4793   Записывает в (yyval.declarator_list) значение (yyvsp[(1) - (5)].declarator_list)
4794   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4795   Вызывает state->symbols->add_variable(new(state) ir_variable(NULL, (yyvsp[(3) - (5)].identifier), ir_var_auto))
4797   Выходит из ближайшего цикла или switch — break;
4799   Ветка 140
4802   Операция — #line 1054 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4804   Объявляет — void *ctx = state;
4805   Объявляет — ast_declaration *decl = (yyvsp[(3) - (3)].declaration);
4807   Записывает в (yyval.declarator_list) значение (yyvsp[(1) - (3)].declarator_list)
4808   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4809   Вызывает state->symbols->add_variable(new(state) ir_variable(NULL, (yyvsp[(3) - (3)].declaration)->identifier, ir_var_auto))
4811   Выходит из ближайшего цикла или switch — break;
4813   Ветка 141
4816   Операция — #line 1063 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4818   Объявляет — void *ctx = state;
4819   Объявляет — ast_declaration *decl = new(ctx) ast_declaration((yyvsp[(3) - (7)].identifier), true, NULL, (yyvsp[(7) - (7)].expression));
4820   Вызывает decl->set_location(yylloc)
4822   Записывает в (yyval.declarator_list) значение (yyvsp[(1) - (7)].declarator_list)
4823   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4824   Вызывает state->symbols->add_variable(new(state) ir_variable(NULL, (yyvsp[(3) - (7)].identifier), ir_var_auto))
4826   Выходит из ближайшего цикла или switch — break;
4828   Ветка 142
4831   Операция — #line 1073 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4833   Объявляет — void *ctx = state;
4834   Объявляет — ast_declaration *decl = (yyvsp[(3) - (5)].declaration);
4835   Вызывает decl->set_location(yylloc)
4837   Записывает в (yyval.declarator_list) значение (yyvsp[(1) - (5)].declarator_list)
4838   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4839   Вызывает state->symbols->add_variable(new(state) ir_variable(NULL, (yyvsp[(3) - (5)].declaration)->identifier, ir_var_auto))
4841   Выходит из ближайшего цикла или switch — break;
4843   Ветка 143
4846   Операция — #line 1083 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4848   Объявляет — void *ctx = state;
4849   Объявляет — ast_declaration *decl = new(ctx) ast_declaration((yyvsp[(3) - (5)].identifier), false, NULL, (yyvsp[(5) - (5)].expression));
4850   Вызывает decl->set_location(yylloc)
4852   Записывает в (yyval.declarator_list) значение (yyvsp[(1) - (5)].declarator_list)
4853   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4854   Вызывает state->symbols->add_variable(new(state) ir_variable(NULL, (yyvsp[(3) - (5)].identifier), ir_var_auto))
4856   Выходит из ближайшего цикла или switch — break;
4858   Ветка 144
4861   Операция — #line 1097 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4863   Объявляет — void *ctx = state;
4865   Записывает в (yyval.declarator_list) значение new(ctx) ast_declarator_list((yyvsp[(1) - (1)].fully_specified_type))
4866   Вызывает (yyval.declarator_list)->set_location(yylloc)
4868   Выходит из ближайшего цикла или switch — break;
4870   Ветка 145
4873   Операция — #line 1104 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4875   Объявляет — void *ctx = state;
4876   Объявляет — ast_declaration *decl = new(ctx) ast_declaration((yyvsp[(2) - (2)].identifier), false, NULL, NULL);
4878   Записывает в (yyval.declarator_list) значение new(ctx) ast_declarator_list((yyvsp[(1) - (2)].fully_specified_type))
4879   Вызывает (yyval.declarator_list)->set_location(yylloc)
4880   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4882   Выходит из ближайшего цикла или switch — break;
4884   Ветка 146
4887   Операция — #line 1113 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4889   Объявляет — void *ctx = state;
4890   Объявляет — ast_declaration *decl = new(ctx) ast_declaration((yyvsp[(2) - (4)].identifier), true, NULL, NULL);
4892   Записывает в (yyval.declarator_list) значение new(ctx) ast_declarator_list((yyvsp[(1) - (4)].fully_specified_type))
4893   Вызывает (yyval.declarator_list)->set_location(yylloc)
4894   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4896   Выходит из ближайшего цикла или switch — break;
4898   Ветка 147
4901   Операция — #line 1122 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4903   Объявляет — void *ctx = state;
4904   Объявляет — ast_declaration *decl = (yyvsp[(2) - (2)].declaration);
4906   Записывает в (yyval.declarator_list) значение new(ctx) ast_declarator_list((yyvsp[(1) - (2)].fully_specified_type))
4907   Вызывает (yyval.declarator_list)->set_location(yylloc)
4908   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4910   Выходит из ближайшего цикла или switch — break;
4912   Ветка 148
4915   Операция — #line 1131 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4917   Объявляет — void *ctx = state;
4918   Объявляет — ast_declaration *decl = new(ctx) ast_declaration((yyvsp[(2) - (6)].identifier), true, NULL, (yyvsp[(6) - (6)].expression));
4920   Записывает в (yyval.declarator_list) значение new(ctx) ast_declarator_list((yyvsp[(1) - (6)].fully_specified_type))
4921   Вызывает (yyval.declarator_list)->set_location(yylloc)
4922   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4924   Выходит из ближайшего цикла или switch — break;
4926   Ветка 149
4929   Операция — #line 1140 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4931   Объявляет — void *ctx = state;
4932   Объявляет — ast_declaration *decl = (yyvsp[(2) - (4)].declaration);
4933   Записывает в decl->initializer значение (yyvsp[(4) - (4)].expression)
4935   Записывает в (yyval.declarator_list) значение new(ctx) ast_declarator_list((yyvsp[(1) - (4)].fully_specified_type))
4936   Вызывает (yyval.declarator_list)->set_location(yylloc)
4937   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4939   Выходит из ближайшего цикла или switch — break;
4941   Ветка 150
4944   Операция — #line 1150 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4946   Объявляет — void *ctx = state;
4947   Объявляет — ast_declaration *decl = new(ctx) ast_declaration((yyvsp[(2) - (4)].identifier), false, NULL, (yyvsp[(4) - (4)].expression));
4949   Записывает в (yyval.declarator_list) значение new(ctx) ast_declarator_list((yyvsp[(1) - (4)].fully_specified_type))
4950   Вызывает (yyval.declarator_list)->set_location(yylloc)
4951   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4953   Выходит из ближайшего цикла или switch — break;
4955   Ветка 151
4958   Операция — #line 1159 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4960   Объявляет — void *ctx = state;
4961   Объявляет — ast_declaration *decl = new(ctx) ast_declaration((yyvsp[(2) - (2)].identifier), false, NULL, NULL);
4963   Записывает в (yyval.declarator_list) значение new(ctx) ast_declarator_list(NULL)
4964   Вызывает (yyval.declarator_list)->set_location(yylloc)
4965   Записывает в (yyval.declarator_list)->invariant значение true
4967   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4969   Выходит из ближайшего цикла или switch — break;
4971   Ветка 152
4974   Операция — #line 1173 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4976   Объявляет — void *ctx = state;
4977   Объявляет — ast_declaration *decl = new(ctx) ast_declaration((yyvsp[(3) - (4)].identifier), false, NULL, NULL);
4979   Записывает в (yyval.declarator_list) значение new(ctx) ast_declarator_list((yyvsp[(2) - (4)].fully_specified_type))
4980   Вызывает (yyval.declarator_list)->set_location(yylloc)
4981   Записывает в (yyval.declarator_list)->is_typedef значение 1
4982   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4983   Вызывает state->symbols->add_type((yyvsp[(3) - (4)].identifier), glsl_type::void_type)
4985   Выходит из ближайшего цикла или switch — break;
4987   Ветка 153
4990   Операция — #line 1184 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
4992   Объявляет — void *ctx = state;
4993   Объявляет — ast_declaration *decl = new(ctx) ast_declaration((yyvsp[(3) - (6)].identifier), true, NULL, NULL);
4995   Записывает в (yyval.declarator_list) значение new(ctx) ast_declarator_list((yyvsp[(2) - (6)].fully_specified_type))
4996   Вызывает (yyval.declarator_list)->set_location(yylloc)
4997   Записывает в (yyval.declarator_list)->is_typedef значение 1
4998   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
4999   Вызывает state->symbols->add_type((yyvsp[(3) - (6)].identifier), glsl_type::void_type)
5001   Выходит из ближайшего цикла или switch — break;
5003   Ветка 154
5006   Операция — #line 1195 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5008   Объявляет — void *ctx = state;
5009   Объявляет — ast_declaration *decl = (yyvsp[(3) - (4)].declaration);
5011   Записывает в (yyval.declarator_list) значение new(ctx) ast_declarator_list((yyvsp[(2) - (4)].fully_specified_type))
5012   Вызывает (yyval.declarator_list)->set_location(yylloc)
5013   Записывает в (yyval.declarator_list)->is_typedef значение 1
5014   Вызывает (yyval.declarator_list)->declarations.push_tail(&decl->link)
5015   Вызывает state->symbols->add_type((yyvsp[(3) - (4)].declaration)->identifier, glsl_type::void_type)
5017   Выходит из ближайшего цикла или switch — break;
5019   Ветка 155
5022   Операция — #line 1209 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5024   Объявляет — void *ctx = state;
5025   Записывает в (yyval.fully_specified_type) значение new(ctx) ast_fully_specified_type()
5026   Вызывает (yyval.fully_specified_type)->set_location(yylloc)
5027   Записывает в (yyval.fully_specified_type)->specifier значение (yyvsp[(1) - (1)].type_specifier)
5029   Выходит из ближайшего цикла или switch — break;
5031   Ветка 156
5034   Операция — #line 1216 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5036   Объявляет — void *ctx = state;
5037   Записывает в (yyval.fully_specified_type) значение new(ctx) ast_fully_specified_type()
5038   Вызывает (yyval.fully_specified_type)->set_location(yylloc)
5039   Записывает в (yyval.fully_specified_type)->qualifier значение (yyvsp[(1) - (2)].type_qualifier)
5040   Записывает в (yyval.fully_specified_type)->specifier значение (yyvsp[(2) - (2)].type_specifier)
5042   Выходит из ближайшего цикла или switch — break;
5044   Ветка 157
5047   Операция — #line 1227 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5049   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5050   Записывает в (yyval.type_qualifier).flags.q.smooth значение 1
5052   Выходит из ближайшего цикла или switch — break;
5054   Ветка 158
5057   Операция — #line 1232 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5059   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5060   Записывает в (yyval.type_qualifier).flags.q.flat значение 1
5062   Выходит из ближайшего цикла или switch — break;
5064   Ветка 159
5067   Операция — #line 1237 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5069   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5070   Записывает в (yyval.type_qualifier).flags.q.noperspective значение 1
5072   Выходит из ближайшего цикла или switch — break;
5074   Ветка 161
5077   Операция — #line 1246 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5079   Записывает в (yyval.type_qualifier) значение (yyvsp[(2) - (2)].type_qualifier)
5080   Записывает в (yyval.type_qualifier).flags.q.centroid значение 1
5082   Выходит из ближайшего цикла или switch — break;
5084   Ветка 162
5087   Операция — #line 1251 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5089   Записывает в (yyval.type_qualifier) значение (yyvsp[(1) - (2)].type_qualifier)
5090   Записывает в (yyval.type_qualifier).flags.q.centroid значение 1
5092   Выходит из ближайшего цикла или switch — break;
5094   Ветка 163
5097   Операция — #line 1256 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5099   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5100   Записывает в (yyval.type_qualifier).flags.q.centroid значение 1
5102   Выходит из ближайшего цикла или switch — break;
5104   Ветка 164
5107   Операция — #line 1261 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5109   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5110   Записывает в (yyval.type_qualifier).flags.q.constant значение 1
5112   Выходит из ближайшего цикла или switch — break;
5114   Ветка 165
5117   Операция — #line 1266 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5119   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5120   Записывает в (yyval.type_qualifier).flags.q.uniform значение 1
5122   Выходит из ближайшего цикла или switch — break;
5124   Ветка 166
5127   Операция — #line 1271 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5129   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5130   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5132   Выходит из ближайшего цикла или switch — break;
5134   Ветка 169
5137   Операция — #line 1281 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5139   Записывает в (yyval.type_qualifier) значение (yyvsp[(1) - (2)].type_qualifier)
5140   Обновляет (yyval.type_qualifier).flags.i операцией |= с (yyvsp[(2) - (2)].type_qualifier).flags.i
5142   Выходит из ближайшего цикла или switch — break;
5144   Ветка 170
5147   Операция — #line 1286 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5149   Записывает в (yyval.type_qualifier) значение (yyvsp[(2) - (2)].type_qualifier)
5150   Записывает в (yyval.type_qualifier).flags.q.invariant значение 1
5152   Выходит из ближайшего цикла или switch — break;
5154   Ветка 171
5157   Операция — #line 1291 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5159   Записывает в (yyval.type_qualifier) значение (yyvsp[(2) - (3)].type_qualifier)
5160   Обновляет (yyval.type_qualifier).flags.i операцией |= с (yyvsp[(3) - (3)].type_qualifier).flags.i
5161   Записывает в (yyval.type_qualifier).flags.q.invariant значение 1
5163   Выходит из ближайшего цикла или switch — break;
5165   Ветка 172
5168   Операция — #line 1297 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5170   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5171   Записывает в (yyval.type_qualifier).flags.q.invariant значение 1
5173   Выходит из ближайшего цикла или switch — break;
5175   Ветка 173
5178   Операция — #line 1302 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5180   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5181   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5183   Выходит из ближайшего цикла или switch — break;
5185   Ветка 174
5188   Операция — #line 1307 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5190   Записывает в (yyval.type_qualifier) значение (yyvsp[(2) - (2)].type_qualifier)
5191   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5193   Выходит из ближайшего цикла или switch — break;
5195   Ветка 175
5198   Операция — #line 1312 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5200   Записывает в (yyval.type_qualifier) значение (yyvsp[(2) - (2)].type_qualifier)
5201   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5203   Выходит из ближайшего цикла или switch — break;
5205   Ветка 176
5208   Операция — #line 1317 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5210   Записывает в (yyval.type_qualifier) значение (yyvsp[(2) - (3)].type_qualifier)
5211   Обновляет (yyval.type_qualifier).flags.i операцией |= с (yyvsp[(3) - (3)].type_qualifier).flags.i
5212   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5214   Выходит из ближайшего цикла или switch — break;
5216   Ветка 177
5219   Операция — #line 1323 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5221   Записывает в (yyval.type_qualifier) значение (yyvsp[(3) - (3)].type_qualifier)
5222   Записывает в (yyval.type_qualifier).flags.q.invariant значение 1
5223   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5225   Выходит из ближайшего цикла или switch — break;
5227   Ветка 178
5230   Операция — #line 1329 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5232   Записывает в (yyval.type_qualifier) значение (yyvsp[(3) - (4)].type_qualifier)
5233   Обновляет (yyval.type_qualifier).flags.i операцией |= с (yyvsp[(4) - (4)].type_qualifier).flags.i
5234   Записывает в (yyval.type_qualifier).flags.q.invariant значение 1
5235   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5237   Выходит из ближайшего цикла или switch — break;
5239   Ветка 179
5242   Операция — #line 1336 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5244   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5245   Записывает в (yyval.type_qualifier).flags.q.invariant значение 1
5246   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5248   Выходит из ближайшего цикла или switch — break;
5250   Ветка 180
5253   Операция — #line 1342 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5255   Записывает в (yyval.type_qualifier) значение (yyvsp[(1) - (2)].type_qualifier)
5256   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5258   Выходит из ближайшего цикла или switch — break;
5260   Ветка 181
5263   Операция — #line 1347 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5265   Записывает в (yyval.type_qualifier) значение (yyvsp[(1) - (2)].type_qualifier)
5266   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5268   Выходит из ближайшего цикла или switch — break;
5270   Ветка 182
5273   Операция — #line 1352 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5275   Записывает в (yyval.type_qualifier) значение (yyvsp[(1) - (3)].type_qualifier)
5276   Обновляет (yyval.type_qualifier).flags.i операцией |= с (yyvsp[(2) - (3)].type_qualifier).flags.i
5277   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5279   Выходит из ближайшего цикла или switch — break;
5281   Ветка 183
5284   Операция — #line 1358 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5286   Записывает в (yyval.type_qualifier) значение (yyvsp[(2) - (3)].type_qualifier)
5287   Записывает в (yyval.type_qualifier).flags.q.invariant значение 1
5288   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5290   Выходит из ближайшего цикла или switch — break;
5292   Ветка 184
5295   Операция — #line 1364 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5297   Записывает в (yyval.type_qualifier) значение (yyvsp[(2) - (4)].type_qualifier)
5298   Обновляет (yyval.type_qualifier).flags.i операцией |= с (yyvsp[(3) - (4)].type_qualifier).flags.i
5299   Записывает в (yyval.type_qualifier).flags.q.invariant значение 1
5300   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5302   Выходит из ближайшего цикла или switch — break;
5304   Ветка 185
5307   Операция — #line 1371 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5309   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5310   Записывает в (yyval.type_qualifier).flags.q.invariant значение 1
5311   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
5313   Выходит из ближайшего цикла или switch — break;
5315   Ветка 186
5318   Операция — #line 1380 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5320   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5321   Записывает в (yyval.type_qualifier).flags.q.constant значение 1
5323   Выходит из ближайшего цикла или switch — break;
5325   Ветка 187
5328   Операция — #line 1385 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5330   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5331   Записывает в (yyval.type_qualifier).flags.q.varying значение 1
5333   Выходит из ближайшего цикла или switch — break;
5335   Ветка 188
5338   Операция — #line 1390 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5340   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5341   Записывает в (yyval.type_qualifier).flags.q.centroid значение 1
5342   Записывает в (yyval.type_qualifier).flags.q.varying значение 1
5344   Выходит из ближайшего цикла или switch — break;
5346   Ветка 189
5349   Операция — #line 1396 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5351   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5352   Записывает в (yyval.type_qualifier).flags.q.in значение 1
5354   Выходит из ближайшего цикла или switch — break;
5356   Ветка 190
5359   Операция — #line 1401 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5361   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5362   Записывает в (yyval.type_qualifier).flags.q.out значение 1
5364   Выходит из ближайшего цикла или switch — break;
5366   Ветка 191
5369   Операция — #line 1406 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5371   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5372   Записывает в (yyval.type_qualifier).flags.q.centroid значение 1
5372   Записывает в (yyval.type_qualifier).flags.q.in значение 1
5374   Выходит из ближайшего цикла или switch — break;
5376   Ветка 192
5379   Операция — #line 1411 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5381   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5382   Записывает в (yyval.type_qualifier).flags.q.centroid значение 1
5382   Записывает в (yyval.type_qualifier).flags.q.out значение 1
5384   Выходит из ближайшего цикла или switch — break;
5386   Ветка 193
5389   Операция — #line 1416 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5391   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5392   Записывает в (yyval.type_qualifier).flags.q.uniform значение 1
5394   Выходит из ближайшего цикла или switch — break;
5396   Ветка 194
5399   Операция — #line 1421 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5401   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5402   Записывает в (yyval.type_qualifier).flags.q.row_major значение 1
5404   Выходит из ближайшего цикла или switch — break;
5406   Ветка 195
5409   Операция — #line 1426 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5411   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5412   Записывает в (yyval.type_qualifier).flags.q.column_major значение 1
5414   Выходит из ближайшего цикла или switch — break;
5416   Ветка 196
5419   Операция — #line 1431 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5421   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5422   Записывает в (yyval.type_qualifier).flags.q.is_static значение 1
5424   Выходит из ближайшего цикла или switch — break;
5426   Ветка 197
5429   Операция — #line 1436 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5431   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5432   Записывает в (yyval.type_qualifier).flags.q.constant значение 1
5433   Записывает в (yyval.type_qualifier).flags.q.is_static значение 1
5435   Выходит из ближайшего цикла или switch — break;
5437   Ветка 198
5440   Операция — #line 1442 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5442   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5443   Записывает в (yyval.type_qualifier).flags.q.constant значение 1
5444   Записывает в (yyval.type_qualifier).flags.q.is_static значение 1
5446   Выходит из ближайшего цикла или switch — break;
5448   Ветка 199
5451   Операция — #line 1448 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5453   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5454   Записывает в (yyval.type_qualifier).flags.q.coherent значение 1
5456   Выходит из ближайшего цикла или switch — break;
5458   Ветка 200
5461   Операция — #line 1453 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5463   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
5464   Записывает в (yyval.type_qualifier).flags.q.shared значение 1
5466   Выходит из ближайшего цикла или switch — break;
5468   Ветка 201
5471   Операция — #line 1461 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5473   Записывает в (yyval.type_specifier) значение (yyvsp[(1) - (1)].type_specifier)
5475   Выходит из ближайшего цикла или switch — break;
5477   Ветка 204
5480   Операция — #line 1473 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5482   Записывает в (yyval.type_specifier) значение (yyvsp[(1) - (3)].type_specifier)
5483   Записывает в (yyval.type_specifier)->is_array значение true
5484   Операция — (yyval.type_specifier)->is_unsized_array++
5486   Выходит из ближайшего цикла или switch — break;
5488   Ветка 205
5491   Операция — #line 1479 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5493   Записывает в (yyval.type_specifier) значение (yyvsp[(1) - (3)].type_specifier)
5494   Операция — (yyval.type_specifier)->is_unsized_array++
5496   Выходит из ближайшего цикла или switch — break;
5498   Ветка 206
5501   Операция — #line 1484 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5503   Записывает в (yyval.type_specifier) значение (yyvsp[(1) - (4)].type_specifier)
5504   Записывает в (yyval.type_specifier)->is_array значение true
5505   Записывает в (yyval.type_specifier)->array_size значение (yyvsp[(3) - (4)].expression)
5507   Выходит из ближайшего цикла или switch — break;
5509   Ветка 207
5512   Операция — #line 1490 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5514   Записывает в (yyval.type_specifier) значение (yyvsp[(1) - (4)].type_specifier)
5515   Записывает в (yyvsp[(3) - (4)].expression)->link.next значение &((yyval.type_specifier)->array_size->link)
5516   Записывает в (yyval.type_specifier)->array_size значение (yyvsp[(3) - (4)].expression)
5518   Выходит из ближайшего цикла или switch — break;
5520   Ветка 208
5523   Операция — #line 1499 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5525   Объявляет — void *ctx = state;
5526   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier((yyvsp[(1) - (1)].identifier))
5527   Вызывает (yyval.type_specifier)->set_location(yylloc)
5529   Выходит из ближайшего цикла или switch — break;
5531   Ветка 209
5534   Операция — #line 1505 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5536   Объявляет — void *ctx = state;
5537   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier((yyvsp[(1) - (1)].identifier),"vec4")
5538   Вызывает (yyval.type_specifier)->set_location(yylloc)
5540   Выходит из ближайшего цикла или switch — break;
5542   Ветка 210
5545   Операция — #line 1511 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5547   Объявляет — void *ctx = state;
5548   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier((yyvsp[(1) - (6)].identifier),(yyvsp[(3) - (6)].identifier))
5549   Записывает в (yyval.type_specifier)->texture_ms_num_samples значение (yyvsp[(5) - (6)].n)
5550   Вызывает (yyval.type_specifier)->set_location(yylloc)
5552   Выходит из ближайшего цикла или switch — break;
5554   Ветка 211
5557   Операция — #line 1518 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5559   Объявляет — void *ctx = state;
5560   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier((yyvsp[(1) - (4)].identifier),(yyvsp[(3) - (4)].identifier))
5561   Вызывает (yyval.type_specifier)->set_location(yylloc)
5563   Выходит из ближайшего цикла или switch — break;
5565   Ветка 212
5568   Операция — #line 1524 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5570   Объявляет — void *ctx = state;
5571   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier("StructuredBuffer",(yyvsp[(3) - (4)].identifier))
5572   Вызывает (yyval.type_specifier)->set_location(yylloc)
5574   Выходит из ближайшего цикла или switch — break;
5576   Ветка 213
5579   Операция — #line 1530 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5581   Объявляет — void *ctx = state;
5582   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier("StructuredBuffer",(yyvsp[(3) - (4)].struct_specifier))
5583   Вызывает (yyval.type_specifier)->set_location(yylloc)
5585   Выходит из ближайшего цикла или switch — break;
5587   Ветка 214
5590   Операция — #line 1536 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5592   Объявляет — void *ctx = state;
5593   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier("StructuredBuffer",(yyvsp[(3) - (4)].identifier))
5594   Вызывает (yyval.type_specifier)->set_location(yylloc)
5596   Выходит из ближайшего цикла или switch — break;
5598   Ветка 215
5601   Операция — #line 1542 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5603   Объявляет — void *ctx = state;
5604   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier("RWStructuredBuffer",(yyvsp[(3) - (4)].identifier))
5605   Вызывает (yyval.type_specifier)->set_location(yylloc)
5607   Выходит из ближайшего цикла или switch — break;
5609   Ветка 216
5612   Операция — #line 1548 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5614   Объявляет — void *ctx = state;
5615   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier("RWStructuredBuffer",(yyvsp[(3) - (4)].struct_specifier))
5616   Вызывает (yyval.type_specifier)->set_location(yylloc)
5618   Выходит из ближайшего цикла или switch — break;
5620   Ветка 217
5623   Операция — #line 1554 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5625   Объявляет — void *ctx = state;
5626   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier("RWStructuredBuffer",(yyvsp[(3) - (4)].identifier))
5627   Вызывает (yyval.type_specifier)->set_location(yylloc)
5629   Выходит из ближайшего цикла или switch — break;
5631   Ветка 218
5634   Операция — #line 1560 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5636   Объявляет — void *ctx = state;
5637   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier((yyvsp[(1) - (4)].identifier),(yyvsp[(3) - (4)].identifier))
5638   Вызывает (yyval.type_specifier)->set_location(yylloc)
5640   Выходит из ближайшего цикла или switch — break;
5642   Ветка 219
5645   Операция — #line 1566 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5647   Объявляет — void *ctx = state;
5648   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier((yyvsp[(1) - (6)].identifier),(yyvsp[(3) - (6)].identifier))
5649   Вызывает (yyval.type_specifier)->set_location(yylloc)
5650   Записывает в (yyval.type_specifier)->patch_size значение (yyvsp[(5) - (6)].n)
5652   Выходит из ближайшего цикла или switch — break;
5654   Ветка 220
5657   Операция — #line 1573 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5659   Объявляет — void *ctx = state;
5660   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier((yyvsp[(1) - (6)].identifier),(yyvsp[(3) - (6)].identifier))
5661   Вызывает (yyval.type_specifier)->set_location(yylloc)
5662   Записывает в (yyval.type_specifier)->patch_size значение (yyvsp[(5) - (6)].n)
5664   Выходит из ближайшего цикла или switch — break;
5666   Ветка 221
5669   Операция — #line 1580 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5671   Объявляет — void *ctx = state;
5672   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier((yyvsp[(1) - (1)].struct_specifier))
5673   Вызывает (yyval.type_specifier)->set_location(yylloc)
5675   Выходит из ближайшего цикла или switch — break;
5677   Ветка 222
5680   Операция — #line 1586 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5682   Объявляет — void *ctx = state;
5683   Записывает в (yyval.type_specifier) значение new(ctx) ast_type_specifier((yyvsp[(1) - (1)].identifier))
5684   Вызывает (yyval.type_specifier)->set_location(yylloc)
5686   Выходит из ближайшего цикла или switch — break;
5688   Ветка 223
5691   Операция — #line 1594 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5692   Записывает в (yyval.identifier) значение "void"
5693   Выходит из ближайшего цикла или switch — break;
5695   Ветка 224
5698   Операция — #line 1595 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5699   Записывает в (yyval.identifier) значение "float"
5700   Выходит из ближайшего цикла или switch — break;
5702   Ветка 225
5705   Операция — #line 1596 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5706   Записывает в (yyval.identifier) значение "half"
5707   Выходит из ближайшего цикла или switch — break;
5709   Ветка 226
5712   Операция — #line 1597 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5713   Записывает в (yyval.identifier) значение "int"
5714   Выходит из ближайшего цикла или switch — break;
5716   Ветка 227
5719   Операция — #line 1598 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5720   Записывает в (yyval.identifier) значение "uint"
5721   Выходит из ближайшего цикла или switch — break;
5723   Ветка 228
5726   Операция — #line 1599 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5727   Записывает в (yyval.identifier) значение "bool"
5728   Выходит из ближайшего цикла или switch — break;
5730   Ветка 229
5733   Операция — #line 1600 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5734   Записывает в (yyval.identifier) значение "vec2"
5735   Выходит из ближайшего цикла или switch — break;
5737   Ветка 230
5740   Операция — #line 1601 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5741   Записывает в (yyval.identifier) значение "vec3"
5742   Выходит из ближайшего цикла или switch — break;
5744   Ветка 231
5747   Операция — #line 1602 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5748   Записывает в (yyval.identifier) значение "vec4"
5749   Выходит из ближайшего цикла или switch — break;
5751   Ветка 232
5754   Операция — #line 1603 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5755   Записывает в (yyval.identifier) значение "half2"
5756   Выходит из ближайшего цикла или switch — break;
5758   Ветка 233
5761   Операция — #line 1604 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5762   Записывает в (yyval.identifier) значение "half3"
5763   Выходит из ближайшего цикла или switch — break;
5765   Ветка 234
5768   Операция — #line 1605 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5769   Записывает в (yyval.identifier) значение "half4"
5770   Выходит из ближайшего цикла или switch — break;
5772   Ветка 235
5775   Операция — #line 1606 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5776   Записывает в (yyval.identifier) значение "bvec2"
5777   Выходит из ближайшего цикла или switch — break;
5779   Ветка 236
5782   Операция — #line 1607 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5783   Записывает в (yyval.identifier) значение "bvec3"
5784   Выходит из ближайшего цикла или switch — break;
5786   Ветка 237
5789   Операция — #line 1608 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5790   Записывает в (yyval.identifier) значение "bvec4"
5791   Выходит из ближайшего цикла или switch — break;
5793   Ветка 238
5796   Операция — #line 1609 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5797   Записывает в (yyval.identifier) значение "ivec2"
5798   Выходит из ближайшего цикла или switch — break;
5800   Ветка 239
5803   Операция — #line 1610 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5804   Записывает в (yyval.identifier) значение "ivec3"
5805   Выходит из ближайшего цикла или switch — break;
5807   Ветка 240
5810   Операция — #line 1611 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5811   Записывает в (yyval.identifier) значение "ivec4"
5812   Выходит из ближайшего цикла или switch — break;
5814   Ветка 241
5817   Операция — #line 1612 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5818   Записывает в (yyval.identifier) значение "uvec2"
5819   Выходит из ближайшего цикла или switch — break;
5821   Ветка 242
5824   Операция — #line 1613 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5825   Записывает в (yyval.identifier) значение "uvec3"
5826   Выходит из ближайшего цикла или switch — break;
5828   Ветка 243
5831   Операция — #line 1614 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5832   Записывает в (yyval.identifier) значение "uvec4"
5833   Выходит из ближайшего цикла или switch — break;
5835   Ветка 244
5838   Операция — #line 1615 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5839   Записывает в (yyval.identifier) значение "mat2"
5840   Выходит из ближайшего цикла или switch — break;
5842   Ветка 245
5845   Операция — #line 1616 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5846   Записывает в (yyval.identifier) значение "mat2x3"
5847   Выходит из ближайшего цикла или switch — break;
5849   Ветка 246
5852   Операция — #line 1617 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5853   Записывает в (yyval.identifier) значение "mat2x4"
5854   Выходит из ближайшего цикла или switch — break;
5856   Ветка 247
5859   Операция — #line 1618 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5860   Записывает в (yyval.identifier) значение "mat3x2"
5861   Выходит из ближайшего цикла или switch — break;
5863   Ветка 248
5866   Операция — #line 1619 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5867   Записывает в (yyval.identifier) значение "mat3"
5868   Выходит из ближайшего цикла или switch — break;
5870   Ветка 249
5873   Операция — #line 1620 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5874   Записывает в (yyval.identifier) значение "mat3x4"
5875   Выходит из ближайшего цикла или switch — break;
5877   Ветка 250
5880   Операция — #line 1621 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5881   Записывает в (yyval.identifier) значение "mat4x2"
5882   Выходит из ближайшего цикла или switch — break;
5884   Ветка 251
5887   Операция — #line 1622 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5888   Записывает в (yyval.identifier) значение "mat4x3"
5889   Выходит из ближайшего цикла или switch — break;
5891   Ветка 252
5894   Операция — #line 1623 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5895   Записывает в (yyval.identifier) значение "mat4"
5896   Выходит из ближайшего цикла или switch — break;
5898   Ветка 253
5901   Операция — #line 1624 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5902   Записывает в (yyval.identifier) значение "half2x2"
5903   Выходит из ближайшего цикла или switch — break;
5905   Ветка 254
5908   Операция — #line 1625 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5909   Записывает в (yyval.identifier) значение "half2x3"
5910   Выходит из ближайшего цикла или switch — break;
5912   Ветка 255
5915   Операция — #line 1626 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5916   Записывает в (yyval.identifier) значение "half2x4"
5917   Выходит из ближайшего цикла или switch — break;
5919   Ветка 256
5922   Операция — #line 1627 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5923   Записывает в (yyval.identifier) значение "half3x2"
5924   Выходит из ближайшего цикла или switch — break;
5926   Ветка 257
5929   Операция — #line 1628 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5930   Записывает в (yyval.identifier) значение "half3x3"
5931   Выходит из ближайшего цикла или switch — break;
5933   Ветка 258
5936   Операция — #line 1629 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5937   Записывает в (yyval.identifier) значение "half3x4"
5938   Выходит из ближайшего цикла или switch — break;
5940   Ветка 259
5943   Операция — #line 1630 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5944   Записывает в (yyval.identifier) значение "half4x2"
5945   Выходит из ближайшего цикла или switch — break;
5947   Ветка 260
5950   Операция — #line 1631 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5951   Записывает в (yyval.identifier) значение "half4x3"
5952   Выходит из ближайшего цикла или switch — break;
5954   Ветка 261
5957   Операция — #line 1632 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5958   Записывает в (yyval.identifier) значение "half4x4"
5959   Выходит из ближайшего цикла или switch — break;
5961   Ветка 262
5964   Операция — #line 1633 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5965   Записывает в (yyval.identifier) значение "samplerState"
5966   Выходит из ближайшего цикла или switch — break;
5968   Ветка 263
5971   Операция — #line 1634 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5972   Записывает в (yyval.identifier) значение "samplerComparisonState"
5973   Выходит из ближайшего цикла или switch — break;
5975   Ветка 264
5978   Операция — #line 1669 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5979   Записывает в (yyval.identifier) значение "Buffer"
5980   Выходит из ближайшего цикла или switch — break;
5982   Ветка 265
5985   Операция — #line 1670 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5986   Записывает в (yyval.identifier) значение "ByteAddressBuffer"
5987   Выходит из ближайшего цикла или switch — break;
5989   Ветка 266
5992   Операция — #line 1671 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
5993   Записывает в (yyval.identifier) значение "Texture1D"
5994   Выходит из ближайшего цикла или switch — break;
5996   Ветка 267
5999   Операция — #line 1672 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6000   Записывает в (yyval.identifier) значение "Texture1DArray"
6001   Выходит из ближайшего цикла или switch — break;
6003   Ветка 268
6006   Операция — #line 1673 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6007   Записывает в (yyval.identifier) значение "Texture2D"
6008   Выходит из ближайшего цикла или switch — break;
6010   Ветка 269
6013   Операция — #line 1674 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6014   Записывает в (yyval.identifier) значение "Texture2DArray"
6015   Выходит из ближайшего цикла или switch — break;
6017   Ветка 270
6020   Операция — #line 1675 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6021   Записывает в (yyval.identifier) значение "Texture2DMS"
6022   Выходит из ближайшего цикла или switch — break;
6024   Ветка 271
6027   Операция — #line 1676 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6028   Записывает в (yyval.identifier) значение "TextureExternal"
6029   Выходит из ближайшего цикла или switch — break;
6031   Ветка 272
6034   Операция — #line 1677 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6035   Записывает в (yyval.identifier) значение "Texture2DMSArray"
6036   Выходит из ближайшего цикла или switch — break;
6038   Ветка 273
6041   Операция — #line 1678 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6042   Записывает в (yyval.identifier) значение "Texture3D"
6043   Выходит из ближайшего цикла или switch — break;
6045   Ветка 274
6048   Операция — #line 1679 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6049   Записывает в (yyval.identifier) значение "TextureCube"
6050   Выходит из ближайшего цикла или switch — break;
6052   Ветка 275
6055   Операция — #line 1680 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6056   Записывает в (yyval.identifier) значение "TextureCubeArray"
6057   Выходит из ближайшего цикла или switch — break;
6059   Ветка 276
6062   Операция — #line 1681 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6063   Записывает в (yyval.identifier) значение "RWBuffer"
6064   Выходит из ближайшего цикла или switch — break;
6066   Ветка 277
6069   Операция — #line 1682 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6070   Записывает в (yyval.identifier) значение "RWByteAddressBuffer"
6071   Выходит из ближайшего цикла или switch — break;
6073   Ветка 278
6076   Операция — #line 1683 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6077   Записывает в (yyval.identifier) значение "RWTexture1D"
6078   Выходит из ближайшего цикла или switch — break;
6080   Ветка 279
6083   Операция — #line 1684 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6084   Записывает в (yyval.identifier) значение "RWTexture1DArray"
6085   Выходит из ближайшего цикла или switch — break;
6087   Ветка 280
6090   Операция — #line 1685 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6091   Записывает в (yyval.identifier) значение "RWTexture2D"
6092   Выходит из ближайшего цикла или switch — break;
6094   Ветка 281
6097   Операция — #line 1686 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6098   Записывает в (yyval.identifier) значение "RWTexture2DArray"
6099   Выходит из ближайшего цикла или switch — break;
6101   Ветка 282
6104   Операция — #line 1687 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6105   Записывает в (yyval.identifier) значение "RWTexture3D"
6106   Выходит из ближайшего цикла или switch — break;
6108   Ветка 283
6111   Операция — #line 1691 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6112   Записывает в (yyval.identifier) значение "PointStream"
6113   Выходит из ближайшего цикла или switch — break;
6115   Ветка 284
6118   Операция — #line 1692 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6119   Записывает в (yyval.identifier) значение "LineStream"
6120   Выходит из ближайшего цикла или switch — break;
6122   Ветка 285
6125   Операция — #line 1693 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6126   Записывает в (yyval.identifier) значение "TriangleStream"
6127   Выходит из ближайшего цикла или switch — break;
6129   Ветка 286
6132   Операция — #line 1697 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6133   Записывает в (yyval.identifier) значение "InputPatch"
6134   Выходит из ближайшего цикла или switch — break;
6136   Ветка 287
6139   Операция — #line 1701 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6140   Записывает в (yyval.identifier) значение "OutputPatch"
6141   Выходит из ближайшего цикла или switch — break;
6143   Ветка 288
6146   Операция — #line 1706 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6148   Объявляет — void *ctx = state;
6149   Записывает в (yyval.struct_specifier) значение new(ctx) ast_struct_specifier((yyvsp[(2) - (5)].identifier), (yyvsp[(4) - (5)].node))
6150   Вызывает (yyval.struct_specifier)->set_location(yylloc)
6151   Вызывает state->symbols->add_type((yyvsp[(2) - (5)].identifier), glsl_type::void_type)
6153   Выходит из ближайшего цикла или switch — break;
6155   Ветка 289
6158   Операция — #line 1713 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6160   Объявляет — void *ctx = state;
6161   Записывает в (yyval.struct_specifier) значение new(ctx) ast_struct_specifier((yyvsp[(2) - (7)].identifier), (yyvsp[(4) - (7)].identifier), (yyvsp[(6) - (7)].node))
6162   Вызывает (yyval.struct_specifier)->set_location(yylloc)
6163   Вызывает state->symbols->add_type((yyvsp[(2) - (7)].identifier), glsl_type::void_type)
6165   Выходит из ближайшего цикла или switch — break;
6167   Ветка 290
6170   Операция — #line 1720 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6172   Объявляет — void *ctx = state;
6173   Записывает в (yyval.struct_specifier) значение new(ctx) ast_struct_specifier(NULL, (yyvsp[(3) - (4)].node))
6174   Вызывает (yyval.struct_specifier)->set_location(yylloc)
6176   Выходит из ближайшего цикла или switch — break;
6178   Ветка 291
6181   Операция — #line 1726 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6183   Объявляет — void *ctx = state;
6184   Записывает в (yyval.struct_specifier) значение new(ctx) ast_struct_specifier((yyvsp[(2) - (4)].identifier),NULL)
6185   Вызывает (yyval.struct_specifier)->set_location(yylloc)
6186   Вызывает state->symbols->add_type((yyvsp[(2) - (4)].identifier), glsl_type::void_type)
6188   Выходит из ближайшего цикла или switch — break;
6190   Ветка 292
6193   Операция — #line 1733 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6195   Объявляет — void *ctx = state;
6196   Записывает в (yyval.struct_specifier) значение new(ctx) ast_struct_specifier((yyvsp[(2) - (6)].identifier), (yyvsp[(4) - (6)].identifier), NULL)
6197   Вызывает (yyval.struct_specifier)->set_location(yylloc)
6198   Вызывает state->symbols->add_type((yyvsp[(2) - (6)].identifier), glsl_type::void_type)
6200   Выходит из ближайшего цикла или switch — break;
6202   Ветка 293
6205   Операция — #line 1740 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6207   Объявляет — void *ctx = state;
6208   Записывает в (yyval.struct_specifier) значение new(ctx) ast_struct_specifier(NULL,NULL)
6209   Вызывает (yyval.struct_specifier)->set_location(yylloc)
6211   Выходит из ближайшего цикла или switch — break;
6213   Ветка 294
6216   Операция — #line 1749 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6218   Объявляет — void *ctx = state;
6219   Записывает в (yyval.node) значение new(ctx) ast_cbuffer_declaration((yyvsp[(2) - (5)].identifier), (yyvsp[(4) - (5)].node))
6220   Вызывает (yyval.node)->set_location(yylloc)
6222   Выходит из ближайшего цикла или switch — break;
6224   Ветка 295
6227   Операция — #line 1755 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6230   Записывает в (yyval.node) значение NULL
6232   Выходит из ближайшего цикла или switch — break;
6234   Ветка 296
6237   Операция — #line 1763 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6239   Записывает в (yyval.node) значение (ast_node *) (yyvsp[(1) - (1)].declarator_list)
6240   Вызывает (yyvsp[(1) - (1)].declarator_list)->link.self_link()
6242   Выходит из ближайшего цикла или switch — break;
6244   Ветка 297
6247   Операция — #line 1768 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6249   Записывает в (yyval.node) значение (ast_node *) (yyvsp[(1) - (2)].node)
6250   Вызывает (yyval.node)->link.insert_before(& (yyvsp[(2) - (2)].declarator_list)->link)
6252   Выходит из ближайшего цикла или switch — break;
6254   Ветка 298
6257   Операция — #line 1776 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6259   Объявляет — void *ctx = state;
6260   Записывает в (yyval.declarator_list) значение new(ctx) ast_declarator_list((yyvsp[(1) - (3)].fully_specified_type))
6261   Вызывает (yyval.declarator_list)->set_location(yylloc)
6262   Вызывает (yyval.declarator_list)->declarations.push_degenerate_list_at_head(& (yyvsp[(2) - (3)].declaration)->link)
6264   Выходит из ближайшего цикла или switch — break;
6266   Ветка 299
6269   Операция — #line 1786 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6271   Объявляет — void *ctx = state;
6272   Записывает в (yyval.fully_specified_type) значение new(ctx) ast_fully_specified_type()
6273   Вызывает (yyval.fully_specified_type)->set_location(yylloc)
6274   Записывает в (yyval.fully_specified_type)->specifier значение (yyvsp[(1) - (1)].type_specifier)
6276   Выходит из ближайшего цикла или switch — break;
6278   Ветка 300
6281   Операция — #line 1793 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6283   Объявляет — void *ctx = state;
6284   Записывает в (yyval.fully_specified_type) значение new(ctx) ast_fully_specified_type()
6285   Вызывает (yyval.fully_specified_type)->set_location(yylloc)
6286   Записывает в (yyval.fully_specified_type)->specifier значение (yyvsp[(2) - (2)].type_specifier)
6287   Записывает в (yyval.fully_specified_type)->qualifier значение (yyvsp[(1) - (2)].type_qualifier)
6289   Выходит из ближайшего цикла или switch — break;
6291   Ветка 302
6294   Операция — #line 1805 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6296   Записывает в (yyval.type_qualifier) значение (yyvsp[(2) - (2)].type_qualifier)
6297   Записывает в (yyval.type_qualifier).flags.q.centroid значение 1
6299   Выходит из ближайшего цикла или switch — break;
6301   Ветка 303
6304   Операция — #line 1810 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6306   Записывает в (yyval.type_qualifier) значение (yyvsp[(1) - (2)].type_qualifier)
6307   Записывает в (yyval.type_qualifier).flags.q.centroid значение 1
6309   Выходит из ближайшего цикла или switch — break;
6311   Ветка 304
6314   Операция — #line 1815 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6316   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
6317   Записывает в (yyval.type_qualifier).flags.q.centroid значение 1
6319   Выходит из ближайшего цикла или switch — break;
6321   Ветка 305
6324   Операция — #line 1820 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6326   Вызывает memset(& (yyval.type_qualifier), 0, sizeof((yyval.type_qualifier)))
6327   Записывает в (yyval.type_qualifier).flags.q.precise значение 1
6329   Выходит из ближайшего цикла или switch — break;
6331   Ветка 306
6334   Операция — #line 1828 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6336   Записывает в (yyval.declaration) значение (yyvsp[(1) - (1)].declaration)
6337   Вызывает (yyvsp[(1) - (1)].declaration)->link.self_link()
6339   Выходит из ближайшего цикла или switch — break;
6341   Ветка 307
6344   Операция — #line 1833 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6346   Записывает в (yyval.declaration) значение (yyvsp[(1) - (3)].declaration)
6347   Вызывает (yyval.declaration)->link.insert_before(& (yyvsp[(3) - (3)].declaration)->link)
6349   Выходит из ближайшего цикла или switch — break;
6351   Ветка 308
6354   Операция — #line 1841 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6356   Объявляет — void *ctx = state;
6357   Записывает в (yyval.declaration) значение new(ctx) ast_declaration((yyvsp[(1) - (2)].identifier), false, NULL, NULL)
6358   Вызывает (yyval.declaration)->set_location(yylloc)
6359   Вызывает state->symbols->add_variable(new(state) ir_variable(NULL, (yyvsp[(1) - (2)].identifier), ir_var_auto))
6361   Выходит из ближайшего цикла или switch — break;
6363   Ветка 309
6366   Операция — #line 1848 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6368   Объявляет — void *ctx = state;
6369   Записывает в (yyval.declaration) значение (yyvsp[(1) - (1)].declaration)
6371   Выходит из ближайшего цикла или switch — break;
6373   Ветка 310
6376   Операция — #line 1853 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6378   Объявляет — void *ctx = state;
6379   Записывает в (yyval.declaration) значение new(ctx) ast_declaration((yyvsp[(1) - (3)].identifier), false, NULL, NULL)
6380   Вызывает (yyval.declaration)->set_location(yylloc)
6381   Записывает в (yyval.declaration)->semantic значение (yyvsp[(3) - (3)].identifier)
6382   Вызывает state->symbols->add_variable(new(state) ir_variable(NULL, (yyvsp[(1) - (3)].identifier), ir_var_auto))
6384   Выходит из ближайшего цикла или switch — break;
6386   Ветка 311
6389   Операция — #line 1861 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6391   Объявляет — void *ctx = state;
6392   Записывает в (yyval.declaration) значение new(ctx) ast_declaration((yyvsp[(1) - (6)].identifier), true, (yyvsp[(3) - (6)].expression), NULL)
6393   Вызывает (yyval.declaration)->set_location(yylloc)
6394   Записывает в (yyval.declaration)->semantic значение (yyvsp[(6) - (6)].identifier)
6396   Выходит из ближайшего цикла или switch — break;
6398   Ветка 312
6401   Операция — #line 1871 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6403   Объявляет — void *ctx = state;
6404   Записывает в (yyval.declaration) значение new(ctx) ast_declaration((yyvsp[(1) - (4)].identifier), true, (yyvsp[(3) - (4)].expression), NULL)
6405   Вызывает (yyval.declaration)->set_location(yylloc)
6407   Выходит из ближайшего цикла или switch — break;
6409   Ветка 313
6412   Операция — #line 1877 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6414   Объявляет — void *ctx = state;
6415   Записывает в (yyval.declaration) значение (yyvsp[(1) - (4)].declaration)
6416   Записывает в (yyvsp[(3) - (4)].expression)->link.next значение &((yyval.declaration)->array_size->link)
6417   Записывает в (yyval.declaration)->array_size значение (yyvsp[(3) - (4)].expression)
6419   Выходит из ближайшего цикла или switch — break;
6421   Ветка 315
6424   Операция — #line 1887 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6426   Объявляет — void *ctx = state;
6427   Записывает в (yyval.expression) значение new(ctx) ast_initializer_list_expression()
6428   Вызывает (yyval.expression)->expressions.push_degenerate_list_at_head(& (yyvsp[(2) - (3)].expression)->link)
6430   Выходит из ближайшего цикла или switch — break;
6432   Ветка 316
6435   Операция — #line 1896 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6437   Записывает в (yyval.expression) значение (yyvsp[(1) - (1)].expression)
6438   Вызывает (yyval.expression)->link.self_link()
6440   Выходит из ближайшего цикла или switch — break;
6442   Ветка 317
6445   Операция — #line 1901 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6447   Записывает в (yyval.expression) значение (yyvsp[(1) - (3)].expression)
6448   Вызывает (yyval.expression)->link.insert_before(& (yyvsp[(3) - (3)].expression)->link)
6450   Выходит из ближайшего цикла или switch — break;
6452   Ветка 318
6455   Операция — #line 1906 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6457   Записывает в (yyval.expression) значение (yyvsp[(1) - (2)].expression)
6459   Выходит из ближайшего цикла или switch — break;
6461   Ветка 320
6464   Операция — #line 1918 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6465   Записывает в (yyval.node) значение (ast_node *) (yyvsp[(1) - (1)].compound_statement)
6466   Выходит из ближайшего цикла или switch — break;
6468   Ветка 322
6471   Операция — #line 1921 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6473   Записывает в (yyval.node) значение (ast_node *) (yyvsp[(2) - (2)].compound_statement)
6474   Вызывает (yyval.node)->attributes.push_degenerate_list_at_head( & (yyvsp[(1) - (2)].attribute)->link)
6476   Выходит из ближайшего цикла или switch — break;
6478   Ветка 323
6481   Операция — #line 1926 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6483   Записывает в (yyval.node) значение (yyvsp[(2) - (2)].node)
6484   Вызывает (yyval.node)->attributes.push_degenerate_list_at_head( & (yyvsp[(1) - (2)].attribute)->link)
6486   Выходит из ближайшего цикла или switch — break;
6488   Ветка 330
6491   Операция — #line 1943 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6493   Объявляет — void *ctx = state;
6494   Записывает в (yyval.compound_statement) значение new(ctx) ast_compound_statement(true, NULL)
6495   Вызывает (yyval.compound_statement)->set_location(yylloc)
6497   Выходит из ближайшего цикла или switch — break;
6499   Ветка 331
6502   Операция — #line 1949 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6504   Вызывает state->symbols->push_scope()
6506   Выходит из ближайшего цикла или switch — break;
6508   Ветка 332
6511   Операция — #line 1953 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6513   Объявляет — void *ctx = state;
6514   Записывает в (yyval.compound_statement) значение new(ctx) ast_compound_statement(true, (yyvsp[(3) - (4)].node))
6515   Вызывает (yyval.compound_statement)->set_location(yylloc)
6516   Вызывает state->symbols->pop_scope()
6518   Выходит из ближайшего цикла или switch — break;
6520   Ветка 333
6523   Операция — #line 1962 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6524   Записывает в (yyval.node) значение (ast_node *) (yyvsp[(1) - (1)].compound_statement)
6525   Выходит из ближайшего цикла или switch — break;
6527   Ветка 335
6530   Операция — #line 1968 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6532   Объявляет — void *ctx = state;
6533   Записывает в (yyval.compound_statement) значение new(ctx) ast_compound_statement(false, NULL)
6534   Вызывает (yyval.compound_statement)->set_location(yylloc)
6536   Выходит из ближайшего цикла или switch — break;
6538   Ветка 336
6541   Операция — #line 1974 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6543   Объявляет — void *ctx = state;
6544   Записывает в (yyval.compound_statement) значение new(ctx) ast_compound_statement(false, (yyvsp[(2) - (3)].node))
6545   Вызывает (yyval.compound_statement)->set_location(yylloc)
6547   Выходит из ближайшего цикла или switch — break;
6549   Ветка 337
6552   Операция — #line 1983 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6554   Если ((yyvsp[(1) - (1)].node) == NULL)
6555     Вызывает _mesa_glsl_error(& (yylsp[(1) - (1)]), state, "<nil> statement\n")
6556     Вызывает check((yyvsp[(1) - (1)].node) != NULL)
6559   Записывает в (yyval.node) значение (yyvsp[(1) - (1)].node)
6560   Вызывает (yyval.node)->link.self_link()
6562   Выходит из ближайшего цикла или switch — break;
6564   Ветка 338
6567   Операция — #line 1993 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6569   Если ((yyvsp[(2) - (2)].node) == NULL)
6570     Вызывает _mesa_glsl_error(& (yylsp[(2) - (2)]), state, "<nil> statement\n")
6571     Вызывает check((yyvsp[(2) - (2)].node) != NULL)
6573   Записывает в (yyval.node) значение (yyvsp[(1) - (2)].node)
6574   Вызывает (yyval.node)->link.insert_before(& (yyvsp[(2) - (2)].node)->link)
6576   Выходит из ближайшего цикла или switch — break;
6578   Ветка 339
6581   Операция — #line 2005 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6583   Объявляет — void *ctx = state;
6584   Записывает в (yyval.node) значение new(ctx) ast_expression_statement(NULL)
6585   Вызывает (yyval.node)->set_location(yylloc)
6587   Выходит из ближайшего цикла или switch — break;
6589   Ветка 340
6592   Операция — #line 2011 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6594   Объявляет — void *ctx = state;
6595   Записывает в (yyval.node) значение new(ctx) ast_expression_statement((yyvsp[(1) - (2)].expression))
6596   Вызывает (yyval.node)->set_location(yylloc)
6598   Выходит из ближайшего цикла или switch — break;
6600   Ветка 341
6603   Операция — #line 2020 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6605   Записывает в (yyval.node) значение new(state) ast_selection_statement((yyvsp[(3) - (5)].expression), (yyvsp[(5) - (5)].selection_rest_statement).then_statement, (yyvsp[(5) - (5)].selection_rest_statement).else_statement)
6607   Вызывает (yyval.node)->set_location(yylloc)
6609   Выходит из ближайшего цикла или switch — break;
6611   Ветка 342
6614   Операция — #line 2029 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6616   Записывает в (yyval.selection_rest_statement).then_statement значение (yyvsp[(1) - (3)].node)
6617   Записывает в (yyval.selection_rest_statement).else_statement значение (yyvsp[(3) - (3)].node)
6619   Выходит из ближайшего цикла или switch — break;
6621   Ветка 343
6624   Операция — #line 2034 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6626   Записывает в (yyval.selection_rest_statement).then_statement значение (yyvsp[(1) - (1)].node)
6627   Записывает в (yyval.selection_rest_statement).else_statement значение NULL
6629   Выходит из ближайшего цикла или switch — break;
6631   Ветка 344
6634   Операция — #line 2042 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6636   Записывает в (yyval.node) значение (ast_node *) (yyvsp[(1) - (1)].expression)
6638   Выходит из ближайшего цикла или switch — break;
6640   Ветка 345
6643   Операция — #line 2046 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6645   Объявляет — void *ctx = state;
6646   Объявляет — ast_declaration *decl = new(ctx) ast_declaration((yyvsp[(2) - (4)].identifier), false, NULL, (yyvsp[(4) - (4)].expression));
6647   Объявляет — ast_declarator_list *declarator = new(ctx) ast_declarator_list((yyvsp[(1) - (4)].fully_specified_type));
6648   Вызывает decl->set_location(yylloc)
6649   Вызывает declarator->set_location(yylloc)
6651   Вызывает declarator->declarations.push_tail(&decl->link)
6652   Записывает в (yyval.node) значение declarator
6654   Выходит из ближайшего цикла или switch — break;
6656   Ветка 346
6659   Операция — #line 2064 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6661   Записывает в (yyval.node) значение new(state) ast_switch_statement((yyvsp[(3) - (5)].expression), (yyvsp[(5) - (5)].switch_body))
6662   Вызывает (yyval.node)->set_location(yylloc)
6664   Выходит из ближайшего цикла или switch — break;
6666   Ветка 347
6669   Операция — #line 2072 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6671   Записывает в (yyval.switch_body) значение new(state) ast_switch_body(NULL)
6672   Вызывает (yyval.switch_body)->set_location(yylloc)
6674   Выходит из ближайшего цикла или switch — break;
6676   Ветка 348
6679   Операция — #line 2077 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6681   Записывает в (yyval.switch_body) значение new(state) ast_switch_body((yyvsp[(2) - (3)].case_statement_list))
6682   Вызывает (yyval.switch_body)->set_location(yylloc)
6684   Выходит из ближайшего цикла или switch — break;
6686   Ветка 349
6689   Операция — #line 2085 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6691   Записывает в (yyval.case_label) значение new(state) ast_case_label((yyvsp[(2) - (3)].expression))
6692   Вызывает (yyval.case_label)->set_location(yylloc)
6694   Выходит из ближайшего цикла или switch — break;
6696   Ветка 350
6699   Операция — #line 2090 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6701   Записывает в (yyval.case_label) значение new(state) ast_case_label(NULL)
6702   Вызывает (yyval.case_label)->set_location(yylloc)
6704   Выходит из ближайшего цикла или switch — break;
6706   Ветка 351
6709   Операция — #line 2098 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6711   Объявляет — ast_case_label_list *labels = new(state) ast_case_label_list();
6713   Вызывает labels->labels.push_tail(& (yyvsp[(1) - (1)].case_label)->link)
6714   Записывает в (yyval.case_label_list) значение labels
6715   Вызывает (yyval.case_label_list)->set_location(yylloc)
6717   Выходит из ближайшего цикла или switch — break;
6719   Ветка 352
6722   Операция — #line 2106 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6724   Записывает в (yyval.case_label_list) значение (yyvsp[(1) - (2)].case_label_list)
6725   Вызывает (yyval.case_label_list)->labels.push_tail(& (yyvsp[(2) - (2)].case_label)->link)
6727   Выходит из ближайшего цикла или switch — break;
6729   Ветка 353
6732   Операция — #line 2114 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6734   Объявляет — ast_case_statement *stmts = new(state) ast_case_statement((yyvsp[(1) - (2)].case_label_list));
6735   Вызывает stmts->set_location(yylloc)
6737   Вызывает stmts->stmts.push_tail(& (yyvsp[(2) - (2)].node)->link)
6738   Записывает в (yyval.case_statement) значение stmts
6740   Выходит из ближайшего цикла или switch — break;
6742   Ветка 354
6745   Операция — #line 2122 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6747   Записывает в (yyval.case_statement) значение (yyvsp[(1) - (2)].case_statement)
6748   Вызывает (yyval.case_statement)->stmts.push_tail(& (yyvsp[(2) - (2)].node)->link)
6750   Выходит из ближайшего цикла или switch — break;
6752   Ветка 355
6755   Операция — #line 2130 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6757   Объявляет — ast_case_statement_list *cases= new(state) ast_case_statement_list();
6758   Вызывает cases->set_location(yylloc)
6760   Вызывает cases->cases.push_tail(& (yyvsp[(1) - (1)].case_statement)->link)
6761   Записывает в (yyval.case_statement_list) значение cases
6763   Выходит из ближайшего цикла или switch — break;
6765   Ветка 356
6768   Операция — #line 2138 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6770   Записывает в (yyval.case_statement_list) значение (yyvsp[(1) - (2)].case_statement_list)
6771   Вызывает (yyval.case_statement_list)->cases.push_tail(& (yyvsp[(2) - (2)].case_statement)->link)
6773   Выходит из ближайшего цикла или switch — break;
6775   Ветка 357
6778   Операция — #line 2146 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6780   Объявляет — void *ctx = state;
6781   Записывает в (yyval.node) значение new(ctx) ast_iteration_statement(ast_iteration_statement::ast_while, NULL, (yyvsp[(3) - (5)].node), NULL, (yyvsp[(5) - (5)].node))
6783   Вызывает (yyval.node)->set_location(yylloc)
6785   Выходит из ближайшего цикла или switch — break;
6787   Ветка 358
6790   Операция — #line 2153 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6792   Объявляет — void *ctx = state;
6793   Записывает в (yyval.node) значение new(ctx) ast_iteration_statement(ast_iteration_statement::ast_do_while, NULL, (yyvsp[(5) - (7)].expression), NULL, (yyvsp[(2) - (7)].node))
6795   Вызывает (yyval.node)->set_location(yylloc)
6797   Выходит из ближайшего цикла или switch — break;
6799   Ветка 359
6802   Операция — #line 2160 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6804   Объявляет — void *ctx = state;
6805   Записывает в (yyval.node) значение new(ctx) ast_iteration_statement(ast_iteration_statement::ast_for, (yyvsp[(3) - (6)].node), (yyvsp[(4) - (6)].for_rest_statement).cond, (yyvsp[(4) - (6)].for_rest_statement).rest, (yyvsp[(6) - (6)].node))
6807   Вызывает (yyval.node)->set_location(yylloc)
6809   Выходит из ближайшего цикла или switch — break;
6811   Ветка 363
6814   Операция — #line 2176 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6816   Записывает в (yyval.node) значение NULL
6818   Выходит из ближайшего цикла или switch — break;
6820   Ветка 364
6823   Операция — #line 2183 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6825   Записывает в (yyval.for_rest_statement).cond значение (yyvsp[(1) - (2)].node)
6826   Записывает в (yyval.for_rest_statement).rest значение NULL
6828   Выходит из ближайшего цикла или switch — break;
6830   Ветка 365
6833   Операция — #line 2188 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6835   Записывает в (yyval.for_rest_statement).cond значение (yyvsp[(1) - (3)].node)
6836   Записывает в (yyval.for_rest_statement).rest значение (yyvsp[(3) - (3)].expression)
6838   Выходит из ближайшего цикла или switch — break;
6840   Ветка 366
6843   Операция — #line 2197 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6845   Объявляет — void *ctx = state;
6846   Записывает в (yyval.node) значение new(ctx) ast_jump_statement(ast_jump_statement::ast_continue, NULL)
6847   Вызывает (yyval.node)->set_location(yylloc)
6849   Выходит из ближайшего цикла или switch — break;
6851   Ветка 367
6854   Операция — #line 2203 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6856   Объявляет — void *ctx = state;
6857   Записывает в (yyval.node) значение new(ctx) ast_jump_statement(ast_jump_statement::ast_break, NULL)
6858   Вызывает (yyval.node)->set_location(yylloc)
6860   Выходит из ближайшего цикла или switch — break;
6862   Ветка 368
6865   Операция — #line 2209 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6867   Объявляет — void *ctx = state;
6868   Записывает в (yyval.node) значение new(ctx) ast_jump_statement(ast_jump_statement::ast_return, NULL)
6869   Вызывает (yyval.node)->set_location(yylloc)
6871   Выходит из ближайшего цикла или switch — break;
6873   Ветка 369
6876   Операция — #line 2215 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6878   Объявляет — void *ctx = state;
6879   Записывает в (yyval.node) значение new(ctx) ast_jump_statement(ast_jump_statement::ast_return, (yyvsp[(2) - (3)].expression))
6880   Вызывает (yyval.node)->set_location(yylloc)
6882   Выходит из ближайшего цикла или switch — break;
6884   Ветка 370
6887   Операция — #line 2221 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6889   Объявляет — void *ctx = state;
6890   Записывает в (yyval.node) значение new(ctx) ast_jump_statement(ast_jump_statement::ast_discard, NULL)
6891   Вызывает (yyval.node)->set_location(yylloc)
6893   Выходит из ближайшего цикла или switch — break;
6895   Ветка 371
6898   Операция — #line 2229 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6899   Записывает в (yyval.node) значение (yyvsp[(1) - (1)].function_definition)
6900   Выходит из ближайшего цикла или switch — break;
6902   Ветка 372
6905   Операция — #line 2230 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6906   Записывает в (yyval.node) значение (yyvsp[(1) - (1)].node)
6907   Выходит из ближайшего цикла или switch — break;
6909   Ветка 373
6912   Операция — #line 2235 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6914   Объявляет — void *ctx = state;
6915   Записывает в (yyval.attribute_arg) значение new(ctx) ast_attribute_arg( (yyvsp[(1) - (1)].expression) )
6916   Вызывает (yyval.attribute_arg)->link.self_link()
6918   Выходит из ближайшего цикла или switch — break;
6920   Ветка 374
6923   Операция — #line 2241 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6925   Объявляет — void *ctx = state;
6926   Записывает в (yyval.attribute_arg) значение new(ctx) ast_attribute_arg( (yyvsp[(1) - (1)].string_literal) )
6927   Вызывает (yyval.attribute_arg)->link.self_link()
6929   Выходит из ближайшего цикла или switch — break;
6931   Ветка 375
6934   Операция — #line 2250 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6936   Записывает в (yyval.attribute_arg) значение (yyvsp[(1) - (1)].attribute_arg)
6938   Выходит из ближайшего цикла или switch — break;
6940   Ветка 376
6943   Операция — #line 2254 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6945   Записывает в (yyval.attribute_arg) значение (yyvsp[(1) - (3)].attribute_arg)
6946   Вызывает (yyval.attribute_arg)->link.insert_before( & (yyvsp[(3) - (3)].attribute_arg)->link)
6948   Выходит из ближайшего цикла или switch — break;
6950   Ветка 377
6953   Операция — #line 2262 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6955   Объявляет — void *ctx = state;
6956   Записывает в (yyval.attribute) значение new(ctx) ast_attribute( (yyvsp[(2) - (3)].identifier) )
6957   Вызывает (yyval.attribute)->link.self_link()
6959   Выходит из ближайшего цикла или switch — break;
6961   Ветка 378
6964   Операция — #line 2268 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6966   Объявляет — void *ctx = state;
6967   Записывает в (yyval.attribute) значение new(ctx) ast_attribute( (yyvsp[(2) - (3)].identifier) )
6968   Вызывает (yyval.attribute)->link.self_link()
6970   Выходит из ближайшего цикла или switch — break;
6972   Ветка 379
6975   Операция — #line 2274 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6977   Объявляет — void *ctx = state;
6978   Записывает в (yyval.attribute) значение new(ctx) ast_attribute( (yyvsp[(2) - (6)].identifier) )
6979   Вызывает (yyval.attribute)->link.self_link()
6980   Вызывает (yyval.attribute)->arguments.push_degenerate_list_at_head( & (yyvsp[(4) - (6)].attribute_arg)->link )
6982   Выходит из ближайшего цикла или switch — break;
6984   Ветка 380
6987   Операция — #line 2281 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
6989   Объявляет — void *ctx = state;
6990   Записывает в (yyval.attribute) значение new(ctx) ast_attribute( (yyvsp[(2) - (6)].identifier) )
6991   Вызывает (yyval.attribute)->link.self_link()
6992   Вызывает (yyval.attribute)->arguments.push_degenerate_list_at_head( & (yyvsp[(4) - (6)].attribute_arg)->link )
6994   Выходит из ближайшего цикла или switch — break;
6996   Ветка 381
6999   Операция — #line 2291 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
7001   Записывает в (yyval.attribute) значение (yyvsp[(1) - (2)].attribute)
7002   Вызывает (yyval.attribute)->link.insert_before( & (yyvsp[(2) - (2)].attribute)->link)
7004   Выходит из ближайшего цикла или switch — break;
7006   Ветка 382
7009   Операция — #line 2296 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
7011   Записывает в (yyval.attribute) значение (yyvsp[(1) - (1)].attribute)
7013   Выходит из ближайшего цикла или switch — break;
7015   Ветка 383
7018   Операция — #line 2303 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
7020   Объявляет — void *ctx = state;
7021   Записывает в (yyval.function_definition) значение new(ctx) ast_function_definition()
7022   Вызывает (yyval.function_definition)->set_location(yylloc)
7023   Записывает в (yyval.function_definition)->prototype значение (yyvsp[(1) - (2)].function)
7024   Записывает в (yyval.function_definition)->body значение (yyvsp[(2) - (2)].compound_statement)
7026   Вызывает state->symbols->pop_scope()
7028   Выходит из ближайшего цикла или switch — break;
7030   Ветка 384
7033   Операция — #line 2313 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
7035   Объявляет — void *ctx = state;
7036   Записывает в (yyval.function_definition) значение new(ctx) ast_function_definition()
7037   Вызывает (yyval.function_definition)->set_location(yylloc)
7038   Записывает в (yyval.function_definition)->prototype значение (yyvsp[(2) - (3)].function)
7039   Записывает в (yyval.function_definition)->body значение (yyvsp[(3) - (3)].compound_statement)
7040   Вызывает (yyval.function_definition)->attributes.push_degenerate_list_at_head( & (yyvsp[(1) - (3)].attribute)->link)
7042   Вызывает state->symbols->pop_scope()
7044   Выходит из ближайшего цикла или switch — break;
7046   Ветка 391
7049   Операция — #line 2341 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
7051   Записывает в (yyval.node) значение (yyvsp[(1) - (1)].function)
7053   Выходит из ближайшего цикла или switch — break;
7055   Ветка 392
7058   Операция — #line 2345 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
7060   Если ((yyvsp[(1) - (4)].declarator_list)->type->qualifier.flags.q.is_static == 0 && (yyvsp[(1) - (4)].declarator_list)->type->qualifier.flags.q.shared == 0)
7062     Записывает в (yyvsp[(1) - (4)].declarator_list)->type->qualifier.flags.q.uniform значение 1
7064   Записывает в (yyval.node) значение (yyvsp[(1) - (4)].declarator_list)
7066   Выходит из ближайшего цикла или switch — break;
7068   Ветка 393
7071   Операция — #line 2353 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
7073   Если ((yyvsp[(1) - (2)].declarator_list)->type->qualifier.flags.q.is_static == 0 && (yyvsp[(1) - (2)].declarator_list)->type->qualifier.flags.q.shared == 0)
7075     Записывает в (yyvsp[(1) - (2)].declarator_list)->type->qualifier.flags.q.uniform значение 1
7077   Записывает в (yyval.node) значение (yyvsp[(1) - (2)].declarator_list)
7079   Выходит из ближайшего цикла или switch — break;
7081   Ветка 394
7084   Операция — #line 2361 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
7086   Записывает в (yyval.node) значение (yyvsp[(1) - (1)].node)
7088   Выходит из ближайшего цикла или switch — break;
7090   Ветка 395
7093   Операция — #line 2365 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.yy"
7095   Записывает в (yyval.node) значение (yyvsp[(1) - (1)].declarator_list)
7097   Выходит из ближайшего цикла или switch — break;
7102   Операция — #line 7103 "../../../../../Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlsl_parser.inl"
7103   Ветка default
7103     Выходит из ближайшего цикла или switch — break;
7116 Вызывает YY_SYMBOL_PRINT ("-> $$ =", yyr1[yyn], &yyval, &yyloc)
7118 Вызывает YYPOPSTACK (yylen)
7119 Записывает в yylen значение 0
7120 Вызывает YY_STACK_PRINT (yyss, yyssp)
7122 Записывает в *++yyvsp значение yyval
7123 Записывает в *++yylsp значение yyloc
7129 Записывает в yyn значение yyr1[yyn]
7131 Записывает в yystate значение yypgoto[yyn - YYNTOKENS] + *yyssp
7132 Если (0 <= yystate && yystate <= YYLAST && yycheck[yystate] == *yyssp)
7133   Записывает в yystate значение yytable[yystate]
7134 Иначе
7135   Записывает в yystate значение yydefgoto[yyn - YYNTOKENS]
7137 Переходит к метке — goto yynewstate;
7143 Операция — yyerrlab: /* Make sure we have latest lookahead translation. See comments at user semantic actions for why this is necessary. */ yytoken = yychar == YYEMPTY ? YYEMPTY : YYTRANSLATE (yychar);
7149 Если (!yyerrstatus)
7151   Операция — ++yynerrs
7152   Ветка препроцессора — #if ! YYERROR_VERBOSE
7153     Вызывает yyerror (&yylloc, state, YY_("syntax error"))
7154     Ветка препроцессора — #else
7155       Операция — # define YYSYNTAX_ERROR yysyntax_error (&yymsg_alloc, &yymsg, \ yyssp, yytoken)
7158       Объявляет — char const *yymsgp = YY_("syntax error");
7159       Объявляет — int yysyntax_error_status;
7160       Записывает в yysyntax_error_status значение YYSYNTAX_ERROR
7161       Если (yysyntax_error_status == 0)
7162         Записывает в yymsgp значение yymsg
7163       Иначе
7163         Если (yysyntax_error_status == 1)
7165           Если (yymsg != yymsgbuf)
7166             Вызывает YYSTACK_FREE (yymsg)
7167           Записывает в yymsg значение (char *) YYSTACK_ALLOC (yymsg_alloc)
7168           Если (!yymsg)
7170             Записывает в yymsg значение yymsgbuf
7171             Записывает в yymsg_alloc значение sizeof yymsgbuf
7172             Записывает в yysyntax_error_status значение 2
7174           Иначе
7176             Записывает в yysyntax_error_status значение YYSYNTAX_ERROR
7177             Записывает в yymsgp значение yymsg
7180       Вызывает yyerror (&yylloc, state, yymsgp)
7181       Если (yysyntax_error_status == 2)
7182         Переходит к метке — goto yyexhaustedlab;
7184       Операция — # undef YYSYNTAX_ERROR
7188 Записывает в yyerror_range[1] значение yylloc
7190 Если (yyerrstatus == 3)
7195   Если (yychar <= YYEOF)
7198     Если (yychar == YYEOF)
7199       Операция — YYABORT
7201   Иначе
7203     Вызывает yydestruct ("Error: discarding", yytoken, &yylval, &yylloc, state)
7205     Записывает в yychar значение YYEMPTY
7211 Переходит к метке — goto yyerrlab1;
7217 Операция — yyerrorlab: /* Pacify compilers like GCC when the user code never invokes YYERROR and the label yyerrorlab therefore never appears in user code. */ if (/*CONSTCOND*/ 0) goto yyerrorlab;
7225 Записывает в yyerror_range[1] значение yylsp[1-yylen]
7228 Вызывает YYPOPSTACK (yylen)
7229 Записывает в yylen значение 0
7230 Вызывает YY_STACK_PRINT (yyss, yyssp)
7231 Записывает в yystate значение *yyssp
7232 Переходит к метке — goto yyerrlab1;
7238 Операция — yyerrlab1: yyerrstatus = 3;
7241 Цикл — for (;;)
7243   Записывает в yyn значение yypact[yystate]
7244   Если (!yypact_value_is_default (yyn))
7246     Обновляет yyn операцией += с YYTERROR
7247     Если (0 <= yyn && yyn <= YYLAST && yycheck[yyn] == YYTERROR)
7249       Записывает в yyn значение yytable[yyn]
7250       Если (0 < yyn)
7251         Выходит из ближайшего цикла или switch — break;
7256   Если (yyssp == yyss)
7257     Операция — YYABORT
7259   Записывает в yyerror_range[1] значение *yylsp
7260   Вызывает yydestruct ("Error: popping", yystos[yystate], yyvsp, yylsp, state)
7262   Вызывает YYPOPSTACK (1)
7263   Записывает в yystate значение *yyssp
7264   Вызывает YY_STACK_PRINT (yyss, yyssp)
7267 Записывает в *++yyvsp значение yylval
7269 Записывает в yyerror_range[2] значение yylloc
7272 Вызывает YYLLOC_DEFAULT (yyloc, yyerror_range, 2)
7273 Записывает в *++yylsp значение yyloc
7276 Вызывает YY_SYMBOL_PRINT ("Shifting", yystos[yyn], yyvsp, yylsp)
7278 Записывает в yystate значение yyn
7279 Переходит к метке — goto yynewstate;
7285 Операция — yyacceptlab: yyresult = 0;
7287 Переходит к метке — goto yyreturn;
7292 Операция — yyabortlab: yyresult = 1;
7294 Переходит к метке — goto yyreturn;
7296 Ветка препроцессора — #if !defined(yyoverflow) || YYERROR_VERBOSE
7300   Операция — yyexhaustedlab: yyerror (&yylloc, state, YY_("memory exhausted"));
7302   Записывает в yyresult значение 2
7306 Операция — yyreturn: if (yychar != YYEMPTY) { /* Make sure we have latest lookahead translation. See comments at user semantic actions for why this is necessary. */ yytoken = YYTRANSLATE (yychar); yydestruct ("Cleanup: discarding lookahead", yytoken, &yylval, &yylloc, state); }
7317 Вызывает YYPOPSTACK (yylen)
7318 Вызывает YY_STACK_PRINT (yyss, yyssp)
7319 Цикл с условием — while (yyssp != yyss)
7321   Вызывает yydestruct ("Cleanup: popping", yystos[*yyssp], yyvsp, yylsp, state)
7323   Вызывает YYPOPSTACK (1)
7325 Ветка препроцессора — #ifndef yyoverflow
7326   Если (yyss != yyssa)
7327     Вызывает YYSTACK_FREE (yyss)
7329 Ветка препроцессора — #if YYERROR_VERBOSE
7330   Если (yymsg != yymsgbuf)
7331     Вызывает YYSTACK_FREE (yymsg)
7334 Возвращает YYID (yyresult)
```

<a id="sym-2083600"></a>

## FCodeBackend::FCodeBackend

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 28 · function

```
FCodeBackend::FCodeBackend(unsigned int InHlslCompileFlags,EHlslCompileTarget InTarget)
```

AST · строки 28–32

```
28 Инициализирует — : HlslCompileFlags(InHlslCompileFlags), Target(InTarget)
31 Пустое тело функции.
```

<a id="sym-2083601"></a>

## FCodeBackend::~FCodeBackend

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 34 · function

```
FCodeBackend::~FCodeBackend()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-2083602"></a>

## FCodeBackend::GenerateCode

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 42 · prototype

```
char * FCodeBackend::GenerateCode(struct exec_list * ir,struct _mesa_glsl_parse_state * ParseState,EHlslShaderFrequency Frequency)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2083603"></a>

## FCodeBackend::ApplyAndVerifyPlatformRestrictions

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 45 · function

```
bool FCodeBackend::ApplyAndVerifyPlatformRestrictions(exec_list * Instructions,_mesa_glsl_parse_state * ParseState,EHlslShaderFrequency Frequency)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-2083604"></a>

## FCodeBackend::GenerateMain

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 48 · function

```
bool FCodeBackend::GenerateMain(EHlslShaderFrequency Frequency,const char * EntryPoint,exec_list * Instructions,_mesa_glsl_parse_state * ParseState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-2083605"></a>

## FCodeBackend::OptimizeAndValidate

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 51 · function

```
bool FCodeBackend::OptimizeAndValidate(exec_list * Instructions,_mesa_glsl_parse_state * ParseState)
```

AST · строки 51–58

```
53 Если (Optimize(Instructions, ParseState))
55   Возвращает Validate(Instructions, ParseState)
57 Возвращает false
```

<a id="sym-2083606"></a>

## FCodeBackend::Optimize

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 60 · prototype

```
bool FCodeBackend::Optimize(exec_list * Instructions,_mesa_glsl_parse_state * ParseState)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083607"></a>

## FCodeBackend::Validate

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 61 · prototype

```
bool FCodeBackend::Validate(exec_list * Instructions,_mesa_glsl_parse_state * ParseState)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 55](symbols-2084.md#sym-2083605)

<a id="sym-2083608"></a>

## FCodeBackend::FindEntryPointFunction

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 63 · prototype

```
ir_function_signature * FCodeBackend::FindEntryPointFunction(exec_list * Instructions,_mesa_glsl_parse_state * ParseState,const char * EntryPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083609"></a>

## FCodeBackend::GetMainFunction

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 66 · prototype

```
ir_function_signature * FCodeBackend::GetMainFunction(exec_list * Instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083610"></a>

## FHlslCrossCompilerContext::FHlslCrossCompilerContext

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 85 · prototype

```
FHlslCrossCompilerContext::FHlslCrossCompilerContext(int InFlags,EHlslShaderFrequency InShaderFrequency,EHlslCompileTarget InCompileTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083611"></a>

## FHlslCrossCompilerContext::~FHlslCrossCompilerContext

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 86 · prototype

```
FHlslCrossCompilerContext::~FHlslCrossCompilerContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083612"></a>

## FHlslCrossCompilerContext::Init

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 89 · prototype

```
bool FHlslCrossCompilerContext::Init(const char * InSourceFilename,struct ILanguageSpec * InLanguageSpec)
```

Комментарий исходника

```
Initialize allocator, types, etc and validate flags. Returns false if it will not be able to proceed (eg Compute on ES2).
```

<a id="sym-2083613"></a>

## FHlslCrossCompilerContext::Run

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 94 · prototype

```
bool FHlslCrossCompilerContext::Run(const char * InShaderSource,const char * InEntryPoint,FCodeBackend * InShaderBackEnd,char ** OutShaderSource,char ** OutErrorLog)
```

Комментарий исходника

```
Run the actual compiler & generate source & errors
```

<a id="sym-2083614"></a>

## FHlslCrossCompilerContext::RunFrontend

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 104 · prototype

```
bool FHlslCrossCompilerContext::RunFrontend(const char ** InOutShaderSource)
```

Комментарий исходника

```
Preprocessor, Lexer, AST->HIR
```

<a id="sym-2083615"></a>

## FHlslCrossCompilerContext::RunBackend

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 107 · prototype

```
bool FHlslCrossCompilerContext::RunBackend(const char * InShaderSource,const char * InEntryPoint,FCodeBackend * InShaderBackEnd)
```

Комментарий исходника

```
Optimization, generate main, code gen backend
```

<a id="sym-2083616"></a>

## FCRTMemLeakScope::FCRTMemLeakScope

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 132 · function

```
FCRTMemLeakScope::FCRTMemLeakScope(bool bInDumpLeaks=false)
```

AST · строки 132–138

```
132 Инициализирует — : bDumpLeaks(bInDumpLeaks)
135 Ветка препроцессора — #if ENABLE_CRT_MEM_LEAKS
136   Вызывает _CrtMemCheckpoint(&Begin)
```

<a id="sym-2083617"></a>

## FCRTMemLeakScope::~FCRTMemLeakScope

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 140 · function

```
FCRTMemLeakScope::~FCRTMemLeakScope()
```

AST · строки 140–155

```
142 Ветка препроцессора — #if ENABLE_CRT_MEM_LEAKS
143   Вызывает _CrtMemCheckpoint(&End)
145   Если (_CrtMemDifference(&Delta, &Begin, &End))
147     Вызывает _CrtMemDumpStatistics(&Delta)
150   Если (bDumpLeaks)
152     Вызывает _CrtDumpMemoryLeaks()
```

<a id="sym-2083618"></a>

## FCRTMemLeakScope::BreakOnBlock

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 157 · function

```
void FCRTMemLeakScope::BreakOnBlock(long Block)
```

AST · строки 157–162

```
159 Ветка препроцессора — #if ENABLE_CRT_MEM_LEAKS
160   Вызывает _CrtSetBreakAlloc(Block)
```

<a id="sym-2083619"></a>

## FCRTMemLeakScope::CheckIntegrity

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc.h, строка 164 · function

```
void FCRTMemLeakScope::CheckIntegrity()
```

AST · строки 164–169

```
166 Ветка препроцессора — #if ENABLE_CRT_MEM_LEAKS
167   Вызывает _CrtCheckMemory()
```

<a id="sym-2083620"></a>

## ParseSemanticAndIndex

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc_private.h, строка 12 · prototype

```
void ParseSemanticAndIndex(void * MemContext,const char * InSemantic,const char ** OutSemantic,int * OutIndex)
```

Комментарий исходника

```
Parses a semantic in to its base name and index.
@param MemContext - Memory context with which allocations can be made.
@param InSemantic - The semantic to parse.
@param OutSemantic - Upon return contains the base semantic.
@param OutIndex - Upon return contains the semantic index.
```

<a id="sym-2083621"></a>

## MoveGlobalInstructionsToMain

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc_private.h, строка 20 · prototype

```
bool MoveGlobalInstructionsToMain(struct exec_list * Instructions)
```

Комментарий исходника

```
Moves any instructions in the global instruction stream to the beginning
of main. This can happen due to conversions and initializers of global
variables. Note however that instructions can be moved iff main() is the
only function in the program!
```

<a id="sym-2083622"></a>

## dprintf

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc_private.h, строка 26 · prototype

```
void dprintf(const char * Format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083623"></a>

## GetTimeInMiliseconds

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc_private.h, строка 39 · function

```
long long GetTimeInMiliseconds()
```

AST · строки 39–53

```
41 Объявляет — static LARGE_INTEGER s_frequency;
42 Объявляет — static BOOL s_use_qpc = QueryPerformanceFrequency(&s_frequency);
43 Если (s_use_qpc)
45   Объявляет — LARGE_INTEGER now;
46   Вызывает QueryPerformanceCounter(&now)
47   Возвращает (1000LL * now.QuadPart) / s_frequency.QuadPart
49 Иначе
51   Возвращает GetTickCount()
```

<a id="sym-2083624"></a>

## dprintf_free

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/hlslcc_private.h, строка 57 · prototype

```
void dprintf_free()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083625"></a>

## truncf

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 125 · function

```
float truncf(float x)
```

AST · строки 125–125

```
125 Возвращает x < 0.0f ? ceilf(x) : floorf(x)
```

<a id="sym-2083626"></a>

## exp2f

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 126 · function

```
float exp2f(float x)
```

Возвращает результат powf с аргументами 2.0f, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает powf(2.0f, x)
```

<a id="sym-2083627"></a>

## asinhf

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 128 · function

```
float asinhf(float x)
```

AST · строки 128–128

```
128 Возвращает logf(x + sqrtf(x * x + 1.0f))
```

<a id="sym-2083628"></a>

## acoshf

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 129 · function

```
float acoshf(float x)
```

AST · строки 129–129

```
129 Возвращает logf(x + sqrtf(x * x - 1.0f))
```

<a id="sym-2083629"></a>

## atanhf

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 130 · function

```
float atanhf(float x)
```

AST · строки 130–130

```
130 Возвращает (logf(1.0f + x) - logf(1.0f - x)) / 2.0f
```

<a id="sym-2083630"></a>

## isblank

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 131 · function

```
int isblank(int ch)
```

AST · строки 131–131

```
131 Возвращает ch == ' ' || ch == '\t'
```

<a id="sym-2083631"></a>

## LOG2

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 144 · function

```
float LOG2(float val)
```

AST · строки 144–154

```
146 Объявляет — fi_type num;
147 Объявляет — int32_t log_2;
148 Записывает в num.f значение val
149 Записывает в log_2 значение ((num.i >> 23) & 255) - 128
150 Обновляет num.i операцией &= с ~(255 << 23)
151 Обновляет num.i операцией += с 127 << 23
152 Записывает в num.f значение ((-1.0f/3) * num.f + 2) * num.f - 2.0f/3
153 Возвращает num.f + log_2
```

<a id="sym-2083632"></a>

## IS_INF_OR_NAN

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 168 · function

```
int IS_INF_OR_NAN(float x)
```

AST · строки 168–173

```
170 Объявляет — fi_type tmp;
171 Записывает в tmp.f значение x
172 Возвращает !(int)((unsigned int)((tmp.i & 0x7fffffff)-0x7f800000) >> 31)
```

<a id="sym-2083633"></a>

## GET_FLOAT_BITS

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 191 · function

```
int GET_FLOAT_BITS(float x)
```

AST · строки 191–196

```
193 Объявляет — fi_type fi;
194 Записывает в fi.f значение x
195 Возвращает fi.i
```

<a id="sym-2083634"></a>

## iround

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 249 · function

```
int iround(float f)
```

AST · строки 249–254

```
251 Объявляет — int r;
252 Операция — __asm__ ("fistpl %0" : "=m" (r) : "t" (f) : "st")
253 Возвращает r
```

<a id="sym-2083635"></a>

## iround

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 257 · function

```
int iround(float f)
```

AST с фрагментами · строки 257–265

```
259 Объявляет — int r;
260 Операция — _asm { fld f fistp r }
264 Возвращает r
```

<a id="sym-2083636"></a>

## iround

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 268 · prototype

```
long iround(float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083637"></a>

## ifloor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 304 · function

```
int ifloor(float f)
```

AST · строки 304–314

```
306 Объявляет — int ai, bi;
307 Объявляет — double af, bf;
308 Записывает в af значение (3 << 22) + 0.5 + (double)f
309 Записывает в bf значение (3 << 22) + 0.5 - (double)f
311 Операция — __asm__ ("fstps %0" : "=m" (ai) : "t" (af) : "st")
312 Операция — __asm__ ("fstps %0" : "=m" (bi) : "t" (bf) : "st")
313 Возвращает (ai - bi) >> 1
```

<a id="sym-2083638"></a>

## ifloor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 317 · function

```
int ifloor(float f)
```

AST · строки 317–328

```
319 Объявляет — int ai, bi;
320 Объявляет — double af, bf;
321 Объявляет — fi_type u;
323 Записывает в af значение (3 << 22) + 0.5 + (double)f
324 Записывает в bf значение (3 << 22) + 0.5 - (double)f
325 Записывает в u.f значение (float) af
325 Записывает в ai значение u.i
326 Записывает в u.f значение (float) bf
326 Записывает в bi значение u.i
327 Возвращает (ai - bi) >> 1
```

<a id="sym-2083639"></a>

## ifloor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 331 · function

```
int ifloor(float f)
```

AST · строки 331–335

```
333 Объявляет — int i = IROUND(f);
334 Возвращает (i > f) ? i - 1 : i
```

<a id="sym-2083640"></a>

## iceil

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 351 · function

```
int iceil(float f)
```

AST · строки 351–361

```
353 Объявляет — int ai, bi;
354 Объявляет — double af, bf;
355 Записывает в af значение (3 << 22) + 0.5 + (double)f
356 Записывает в bf значение (3 << 22) + 0.5 - (double)f
358 Операция — __asm__ ("fstps %0" : "=m" (ai) : "t" (af) : "st")
359 Операция — __asm__ ("fstps %0" : "=m" (bi) : "t" (bf) : "st")
360 Возвращает (ai - bi + 1) >> 1
```

<a id="sym-2083641"></a>

## iceil

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 364 · function

```
int iceil(float f)
```

AST · строки 364–374

```
366 Объявляет — int ai, bi;
367 Объявляет — double af, bf;
368 Объявляет — fi_type u;
369 Записывает в af значение (3 << 22) + 0.5 + (double)f
370 Записывает в bf значение (3 << 22) + 0.5 - (double)f
371 Записывает в u.f значение (float) af
371 Записывает в ai значение u.i
372 Записывает в u.f значение (float) bf
372 Записывает в bi значение u.i
373 Возвращает (ai - bi + 1) >> 1
```

<a id="sym-2083642"></a>

## iceil

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 377 · function

```
int iceil(float f)
```

AST · строки 377–381

```
379 Объявляет — int i = IROUND(f);
380 Возвращает (i < f) ? i + 1 : i
```

<a id="sym-2083643"></a>

## _mesa_align_malloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 391 · prototype

```
void * _mesa_align_malloc(size_t bytes,unsigned long alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083644"></a>

## _mesa_align_calloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 394 · prototype

```
void * _mesa_align_calloc(size_t bytes,unsigned long alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083645"></a>

## _mesa_align_free

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 397 · prototype

```
void _mesa_align_free(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083646"></a>

## _mesa_align_realloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 400 · prototype

```
void * _mesa_align_realloc(void * oldBuffer,size_t oldSize,size_t newSize,unsigned long alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083647"></a>

## _mesa_realloc

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 404 · prototype

```
void * _mesa_realloc(void * oldBuffer,size_t oldSize,size_t newSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083648"></a>

## _mesa_memset16

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 407 · prototype

```
void _mesa_memset16(unsigned short * dst,unsigned short val,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083649"></a>

## _mesa_sqrtd

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 410 · prototype

```
double _mesa_sqrtd(double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083650"></a>

## _mesa_sqrtf

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 413 · prototype

```
float _mesa_sqrtf(float x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083651"></a>

## _mesa_inv_sqrtf

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 416 · prototype

```
float _mesa_inv_sqrtf(float x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083652"></a>

## _mesa_init_sqrt_table

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 419 · prototype

```
void _mesa_init_sqrt_table(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083653"></a>

## _mesa_bitcount

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 427 · prototype

```
unsigned int _mesa_bitcount(unsigned int n)
```

[Одноимённые определения макроса](macros.md#macro-2258)

<a id="sym-2083654"></a>

## _mesa_bitcount_64

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 429 · prototype

```
unsigned int _mesa_bitcount_64(uint64_t n)
```

[Одноимённые определения макроса](macros.md#macro-2259)

<a id="sym-2083655"></a>

## _mesa_bsearch

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 433 · prototype

```
void * _mesa_bsearch(const void * key,const void * base,size_t nmemb,size_t size,int (* compar)(const void *,const void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-2083656"></a>

## _mesa_getenv

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 437 · prototype

```
char * _mesa_getenv(const char * var)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083657"></a>

## _mesa_strdup

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 440 · prototype

```
char * _mesa_strdup(const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083658"></a>

## _mesa_strtof

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 443 · prototype

```
float _mesa_strtof(const char * s,char ** end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083659"></a>

## _mesa_str_checksum

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 446 · prototype

```
unsigned int _mesa_str_checksum(const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083660"></a>

## _mesa_snprintf

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 449 · prototype

```
int _mesa_snprintf(char * str,size_t size,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083661"></a>

## _mesa_vsnprintf

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/imports.h, строка 452 · prototype

```
int _mesa_vsnprintf(char * str,size_t size,const char * fmt,va_list arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083662"></a>

## AreEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 91 · prototype

```
bool AreEquivalent(class ir_instruction * A,class ir_instruction * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083663"></a>

## ir_instruction::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 102 · prototype

```
void ir_instruction::print(void) const
```

Комментарий исходника

```
ir_print_visitor helper for debugging.
```

<a id="sym-2083664"></a>

## ir_instruction::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 104 · prototype

```
void ir_instruction::accept(ir_visitor *)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2083665"></a>

## ir_instruction::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 105 · prototype

```
ir_visitor_status ir_instruction::accept(ir_hierarchical_visitor *)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2083666"></a>

## ir_instruction::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 106 · prototype

```
ir_instruction * ir_instruction::clone(void * mem_ctx,struct hash_table * ht) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2083667"></a>

## ir_instruction::as_variable

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 116 · function

```
class:ir_variable * ir_instruction::as_variable()
```

AST · строки 116–116

```
116 Возвращает NULL
```

<a id="sym-2083668"></a>

## ir_instruction::as_function

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 117 · function

```
class:ir_function * ir_instruction::as_function()
```

AST · строки 117–117

```
117 Возвращает NULL
```

<a id="sym-2083669"></a>

## ir_instruction::as_dereference

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 118 · function

```
class:ir_dereference * ir_instruction::as_dereference()
```

AST · строки 118–118

```
118 Возвращает NULL
```

<a id="sym-2083670"></a>

## ir_instruction::as_dereference_array

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 119 · function

```
class:ir_dereference_array * ir_instruction::as_dereference_array()
```

AST · строки 119–119

```
119 Возвращает NULL
```

<a id="sym-2083671"></a>

## ir_instruction::as_dereference_image

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 120 · function

```
class:ir_dereference_image * ir_instruction::as_dereference_image()
```

AST · строки 120–120

```
120 Возвращает NULL
```

<a id="sym-2083672"></a>

## ir_instruction::as_dereference_record

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 121 · function

```
class:ir_dereference_record * ir_instruction::as_dereference_record()
```

AST · строки 121–121

```
121 Возвращает NULL
```

<a id="sym-2083673"></a>

## ir_instruction::as_dereference_variable

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 122 · function

```
class:ir_dereference_variable * ir_instruction::as_dereference_variable()
```

AST · строки 122–122

```
122 Возвращает NULL
```

<a id="sym-2083674"></a>

## ir_instruction::as_expression

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 123 · function

```
class:ir_expression * ir_instruction::as_expression()
```

AST · строки 123–123

```
123 Возвращает NULL
```

<a id="sym-2083675"></a>

## ir_instruction::as_rvalue

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 124 · function

```
class:ir_rvalue * ir_instruction::as_rvalue()
```

AST · строки 124–124

```
124 Возвращает NULL
```

<a id="sym-2083676"></a>

## ir_instruction::as_loop

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 125 · function

```
class:ir_loop * ir_instruction::as_loop()
```

AST · строки 125–125

```
125 Возвращает NULL
```

<a id="sym-2083677"></a>

## ir_instruction::as_assignment

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 126 · function

```
class:ir_assignment * ir_instruction::as_assignment()
```

AST · строки 126–126

```
126 Возвращает NULL
```

<a id="sym-2083678"></a>

## ir_instruction::as_call

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 127 · function

```
class:ir_call * ir_instruction::as_call()
```

AST · строки 127–127

```
127 Возвращает NULL
```

<a id="sym-2083679"></a>

## ir_instruction::as_return

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 128 · function

```
class:ir_return * ir_instruction::as_return()
```

AST · строки 128–128

```
128 Возвращает NULL
```

<a id="sym-2083680"></a>

## ir_instruction::as_if

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 129 · function

```
class:ir_if * ir_instruction::as_if()
```

AST · строки 129–129

```
129 Возвращает NULL
```

<a id="sym-2083681"></a>

## ir_instruction::as_swizzle

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 130 · function

```
class:ir_swizzle * ir_instruction::as_swizzle()
```

AST · строки 130–130

```
130 Возвращает NULL
```

<a id="sym-2083682"></a>

## ir_instruction::as_constant

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 131 · function

```
class:ir_constant * ir_instruction::as_constant()
```

AST · строки 131–131

```
131 Возвращает NULL
```

<a id="sym-2083683"></a>

## ir_instruction::as_discard

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 132 · function

```
class:ir_discard * ir_instruction::as_discard()
```

AST · строки 132–132

```
132 Возвращает NULL
```

<a id="sym-2083684"></a>

## ir_instruction::as_atomic

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 133 · function

```
class:ir_atomic * ir_instruction::as_atomic()
```

AST · строки 133–133

```
133 Возвращает NULL
```

<a id="sym-2083685"></a>

## ir_instruction::as_texture

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 134 · function

```
class:ir_texture * ir_instruction::as_texture()
```

AST · строки 134–134

```
134 Возвращает NULL
```

<a id="sym-2083686"></a>

## ir_instruction::ir_instruction

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 141 · function

```
ir_instruction::ir_instruction()
```

AST · строки 141–151

```
141 Инициализирует — : id(ID++)
144 Записывает в ir_type значение ir_type_unset
145 Если (id == BREAK_ON_ID)
147   Ветка препроцессора — #if defined(WIN32) && defined(DEBUG)
148     Вызывает __debugbreak()
```

<a id="sym-2083687"></a>

## ir_rvalue::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 166 · prototype

```
ir_rvalue * ir_rvalue::clone(void * mem_ctx,struct hash_table *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083688"></a>

## ir_rvalue::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 168 · function

```
void ir_rvalue::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает v->visit(this)
```

<a id="sym-2083689"></a>

## ir_rvalue::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 173 · prototype

```
ir_visitor_status ir_rvalue::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083690"></a>

## ir_rvalue::constant_expression_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 175 · prototype

```
ir_constant * ir_rvalue::constant_expression_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083691"></a>

## ir_rvalue::as_rvalue

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 177 · function

```
ir_rvalue * ir_rvalue::as_rvalue()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 177–180

```
179 Возвращает this
```

<a id="sym-2083692"></a>

## ir_rvalue::as_rvalue_to_saturate

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 182 · prototype

```
ir_rvalue * ir_rvalue::as_rvalue_to_saturate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083693"></a>

## ir_rvalue::is_lvalue

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 184 · function

```
bool ir_rvalue::is_lvalue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 184–187

```
186 Возвращает false
```

<a id="sym-2083694"></a>

## ir_rvalue::variable_referenced

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 192 · function

```
ir_variable * ir_rvalue::variable_referenced() const
```

AST · строки 192–195

```
194 Возвращает NULL
```

<a id="sym-2083695"></a>

## ir_rvalue::whole_variable_referenced

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 207 · function

```
ir_variable * ir_rvalue::whole_variable_referenced()
```

AST · строки 207–210

```
209 Возвращает NULL
```

<a id="sym-2083696"></a>

## ir_rvalue::is_zero

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 222 · prototype

```
bool ir_rvalue::is_zero() const
```

Комментарий исходника

```
Determine if an r-value has the value zero

The base implementation of this function always returns \c false.  The
\c ir_constant class over-rides this function to return \c true \b only
for vector and scalar types that have all elements set to the value
zero (or \c false for booleans).

\sa ir_constant::has_value, ir_rvalue::is_one, ir_rvalue::is_negative_one
```

<a id="sym-2083697"></a>

## ir_rvalue::is_one

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 234 · prototype

```
bool ir_rvalue::is_one() const
```

Комментарий исходника

```
Determine if an r-value has the value one

The base implementation of this function always returns \c false.  The
\c ir_constant class over-rides this function to return \c true \b only
for vector and scalar types that have all elements set to the value
one (or \c true for booleans).

\sa ir_constant::has_value, ir_rvalue::is_zero, ir_rvalue::is_negative_one
```

<a id="sym-2083698"></a>

## ir_rvalue::is_negative_one

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 246 · prototype

```
bool ir_rvalue::is_negative_one() const
```

Комментарий исходника

```
Determine if an r-value has the value negative one

The base implementation of this function always returns \c false.  The
\c ir_constant class over-rides this function to return \c true \b only
for vector and scalar types that have all elements set to the value
negative one.  For boolean times, the result is always \c false.

\sa ir_constant::has_value, ir_rvalue::is_zero, ir_rvalue::is_one
```

<a id="sym-2083699"></a>

## ir_rvalue::error_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 254 · prototype

```
ir_rvalue * ir_rvalue::error_value(void * mem_ctx)
```

Комментарий исходника

```
Return a generic value of error_type.

Allocation will be performed with 'mem_ctx' as ralloc owner.
```

<a id="sym-2083700"></a>

## ir_rvalue::void_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 261 · prototype

```
ir_rvalue * ir_rvalue::void_value(void * mem_ctx)
```

Комментарий исходника

```
Return a generic value of void.

Allocation will be performed with 'mem_ctx' as ralloc owner.
```

<a id="sym-2083701"></a>

## ir_rvalue::ir_rvalue

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 264 · prototype

```
ir_rvalue::ir_rvalue()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083702"></a>

## depth_layout_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 327 · prototype

```
const char * depth_layout_string(ir_depth_layout layout)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083703"></a>

## ir_variable::ir_variable

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 343 · prototype

```
ir_variable::ir_variable(const struct glsl_type *,const char *,ir_variable_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083704"></a>

## ir_variable::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 345 · prototype

```
ir_variable * ir_variable::clone(void * mem_ctx,struct hash_table * ht) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083705"></a>

## ir_variable::as_variable

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 347 · function

```
ir_variable * ir_variable::as_variable()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 347–350

```
349 Возвращает this
```

<a id="sym-2083706"></a>

## ir_variable::IsEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 352 · prototype

```
bool ir_variable::IsEquivalent(ir_variable * IR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083707"></a>

## ir_variable::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 354 · function

```
void ir_variable::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает v->visit(this)
```

<a id="sym-2083708"></a>

## ir_variable::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 359 · prototype

```
ir_visitor_status ir_variable::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083709"></a>

## ir_variable::interpolation_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 374 · prototype

```
const char * ir_variable::interpolation_string() const
```

Комментарий исходника

```
Get the string value for the interpolation qualifier

\return The string that would be used in a shader to specify \c
mode will be returned.

This function is used to generate error messages of the form "shader
uses %s interpolation qualifier", so in the case where there is no
interpolation qualifier, it returns "no".

This function should only be used on a shader input or output variable.
```

<a id="sym-2083710"></a>

## ir_function_signature::ir_function_signature

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 571 · prototype

```
ir_function_signature::ir_function_signature(const glsl_type * return_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083711"></a>

## ir_function_signature::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 573 · prototype

```
ir_function_signature * ir_function_signature::clone(void * mem_ctx,struct hash_table * ht) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083712"></a>

## ir_function_signature::clone_prototype

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 574 · prototype

```
ir_function_signature * ir_function_signature::clone_prototype(void * mem_ctx,struct hash_table * ht) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083713"></a>

## ir_function_signature::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 576 · function

```
void ir_function_signature::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 576–579

```
578 Вызывает v->visit(this)
```

<a id="sym-2083714"></a>

## ir_function_signature::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 581 · prototype

```
ir_visitor_status ir_function_signature::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083715"></a>

## ir_function_signature::constant_expression_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 587 · prototype

```
ir_constant * ir_function_signature::constant_expression_value(exec_list * actual_parameters)
```

Комментарий исходника

```
Attempt to evaluate this function as a constant expression, given
a list of the actual parameters.  Returns NULL for non-built-ins.
```

<a id="sym-2083716"></a>

## ir_function_signature::function_name

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 592 · prototype

```
const char * ir_function_signature::function_name() const
```

[Разбор связанной реализации](symbols-2084.md#sym-2083731)

Комментарий исходника

```
Get the name of the function for which this is a signature
```

<a id="sym-2083717"></a>

## ir_function_signature::function

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 606 · function

```
const class ir_function * ir_function_signature::function() const
```

AST · строки 606–609

```
608 Возвращает this->_function
```

<a id="sym-2083718"></a>

## ir_function_signature::qualifiers_match

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 616 · prototype

```
const char * ir_function_signature::qualifiers_match(exec_list * params)
```

Комментарий исходника

```
Check whether the qualifiers match between this signature's parameters
and the supplied parameter list.  If not, returns the name of the first
parameter with mismatched qualifiers (for use in error messages).
```

<a id="sym-2083719"></a>

## ir_function_signature::replace_parameters

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 623 · prototype

```
void ir_function_signature::replace_parameters(exec_list * new_params)
```

Комментарий исходника

```
Replace the current parameter list with the given one.  This is useful
if the current information came from a prototype, and either has invalid
or missing parameter names.
```

<a id="sym-2083720"></a>

## ir_function::ir_function

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 692 · prototype

```
ir_function::ir_function(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083721"></a>

## ir_function::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 694 · prototype

```
ir_function * ir_function::clone(void * mem_ctx,struct hash_table * ht) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083722"></a>

## ir_function::as_function

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 696 · function

```
ir_function * ir_function::as_function()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 696–699

```
698 Возвращает this
```

<a id="sym-2083723"></a>

## ir_function::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 701 · function

```
void ir_function::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 701–704

```
703 Вызывает v->visit(this)
```

<a id="sym-2083724"></a>

## ir_function::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 706 · prototype

```
ir_visitor_status ir_function::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083725"></a>

## ir_function::add_signature

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 708 · function

```
void ir_function::add_signature(ir_function_signature * sig)
```

AST с фрагментами · строки 708–728

```
710 Записывает в sig->_function значение this
713 Объявляет — bool bHasOut = false;
714 Вызывает foreach_list_const(Node, &sig->parameters)
716 Объявляет — ir_variable* Parameter = (ir_variable*)Node;
717 Если (Parameter->mode == ir_var_out || Parameter->mode == ir_var_inout)
719   Записывает в bHasOut значение true
720   Выходит из ближайшего цикла или switch — break;
725 Обновляет sig->has_output_parameters операцией |= с bHasOut
727 Вызывает this->signatures.push_tail(sig)
```

<a id="sym-2083726"></a>

## ir_function::iterator

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 733 · function

```
exec_list_iterator ir_function::iterator()
```

Возвращает результат signatures.iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–736

```
735 Возвращает signatures.iterator()
```

<a id="sym-2083727"></a>

## ir_function::matching_signature

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 742 · prototype

```
ir_function_signature * ir_function::matching_signature(const exec_list * actual_param,bool * match_is_exact)
```

Комментарий исходника

```
Find a signature that matches a set of actual parameters, taking implicit
conversions into account.  Also flags whether the match was exact.
```

<a id="sym-2083728"></a>

## ir_function::matching_signature

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 749 · prototype

```
ir_function_signature * ir_function::matching_signature(const exec_list * actual_param)
```

Комментарий исходника

```
Find a signature that matches a set of actual parameters, taking implicit
conversions into account.
```

<a id="sym-2083729"></a>

## ir_function::exact_matching_signature

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 755 · prototype

```
ir_function_signature * ir_function::exact_matching_signature(const exec_list * actual_ps)
```

Комментарий исходника

```
Find a signature that exactly matches a set of actual parameters without
any implicit type conversions.
```

<a id="sym-2083730"></a>

## ir_function::has_user_signature

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 763 · prototype

```
bool ir_function::has_user_signature()
```

Комментарий исходника

```
Whether or not this function has a signature that isn't a built-in.
```

<a id="sym-2083731"></a>

## ir_function_signature::function_name

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 771 · function

```
const char * ir_function_signature::function_name() const
```

AST · строки 771–774

```
773 Возвращает this->_function->name
```

<a id="sym-2083732"></a>

## ir_if::ir_if

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 791 · function

```
ir_if::ir_if(ir_rvalue * InCondition)
```

AST · строки 791–795

```
792 Инициализирует — : condition(InCondition), mode(if_dont_care)
794 Записывает в ir_type значение ir_type_if
```

<a id="sym-2083733"></a>

## ir_if::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 797 · prototype

```
ir_if * ir_if::clone(void * mem_ctx,struct hash_table * ht) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083734"></a>

## ir_if::as_if

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 799 · function

```
ir_if * ir_if::as_if()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 799–802

```
801 Возвращает this
```

<a id="sym-2083735"></a>

## ir_if::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 804 · function

```
void ir_if::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 804–807

```
806 Вызывает v->visit(this)
```

<a id="sym-2083736"></a>

## ir_if::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 809 · prototype

```
ir_visitor_status ir_if::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083737"></a>

## ir_loop::ir_loop

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 835 · prototype

```
ir_loop::ir_loop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083738"></a>

## ir_loop::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 837 · prototype

```
ir_loop * ir_loop::clone(void * mem_ctx,struct hash_table * ht) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083739"></a>

## ir_loop::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 839 · function

```
void ir_loop::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 839–842

```
841 Вызывает v->visit(this)
```

<a id="sym-2083740"></a>

## ir_loop::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 844 · prototype

```
ir_visitor_status ir_loop::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083741"></a>

## ir_loop::as_loop

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 846 · function

```
ir_loop * ir_loop::as_loop()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 846–849

```
848 Возвращает this
```

<a id="sym-2083742"></a>

## ir_loop::iterator

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 854 · function

```
exec_list_iterator ir_loop::iterator()
```

Возвращает результат body_instructions.iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–857

```
856 Возвращает body_instructions.iterator()
```

<a id="sym-2083743"></a>

## ir_assignment::ir_assignment

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 904 · prototype

```
ir_assignment::ir_assignment(ir_rvalue * lhs,ir_rvalue * rhs,ir_rvalue * condition=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083744"></a>

## ir_assignment::ir_assignment

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 913 · prototype

```
ir_assignment::ir_assignment(ir_dereference * lhs,ir_rvalue * rhs,ir_rvalue * condition,unsigned write_mask)
```

Комментарий исходника

```
Construct an assignment with an explicit write mask

\note
Since a write mask is supplied, the LHS must already be a bare
\c ir_dereference.  The cannot be any swizzles in the LHS.
```

<a id="sym-2083745"></a>

## ir_assignment::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 916 · prototype

```
ir_assignment * ir_assignment::clone(void * mem_ctx,struct hash_table * ht) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083746"></a>

## ir_assignment::constant_expression_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 918 · prototype

```
ir_constant * ir_assignment::constant_expression_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083747"></a>

## ir_assignment::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 920 · function

```
void ir_assignment::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 920–923

```
922 Вызывает v->visit(this)
```

<a id="sym-2083748"></a>

## ir_assignment::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 925 · prototype

```
ir_visitor_status ir_assignment::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083749"></a>

## ir_assignment::as_assignment

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 927 · function

```
ir_assignment * ir_assignment::as_assignment()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 927–930

```
929 Возвращает this
```

<a id="sym-2083750"></a>

## ir_assignment::IsEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 932 · prototype

```
bool ir_assignment::IsEquivalent(ir_assignment * IR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083751"></a>

## ir_assignment::whole_variable_written

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 946 · prototype

```
ir_variable * ir_assignment::whole_variable_written()
```

Комментарий исходника

```
Get a whole variable written by an assignment

If the LHS of the assignment writes a whole variable, the variable is
returned.  Otherwise \c NULL is returned.  Examples of whole-variable
assignment are:

 - Assigning to a scalar
 - Assigning to all components of a vector
 - Whole array (or matrix) assignment
 - Whole structure assignment
```

<a id="sym-2083752"></a>

## ir_assignment::set_lhs

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 951 · prototype

```
void ir_assignment::set_lhs(ir_rvalue * lhs)
```

Комментарий исходника

```
Set the LHS of an assignment
```

<a id="sym-2083753"></a>

## ir_expression::ir_expression

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1214 · prototype

```
ir_expression::ir_expression(int op,const struct glsl_type * type,ir_rvalue *)
```

Комментарий исходника

```
Constructor for unary operation expressions
```

<a id="sym-2083754"></a>

## ir_expression::ir_expression

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1215 · prototype

```
ir_expression::ir_expression(int op,ir_rvalue *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083755"></a>

## ir_expression::ir_expression

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1220 · prototype

```
ir_expression::ir_expression(int op,const struct glsl_type * type,ir_rvalue *,ir_rvalue *)
```

Комментарий исходника

```
Constructor for binary operation expressions
```

<a id="sym-2083756"></a>

## ir_expression::ir_expression

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1222 · prototype

```
ir_expression::ir_expression(int op,ir_rvalue * op0,ir_rvalue * op1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083757"></a>

## ir_expression::ir_expression

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1227 · prototype

```
ir_expression::ir_expression(int op,const struct glsl_type * type,ir_rvalue *,ir_rvalue *,ir_rvalue *,ir_rvalue *)
```

Комментарий исходника

```
Constructor for quad operator expressions
```

<a id="sym-2083758"></a>

## ir_expression::as_expression

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1230 · function

```
ir_expression * ir_expression::as_expression()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1230–1233

```
1232 Возвращает this
```

<a id="sym-2083759"></a>

## ir_expression::IsEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1235 · prototype

```
bool ir_expression::IsEquivalent(ir_expression * IR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083760"></a>

## ir_expression::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1237 · prototype

```
ir_expression * ir_expression::clone(void * mem_ctx,struct hash_table * ht) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083761"></a>

## ir_expression::constant_expression_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1245 · prototype

```
ir_constant * ir_expression::constant_expression_value()
```

Комментарий исходника

```
Attempt to constant-fold the expression

If the expression cannot be constant folded, this method will return
\c NULL.
```

<a id="sym-2083762"></a>

## ir_expression::get_num_operands

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1250 · prototype

```
unsigned int ir_expression::get_num_operands(ir_expression_operation)
```

Комментарий исходника

```
Determine the number of operands used by an expression
```

<a id="sym-2083763"></a>

## ir_expression::get_num_operands

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1255 · function

```
unsigned int ir_expression::get_num_operands() const
```

AST · строки 1255–1259

```
1257 Возвращает (this->operation == ir_quadop_vector) ? this->type->vector_elements : get_num_operands(operation)
```

<a id="sym-2083764"></a>

## ir_expression::operator_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1264 · prototype

```
const char * ir_expression::operator_string()
```

Комментарий исходника

```
Return a string representing this expression's operator.
```

<a id="sym-2083765"></a>

## ir_expression::operator_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1269 · prototype

```
const char * ir_expression::operator_string(ir_expression_operation)
```

Комментарий исходника

```
Return a string representing this expression's operator.
```

<a id="sym-2083766"></a>

## ir_expression::get_operator

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1275 · prototype

```
ir_expression_operation ir_expression::get_operator(const char *)
```

Комментарий исходника

```
Do a reverse-lookup to translate the given string into an operator.
```

<a id="sym-2083767"></a>

## ir_expression::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1277 · function

```
void ir_expression::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1277–1280

```
1279 Вызывает v->visit(this)
```

<a id="sym-2083768"></a>

## ir_expression::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1282 · prototype

```
ir_visitor_status ir_expression::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083769"></a>

## ir_call::ir_call

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1296 · function

```
ir_call::ir_call(ir_function_signature * InCallee,ir_dereference_variable * InReturnDeref,exec_list * InActualParameters)
```

AST · строки 1296–1305

```
1299 Инициализирует — : return_deref(InReturnDeref), callee(InCallee)
1301 Записывает в ir_type значение ir_type_call
1303 Вызывает InActualParameters->move_nodes_to(&this->actual_parameters)
1304 Записывает в this->use_builtin значение callee->is_builtin
```

<a id="sym-2083770"></a>

## ir_call::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1307 · prototype

```
ir_call * ir_call::clone(void * mem_ctx,struct hash_table * ht) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083771"></a>

## ir_call::constant_expression_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1309 · prototype

```
ir_constant * ir_call::constant_expression_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083772"></a>

## ir_call::as_call

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1311 · function

```
ir_call * ir_call::as_call()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1311–1314

```
1313 Возвращает this
```

<a id="sym-2083773"></a>

## ir_call::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1316 · function

```
void ir_call::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1316–1319

```
1318 Вызывает v->visit(this)
```

<a id="sym-2083774"></a>

## ir_call::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1321 · prototype

```
ir_visitor_status ir_call::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083775"></a>

## ir_call::iterator

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1326 · function

```
exec_list_iterator ir_call::iterator()
```

Возвращает результат actual_parameters.iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1326–1329

```
1328 Возвращает actual_parameters.iterator()
```

<a id="sym-2083776"></a>

## ir_call::callee_name

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1334 · function

```
const char * ir_call::callee_name() const
```

Возвращает результат callee->function_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1334–1337

```
1336 Возвращает callee->function_name()
```

<a id="sym-2083777"></a>

## ir_call::generate_inline

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1343 · prototype

```
void ir_call::generate_inline(ir_instruction * ir)
```

Комментарий исходника

```
Generates an inline version of the function before @ir,
storing the return value in return_deref.
```

<a id="sym-2083778"></a>

## ir_jump::ir_jump

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1373 · function

```
ir_jump::ir_jump()
```

Выполняет присваивание ir_type из ir_type_unset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1373–1376

```
1375 Записывает в ir_type значение ir_type_unset
```

<a id="sym-2083779"></a>

## ir_return::ir_return

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1382 · function

```
ir_return::ir_return()
```

AST · строки 1382–1386

```
1383 Инициализирует — : value(NULL)
1385 Записывает в this->ir_type значение ir_type_return
```

<a id="sym-2083780"></a>

## ir_return::ir_return

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1388 · function

```
ir_return::ir_return(ir_rvalue * InValue)
```

AST · строки 1388–1392

```
1389 Инициализирует — : value(InValue)
1391 Записывает в this->ir_type значение ir_type_return
```

<a id="sym-2083781"></a>

## ir_return::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1394 · prototype

```
ir_return * ir_return::clone(void * mem_ctx,struct hash_table *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083782"></a>

## ir_return::as_return

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1396 · function

```
ir_return * ir_return::as_return()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1396–1399

```
1398 Возвращает this
```

<a id="sym-2083783"></a>

## ir_return::IsEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1401 · function

```
bool ir_return::IsEquivalent(ir_return * IR)
```

Возвращает результат AreEquivalent с аргументами value, IR->value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1401–1404

```
1403 Возвращает AreEquivalent(value, IR->value)
```

<a id="sym-2083784"></a>

## ir_return::get_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1406 · function

```
ir_rvalue * ir_return::get_value() const
```

AST · строки 1406–1409

```
1408 Возвращает value
```

<a id="sym-2083785"></a>

## ir_return::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1411 · function

```
void ir_return::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1411–1414

```
1413 Вызывает v->visit(this)
```

<a id="sym-2083786"></a>

## ir_return::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1416 · prototype

```
ir_visitor_status ir_return::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083787"></a>

## ir_loop_jump::ir_loop_jump

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1439 · function

```
ir_loop_jump::ir_loop_jump(jump_mode InMode)
```

AST · строки 1439–1444

```
1441 Записывает в this->ir_type значение ir_type_loop_jump
1442 Записывает в this->mode значение InMode
```

<a id="sym-2083788"></a>

## ir_loop_jump::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1446 · prototype

```
ir_loop_jump * ir_loop_jump::clone(void * mem_ctx,struct hash_table *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083789"></a>

## ir_loop_jump::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1448 · function

```
void ir_loop_jump::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1448–1451

```
1450 Вызывает v->visit(this)
```

<a id="sym-2083790"></a>

## ir_loop_jump::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1453 · prototype

```
ir_visitor_status ir_loop_jump::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083791"></a>

## ir_loop_jump::is_break

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1455 · function

```
bool ir_loop_jump::is_break() const
```

Результат определяет оператор == для левого операнда mode и правого операнда jump_break.

AST · строки 1455–1458

```
1457 Возвращает mode == jump_break
```

<a id="sym-2083792"></a>

## ir_loop_jump::is_continue

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1460 · function

```
bool ir_loop_jump::is_continue() const
```

Результат определяет оператор == для левого операнда mode и правого операнда jump_continue.

AST · строки 1460–1463

```
1462 Возвращает mode == jump_continue
```

<a id="sym-2083793"></a>

## ir_discard::ir_discard

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1478 · function

```
ir_discard::ir_discard()
```

AST · строки 1478–1482

```
1480 Записывает в this->ir_type значение ir_type_discard
1481 Записывает в this->condition значение NULL
```

<a id="sym-2083794"></a>

## ir_discard::ir_discard

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1484 · function

```
ir_discard::ir_discard(ir_rvalue * cond)
```

AST · строки 1484–1488

```
1486 Записывает в this->ir_type значение ir_type_discard
1487 Записывает в this->condition значение cond
```

<a id="sym-2083795"></a>

## ir_discard::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1490 · prototype

```
ir_discard * ir_discard::clone(void * mem_ctx,struct hash_table * ht) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083796"></a>

## ir_discard::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1492 · function

```
void ir_discard::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1492–1495

```
1494 Вызывает v->visit(this)
```

<a id="sym-2083797"></a>

## ir_discard::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1497 · prototype

```
ir_visitor_status ir_discard::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083798"></a>

## ir_discard::as_discard

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1499 · function

```
ir_discard * ir_discard::as_discard()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1499–1502

```
1501 Возвращает this
```

<a id="sym-2083799"></a>

## ir_discard::IsEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1504 · function

```
bool ir_discard::IsEquivalent(ir_discard * IR)
```

Возвращает результат AreEquivalent с аргументами condition, IR->condition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1504–1507

```
1506 Возвращает AreEquivalent(condition, IR->condition)
```

<a id="sym-2083800"></a>

## ir_texture::ir_texture

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1564 · function

```
ir_texture::ir_texture(enum ir_texture_opcode InOp,const SSourceLocation & InSourceLocation)
```

AST · строки 1564–1572

```
1565 Инициализирует — : op(InOp), sampler(nullptr), coordinate(nullptr), projector(nullptr), shadow_comparitor(nullptr), offset(nullptr), channel(ir_channel_none), SamplerStateName(""), SamplerState(nullptr)
1569 Записывает в SourceLocation значение InSourceLocation
1570 Записывает в this->ir_type значение ir_type_texture
1571 Вызывает memset(&lod_info, 0, sizeof(lod_info))
```

<a id="sym-2083801"></a>

## ir_texture::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1574 · prototype

```
ir_texture * ir_texture::clone(void * mem_ctx,struct hash_table *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083802"></a>

## ir_texture::constant_expression_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1576 · prototype

```
ir_constant * ir_texture::constant_expression_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083803"></a>

## ir_texture::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1578 · function

```
void ir_texture::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1578–1581

```
1580 Вызывает v->visit(this)
```

<a id="sym-2083804"></a>

## ir_texture::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1583 · prototype

```
ir_visitor_status ir_texture::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083805"></a>

## ir_texture::as_texture

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1585 · function

```
class:ir_texture * ir_texture::as_texture()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1585–1585

```
1585 Возвращает this
```

<a id="sym-2083806"></a>

## ir_texture::IsEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1587 · prototype

```
bool ir_texture::IsEquivalent(ir_texture * IR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083807"></a>

## ir_texture::opcode_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1592 · prototype

```
const char * ir_texture::opcode_string()
```

Комментарий исходника

```
Return a string representing the ir_texture_opcode.
```

<a id="sym-2083808"></a>

## ir_texture::set_sampler

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1595 · prototype

```
void ir_texture::set_sampler(ir_dereference * sampler,const glsl_type * type)
```

Комментарий исходника

```
Set the sampler and type.
```

<a id="sym-2083809"></a>

## ir_texture::get_opcode

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1600 · prototype

```
ir_texture_opcode ir_texture::get_opcode(const char *)
```

Комментарий исходника

```
Do a reverse-lookup to translate a string into an ir_texture_opcode.
```

<a id="sym-2083810"></a>

## ir_swizzle::ir_swizzle

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1688 · prototype

```
ir_swizzle::ir_swizzle(ir_rvalue *,unsigned x,unsigned y,unsigned z,unsigned w,unsigned count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083811"></a>

## ir_swizzle::ir_swizzle

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1691 · prototype

```
ir_swizzle::ir_swizzle(ir_rvalue * val,const unsigned * components,unsigned count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083812"></a>

## ir_swizzle::ir_swizzle

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1693 · prototype

```
ir_swizzle::ir_swizzle(ir_rvalue * val,ir_swizzle_mask mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083813"></a>

## ir_swizzle::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1695 · prototype

```
ir_swizzle * ir_swizzle::clone(void * mem_ctx,struct hash_table *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083814"></a>

## ir_swizzle::constant_expression_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1697 · prototype

```
ir_constant * ir_swizzle::constant_expression_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083815"></a>

## ir_swizzle::as_swizzle

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1699 · function

```
ir_swizzle * ir_swizzle::as_swizzle()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1699–1702

```
1701 Возвращает this
```

<a id="sym-2083816"></a>

## ir_swizzle::IsEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1704 · prototype

```
bool ir_swizzle::IsEquivalent(ir_swizzle * IR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083817"></a>

## ir_swizzle::create

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1709 · prototype

```
ir_swizzle * ir_swizzle::create(ir_rvalue *,const char *,unsigned vector_length)
```

Комментарий исходника

```
Construct an ir_swizzle from the textual representation.  Can fail.
```

<a id="sym-2083818"></a>

## ir_swizzle::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1711 · function

```
void ir_swizzle::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1711–1714

```
1713 Вызывает v->visit(this)
```

<a id="sym-2083819"></a>

## ir_swizzle::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1716 · prototype

```
ir_visitor_status ir_swizzle::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083820"></a>

## ir_swizzle::is_lvalue

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1718 · function

```
bool ir_swizzle::is_lvalue() const
```

AST · строки 1718–1721

```
1720 Возвращает val->is_lvalue() && !mask.has_duplicates
```

<a id="sym-2083821"></a>

## ir_swizzle::variable_referenced

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1726 · prototype

```
ir_variable * ir_swizzle::variable_referenced() const
```

Комментарий исходника

```
Get the variable that is ultimately referenced by an r-value
```

<a id="sym-2083822"></a>

## ir_swizzle::init_mask

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1737 · prototype

```
void ir_swizzle::init_mask(const unsigned * components,unsigned count)
```

Комментарий исходника

```
Initialize the mask component of a swizzle

This is used by the \c ir_swizzle constructors.
```

<a id="sym-2083823"></a>

## ir_dereference::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1744 · prototype

```
ir_dereference * ir_dereference::clone(void * mem_ctx,struct hash_table *) const
```

Явное объявление · строки 1744–1744

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2083824"></a>

## ir_dereference::as_dereference

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1746 · function

```
ir_dereference * ir_dereference::as_dereference()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1746–1749

```
1748 Возвращает this
```

<a id="sym-2083825"></a>

## ir_dereference::is_lvalue

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1751 · prototype

```
bool ir_dereference::is_lvalue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083826"></a>

## ir_dereference::variable_referenced

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1756 · prototype

```
ir_variable * ir_dereference::variable_referenced() const
```

Явное объявление · строки 1756–1756

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2083827"></a>

## ir_dereference_variable::ir_dereference_variable

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1763 · prototype

```
ir_dereference_variable::ir_dereference_variable(ir_variable * var)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083828"></a>

## ir_dereference_variable::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1765 · prototype

```
ir_dereference_variable * ir_dereference_variable::clone(void * mem_ctx,struct hash_table *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083829"></a>

## ir_dereference_variable::constant_expression_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1767 · prototype

```
ir_constant * ir_dereference_variable::constant_expression_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083830"></a>

## ir_dereference_variable::as_dereference_variable

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1769 · function

```
ir_dereference_variable * ir_dereference_variable::as_dereference_variable()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1769–1772

```
1771 Возвращает this
```

<a id="sym-2083831"></a>

## ir_dereference_variable::IsEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1774 · function

```
bool ir_dereference_variable::IsEquivalent(ir_dereference_variable * IR)
```

Возвращает результат var->IsEquivalent с аргументами IR->var. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1774–1777

```
1776 Возвращает var->IsEquivalent(IR->var)
```

<a id="sym-2083832"></a>

## ir_dereference_variable::variable_referenced

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1782 · function

```
ir_variable * ir_dereference_variable::variable_referenced() const
```

AST · строки 1782–1785

```
1784 Возвращает this->var
```

<a id="sym-2083833"></a>

## ir_dereference_variable::whole_variable_referenced

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1787 · function

```
ir_variable * ir_dereference_variable::whole_variable_referenced()
```

AST · строки 1787–1796

```
1795 Возвращает this->var
```

<a id="sym-2083834"></a>

## ir_dereference_variable::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1798 · function

```
void ir_dereference_variable::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1798–1801

```
1800 Вызывает v->visit(this)
```

<a id="sym-2083835"></a>

## ir_dereference_variable::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1803 · prototype

```
ir_visitor_status ir_dereference_variable::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083836"></a>

## ir_dereference_array::ir_dereference_array

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1815 · prototype

```
ir_dereference_array::ir_dereference_array(ir_rvalue * value,ir_rvalue * array_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083837"></a>

## ir_dereference_array::ir_dereference_array

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1817 · prototype

```
ir_dereference_array::ir_dereference_array(ir_variable * var,ir_rvalue * array_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083838"></a>

## ir_dereference_array::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1819 · prototype

```
ir_dereference_array * ir_dereference_array::clone(void * mem_ctx,struct hash_table *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083839"></a>

## ir_dereference_array::constant_expression_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1821 · prototype

```
ir_constant * ir_dereference_array::constant_expression_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083840"></a>

## ir_dereference_array::as_dereference_array

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1823 · function

```
ir_dereference_array * ir_dereference_array::as_dereference_array()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1823–1826

```
1825 Возвращает this
```

<a id="sym-2083841"></a>

## ir_dereference_array::IsEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1828 · prototype

```
bool ir_dereference_array::IsEquivalent(ir_dereference_array * IR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083842"></a>

## ir_dereference_array::variable_referenced

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1833 · function

```
ir_variable * ir_dereference_array::variable_referenced() const
```

Возвращает результат this->array->variable_referenced без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1833–1836

```
1835 Возвращает this->array->variable_referenced()
```

<a id="sym-2083843"></a>

## ir_dereference_array::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1838 · function

```
void ir_dereference_array::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1838–1841

```
1840 Вызывает v->visit(this)
```

<a id="sym-2083844"></a>

## ir_dereference_array::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1843 · prototype

```
ir_visitor_status ir_dereference_array::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083845"></a>

## ir_dereference_array::set_array

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1849 · prototype

```
void ir_dereference_array::set_array(ir_rvalue * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083846"></a>

## ir_dereference_image::ir_dereference_image

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1861 · prototype

```
ir_dereference_image::ir_dereference_image(ir_rvalue * value,ir_rvalue * array_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083847"></a>

## ir_dereference_image::ir_dereference_image

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1863 · prototype

```
ir_dereference_image::ir_dereference_image(ir_variable * var,ir_rvalue * array_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083848"></a>

## ir_dereference_image::ir_dereference_image

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1865 · prototype

```
ir_dereference_image::ir_dereference_image(ir_rvalue * value,ir_rvalue * array_index,ir_image_op op)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083849"></a>

## ir_dereference_image::ir_dereference_image

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1867 · prototype

```
ir_dereference_image::ir_dereference_image(ir_variable * var,ir_rvalue * array_index,ir_image_op op)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083850"></a>

## ir_dereference_image::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1869 · prototype

```
ir_dereference_image * ir_dereference_image::clone(void * mem_ctx,struct hash_table *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083851"></a>

## ir_dereference_image::constant_expression_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1871 · prototype

```
ir_constant * ir_dereference_image::constant_expression_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083852"></a>

## ir_dereference_image::as_dereference_image

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1873 · function

```
ir_dereference_image * ir_dereference_image::as_dereference_image()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1873–1876

```
1875 Возвращает this
```

<a id="sym-2083853"></a>

## ir_dereference_image::IsEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1878 · prototype

```
bool ir_dereference_image::IsEquivalent(ir_dereference_image * IR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083854"></a>

## ir_dereference_image::variable_referenced

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1883 · function

```
ir_variable * ir_dereference_image::variable_referenced() const
```

Возвращает результат this->image->variable_referenced без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1883–1886

```
1885 Возвращает this->image->variable_referenced()
```

<a id="sym-2083855"></a>

## ir_dereference_image::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1888 · function

```
void ir_dereference_image::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1888–1891

```
1890 Вызывает v->visit(this)
```

<a id="sym-2083856"></a>

## ir_dereference_image::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1893 · prototype

```
ir_visitor_status ir_dereference_image::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083857"></a>

## ir_dereference_record::ir_dereference_record

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1907 · prototype

```
ir_dereference_record::ir_dereference_record(ir_rvalue * value,const char * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083858"></a>

## ir_dereference_record::ir_dereference_record

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1909 · prototype

```
ir_dereference_record::ir_dereference_record(ir_variable * var,const char * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083859"></a>

## ir_dereference_record::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1911 · prototype

```
ir_dereference_record * ir_dereference_record::clone(void * mem_ctx,struct hash_table *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083860"></a>

## ir_dereference_record::constant_expression_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1913 · prototype

```
ir_constant * ir_dereference_record::constant_expression_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083861"></a>

## ir_dereference_record::as_dereference_record

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1915 · function

```
ir_dereference_record * ir_dereference_record::as_dereference_record()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1915–1918

```
1917 Возвращает this
```

<a id="sym-2083862"></a>

## ir_dereference_record::IsEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1920 · prototype

```
bool ir_dereference_record::IsEquivalent(ir_dereference_record * IR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083863"></a>

## ir_dereference_record::variable_referenced

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1925 · function

```
ir_variable * ir_dereference_record::variable_referenced() const
```

Возвращает результат this->record->variable_referenced без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1925–1928

```
1927 Возвращает this->record->variable_referenced()
```

<a id="sym-2083864"></a>

## ir_dereference_record::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1930 · function

```
void ir_dereference_record::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1930–1933

```
1932 Вызывает v->visit(this)
```

<a id="sym-2083865"></a>

## ir_dereference_record::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1935 · prototype

```
ir_visitor_status ir_dereference_record::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083866"></a>

## ir_constant::ir_constant

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1957 · prototype

```
ir_constant::ir_constant(const struct glsl_type * type,const ir_constant_data * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083867"></a>

## ir_constant::ir_constant

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1958 · prototype

```
ir_constant::ir_constant(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083868"></a>

## ir_constant::ir_constant

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1959 · prototype

```
ir_constant::ir_constant(unsigned int u)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083869"></a>

## ir_constant::ir_constant

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1960 · prototype

```
ir_constant::ir_constant(int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083870"></a>

## ir_constant::ir_constant

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1961 · prototype

```
ir_constant::ir_constant(float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083871"></a>

## ir_constant::ir_constant

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1966 · prototype

```
ir_constant::ir_constant(const struct glsl_type * type,exec_list * values)
```

Комментарий исходника

```
Construct an ir_constant from a list of ir_constant values
```

<a id="sym-2083872"></a>

## ir_constant::ir_constant

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1978 · prototype

```
ir_constant::ir_constant(const ir_constant * c,unsigned i)
```

Комментарий исходника

```
Construct an ir_constant from a scalar component of another ir_constant

The new \c ir_constant inherits the type of the component from the
source constant.

\note
In the case of a matrix constant, the new constant is a scalar, \b not
a vector.
```

<a id="sym-2083873"></a>

## ir_constant::zero

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1983 · prototype

```
ir_constant * ir_constant::zero(void * mem_ctx,const glsl_type * type)
```

Комментарий исходника

```
Return a new ir_constant of the specified type containing all zeros.
```

<a id="sym-2083874"></a>

## ir_constant::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1985 · prototype

```
ir_constant * ir_constant::clone(void * mem_ctx,struct hash_table *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083875"></a>

## ir_constant::constant_expression_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1987 · prototype

```
ir_constant * ir_constant::constant_expression_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083876"></a>

## ir_constant::as_constant

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1989 · function

```
ir_constant * ir_constant::as_constant()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1989–1992

```
1991 Возвращает this
```

<a id="sym-2083877"></a>

## ir_constant::IsEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1994 · prototype

```
bool ir_constant::IsEquivalent(ir_constant * IR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083878"></a>

## ir_constant::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 1996 · function

```
void ir_constant::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1996–1999

```
1998 Вызывает v->visit(this)
```

<a id="sym-2083879"></a>

## ir_constant::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2001 · prototype

```
ir_visitor_status ir_constant::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083880"></a>

## ir_constant::get_bool_component

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2011 · prototype

```
bool ir_constant::get_bool_component(unsigned i) const
```

Комментарий исходника

```
@{
```

<a id="sym-2083881"></a>

## ir_constant::get_float_component

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2012 · prototype

```
float ir_constant::get_float_component(unsigned i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083882"></a>

## ir_constant::get_int_component

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2013 · prototype

```
int ir_constant::get_int_component(unsigned i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083883"></a>

## ir_constant::get_uint_component

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2014 · prototype

```
unsigned ir_constant::get_uint_component(unsigned i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083884"></a>

## ir_constant::get_component

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2017 · function

```
void ir_constant::get_component(bool & result,unsigned i) const
```

AST · строки 2017–2017

```
2017 Записывает в result значение get_bool_component(i)
```

<a id="sym-2083885"></a>

## ir_constant::get_component

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2018 · function

```
void ir_constant::get_component(float & result,unsigned i) const
```

AST · строки 2018–2018

```
2018 Записывает в result значение get_float_component(i)
```

<a id="sym-2083886"></a>

## ir_constant::get_component

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2019 · function

```
void ir_constant::get_component(int & result,unsigned i) const
```

AST · строки 2019–2019

```
2019 Записывает в result значение get_int_component(i)
```

<a id="sym-2083887"></a>

## ir_constant::get_component

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2020 · function

```
void ir_constant::get_component(unsigned & result,unsigned i) const
```

AST · строки 2020–2020

```
2020 Записывает в result значение get_uint_component(i)
```

<a id="sym-2083888"></a>

## ir_constant::get_array_element

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2023 · prototype

```
ir_constant * ir_constant::get_array_element(unsigned i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083889"></a>

## ir_constant::get_record_field

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2025 · prototype

```
ir_constant * ir_constant::get_record_field(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083890"></a>

## ir_constant::has_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2033 · prototype

```
bool ir_constant::has_value(const ir_constant *) const
```

Комментарий исходника

```
Determine whether a constant has the same value as another constant

\sa ir_constant::is_zero, ir_constant::is_one,
ir_constant::is_negative_one
```

<a id="sym-2083891"></a>

## ir_constant::is_zero

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2035 · prototype

```
bool ir_constant::is_zero() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083892"></a>

## ir_constant::is_one

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2036 · prototype

```
bool ir_constant::is_one() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083893"></a>

## ir_constant::is_negative_one

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2037 · prototype

```
bool ir_constant::is_negative_one() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083894"></a>

## ir_constant::is_finite

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2038 · prototype

```
bool ir_constant::is_finite() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083895"></a>

## ir_constant::is_component_finite

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2039 · prototype

```
bool ir_constant::is_component_finite(unsigned i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083896"></a>

## ir_constant::are_any_zero

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2040 · prototype

```
bool ir_constant::are_any_zero() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083897"></a>

## ir_constant::ir_constant

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2061 · prototype

```
ir_constant::ir_constant(void)
```

Комментарий исходника

```
Parameterless constructor only used by the clone method
```

<a id="sym-2083898"></a>

## ir_atomic::ir_atomic

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2086 · function

```
ir_atomic::ir_atomic(ir_atomic_op op,ir_dereference * result,ir_dereference * target,ir_rvalue * arg0,ir_rvalue * arg1)
```

AST · строки 2086–2100

```
2092 Инициализирует — : memory_ref(target), lhs(result), operation(op)
2094 Записывает в ir_type значение ir_type_atomic
2098 Записывает в operands[0] значение arg0
2099 Записывает в operands[1] значение arg1
```

<a id="sym-2083899"></a>

## ir_atomic::clone

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2102 · prototype

```
ir_atomic * ir_atomic::clone(void * mem_ctx,struct hash_table * ht) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2083900"></a>

## ir_atomic::constant_expression_value

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2104 · function

```
ir_constant * ir_atomic::constant_expression_value()
```

AST · строки 2104–2107

```
2106 Возвращает NULL
```

<a id="sym-2083901"></a>

## ir_atomic::as_atomic

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2109 · function

```
ir_atomic * ir_atomic::as_atomic()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2109–2112

```
2111 Возвращает this
```

<a id="sym-2083902"></a>

## ir_atomic::IsEquivalent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2114 · prototype

```
bool ir_atomic::IsEquivalent(ir_atomic * IR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083903"></a>

## ir_atomic::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2116 · function

```
void ir_atomic::accept(ir_visitor * v)
```

Передаёт управление v->visit с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 2116–2119

```
2118 Вызывает v->visit(this)
```

<a id="sym-2083904"></a>

## ir_atomic::accept

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2121 · prototype

```
ir_visitor_status ir_atomic::accept(ir_hierarchical_visitor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083905"></a>

## ir_atomic::operator_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2123 · prototype

```
const char * ir_atomic::operator_string()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083906"></a>

## visit_exec_list

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2152 · prototype

```
void visit_exec_list(exec_list * list,ir_visitor * visitor)
```

Комментарий исходника

```
Apply a visitor to each IR node in a list
```

<a id="sym-2083907"></a>

## validate_ir_tree

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2157 · prototype

```
void validate_ir_tree(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Комментарий исходника

```
Validate invariants on each IR node in a list
```

<a id="sym-2083908"></a>

## detect_recursion_unlinked

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2169 · prototype

```
void detect_recursion_unlinked(struct _mesa_glsl_parse_state * state,exec_list * instructions)
```

Комментарий исходника

```
Detect whether an unlinked shader contains static recursion

If the list of instructions is determined to contain static recursion,
\c _mesa_glsl_error will be called to emit error messages for each function
that is in the recursion cycle.
```

<a id="sym-2083909"></a>

## clone_ir_list

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2177 · prototype

```
void clone_ir_list(void * mem_ctx,exec_list * out,const exec_list * in)
```

Комментарий исходника

```
Make a clone of each IR instruction in a list

\param in   List of IR instructions that are to be cloned
\param out  List to hold the cloned instructions
```

<a id="sym-2083910"></a>

## _mesa_glsl_initialize_functions

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2179 · prototype

```
void _mesa_glsl_initialize_functions(exec_list * instructions,_mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083911"></a>

## import_prototypes

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2184 · prototype

```
void import_prototypes(const exec_list * source,exec_list * dest,struct glsl_symbol_table * symbols,void * mem_ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083912"></a>

## prototype_string

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2187 · prototype

```
char * prototype_string(const glsl_type * return_type,const char * name,exec_list * parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083913"></a>

## gen_texture_op

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2189 · prototype

```
ir_rvalue * gen_texture_op(const class ast_expression * expr,ir_dereference * sampler,exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083914"></a>

## gen_image_op

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2195 · prototype

```
ir_rvalue * gen_image_op(const class ast_expression * expr,ir_dereference * image,exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083915"></a>

## apply_type_conversion

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2201 · prototype

```
bool apply_type_conversion(const struct glsl_type * to,ir_rvalue * & from,exec_list * instructions,struct _mesa_glsl_parse_state * state,bool is_explicit,const struct YYLTYPE * loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083916"></a>

## validate_assignment

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2206 · prototype

```
ir_rvalue * validate_assignment(struct _mesa_glsl_parse_state * state,exec_list * instructions,const glsl_type * lhs_type,ir_rvalue * rhs,bool is_initializer,const YYLTYPE * loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083917"></a>

## arithmetic_result_type

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2210 · prototype

```
const struct glsl_type * arithmetic_result_type(ir_rvalue * & value_a,ir_rvalue * & value_b,exec_list * instructions,_mesa_glsl_parse_state * state,YYLTYPE * loc,bool bAIsLHS)
```

Комментарий исходника

```
bAIsLHS is used on modify/Op cases (A*=B), where we want to coerce B to match A's type
```

<a id="sym-2083918"></a>

## ir_hash_table_pointer_hash

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2213 · prototype

```
unsigned ir_hash_table_pointer_hash(const void * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083919"></a>

## ir_hash_table_pointer_compare

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir.h, строка 2215 · prototype

```
int ir_hash_table_pointer_compare(const void * key1,const void * key2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083920"></a>

## call_for_basic_blocks

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_basic_block.h, строка 30 · prototype

```
void call_for_basic_blocks(exec_list * instructions,void (* callback)(ir_instruction * first,ir_instruction * last,void * data),void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083921"></a>

## do_expression_flattening

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_expression_flattening.h, строка 43 · prototype

```
void do_expression_flattening(exec_list * instructions,bool (* predicate)(ir_instruction * ir))
```

Реализация для этой записи пока не установлена.

<a id="sym-2083922"></a>

## can_inline

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_function_inlining.h, строка 36 · prototype

```
bool can_inline(ir_call * call)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083923"></a>

## ir_hierarchical_visitor::ir_hierarchical_visitor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 85 · prototype

```
ir_hierarchical_visitor::ir_hierarchical_visitor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2083924"></a>

## ir_hierarchical_visitor::~ir_hierarchical_visitor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 86 · function

```
ir_hierarchical_visitor::~ir_hierarchical_visitor()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-2083925"></a>

## ir_hierarchical_visitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 92 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit(class ir_rvalue *)
```

Комментарий исходника

```
@{
```

<a id="sym-2083926"></a>

## ir_hierarchical_visitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 93 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit(class ir_variable *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083927"></a>

## ir_hierarchical_visitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 94 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit(class ir_constant *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083928"></a>

## ir_hierarchical_visitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 95 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit(class ir_loop_jump *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083929"></a>

## ir_hierarchical_visitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 111 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit(class ir_dereference_variable *)
```

Комментарий исходника

```
ir_dereference_variable isn't technically a leaf, but it is treated as a
leaf here for a couple reasons.  By not automatically visiting the one
child ir_variable node from the ir_dereference_variable, ir_variable
nodes can always be handled as variable declarations.  Code that used
non-hierarchical visitors had to set an "in a dereference" flag to
determine how to handle an ir_variable.  By forcing the visitor to
handle the ir_variable within the ir_dereference_variable visitor, this
kludge can be avoided.

In addition, I can envision no use for having separate enter and leave
methods.  Anything that could be done in the enter and leave methods
that couldn't just be done in the visit method.
```

<a id="sym-2083930"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 118 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_loop *)
```

Комментарий исходника

```
@{
```

<a id="sym-2083931"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 119 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_loop *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083932"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 120 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_function_signature *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083933"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 121 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_function_signature *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083934"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 122 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_function *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083935"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 123 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_function *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083936"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 124 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_expression *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083937"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 125 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_expression *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083938"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 126 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_texture *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083939"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 127 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_texture *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083940"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 128 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_swizzle *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083941"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 129 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_swizzle *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083942"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 130 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_dereference_array *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083943"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 131 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_dereference_array *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083944"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 132 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_dereference_image *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083945"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 133 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_dereference_image *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083946"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 134 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_dereference_record *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083947"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 135 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_dereference_record *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083948"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 136 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_assignment *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083949"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 137 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_assignment *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083950"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 138 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_call *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083951"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 139 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_call *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083952"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 140 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_return *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083953"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 141 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_return *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083954"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 142 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_discard *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083955"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 143 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_discard *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083956"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 144 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_if *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083957"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 145 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_if *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083958"></a>

## ir_hierarchical_visitor::visit_enter

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 146 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_enter(class ir_atomic *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083959"></a>

## ir_hierarchical_visitor::visit_leave

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 147 · prototype

```
ir_visitor_status ir_hierarchical_visitor::visit_leave(class ir_atomic *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083960"></a>

## ir_hierarchical_visitor::run

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 154 · prototype

```
void ir_hierarchical_visitor::run(struct exec_list * instructions)
```

Комментарий исходника

```
Utility function to process a linked list of instructions with a visitor
```

<a id="sym-2083961"></a>

## visit_tree

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 189 · prototype

```
void visit_tree(ir_instruction * ir,void (* callback)(class ir_instruction * ir,void * data),void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083962"></a>

## visit_list_elements

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 193 · prototype

```
ir_visitor_status visit_list_elements(ir_hierarchical_visitor * v,exec_list * l,bool statement_list=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083963"></a>

## VisitRange

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 198 · prototype

```
ir_visitor_status VisitRange(class ir_visitor * Visitor,ir_instruction * IRFirst,ir_instruction * IRLast,bool bUnsafe=false)
```

Комментарий исходника

```
Using bUnsafe will first make a list of intructions to traverse, then execute them; this is helpful on situations where
we want to replace an existing instruction but can't modify it during the visitor.
```

<a id="sym-2083964"></a>

## VisitRange

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_hierarchical_visitor.h, строка 199 · prototype

```
ir_visitor_status VisitRange(ir_hierarchical_visitor * Visitor,ir_instruction * IRFirst,ir_instruction * IRLast,bool bUnsafe=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083965"></a>

## do_optimization_pass

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 49 · prototype

```
bool do_optimization_pass(exec_list * ir,_mesa_glsl_parse_state * state,bool bPerformGlobalDeadCodeRemoval)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083966"></a>

## do_algebraic

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 51 · prototype

```
bool do_algebraic(_mesa_glsl_parse_state * State,exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083967"></a>

## do_constant_folding

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 52 · prototype

```
bool do_constant_folding(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083968"></a>

## do_constant_variable

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 53 · prototype

```
bool do_constant_variable(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083969"></a>

## do_constant_variable_unlinked

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 54 · prototype

```
bool do_constant_variable_unlinked(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083970"></a>

## do_copy_propagation

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 55 · prototype

```
bool do_copy_propagation(exec_list * instructions,bool conservative=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083971"></a>

## do_copy_propagation_elements

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 56 · prototype

```
bool do_copy_propagation_elements(exec_list * instructions,bool conservative=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083972"></a>

## do_constant_propagation

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 57 · prototype

```
bool do_constant_propagation(exec_list * instructions,bool conservative=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083973"></a>

## do_dead_code

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 58 · prototype

```
bool do_dead_code(exec_list * instructions,bool uniform_locations_assigned)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083974"></a>

## do_dead_code_local

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 59 · prototype

```
bool do_dead_code_local(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083975"></a>

## do_dead_code_unlinked

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 60 · prototype

```
bool do_dead_code_unlinked(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083976"></a>

## do_dead_functions

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 61 · prototype

```
bool do_dead_functions(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083977"></a>

## do_function_inlining

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 62 · prototype

```
bool do_function_inlining(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083978"></a>

## do_lower_jumps

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 63 · prototype

```
bool do_lower_jumps(exec_list * instructions,bool pull_out_jumps=true,bool lower_sub_return=true,bool lower_main_return=false,bool lower_continue=false,bool lower_break=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083979"></a>

## do_lower_texture_projection

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 64 · prototype

```
bool do_lower_texture_projection(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083980"></a>

## do_if_simplification

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 65 · prototype

```
bool do_if_simplification(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083981"></a>

## do_discard_simplification

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 66 · prototype

```
bool do_discard_simplification(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083982"></a>

## lower_if_to_cond_assign

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 67 · prototype

```
bool lower_if_to_cond_assign(exec_list * instructions,unsigned max_depth=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083983"></a>

## do_mat_op_to_vec

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 68 · prototype

```
bool do_mat_op_to_vec(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083984"></a>

## do_noop_swizzle

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 69 · prototype

```
bool do_noop_swizzle(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083985"></a>

## do_structure_splitting

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 70 · prototype

```
bool do_structure_splitting(exec_list * instructions,_mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083986"></a>

## do_swizzle_swizzle

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 71 · prototype

```
bool do_swizzle_swizzle(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083987"></a>

## do_tree_grafting

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 72 · prototype

```
bool do_tree_grafting(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083988"></a>

## do_vec_index_to_cond_assign

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 73 · prototype

```
bool do_vec_index_to_cond_assign(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083989"></a>

## do_vec_index_to_swizzle

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 74 · prototype

```
bool do_vec_index_to_swizzle(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083990"></a>

## lower_discard

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 75 · prototype

```
bool lower_discard(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083991"></a>

## lower_instructions

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 76 · prototype

```
bool lower_instructions(exec_list * instructions,unsigned what_to_lower)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083992"></a>

## lower_noise

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 77 · prototype

```
bool lower_noise(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083993"></a>

## lower_variable_index_to_cond_assign

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 78 · prototype

```
bool lower_variable_index_to_cond_assign(exec_list * instructions,bool lower_input,bool lower_output,bool lower_temp,bool lower_uniform)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083994"></a>

## lower_quadop_vector

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 80 · prototype

```
bool lower_quadop_vector(exec_list * instructions,bool dont_lower_swz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083995"></a>

## lower_clip_distance

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 81 · prototype

```
bool lower_clip_distance(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083996"></a>

## lower_output_reads

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 82 · prototype

```
void lower_output_reads(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083997"></a>

## optimize_redundant_jumps

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 83 · prototype

```
bool optimize_redundant_jumps(exec_list * instructions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083998"></a>

## optimize_split_arrays

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 84 · prototype

```
bool optimize_split_arrays(exec_list * instructions,bool linked)
```

Реализация для этой записи пока не установлена.

<a id="sym-2083999"></a>

## compare_index_block

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_optimization.h, строка 87 · prototype

```
ir_rvalue * compare_index_block(exec_list * instructions,ir_variable * index,unsigned base,unsigned components,void * mem_ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2084000"></a>

## _mesa_print_ir

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ir_print_visitor.h, строка 38 · prototype

```
void _mesa_print_ir(exec_list * instructions,struct _mesa_glsl_parse_state * state)
```

Реализация для этой записи пока не установлена.

