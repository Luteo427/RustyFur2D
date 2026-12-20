# Записи 279001–280000

[По модулям](README.md) · [Предыдущий том](symbols-0279.md) · [Следующий том](symbols-0281.md)

<a id="sym-279001"></a>

## reflection_BaseType_is_known_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_reader.h, строка 213 · function

```
int reflection_BaseType_is_known_value(reflection_BaseType_enum_t value)
```

AST · строки 213–237

```
215 Выбор ветви — switch (value)
216   Ветка reflection_BaseType_None
216     Возвращает 1
217   Ветка reflection_BaseType_UType
217     Возвращает 1
218   Ветка reflection_BaseType_Bool
218     Возвращает 1
219   Ветка reflection_BaseType_Byte
219     Возвращает 1
220   Ветка reflection_BaseType_UByte
220     Возвращает 1
221   Ветка reflection_BaseType_Short
221     Возвращает 1
222   Ветка reflection_BaseType_UShort
222     Возвращает 1
223   Ветка reflection_BaseType_Int
223     Возвращает 1
224   Ветка reflection_BaseType_UInt
224     Возвращает 1
225   Ветка reflection_BaseType_Long
225     Возвращает 1
226   Ветка reflection_BaseType_ULong
226     Возвращает 1
227   Ветка reflection_BaseType_Float
227     Возвращает 1
228   Ветка reflection_BaseType_Double
228     Возвращает 1
229   Ветка reflection_BaseType_String
229     Возвращает 1
230   Ветка reflection_BaseType_Vector
230     Возвращает 1
231   Ветка reflection_BaseType_Obj
231     Возвращает 1
232   Ветка reflection_BaseType_Union
232     Возвращает 1
233   Ветка reflection_BaseType_Array
233     Возвращает 1
234   Ветка reflection_BaseType_MaxBaseType
234     Возвращает 1
235   Ветка default
235     Возвращает 0
```

<a id="sym-279002"></a>

## reflection_Type_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 12 · prototype

```
int reflection_Type_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0280.md#sym-279011)

<a id="sym-279003"></a>

## reflection_KeyValue_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 13 · prototype

```
int reflection_KeyValue_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0280.md#sym-279016)

<a id="sym-279004"></a>

## reflection_EnumVal_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 14 · prototype

```
int reflection_EnumVal_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0280.md#sym-279021)

<a id="sym-279005"></a>

## reflection_Enum_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 15 · prototype

```
int reflection_Enum_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0280.md#sym-279026)

<a id="sym-279006"></a>

## reflection_Field_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 16 · prototype

```
int reflection_Field_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0280.md#sym-279031)

<a id="sym-279007"></a>

## reflection_Object_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 17 · prototype

```
int reflection_Object_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0280.md#sym-279036)

<a id="sym-279008"></a>

## reflection_RPCCall_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 18 · prototype

```
int reflection_RPCCall_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0280.md#sym-279041)

<a id="sym-279009"></a>

## reflection_Service_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 19 · prototype

```
int reflection_Service_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0280.md#sym-279046)

<a id="sym-279010"></a>

## reflection_Schema_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 20 · prototype

```
int reflection_Schema_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0280.md#sym-279051)

<a id="sym-279011"></a>

## reflection_Type_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 22 · function

```
int reflection_Type_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 22–30

```
24 Объявляет — int ret;
25 Если ((ret = flatcc_verify_field(td, 0, 1, 1) /* base_type */))
25   Возвращает ret
26 Если ((ret = flatcc_verify_field(td, 1, 1, 1) /* element */))
26   Возвращает ret
27 Если ((ret = flatcc_verify_field(td, 2, 4, 4) /* index */))
27   Возвращает ret
28 Если ((ret = flatcc_verify_field(td, 3, 2, 2) /* fixed_length */))
28   Возвращает ret
29 Возвращает flatcc_verify_ok
```

<a id="sym-279012"></a>

## reflection_Type_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 32 · function

```
int reflection_Type_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_Type_identifier, &reflection_Type_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_Type_identifier, &reflection_Type_verify_table)
```

<a id="sym-279013"></a>

## reflection_Type_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 37 · function

```
int reflection_Type_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_Type_type_identifier, &reflection_Type_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_Type_type_identifier, &reflection_Type_verify_table)
```

<a id="sym-279014"></a>

## reflection_Type_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 42 · function

```
int reflection_Type_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &reflection_Type_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &reflection_Type_verify_table)
```

<a id="sym-279015"></a>

## reflection_Type_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 47 · function

```
int reflection_Type_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &reflection_Type_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &reflection_Type_verify_table)
```

<a id="sym-279016"></a>

## reflection_KeyValue_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 52 · function

```
int reflection_KeyValue_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 52–58

```
54 Объявляет — int ret;
55 Если ((ret = flatcc_verify_string_field(td, 0, 1) /* key */))
55   Возвращает ret
56 Если ((ret = flatcc_verify_string_field(td, 1, 0) /* value */))
56   Возвращает ret
57 Возвращает flatcc_verify_ok
```

<a id="sym-279017"></a>

## reflection_KeyValue_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 60 · function

```
int reflection_KeyValue_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_KeyValue_identifier, &reflection_KeyValue_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_KeyValue_identifier, &reflection_KeyValue_verify_table)
```

<a id="sym-279018"></a>

## reflection_KeyValue_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 65 · function

```
int reflection_KeyValue_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_KeyValue_type_identifier, &reflection_KeyValue_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_KeyValue_type_identifier, &reflection_KeyValue_verify_table)
```

<a id="sym-279019"></a>

## reflection_KeyValue_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 70 · function

```
int reflection_KeyValue_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &reflection_KeyValue_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &reflection_KeyValue_verify_table)
```

<a id="sym-279020"></a>

## reflection_KeyValue_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 75 · function

```
int reflection_KeyValue_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &reflection_KeyValue_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &reflection_KeyValue_verify_table)
```

<a id="sym-279021"></a>

## reflection_EnumVal_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 80 · function

```
int reflection_EnumVal_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 80–89

```
82 Объявляет — int ret;
83 Если ((ret = flatcc_verify_string_field(td, 0, 1) /* name */))
83   Возвращает ret
84 Если ((ret = flatcc_verify_field(td, 1, 8, 8) /* value */))
84   Возвращает ret
85 Если ((ret = flatcc_verify_table_field(td, 2, 0, &reflection_Object_verify_table) /* object */))
85   Возвращает ret
86 Если ((ret = flatcc_verify_table_field(td, 3, 0, &reflection_Type_verify_table) /* union_type */))
86   Возвращает ret
87 Если ((ret = flatcc_verify_string_vector_field(td, 4, 0) /* documentation */))
87   Возвращает ret
88 Возвращает flatcc_verify_ok
```

<a id="sym-279022"></a>

## reflection_EnumVal_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 91 · function

```
int reflection_EnumVal_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_EnumVal_identifier, &reflection_EnumVal_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_EnumVal_identifier, &reflection_EnumVal_verify_table)
```

<a id="sym-279023"></a>

## reflection_EnumVal_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 96 · function

```
int reflection_EnumVal_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_EnumVal_type_identifier, &reflection_EnumVal_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_EnumVal_type_identifier, &reflection_EnumVal_verify_table)
```

<a id="sym-279024"></a>

## reflection_EnumVal_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 101 · function

```
int reflection_EnumVal_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &reflection_EnumVal_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &reflection_EnumVal_verify_table)
```

<a id="sym-279025"></a>

## reflection_EnumVal_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 106 · function

```
int reflection_EnumVal_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &reflection_EnumVal_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &reflection_EnumVal_verify_table)
```

<a id="sym-279026"></a>

## reflection_Enum_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 111 · function

```
int reflection_Enum_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 111–121

```
113 Объявляет — int ret;
114 Если ((ret = flatcc_verify_string_field(td, 0, 1) /* name */))
114   Возвращает ret
115 Если ((ret = flatcc_verify_table_vector_field(td, 1, 1, &reflection_EnumVal_verify_table) /* values */))
115   Возвращает ret
116 Если ((ret = flatcc_verify_field(td, 2, 1, 1) /* is_union */))
116   Возвращает ret
117 Если ((ret = flatcc_verify_table_field(td, 3, 1, &reflection_Type_verify_table) /* underlying_type */))
117   Возвращает ret
118 Если ((ret = flatcc_verify_table_vector_field(td, 4, 0, &reflection_KeyValue_verify_table) /* attributes */))
118   Возвращает ret
119 Если ((ret = flatcc_verify_string_vector_field(td, 5, 0) /* documentation */))
119   Возвращает ret
120 Возвращает flatcc_verify_ok
```

<a id="sym-279027"></a>

## reflection_Enum_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 123 · function

```
int reflection_Enum_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_Enum_identifier, &reflection_Enum_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_Enum_identifier, &reflection_Enum_verify_table)
```

<a id="sym-279028"></a>

## reflection_Enum_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 128 · function

```
int reflection_Enum_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_Enum_type_identifier, &reflection_Enum_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_Enum_type_identifier, &reflection_Enum_verify_table)
```

<a id="sym-279029"></a>

## reflection_Enum_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 133 · function

```
int reflection_Enum_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &reflection_Enum_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &reflection_Enum_verify_table)
```

<a id="sym-279030"></a>

## reflection_Enum_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 138 · function

```
int reflection_Enum_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &reflection_Enum_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &reflection_Enum_verify_table)
```

<a id="sym-279031"></a>

## reflection_Field_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 143 · function

```
int reflection_Field_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 143–159

```
145 Объявляет — int ret;
146 Если ((ret = flatcc_verify_string_field(td, 0, 1) /* name */))
146   Возвращает ret
147 Если ((ret = flatcc_verify_table_field(td, 1, 1, &reflection_Type_verify_table) /* type */))
147   Возвращает ret
148 Если ((ret = flatcc_verify_field(td, 2, 2, 2) /* id */))
148   Возвращает ret
149 Если ((ret = flatcc_verify_field(td, 3, 2, 2) /* offset */))
149   Возвращает ret
150 Если ((ret = flatcc_verify_field(td, 4, 8, 8) /* default_integer */))
150   Возвращает ret
151 Если ((ret = flatcc_verify_field(td, 5, 8, 8) /* default_real */))
151   Возвращает ret
152 Если ((ret = flatcc_verify_field(td, 6, 1, 1) /* deprecated */))
152   Возвращает ret
153 Если ((ret = flatcc_verify_field(td, 7, 1, 1) /* required */))
153   Возвращает ret
154 Если ((ret = flatcc_verify_field(td, 8, 1, 1) /* key */))
154   Возвращает ret
155 Если ((ret = flatcc_verify_table_vector_field(td, 9, 0, &reflection_KeyValue_verify_table) /* attributes */))
155   Возвращает ret
156 Если ((ret = flatcc_verify_string_vector_field(td, 10, 0) /* documentation */))
156   Возвращает ret
157 Если ((ret = flatcc_verify_field(td, 11, 1, 1) /* optional */))
157   Возвращает ret
158 Возвращает flatcc_verify_ok
```

<a id="sym-279032"></a>

## reflection_Field_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 161 · function

```
int reflection_Field_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_Field_identifier, &reflection_Field_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_Field_identifier, &reflection_Field_verify_table)
```

<a id="sym-279033"></a>

## reflection_Field_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 166 · function

```
int reflection_Field_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_Field_type_identifier, &reflection_Field_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_Field_type_identifier, &reflection_Field_verify_table)
```

<a id="sym-279034"></a>

## reflection_Field_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 171 · function

```
int reflection_Field_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &reflection_Field_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &reflection_Field_verify_table)
```

<a id="sym-279035"></a>

## reflection_Field_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 176 · function

```
int reflection_Field_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &reflection_Field_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &reflection_Field_verify_table)
```

<a id="sym-279036"></a>

## reflection_Object_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 181 · function

```
int reflection_Object_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 181–192

```
183 Объявляет — int ret;
184 Если ((ret = flatcc_verify_string_field(td, 0, 1) /* name */))
184   Возвращает ret
185 Если ((ret = flatcc_verify_table_vector_field(td, 1, 1, &reflection_Field_verify_table) /* fields */))
185   Возвращает ret
186 Если ((ret = flatcc_verify_field(td, 2, 1, 1) /* is_struct */))
186   Возвращает ret
187 Если ((ret = flatcc_verify_field(td, 3, 4, 4) /* minalign */))
187   Возвращает ret
188 Если ((ret = flatcc_verify_field(td, 4, 4, 4) /* bytesize */))
188   Возвращает ret
189 Если ((ret = flatcc_verify_table_vector_field(td, 5, 0, &reflection_KeyValue_verify_table) /* attributes */))
189   Возвращает ret
190 Если ((ret = flatcc_verify_string_vector_field(td, 6, 0) /* documentation */))
190   Возвращает ret
191 Возвращает flatcc_verify_ok
```

<a id="sym-279037"></a>

## reflection_Object_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 194 · function

```
int reflection_Object_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_Object_identifier, &reflection_Object_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_Object_identifier, &reflection_Object_verify_table)
```

<a id="sym-279038"></a>

## reflection_Object_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 199 · function

```
int reflection_Object_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_Object_type_identifier, &reflection_Object_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_Object_type_identifier, &reflection_Object_verify_table)
```

<a id="sym-279039"></a>

## reflection_Object_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 204 · function

```
int reflection_Object_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &reflection_Object_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &reflection_Object_verify_table)
```

<a id="sym-279040"></a>

## reflection_Object_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 209 · function

```
int reflection_Object_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &reflection_Object_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &reflection_Object_verify_table)
```

<a id="sym-279041"></a>

## reflection_RPCCall_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 214 · function

```
int reflection_RPCCall_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 214–223

```
216 Объявляет — int ret;
217 Если ((ret = flatcc_verify_string_field(td, 0, 1) /* name */))
217   Возвращает ret
218 Если ((ret = flatcc_verify_table_field(td, 1, 1, &reflection_Object_verify_table) /* request */))
218   Возвращает ret
219 Если ((ret = flatcc_verify_table_field(td, 2, 1, &reflection_Object_verify_table) /* response */))
219   Возвращает ret
220 Если ((ret = flatcc_verify_table_vector_field(td, 3, 0, &reflection_KeyValue_verify_table) /* attributes */))
220   Возвращает ret
221 Если ((ret = flatcc_verify_string_vector_field(td, 4, 0) /* documentation */))
221   Возвращает ret
222 Возвращает flatcc_verify_ok
```

<a id="sym-279042"></a>

## reflection_RPCCall_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 225 · function

```
int reflection_RPCCall_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_RPCCall_identifier, &reflection_RPCCall_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_RPCCall_identifier, &reflection_RPCCall_verify_table)
```

<a id="sym-279043"></a>

## reflection_RPCCall_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 230 · function

```
int reflection_RPCCall_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_RPCCall_type_identifier, &reflection_RPCCall_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_RPCCall_type_identifier, &reflection_RPCCall_verify_table)
```

<a id="sym-279044"></a>

## reflection_RPCCall_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 235 · function

```
int reflection_RPCCall_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &reflection_RPCCall_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &reflection_RPCCall_verify_table)
```

<a id="sym-279045"></a>

## reflection_RPCCall_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 240 · function

```
int reflection_RPCCall_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &reflection_RPCCall_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &reflection_RPCCall_verify_table)
```

<a id="sym-279046"></a>

## reflection_Service_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 245 · function

```
int reflection_Service_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 245–253

```
247 Объявляет — int ret;
248 Если ((ret = flatcc_verify_string_field(td, 0, 1) /* name */))
248   Возвращает ret
249 Если ((ret = flatcc_verify_table_vector_field(td, 1, 0, &reflection_RPCCall_verify_table) /* calls */))
249   Возвращает ret
250 Если ((ret = flatcc_verify_table_vector_field(td, 2, 0, &reflection_KeyValue_verify_table) /* attributes */))
250   Возвращает ret
251 Если ((ret = flatcc_verify_string_vector_field(td, 3, 0) /* documentation */))
251   Возвращает ret
252 Возвращает flatcc_verify_ok
```

<a id="sym-279047"></a>

## reflection_Service_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 255 · function

```
int reflection_Service_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_Service_identifier, &reflection_Service_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_Service_identifier, &reflection_Service_verify_table)
```

<a id="sym-279048"></a>

## reflection_Service_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 260 · function

```
int reflection_Service_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_Service_type_identifier, &reflection_Service_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_Service_type_identifier, &reflection_Service_verify_table)
```

<a id="sym-279049"></a>

## reflection_Service_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 265 · function

```
int reflection_Service_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &reflection_Service_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &reflection_Service_verify_table)
```

<a id="sym-279050"></a>

## reflection_Service_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 270 · function

```
int reflection_Service_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &reflection_Service_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &reflection_Service_verify_table)
```

<a id="sym-279051"></a>

## reflection_Schema_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 275 · function

```
int reflection_Schema_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 275–285

```
277 Объявляет — int ret;
278 Если ((ret = flatcc_verify_table_vector_field(td, 0, 1, &reflection_Object_verify_table) /* objects */))
278   Возвращает ret
279 Если ((ret = flatcc_verify_table_vector_field(td, 1, 1, &reflection_Enum_verify_table) /* enums */))
279   Возвращает ret
280 Если ((ret = flatcc_verify_string_field(td, 2, 0) /* file_ident */))
280   Возвращает ret
281 Если ((ret = flatcc_verify_string_field(td, 3, 0) /* file_ext */))
281   Возвращает ret
282 Если ((ret = flatcc_verify_table_field(td, 4, 0, &reflection_Object_verify_table) /* root_table */))
282   Возвращает ret
283 Если ((ret = flatcc_verify_table_vector_field(td, 5, 0, &reflection_Service_verify_table) /* services */))
283   Возвращает ret
284 Возвращает flatcc_verify_ok
```

<a id="sym-279052"></a>

## reflection_Schema_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 287 · function

```
int reflection_Schema_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_Schema_identifier, &reflection_Schema_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_Schema_identifier, &reflection_Schema_verify_table)
```

<a id="sym-279053"></a>

## reflection_Schema_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 292 · function

```
int reflection_Schema_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, reflection_Schema_type_identifier, &reflection_Schema_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает flatcc_verify_table_as_root(buf, bufsiz, reflection_Schema_type_identifier, &reflection_Schema_verify_table)
```

<a id="sym-279054"></a>

## reflection_Schema_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 297 · function

```
int reflection_Schema_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &reflection_Schema_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &reflection_Schema_verify_table)
```

<a id="sym-279055"></a>

## reflection_Schema_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_verifier.h, строка 302 · function

```
int reflection_Schema_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &reflection_Schema_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &reflection_Schema_verify_table)
```

<a id="sym-279056"></a>

## cdump

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/support/cdump.h, строка 11 · function

```
void cdump(const char * name,void * addr,size_t len,FILE * fp)
```

AST · строки 11–32

```
12 Объявляет — unsigned int i;
13 Объявляет — unsigned char *pc = (unsigned char*)addr;
16 Записывает в name значение name ? name : "dump"
17 Вызывает fprintf(fp, "const unsigned char %s[] = {", name)
20 Цикл — for (i = 0; i < (unsigned int)len; i++)
23   Если ((i % 16) == 0)
24     Вызывает fprintf(fp, "\n   ")
25   Иначе
25     Если ((i % 8) == 0)
26       Вызывает fprintf(fp, "   ")
29   Вызывает fprintf(fp, " 0x%02x,", pc[i])
31 Вызывает fprintf(fp, "\n};\n")
```

<a id="sym-279057"></a>

## elapsed_realtime

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/support/elapsed.h, строка 13 · function

```
double elapsed_realtime(void)
```

AST · строки 13–20

```
14 Объявляет — static struct timeval t0;
15 Объявляет — struct timeval tv;
16 Вызывает gettimeofday(&tv, 0)
17 Если (!t0.tv_sec)
18   Записывает в t0 значение tv
19 Возвращает (double)(tv.tv_sec - t0.tv_sec) + (double)(tv.tv_usec - t0.tv_usec) / 1e6
```

<a id="sym-279058"></a>

## show_benchmark

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/support/elapsed.h, строка 42 · function

```
int show_benchmark(const char * descr,double t1,double t2,size_t size,int rep,const char * reptext)
```

AST · строки 42–67

```
44 Объявляет — double tdiff = t2 - t1;
45 Объявляет — double nstime;
47 Вызывает printf("operation: %s\n", descr)
48 Вызывает printf("elapsed time: %.3f (s)\n", tdiff)
49 Вызывает printf("iterations: %d\n", rep)
50 Вызывает printf("size: %lu (bytes)\n", (unsigned long)size)
51 Вызывает printf("bandwidth: %.3f (MB/s)\n", (double)rep * (double)size / 1e6 / tdiff)
52 Вызывает printf("throughput in ops per sec: %.3f\n", rep / tdiff)
53 Если (reptext && rep != 1)
54   Вызывает printf("throughput in %s ops per sec: %.3f\n", reptext, 1 / tdiff)
56 Записывает в nstime значение tdiff * 1e9 / rep
57 Если (nstime < 1000)
58   Вызывает printf("time per op: %.3f (ns)\n", nstime)
59 Иначе
59   Если (nstime < 1e6)
60     Вызывает printf("time per op: %.3f (us)\n", nstime / 1000)
61   Иначе
61     Если (nstime < 1e9)
62       Вызывает printf("time per op: %.3f (ms)\n", nstime / 1e6)
63     Иначе
64       Вызывает printf("time per op: %.3f (s)\n", nstime / 1e9)
66 Возвращает 0
```

<a id="sym-279059"></a>

## hexdump

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/support/hexdump.h, строка 11 · function

```
void hexdump(const char * desc,const void * addr,size_t len,FILE * fp)
```

AST · строки 11–41

```
12 Объявляет — unsigned int i;
13 Объявляет — unsigned char buf[17];
14 Объявляет — const unsigned char *pc = (const unsigned char*)addr;
17 Если (desc != NULL)
17   Вызывает fprintf(fp, "%s:\n", desc)
19 Цикл — for (i = 0; i < (unsigned int)len; i++)
21   Если ((i % 16) == 0)
22     Если (i != 0)
22       Вызывает fprintf(fp, "  |%s|\n", buf)
23     Вызывает fprintf(fp, "%08x ", i)
24   Иначе
24     Если ((i % 8) == 0)
25       Вызывает fprintf(fp, " ")
27   Вызывает fprintf(fp, " %02x", pc[i])
28   Если ((pc[i] < 0x20) || (pc[i] > 0x7e))
29     Записывает в buf[i % 16] значение '.'
30   Иначе
31     Записывает в buf[i % 16] значение pc[i]
33   Записывает в buf[(i % 16) + 1] значение '\0'
35 Если (i % 16 <= 8 && i % 16 != 0)
35   Вызывает fprintf(fp, " ")
36 Цикл с условием — while ((i % 16) != 0)
37   Вызывает fprintf(fp, "   ")
38   Операция — i++
40 Вызывает fprintf(fp, "  |%s|\n", buf)
```

<a id="sym-279060"></a>

## readfile

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/support/readfile.h, строка 11 · function

```
char * readfile(const char * filename,size_t max_size,size_t * size_out)
```

AST · строки 11–60

```
13 Объявляет — FILE *fp;
14 Объявляет — long k;
15 Объявляет — size_t size, pos, n, _out;
16 Объявляет — char *buf;
18 Записывает в size_out значение size_out ? size_out : &_out
20 Записывает в fp значение fopen(filename, "rb")
21 Записывает в size значение 0
22 Записывает в buf значение 0
24 Если (!fp)
25   Переходит к метке — goto fail;
27 Вызывает fseek(fp, 0L, SEEK_END)
28 Записывает в k значение ftell(fp)
29 Если (k < 0)
29   Переходит к метке — goto fail;
30 Записывает в size значение (size_t)k
31 Записывает в *size_out значение size
32 Если (max_size > 0 && size > max_size)
33   Переходит к метке — goto fail;
35 Вызывает rewind(fp)
36 Записывает в buf значение (char *)malloc(size ? size : 1)
37 Если (!buf)
38   Переходит к метке — goto fail;
40 Записывает в pos значение 0
41 Цикл с условием — while ((n = fread(buf + pos, 1, size - pos, fp)))
42   Обновляет pos операцией += с n
44 Если (pos != size)
45   Переходит к метке — goto fail;
47 Вызывает fclose(fp)
48 Записывает в *size_out значение size
49 Возвращает buf
51 Операция — fail: if (fp) { fclose(fp); }
55 Если (buf)
56   Вызывает free(buf)
58 Записывает в *size_out значение size
59 Возвращает 0
```

<a id="sym-279061"></a>

## iree_async_address_from_ipv4

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/address.h, строка 47 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_address_from_ipv4(iree_string_view_t host,uint16_t port,iree_async_address_t * out_address)
```

Комментарий исходника

```
Constructs an IPv4 address from a dotted-quad string and port.
|host| may be empty for INADDR_ANY.
```

<a id="sym-279062"></a>

## iree_async_address_from_ipv6

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/address.h, строка 52 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_address_from_ipv6(iree_string_view_t host,uint16_t port,iree_async_address_t * out_address)
```

Комментарий исходника

```
Constructs an IPv6 address from a colon-hex string and port.
|host| may be empty for in6addr_any.
```

<a id="sym-279063"></a>

## iree_async_address_from_unix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/address.h, строка 58 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_address_from_unix(iree_string_view_t path,iree_async_address_t * out_address)
```

Комментарий исходника

```
Constructs a Unix domain socket address from a filesystem path.
Paths prefixed with '@' are treated as abstract namespace sockets
(Linux/Android only; returns IREE_STATUS_UNAVAILABLE on other platforms).
```

<a id="sym-279064"></a>

## iree_async_address_from_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/address.h, строка 69 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_address_from_string(iree_string_view_t address_str,iree_async_address_t * out_address)
```

Комментарий исходника

```
Parses an address string into an iree_async_address_t.
Recognized formats:
IPv4:  "host:port"    (e.g., "127.0.0.1:8080", ":0" for INADDR_ANY)
IPv6:  "[host]:port"  (e.g., "[::1]:80", "[fe80::1%3]:443")
Unix:  "unix:path"    (e.g., "unix:/tmp/sock", "unix:@abstract")

Port must be a decimal integer in [0, 65535] with no leading zeros.
The formats match those produced by iree_async_address_format().
```

<a id="sym-279065"></a>

## iree_async_address_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/address.h, строка 82 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_address_format(const iree_async_address_t * address,iree_host_size_t buffer_capacity,char * buffer,iree_string_view_t * out_value)
```

Комментарий исходника

```
Formats an address as a human-readable string (e.g. "127.0.0.1:8080").
Writes up to |buffer_capacity| bytes to |buffer| (no NUL terminator).
On success, |out_value| is set to a view into |buffer| with the formatted
string. Returns IREE_STATUS_OUT_OF_RANGE if |buffer_capacity| is
insufficient.
```

<a id="sym-279066"></a>

## iree_async_htons

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/address_impl.h, строка 28 · function

```
uint16_t iree_async_htons(uint16_t value)
```

AST · строки 28–34

```
29 Ветка препроцессора — #if defined(IREE_ENDIANNESS_LITTLE)
30   Возвращает (uint16_t)((value >> 8) | (value << 8))
31   Ветка препроцессора — #else
32     Возвращает value
```

<a id="sym-279067"></a>

## iree_async_ntohs

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/address_impl.h, строка 38 · function

```
uint16_t iree_async_ntohs(uint16_t value)
```

AST · строки 38–44

```
39 Ветка препроцессора — #if defined(IREE_ENDIANNESS_LITTLE)
40   Возвращает (uint16_t)((value >> 8) | (value << 8))
41   Ветка препроцессора — #else
42     Возвращает value
```

<a id="sym-279068"></a>

## iree_async_address_parse_ipv4

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/address_impl.h, строка 58 · prototype

```
iree_status_t iree_async_address_parse_ipv4(iree_string_view_t host,uint8_t out_octets[4])
```

Комментарий исходника

```
Parses a dotted-quad IPv4 address string into 4 bytes in network order.
Validates:
- Exactly 4 decimal octets separated by 3 dots
- Each octet in range [0, 255]
- No leading zeros (rejects "01.02.03.04")
- No trailing characters after the fourth octet
- No hex digits, whitespace, or empty octets
Returns IREE_STATUS_INVALID_ARGUMENT on any validation failure.
```

<a id="sym-279069"></a>

## iree_async_address_format_ipv4

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/address_impl.h, строка 66 · prototype

```
iree_host_size_t iree_async_address_format_ipv4(const uint8_t octets[4],uint16_t port,char * buffer)
```

Комментарий исходника

```
Formats an IPv4 address and port as "o.o.o.o:p" into |buffer|.
|buffer| must have at least IREE_ASYNC_ADDRESS_MAX_FORMAT_LENGTH bytes.
|octets| is the 4-byte address in network order.
|port| is in host byte order.
Returns the number of characters written (no NUL is appended).
```

<a id="sym-279070"></a>

## iree_async_address_parse_ipv6

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/address_impl.h, строка 83 · prototype

```
iree_status_t iree_async_address_parse_ipv6(iree_string_view_t host,uint8_t out_bytes[16])
```

Комментарий исходника

```
Parses a colon-hex IPv6 address string into 16 bytes in network order.
Supports:
- Full 8-group form (2001:0db8:0000:0000:0000:0000:0000:0001)
- Zero compression with :: (at most one occurrence)
- IPv4-mapped form (::ffff:192.168.1.1)
Validates:
- 1-8 groups of 1-4 hex digits
- At most one :: for zero compression
- No invalid hex characters
Returns IREE_STATUS_INVALID_ARGUMENT on any validation failure.
```

<a id="sym-279071"></a>

## iree_async_address_format_ipv6

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/address_impl.h, строка 99 · prototype

```
iree_host_size_t iree_async_address_format_ipv6(const uint8_t bytes[16],uint16_t port,uint32_t scope_id,char * buffer)
```

Комментарий исходника

```
Formats an IPv6 address and port as "[addr]:p" using RFC 5952 shortest form.
|buffer| must have at least IREE_ASYNC_ADDRESS_MAX_FORMAT_LENGTH bytes.
Rules applied:
- Longest run of consecutive all-zero 16-bit groups replaced with ::
- Ties broken by leftmost run
- Single zero group is NOT compressed (remains "0")
- Hex digits in lowercase, no leading zeros in groups
- IPv4-mapped addresses (::ffff:0:0/96 prefix) shown as [::ffff:a.b.c.d]
- Non-zero scope_id appended as %<id> inside brackets
|bytes| is the 16-byte address in network order.
|port| is in host byte order.
|scope_id| is the interface scope (0 means none, omitted from output).
Returns the number of characters written (no NUL is appended).
```

<a id="sym-279072"></a>

## iree_async_address_format_unix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/address_impl.h, строка 113 · prototype

```
iree_host_size_t iree_async_address_format_unix(iree_string_view_t path,bool is_abstract,char * buffer)
```

Комментарий исходника

```
Formats a Unix socket path as "unix:/path" or "unix:@name" (abstract).
|buffer| must have at least IREE_ASYNC_ADDRESS_MAX_FORMAT_LENGTH bytes.
|path| is the socket path (for abstract, this is the name without the
leading NUL byte). |is_abstract| indicates abstract namespace.
Returns the number of characters written (no NUL is appended).
```

<a id="sym-279073"></a>

## iree_async_affinity_any

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/affinity.h, строка 80 · function

```
iree_async_affinity_t iree_async_affinity_any(void)
```

AST · строки 80–86

```
81 Объявляет — iree_async_affinity_t affinity;
82 Вызывает memset(&affinity, 0, sizeof(affinity))
83 Записывает в affinity.numa_node значение IREE_ASYNC_AFFINITY_NUMA_NODE_ANY
84 Вызывает iree_thread_affinity_set_any(&affinity.cpu_affinity)
85 Возвращает affinity
```

<a id="sym-279074"></a>

## iree_async_query_affinities

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/affinity.h, строка 99 · prototype

```
iree_status_t iree_async_query_affinities(iree_allocator_t allocator,iree_async_affinity_t ** out_affinities,iree_host_size_t * out_count)
```

Комментарий исходника

```
Queries system topology and returns one affinity per locality domain.

On a typical multi-GPU server: one domain per CPU complex (shared L3 +
local DRAM + attached PCIe devices). On single-socket systems: one domain.

The caller owns the returned array and must free it with |allocator|.
|out_count| is set to the number of domains found.

Discovery uses platform-specific mechanisms:
Linux: /sys/devices/system/node/ (NUMA nodes) + PCIe topology
Other: falls back to a single domain covering the entire system
```

<a id="sym-279075"></a>

## iree_async_buffer_lease_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/buffer_pool.h, строка 154 · function

```
void iree_async_buffer_lease_release(iree_async_buffer_lease_t * lease)
```

AST · строки 154–164

```
156 Если (!lease)
156   Завершает вызов без значения
157 Объявляет — iree_async_buffer_recycle_callback_t release = lease->release;
158 Если (release.fn)
159   Объявляет — iree_async_buffer_index_t buffer_index = lease->buffer_index;
161   Записывает в lease->release значение iree_async_buffer_recycle_callback_null()
162   Вызывает release.fn(release.user_data, buffer_index)
```

<a id="sym-279076"></a>

## iree_async_buffer_pool_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/buffer_pool.h, строка 180 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_buffer_pool_allocate(iree_async_region_t * region,iree_allocator_t allocator,iree_async_buffer_pool_t ** out_pool)
```

Комментарий исходника

```
Allocates a buffer pool over a registered region.

The pool provides lock-free acquire/release over the buffers described by
the region. The region must have been created via register_slab and must
outlive the pool (the pool retains a reference).

The region's buffer_count and buffer_size are used to configure the pool.
All buffers start as available in the freelist.

On failure, no resources are leaked and |out_pool| is set to NULL.
```

<a id="sym-279077"></a>

## iree_async_buffer_pool_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/buffer_pool.h, строка 193 · prototype

```
IREE_API_EXPORT void iree_async_buffer_pool_free(iree_async_buffer_pool_t * pool)
```

Комментарий исходника

```
Frees a buffer pool (local or shared). The caller must ensure all I/O
operations using buffers from this pool have completed.

For local pools: all leases must have been returned (asserted in debug).
For shared pools: other processes may still hold leases; this only releases
the process-local handle and region reference. The shared memory freelist
remains valid for other processes until the shared memory is unmapped.

Releases the region reference acquired during allocation/create/open.
```

<a id="sym-279078"></a>

## iree_async_buffer_pool_shared_storage_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/buffer_pool.h, строка 208 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_buffer_pool_shared_storage_size(iree_host_size_t buffer_count,iree_host_size_t * out_size)
```

Комментарий исходника

```
Returns the shared memory storage size (bytes) needed for pool metadata
at the given buffer count. The caller allocates at least this much shared
memory and passes it to create_shared/open_shared.

The storage holds an immutable header, the atomic freelist packed state,
and the freelist slot array. Buffer data is NOT included — the caller
manages buffer memory separately (typically in the same or adjacent SHM
region, wrapped as a slab).
```

<a id="sym-279079"></a>

## iree_async_buffer_pool_create_shared

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/buffer_pool.h, строка 226 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_buffer_pool_create_shared(void * shared_memory,iree_host_size_t shared_memory_size,iree_async_region_t * region,iree_allocator_t allocator,iree_async_buffer_pool_t ** out_pool)
```

Комментарий исходника

```
Initializes shared pool metadata in |shared_memory| and creates a
process-local pool handle.

|shared_memory| must point to at least
iree_async_buffer_pool_shared_storage_size(region->buffer_count) bytes of
shared memory (e.g., from iree_shm_create). The region is zeroed and
populated with a magic/version header and an initialized freelist with all
buffer indices available.

|region| is this process's proactor registration for the buffer data
(created via iree_async_slab_wrap + iree_async_proactor_register_slab on
the shared buffer memory). The pool retains a reference to the region.

Only one process should call create_shared for a given shared memory
region; other processes call open_shared to bind to the existing state.
```

<a id="sym-279080"></a>

## iree_async_buffer_pool_open_shared

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/buffer_pool.h, строка 242 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_buffer_pool_open_shared(void * shared_memory,iree_host_size_t shared_memory_size,iree_async_region_t * region,iree_allocator_t allocator,iree_async_buffer_pool_t ** out_pool)
```

Комментарий исходника

```
Opens an existing shared pool from |shared_memory| and creates a
process-local pool handle.

Validates the header magic, version, buffer_size, and buffer_count against
the provided region. Returns a specific error status on any mismatch.
Does NOT reinitialize the freelist — binds to the existing shared state.

|region| is this process's proactor registration for the same buffer data
that the creator registered. The pool retains a reference to the region.

Multiple processes may open the same shared pool concurrently.
```

<a id="sym-279081"></a>

## iree_async_buffer_pool_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/buffer_pool.h, строка 265 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_buffer_pool_acquire(iree_async_buffer_pool_t * pool,iree_async_buffer_lease_t * out_lease)
```

Комментарий исходника

```
Acquires a buffer from the pool for filling and sending.

On success, |out_lease| is populated with a span covering the acquired
buffer, a release callback, and the buffer index. The span's region is the
pool's region (valid for the pool's lifetime).

Returns IREE_STATUS_RESOURCE_EXHAUSTED if all buffers are currently leased.
This is non-blocking: the caller should implement backpressure (e.g., defer
the operation, apply flow control) rather than spin-waiting.

Thread-safe: may be called from any thread concurrently with other acquire
or release calls.

O(1) operation: pops from the internal lock-free freelist.
```

<a id="sym-279082"></a>

## iree_async_buffer_pool_available

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/buffer_pool.h, строка 274 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_async_buffer_pool_available(const iree_async_buffer_pool_t * pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-279083"></a>

## iree_async_buffer_pool_capacity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/buffer_pool.h, строка 278 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_async_buffer_pool_capacity(const iree_async_buffer_pool_t * pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-279084"></a>

## iree_async_buffer_pool_buffer_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/buffer_pool.h, строка 282 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_async_buffer_pool_buffer_size(const iree_async_buffer_pool_t * pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-279085"></a>

## iree_async_buffer_pool_region

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/buffer_pool.h, строка 286 · prototype

```
IREE_API_EXPORT iree_async_region_t * iree_async_buffer_pool_region(const iree_async_buffer_pool_t * pool)
```

Комментарий исходника

```
Returns the pool's registered region.
The region contains backend-specific handles for zero-copy I/O.
```

<a id="sym-279086"></a>

## iree::async::cts::NumaTopology::Discover

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/benchmark_base.h, строка 63 · function

```
NumaTopology iree::async::cts::NumaTopology::Discover()
```

AST · строки 63–69

```
64 Объявляет — NumaTopology topology;
65 Записывает в topology.node_count значение iree_numa_node_count()
66 Записывает в topology.current_node значение iree_numa_node_for_current_thread()
67 Записывает в topology.is_multi_numa значение (topology.node_count > 1)
68 Возвращает topology
```

<a id="sym-279087"></a>

## iree::async::cts::NumaTopology::other_node

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/benchmark_base.h, строка 73 · function

```
iree_numa_node_id_t iree::async::cts::NumaTopology::other_node() const
```

AST · строки 73–82

```
74 Если (!is_multi_numa)
74   Возвращает IREE_NUMA_NODE_ANY
76 Цикл — for (iree_host_size_t i = 0; i < node_count; ++i)
77   Если (static_cast<iree_numa_node_id_t>(i) != current_node)
78     Возвращает static_cast<iree_numa_node_id_t>(i)
81 Возвращает current_node
```

<a id="sym-279088"></a>

## iree::async::cts::BenchmarkContext::Callback

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/benchmark_base.h, строка 102 · function

```
void iree::async::cts::BenchmarkContext::Callback(void * user_data,iree_async_operation_t * operation,iree_status_t status,iree_async_completion_flags_t flags)
```

AST · строки 102–109

```
105 Объявляет — auto* context = static_cast<BenchmarkContext*>(user_data);
106 Записывает в context->last_status_code значение iree_status_code(status)
107 Вызывает context->completions.fetch_add(1, std::memory_order_release)
108 Вызывает iree_status_ignore(status)
```

<a id="sym-279089"></a>

## iree::async::cts::BenchmarkContext::Reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/benchmark_base.h, строка 111 · function

```
void iree::async::cts::BenchmarkContext::Reset()
```

AST · строки 111–114

```
112 Вызывает completions.store(0, std::memory_order_release)
113 Записывает в last_status_code значение IREE_STATUS_OK
```

<a id="sym-279090"></a>

## iree::async::cts::BenchmarkContext::PollUntilComplete

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/benchmark_base.h, строка 117 · function

```
bool iree::async::cts::BenchmarkContext::PollUntilComplete(int expected,iree_duration_t budget_ns=kDefaultPollBudget)
```

AST · строки 117–133

```
119 Объявляет — iree_time_t deadline = iree_time_now() + budget_ns;
120 Цикл с условием — while (completions.load(std::memory_order_acquire) < expected)
121   Если (iree_time_now() >= deadline)
121     Возвращает false
122   Объявляет — iree_host_size_t count = 0;
123   Объявляет — iree_status_t status = iree_async_proactor_poll(proactor, iree_make_timeout_ms(100), &count);
125   Если (!iree_status_is_ok(status) && !iree_status_is_deadline_exceeded(status))
127     Вызывает iree_status_ignore(status)
128     Возвращает false
130   Вызывает iree_status_ignore(status)
132 Возвращает last_status_code == IREE_STATUS_OK
```

<a id="sym-279091"></a>

## iree::async::cts::BenchmarkContext::SpinPollUntilComplete

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/benchmark_base.h, строка 138 · function

```
bool iree::async::cts::BenchmarkContext::SpinPollUntilComplete(int expected,iree_duration_t budget_ns=kDefaultPollBudget)
```

AST · строки 138–154

```
140 Объявляет — iree_time_t deadline = iree_time_now() + budget_ns;
141 Цикл с условием — while (completions.load(std::memory_order_acquire) < expected)
142   Если (iree_time_now() >= deadline)
142     Возвращает false
143   Объявляет — iree_host_size_t count = 0;
144   Объявляет — iree_status_t status = iree_async_proactor_poll(proactor, iree_immediate_timeout(), &count);
146   Если (!iree_status_is_ok(status) && !iree_status_is_deadline_exceeded(status))
148     Вызывает iree_status_ignore(status)
149     Возвращает false
151   Вызывает iree_status_ignore(status)
153 Возвращает last_status_code == IREE_STATUS_OK
```

<a id="sym-279092"></a>

## iree::async::cts::CreateBenchmarkContext

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/benchmark_base.h, строка 160 · function

```
BenchmarkContext * iree::async::cts::CreateBenchmarkContext(const ProactorFactory & factory,::benchmark::State & state)
```

AST · строки 160–181

```
162 Объявляет — auto* context = new BenchmarkContext();
164 Объявляет — auto result = factory();
165 Если (!result.ok())
166   Если (result.status().code() == iree::StatusCode::kUnavailable)
167     Вызывает state.SkipWithError("Backend unavailable on this system")
168   Иначе
169     Вызывает state.SkipWithError("Proactor creation failed")
171   Операция — delete context
172   Возвращает nullptr
174 Записывает в context->proactor значение result.value()
176 Записывает в context->capabilities значение iree_async_proactor_query_capabilities(context->proactor)
178 Записывает в context->numa значение NumaTopology::Discover()
180 Возвращает context
```

<a id="sym-279093"></a>

## iree::async::cts::CreateBenchmarkContext

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/benchmark_base.h, строка 185 · function

```
BenchmarkContext * iree::async::cts::CreateBenchmarkContext(ProactorCreateFn create_fn,::benchmark::State & state)
```

AST · строки 185–208

```
187 Объявляет — auto* context = new BenchmarkContext();
189 Объявляет — iree_async_proactor_options_t options = iree_async_proactor_options_default();
190 Объявляет — iree_status_t status = create_fn(options, iree_allocator_system(), &context->proactor);
192 Если (!iree_status_is_ok(status))
193   Если (iree_status_is_unavailable(status))
194     Вызывает state.SkipWithError("Backend unavailable on this system")
195   Иначе
196     Вызывает state.SkipWithError("Proactor creation failed")
198   Вызывает iree_status_ignore(status)
199   Операция — delete context
200   Возвращает nullptr
203 Записывает в context->capabilities значение iree_async_proactor_query_capabilities(context->proactor)
205 Записывает в context->numa значение NumaTopology::Discover()
207 Возвращает context
```

<a id="sym-279094"></a>

## iree::async::cts::DestroyBenchmarkContext

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/benchmark_base.h, строка 211 · function

```
void iree::async::cts::DestroyBenchmarkContext(BenchmarkContext * context)
```

AST · строки 211–215

```
212 Если (!context)
212   Завершает вызов без значения
213 Вызывает iree_async_proactor_release(context->proactor)
214 Операция — delete context
```

<a id="sym-279095"></a>

## iree::async::cts::RequireCapability

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/benchmark_base.h, строка 219 · function

```
bool iree::async::cts::RequireCapability(BenchmarkContext * context,iree_async_proactor_capabilities_t required,::benchmark::State & state)
```

AST · строки 219–227

```
222 Если (!(context->capabilities & required))
223   Вызывает state.SkipWithError("Backend lacks required capability")
224   Возвращает false
226 Возвращает true
```

<a id="sym-279096"></a>

## iree::async::cts::RequireMultiNuma

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/benchmark_base.h, строка 231 · function

```
bool iree::async::cts::RequireMultiNuma(BenchmarkContext * context,::benchmark::State & state)
```

AST · строки 231–238

```
233 Если (!context->numa.is_multi_numa)
234   Вызывает state.SkipWithError("Single NUMA node system")
235   Возвращает false
237 Возвращает true
```

<a id="sym-279097"></a>

## iree::async::cts::BackendName::operator ()

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/registry.h, строка 68 · function

```
std::string iree::async::cts::BackendName::operator ()(const::testing::TestParamInfo<BackendInfo> & info) const
```

AST · строки 68–71

```
70 Возвращает info.param.name
```

<a id="sym-279098"></a>

## iree::async::cts::PrintTo

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/registry.h, строка 76 · function

```
void iree::async::cts::PrintTo(const BackendInfo & info,std::ostream * os)
```

AST · строки 76–78

```
77 Операция — *os << info.name
```

<a id="sym-279099"></a>

## iree::async::cts::CtsRegistry::RegisterSuite

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/registry.h, строка 144 · prototype

```
void iree::async::cts::CtsRegistry::RegisterSuite(TestSuiteInfo info)
```

Комментарий исходника

```
Register a test suite. Called by CTS_REGISTER_TEST_SUITE macro.
```

<a id="sym-279100"></a>

## iree::async::cts::CtsRegistry::RegisterBenchmark

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/registry.h, строка 147 · prototype

```
void iree::async::cts::CtsRegistry::RegisterBenchmark(BenchmarkSuiteInfo info)
```

Комментарий исходника

```
Register a benchmark suite. Called by CTS_REGISTER_BENCHMARK macro.
```

<a id="sym-279101"></a>

## iree::async::cts::CtsRegistry::RegisterBackend

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/registry.h, строка 150 · prototype

```
void iree::async::cts::CtsRegistry::RegisterBackend(BackendConfig config)
```

Комментарий исходника

```
Register a backend configuration. Called by backend factory files.
```

<a id="sym-279102"></a>

## iree::async::cts::CtsRegistry::InstantiateAll

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/registry.h, строка 157 · prototype

```
void iree::async::cts::CtsRegistry::InstantiateAll()
```

Комментарий исходника

```
Instantiate all suites × all backends, respecting tag filters.
```

<a id="sym-279103"></a>

## iree::async::cts::CtsRegistry::Instantiate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/registry.h, строка 160 · prototype

```
void iree::async::cts::CtsRegistry::Instantiate(const char * suite_name,const char * backend_name)
```

Комментарий исходника

```
Instantiate specific suite for specific backend (for debugging).
```

<a id="sym-279104"></a>

## iree::async::cts::CtsRegistry::ListSuites

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/registry.h, строка 166 · prototype

```
std::vector<std::string> iree::async::cts::CtsRegistry::ListSuites()
```

Реализация для этой записи пока не установлена.

<a id="sym-279105"></a>

## iree::async::cts::CtsRegistry::ListBackends

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/registry.h, строка 167 · prototype

```
std::vector<std::string> iree::async::cts::CtsRegistry::ListBackends()
```

Реализация для этой записи пока не установлена.

<a id="sym-279106"></a>

## iree::async::cts::CtsRegistry::TagsMatch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/registry.h, строка 171 · prototype

```
bool iree::async::cts::CtsRegistry::TagsMatch(const BackendConfig & backend,const std::vector<std::string> & required,const std::vector<std::string> & excluded)
```

Комментарий исходника

```
Check if backend has all required tags and none of the excluded tags.
```

<a id="sym-279107"></a>

## iree::async::cts::internal::GetBackendName

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/registry.h, строка 193 · function

```
std::string iree::async::cts::internal::GetBackendName(const::testing::TestParamInfo<BackendInfo> & info)
```

AST · строки 193–196

```
195 Возвращает BackendName()(info)
```

<a id="sym-279108"></a>

## iree::async::cts::SocketTestBase::CreateListener

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_base.h, строка 45 · function

```
iree_async_socket_t * iree::async::cts::SocketTestBase::CreateListener(iree_async_address_t * out_address)
```

Возвращает результат CreateListenerWithOptions с аргументами out_address, IREE_ASYNC_SOCKET_OPTION_REUSE_ADDR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
46 Возвращает CreateListenerWithOptions(out_address, IREE_ASYNC_SOCKET_OPTION_REUSE_ADDR)
```

<a id="sym-279109"></a>

## iree::async::cts::SocketTestBase::CreateListenerWithOptions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_base.h, строка 53 · function

```
iree_async_socket_t * iree::async::cts::SocketTestBase::CreateListenerWithOptions(iree_async_address_t * out_address,iree_async_socket_options_t options)
```

AST · строки 53–66

```
55 Объявляет — iree_async_socket_t* listener = nullptr;
56 Вызывает IREE_CHECK_OK(iree_async_socket_create( this->proactor_, IREE_ASYNC_SOCKET_TYPE_TCP, options | IREE_ASYNC_SOCKET_OPTION_REUSE_ADDR, &listener))
59 Объявляет — iree_async_address_t bind_address;
60 Вызывает IREE_CHECK_OK( iree_async_address_from_ipv4(IREE_SV("127.0.0.1"), 0, &bind_address))
62 Вызывает IREE_CHECK_OK(iree_async_socket_bind(listener, &bind_address))
63 Вызывает IREE_CHECK_OK(iree_async_socket_listen(listener, /*backlog=*/16))
64 Вызывает IREE_CHECK_OK(iree_async_socket_query_local_address(listener, out_address))
65 Возвращает listener
```

<a id="sym-279110"></a>

## iree::async::cts::SocketTestBase::CreateRefusedAddress

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_base.h, строка 77 · function

```
iree_async_address_t iree::async::cts::SocketTestBase::CreateRefusedAddress()
```

AST · строки 77–82

```
78 Объявляет — iree_async_address_t address;
79 Объявляет — iree_async_socket_t* listener = CreateListener(&address);
80 Вызывает iree_async_socket_release(listener)
81 Возвращает address
```

<a id="sym-279111"></a>

## iree::async::cts::SocketTestBase::EstablishConnection

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_base.h, строка 87 · function

```
void iree::async::cts::SocketTestBase::EstablishConnection(iree_async_socket_t ** out_client,iree_async_socket_t ** out_server,iree_async_socket_t ** out_listener)
```

Передаёт управление EstablishConnectionWithOptions с аргументами out_client, out_server, out_listener, IREE_ASYNC_SOCKET_OPTION_NO_DELAY, IREE_ASYNC_SOCKET_OPTION_NONE. Сам вызов записан как отдельная инструкция.

AST · строки 87–93

```
90 Вызывает EstablishConnectionWithOptions(out_client, out_server, out_listener, IREE_ASYNC_SOCKET_OPTION_NO_DELAY, IREE_ASYNC_SOCKET_OPTION_NONE)
```

<a id="sym-279112"></a>

## iree::async::cts::SocketTestBase::EstablishConnectionWithOptions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_base.h, строка 99 · function

```
void iree::async::cts::SocketTestBase::EstablishConnectionWithOptions(iree_async_socket_t ** out_client,iree_async_socket_t ** out_server,iree_async_socket_t ** out_listener,iree_async_socket_options_t client_options,iree_async_socket_options_t listener_options)
```

AST · строки 99–131

```
104 Объявляет — iree_async_address_t listen_address;
105 Записывает в *out_listener значение CreateListenerWithOptions(&listen_address, listener_options)
108 Объявляет — iree_async_socket_accept_operation_t accept_op;
109 Объявляет — CompletionTracker accept_tracker;
110 Вызывает InitAcceptOperation(&accept_op, *out_listener, CompletionTracker::Callback, &accept_tracker)
112 Вызывает IREE_ASSERT_OK( iree_async_proactor_submit_one(this->proactor_, &accept_op.base))
115 Вызывает IREE_ASSERT_OK(iree_async_socket_create(this->proactor_, IREE_ASYNC_SOCKET_TYPE_TCP, client_options, out_client))
119 Объявляет — iree_async_socket_connect_operation_t connect_op;
120 Объявляет — CompletionTracker connect_tracker;
121 Вызывает InitConnectOperation(&connect_op, *out_client, listen_address, CompletionTracker::Callback, &connect_tracker)
123 Вызывает IREE_ASSERT_OK( iree_async_proactor_submit_one(this->proactor_, &connect_op.base))
126 Вызывает this->PollUntil(/*min_completions=*/2, /*total_budget=*/iree_make_duration_ms(5000))
129 Вызывает ASSERT_NE(accept_op.accepted_socket, nullptr)
130 Записывает в *out_server значение accept_op.accepted_socket
```

<a id="sym-279113"></a>

## iree::async::cts::SocketTestBase::ReleaseWithRst

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_base.h, строка 144 · function

```
void iree::async::cts::SocketTestBase::ReleaseWithRst(iree_async_socket_t * socket_to_close,iree_async_socket_t * peer_socket)
```

AST · строки 144–177

```
147 Объявляет — struct linger linger_opt;
148 Вызывает memset(&linger_opt, 0, sizeof(linger_opt))
149 Записывает в linger_opt.l_onoff значение 1
150 Записывает в linger_opt.l_linger значение 0
151 Ветка препроцессора — #if defined(IREE_PLATFORM_WINDOWS)
152   Вызывает setsockopt((SOCKET)socket_to_close->primitive.value.win32_handle, SOL_SOCKET, SO_LINGER, (const char*)&linger_opt, sizeof(linger_opt))
155   Ветка препроцессора — #else
156     Вызывает setsockopt(socket_to_close->primitive.value.fd, SOL_SOCKET, SO_LINGER, &linger_opt, sizeof(linger_opt))
160 Вызывает iree_async_socket_release(socket_to_close)
165 Объявляет — char rst_probe_buffer[1] = {0};
166 Объявляет — iree_async_span_t rst_probe_span = iree_async_span_from_ptr(rst_probe_buffer, sizeof(rst_probe_buffer));
168 Объявляет — iree_async_socket_recv_operation_t rst_probe_op;
169 Объявляет — CompletionTracker rst_probe_tracker;
170 Вызывает InitRecvOperation(&rst_probe_op, peer_socket, &rst_probe_span, 1, CompletionTracker::Callback, &rst_probe_tracker)
172 Вызывает IREE_ASSERT_OK( iree_async_proactor_submit_one(this->proactor_, &rst_probe_op.base))
174 Вызывает this->PollUntil(/*min_completions=*/1, /*total_budget=*/iree_make_duration_ms(5000))
176 Вызывает iree_status_ignore(rst_probe_tracker.ConsumeStatus())
```

<a id="sym-279114"></a>

## iree::async::cts::SocketTestBase::RecvAll

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_base.h, строка 185 · function

```
iree_host_size_t iree::async::cts::SocketTestBase::RecvAll(iree_async_socket_t * socket,uint8_t * buffer,iree_host_size_t expected_length,iree_duration_t timeout=iree_make_duration_ms (5000))
```

AST · строки 185–213

```
189 Объявляет — iree_host_size_t total_received = 0;
190 Цикл с условием — while (total_received < expected_length)
191   Объявляет — iree_async_span_t recv_span = iree_async_span_from_ptr( buffer + total_received, expected_length - total_received);
194   Объявляет — iree_async_socket_recv_operation_t recv_op;
195   Объявляет — CompletionTracker recv_tracker;
196   Вызывает InitRecvOperation(&recv_op, socket, &recv_span, 1, CompletionTracker::Callback, &recv_tracker)
199   Вызывает IREE_CHECK_OK( iree_async_proactor_submit_one(this->proactor_, &recv_op.base))
205   Цикл с условием — while (recv_tracker.call_count == 0)
206     Вызывает this->PollUntil(/*min_completions=*/1, /*total_budget=*/timeout)
209   Если (recv_op.bytes_received == 0)
209     Выходит из ближайшего цикла или switch — break;
210   Обновляет total_received операцией += с recv_op.bytes_received
212 Возвращает total_received
```

<a id="sym-279115"></a>

## InitAcceptOperation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_util.h, строка 30 · function

```
void InitAcceptOperation(iree_async_socket_accept_operation_t * operation,iree_async_socket_t * listen_socket,iree_async_completion_fn_t completion_fn,void * user_data)
```

AST · строки 30–39

```
34 Вызывает memset(operation, 0, sizeof(*operation))
35 Записывает в operation->base.type значение IREE_ASYNC_OPERATION_TYPE_SOCKET_ACCEPT
36 Записывает в operation->listen_socket значение listen_socket
37 Записывает в operation->base.completion_fn значение completion_fn
38 Записывает в operation->base.user_data значение user_data
```

<a id="sym-279116"></a>

## InitMultishotAcceptOperation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_util.h, строка 43 · function

```
void InitMultishotAcceptOperation(iree_async_socket_accept_operation_t * operation,iree_async_socket_t * listen_socket,iree_async_completion_fn_t completion_fn,void * user_data)
```

AST · строки 43–53

```
47 Вызывает memset(operation, 0, sizeof(*operation))
48 Записывает в operation->base.type значение IREE_ASYNC_OPERATION_TYPE_SOCKET_ACCEPT
49 Записывает в operation->base.flags значение IREE_ASYNC_OPERATION_FLAG_MULTISHOT
50 Записывает в operation->listen_socket значение listen_socket
51 Записывает в operation->base.completion_fn значение completion_fn
52 Записывает в operation->base.user_data значение user_data
```

<a id="sym-279117"></a>

## InitConnectOperation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_util.h, строка 56 · function

```
void InitConnectOperation(iree_async_socket_connect_operation_t * operation,iree_async_socket_t * socket,iree_async_address_t address,iree_async_completion_fn_t completion_fn,void * user_data)
```

AST · строки 56–66

```
60 Вызывает memset(operation, 0, sizeof(*operation))
61 Записывает в operation->base.type значение IREE_ASYNC_OPERATION_TYPE_SOCKET_CONNECT
62 Записывает в operation->socket значение socket
63 Записывает в operation->address значение address
64 Записывает в operation->base.completion_fn значение completion_fn
65 Записывает в operation->base.user_data значение user_data
```

<a id="sym-279118"></a>

## InitSendOperation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_util.h, строка 69 · function

```
void InitSendOperation(iree_async_socket_send_operation_t * operation,iree_async_socket_t * socket,iree_async_span_t * buffers,iree_host_size_t buffer_count,iree_async_socket_send_flags_t send_flags,iree_async_completion_fn_t completion_fn,void * user_data)
```

AST · строки 69–82

```
74 Вызывает memset(operation, 0, sizeof(*operation))
75 Записывает в operation->base.type значение IREE_ASYNC_OPERATION_TYPE_SOCKET_SEND
76 Записывает в operation->socket значение socket
77 Записывает в operation->buffers.values значение buffers
78 Записывает в operation->buffers.count значение buffer_count
79 Записывает в operation->send_flags значение send_flags
80 Записывает в operation->base.completion_fn значение completion_fn
81 Записывает в operation->base.user_data значение user_data
```

<a id="sym-279119"></a>

## InitRecvOperation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_util.h, строка 85 · function

```
void InitRecvOperation(iree_async_socket_recv_operation_t * operation,iree_async_socket_t * socket,iree_async_span_t * buffers,iree_host_size_t buffer_count,iree_async_completion_fn_t completion_fn,void * user_data)
```

AST · строки 85–96

```
89 Вызывает memset(operation, 0, sizeof(*operation))
90 Записывает в operation->base.type значение IREE_ASYNC_OPERATION_TYPE_SOCKET_RECV
91 Записывает в operation->socket значение socket
92 Записывает в operation->buffers.values значение buffers
93 Записывает в operation->buffers.count значение buffer_count
94 Записывает в operation->base.completion_fn значение completion_fn
95 Записывает в operation->base.user_data значение user_data
```

<a id="sym-279120"></a>

## InitMultishotRecvOperation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_util.h, строка 100 · function

```
void InitMultishotRecvOperation(iree_async_socket_recv_operation_t * operation,iree_async_socket_t * socket,iree_async_span_t * buffers,iree_host_size_t buffer_count,iree_async_completion_fn_t completion_fn,void * user_data)
```

AST · строки 100–112

```
104 Вызывает memset(operation, 0, sizeof(*operation))
105 Записывает в operation->base.type значение IREE_ASYNC_OPERATION_TYPE_SOCKET_RECV
106 Записывает в operation->base.flags значение IREE_ASYNC_OPERATION_FLAG_MULTISHOT
107 Записывает в operation->socket значение socket
108 Записывает в operation->buffers.values значение buffers
109 Записывает в operation->buffers.count значение buffer_count
110 Записывает в operation->base.completion_fn значение completion_fn
111 Записывает в operation->base.user_data значение user_data
```

<a id="sym-279121"></a>

## InitSendtoOperation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_util.h, строка 117 · function

```
void InitSendtoOperation(iree_async_socket_sendto_operation_t * operation,iree_async_socket_t * socket,iree_async_span_t * buffers,iree_host_size_t buffer_count,iree_async_socket_send_flags_t send_flags,const iree_async_address_t * destination,iree_async_completion_fn_t completion_fn,void * user_data)
```

AST · строки 117–132

```
123 Вызывает memset(operation, 0, sizeof(*operation))
124 Записывает в operation->base.type значение IREE_ASYNC_OPERATION_TYPE_SOCKET_SENDTO
125 Записывает в operation->socket значение socket
126 Записывает в operation->buffers.values значение buffers
127 Записывает в operation->buffers.count значение buffer_count
128 Записывает в operation->send_flags значение send_flags
129 Записывает в operation->destination значение *destination
130 Записывает в operation->base.completion_fn значение completion_fn
131 Записывает в operation->base.user_data значение user_data
```

<a id="sym-279122"></a>

## InitRecvfromOperation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_util.h, строка 137 · function

```
void InitRecvfromOperation(iree_async_socket_recvfrom_operation_t * operation,iree_async_socket_t * socket,iree_async_span_t * buffers,iree_host_size_t buffer_count,iree_async_completion_fn_t completion_fn,void * user_data)
```

AST · строки 137–149

```
142 Вызывает memset(operation, 0, sizeof(*operation))
143 Записывает в operation->base.type значение IREE_ASYNC_OPERATION_TYPE_SOCKET_RECVFROM
144 Записывает в operation->socket значение socket
145 Записывает в operation->buffers.values значение buffers
146 Записывает в operation->buffers.count значение buffer_count
147 Записывает в operation->base.completion_fn значение completion_fn
148 Записывает в operation->base.user_data значение user_data
```

<a id="sym-279123"></a>

## InitCloseOperation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/socket_test_util.h, строка 153 · function

```
void InitCloseOperation(iree_async_socket_close_operation_t * operation,iree_async_socket_t * socket,iree_async_completion_fn_t completion_fn,void * user_data)
```

AST · строки 153–161

```
156 Вызывает memset(operation, 0, sizeof(*operation))
157 Записывает в operation->base.type значение IREE_ASYNC_OPERATION_TYPE_SOCKET_CLOSE
158 Записывает в operation->socket значение socket
159 Записывает в operation->base.completion_fn значение completion_fn
160 Записывает в operation->base.user_data значение user_data
```

<a id="sym-279124"></a>

## iree::async::cts::CompletionTracker::CompletionTracker

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 61 · prototype

```
iree::async::cts::CompletionTracker::CompletionTracker()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-279125"></a>

## iree::async::cts::CompletionTracker::~CompletionTracker

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 62 · function

```
iree::async::cts::CompletionTracker::~CompletionTracker()
```

Передаёт управление iree_status_ignore с аргументами last_status. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает iree_status_ignore(last_status)
```

<a id="sym-279126"></a>

## iree::async::cts::CompletionTracker::CompletionTracker

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 65 · prototype

```
iree::async::cts::CompletionTracker::CompletionTracker(const CompletionTracker &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-279127"></a>

## iree::async::cts::CompletionTracker::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 66 · prototype

```
CompletionTracker & iree::async::cts::CompletionTracker::operator =(const CompletionTracker &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-279128"></a>

## iree::async::cts::CompletionTracker::ConsumeStatus

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 71 · function

```
iree_status_t iree::async::cts::CompletionTracker::ConsumeStatus()
```

AST · строки 71–75

```
72 Объявляет — iree_status_t result = last_status;
73 Записывает в last_status значение iree_ok_status()
74 Возвращает result
```

<a id="sym-279129"></a>

## iree::async::cts::CompletionTracker::Reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 80 · function

```
void iree::async::cts::CompletionTracker::Reset()
```

AST · строки 80–85

```
81 Записывает в last_status значение iree_status_ignore(last_status)
82 Записывает в call_count значение 0
83 Записывает в last_flags значение 0
84 Записывает в last_operation значение nullptr
```

<a id="sym-279130"></a>

## iree::async::cts::CompletionTracker::Callback

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 87 · function

```
void iree::async::cts::CompletionTracker::Callback(void * user_data,iree_async_operation_t * operation,iree_status_t status,iree_async_completion_flags_t flags)
```

AST · строки 87–97

```
90 Объявляет — auto* tracker = static_cast<CompletionTracker*>(user_data);
91 Операция — ++tracker->call_count
93 Записывает в tracker->last_status значение iree_status_ignore(tracker->last_status)
94 Записывает в tracker->last_status значение status
95 Записывает в tracker->last_flags значение flags
96 Записывает в tracker->last_operation значение operation
```

<a id="sym-279131"></a>

## iree::async::cts::CompletionLog::Entry::Entry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 112 · prototype

```
iree::async::cts::CompletionLog::Entry::Entry()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-279132"></a>

## iree::async::cts::CompletionLog::Entry::~Entry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 113 · function

```
iree::async::cts::CompletionLog::Entry::~Entry()
```

Передаёт управление iree_status_ignore с аргументами status. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает iree_status_ignore(status)
```

<a id="sym-279133"></a>

## iree::async::cts::CompletionLog::Entry::Entry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 116 · prototype

```
iree::async::cts::CompletionLog::Entry::Entry(const Entry &)
```

Явное объявление · строки 116–116

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-279134"></a>

## iree::async::cts::CompletionLog::Entry::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 117 · prototype

```
Entry & iree::async::cts::CompletionLog::Entry::operator =(const Entry &)
```

Явное объявление · строки 117–117

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-279135"></a>

## iree::async::cts::CompletionLog::Entry::Entry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 120 · function

```
iree::async::cts::CompletionLog::Entry::Entry(Entry && other)
```

AST · строки 120–125

```
121 Инициализирует — : status(other.status), flags(other.flags), bytes_transferred(other.bytes_transferred)
124 Записывает в other.status значение iree_ok_status()
```

<a id="sym-279136"></a>

## iree::async::cts::CompletionLog::Entry::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 126 · function

```
Entry & iree::async::cts::CompletionLog::Entry::operator =(Entry && other)
```

Границы Ctags · строки 126–135

```
127 Если (this != &other)
128   Записывает в status значение iree_status_ignore(status)
129   Записывает в status значение other.status
130   Записывает в flags значение other.flags
131   Записывает в bytes_transferred значение other.bytes_transferred
132   Записывает в other.status значение iree_ok_status()
134 Возвращает *this
```

<a id="sym-279137"></a>

## iree::async::cts::CompletionLog::ConsumeStatus

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 141 · function

```
iree_status_t iree::async::cts::CompletionLog::ConsumeStatus(size_t index)
```

AST с фрагментами · строки 141–151

```
142 Если (index >= entries.size())
143   Возвращает iree_make_status(IREE_STATUS_OUT_OF_RANGE, "completion log index %" PRIu64 " out of range (size=%" PRIu64 ")", (uint64_t)index, (uint64_t)entries.size())
148 Объявляет — iree_status_t result = entries[index].status;
149 Записывает в entries[index].status значение iree_ok_status()
150 Возвращает result
```

<a id="sym-279138"></a>

## iree::async::cts::CompletionLog::Callback

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 153 · function

```
void iree::async::cts::CompletionLog::Callback(void * user_data,iree_async_operation_t * operation,iree_status_t status,iree_async_completion_flags_t flags)
```

AST · строки 153–165

```
156 Объявляет — auto* log = static_cast<CompletionLog*>(user_data);
157 Объявляет — Entry entry;
158 Записывает в entry.status значение status
159 Записывает в entry.flags значение flags
160 Записывает в entry.bytes_transferred значение 0
161 Вызывает log->entries.push_back(std::move(entry))
162 Если (!(flags & IREE_ASYNC_COMPLETION_FLAG_MORE))
163   Записывает в log->final_received значение true
```

<a id="sym-279139"></a>

## iree::async::cts::epoch_advanced

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 200 · function

```
bool iree::async::cts::epoch_advanced(void * arg)
```

AST · строки 200–204

```
201 Объявляет — auto* context = static_cast<EpochWaitContext*>(arg);
202 Возвращает iree_async_notification_query_epoch(context->notification) != context->baseline_epoch
```

<a id="sym-279140"></a>

## iree::async::cts::CtsTestBase::SetUp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 215 · function

```
void iree::async::cts::CtsTestBase::SetUp()
```

AST · строки 215–225

```
216 Объявляет — BackendInfo backend = this->GetParam();
217 Объявляет — auto result = backend.factory();
218 Если (!result.ok() && result.status().code() == iree::StatusCode::kUnavailable)
220   Операция — GTEST_SKIP() << "Backend '" << backend.name << "' unavailable on this system"
223 Вызывает IREE_ASSERT_OK_AND_ASSIGN(proactor_, std::move(result))
224 Записывает в capabilities_ значение iree_async_proactor_query_capabilities(proactor_)
```

<a id="sym-279141"></a>

## iree::async::cts::CtsTestBase::TearDown

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 227 · function

```
void iree::async::cts::CtsTestBase::TearDown()
```

AST · строки 227–237

```
228 Если (proactor_)
233   Вызывает DrainPending()
234   Вызывает iree_async_proactor_release(proactor_)
235   Записывает в proactor_ значение nullptr
```

<a id="sym-279142"></a>

## iree::async::cts::CtsTestBase::PollUntil

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 244 · function

```
void iree::async::cts::CtsTestBase::PollUntil(iree_host_size_t min_completions,iree_duration_t total_budget)
```

AST · строки 244–265

```
246 Объявляет — iree_host_size_t total = 0;
248 Объявляет — iree_time_t deadline_ns = iree_time_now() + total_budget;
249 Объявляет — iree_timeout_t timeout = iree_make_deadline(deadline_ns);
250 Цикл с условием — while (total < min_completions)
251   Если (iree_time_now() >= deadline_ns)
251     Выходит из ближайшего цикла или switch — break;
252   Объявляет — iree_host_size_t completed = 0;
253   Объявляет — iree_status_t status = iree_async_proactor_poll(proactor_, timeout, &completed);
255   Если (!iree_status_is_deadline_exceeded(status))
256     Вызывает IREE_ASSERT_OK(status)
257   Иначе
258     Вызывает iree_status_ignore(status)
260   Обновляет total операцией += с completed
262 Операция — ASSERT_GE(total, min_completions) << "Expected at least " << min_completions << " completions but got " << total << " within budget of " << total_budget << " ns"
```

<a id="sym-279143"></a>

## iree::async::cts::CtsTestBase::PollOnce

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 268 · function

```
void iree::async::cts::CtsTestBase::PollOnce()
```

AST · строки 268–277

```
269 Объявляет — iree_host_size_t completed = 0;
270 Объявляет — iree_status_t status = iree_async_proactor_poll( proactor_, iree_make_timeout_ms(100), &completed);
272 Если (iree_status_is_deadline_exceeded(status))
273   Вызывает iree_status_ignore(status)
274 Иначе
275   Вызывает IREE_ASSERT_OK(status)
```

<a id="sym-279144"></a>

## iree::async::cts::CtsTestBase::DrainPending

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/cts/util/test_base.h, строка 286 · function

```
void iree::async::cts::CtsTestBase::DrainPending(iree_duration_t budget=100* 1000000ll)
```

AST · строки 286–302

```
287 Объявляет — iree_time_t deadline_ns = iree_time_now() + budget;
288 Цикл — for (;;)
289   Если (iree_time_now() >= deadline_ns)
289     Выходит из ближайшего цикла или switch — break;
290   Объявляет — iree_host_size_t completed = 0;
291   Объявляет — iree_status_t status = iree_async_proactor_poll( proactor_, iree_immediate_timeout(), &completed);
293   Если (iree_status_is_deadline_exceeded(status))
294     Вызывает iree_status_ignore(status)
295     Выходит из ближайшего цикла или switch — break;
296   Иначе
296     Если (!iree_status_is_ok(status))
297       Вызывает iree_status_ignore(status)
298       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-279145"></a>

## iree_async_event_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/event.h, строка 112 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_event_create(iree_async_proactor_t * proactor,iree_async_event_t ** out_event)
```

Комментарий исходника

```
Creates a new event for cross-thread signaling.

Events are lightweight, waitable objects that can be signaled from any
thread. Use iree_async_event_wait_operation_t to wait on them asynchronously.

Availability:
generic | io_uring | IOCP | kqueue
yes     | yes      | yes  | yes

Implementation:
io_uring: eventfd (IORING_OP_POLL_ADD for waits)
IOCP: Event object (SetEvent/WaitForSingleObject)
kqueue: EVFILT_USER
generic: eventfd or pipe + poll

Note: For cross-platform notification semantics with richer features,
consider using iree_async_notification_t (when available) which provides
a higher-level abstraction over events and futexes.

Returns:
IREE_STATUS_OK: Event created successfully.
IREE_STATUS_RESOURCE_EXHAUSTED: System resource limit reached.
```

<a id="sym-279146"></a>

## iree_async_event_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/event.h, строка 116 · prototype

```
IREE_API_EXPORT void iree_async_event_retain(iree_async_event_t * event)
```

Комментарий исходника

```
Increments the reference count.
```

<a id="sym-279147"></a>

## iree_async_event_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/event.h, строка 119 · prototype

```
IREE_API_EXPORT void iree_async_event_release(iree_async_event_t * event)
```

Комментарий исходника

```
Decrements the reference count and destroys if it reaches zero.
```

<a id="sym-279148"></a>

## iree_async_event_set

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/event.h, строка 124 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_event_set(iree_async_event_t * event)
```

Комментарий исходника

```
Signals the event. Thread-safe, async-signal-safe.
Wakes the proactor's poll() if it is monitoring this event.
Idempotent: multiple calls before the wait completes are coalesced.
```

<a id="sym-279149"></a>

## iree_async_event_pool_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/event_pool.h, строка 94 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_event_pool_initialize(iree_async_proactor_t * proactor,iree_allocator_t allocator,iree_host_size_t initial_capacity,iree_async_event_pool_t * out_pool)
```

Комментарий исходника

```
Initializes an event pool for efficient 1:1 signaling with reusable events.
The pool is embedded in the caller's struct (proactor, scheduler, etc.).

|proactor| is used for creating event primitives (eventfd, pipe, etc.).
|allocator| is used for event struct allocation.
For NUMA-aware allocation, pass an allocator backed by NUMA-local memory.

|initial_capacity| events are pre-created during initialization, amortizing
the eventfd syscall cost. The pool grows dynamically via |allocator| when
exhausted.

Thread-safe: multiple producers can acquire concurrently; the polling thread
can release concurrently with acquires.
```

<a id="sym-279150"></a>

## iree_async_event_pool_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/event_pool.h, строка 100 · prototype

```
IREE_API_EXPORT void iree_async_event_pool_deinitialize(iree_async_event_pool_t * pool)
```

Комментарий исходника

```
Deinitializes the pool and destroys all events in it.
Requires all events to have been returned to pool (no in-flight operations).
```

<a id="sym-279151"></a>

## iree_async_event_pool_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/event_pool.h, строка 119 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_event_pool_acquire(iree_async_event_pool_t * pool,iree_async_event_t ** out_event)
```

Комментарий исходника

```
Acquires an event from the pool.

The returned event is ready for use in a single wait operation. On io_uring,
events are automatically drained by a linked READ when the wait completes,
so no explicit reset is performed here. On other backends, the event may be
reset during acquire if needed.

Contract: Each acquired event should be used for exactly one wait operation
before being released. Acquiring an event, signaling it, and releasing it
WITHOUT submitting a wait operation may leave the event in a signaled state
on some backends.

Returns IREE_STATUS_RESOURCE_EXHAUSTED if allocation or eventfd creation
fails.

Thread-safe: multiple producers can acquire concurrently.
```

<a id="sym-279152"></a>

## iree_async_event_pool_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/event_pool.h, строка 127 · prototype

```
IREE_API_EXPORT void iree_async_event_pool_release(iree_async_event_pool_t * pool,iree_async_event_t * event)
```

Комментарий исходника

```
Returns an event to the pool.
The event is NOT reset here; reset happens on the next acquire.
This keeps the polling thread completely syscall-free.

Thread-safe: lock-free for the polling thread (single-producer path).
```

<a id="sym-279153"></a>

## iree_async_file_import

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/file.h, строка 74 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_file_import(iree_async_proactor_t * proactor,iree_async_primitive_t primitive,iree_async_file_t ** out_file)
```

Комментарий исходника

```
Imports an existing platform handle as a proactor-managed file.

Use this to bring externally-opened files under proactor management for
async read/write operations.

Availability:
generic | io_uring | IOCP | kqueue
yes     | yes      | yes  | yes

Ownership:
The proactor takes logical ownership of the handle and will close it when
the file is released or a close operation completes. The caller must not
close the handle after a successful import.

Platform handles:
- POSIX: int fd (file descriptor from open())
- Windows: HANDLE (from CreateFile)

Returns:
IREE_STATUS_OK: File imported successfully.
IREE_STATUS_INVALID_ARGUMENT: Invalid handle.
```

<a id="sym-279154"></a>

## iree_async_file_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/file.h, строка 79 · prototype

```
IREE_API_EXPORT void iree_async_file_retain(iree_async_file_t * file)
```

Комментарий исходника

```
Increments the reference count.
```

<a id="sym-279155"></a>

## iree_async_file_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/file.h, строка 82 · prototype

```
IREE_API_EXPORT void iree_async_file_release(iree_async_file_t * file)
```

Комментарий исходника

```
Decrements the reference count and destroys if it reaches zero.
```

<a id="sym-279156"></a>

## iree_async_axis_make

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 95 · function

```
iree_async_axis_t iree_async_axis_make(uint8_t session_epoch,uint8_t machine_index,iree_async_causal_domain_t domain,uint64_t ordinal)
```

AST · строки 95–100

```
98 Возвращает ((uint64_t)session_epoch << 56) | ((uint64_t)machine_index << 48) | ((uint64_t)domain << 40) | (ordinal & 0xFFFFFFFFFFull)
```

<a id="sym-279157"></a>

## iree_async_axis_make_queue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 104 · function

```
iree_async_axis_t iree_async_axis_make_queue(uint8_t session_epoch,uint8_t machine_index,uint8_t device_index,uint8_t queue_index)
```

AST · строки 104–111

```
107 Объявляет — uint64_t ordinal = ((uint64_t)device_index << 32) | ((uint64_t)queue_index << 24);
109 Возвращает iree_async_axis_make(session_epoch, machine_index, IREE_ASYNC_CAUSAL_DOMAIN_QUEUE, ordinal)
```

<a id="sym-279158"></a>

## iree_async_axis_session

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 114 · function

```
uint8_t iree_async_axis_session(iree_async_axis_t axis)
```

AST · строки 114–116

```
115 Возвращает (uint8_t)(axis >> 56)
```

<a id="sym-279159"></a>

## iree_async_axis_machine

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 119 · function

```
uint8_t iree_async_axis_machine(iree_async_axis_t axis)
```

AST · строки 119–121

```
120 Возвращает (uint8_t)(axis >> 48)
```

<a id="sym-279160"></a>

## iree_async_axis_domain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 124 · function

```
iree_async_causal_domain_t iree_async_axis_domain(iree_async_axis_t axis)
```

AST · строки 124–127

```
126 Возвращает (iree_async_causal_domain_t)((axis >> 40) & 0xFF)
```

<a id="sym-279161"></a>

## iree_async_axis_ordinal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 131 · function

```
uint64_t iree_async_axis_ordinal(iree_async_axis_t axis)
```

AST · строки 131–133

```
132 Возвращает axis & 0xFFFFFFFFFFull
```

<a id="sym-279162"></a>

## iree_async_axis_device_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 137 · function

```
uint8_t iree_async_axis_device_index(iree_async_axis_t axis)
```

AST · строки 137–139

```
138 Возвращает (uint8_t)(iree_async_axis_ordinal(axis) >> 32)
```

<a id="sym-279163"></a>

## iree_async_axis_queue_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 143 · function

```
uint8_t iree_async_axis_queue_index(iree_async_axis_t axis)
```

AST · строки 143–145

```
144 Возвращает (uint8_t)(iree_async_axis_ordinal(axis) >> 24)
```

<a id="sym-279164"></a>

## iree_async_frontier_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 287 · function

```
iree_status_t iree_async_frontier_size(iree_host_size_t entry_count,iree_host_size_t * out_size)
```

AST · строки 287–292

```
289 Возвращает IREE_STRUCT_LAYOUT( sizeof(iree_async_frontier_t), out_size, IREE_STRUCT_FIELD_FAM(entry_count, iree_async_frontier_entry_t))
```

<a id="sym-279165"></a>

## iree_async_frontier_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 305 · function

```
void iree_async_frontier_initialize(iree_async_frontier_t * frontier,uint8_t entry_count)
```

AST · строки 305–309

```
307 Записывает в frontier->entry_count значение entry_count
308 Вызывает memset(frontier->reserved, 0, sizeof(frontier->reserved))
```

<a id="sym-279166"></a>

## iree_async_frontier_validate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 327 · prototype

```
iree_status_t iree_async_frontier_validate(const iree_async_frontier_t * frontier)
```

Комментарий исходника

```
Validates that a frontier's entries satisfy the sorted-by-axis invariant.
Returns iree_ok_status() if valid, or an error describing the violation.
This is intended for debug assertions and test validation — NOT for hot
paths. Call after constructing a frontier to catch programming errors early.

Checks:
- Entries are in strictly ascending axis order (no duplicates).
- No zero-epoch entries (epoch 0 is meaningless — the axis hasn't
advanced, so it should not be in the frontier at all).

Usage:
iree_async_frontier_initialize(f, 3);
f->entries[0] = ...;
f->entries[1] = ...;
f->entries[2] = ...;
IREE_ASSERT_OK(iree_async_frontier_validate(f));  // Debug only.
```

<a id="sym-279167"></a>

## iree_async_frontier_compare

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 366 · prototype

```
iree_async_frontier_comparison_t iree_async_frontier_compare(const iree_async_frontier_t * a,const iree_async_frontier_t * b)
```

Комментарий исходника

```
Compares two frontiers for causal ordering. Both must have entries sorted by
axis. Returns the relationship of |a| relative to |b|:
BEFORE means "a happens-before b"
AFTER means "b happens-before a"

Runs in O(n + m) time where n and m are the entry counts (merge-scan of two
sorted arrays).

Example:
a = {(axis_X, 3), (axis_Y, 5)}
b = {(axis_X, 3), (axis_Y, 7)}
compare(a, b) → BEFORE (Y advanced from 5 to 7, X stayed)
```

<a id="sym-279168"></a>

## iree_async_frontier_merge

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 394 · prototype

```
iree_status_t iree_async_frontier_merge(iree_async_frontier_t * target,uint8_t target_capacity,const iree_async_frontier_t * source)
```

Комментарий исходника

```
Merges |source| into |target| by taking the component-wise maximum epoch
for each axis. Axes in |source| not present in |target| are added. Both
must have entries sorted by axis.

The result is the LEAST UPPER BOUND (join) in the causal lattice: the
earliest frontier that is causally after both |target| and |source|.

|target_capacity| is the maximum number of entries |target|'s allocation can
hold. If the merged result would exceed capacity, the merge fails with
IREE_STATUS_RESOURCE_EXHAUSTED and |target| is left unchanged. Callers must
size capacity to accommodate worst-case merge (sum of unique axes across all
sources). 255 entries (uint8_t max) is sufficient for rack-scale systems.

Performance: three paths in order of expected frequency:
1. Source empty: O(1) no-op.
2. Identical axis sets: O(n) epoch-max in place, zero entry movement.
3. Different axis sets: O(n+m) in-place right-to-left merge, no scratch.

Returns iree_ok_status() on success (|target| modified, entry_count updated).
Returns IREE_STATUS_RESOURCE_EXHAUSTED if merged count exceeds capacity.

Example:
target = {(A, 3), (B, 5)}       capacity = 4
source = {(A, 7), (C, 2)}
after merge: target = {(A, 7), (B, 5), (C, 2)}   entry_count = 3
```

<a id="sym-279169"></a>

## iree_async_frontier_is_satisfied

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier.h, строка 409 · prototype

```
bool iree_async_frontier_is_satisfied(const iree_async_frontier_t * frontier,const iree_async_frontier_entry_t * current_epochs,iree_host_size_t current_epochs_count)
```

Комментарий исходника

```
Returns true if every entry in |frontier| is satisfied by the corresponding
epoch in |current_epochs|. A frontier is satisfied when all of its axes have
reached at least their target epoch values.

|current_epochs| is a sorted array of (axis, epoch) pairs representing the
current progress of each axis in the system. Axes in |frontier| not found in
|current_epochs| are treated as epoch 0 (unsatisfied unless target is 0).

This is the core predicate for "can this operation execute now?":
if (iree_async_frontier_is_satisfied(cmd->prerequisite, tracker_epochs, n))
execute(cmd);
```

<a id="sym-279170"></a>

## iree_async_axis_table_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier_tracker.h, строка 75 · function

```
void iree_async_axis_table_initialize(iree_async_axis_table_t * table,iree_async_axis_table_entry_t * entries,uint32_t capacity)
```

AST · строки 75–81

```
78 Записывает в table->entries значение entries
79 Записывает в table->count значение 0
80 Записывает в table->capacity значение capacity
```

<a id="sym-279171"></a>

## iree_async_axis_table_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier_tracker.h, строка 86 · function

```
int32_t iree_async_axis_table_add(iree_async_axis_table_t * table,iree_async_axis_t axis,iree_async_semaphore_t * semaphore)
```

AST · строки 86–96

```
89 Если (table->count >= table->capacity)
89   Возвращает -1
90 Объявляет — uint32_t index = table->count++;
91 Записывает в table->entries[index].axis значение axis
92 Вызывает iree_atomic_store(&table->entries[index].current_epoch, 0, iree_memory_order_release)
94 Записывает в table->entries[index].semaphore значение semaphore
95 Возвращает (int32_t)index
```

<a id="sym-279172"></a>

## iree_async_axis_table_find

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier_tracker.h, строка 101 · function

```
int32_t iree_async_axis_table_find(const iree_async_axis_table_t * table,iree_async_axis_t axis)
```

AST · строки 101–107

```
103 Цикл — for (uint32_t i = 0; i < table->count; ++i)
104   Если (table->entries[i].axis == axis)
104     Возвращает (int32_t)i
106 Возвращает -1
```

<a id="sym-279173"></a>

## iree_async_frontier_tracker_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier_tracker.h, строка 218 · prototype

```
iree_status_t iree_async_frontier_tracker_initialize(iree_async_frontier_tracker_t * tracker,iree_async_axis_table_entry_t * axis_table_entries,uint32_t axis_table_capacity,iree_allocator_t allocator)
```

Комментарий исходника

```
Initializes a frontier tracker with pre-allocated axis table storage.
|axis_table_entries| must point to an array of |axis_table_capacity| entries
that remains valid for the lifetime of the tracker.
```

<a id="sym-279174"></a>

## iree_async_frontier_tracker_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier_tracker.h, строка 226 · prototype

```
void iree_async_frontier_tracker_deinitialize(iree_async_frontier_tracker_t * tracker)
```

Комментарий исходника

```
Deinitializes a frontier tracker. All pending waiters are cancelled (their
callbacks fire with IREE_STATUS_CANCELLED). The tracker must not be used
after this call.
```

<a id="sym-279175"></a>

## iree_async_frontier_tracker_advance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier_tracker.h, строка 243 · prototype

```
iree_host_size_t iree_async_frontier_tracker_advance(iree_async_frontier_tracker_t * tracker,iree_async_axis_t axis,uint64_t epoch)
```

Комментарий исходника

```
Advances an axis to a new epoch value. Thread-safe.

If |epoch| is greater than the axis's current epoch, the axis is updated
and any waiters whose frontiers are now fully satisfied are dispatched
(callbacks fire from within this call, on the calling thread).

If |epoch| is less than or equal to the current epoch, this is a no-op
(monotonic timelines never go backwards).

If the axis has an associated semaphore, the semaphore is also signaled
to |epoch| (bridging frontier advancement to the proactor's semaphore wait
infrastructure).

Returns the number of waiters that were dispatched.
```

<a id="sym-279176"></a>

## iree_async_frontier_tracker_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier_tracker.h, строка 261 · prototype

```
iree_status_t iree_async_frontier_tracker_wait(iree_async_frontier_tracker_t * tracker,const iree_async_frontier_t * frontier,iree_async_frontier_waiter_fn_t callback,void * user_data,iree_async_frontier_waiter_t * waiter)
```

Комментарий исходника

```
Registers a waiter for a frontier to be satisfied. Thread-safe.

The |callback| fires (from an advance() call) when every entry in |frontier|
has its axis at or beyond the target epoch. If the frontier is already
satisfied at the time of this call, the callback fires immediately (before
this function returns).

|waiter| is caller-owned storage that must remain valid until the callback
fires or the wait is cancelled. |frontier| must also remain valid for the
same duration.

Returns IREE_STATUS_NOT_FOUND if any axis in the frontier is not in the
tracker's axis table (programming error — all axes must be registered during
session setup).
```

<a id="sym-279177"></a>

## iree_async_frontier_tracker_cancel_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier_tracker.h, строка 273 · prototype

```
void iree_async_frontier_tracker_cancel_wait(iree_async_frontier_tracker_t * tracker,iree_async_frontier_waiter_t * waiter)
```

Комментарий исходника

```
Cancels a pending wait. After this function returns, the callback will not
fire (or has already fired and completed). If the callback is currently
executing on another thread, this function blocks until it returns.

It is safe to call this even if the waiter has already been dispatched
(it becomes a no-op).
```

<a id="sym-279178"></a>

## iree_async_frontier_tracker_fail_axis

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/frontier_tracker.h, строка 284 · prototype

```
void iree_async_frontier_tracker_fail_axis(iree_async_frontier_tracker_t * tracker,iree_async_axis_t axis,iree_status_t status)
```

Комментарий исходника

```
Fails an axis permanently. All pending waiters that reference this axis are
dispatched with |status|. Future waits on this axis will fail immediately.
Takes ownership of |status|.

This propagates device-lost and similar fatal errors through the frontier
system: a failed GPU queue axis causes all dependent operations to fail,
regardless of which machine they're on.
```

<a id="sym-279179"></a>

## iree_async_notification_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/notification.h, строка 229 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_notification_create(iree_async_proactor_t * proactor,iree_async_notification_flags_t flags,iree_async_notification_t ** out_notification)
```

Комментарий исходника

```
Creates a new notification for cross-thread signaling with epoch semantics.

Notifications are lightweight, waitable objects that provide level-triggered
signaling: multiple signals coalesce, and waiters observe any signal that
occurs after their wait was submitted. Use
iree_async_notification_wait_operation_t for async waits, or
iree_async_notification_wait() for synchronous blocking waits (worker
threads).

Availability:
generic | io_uring | IOCP | kqueue
yes     | yes      | yes  | yes

Implementation selection (automatic based on capabilities):
io_uring 6.7+: Futex word with FUTEX_WAIT/WAKE ops (optimal).
io_uring <6.7: Eventfd with linked POLL_ADD + READ.
IOCP: WaitOnAddress / SetEvent.
kqueue: dispatch_semaphore / kevent.
generic: eventfd + poll.

Returns:
IREE_STATUS_OK: Notification created successfully.
IREE_STATUS_RESOURCE_EXHAUSTED: System resource limit reached.
```

<a id="sym-279180"></a>

## iree_async_notification_create_shared

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/notification.h, строка 270 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_notification_create_shared(iree_async_proactor_t * proactor,const iree_async_notification_shared_options_t * options,iree_async_notification_t ** out_notification)
```

Комментарий исходника

```
Creates a shared notification backed by cross-process state.

The epoch counter, wake primitive, and signal primitive are caller-provided
and typically reside in or reference shared memory. The notification does not
take ownership of these resources — the caller is responsible for their
lifetime and cleanup.

The IREE_ASYNC_NOTIFICATION_FLAG_SHARED flag is set automatically.

Returns:
IREE_STATUS_OK: Notification created successfully.
IREE_STATUS_RESOURCE_EXHAUSTED: System resource limit reached.
IREE_STATUS_INVALID_ARGUMENT: NULL epoch_address.
```

<a id="sym-279181"></a>

## iree_async_notification_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/notification.h, строка 276 · prototype

```
IREE_API_EXPORT void iree_async_notification_retain(iree_async_notification_t * notification)
```

Комментарий исходника

```
Retains a reference to the notification.
```

<a id="sym-279182"></a>

## iree_async_notification_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/notification.h, строка 281 · prototype

```
IREE_API_EXPORT void iree_async_notification_release(iree_async_notification_t * notification)
```

Комментарий исходника

```
Releases a reference to the notification.
Destroys when the reference count reaches zero.
```

<a id="sym-279183"></a>

## iree_async_notification_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/notification.h, строка 299 · prototype

```
IREE_API_EXPORT void iree_async_notification_signal(iree_async_notification_t * notification,int32_t wake_count)
```

Комментарий исходника

```
Signals the notification, waking up to |wake_count| waiters.

Thread-safe, async-signal-safe. May be called from any context including
completion callbacks, signal handlers, or other threads.

|wake_count|: Number of waiters to wake.
- 1: Wake a single waiter (typical for producer/consumer).
- INT32_MAX: Wake all waiters (broadcast).

Implementation:
Atomically increments the notification's epoch, then wakes waiters via
the platform primitive (futex_wake, eventfd write, etc.).

Idempotent: Multiple signals before any waiter observes them coalesce into
a single epoch advance. This is intentional for level-triggered semantics.
```

<a id="sym-279184"></a>

## iree_async_notification_query_epoch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/notification.h, строка 315 · prototype

```
IREE_API_EXPORT uint32_t iree_async_notification_query_epoch(iree_async_notification_t * notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-279185"></a>

## iree_async_notification_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/notification.h, строка 332 · prototype

```
IREE_API_EXPORT bool iree_async_notification_wait(iree_async_notification_t * notification,iree_timeout_t timeout)
```

Комментарий исходника

```
Blocks the calling thread until the notification is signaled or timeout
expires.

This is the synchronous blocking API for worker threads that need to wait
on a notification outside the proactor's poll loop. The proactor poll thread
should use NOTIFICATION_WAIT operations instead.

Returns:
true: Notification was signaled.
false: Timeout expired without signal.

Thread safety:
May be called from any thread. Multiple threads may wait concurrently.
However, this function blocks the calling thread and should not be called
from the proactor's poll thread (it would deadlock).
```

<a id="sym-279186"></a>

## iree_async_operation_t::IREE_TRACE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operation.h, строка 227 · prototype

```
iree_async_operation_t::IREE_TRACE(iree_time_t submit_time_ns;)
```

[Одноимённые определения макроса](macros.md#macro-699)

Комментарий исходника

```
Tracing: timestamp of submission for latency measurement.
```

<a id="sym-279187"></a>

## iree_async_operation_retain_resources

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operation.h, строка 272 · prototype

```
IREE_API_EXPORT void iree_async_operation_retain_resources(iree_async_operation_t * operation)
```

Комментарий исходника

```
Retains resources referenced by an operation entering proactor management.
Called at submit time to prevent premature destruction while the operation is
in flight. Each retained resource gets exactly one reference increment.

Close operations (SOCKET_CLOSE, FILE_CLOSE) are intentionally absent: they
consume the caller's reference rather than retaining a new one. The
corresponding release in iree_async_operation_release_resources IS the
consumption, with no prior retain to balance it.
```

<a id="sym-279188"></a>

## iree_async_operation_release_resources

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operation.h, строка 279 · prototype

```
IREE_API_EXPORT void iree_async_operation_release_resources(iree_async_operation_t * operation)
```

Комментарий исходника

```
Releases resources retained by iree_async_operation_retain_resources, plus
consumes caller references for close operations. Called during completion
dispatch, after linked continuation dispatch but before the user's callback.
Must happen BEFORE the callback since the callback may free the operation.
```

<a id="sym-279189"></a>

## iree_async_operation_zero

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operation.h, строка 297 · function

```
void iree_async_operation_zero(iree_async_operation_t * operation,iree_host_size_t total_size)
```

AST · строки 297–303

```
299 Объявляет — iree_host_size_t base_size = sizeof(iree_async_operation_t);
300 Если (total_size > base_size)
301   Вызывает memset((char*)operation + base_size, 0, total_size - base_size)
```

<a id="sym-279190"></a>

## iree_async_operation_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operation.h, строка 307 · function

```
void iree_async_operation_initialize(iree_async_operation_t * operation,iree_async_operation_type_t type,iree_async_operation_flags_t flags,iree_async_completion_fn_t completion_fn,void * user_data)
```

AST · строки 307–323

```
311 Записывает в operation->next значение NULL
312 Записывает в operation->type значение type
313 Вызывает iree_atomic_store(&operation->internal_flags, 0, iree_memory_order_relaxed)
314 Записывает в operation->flags значение flags
315 Записывает в operation->completion_fn значение completion_fn
316 Записывает в operation->user_data значение user_data
317 Записывает в operation->pool значение NULL
318 Записывает в operation->linked_next значение NULL
319 Вызывает IREE_TRACE({ operation->submit_time_ns = 0; })
320 Ветка препроцессора — #if defined(IREE_SANITIZER_THREAD)
321   Вызывает iree_atomic_store(&operation->tsan_bridge, 0, iree_memory_order_relaxed)
```

<a id="sym-279191"></a>

## iree_async_operation_load_internal_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operation.h, строка 327 · function

```
iree_async_operation_internal_flags_t iree_async_operation_load_internal_flags(iree_async_operation_t * operation)
```

AST · строки 327–330

```
328 Возвращает (iree_async_operation_internal_flags_t)iree_atomic_load( &operation->internal_flags, iree_memory_order_acquire)
```

<a id="sym-279192"></a>

## iree_async_operation_set_internal_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operation.h, строка 334 · function

```
void iree_async_operation_set_internal_flags(iree_async_operation_t * operation,iree_async_operation_internal_flags_t flags_to_set)
```

AST · строки 334–339

```
337 Вызывает iree_atomic_fetch_or(&operation->internal_flags, (int32_t)flags_to_set, iree_memory_order_release)
```

<a id="sym-279193"></a>

## iree_async_operation_clear_internal_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operation.h, строка 343 · function

```
void iree_async_operation_clear_internal_flags(iree_async_operation_t * operation)
```

Передаёт управление iree_atomic_store с аргументами &operation->internal_flags, 0, iree_memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает iree_atomic_store(&operation->internal_flags, 0, iree_memory_order_release)
```

<a id="sym-279194"></a>

## iree_async_operation_list_make

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operation.h, строка 349 · function

```
iree_async_operation_list_t iree_async_operation_list_make(iree_async_operation_t ** values,iree_host_size_t count)
```

AST · строки 349–355

```
351 Объявляет — iree_async_operation_list_t list;
352 Записывает в list.values значение values
353 Записывает в list.count значение count
354 Возвращает list
```

<a id="sym-279195"></a>

## iree_async_operation_list_from_one

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operation.h, строка 358 · function

```
iree_async_operation_list_t iree_async_operation_list_from_one(iree_async_operation_t * operation)
```

AST · строки 358–364

```
360 Объявляет — iree_async_operation_list_t list;
361 Записывает в list.values значение &operation
362 Записывает в list.count значение 1
363 Возвращает list
```

<a id="sym-279196"></a>

## iree_async_operation_list_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operation.h, строка 367 · function

```
iree_async_operation_list_t iree_async_operation_list_empty(void)
```

AST · строки 367–373

```
369 Объявляет — iree_async_operation_list_t list;
370 Записывает в list.values значение NULL
371 Записывает в list.count значение 0
372 Возвращает list
```

<a id="sym-279197"></a>

## iree_async_operation_list_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operation.h, строка 376 · function

```
bool iree_async_operation_list_is_empty(iree_async_operation_list_t list)
```

Результат определяет оператор == для левого операнда list.count и правого операнда 0.

AST · строки 376–379

```
378 Возвращает list.count == 0
```

<a id="sym-279198"></a>

## iree_async_socket_recv_operation_t::__anonb6a4343e010a::__anonb6a4343e0208::iree_alignas

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/net.h, строка 195 · prototype

```
iree_async_socket_recv_operation_t::__anonb6a4343e010a::__anonb6a4343e0208::iree_alignas(iree_max_align_t)
```

[Одноимённые определения макроса](macros.md#macro-2305)

Комментарий исходника

```
Storage for struct msghdr used by RECVMSG.
```

<a id="sym-279199"></a>

## iree_async_socket_recv_operation_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/net.h, строка 209 · function

```
iree_status_t iree_async_socket_recv_operation_size(iree_host_size_t buffer_count,iree_host_size_t * out_size)
```

AST · строки 209–214

```
211 Возвращает IREE_STRUCT_LAYOUT( sizeof(iree_async_socket_recv_operation_t), out_size, IREE_STRUCT_FIELD_FAM(buffer_count, iree_async_span_t))
```

<a id="sym-279200"></a>

## iree_async_socket_recv_operation_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/net.h, строка 218 · function

```
void iree_async_socket_recv_operation_initialize(iree_async_socket_recv_operation_t * operation,iree_host_size_t buffer_count)
```

AST · строки 218–224

```
221 Записывает в operation->buffers.values значение (iree_async_span_t*)((uint8_t*)operation + sizeof(*operation))
223 Записывает в operation->buffers.count значение buffer_count
```

<a id="sym-279201"></a>

## iree_async_socket_send_operation_t::__anonb6a4343e030a::__anonb6a4343e0408::iree_alignas

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/net.h, строка 382 · prototype

```
iree_async_socket_send_operation_t::__anonb6a4343e030a::__anonb6a4343e0408::iree_alignas(iree_max_align_t)
```

[Одноимённые определения макроса](macros.md#macro-2305)

Комментарий исходника

```
Storage for struct msghdr used by SENDMSG.
```

<a id="sym-279202"></a>

## iree_async_socket_send_operation_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/net.h, строка 396 · function

```
iree_status_t iree_async_socket_send_operation_size(iree_host_size_t buffer_count,iree_host_size_t * out_size)
```

AST · строки 396–401

```
398 Возвращает IREE_STRUCT_LAYOUT( sizeof(iree_async_socket_send_operation_t), out_size, IREE_STRUCT_FIELD_FAM(buffer_count, iree_async_span_t))
```

<a id="sym-279203"></a>

## iree_async_socket_send_operation_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/net.h, строка 405 · function

```
void iree_async_socket_send_operation_initialize(iree_async_socket_send_operation_t * operation,iree_host_size_t buffer_count,iree_async_socket_send_flags_t send_flags)
```

AST · строки 405–413

```
408 Записывает в operation->buffers.values значение (iree_async_span_t*)((uint8_t*)operation + sizeof(*operation))
410 Записывает в operation->buffers.count значение buffer_count
411 Записывает в operation->send_flags значение send_flags
412 Записывает в operation->bytes_sent значение 0
```

<a id="sym-279204"></a>

## iree_async_socket_sendto_operation_t::__anonb6a4343e050a::__anonb6a4343e0608::iree_alignas

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/net.h, строка 477 · prototype

```
iree_async_socket_sendto_operation_t::__anonb6a4343e050a::__anonb6a4343e0608::iree_alignas(iree_max_align_t)
```

[Одноимённые определения макроса](macros.md#macro-2305)

Комментарий исходника

```
Storage for struct msghdr used by SENDMSG.
```

<a id="sym-279205"></a>

## iree_async_socket_sendto_operation_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/net.h, строка 491 · function

```
iree_status_t iree_async_socket_sendto_operation_size(iree_host_size_t buffer_count,iree_host_size_t * out_size)
```

AST · строки 491–496

```
493 Возвращает IREE_STRUCT_LAYOUT( sizeof(iree_async_socket_sendto_operation_t), out_size, IREE_STRUCT_FIELD_FAM(buffer_count, iree_async_span_t))
```

<a id="sym-279206"></a>

## iree_async_socket_sendto_operation_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/net.h, строка 500 · function

```
void iree_async_socket_sendto_operation_initialize(iree_async_socket_sendto_operation_t * operation,iree_host_size_t buffer_count,iree_async_socket_send_flags_t send_flags,const iree_async_address_t * destination)
```

AST · строки 500–510

```
504 Записывает в operation->buffers.values значение (iree_async_span_t*)((uint8_t*)operation + sizeof(*operation))
506 Записывает в operation->buffers.count значение buffer_count
507 Записывает в operation->send_flags значение send_flags
508 Записывает в operation->destination значение *destination
509 Записывает в operation->bytes_sent значение 0
```

<a id="sym-279207"></a>

## iree_async_socket_recvfrom_operation_t::__anonb6a4343e070a::__anonb6a4343e0808::iree_alignas

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/net.h, строка 570 · prototype

```
iree_async_socket_recvfrom_operation_t::__anonb6a4343e070a::__anonb6a4343e0808::iree_alignas(iree_max_align_t)
```

[Одноимённые определения макроса](macros.md#macro-2305)

Комментарий исходника

```
Storage for struct msghdr used by RECVMSG.
```

<a id="sym-279208"></a>

## iree_async_socket_recvfrom_operation_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/net.h, строка 584 · function

```
iree_status_t iree_async_socket_recvfrom_operation_size(iree_host_size_t buffer_count,iree_host_size_t * out_size)
```

AST · строки 584–589

```
586 Возвращает IREE_STRUCT_LAYOUT( sizeof(iree_async_socket_recvfrom_operation_t), out_size, IREE_STRUCT_FIELD_FAM(buffer_count, iree_async_span_t))
```

<a id="sym-279209"></a>

## iree_async_socket_recvfrom_operation_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/net.h, строка 594 · function

```
void iree_async_socket_recvfrom_operation_initialize(iree_async_socket_recvfrom_operation_t * operation,iree_host_size_t buffer_count)
```

AST · строки 594–602

```
597 Записывает в operation->buffers.values значение (iree_async_span_t*)((uint8_t*)operation + sizeof(*operation))
599 Записывает в operation->buffers.count значение buffer_count
600 Вызывает memset(&operation->sender, 0, sizeof(operation->sender))
601 Записывает в operation->bytes_received значение 0
```

<a id="sym-279210"></a>

## iree_async_sequence_operation_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/scheduling.h, строка 244 · function

```
iree_status_t iree_async_sequence_operation_size(iree_host_size_t step_count,iree_host_size_t * out_size)
```

AST с фрагментами · строки 244–249

```
246 Возвращает IREE_STRUCT_LAYOUT( sizeof(iree_async_sequence_operation_t), out_size, IREE_STRUCT_FIELD_FAM(step_count, iree_async_operation_t*))
```

<a id="sym-279211"></a>

## iree_async_sequence_operation_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/scheduling.h, строка 255 · function

```
void iree_async_sequence_operation_initialize(iree_async_sequence_operation_t * sequence,iree_host_size_t step_count,iree_async_step_fn_t step_fn)
```

AST · строки 255–264

```
258 Записывает в sequence->steps значение (iree_async_operation_t**)((uint8_t*)sequence + sizeof(iree_async_sequence_operation_t))
261 Записывает в sequence->step_count значение step_count
262 Записывает в sequence->current_step значение 0
263 Записывает в sequence->step_fn значение step_fn
```

<a id="sym-279212"></a>

## iree_async_semaphore_wait_operation_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/semaphore.h, строка 85 · function

```
iree_status_t iree_async_semaphore_wait_operation_size(iree_host_size_t count,iree_host_size_t * out_size)
```

AST с фрагментами · строки 85–91

```
87 Возвращает IREE_STRUCT_LAYOUT( sizeof(iree_async_semaphore_wait_operation_t), out_size, IREE_STRUCT_FIELD_FAM(count, iree_async_semaphore_t*), IREE_STRUCT_FIELD_FAM(count, uint64_t))
```

<a id="sym-279213"></a>

## iree_async_semaphore_wait_operation_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/semaphore.h, строка 95 · function

```
void iree_async_semaphore_wait_operation_initialize(iree_async_semaphore_wait_operation_t * operation,iree_host_size_t count,iree_async_wait_mode_t mode)
```

AST · строки 95–105

```
98 Объявляет — uint8_t* trailing = (uint8_t*)operation + sizeof(*operation);
99 Записывает в operation->semaphores значение (iree_async_semaphore_t**)trailing
100 Обновляет trailing операцией += с count * sizeof(iree_async_semaphore_t*)
101 Записывает в operation->values значение (uint64_t*)trailing
102 Записывает в operation->count значение count
103 Записывает в operation->mode значение mode
104 Записывает в operation->satisfied_index значение 0
```

<a id="sym-279214"></a>

## iree_async_semaphore_signal_operation_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/semaphore.h, строка 163 · function

```
iree_status_t iree_async_semaphore_signal_operation_size(iree_host_size_t count,iree_host_size_t * out_size)
```

AST с фрагментами · строки 163–169

```
165 Возвращает IREE_STRUCT_LAYOUT( sizeof(iree_async_semaphore_signal_operation_t), out_size, IREE_STRUCT_FIELD_FAM(count, iree_async_semaphore_t*), IREE_STRUCT_FIELD_FAM(count, uint64_t))
```

<a id="sym-279215"></a>

## iree_async_semaphore_signal_operation_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/operations/semaphore.h, строка 173 · function

```
void iree_async_semaphore_signal_operation_initialize(iree_async_semaphore_signal_operation_t * operation,iree_host_size_t count)
```

AST · строки 173–182

```
176 Объявляет — uint8_t* trailing = (uint8_t*)operation + sizeof(*operation);
177 Записывает в operation->semaphores значение (iree_async_semaphore_t**)trailing
178 Обновляет trailing операцией += с count * sizeof(iree_async_semaphore_t*)
179 Записывает в operation->values значение (uint64_t*)trailing
180 Записывает в operation->count значение count
181 Записывает в operation->frontier значение NULL
```

<a id="sym-279216"></a>

## iree_async_proactor_create_io_uring

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/api.h, строка 36 · prototype

```
iree_status_t iree_async_proactor_create_io_uring(iree_async_proactor_options_t options,iree_allocator_t allocator,iree_async_proactor_t ** out_proactor)
```

Комментарий исходника

```
Creates an io_uring-based proactor implementation for Linux.

io_uring provides true async I/O with minimal syscall overhead:
- Single submission queue for all operation types
- Completion queue drains without syscalls (memory-mapped)
- Linked SQEs for kernel-side operation chaining
- Registered buffers for zero-copy I/O
- Provided buffer rings for multishot receives

Requires kernel 5.1+ with io_uring support enabled.

Returns IREE_STATUS_UNAVAILABLE if io_uring is not usable on this system:
kernel too old (ENOSYS), blocked by seccomp/sysctl (EPERM), insufficient
locked memory (ENOMEM), or other io_uring_setup failures. The specific
errno is included in the status message for diagnostics.
```

<a id="sym-279217"></a>

## iree_io_uring_buffer_ring_options_default

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/buffer_ring.h, строка 106 · function

```
iree_io_uring_buffer_ring_options_t iree_io_uring_buffer_ring_options_default(void)
```

AST · строки 106–110

```
107 Объявляет — iree_io_uring_buffer_ring_options_t options = {0};
108 Записывает в options.hint_transparent_huge_pages значение true
109 Возвращает options
```

<a id="sym-279218"></a>

## iree_io_uring_buffer_ring_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/buffer_ring.h, строка 125 · prototype

```
iree_status_t iree_io_uring_buffer_ring_allocate(int ring_fd,iree_io_uring_buffer_ring_options_t options,iree_allocator_t allocator,iree_io_uring_buffer_ring_t ** out_ring)
```

Комментарий исходника

```
Allocates and registers a provided buffer ring with the kernel.

Allocates page-aligned ring memory, registers it via
IORING_REGISTER_PBUF_RING, and populates all buffer entries as initially
available.

Returns IREE_STATUS_INVALID_ARGUMENT if buffer_count is not a power of 2.
Returns IREE_STATUS_UNAVAILABLE if PBUF_RING is not supported (kernel
< 5.19).
```

<a id="sym-279219"></a>

## iree_io_uring_buffer_ring_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/buffer_ring.h, строка 135 · prototype

```
void iree_io_uring_buffer_ring_free(iree_io_uring_buffer_ring_t * ring)
```

Комментарий исходника

```
Unregisters and frees a buffer ring.

Unregisters from the kernel (IORING_UNREGISTER_PBUF_RING), frees ring memory,
and releases the ring structure. The ring pointer is invalid after this call.

Safe to call with NULL (no-op).
```

<a id="sym-279220"></a>

## iree_io_uring_buffer_ring_recycle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/buffer_ring.h, строка 148 · prototype

```
void iree_io_uring_buffer_ring_recycle(iree_io_uring_buffer_ring_t * ring,uint16_t buffer_index)
```

Комментарий исходника

```
Returns a buffer to the ring, making it available for kernel selection.

Call this after processing a received buffer to recycle it for future
receives. The buffer_index is obtained from the CQE flags:
uint16_t buffer_index = cqe->flags >> IORING_CQE_BUFFER_SHIFT;

This operation is O(1) and lock-free (atomic tail increment).
```

<a id="sym-279221"></a>

## iree_io_uring_buffer_ring_group_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/buffer_ring.h, строка 156 · prototype

```
uint16_t iree_io_uring_buffer_ring_group_id(const iree_io_uring_buffer_ring_t * ring)
```

Комментарий исходника

```
Returns the buffer group ID for use in SQE configuration.
```

<a id="sym-279222"></a>

## iree_io_uring_buffer_ring_fd

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/buffer_ring.h, строка 160 · prototype

```
int iree_io_uring_buffer_ring_fd(const iree_io_uring_buffer_ring_t * ring)
```

Комментарий исходника

```
Returns the io_uring ring fd this buffer ring is registered with.
```

<a id="sym-279223"></a>

## iree_io_uring_buffer_ring_page_alignment

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/buffer_ring.h, строка 163 · prototype

```
iree_host_size_t iree_io_uring_buffer_ring_page_alignment(const iree_io_uring_buffer_ring_t * ring)
```

Комментарий исходника

```
Returns the page alignment used for ring memory allocation.
```

<a id="sym-279224"></a>

## iree_io_uring_buffer_ring_capacity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/buffer_ring.h, строка 167 · prototype

```
iree_host_size_t iree_io_uring_buffer_ring_capacity(const iree_io_uring_buffer_ring_t * ring)
```

Комментарий исходника

```
Returns the total capacity (number of buffer slots) in the ring.
```

<a id="sym-279225"></a>

## iree_io_uring_buffer_ring_buffer_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/buffer_ring.h, строка 171 · prototype

```
iree_host_size_t iree_io_uring_buffer_ring_buffer_size(const iree_io_uring_buffer_ring_t * ring)
```

Комментарий исходника

```
Returns the size of each buffer in bytes.
```

<a id="sym-279226"></a>

## iree_io_uring_buffer_ring_buffer_base

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/buffer_ring.h, строка 175 · prototype

```
void * iree_io_uring_buffer_ring_buffer_base(const iree_io_uring_buffer_ring_t * ring)
```

Комментарий исходника

```
Returns the base address of the buffer slab.
```

<a id="sym-279227"></a>

## iree_async_io_uring_notification_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/notification.h, строка 29 · prototype

```
iree_status_t iree_async_io_uring_notification_create(iree_async_proactor_io_uring_t * proactor,iree_async_notification_flags_t flags,iree_async_notification_t ** out_notification)
```

Комментарий исходника

```
Creates an io_uring notification. Selects futex mode when the proactor has
FUTEX_OPERATIONS capability, otherwise creates an eventfd for poll-based
waits.
```

<a id="sym-279228"></a>

## iree_async_io_uring_notification_create_shared

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/notification.h, строка 36 · prototype

```
iree_status_t iree_async_io_uring_notification_create_shared(iree_async_proactor_io_uring_t * proactor,const iree_async_notification_shared_options_t * options,iree_async_notification_t ** out_notification)
```

Комментарий исходника

```
Creates a shared io_uring notification backed by cross-process state.
The epoch and optional wake primitives are caller-provided.
```

<a id="sym-279229"></a>

## iree_async_io_uring_notification_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/notification.h, строка 42 · prototype

```
void iree_async_io_uring_notification_destroy(iree_async_proactor_io_uring_t * proactor,iree_async_notification_t * notification)
```

Комментарий исходника

```
Destroys an io_uring notification, closing the eventfd if in event mode.
```

<a id="sym-279230"></a>

## iree_async_io_uring_notification_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/notification.h, строка 48 · prototype

```
void iree_async_io_uring_notification_signal(iree_async_proactor_t * base_proactor,iree_async_notification_t * notification,int32_t wake_count)
```

Комментарий исходника

```
Platform-specific signal wakeup (futex_wake or eventfd write).
Called from the shared notification_signal() after epoch increment.
```

<a id="sym-279231"></a>

## iree_async_io_uring_notification_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/notification.h, строка 54 · prototype

```
bool iree_async_io_uring_notification_wait(iree_async_proactor_t * base_proactor,iree_async_notification_t * notification,iree_timeout_t timeout)
```

Комментарий исходника

```
Platform-specific synchronous wait (futex_wait or poll on eventfd).
Called from the shared notification_wait().
```

<a id="sym-279232"></a>

## iree_async_proactor_io_uring_cast

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/proactor.h, строка 204 · function

```
iree_async_proactor_io_uring_t * iree_async_proactor_io_uring_cast(iree_async_proactor_t * proactor)
```

AST · строки 204–207

```
206 Возвращает (iree_async_proactor_io_uring_t*)proactor
```

<a id="sym-279233"></a>

## iree_async_proactor_io_uring_detect_capabilities

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/proactor.h, строка 341 · prototype

```
iree_status_t iree_async_proactor_io_uring_detect_capabilities(int ring_fd,uint32_t ring_features,iree_async_proactor_capabilities_t * out_capabilities)
```

Комментарий исходника

```
Capability probing (called from create).
Probes the kernel for supported io_uring features and populates
|out_capabilities| with the detected capabilities.
Returns IREE_STATUS_UNAVAILABLE if the kernel is too old.
```

<a id="sym-279234"></a>

## iree_async_proactor_io_uring_register_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/proactor.h, строка 346 · prototype

```
iree_status_t iree_async_proactor_io_uring_register_buffer(iree_async_proactor_t * proactor,iree_async_buffer_registration_state_t * state,iree_byte_span_t buffer,iree_async_buffer_access_flags_t access_flags,iree_async_buffer_registration_entry_t ** out_entry)
```

Комментарий исходника

```
Buffer registration vtable implementations (in proactor_registration.c).
```

<a id="sym-279235"></a>

## iree_async_proactor_io_uring_register_dmabuf

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/proactor.h, строка 351 · prototype

```
iree_status_t iree_async_proactor_io_uring_register_dmabuf(iree_async_proactor_t * base_proactor,iree_async_buffer_registration_state_t * state,int dmabuf_fd,uint64_t offset,iree_host_size_t length,iree_async_buffer_access_flags_t access_flags,iree_async_buffer_registration_entry_t ** out_entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-279236"></a>

## iree_async_proactor_io_uring_unregister_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/proactor.h, строка 357 · prototype

```
void iree_async_proactor_io_uring_unregister_buffer(iree_async_proactor_t * proactor,iree_async_buffer_registration_entry_t * entry,iree_async_buffer_registration_state_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-279237"></a>

## iree_async_proactor_io_uring_register_slab

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/proactor.h, строка 361 · prototype

```
iree_status_t iree_async_proactor_io_uring_register_slab(iree_async_proactor_t * base_proactor,iree_async_slab_t * slab,iree_async_buffer_access_flags_t access_flags,iree_async_region_t ** out_region)
```

Реализация для этой записи пока не установлена.

<a id="sym-279238"></a>

## iree_async_proactor_io_uring_submit_continuation_chain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/proactor.h, строка 367 · prototype

```
void iree_async_proactor_io_uring_submit_continuation_chain(iree_async_proactor_io_uring_t * proactor,iree_async_operation_t * chain_head)
```

Комментарий исходника

```
Continuation dispatch helpers (in proactor.c, used by proactor_submit.c).
```

<a id="sym-279239"></a>

## iree_async_proactor_io_uring_push_software_completion

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/proactor.h, строка 373 · prototype

```
void iree_async_proactor_io_uring_push_software_completion(iree_async_proactor_io_uring_t * proactor,iree_async_operation_t * operation,iree_status_t status)
```

Комментарий исходника

```
Pushes a completed software operation to the MPSC queue for callback
delivery on the poll thread (in proactor.c, used by proactor_submit.c).
```

<a id="sym-279240"></a>

## iree_async_proactor_io_uring_dispatch_continuation_chain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/proactor.h, строка 381 · prototype

```
void iree_async_proactor_io_uring_dispatch_continuation_chain(iree_async_proactor_io_uring_t * proactor,iree_async_operation_t * chain_head)
```

Комментарий исходника

```
Iteratively dispatches a continuation chain containing software operations.
Software ops execute inline (side effects only) with completions pushed to
MPSC for poll-thread callback delivery. Kernel ops are submitted to the ring
for CQE-driven completion. (In proactor_submit.c, used by proactor.c.)
```

<a id="sym-279241"></a>

## iree_async_proactor_io_uring_cancel_continuation_chain_to_mpsc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/proactor.h, строка 388 · prototype

```
void iree_async_proactor_io_uring_cancel_continuation_chain_to_mpsc(iree_async_proactor_io_uring_t * proactor,iree_async_operation_t * chain_head)
```

Комментарий исходника

```
Cancels a continuation chain by pushing CANCELLED completions to the MPSC
queue. Resources are retained before pushing so the drain's release is
balanced. (In proactor_submit.c, used by proactor.c.)
```

<a id="sym-279242"></a>

## iree_async_proactor_io_uring_submit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/proactor.h, строка 393 · prototype

```
iree_status_t iree_async_proactor_io_uring_submit(iree_async_proactor_t * base_proactor,iree_async_operation_list_t operations)
```

Комментарий исходника

```
Submit vtable implementation (in proactor_submit.c).
```

<a id="sym-279243"></a>

## iree_async_io_uring_register_relay

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/relay.h, строка 52 · prototype

```
iree_status_t iree_async_io_uring_register_relay(iree_async_proactor_io_uring_t * proactor,iree_async_relay_source_t source,iree_async_relay_sink_t sink,iree_async_relay_flags_t flags,iree_async_relay_error_callback_t error_callback,iree_async_relay_t ** out_relay)
```

Реализация для этой записи пока не установлена.

<a id="sym-279244"></a>

## iree_async_io_uring_unregister_relay

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/relay.h, строка 58 · prototype

```
void iree_async_io_uring_unregister_relay(iree_async_proactor_io_uring_t * proactor,iree_async_relay_t * relay)
```

Реализация для этой записи пока не установлена.

<a id="sym-279245"></a>

## iree_async_io_uring_handle_relay_cqe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/relay.h, строка 63 · prototype

```
void iree_async_io_uring_handle_relay_cqe(iree_async_proactor_io_uring_t * proactor,iree_async_relay_t * relay,int32_t result,uint32_t cqe_flags)
```

Комментарий исходника

```
Called from CQE processing when a relay's source fires.
Executes the sink action and handles re-arming or cleanup.
```

<a id="sym-279246"></a>

## iree_async_io_uring_retry_pending_relays

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/relay.h, строка 69 · prototype

```
void iree_async_io_uring_retry_pending_relays(iree_async_proactor_io_uring_t * proactor)
```

Комментарий исходника

```
Retries re-arming relays that are in PENDING_REARM state.
Called from poll() after processing CQEs when SQ space may be available.
```

<a id="sym-279247"></a>

## iree_async_io_uring_socket_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/socket.h, строка 28 · prototype

```
iree_status_t iree_async_io_uring_socket_create(iree_async_proactor_io_uring_t * proactor,iree_async_socket_type_t type,iree_async_socket_options_t options,iree_async_socket_t ** out_socket)
```

Комментарий исходника

```
Creates a new socket bound to the io_uring proactor.
Allocates the socket struct, creates the underlying platform socket,
applies options via setsockopt, and sets up the initial state.
```

<a id="sym-279248"></a>

## iree_async_io_uring_socket_import

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/socket.h, строка 37 · prototype

```
iree_status_t iree_async_io_uring_socket_import(iree_async_proactor_io_uring_t * proactor,iree_async_primitive_t primitive,iree_async_socket_type_t type,iree_async_socket_flags_t flags,iree_async_socket_t ** out_socket)
```

Комментарий исходника

```
Imports an existing platform socket handle as a proactor-managed socket.
The proactor takes ownership of the handle (will close it on destroy).
Socket options are not applied - caller is responsible for pre-configuration.
The |flags| parameter declares runtime behavior (e.g., ZERO_COPY for sockets
where the caller already set SO_ZEROCOPY).
```

<a id="sym-279249"></a>

## iree_async_io_uring_socket_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/socket.h, строка 44 · prototype

```
void iree_async_io_uring_socket_destroy(iree_async_proactor_io_uring_t * proactor,iree_async_socket_t * socket)
```

Комментарий исходника

```
Destroys a socket created or imported by this proactor.
Closes the underlying platform handle and frees the socket struct.
```

<a id="sym-279250"></a>

## iree_io_uring_sparse_table_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/sparse_table.h, строка 63 · prototype

```
iree_status_t iree_io_uring_sparse_table_allocate(uint16_t capacity,iree_allocator_t allocator,iree_io_uring_sparse_table_t ** out_table)
```

Комментарий исходника

```
Allocates a sparse table with the given slot |capacity|.
Single allocation: struct + trailing bitmap words. All slots start free.
```

<a id="sym-279251"></a>

## iree_io_uring_sparse_table_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/sparse_table.h, строка 69 · prototype

```
void iree_io_uring_sparse_table_free(iree_io_uring_sparse_table_t * table,iree_allocator_t allocator)
```

Комментарий исходника

```
Frees the sparse table. No-op if |table| is NULL.
The caller must ensure no kernel resource table references remain.
```

<a id="sym-279252"></a>

## iree_io_uring_sparse_table_lock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/sparse_table.h, строка 74 · prototype

```
void iree_io_uring_sparse_table_lock(iree_io_uring_sparse_table_t * table)
```

Комментарий исходника

```
Acquires the table lock. Callers must hold across acquire + syscall
sequences to prevent concurrent slot assignment.
```

<a id="sym-279253"></a>

## iree_io_uring_sparse_table_unlock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/sparse_table.h, строка 77 · prototype

```
void iree_io_uring_sparse_table_unlock(iree_io_uring_sparse_table_t * table)
```

Комментарий исходника

```
Releases the table lock.
```

<a id="sym-279254"></a>

## iree_io_uring_sparse_table_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/sparse_table.h, строка 82 · prototype

```
int32_t iree_io_uring_sparse_table_acquire(iree_io_uring_sparse_table_t * table,uint16_t count)
```

Комментарий исходника

```
Acquires a contiguous range of |count| slots using first-fit strategy.
Returns the starting index, or -1 if insufficient contiguous space.
Caller MUST hold the lock.
```

<a id="sym-279255"></a>

## iree_io_uring_sparse_table_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/sparse_table.h, строка 87 · prototype

```
void iree_io_uring_sparse_table_release(iree_io_uring_sparse_table_t * table,uint16_t start,uint16_t count)
```

Комментарий исходника

```
Releases a contiguous range of |count| slots starting at |start|.
Caller MUST hold the lock.
```

<a id="sym-279256"></a>

## iree_io_uring_sparse_table_capacity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/sparse_table.h, строка 91 · function

```
uint16_t iree_io_uring_sparse_table_capacity(const iree_io_uring_sparse_table_t * table)
```

AST · строки 91–94

```
93 Возвращает (uint16_t)table->bitmap.bit_count
```

<a id="sym-279257"></a>

## iree_io_uring_ring_sq_lock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 99 · function

```
void iree_io_uring_ring_sq_lock(iree_io_uring_ring_t * ring)
```

AST · строки 99–105

```
100 Цикл с условием — while (iree_atomic_exchange(&ring->sq_lock, 1, iree_memory_order_acquire))
```

<a id="sym-279258"></a>

## iree_io_uring_ring_sq_unlock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 108 · function

```
void iree_io_uring_ring_sq_unlock(iree_io_uring_ring_t * ring)
```

Передаёт управление iree_atomic_store с аргументами &ring->sq_lock, 0, iree_memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 108–110

```
109 Вызывает iree_atomic_store(&ring->sq_lock, 0, iree_memory_order_release)
```

<a id="sym-279259"></a>

## iree_io_uring_ring_options_default

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 128 · function

```
iree_io_uring_ring_options_t iree_io_uring_ring_options_default(void)
```

AST · строки 128–135

```
130 Объявляет — iree_io_uring_ring_options_t options = {0};
131 Записывает в options.sq_entries значение 256
132 Записывает в options.setup_flags значение IREE_IORING_SETUP_SINGLE_ISSUER | IREE_IORING_SETUP_DEFER_TASKRUN
134 Возвращает options
```

<a id="sym-279260"></a>

## iree_io_uring_ring_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 142 · prototype

```
iree_status_t iree_io_uring_ring_initialize(iree_io_uring_ring_options_t options,iree_io_uring_ring_t * out_ring)
```

Комментарий исходника

```
Initializes an io_uring ring.
Creates the ring via io_uring_setup and maps the ring buffers.

Returns IREE_STATUS_UNAVAILABLE if io_uring is not supported on this system
(kernel too old, disabled, or permission denied).
```

<a id="sym-279261"></a>

## iree_io_uring_ring_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 148 · prototype

```
void iree_io_uring_ring_deinitialize(iree_io_uring_ring_t * ring)
```

Комментарий исходника

```
Deinitializes an io_uring ring.
Unmaps ring buffers and closes the ring fd. Safe to call on a zero-
initialized or partially initialized ring.
```

<a id="sym-279262"></a>

## iree_io_uring_ring_sq_space_left

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 155 · function

```
uint32_t iree_io_uring_ring_sq_space_left(iree_io_uring_ring_t * ring)
```

AST · строки 155–162

```
158 Объявляет — uint32_t head = iree_atomic_load((iree_atomic_int32_t*)ring->sq_head, iree_memory_order_acquire);
161 Возвращает ring->sq_entries - (ring->sq_local_tail - head)
```

<a id="sym-279263"></a>

## iree_io_uring_ring_sq_pending

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 165 · function

```
uint32_t iree_io_uring_ring_sq_pending(iree_io_uring_ring_t * ring)
```

AST · строки 165–168

```
167 Возвращает ring->sq_local_tail - *ring->sq_tail
```

<a id="sym-279264"></a>

## iree_io_uring_ring_sq_rollback

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 172 · function

```
void iree_io_uring_ring_sq_rollback(iree_io_uring_ring_t * ring,uint32_t count)
```

AST · строки 172–175

```
174 Обновляет ring->sq_local_tail операцией -= с count
```

<a id="sym-279265"></a>

## iree_io_uring_ring_get_sqe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 180 · prototype

```
iree_io_uring_sqe_t * iree_io_uring_ring_get_sqe(iree_io_uring_ring_t * ring)
```

Комментарий исходника

```
Gets the next SQE slot for filling. Returns NULL if SQ is full.
The returned SQE is zeroed and ready to fill with operation details.
After filling, call iree_io_uring_ring_submit() to submit pending SQEs.
```

<a id="sym-279266"></a>

## iree_io_uring_ring_submit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 186 · prototype

```
iree_status_t iree_io_uring_ring_submit(iree_io_uring_ring_t * ring,uint32_t min_complete,uint32_t flags)
```

Комментарий исходника

```
Submits all pending SQEs that were acquired via get_sqe().
Automatically calculates the number of SQEs to submit from ring state.
|min_complete| is the minimum number of CQEs to wait for (0 for non-blocking)
|flags| are IORING_ENTER_* flags.
```

<a id="sym-279267"></a>

## iree_io_uring_ring_cq_ready

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 194 · function

```
bool iree_io_uring_ring_cq_ready(iree_io_uring_ring_t * ring)
```

AST · строки 194–199

```
196 Объявляет — uint32_t tail = iree_atomic_load((iree_atomic_int32_t*)ring->cq_tail, iree_memory_order_acquire);
198 Возвращает *ring->cq_head != tail
```

<a id="sym-279268"></a>

## iree_io_uring_ring_cq_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 202 · function

```
uint32_t iree_io_uring_ring_cq_count(iree_io_uring_ring_t * ring)
```

AST · строки 202–206

```
203 Объявляет — uint32_t tail = iree_atomic_load((iree_atomic_int32_t*)ring->cq_tail, iree_memory_order_acquire);
205 Возвращает tail - *ring->cq_head
```

<a id="sym-279269"></a>

## iree_io_uring_ring_peek_cqe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 210 · function

```
iree_io_uring_cqe_t * iree_io_uring_ring_peek_cqe(iree_io_uring_ring_t * ring)
```

AST · строки 210–217

```
212 Объявляет — uint32_t tail = iree_atomic_load((iree_atomic_int32_t*)ring->cq_tail, iree_memory_order_acquire);
214 Объявляет — uint32_t head = *ring->cq_head;
215 Если (head == tail)
215   Возвращает NULL
216 Возвращает &ring->cqes[head & ring->cq_mask]
```

<a id="sym-279270"></a>

## iree_io_uring_ring_cq_advance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 221 · function

```
void iree_io_uring_ring_cq_advance(iree_io_uring_ring_t * ring,uint32_t count)
```

AST · строки 221–225

```
223 Вызывает iree_atomic_store((iree_atomic_int32_t*)ring->cq_head, *ring->cq_head + count, iree_memory_order_release)
```

<a id="sym-279271"></a>

## iree_io_uring_ring_wait_cqe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/io_uring/uring.h, строка 233 · prototype

```
iree_status_t iree_io_uring_ring_wait_cqe(iree_io_uring_ring_t * ring,uint32_t min_complete,bool flush_pending,iree_duration_t timeout_ns)
```

Комментарий исходника

```
Waits for at least |min_complete| CQEs with timeout.
|flush_pending| controls whether to submit pending SQEs before waiting.
|timeout_ns| is the timeout in nanoseconds (IREE_DURATION_ZERO for
non-blocking, IREE_DURATION_INFINITE for infinite wait).

Returns OK if completions are available, DEADLINE_EXCEEDED on timeout.
```

<a id="sym-279272"></a>

## iree_async_proactor_create_iocp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/api.h, строка 37 · prototype

```
iree_status_t iree_async_proactor_create_iocp(iree_async_proactor_options_t options,iree_allocator_t allocator,iree_async_proactor_t ** out_proactor)
```

Комментарий исходника

```
Creates an IOCP-based proactor implementation for Windows.

IOCP (I/O Completion Ports) provides completion-based async I/O:
- Overlapped I/O: kernel performs I/O and posts completion packets
- GetQueuedCompletionStatusEx: batch dequeue of completions
- PostQueuedCompletionStatus: cross-thread wakeup and messaging
- AcceptEx/ConnectEx: fully async socket operations
- RegisterWaitForSingleObject: event/handle monitoring

No worker threads are needed: IOCP is natively completion-based, so the
kernel performs I/O directly and posts results to the completion port.

Requires Windows Vista+ (GetQueuedCompletionStatusEx, CancelIoEx).
Sync notification waits use WaitOnAddress (Windows 8+).

Returns IREE_STATUS_UNAVAILABLE if IOCP creation fails.
```

<a id="sym-279273"></a>

## iree_async_proactor_iocp_t::__anon2eaffe1c0808::LONG

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/proactor.h, строка 338 · prototype

```
iree_async_proactor_iocp_t::__anon2eaffe1c0808::LONG(NTAPI * NtCreateWaitCompletionPacket)
```

Комментарий исходника

```
Function pointer types use LONG instead of NTSTATUS because NTSTATUS
is defined in <winnt.h> only when WIN32_NO_STATUS is not set, and
<ntstatus.h> or other headers may have set it. NTSTATUS is typedef'd
as LONG in all Windows SDKs.
```

<a id="sym-279274"></a>

## iree_async_proactor_iocp_t::__anon2eaffe1c0808::LONG

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/proactor.h, строка 344 · prototype

```
iree_async_proactor_iocp_t::__anon2eaffe1c0808::LONG(NTAPI * NtAssociateWaitCompletionPacket)
```

Комментарий исходника

```
AlreadySignaled is declared as PBOOLEAN in the NT prototype but the
kernel writes a full 32-bit value. Using BOOLEAN* corrupts the caller's
stack. Go's runtime uses int32 for the same reason.
```

<a id="sym-279275"></a>

## iree_async_proactor_iocp_t::__anon2eaffe1c0808::LONG

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/proactor.h, строка 348 · prototype

```
iree_async_proactor_iocp_t::__anon2eaffe1c0808::LONG(NTAPI * NtCancelWaitCompletionPacket)
```

Реализация для этой записи пока не установлена.

<a id="sym-279276"></a>

## iree_async_proactor_iocp_cast

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/proactor.h, строка 375 · function

```
iree_async_proactor_iocp_t * iree_async_proactor_iocp_cast(iree_async_proactor_t * proactor)
```

AST · строки 375–378

```
377 Возвращает (iree_async_proactor_iocp_t*)proactor
```

<a id="sym-279277"></a>

## iree_async_proactor_iocp_wake

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/proactor.h, строка 444 · prototype

```
void iree_async_proactor_iocp_wake(iree_async_proactor_t * base_proactor)
```

Комментарий исходника

```
Wakes the poll thread by posting a sentinel completion to the IOCP port.
(proactor.c)
```

<a id="sym-279278"></a>

## iree_async_proactor_iocp_push_pending

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/proactor.h, строка 448 · prototype

```
void iree_async_proactor_iocp_push_pending(iree_async_proactor_iocp_t * proactor,iree_async_operation_t * operation)
```

Комментарий исходника

```
Enqueues an operation to the pending_queue for poll-thread processing.
Retains operation resources and wakes the poll thread. (proactor.c)
```

<a id="sym-279279"></a>

## iree_async_proactor_iocp_release_carrier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/proactor.h, строка 454 · prototype

```
void iree_async_proactor_iocp_release_carrier(iree_async_proactor_iocp_t * proactor,iree_async_iocp_carrier_t * carrier)
```

Комментарий исходника

```
Returns a carrier to the freelist for reuse. Decrements the outstanding
carrier count. The carrier must not be referenced after this call.
(proactor_submit.c)
```

<a id="sym-279280"></a>

## iree_async_proactor_iocp_cancel_continuation_chain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/proactor.h, строка 459 · prototype

```
iree_host_size_t iree_async_proactor_iocp_cancel_continuation_chain(iree_async_operation_t * chain_head)
```

Комментарий исходника

```
Cancels a continuation chain by directly invoking callbacks with CANCELLED.
Returns the number of callbacks invoked. (proactor_submit.c)
```

<a id="sym-279281"></a>

## iree_async_proactor_iocp_submit_continuation_chain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/proactor.h, строка 465 · prototype

```
void iree_async_proactor_iocp_submit_continuation_chain(iree_async_proactor_iocp_t * proactor,iree_async_operation_t * chain_head)
```

Комментарий исходника

```
Submits a continuation chain head. On submit failure, fires the chain head's
callback with the error and cancels remaining continuations.
(proactor_submit.c)
```

<a id="sym-279282"></a>

## iree_async_proactor_iocp_dispatch_linked_continuation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/proactor.h, строка 471 · prototype

```
iree_host_size_t iree_async_proactor_iocp_dispatch_linked_continuation(iree_async_proactor_iocp_t * proactor,iree_async_operation_t * operation,iree_status_t trigger_status)
```

Комментарий исходника

```
Dispatches a linked_next continuation chain based on the trigger's status.
On success: submits the chain. On failure: cancels with CANCELLED callbacks.
Returns the number of directly-invoked callbacks. (proactor_submit.c)
```

<a id="sym-279283"></a>

## iree_async_proactor_iocp_semaphore_wait_enqueue_completion

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/proactor.h, строка 478 · prototype

```
void iree_async_proactor_iocp_semaphore_wait_enqueue_completion(iree_async_iocp_semaphore_wait_tracker_t * tracker)
```

Комментарий исходника

```
Enqueues a completed semaphore wait tracker for the poll thread to drain.
Called from timepoint callbacks running on arbitrary threads.
(proactor_submit.c)
```

<a id="sym-279284"></a>

## iree_async_proactor_iocp_submit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/proactor.h, строка 482 · prototype

```
iree_status_t iree_async_proactor_iocp_submit(iree_async_proactor_t * base_proactor,iree_async_operation_list_t operations)
```

Комментарий исходника

```
Submit vtable implementation (in proactor_submit.c).
```

<a id="sym-279285"></a>

## iree_async_iocp_socket_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/socket.h, строка 30 · prototype

```
iree_status_t iree_async_iocp_socket_create(iree_async_proactor_iocp_t * proactor,iree_async_socket_type_t type,iree_async_socket_options_t options,iree_async_socket_t ** out_socket)
```

Комментарий исходника

```
Creates a new socket bound to the IOCP proactor.
Allocates the socket struct, creates the underlying WSASocket with
WSA_FLAG_OVERLAPPED, applies options via setsockopt, associates the socket
with the IOCP completion port, and initializes WSA extension function
pointers on first use.
```

<a id="sym-279286"></a>

## iree_async_iocp_socket_import

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/socket.h, строка 41 · prototype

```
iree_status_t iree_async_iocp_socket_import(iree_async_proactor_iocp_t * proactor,iree_async_primitive_t primitive,iree_async_socket_type_t type,iree_async_socket_flags_t flags,iree_async_socket_t ** out_socket)
```

Комментарий исходника

```
Imports an existing platform socket handle as a proactor-managed socket.
The proactor takes ownership of the handle (will close it on destroy).
The socket is associated with the IOCP completion port. Socket options are
not applied — caller is responsible for pre-configuration including
WSA_FLAG_OVERLAPPED at socket creation time. The |flags| parameter declares
runtime behavior (e.g., ZERO_COPY for sockets where the caller already set
SO_ZEROCOPY).
```

<a id="sym-279287"></a>

## iree_async_iocp_socket_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/socket.h, строка 49 · prototype

```
void iree_async_iocp_socket_destroy(iree_async_proactor_iocp_t * proactor,iree_async_socket_t * socket)
```

Комментарий исходника

```
Destroys a socket created or imported by this proactor.
Closes the underlying socket handle via closesocket() and frees the socket
struct.
```

<a id="sym-279288"></a>

## iree_async_iocp_timer_list_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/timer_list.h, строка 31 · function

```
void iree_async_iocp_timer_list_initialize(iree_async_iocp_timer_list_t * list)
```

AST · строки 31–35

```
33 Записывает в list->head значение NULL
34 Записывает в list->tail значение NULL
```

<a id="sym-279289"></a>

## iree_async_iocp_timer_list_insert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/timer_list.h, строка 40 · prototype

```
void iree_async_iocp_timer_list_insert(iree_async_iocp_timer_list_t * list,iree_async_timer_operation_t * timer)
```

Комментарий исходника

```
Inserts a timer into the list, maintaining deadline order.
O(1) when the deadline is >= the current tail (monotonic fast path),
O(n) otherwise.
```

<a id="sym-279290"></a>

## iree_async_iocp_timer_list_remove

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/timer_list.h, строка 45 · prototype

```
void iree_async_iocp_timer_list_remove(iree_async_iocp_timer_list_t * list,iree_async_timer_operation_t * timer)
```

Комментарий исходника

```
Removes a timer from the list.
O(1) since we have prev/next pointers.
```

<a id="sym-279291"></a>

## iree_async_iocp_timer_list_contains

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/timer_list.h, строка 49 · prototype

```
bool iree_async_iocp_timer_list_contains(const iree_async_iocp_timer_list_t * list,const iree_async_timer_operation_t * timer)
```

Комментарий исходника

```
Returns true if the timer is in the list.
```

<a id="sym-279292"></a>

## iree_async_iocp_timer_list_pop_expired

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/timer_list.h, строка 55 · prototype

```
iree_async_timer_operation_t * iree_async_iocp_timer_list_pop_expired(iree_async_iocp_timer_list_t * list,iree_time_t now)
```

Комментарий исходника

```
Removes and returns the earliest expired timer (deadline <= now), or NULL.
Call repeatedly to drain all expired timers.
```

<a id="sym-279293"></a>

## iree_async_iocp_timer_list_next_deadline_ns

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/timer_list.h, строка 60 · prototype

```
iree_time_t iree_async_iocp_timer_list_next_deadline_ns(const iree_async_iocp_timer_list_t * list)
```

Комментарий исходника

```
Returns the deadline of the earliest timer, or IREE_TIME_INFINITE_FUTURE
if the list is empty.
```

<a id="sym-279294"></a>

## iree_async_iocp_timer_list_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/iocp/timer_list.h, строка 64 · function

```
bool iree_async_iocp_timer_list_is_empty(const iree_async_iocp_timer_list_t * list)
```

Результат определяет оператор == для левого операнда list->head и правого операнда NULL.

AST · строки 64–67

```
66 Возвращает list->head == NULL
```

<a id="sym-279295"></a>

## iree_async_linux_signal_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/linux/signal.h, строка 52 · function

```
void iree_async_linux_signal_state_initialize(iree_async_linux_signal_state_t * state)
```

AST · строки 52–58

```
54 Записывает в state->signal_fd значение -1
55 Вызывает sigemptyset(&state->active_mask)
56 Вызывает sigemptyset(&state->saved_sigmask)
57 Записывает в state->sigmask_saved значение false
```

<a id="sym-279296"></a>

## iree_async_linux_signal_add_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/linux/signal.h, строка 69 · prototype

```
iree_status_t iree_async_linux_signal_add_signal(iree_async_linux_signal_state_t * state,iree_async_signal_t signal,int * out_signal_fd)
```

Комментарий исходника

```
Adds |signal| to the set of handled signals.

Blocks |signal| via pthread_sigmask and updates the signalfd to monitor it.
On the first call, creates the signalfd and saves the original signal mask.

Returns the signalfd file descriptor (for registration with poll). The fd
remains the same across all add_signal calls.

Thread safety: Call from main thread, serialized with poll.
```

<a id="sym-279297"></a>

## iree_async_linux_signal_remove_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/linux/signal.h, строка 80 · prototype

```
void iree_async_linux_signal_remove_signal(iree_async_linux_signal_state_t * state,iree_async_signal_t signal)
```

Комментарий исходника

```
Removes |signal| from the set of handled signals.

Unblocks |signal| via pthread_sigmask and updates the signalfd to stop
monitoring it. When the last signal is removed, closes the signalfd and
restores the original signal mask.

Thread safety: Call from main thread, serialized with poll.
```

<a id="sym-279298"></a>

## iree_async_linux_signal_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/linux/signal.h, строка 89 · prototype

```
void iree_async_linux_signal_deinitialize(iree_async_linux_signal_state_t * state)
```

Комментарий исходника

```
Deinitializes all signal handling unconditionally.

Closes the signalfd and restores the original signal mask. Use this during
proactor destruction to clean up any remaining signal state.

Thread safety: Call from main thread after poll loop exits.
```

<a id="sym-279299"></a>

## iree_async_linux_signal_read_signalfd

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/linux/signal.h, строка 102 · prototype

```
iree_status_t iree_async_linux_signal_read_signalfd(iree_async_linux_signal_state_t * state,iree_async_signal_dispatch_callback_t callback)
```

Комментарий исходника

```
Reads all pending signals from the signalfd and dispatches them.

Drains the signalfd completely (reads until EAGAIN) to prevent signals from
lagging. Invokes |callback| for each signal received, in the order they
were delivered.

Call this when the signalfd becomes readable (e.g., from an event source
callback or epoll event handler).

Thread safety: Call from polling thread (serialized with other poll work).
```

<a id="sym-279300"></a>

## iree_async_proactor_create_posix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/api.h, строка 30 · prototype

```
iree_status_t iree_async_proactor_create_posix(iree_async_proactor_options_t options,iree_allocator_t allocator,iree_async_proactor_t ** out_proactor)
```

Комментарий исходника

```
Creates a POSIX-based proactor implementation.

Uses the best available event notification backend for the platform:
- Linux: epoll (falls back to poll if epoll unavailable)
- macOS/BSD: kqueue (falls back to poll if kqueue unavailable)
- Other POSIX: poll

Returns IREE_STATUS_UNAVAILABLE if no POSIX event backend is available on
this system (should not happen on any standard POSIX platform).
```

<a id="sym-279301"></a>

## iree_posix_socket

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/compat.h, строка 58 · function

```
int iree_posix_socket(int domain,int type,int protocol)
```

AST · строки 58–84

```
59 Ветка препроцессора — #if defined(IREE_PLATFORM_LINUX)
60   Возвращает socket(domain, type | SOCK_NONBLOCK | SOCK_CLOEXEC, protocol)
61   Ветка препроцессора — #else
62     Объявляет — int fd = socket(domain, type, protocol);
63     Если (fd < 0)
63       Возвращает fd
66     Объявляет — int flags = fcntl(fd, F_GETFL, 0);
67     Если (flags < 0 || fcntl(fd, F_SETFL, flags | O_NONBLOCK) < 0)
68       Объявляет — int saved_errno = errno;
69       Вызывает close(fd)
70       Записывает в errno значение saved_errno
71       Возвращает -1
75     Если (fcntl(fd, F_SETFD, FD_CLOEXEC) < 0)
76       Объявляет — int saved_errno = errno;
77       Вызывает close(fd)
78       Записывает в errno значение saved_errno
79       Возвращает -1
82     Возвращает fd
```

<a id="sym-279302"></a>

## iree_posix_accept

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/compat.h, строка 93 · function

```
int iree_posix_accept(int sockfd,struct sockaddr * addr,socklen_t * addrlen)
```

AST · строки 93–120

```
95 Ветка препроцессора — #if defined(IREE_PLATFORM_LINUX)
96   Возвращает accept4(sockfd, addr, addrlen, SOCK_NONBLOCK | SOCK_CLOEXEC)
97   Ветка препроцессора — #else
98     Объявляет — int fd = accept(sockfd, addr, addrlen);
99     Если (fd < 0)
99       Возвращает fd
102     Объявляет — int flags = fcntl(fd, F_GETFL, 0);
103     Если (flags < 0 || fcntl(fd, F_SETFL, flags | O_NONBLOCK) < 0)
104       Объявляет — int saved_errno = errno;
105       Вызывает close(fd)
106       Записывает в errno значение saved_errno
107       Возвращает -1
111     Если (fcntl(fd, F_SETFD, FD_CLOEXEC) < 0)
112       Объявляет — int saved_errno = errno;
113       Вызывает close(fd)
114       Записывает в errno значение saved_errno
115       Возвращает -1
118     Возвращает fd
```

<a id="sym-279303"></a>

## iree_async_posix_event_set_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/event_set.h, строка 54 · function

```
void iree_async_posix_event_set_free(iree_async_posix_event_set_t * event_set)
```

AST · строки 54–57

```
56 Если (event_set)
56   Вызывает event_set->vtable->free(event_set)
```

<a id="sym-279304"></a>

## iree_async_posix_event_set_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/event_set.h, строка 61 · function

```
iree_status_t iree_async_posix_event_set_add(iree_async_posix_event_set_t * event_set,int fd,short events)
```

Возвращает результат event_set->vtable->add с аргументами event_set, fd, events. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает event_set->vtable->add(event_set, fd, events)
```

<a id="sym-279305"></a>

## iree_async_posix_event_set_modify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/event_set.h, строка 68 · function

```
iree_status_t iree_async_posix_event_set_modify(iree_async_posix_event_set_t * event_set,int fd,short events)
```

Возвращает результат event_set->vtable->modify с аргументами event_set, fd, events. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает event_set->vtable->modify(event_set, fd, events)
```

<a id="sym-279306"></a>

## iree_async_posix_event_set_remove

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/event_set.h, строка 75 · function

```
iree_status_t iree_async_posix_event_set_remove(iree_async_posix_event_set_t * event_set,int fd)
```

Возвращает результат event_set->vtable->remove с аргументами event_set, fd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает event_set->vtable->remove(event_set, fd)
```

<a id="sym-279307"></a>

## iree_async_posix_event_set_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/event_set.h, строка 94 · function

```
iree_status_t iree_async_posix_event_set_wait(iree_async_posix_event_set_t * event_set,int timeout_ms,iree_host_size_t * out_ready_count,bool * out_timed_out)
```

Возвращает результат event_set->vtable->wait с аргументами event_set, timeout_ms, out_ready_count, out_timed_out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–99

```
97 Возвращает event_set->vtable->wait(event_set, timeout_ms, out_ready_count, out_timed_out)
```

<a id="sym-279308"></a>

## iree_async_posix_event_set_reset_ready_iteration

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/event_set.h, строка 103 · function

```
void iree_async_posix_event_set_reset_ready_iteration(iree_async_posix_event_set_t * event_set)
```

Передаёт управление event_set->vtable->reset_ready_iteration с аргументами event_set. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает event_set->vtable->reset_ready_iteration(event_set)
```

<a id="sym-279309"></a>

## iree_async_posix_event_set_next_ready

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/event_set.h, строка 112 · function

```
bool iree_async_posix_event_set_next_ready(iree_async_posix_event_set_t * event_set,int * out_fd,short * out_revents)
```

Возвращает результат event_set->vtable->next_ready с аргументами event_set, out_fd, out_revents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает event_set->vtable->next_ready(event_set, out_fd, out_revents)
```

<a id="sym-279310"></a>

## iree_async_posix_event_set_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/event_set.h, строка 133 · prototype

```
iree_status_t iree_async_posix_event_set_allocate(iree_async_posix_event_backend_t backend,iree_allocator_t allocator,iree_async_posix_event_set_t ** out_event_set)
```

Комментарий исходника

```
Allocates an event set using the specified |backend|.
Returns IREE_STATUS_UNAVAILABLE if |backend| is not supported on this
platform (e.g., EPOLL on macOS returns UNAVAILABLE).
```

<a id="sym-279311"></a>

## iree_async_posix_event_set_allocate_poll

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/event_set.h, строка 138 · prototype

```
iree_status_t iree_async_posix_event_set_allocate_poll(iree_allocator_t allocator,iree_async_posix_event_set_t ** out_event_set)
```

Комментарий исходника

```
Allocates an event set using poll(). Available on all POSIX platforms.
```

<a id="sym-279312"></a>

## iree_async_posix_event_set_allocate_epoll

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/event_set.h, строка 143 · prototype

```
iree_status_t iree_async_posix_event_set_allocate_epoll(iree_allocator_t allocator,iree_async_posix_event_set_t ** out_event_set)
```

Комментарий исходника

```
Allocates an event set using Linux epoll for O(1) event notification.
```

<a id="sym-279313"></a>

## iree_async_posix_event_set_allocate_kqueue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/event_set.h, строка 149 · prototype

```
iree_status_t iree_async_posix_event_set_allocate_kqueue(iree_allocator_t allocator,iree_async_posix_event_set_t ** out_event_set)
```

Комментарий исходника

```
Allocates an event set using BSD/macOS kqueue for O(1) event notification.
```

<a id="sym-279314"></a>

## iree_async_posix_fd_map_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fd_map.h, строка 88 · prototype

```
iree_status_t iree_async_posix_fd_map_initialize(iree_host_size_t initial_capacity,iree_allocator_t allocator,iree_async_posix_fd_map_t * out_map)
```

Комментарий исходника

```
Initializes an empty fd map with the given initial capacity.
|initial_capacity| is rounded up to the next power of 2.
Pass 0 for a reasonable default (16).
```

<a id="sym-279315"></a>

## iree_async_posix_fd_map_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fd_map.h, строка 93 · prototype

```
void iree_async_posix_fd_map_deinitialize(iree_async_posix_fd_map_t * map)
```

Комментарий исходника

```
Deinitializes the fd map and frees bucket storage.
```

<a id="sym-279316"></a>

## iree_async_posix_fd_map_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fd_map.h, строка 96 · function

```
bool iree_async_posix_fd_map_is_empty(const iree_async_posix_fd_map_t * map)
```

Результат определяет оператор == для левого операнда map->entry_count и правого операнда 0.

AST · строки 96–99

```
98 Возвращает map->entry_count == 0
```

<a id="sym-279317"></a>

## iree_async_posix_fd_map_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fd_map.h, строка 102 · function

```
iree_host_size_t iree_async_posix_fd_map_size(const iree_async_posix_fd_map_t * map)
```

AST · строки 102–105

```
104 Возвращает map->entry_count
```

<a id="sym-279318"></a>

## iree_async_posix_fd_map_insert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fd_map.h, строка 111 · prototype

```
iree_status_t iree_async_posix_fd_map_insert(iree_async_posix_fd_map_t * map,int fd,iree_async_posix_fd_handler_type_t handler_type,void * handler)
```

Комментарий исходника

```
Inserts an fd → handler mapping.
Returns ALREADY_EXISTS if the fd is already in the map (except for OPERATION
handlers, which support chaining - see insert_or_chain).
May resize the table if load factor exceeds threshold.
```

<a id="sym-279319"></a>

## iree_async_posix_fd_map_insert_or_chain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fd_map.h, строка 130 · prototype

```
iree_status_t iree_async_posix_fd_map_insert_or_chain(iree_async_posix_fd_map_t * map,int fd,iree_async_posix_fd_handler_type_t handler_type,void * handler,bool * out_was_chained)
```

Комментарий исходника

```
Inserts an OPERATION handler, chaining if the fd already has operations.

For OPERATION handlers, multiple operations can be pending on the same fd
(e.g., concurrent sends, or send + recv). When an fd already has an OPERATION
entry, this function chains the new operation onto the existing chain using
the operation's `next` pointer (FIFO order - new operations go to tail).

For non-OPERATION handlers, this is equivalent to fd_map_insert (returns
ALREADY_EXISTS if fd already present).

|out_was_chained| is set to true if the operation was chained onto an
existing entry. The caller uses this to determine whether to modify the
event_set events mask (first operation: add, chained: modify if needed).

May resize the table if load factor exceeds threshold.
```

<a id="sym-279320"></a>

## iree_async_posix_fd_map_lookup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fd_map.h, строка 138 · prototype

```
bool iree_async_posix_fd_map_lookup(const iree_async_posix_fd_map_t * map,int fd,iree_async_posix_fd_handler_type_t * out_handler_type,void ** out_handler)
```

Комментарий исходника

```
Looks up a handler by fd.
Returns true if found, writing the handler type and pointer to the output
parameters. Returns false if the fd is not in the map.
```

<a id="sym-279321"></a>

## iree_async_posix_fd_map_remove

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fd_map.h, строка 149 · prototype

```
void * iree_async_posix_fd_map_remove(iree_async_posix_fd_map_t * map,int fd)
```

Комментарий исходника

```
Removes an fd from the map and returns the associated handler.
Returns NULL if the fd was not in the map. The caller is expected to already
know the handler type from a prior lookup or from context.

WARNING: For OPERATION handlers that may have chained operations, use
iree_async_posix_fd_map_remove_operation instead to properly remove a
specific operation from the chain.
```

<a id="sym-279322"></a>

## iree_async_posix_fd_map_remove_operation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fd_map.h, строка 165 · prototype

```
bool iree_async_posix_fd_map_remove_operation(iree_async_posix_fd_map_t * map,int fd,iree_async_operation_t * operation)
```

Комментарий исходника

```
Removes a specific operation from an fd's operation chain.

This handles the case where multiple operations are chained on the same fd.
The operation is unlinked from the chain:
- If it's the only operation, the fd is removed from the map entirely
- If it's the head, the next operation becomes the new head
- If it's in the middle or tail, it's simply unlinked

Returns true if the chain is now empty (fd was removed from map).
Returns false if other operations remain on this fd.
Returns true with no-op if the fd was not in the map.

|operation| must be in the chain for the given fd; behavior is undefined
if the operation is not found in the chain.
```

<a id="sym-279323"></a>

## iree_async_posix_fd_map_clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fd_map.h, строка 169 · prototype

```
void iree_async_posix_fd_map_clear(iree_async_posix_fd_map_t * map)
```

Комментарий исходника

```
Clears all entries from the map without deallocating bucket storage.
```

<a id="sym-279324"></a>

## iree_async_proactor_posix_handle_fence_import

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fence.h, строка 60 · prototype

```
void iree_async_proactor_posix_handle_fence_import(iree_async_proactor_posix_t * proactor,iree_async_posix_fence_import_tracker_t * tracker,short revents)
```

Комментарий исходника

```
Handles fence import completion when the fd becomes readable.
Called from poll dispatch when FENCE_IMPORT fd fires.
- On POLLIN: signals semaphore
- On POLLERR/POLLHUP: fails semaphore
- Always: removes from fd_map/event_set, closes fd, releases semaphore, frees
tracker
```

<a id="sym-279325"></a>

## iree_async_posix_fence_export_callback

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fence.h, строка 83 · prototype

```
void iree_async_posix_fence_export_callback(void * user_data,iree_async_semaphore_timepoint_t * timepoint,iree_status_t status)
```

Комментарий исходника

```
Timepoint callback for export fence.
Fires when the semaphore reaches the target value. On success, writes to the
eventfd to make it readable. On failure, leaves the fd unreadable.
Always releases the semaphore and frees the tracker.
Never closes the eventfd (caller owns it).
```

<a id="sym-279326"></a>

## iree_async_proactor_posix_import_fence

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fence.h, строка 94 · prototype

```
iree_status_t iree_async_proactor_posix_import_fence(iree_async_proactor_t * base_proactor,iree_async_primitive_t fence,iree_async_semaphore_t * semaphore,uint64_t signal_value)
```

Комментарий исходника

```
Import fence vtable implementation.
Thread-safe: defers fd_map/event_set registration to the poll thread via the
pending_fence_imports MPSC queue. The caller may invoke this from any thread.
```

<a id="sym-279327"></a>

## iree_async_proactor_posix_drain_pending_fence_imports

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fence.h, строка 100 · prototype

```
void iree_async_proactor_posix_drain_pending_fence_imports(iree_async_proactor_posix_t * proactor)
```

Комментарий исходника

```
Drains the pending_fence_imports MPSC queue, registering deferred fence
imports in fd_map and event_set. Must be called from the poll thread.
```

<a id="sym-279328"></a>

## iree_async_proactor_posix_export_fence

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/fence.h, строка 106 · prototype

```
iree_status_t iree_async_proactor_posix_export_fence(iree_async_proactor_t * base_proactor,iree_async_semaphore_t * semaphore,uint64_t wait_value,iree_async_primitive_t * out_fence)
```

Комментарий исходника

```
Export fence vtable implementation.
Bridges semaphore timepoint → external fd. Returns a caller-owned fd that
becomes readable when the semaphore reaches the target value.
```

<a id="sym-279329"></a>

## iree_async_posix_poll_set_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/poll_set.h, строка 35 · prototype

```
iree_status_t iree_async_posix_poll_set_initialize(iree_allocator_t allocator,iree_async_posix_poll_set_t * out_poll_set)
```

Комментарий исходника

```
Initializes an empty poll set.
```

<a id="sym-279330"></a>

## iree_async_posix_poll_set_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/poll_set.h, строка 39 · prototype

```
void iree_async_posix_poll_set_deinitialize(iree_async_posix_poll_set_t * poll_set)
```

Комментарий исходника

```
Deinitializes the poll set and frees storage.
```

<a id="sym-279331"></a>

## iree_async_posix_poll_set_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/poll_set.h, строка 43 · function

```
bool iree_async_posix_poll_set_is_empty(const iree_async_posix_poll_set_t * poll_set)
```

Результат определяет оператор == для левого операнда poll_set->count и правого операнда 0.

AST · строки 43–46

```
45 Возвращает poll_set->count == 0
```

<a id="sym-279332"></a>

## iree_async_posix_poll_set_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/poll_set.h, строка 49 · function

```
iree_host_size_t iree_async_posix_poll_set_size(const iree_async_posix_poll_set_t * poll_set)
```

AST · строки 49–52

```
51 Возвращает poll_set->count
```

<a id="sym-279333"></a>

## iree_async_posix_poll_set_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/poll_set.h, строка 57 · prototype

```
iree_status_t iree_async_posix_poll_set_add(iree_async_posix_poll_set_t * poll_set,int fd,short events,iree_host_size_t * out_index)
```

Комментарий исходника

```
Adds an fd to the poll set with the given events (POLLIN, POLLOUT, etc).
Returns the index where the fd was added (for use with remove_at).
Note: The same fd can be added multiple times (for different operations).
```

<a id="sym-279334"></a>

## iree_async_posix_poll_set_remove_at

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/poll_set.h, строка 65 · prototype

```
int iree_async_posix_poll_set_remove_at(iree_async_posix_poll_set_t * poll_set,iree_host_size_t index)
```

Комментарий исходника

```
Removes the fd at the given index using swap-remove.
The last element is moved to fill the gap, so indices of other fds may
change. Callers tracking indices must update them accordingly.
Returns the fd that was removed (for verification).
```

<a id="sym-279335"></a>

## iree_async_posix_poll_set_find

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/poll_set.h, строка 70 · prototype

```
iree_host_size_t iree_async_posix_poll_set_find(const iree_async_posix_poll_set_t * poll_set,int fd)
```

Комментарий исходника

```
Finds the first occurrence of |fd| in the poll set.
Returns the index, or IREE_HOST_SIZE_MAX if not found.
```

<a id="sym-279336"></a>

## iree_async_posix_poll_set_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/poll_set.h, строка 81 · prototype

```
iree_status_t iree_async_posix_poll_set_wait(iree_async_posix_poll_set_t * poll_set,int timeout_ms,iree_host_size_t * out_ready_count)
```

Комментарий исходника

```
Waits for events on the poll set.
|timeout_ms|: -1 for infinite, 0 for non-blocking, >0 for milliseconds.
|out_ready_count|: Receives the number of fds with events (may be NULL).

Returns:
IREE_STATUS_OK: poll() returned successfully.
IREE_STATUS_DEADLINE_EXCEEDED: Timeout with no events.
Other status: poll() error.
```

<a id="sym-279337"></a>

## iree_async_posix_poll_set_is_ready

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/poll_set.h, строка 87 · function

```
bool iree_async_posix_poll_set_is_ready(const iree_async_posix_poll_set_t * poll_set,iree_host_size_t index,short * out_revents)
```

AST · строки 87–94

```
90 Если (index >= poll_set->count)
90   Возвращает false
91 Объявляет — short revents = poll_set->fds[index].revents;
92 Если (out_revents)
92   Записывает в *out_revents значение revents
93 Возвращает revents != 0
```

<a id="sym-279338"></a>

## iree_async_posix_poll_set_fd_at

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/poll_set.h, строка 97 · function

```
int iree_async_posix_poll_set_fd_at(const iree_async_posix_poll_set_t * poll_set,iree_host_size_t index)
```

AST · строки 97–100

```
99 Возвращает poll_set->fds[index].fd
```

<a id="sym-279339"></a>

## iree_async_posix_poll_set_clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/poll_set.h, строка 103 · prototype

```
void iree_async_posix_poll_set_clear(iree_async_posix_poll_set_t * poll_set)
```

Комментарий исходника

```
Clears all fds from the poll set without deallocating storage.
```

<a id="sym-279340"></a>

## iree_async_proactor_posix_cast

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/proactor.h, строка 179 · function

```
iree_async_proactor_posix_t * iree_async_proactor_posix_cast(iree_async_proactor_t * proactor)
```

AST · строки 179–182

```
181 Возвращает (iree_async_proactor_posix_t*)proactor
```

<a id="sym-279341"></a>

## iree_async_proactor_posix_wake_poll_thread

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/proactor.h, строка 185 · prototype

```
void iree_async_proactor_posix_wake_poll_thread(iree_async_proactor_posix_t * proactor)
```

Комментарий исходника

```
Wakes the poll thread (thread-safe, async-signal-safe).
```

<a id="sym-279342"></a>

## iree_async_proactor_create_posix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/proactor.h, строка 190 · prototype

```
iree_status_t iree_async_proactor_create_posix(iree_async_proactor_options_t options,iree_allocator_t allocator,iree_async_proactor_t ** out_proactor)
```

Комментарий исходника

```
Creates a threaded proactor using poll() + worker pool for I/O.
Uses the platform-default event backend (poll on most systems).
```

<a id="sym-279343"></a>

## iree_async_proactor_create_posix_with_backend

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/proactor.h, строка 197 · prototype

```
iree_status_t iree_async_proactor_create_posix_with_backend(iree_async_proactor_options_t options,iree_async_posix_event_backend_t event_backend,iree_allocator_t allocator,iree_async_proactor_t ** out_proactor)
```

Комментарий исходника

```
Creates a threaded proactor with a specific event notification backend.
Use this for testing different event backends or to force a specific backend
when the default is not suitable.
```

<a id="sym-279344"></a>

## iree_async_proactor_posix_register_relay

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/relay.h, строка 38 · prototype

```
iree_status_t iree_async_proactor_posix_register_relay(iree_async_proactor_posix_t * proactor,iree_async_relay_source_t source,iree_async_relay_sink_t sink,iree_async_relay_flags_t flags,iree_async_relay_error_callback_t error_callback,iree_async_relay_t ** out_relay)
```

Комментарий исходника

```
Registers a relay with the POSIX proactor. Implements the vtable entry.
For primitive sources: registers in fd_map as RELAY handler and adds the
source fd to the event_set.
For notification sources: links into the source notification's relay_list
and activates the notification fd if this is the first consumer.
```

<a id="sym-279345"></a>

## iree_async_proactor_posix_unregister_relay

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/relay.h, строка 48 · prototype

```
void iree_async_proactor_posix_unregister_relay(iree_async_proactor_posix_t * proactor,iree_async_relay_t * relay)
```

Комментарий исходника

```
Unregisters a relay. Implements the vtable entry.
Synchronous cleanup: removes from fd_map and event_set (primitive sources),
or removes from notification relay_list (notification sources), closes owned
fds, releases retained notifications, unlinks from relay list, and frees.
```

<a id="sym-279346"></a>

## iree_async_proactor_posix_dispatch_relay

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/relay.h, строка 54 · prototype

```
void iree_async_proactor_posix_dispatch_relay(iree_async_proactor_posix_t * proactor,iree_async_relay_t * relay,short revents)
```

Комментарий исходника

```
Dispatches a relay whose primitive source fd became ready.
Checks ERROR_SENSITIVE flags, fires sink, drains source for persistent
relays, and handles one-shot cleanup.
```

<a id="sym-279347"></a>

## iree_async_proactor_posix_dispatch_notification_relays

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/relay.h, строка 62 · prototype

```
void iree_async_proactor_posix_dispatch_notification_relays(iree_async_proactor_posix_t * proactor,iree_async_notification_t * notification)
```

Комментарий исходника

```
Dispatches notification-source relays for a notification whose fd fired.
Walks the notification's relay_list, checking each relay's wait_epoch against
the current epoch. Fires sinks for relays whose epoch has advanced.
Handles one-shot cleanup and persistent re-arming (epoch update).
```

<a id="sym-279348"></a>

## iree_async_proactor_posix_destroy_all_relays

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/relay.h, строка 68 · prototype

```
void iree_async_proactor_posix_destroy_all_relays(iree_async_proactor_posix_t * proactor)
```

Комментарий исходника

```
Destroys all relays during proactor cleanup. Releases all resources without
firing sinks.
```

<a id="sym-279349"></a>

## iree_async_selfpipe_signal_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/signal.h, строка 68 · function

```
void iree_async_selfpipe_signal_state_initialize(iree_async_selfpipe_signal_state_t * state)
```

AST · строки 68–77

```
70 Записывает в state->pipe_read_fd значение -1
71 Записывает в state->pipe_write_fd значение -1
72 Вызывает sigemptyset(&state->active_mask)
73 Вызывает sigemptyset(&state->saved_sigmask)
74 Записывает в state->sigmask_saved значение false
75 Вызывает memset(state->saved_actions, 0, sizeof(state->saved_actions))
76 Вызывает memset(state->action_saved, 0, sizeof(state->action_saved))
```

<a id="sym-279350"></a>

## iree_async_selfpipe_signal_add_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/signal.h, строка 90 · prototype

```
iree_status_t iree_async_selfpipe_signal_add_signal(iree_async_selfpipe_signal_state_t * state,iree_async_signal_t signal,int * out_fd)
```

Комментарий исходника

```
Adds |signal| to the set of handled signals.

On the first call, creates the pipe and stores the original signal mask.
Installs a sigaction handler that writes the signal number to the pipe, then
unblocks the signal so the handler can fire (signals may have been blocked by
an earlier call to iree_async_signal_block_default()).

Returns the pipe read fd (for registration with poll). The fd remains the
same across all add_signal calls.

Thread safety: Call from main thread, serialized with poll.
```

<a id="sym-279351"></a>

## iree_async_selfpipe_signal_remove_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/signal.h, строка 100 · prototype

```
void iree_async_selfpipe_signal_remove_signal(iree_async_selfpipe_signal_state_t * state,iree_async_signal_t signal)
```

Комментарий исходника

```
Removes |signal| from the set of handled signals.

Blocks |signal| and restores the original sigaction handler. When the last
signal is removed, closes the pipe and restores the original signal mask.

Thread safety: Call from main thread, serialized with poll.
```

<a id="sym-279352"></a>

## iree_async_selfpipe_signal_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/signal.h, строка 110 · prototype

```
void iree_async_selfpipe_signal_deinitialize(iree_async_selfpipe_signal_state_t * state)
```

Комментарий исходника

```
Deinitializes all signal handling unconditionally.

Restores all original sigaction handlers, closes the pipe, and restores the
original signal mask. Use during proactor destruction to clean up any
remaining signal state.

Thread safety: Call from main thread after poll loop exits.
```

<a id="sym-279353"></a>

## iree_async_selfpipe_signal_read_pipe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/signal.h, строка 123 · prototype

```
iree_status_t iree_async_selfpipe_signal_read_pipe(iree_async_selfpipe_signal_state_t * state,iree_async_signal_dispatch_callback_t callback)
```

Комментарий исходника

```
Reads all pending signals from the pipe and dispatches them.

Drains the pipe completely (reads until EAGAIN) to prevent signals from
lagging. Invokes |callback| for each signal received, in the order they
were written.

Call this when the pipe read fd becomes readable (e.g., from an event source
callback).

Thread safety: Call from polling thread (serialized with other poll work).
```

<a id="sym-279354"></a>

## iree_async_posix_socket_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/socket.h, строка 28 · prototype

```
iree_status_t iree_async_posix_socket_create(iree_async_proactor_posix_t * proactor,iree_async_socket_type_t type,iree_async_socket_options_t options,iree_async_socket_t ** out_socket)
```

Комментарий исходника

```
Creates a new socket bound to the POSIX proactor.
Allocates the socket struct, creates the underlying platform socket,
applies options via setsockopt, and sets up the initial state.
```

<a id="sym-279355"></a>

## iree_async_posix_socket_import

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/socket.h, строка 37 · prototype

```
iree_status_t iree_async_posix_socket_import(iree_async_proactor_posix_t * proactor,iree_async_primitive_t primitive,iree_async_socket_type_t type,iree_async_socket_flags_t flags,iree_async_socket_t ** out_socket)
```

Комментарий исходника

```
Imports an existing platform socket handle as a proactor-managed socket.
The proactor takes ownership of the handle (will close it on destroy).
Socket options are not applied - caller is responsible for pre-configuration.
The |flags| parameter declares runtime behavior (e.g., ZERO_COPY for sockets
where the caller already set SO_ZEROCOPY).
```

<a id="sym-279356"></a>

## iree_async_posix_socket_create_accepted

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/socket.h, строка 47 · prototype

```
iree_status_t iree_async_posix_socket_create_accepted(iree_async_proactor_posix_t * proactor,int accepted_fd,iree_async_socket_type_t type,iree_async_socket_t ** out_socket)
```

Комментарий исходника

```
Allocates and initializes a socket struct for an accepted connection.
The socket is set to CONNECTED state with the given |type| (inherited from
the listening socket). On success, the socket takes ownership of
|accepted_fd|. On failure, |accepted_fd| is NOT closed — the caller is
responsible for cleanup.
```

<a id="sym-279357"></a>

## iree_async_posix_socket_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/socket.h, строка 53 · prototype

```
void iree_async_posix_socket_destroy(iree_async_proactor_posix_t * proactor,iree_async_socket_t * socket)
```

Комментарий исходника

```
Destroys a socket created or imported by this proactor.
Closes the underlying platform handle and frees the socket struct.
```

<a id="sym-279358"></a>

## iree_async_posix_timer_list_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/timer_list.h, строка 31 · function

```
void iree_async_posix_timer_list_initialize(iree_async_posix_timer_list_t * list)
```

AST · строки 31–35

```
33 Записывает в list->head значение NULL
34 Записывает в list->tail значение NULL
```

<a id="sym-279359"></a>

## iree_async_posix_timer_list_insert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/timer_list.h, строка 40 · prototype

```
void iree_async_posix_timer_list_insert(iree_async_posix_timer_list_t * list,iree_async_timer_operation_t * timer)
```

Комментарий исходника

```
Inserts a timer into the list, maintaining deadline order.
O(1) when the deadline is >= the current tail (monotonic fast path),
O(n) otherwise.
```

<a id="sym-279360"></a>

## iree_async_posix_timer_list_remove

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/timer_list.h, строка 45 · prototype

```
void iree_async_posix_timer_list_remove(iree_async_posix_timer_list_t * list,iree_async_timer_operation_t * timer)
```

Комментарий исходника

```
Removes a timer from the list.
O(1) since we have prev/next pointers.
```

<a id="sym-279361"></a>

## iree_async_posix_timer_list_contains

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/timer_list.h, строка 49 · prototype

```
bool iree_async_posix_timer_list_contains(const iree_async_posix_timer_list_t * list,const iree_async_timer_operation_t * timer)
```

Комментарий исходника

```
Returns true if the timer is in the list.
```

<a id="sym-279362"></a>

## iree_async_posix_timer_list_pop_expired

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/timer_list.h, строка 55 · prototype

```
iree_async_timer_operation_t * iree_async_posix_timer_list_pop_expired(iree_async_posix_timer_list_t * list,iree_time_t now)
```

Комментарий исходника

```
Removes and returns the earliest expired timer (deadline <= now), or NULL.
Call repeatedly to drain all expired timers.
```

<a id="sym-279363"></a>

## iree_async_posix_timer_list_next_deadline_ns

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/timer_list.h, строка 60 · prototype

```
iree_time_t iree_async_posix_timer_list_next_deadline_ns(const iree_async_posix_timer_list_t * list)
```

Комментарий исходника

```
Returns the deadline of the earliest timer, or IREE_TIME_INFINITE_FUTURE
if the list is empty.
```

<a id="sym-279364"></a>

## iree_async_posix_timer_list_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/timer_list.h, строка 64 · function

```
bool iree_async_posix_timer_list_is_empty(const iree_async_posix_timer_list_t * list)
```

Результат определяет оператор == для левого операнда list->head и правого операнда NULL.

AST · строки 64–67

```
66 Возвращает list->head == NULL
```

<a id="sym-279365"></a>

## iree_async_posix_wake_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/wake.h, строка 33 · prototype

```
iree_status_t iree_async_posix_wake_initialize(iree_async_posix_wake_t * out_wake)
```

Комментарий исходника

```
Initializes the wake mechanism.
On Linux, tries eventfd first; falls back to pipe on failure or other
platforms.
```

<a id="sym-279366"></a>

## iree_async_posix_wake_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/wake.h, строка 37 · prototype

```
void iree_async_posix_wake_deinitialize(iree_async_posix_wake_t * wake)
```

Комментарий исходника

```
Deinitializes the wake mechanism and closes fds.
```

<a id="sym-279367"></a>

## iree_async_posix_wake_fd

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/wake.h, строка 40 · function

```
int iree_async_posix_wake_fd(const iree_async_posix_wake_t * wake)
```

AST · строки 40–43

```
42 Возвращает wake->read_fd
```

<a id="sym-279368"></a>

## iree_async_posix_wake_trigger

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/wake.h, строка 48 · prototype

```
void iree_async_posix_wake_trigger(iree_async_posix_wake_t * wake)
```

Комментарий исходника

```
Triggers a wake (thread-safe, async-signal-safe).
Writes to the wake fd, causing poll() to return if blocked.
Multiple concurrent triggers coalesce into a single wake.
```

<a id="sym-279369"></a>

## iree_async_posix_wake_drain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/wake.h, строка 52 · prototype

```
void iree_async_posix_wake_drain(iree_async_posix_wake_t * wake)
```

Комментарий исходника

```
Drains pending wake signals (call after poll() returns).
Reads and discards data from the wake fd to reset for next poll.
```

<a id="sym-279370"></a>

## iree_async_posix_worker_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/worker.h, строка 90 · prototype

```
iree_status_t iree_async_posix_worker_initialize(struct iree_async_proactor_posix_t * proactor,iree_host_size_t worker_index,iree_allocator_t allocator,iree_async_posix_worker_t * out_worker)
```

Комментарий исходника

```
Initializes a worker and starts its thread.
|out_worker| must point to caller-allocated storage (typically in the
proactor's trailing data array).
On failure, caller should still call deinitialize for cleanup.
```

<a id="sym-279371"></a>

## iree_async_posix_worker_request_exit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/worker.h, строка 97 · prototype

```
void iree_async_posix_worker_request_exit(iree_async_posix_worker_t * worker)
```

Комментарий исходника

```
Requests that the worker begin exiting.
Non-blocking; worker will exit after completing current work (if any).
May be called from any thread.
```

<a id="sym-279372"></a>

## iree_async_posix_worker_await_exit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/worker.h, строка 102 · prototype

```
void iree_async_posix_worker_await_exit(iree_async_posix_worker_t * worker)
```

Комментарий исходника

```
Blocks until the worker has entered ZOMBIE state.
Must be called before deinitialize.
May be called from any thread (but not from the worker itself).
```

<a id="sym-279373"></a>

## iree_async_posix_worker_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/platform/posix/worker.h, строка 107 · prototype

```
void iree_async_posix_worker_deinitialize(iree_async_posix_worker_t * worker)
```

Комментарий исходника

```
Deinitializes a worker that has exited (ZOMBIE state).
Releases thread handle and cleans up notifications.
The worker must have been requested to exit and awaited first.
```

<a id="sym-279374"></a>

## iree_async_primitive_make

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/primitive.h, строка 117 · function

```
iree_async_primitive_t iree_async_primitive_make(iree_async_primitive_type_t type,iree_async_primitive_value_t value)
```

AST · строки 117–123

```
119 Объявляет — iree_async_primitive_t primitive;
120 Записывает в primitive.type значение type
121 Записывает в primitive.value значение value
122 Возвращает primitive
```

<a id="sym-279375"></a>

## iree_async_primitive_none

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/primitive.h, строка 126 · function

```
iree_async_primitive_t iree_async_primitive_none(void)
```

AST · строки 126–130

```
127 Объявляет — iree_async_primitive_t primitive;
128 Вызывает memset(&primitive, 0, sizeof(primitive))
129 Возвращает primitive
```

<a id="sym-279376"></a>

## iree_async_primitive_is_none

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/primitive.h, строка 133 · function

```
bool iree_async_primitive_is_none(iree_async_primitive_t primitive)
```

Результат определяет оператор == для левого операнда primitive.type и правого операнда IREE_ASYNC_PRIMITIVE_TYPE_NONE.

AST · строки 133–136

```
135 Возвращает primitive.type == IREE_ASYNC_PRIMITIVE_TYPE_NONE
```

<a id="sym-279377"></a>

## iree_async_primitive_from_fd

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/primitive.h, строка 140 · function

```
iree_async_primitive_t iree_async_primitive_from_fd(int fd)
```

AST · строки 140–145

```
141 Объявляет — iree_async_primitive_value_t value;
142 Вызывает memset(&value, 0, sizeof(value))
143 Записывает в value.fd значение fd
144 Возвращает iree_async_primitive_make(IREE_ASYNC_PRIMITIVE_TYPE_FD, value)
```

<a id="sym-279378"></a>

## iree_async_primitive_from_win32_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/primitive.h, строка 150 · function

```
iree_async_primitive_t iree_async_primitive_from_win32_handle(uintptr_t handle)
```

AST · строки 150–157

```
152 Объявляет — iree_async_primitive_value_t value;
153 Вызывает memset(&value, 0, sizeof(value))
154 Записывает в value.win32_handle значение handle
155 Возвращает iree_async_primitive_make(IREE_ASYNC_PRIMITIVE_TYPE_WIN32_HANDLE, value)
```

<a id="sym-279379"></a>

## iree_async_primitive_from_mach_port

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/primitive.h, строка 162 · function

```
iree_async_primitive_t iree_async_primitive_from_mach_port(uint32_t port)
```

AST · строки 162–168

```
164 Объявляет — iree_async_primitive_value_t value;
165 Вызывает memset(&value, 0, sizeof(value))
166 Записывает в value.mach_port значение port
167 Возвращает iree_async_primitive_make(IREE_ASYNC_PRIMITIVE_TYPE_MACH_PORT, value)
```

<a id="sym-279380"></a>

## iree_async_primitive_dup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/primitive.h, строка 188 · prototype

```
iree_status_t iree_async_primitive_dup(iree_async_primitive_t primitive,iree_async_primitive_t * out_primitive)
```

Комментарий исходника

```
Duplicates a primitive handle, producing an independent copy.

The returned handle is a separate OS-level resource that must be closed
independently via iree_async_primitive_close(). This is used to prepare
handles for cross-process transfer (e.g., sending over a Unix domain socket
or passing via DuplicateHandle on Windows).

Platform behavior:
POSIX fd:       dup(fd)
Windows HANDLE: DuplicateHandle(DUPLICATE_SAME_ACCESS)
Mach port:      mach_port_mod_refs(MACH_PORT_RIGHT_SEND, +1)

Returns IREE_STATUS_INVALID_ARGUMENT if the primitive is NONE.
```

<a id="sym-279381"></a>

## iree_async_primitive_close

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/primitive.h, строка 198 · prototype

```
void iree_async_primitive_close(iree_async_primitive_t * primitive)
```

Комментарий исходника

```
Closes a standalone primitive handle.

Use this for handles obtained from iree_async_primitive_dup() that are not
associated with a higher-level object (socket, notification, etc.). For
primitives owned by those objects, let the owning object manage the handle.

Sets the primitive to NONE after closing. No-op if the primitive is NONE.
```

<a id="sym-279382"></a>

## iree_async_poll_has_error

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 97 · function

```
bool iree_async_poll_has_error(iree_async_poll_events_t events)
```

AST · строки 97–100

```
98 Возвращает (events & (IREE_ASYNC_POLL_EVENT_ERR | IREE_ASYNC_POLL_EVENT_HUP)) && !(events & IREE_ASYNC_POLL_EVENT_IN)
```

<a id="sym-279383"></a>

## iree_async_event_source_callback_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 128 · function

```
iree_async_event_source_callback_t iree_async_event_source_callback_null(void)
```

AST · строки 128–131

```
129 Объявляет — iree_async_event_source_callback_t callback = {NULL, NULL};
130 Возвращает callback
```

<a id="sym-279384"></a>

## iree_async_proactor_options_default

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 378 · function

```
iree_async_proactor_options_t iree_async_proactor_options_default(void)
```

AST · строки 378–383

```
380 Объявляет — iree_async_proactor_options_t options = {0};
381 Записывает в options.allowed_capabilities значение IREE_ASYNC_PROACTOR_CAPABILITY_ALL
382 Возвращает options
```

<a id="sym-279385"></a>

## iree_async_signal_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 478 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_async_signal_name(iree_async_signal_t signal)
```

Реализация для этой записи пока не установлена.

<a id="sym-279386"></a>

## iree_async_signal_callback_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 496 · function

```
iree_async_signal_callback_t iree_async_signal_callback_null(void)
```

AST · строки 496–500

```
498 Объявляет — iree_async_signal_callback_t callback = {NULL, NULL};
499 Возвращает callback
```

<a id="sym-279387"></a>

## iree_async_proactor_t::IREE_TRACE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 660 · prototype

```
iree_async_proactor_t::IREE_TRACE(char debug_name[32];)
```

[Одноимённые определения макроса](macros.md#macro-699)

<a id="sym-279388"></a>

## iree_async_proactor_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 668 · prototype

```
IREE_API_EXPORT void iree_async_proactor_initialize(const iree_async_proactor_vtable_t * vtable,iree_string_view_t debug_name,iree_allocator_t allocator,iree_async_proactor_t * out_proactor)
```

Комментарий исходника

```
Initializes the base proactor fields. Called by backend create functions.
```

<a id="sym-279389"></a>

## iree_async_proactor_register_progress

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 684 · prototype

```
IREE_API_EXPORT void iree_async_proactor_register_progress(iree_async_proactor_t * proactor,iree_async_progress_entry_t * entry)
```

Комментарий исходника

```
Registers a progress callback that runs every poll() iteration.

The entry is owned by the caller and must remain valid until unregistered
(either explicitly or via remove_requested). The entry's fn, user_data, and
remove_requested fields must be initialized before calling this function.

Must be called from the poll thread only (from within poll() callbacks or
before the poll loop starts).
```

<a id="sym-279390"></a>

## iree_async_proactor_unregister_progress

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 693 · prototype

```
IREE_API_EXPORT void iree_async_proactor_unregister_progress(iree_async_proactor_t * proactor,iree_async_progress_entry_t * entry)
```

Комментарий исходника

```
Unregisters a progress callback. The entry must have been previously
registered with this proactor. After this call the entry's fn will not be
called again.

Must be called from the poll thread only. Must NOT be called from within
the entry's own fn callback — use remove_requested instead.
```

<a id="sym-279391"></a>

## iree_async_proactor_run_progress

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 706 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_async_proactor_run_progress(iree_async_proactor_t * proactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-279392"></a>

## iree_async_proactor_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 709 · function

```
void iree_async_proactor_retain(iree_async_proactor_t * proactor)
```

Передаёт управление iree_atomic_ref_count_inc с аргументами &proactor->ref_count. Сам вызов записан как отдельная инструкция.

AST · строки 709–711

```
710 Вызывает iree_atomic_ref_count_inc(&proactor->ref_count)
```

<a id="sym-279393"></a>

## iree_async_proactor_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 714 · function

```
void iree_async_proactor_release(iree_async_proactor_t * proactor)
```

AST · строки 714–719

```
716 Если (proactor && iree_atomic_ref_count_dec(&proactor->ref_count) == 1)
717   Вызывает proactor->vtable->destroy(proactor)
```

<a id="sym-279394"></a>

## iree_async_proactor_query_capabilities

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 727 · function

```
iree_async_proactor_capabilities_t iree_async_proactor_query_capabilities(iree_async_proactor_t * proactor)
```

Возвращает результат proactor->vtable->query_capabilities с аргументами proactor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–729

```
728 Возвращает proactor->vtable->query_capabilities(proactor)
```

<a id="sym-279395"></a>

## iree_async_proactor_submit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 769 · function

```
iree_status_t iree_async_proactor_submit(iree_async_proactor_t * proactor,iree_async_operation_list_t operations)
```

Возвращает результат proactor->vtable->submit с аргументами proactor, operations. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает proactor->vtable->submit(proactor, operations)
```

<a id="sym-279396"></a>

## iree_async_proactor_submit_one

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 775 · function

```
iree_status_t iree_async_proactor_submit_one(iree_async_proactor_t * proactor,iree_async_operation_t * operation)
```

AST · строки 775–779

```
777 Объявляет — iree_async_operation_list_t list = {&operation, 1};
778 Возвращает proactor->vtable->submit(proactor, list)
```

<a id="sym-279397"></a>

## iree_async_proactor_poll

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 824 · function

```
iree_status_t iree_async_proactor_poll(iree_async_proactor_t * proactor,iree_timeout_t timeout,iree_host_size_t * out_completed_count)
```

Возвращает результат proactor->vtable->poll с аргументами proactor, timeout, out_completed_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–828

```
827 Возвращает proactor->vtable->poll(proactor, timeout, out_completed_count)
```

<a id="sym-279398"></a>

## iree_async_proactor_wake

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 850 · function

```
void iree_async_proactor_wake(iree_async_proactor_t * proactor)
```

Передаёт управление proactor->vtable->wake с аргументами proactor. Сам вызов записан как отдельная инструкция.

AST · строки 850–852

```
851 Вызывает proactor->vtable->wake(proactor)
```

<a id="sym-279399"></a>

## iree_async_proactor_cancel

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 883 · function

```
iree_status_t iree_async_proactor_cancel(iree_async_proactor_t * proactor,iree_async_operation_t * operation)
```

Возвращает результат proactor->vtable->cancel с аргументами proactor, operation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–886

```
885 Возвращает proactor->vtable->cancel(proactor, operation)
```

<a id="sym-279400"></a>

## iree_async_proactor_register_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 955 · function

```
iree_status_t iree_async_proactor_register_buffer(iree_async_proactor_t * proactor,iree_async_buffer_registration_state_t * state,iree_byte_span_t buffer,iree_async_buffer_access_flags_t access_flags,iree_async_buffer_registration_entry_t ** out_entry)
```

Возвращает результат proactor->vtable->register_buffer с аргументами proactor, state, buffer, access_flags, out_entry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 955–962

```
960 Возвращает proactor->vtable->register_buffer(proactor, state, buffer, access_flags, out_entry)
```

<a id="sym-279401"></a>

## iree_async_proactor_register_dmabuf

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 996 · function

```
iree_status_t iree_async_proactor_register_dmabuf(iree_async_proactor_t * proactor,iree_async_buffer_registration_state_t * state,int dmabuf_fd,uint64_t offset,iree_host_size_t length,iree_async_buffer_access_flags_t access_flags,iree_async_buffer_registration_entry_t ** out_entry)
```

Возвращает результат proactor->vtable->register_dmabuf с аргументами proactor, state, dmabuf_fd, offset, length, access_flags, out_entry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 996–1004

```
1002 Возвращает proactor->vtable->register_dmabuf(proactor, state, dmabuf_fd, offset, length, access_flags, out_entry)
```

<a id="sym-279402"></a>

## iree_async_proactor_unregister_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 1030 · function

```
void iree_async_proactor_unregister_buffer(iree_async_proactor_t * proactor,iree_async_buffer_registration_entry_t * entry,iree_async_buffer_registration_state_t * state)
```

Передаёт управление proactor->vtable->unregister_buffer с аргументами proactor, entry, state. Сам вызов записан как отдельная инструкция.

AST · строки 1030–1035

```
1034 Вызывает proactor->vtable->unregister_buffer(proactor, entry, state)
```

<a id="sym-279403"></a>

## iree_async_proactor_register_slab

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 1098 · function

```
iree_status_t iree_async_proactor_register_slab(iree_async_proactor_t * proactor,iree_async_slab_t * slab,iree_async_buffer_access_flags_t access_flags,iree_async_region_t ** out_region)
```

Возвращает результат proactor->vtable->register_slab с аргументами proactor, slab, access_flags, out_region. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1098–1104

```
1102 Возвращает proactor->vtable->register_slab(proactor, slab, access_flags, out_region)
```

<a id="sym-279404"></a>

## iree_async_proactor_register_event_source

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 1157 · function

```
iree_status_t iree_async_proactor_register_event_source(iree_async_proactor_t * proactor,iree_async_primitive_t handle,iree_async_event_source_callback_t callback,iree_async_event_source_t ** out_event_source)
```

Возвращает результат proactor->vtable->register_event_source с аргументами proactor, handle, callback, out_event_source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1157–1163

```
1161 Возвращает proactor->vtable->register_event_source(proactor, handle, callback, out_event_source)
```

<a id="sym-279405"></a>

## iree_async_proactor_unregister_event_source

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 1177 · function

```
void iree_async_proactor_unregister_event_source(iree_async_proactor_t * proactor,iree_async_event_source_t * event_source)
```

Передаёт управление proactor->vtable->unregister_event_source с аргументами proactor, event_source. Сам вызов записан как отдельная инструкция.

AST · строки 1177–1180

```
1179 Вызывает proactor->vtable->unregister_event_source(proactor, event_source)
```

<a id="sym-279406"></a>

## iree_async_proactor_register_relay

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 1226 · function

```
iree_status_t iree_async_proactor_register_relay(iree_async_proactor_t * proactor,iree_async_relay_source_t source,iree_async_relay_sink_t sink,iree_async_relay_flags_t flags,iree_async_relay_error_callback_t error_callback,iree_async_relay_t ** out_relay)
```

Возвращает результат proactor->vtable->register_relay с аргументами proactor, source, sink, flags, error_callback, out_relay. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1226–1233

```
1231 Возвращает proactor->vtable->register_relay(proactor, source, sink, flags, error_callback, out_relay)
```

<a id="sym-279407"></a>

## iree_async_proactor_unregister_relay

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 1248 · function

```
void iree_async_proactor_unregister_relay(iree_async_proactor_t * proactor,iree_async_relay_t * relay)
```

AST · строки 1248–1252

```
1250 Если (!relay)
1250   Завершает вызов без значения
1251 Вызывает proactor->vtable->unregister_relay(proactor, relay)
```

<a id="sym-279408"></a>

## iree_async_proactor_set_message_callback

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 1273 · function

```
void iree_async_proactor_set_message_callback(iree_async_proactor_t * proactor,iree_async_proactor_message_callback_t callback)
```

Передаёт управление proactor->vtable->set_message_callback с аргументами proactor, callback. Сам вызов записан как отдельная инструкция.

AST · строки 1273–1277

```
1276 Вызывает proactor->vtable->set_message_callback(proactor, callback)
```

<a id="sym-279409"></a>

## iree_async_proactor_send_message

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 1310 · function

```
iree_status_t iree_async_proactor_send_message(iree_async_proactor_t * target,uint64_t message_data)
```

Возвращает результат target->vtable->send_message с аргументами target, message_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1310–1313

```
1312 Возвращает target->vtable->send_message(target, message_data)
```

<a id="sym-279410"></a>

## iree_async_proactor_supports_signals

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 1325 · function

```
bool iree_async_proactor_supports_signals(iree_async_proactor_t * proactor)
```

Результат определяет оператор != для левого операнда proactor->vtable->subscribe_signal и правого операнда NULL.

AST · строки 1325–1328

```
1327 Возвращает proactor->vtable->subscribe_signal != NULL
```

<a id="sym-279411"></a>

## iree_async_proactor_subscribe_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 1351 · function

```
iree_status_t iree_async_proactor_subscribe_signal(iree_async_proactor_t * proactor,iree_async_signal_t signal,iree_async_signal_callback_t callback,iree_async_signal_subscription_t ** out_subscription)
```

AST · строки 1351–1361

```
1355 Если (!proactor->vtable->subscribe_signal)
1356   Записывает в *out_subscription значение NULL
1357   Возвращает iree_ok_status()
1359 Возвращает proactor->vtable->subscribe_signal(proactor, signal, callback, out_subscription)
```

<a id="sym-279412"></a>

## iree_async_proactor_unsubscribe_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 1373 · function

```
void iree_async_proactor_unsubscribe_signal(iree_async_proactor_t * proactor,iree_async_signal_subscription_t * subscription)
```

AST · строки 1373–1380

```
1376 Если (!subscription)
1376   Завершает вызов без значения
1377 Если (proactor->vtable->unsubscribe_signal)
1378   Вызывает proactor->vtable->unsubscribe_signal(proactor, subscription)
```

<a id="sym-279413"></a>

## iree_async_signal_block_default

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 1394 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_signal_block_default(void)
```

Комментарий исходника

```
Blocks signals that will be handled via proactor subscriptions.

Call BEFORE creating any threads so child threads inherit the blocked mask.
This prevents signals from being delivered with default handlers (which
terminate the process) before proactor signal handling is set up.

Blocks: SIGINT, SIGTERM, SIGHUP, SIGQUIT, SIGUSR1, SIGUSR2.
On Windows this is a no-op (console events don't use signal masks).
```

<a id="sym-279414"></a>

## iree_async_signal_ignore_broken_pipe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor.h, строка 1402 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_signal_ignore_broken_pipe(void)
```

Комментарий исходника

```
Ignores SIGPIPE globally.

Call once at startup to prevent SIGPIPE from terminating the process when
writing to a closed socket/pipe. Essential for any network server—the
correct way to detect broken pipes is via EPIPE return from write().
On Windows this is a no-op (no SIGPIPE equivalent).
```

<a id="sym-279415"></a>

## iree_async_proactor_create_platform

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/proactor_platform.h, строка 24 · prototype

```
iree_status_t iree_async_proactor_create_platform(iree_async_proactor_options_t options,iree_allocator_t allocator,iree_async_proactor_t ** out_proactor)
```

Комментарий исходника

```
Selects the best available backend for the current platform:
- Linux: io_uring (kernel 5.1+), falls back to threaded
- macOS: kqueue, falls back to threaded
- Windows: IOCP (future), falls back to threaded
- Other: threaded emulation

The fallback is silent: callers that need specific capabilities should
check query_capabilities() after creation.
```

<a id="sym-279416"></a>

## iree_async_buffer_recycle_callback_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/region.h, строка 94 · function

```
iree_async_buffer_recycle_callback_t iree_async_buffer_recycle_callback_null(void)
```

AST · строки 94–96

```
95 Возвращает (iree_async_buffer_recycle_callback_t){NULL, NULL}
```

<a id="sym-279417"></a>

## iree_async_region_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/region.h, строка 208 · prototype

```
void iree_async_region_destroy(iree_async_region_t * region)
```

Комментарий исходника

```
Destroys the region. Invokes the destroy_fn callback for backend-specific
teardown, or falls back to freeing via the proactor's allocator.
```

<a id="sym-279418"></a>

## iree_async_region_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/region.h, строка 211 · function

```
void iree_async_region_retain(iree_async_region_t * region)
```

Передаёт управление iree_atomic_ref_count_inc с аргументами &region->ref_count. Сам вызов записан как отдельная инструкция.

AST · строки 211–213

```
212 Вызывает iree_atomic_ref_count_inc(&region->ref_count)
```

<a id="sym-279419"></a>

## iree_async_region_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/region.h, строка 218 · function

```
void iree_async_region_release(iree_async_region_t * region)
```

AST · строки 218–222

```
219 Если (region && iree_atomic_ref_count_dec(&region->ref_count) == 1)
220   Вызывает iree_async_region_destroy(region)
```

<a id="sym-279420"></a>

## iree_async_region_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/region.h, строка 225 · function

```
void * iree_async_region_ptr(const iree_async_region_t * region,iree_host_size_t offset)
```

AST · строки 225–228

```
227 Возвращает (uint8_t*)region->base_ptr + offset
```

<a id="sym-279421"></a>

## iree_async_relay_source_from_primitive

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/relay.h, строка 74 · function

```
iree_async_relay_source_t iree_async_relay_source_from_primitive(iree_async_primitive_t primitive)
```

AST · строки 74–80

```
76 Объявляет — iree_async_relay_source_t source;
77 Записывает в source.type значение IREE_ASYNC_RELAY_SOURCE_TYPE_PRIMITIVE
78 Записывает в source.primitive значение primitive
79 Возвращает source
```

<a id="sym-279422"></a>

## iree_async_relay_source_from_notification

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/relay.h, строка 84 · function

```
iree_async_relay_source_t iree_async_relay_source_from_notification(iree_async_notification_t * notification)
```

AST · строки 84–90

```
86 Объявляет — iree_async_relay_source_t source;
87 Записывает в source.type значение IREE_ASYNC_RELAY_SOURCE_TYPE_NOTIFICATION
88 Записывает в source.notification значение notification
89 Возвращает source
```

<a id="sym-279423"></a>

## iree_async_relay_sink_signal_primitive

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/relay.h, строка 130 · function

```
iree_async_relay_sink_t iree_async_relay_sink_signal_primitive(iree_async_primitive_t primitive,uint64_t value)
```

AST · строки 130–137

```
132 Объявляет — iree_async_relay_sink_t sink;
133 Записывает в sink.type значение IREE_ASYNC_RELAY_SINK_TYPE_SIGNAL_PRIMITIVE
134 Записывает в sink.signal_primitive.primitive значение primitive
135 Записывает в sink.signal_primitive.value значение value
136 Возвращает sink
```

<a id="sym-279424"></a>

## iree_async_relay_sink_signal_notification

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/relay.h, строка 140 · function

```
iree_async_relay_sink_t iree_async_relay_sink_signal_notification(iree_async_notification_t * notification,int32_t wake_count)
```

AST · строки 140–147

```
142 Объявляет — iree_async_relay_sink_t sink;
143 Записывает в sink.type значение IREE_ASYNC_RELAY_SINK_TYPE_SIGNAL_NOTIFICATION
144 Записывает в sink.signal_notification.notification значение notification
145 Записывает в sink.signal_notification.wake_count значение wake_count
146 Возвращает sink
```

<a id="sym-279425"></a>

## iree_async_relay_error_callback_none

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/relay.h, строка 198 · function

```
iree_async_relay_error_callback_t iree_async_relay_error_callback_none(void)
```

AST · строки 198–201

```
199 Объявляет — iree_async_relay_error_callback_t callback = {NULL, NULL};
200 Возвращает callback
```

<a id="sym-279426"></a>

## iree_async_semaphore_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 244 · prototype

```
IREE_API_EXPORT void iree_async_semaphore_initialize(const iree_async_semaphore_vtable_t * vtable,iree_async_semaphore_t * out_semaphore)
```

Комментарий исходника

```
Initializes base semaphore fields. Called by backend create functions.
```

<a id="sym-279427"></a>

## iree_async_semaphore_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 249 · prototype

```
IREE_API_EXPORT void iree_async_semaphore_retain(iree_async_semaphore_t * semaphore)
```

Комментарий исходника

```
Increments the reference count.
```

<a id="sym-279428"></a>

## iree_async_semaphore_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 253 · prototype

```
IREE_API_EXPORT void iree_async_semaphore_release(iree_async_semaphore_t * semaphore)
```

Комментарий исходника

```
Decrements the reference count and destroys if it reaches zero.
```

<a id="sym-279429"></a>

## iree_async_semaphore_create_software

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 270 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_semaphore_create_software(uint64_t initial_value,uint8_t frontier_capacity,iree_allocator_t allocator,iree_async_semaphore_t ** out_semaphore)
```

Комментарий исходника

```
Creates a software-only semaphore (no GPU backing).
Useful for testing and for pure-CPU synchronization.
|frontier_capacity| is the maximum number of frontier entries the semaphore
can track. Use IREE_ASYNC_SEMAPHORE_DEFAULT_FRONTIER_CAPACITY for typical
workloads.
```

<a id="sym-279430"></a>

## iree_async_semaphore_query

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 281 · function

```
uint64_t iree_async_semaphore_query(iree_async_semaphore_t * semaphore)
```

Возвращает результат semaphore->vtable->query с аргументами semaphore. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает semaphore->vtable->query(semaphore)
```

<a id="sym-279431"></a>

## iree_async_semaphore_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 297 · function

```
iree_status_t iree_async_semaphore_signal(iree_async_semaphore_t * semaphore,uint64_t value,const iree_async_frontier_t * frontier)
```

Возвращает результат semaphore->vtable->signal с аргументами semaphore, value, frontier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–301

```
300 Возвращает semaphore->vtable->signal(semaphore, value, frontier)
```

<a id="sym-279432"></a>

## iree_async_semaphore_query_frontier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 308 · function

```
uint8_t iree_async_semaphore_query_frontier(iree_async_semaphore_t * semaphore,iree_async_frontier_t * out_frontier,uint8_t capacity)
```

Возвращает результат semaphore->vtable->query_frontier с аргументами semaphore, out_frontier, capacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–312

```
311 Возвращает semaphore->vtable->query_frontier(semaphore, out_frontier, capacity)
```

<a id="sym-279433"></a>

## iree_async_semaphore_fail

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 318 · function

```
void iree_async_semaphore_fail(iree_async_semaphore_t * semaphore,iree_status_t status)
```

Передаёт управление semaphore->vtable->fail с аргументами semaphore, status. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает semaphore->vtable->fail(semaphore, status)
```

<a id="sym-279434"></a>

## iree_async_semaphore_acquire_timepoint

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 329 · function

```
iree_status_t iree_async_semaphore_acquire_timepoint(iree_async_semaphore_t * semaphore,uint64_t minimum_value,iree_async_semaphore_timepoint_t * timepoint)
```

Возвращает результат semaphore->vtable->acquire_timepoint с аргументами semaphore, minimum_value, timepoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–334

```
332 Возвращает semaphore->vtable->acquire_timepoint(semaphore, minimum_value, timepoint)
```

<a id="sym-279435"></a>

## iree_async_semaphore_cancel_timepoint

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 339 · function

```
void iree_async_semaphore_cancel_timepoint(iree_async_semaphore_t * semaphore,iree_async_semaphore_timepoint_t * timepoint)
```

Передаёт управление semaphore->vtable->cancel_timepoint с аргументами semaphore, timepoint. Сам вызов записан как отдельная инструкция.

AST · строки 339–343

```
342 Вызывает semaphore->vtable->cancel_timepoint(semaphore, timepoint)
```

<a id="sym-279436"></a>

## iree_async_semaphore_export_primitive

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 349 · function

```
iree_status_t iree_async_semaphore_export_primitive(iree_async_semaphore_t * semaphore,uint64_t minimum_value,iree_async_primitive_t * out_primitive)
```

Возвращает результат semaphore->vtable->export_primitive с аргументами semaphore, minimum_value, out_primitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–354

```
352 Возвращает semaphore->vtable->export_primitive(semaphore, minimum_value, out_primitive)
```

<a id="sym-279437"></a>

## iree_async_semaphore_is_value_tainted

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 367 · prototype

```
IREE_API_EXPORT bool iree_async_semaphore_is_value_tainted(iree_async_semaphore_t * semaphore,uint64_t value)
```

Комментарий исходника

```
Returns true if |value| may have come from an external source (import, IPC).
Tainted values should not be trusted for aggressive optimizations like buffer
reuse. Returns false for values <= the last untainted signal value.

Implementation note: This queries the semaphore's internal watermark. For
HAL semaphores, the watermark is advanced when HAL-internal signals occur
and held back when external imports are signaled.
```

<a id="sym-279438"></a>

## iree_async_semaphore_mark_tainted_above

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 374 · prototype

```
IREE_API_EXPORT void iree_async_semaphore_mark_tainted_above(iree_async_semaphore_t * semaphore,uint64_t threshold)
```

Комментарий исходника

```
Marks values above |threshold| as tainted.
Called by HAL import operations when signaling values from external sources.
Thread-safe. The watermark only decreases (marking more values as tainted);
if the watermark is already below |threshold|, this is a no-op.
```

<a id="sym-279439"></a>

## iree_async_semaphore_signal_untainted

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 381 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_semaphore_signal_untainted(iree_async_semaphore_t * semaphore,uint64_t value,const iree_async_frontier_t * frontier)
```

Комментарий исходника

```
Signals the semaphore and advances the untainted watermark.
Equivalent to signal() followed by marking the value as untainted.
Called by HAL signal implementations for internally-witnessed GPU work.
This is the "normal" signal path for GPU work completing.
```

<a id="sym-279440"></a>

## iree_async_semaphore_query_untainted_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 389 · prototype

```
IREE_API_EXPORT uint64_t iree_async_semaphore_query_untainted_value(iree_async_semaphore_t * semaphore)
```

Реализация для этой записи пока не установлена.

<a id="sym-279441"></a>

## iree_async_semaphore_software_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 422 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_semaphore_software_signal(iree_async_semaphore_t * semaphore,uint64_t value,const iree_async_frontier_t * frontier)
```

Комментарий исходника

```
Updates software timeline state: advances value, merges frontier.
Does NOT dispatch timepoints (caller does that after native signaling).
Returns RESOURCE_EXHAUSTED if frontier merge exceeds capacity.
```

<a id="sym-279442"></a>

## iree_async_semaphore_dispatch_timepoints

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 429 · prototype

```
IREE_API_EXPORT void iree_async_semaphore_dispatch_timepoints(iree_async_semaphore_t * semaphore,uint64_t value)
```

Комментарий исходника

```
Dispatches all timepoints with minimum_value <= |value|.
Callbacks fire with OK status. Called after native GPU signaling completes.
Must be called with the dispatch lock NOT held (this function acquires it).
```

<a id="sym-279443"></a>

## iree_async_semaphore_dispatch_timepoints_failed

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 435 · prototype

```
IREE_API_EXPORT void iree_async_semaphore_dispatch_timepoints_failed(iree_async_semaphore_t * semaphore,iree_status_t status)
```

Комментарий исходника

```
Dispatches all timepoints with the given failure status.
Takes ownership of |status| (clones for each timepoint, frees original).
Called by fail() implementations.
```

<a id="sym-279444"></a>

## iree_async_semaphore_import_fence

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 484 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_semaphore_import_fence(iree_async_proactor_t * proactor,iree_async_primitive_t fence,iree_async_semaphore_t * semaphore,uint64_t signal_value)
```

Комментарий исходника

```
Imports an external device fence and bridges it to a proactor-managed
semaphore. When the fence signals (i.e., the GPU or device reaches the
associated execution point), the semaphore is advanced to |signal_value|.

This enables GPU->proactor synchronization: a GPU command buffer exports a
sync_file when done, the proactor imports it, and downstream operations
(sends, writes) can wait on the semaphore to fire automatically.

Availability:
generic | io_uring | IOCP | kqueue
poll    | poll     | yes  | poll

Platform-specific handle types:
- Linux: FD (sync_file fd from GPU driver, e.g., amdgpu, i915)
- macOS: MACH_PORT or FD depending on GPU API (Metal, MoltenVK)
- Windows: WIN32_HANDLE (D3D12 fence HANDLE)

Handle ownership:
The proactor takes ownership of the handle in |fence| and will close it
after the fence signals or on cancellation. The caller must not close the
handle after a successful import.

Semaphore lifetime:
The semaphore must outlive the imported fence. If the semaphore is
destroyed while waiting on a fence, behavior is undefined.

Implementation:
io_uring: IORING_OP_POLL_ADD on the sync_file fd.
kqueue: EVFILT_READ on the fd.
IOCP: Thread pool wait on the HANDLE (native, no polling).
generic: select/poll on the fd.

Threading:
Thread-safe. May be called from any thread, including GPU driver
completion callbacks and worker threads. The proactor defers internal
registration to its poll thread; the caller does not need to synchronize
with poll().

Returns:
IREE_STATUS_OK: Fence imported; semaphore will signal when ready.
IREE_STATUS_UNAVAILABLE: Platform doesn't support fence import.
IREE_STATUS_INVALID_ARGUMENT: Invalid fence handle.
```

<a id="sym-279445"></a>

## iree_async_semaphore_export_fence

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/semaphore.h, строка 523 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_semaphore_export_fence(iree_async_proactor_t * proactor,iree_async_semaphore_t * semaphore,uint64_t wait_value,iree_async_primitive_t * out_fence)
```

Комментарий исходника

```
Exports a semaphore wait point as a device fence.

The returned handle signals when the semaphore reaches |wait_value|. This
enables proactor->GPU synchronization: a network receive completes and
signals a semaphore, the exported fence signals, and the GPU can begin
processing the received data without host-side round-trips.

Availability:
generic | io_uring | IOCP | kqueue
poll    | poll     | yes  | poll

Platform-specific handle types:
- Linux: FD (eventfd that can be imported as sync_file by GPU drivers)
- macOS: MACH_PORT or FD
- Windows: WIN32_HANDLE (event HANDLE for D3D12 fence wait)

Handle ownership:
The caller owns the returned handle and must close it when done. The handle
remains valid even after the semaphore reaches the target value - it simply
becomes signaled and stays signaled.

Implementation:
The proactor creates an eventfd (or platform equivalent), watches the
semaphore internally, and signals the eventfd when the value is reached.
On IOCP, uses native Windows event objects that D3D12 can wait on directly.

Threading:
Thread-safe. May be called from any thread. The implementation only
touches the semaphore's internal lock and creates new file descriptors;
no proactor poll-thread state is accessed.

Returns:
IREE_STATUS_OK: Fence exported successfully.
IREE_STATUS_UNAVAILABLE: Platform doesn't support fence export.
IREE_STATUS_RESOURCE_EXHAUSTED: Too many exported fences.
```

<a id="sym-279446"></a>

## iree_async_slab_options_default

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/slab.h, строка 156 · function

```
iree_async_slab_options_t iree_async_slab_options_default(void)
```

AST · строки 156–160

```
157 Объявляет — iree_async_slab_options_t options;
158 Вызывает memset(&options, 0, sizeof(options))
159 Возвращает options
```

<a id="sym-279447"></a>

## iree_async_slab_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/slab.h, строка 169 · prototype

```
iree_status_t iree_async_slab_create(iree_async_slab_options_t options,iree_allocator_t allocator,iree_async_slab_t ** out_slab)
```

Комментарий исходника

```
Allocates a NUMA-aware slab with optional huge page support.

Allocates (buffer_count * buffer_size) bytes of contiguous memory. If
options.affinity is non-NULL, the memory is placed on the specified NUMA
node. Huge page options control explicit or transparent huge page use.

On failure, no resources are leaked and |out_slab| is set to NULL.
```

<a id="sym-279448"></a>

## iree_async_slab_wrap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/slab.h, строка 181 · prototype

```
iree_status_t iree_async_slab_wrap(void * base_ptr,iree_host_size_t buffer_size,iree_host_size_t buffer_count,iree_allocator_t allocator,iree_async_slab_t ** out_slab)
```

Комментарий исходника

```
Wraps existing memory as a slab without taking ownership.

The caller is responsible for ensuring |base_ptr| remains valid and at a
stable address for the lifetime of the slab (until the last reference is
released). The slab does not free the memory on release.

|base_ptr| must point to at least (buffer_size * buffer_count) bytes of
contiguous memory.
```

<a id="sym-279449"></a>

## iree_async_slab_import_dmabuf

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/slab.h, строка 198 · prototype

```
iree_status_t iree_async_slab_import_dmabuf(int dmabuf_fd,uint64_t offset,iree_host_size_t buffer_size,iree_host_size_t buffer_count,uint32_t access_flags,iree_allocator_t allocator,iree_async_slab_t ** out_slab)
```

Комментарий исходника

```
Imports a dmabuf file descriptor as a slab.

Maps the dmabuf into the process address space via mmap. The slab owns the
mapping (unmaps on release) but does NOT own the fd (caller manages fd
lifetime; fd must remain valid for the slab's lifetime).

|access_flags| determines mmap protection:
IREE_ASYNC_BUFFER_ACCESS_FLAG_READ → PROT_READ
IREE_ASYNC_BUFFER_ACCESS_FLAG_WRITE → PROT_WRITE

The mapped region starts at |offset| within the dmabuf and covers
(buffer_size * buffer_count) bytes.
```

<a id="sym-279450"></a>

## iree_async_slab_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/slab.h, строка 206 · function

```
void iree_async_slab_retain(iree_async_slab_t * slab)
```

Передаёт управление iree_atomic_ref_count_inc с аргументами &slab->ref_count. Сам вызов записан как отдельная инструкция.

AST · строки 206–208

```
207 Вызывает iree_atomic_ref_count_inc(&slab->ref_count)
```

<a id="sym-279451"></a>

## iree_async_slab_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/slab.h, строка 212 · prototype

```
void iree_async_slab_release(iree_async_slab_t * slab)
```

Комментарий исходника

```
Releases a reference to the slab. When the last reference is released,
frees the memory according to the slab's source and frees the slab struct.
```

<a id="sym-279452"></a>

## iree_async_slab_base_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/slab.h, строка 219 · function

```
void * iree_async_slab_base_ptr(const iree_async_slab_t * slab)
```

AST · строки 219–221

```
220 Возвращает slab->base_ptr
```

<a id="sym-279453"></a>

## iree_async_slab_buffer_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/slab.h, строка 224 · function

```
iree_host_size_t iree_async_slab_buffer_size(const iree_async_slab_t * slab)
```

AST · строки 224–227

```
226 Возвращает slab->buffer_size
```

<a id="sym-279454"></a>

## iree_async_slab_buffer_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/slab.h, строка 230 · function

```
iree_host_size_t iree_async_slab_buffer_count(const iree_async_slab_t * slab)
```

AST · строки 230–233

```
232 Возвращает slab->buffer_count
```

<a id="sym-279455"></a>

## iree_async_slab_total_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/slab.h, строка 236 · function

```
iree_host_size_t iree_async_slab_total_size(const iree_async_slab_t * slab)
```

AST · строки 236–239

```
238 Возвращает slab->total_size
```

<a id="sym-279456"></a>

## iree_async_slab_source

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/slab.h, строка 242 · function

```
iree_async_slab_source_t iree_async_slab_source(const iree_async_slab_t * slab)
```

AST · строки 242–245

```
244 Возвращает slab->source
```

<a id="sym-279457"></a>

## iree_async_slab_numa_alloc_info

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/slab.h, строка 249 · function

```
const iree_numa_alloc_info_t * iree_async_slab_numa_alloc_info(const iree_async_slab_t * slab)
```

Применяет унарный оператор & к slab->source_state.numa.alloc_info и возвращает результат.

AST · строки 249–252

```
251 Возвращает &slab->source_state.numa.alloc_info
```

<a id="sym-279458"></a>

## iree_async_slab_buffer_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/slab.h, строка 255 · function

```
void * iree_async_slab_buffer_ptr(const iree_async_slab_t * slab,iree_host_size_t index)
```

AST · строки 255–258

```
257 Возвращает (uint8_t*)slab->base_ptr + index * slab->buffer_size
```

<a id="sym-279459"></a>

## iree_async_socket_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/socket.h, строка 201 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_socket_create(iree_async_proactor_t * proactor,iree_async_socket_type_t type,iree_async_socket_options_t options,iree_async_socket_t ** out_socket)
```

Комментарий исходника

```
Creates a new socket of the given type with the specified options.

The socket is bound to |proactor| and must be used only with it for all async
operations. The returned socket has one reference; caller must release it
when done (or submit a close operation, which consumes the ref).

Availability:
generic | io_uring | IOCP | kqueue
yes     | yes      | yes  | yes

Options consumption:
|options| are applied to the platform handle during creation via setsockopt
and are not stored—they are consumed and discarded. The socket does not
remember what options were requested.

Options are best-effort:
Options that require kernel support (e.g., ZERO_COPY requiring
SO_ZEROCOPY) are applied via setsockopt when available. On platforms
without the underlying support, the option is accepted silently and the
corresponding behavior degrades to the regular path. The ZERO_COPY flag
is still recorded on the socket so the send path can attempt zero-copy
when the proactor has IREE_ASYNC_PROACTOR_CAPABILITY_ZERO_COPY_SEND.

Returns:
IREE_STATUS_OK: Socket created successfully.
IREE_STATUS_RESOURCE_EXHAUSTED: System socket limit reached.
```

<a id="sym-279460"></a>

## iree_async_socket_import

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/socket.h, строка 237 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_socket_import(iree_async_proactor_t * proactor,iree_async_primitive_t primitive,iree_async_socket_type_t type,iree_async_socket_flags_t flags,iree_async_socket_t ** out_socket)
```

Комментарий исходника

```
Imports an existing platform handle as a proactor-managed socket.

Use this to bring externally-created sockets (e.g., from accept() or
inherited from a parent process) under proactor management.

Availability:
generic | io_uring | IOCP | kqueue
yes     | yes      | yes  | yes

Ownership:
The proactor takes logical ownership of the handle and will close it when
the socket is released or a close operation completes. The caller must not
close the handle after a successful import.

No mutation:
The proactor does NOT modify the socket (no setsockopt, no fcntl). The
caller is responsible for pre-configuring nonblocking mode, socket options,
etc. before import. This allows importing sockets with non-default
configurations that the proactor doesn't know about.

Flags parameter:
The |flags| parameter declares runtime behavior for the imported socket.
For zero-copy: caller must have set SO_ZEROCOPY via setsockopt before
import and pass IREE_ASYNC_SOCKET_FLAG_ZERO_COPY in |flags|.

Platform handles:
- POSIX: int fd (socket file descriptor)
- Windows: SOCKET (cast to uintptr_t in primitive.handle)

Returns:
IREE_STATUS_OK: Socket imported successfully.
IREE_STATUS_INVALID_ARGUMENT: Invalid handle or type mismatch.
```

<a id="sym-279461"></a>

## iree_async_socket_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/socket.h, строка 243 · prototype

```
IREE_API_EXPORT void iree_async_socket_retain(iree_async_socket_t * socket)
```

Комментарий исходника

```
Increments the reference count.
```

<a id="sym-279462"></a>

## iree_async_socket_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/socket.h, строка 246 · prototype

```
IREE_API_EXPORT void iree_async_socket_release(iree_async_socket_t * socket)
```

Комментарий исходника

```
Decrements the reference count and destroys if it reaches zero.
```

<a id="sym-279463"></a>

## iree_async_socket_query_state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/socket.h, строка 249 · function

```
iree_async_socket_state_t iree_async_socket_query_state(const iree_async_socket_t * socket)
```

AST · строки 249–252

```
251 Возвращает socket->state
```

<a id="sym-279464"></a>

## iree_async_socket_query_failure

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/socket.h, строка 256 · function

```
iree_status_t iree_async_socket_query_failure(const iree_async_socket_t * socket)
```

AST · строки 256–262

```
258 Объявляет — intptr_t value = iree_atomic_load((iree_atomic_intptr_t*)&socket->failure_status, iree_memory_order_acquire);
261 Возвращает (iree_status_t)value
```

<a id="sym-279465"></a>

## iree_async_socket_set_failure

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/socket.h, строка 272 · function

```
void iree_async_socket_set_failure(iree_async_socket_t * socket,iree_status_t status)
```

AST · строки 272–281

```
274 Если (iree_status_is_ok(status))
274   Завершает вызов без значения
275 Объявляет — intptr_t failure_code = (intptr_t)iree_status_from_code(iree_status_code(status));
277 Объявляет — intptr_t expected = (intptr_t)iree_ok_status();
278 Вызывает iree_atomic_compare_exchange_strong(&socket->failure_status, &expected, failure_code, iree_memory_order_acq_rel, iree_memory_order_acquire)
```

<a id="sym-279466"></a>

## iree_async_socket_bind

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/socket.h, строка 305 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_socket_bind(iree_async_socket_t * socket,const iree_async_address_t * address)
```

Комментарий исходника

```
Binds the socket to a local address. Must be called before listen.
Returns IREE_STATUS_ALREADY_EXISTS if the address is in use (and
REUSE_ADDR/REUSE_PORT were not enabled at creation time).
```

<a id="sym-279467"></a>

## iree_async_socket_listen

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/socket.h, строка 313 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_socket_listen(iree_async_socket_t * socket,iree_host_size_t backlog)
```

Реализация для этой записи пока не установлена.

<a id="sym-279468"></a>

## iree_async_socket_query_local_address

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/socket.h, строка 318 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_socket_query_local_address(const iree_async_socket_t * socket,iree_async_address_t * out_address)
```

Комментарий исходника

```
Queries the local address the socket is bound to (getsockname).
Useful after binding to port 0 (ephemeral) to discover the assigned port.
Returns IREE_STATUS_FAILED_PRECONDITION if the socket is not yet bound.
```

<a id="sym-279469"></a>

## iree_async_socket_shutdown

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/socket.h, строка 350 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_socket_shutdown(iree_async_socket_t * socket,iree_async_socket_shutdown_mode_t mode)
```

Комментарий исходника

```
Shuts down part or all of the socket's communication.
This is a synchronous operation that affects the underlying socket
immediately. The socket remains valid after shutdown; use release to destroy
it.

Shutdown modes:
SHUTDOWN_READ: Peer's sends will fail; local recv returns 0 or error.
SHUTDOWN_WRITE: Sends FIN; peer recv returns 0 (EOF). Local can still recv.
SHUTDOWN_BOTH: Disables both directions; socket still valid for queries.

Returns IREE_STATUS_FAILED_PRECONDITION if the socket is not connected.
```

<a id="sym-279470"></a>

## iree_async_socket_query_send_space

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/socket.h, строка 373 · prototype

```
IREE_API_EXPORT iree_status_t iree_async_socket_query_send_space(iree_async_socket_t * socket,iree_host_size_t * out_space)
```

Комментарий исходника

```
Queries available send buffer space for backpressure tracking.

Returns an estimate of how many bytes can be sent without blocking or hitting
flow control. This is useful for implementing application-level backpressure.

Platform behavior:
- Linux: Uses ioctl(SIOCOUTQ) to query unsent bytes in the send queue,
then returns SO_SNDBUF - unsent. This is accurate but queries current
state (not a guarantee of future capacity).
- macOS/Windows: No equivalent to SIOCOUTQ exists. Returns
IREE_HOST_SIZE_MAX
(unknown). Callers must rely on send() return codes (EAGAIN/EWOULDBLOCK)
for backpressure.

On success, |out_space| is set to:
- Estimated available send space in bytes on Linux.
- IREE_HOST_SIZE_MAX if the query is not supported on this platform.
- 0 if the send buffer is currently full.

Returns an error if the socket is in a failed state.
```

<a id="sym-279471"></a>

## iree_async_span_make

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 70 · function

```
iree_async_span_t iree_async_span_make(iree_async_region_t * region,iree_host_size_t offset,iree_host_size_t length)
```

AST · строки 70–78

```
73 Объявляет — iree_async_span_t span;
74 Записывает в span.region значение region
75 Записывает в span.offset значение offset
76 Записывает в span.length значение length
77 Возвращает span
```

<a id="sym-279472"></a>

## iree_async_span_from_region

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 81 · function

```
iree_async_span_t iree_async_span_from_region(iree_async_region_t * region,iree_host_size_t region_length)
```

AST · строки 81–88

```
83 Объявляет — iree_async_span_t span;
84 Записывает в span.region значение region
85 Записывает в span.offset значение 0
86 Записывает в span.length значение region_length
87 Возвращает span
```

<a id="sym-279473"></a>

## iree_async_span_from_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 93 · function

```
iree_async_span_t iree_async_span_from_ptr(void * ptr,iree_host_size_t length)
```

AST · строки 93–100

```
95 Объявляет — iree_async_span_t span;
96 Записывает в span.region значение NULL
97 Записывает в span.offset значение (iree_host_size_t)(uintptr_t)ptr
98 Записывает в span.length значение length
99 Возвращает span
```

<a id="sym-279474"></a>

## iree_async_span_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 103 · function

```
iree_async_span_t iree_async_span_empty(void)
```

AST · строки 103–106

```
104 Объявляет — iree_async_span_t span = {0};
105 Возвращает span
```

<a id="sym-279475"></a>

## iree_async_span_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 109 · function

```
bool iree_async_span_is_empty(iree_async_span_t span)
```

Результат определяет оператор == для левого операнда span.length и правого операнда 0.

AST · строки 109–111

```
110 Возвращает span.length == 0
```

<a id="sym-279476"></a>

## iree_async_span_is_cpu_accessible

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 120 · function

```
bool iree_async_span_is_cpu_accessible(iree_async_span_t span)
```

AST · строки 120–125

```
122 Если (!span.region)
122   Возвращает true
124 Возвращает span.region->base_ptr != NULL
```

<a id="sym-279477"></a>

## iree_async_span_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 130 · function

```
uint8_t * iree_async_span_ptr(iree_async_span_t span)
```

AST · строки 130–133

```
131 Если (!span.region)
131   Возвращает (uint8_t*)(uintptr_t)span.offset
132 Возвращает (uint8_t*)span.region->base_ptr + span.offset
```

<a id="sym-279478"></a>

## iree_async_span_data

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 136 · function

```
iree_byte_span_t iree_async_span_data(iree_async_span_t span)
```

AST · строки 136–138

```
137 Возвращает iree_make_byte_span(iree_async_span_ptr(span), span.length)
```

<a id="sym-279479"></a>

## iree_async_span_const_data

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 141 · function

```
iree_const_byte_span_t iree_async_span_const_data(iree_async_span_t span)
```

AST · строки 141–144

```
143 Возвращает iree_make_const_byte_span(iree_async_span_ptr(span), span.length)
```

<a id="sym-279480"></a>

## iree_async_span_list_make

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 158 · function

```
iree_async_span_list_t iree_async_span_list_make(iree_async_span_t * values,iree_host_size_t count)
```

AST · строки 158–164

```
160 Объявляет — iree_async_span_list_t list;
161 Записывает в list.values значение values
162 Записывает в list.count значение count
163 Возвращает list
```

<a id="sym-279481"></a>

## iree_async_span_list_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 167 · function

```
iree_async_span_list_t iree_async_span_list_empty(void)
```

AST · строки 167–170

```
168 Объявляет — iree_async_span_list_t list = {0};
169 Возвращает list
```

<a id="sym-279482"></a>

## iree_async_span_list_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 173 · function

```
bool iree_async_span_list_is_empty(iree_async_span_list_t list)
```

Результат определяет оператор == для левого операнда list.count и правого операнда 0.

AST · строки 173–175

```
174 Возвращает list.count == 0
```

<a id="sym-279483"></a>

## iree_async_span_retain_region

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 184 · function

```
void iree_async_span_retain_region(iree_async_span_t span)
```

AST · строки 184–186

```
185 Если (span.region)
185   Вызывает iree_async_region_retain(span.region)
```

<a id="sym-279484"></a>

## iree_async_span_release_region

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 190 · function

```
void iree_async_span_release_region(iree_async_span_t span)
```

Передаёт управление iree_async_region_release с аргументами span.region. Сам вызов записан как отдельная инструкция.

AST · строки 190–192

```
191 Вызывает iree_async_region_release(span.region)
```

<a id="sym-279485"></a>

## iree_async_span_list_retain_regions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 195 · function

```
void iree_async_span_list_retain_regions(iree_async_span_list_t list)
```

AST · строки 195–200

```
197 Цикл — for (iree_host_size_t i = 0; i < list.count; ++i)
198   Вызывает iree_async_span_retain_region(list.values[i])
```

<a id="sym-279486"></a>

## iree_async_span_list_release_regions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/span.h, строка 203 · function

```
void iree_async_span_list_release_regions(iree_async_span_list_t list)
```

AST · строки 203–208

```
205 Цикл — for (iree_host_size_t i = 0; i < list.count; ++i)
206   Вызывает iree_async_span_release_region(list.values[i])
```

<a id="sym-279487"></a>

## iree_async_buffer_registration_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/types.h, строка 84 · function

```
void iree_async_buffer_registration_state_initialize(iree_async_buffer_registration_state_t * state)
```

Выполняет присваивание state->head из NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в state->head значение NULL
```

<a id="sym-279488"></a>

## iree_async_buffer_registration_state_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/types.h, строка 91 · function

```
void iree_async_buffer_registration_state_deinitialize(iree_async_buffer_registration_state_t * state)
```

AST · строки 91–100

```
93 Объявляет — iree_async_buffer_registration_entry_t* entry = state->head;
94 Цикл с условием — while (entry)
95   Объявляет — iree_async_buffer_registration_entry_t* next = entry->next;
96   Вызывает entry->cleanup_fn(entry, entry->proactor)
97   Записывает в entry значение next
99 Записывает в state->head значение NULL
```

<a id="sym-279489"></a>

## iree_async_buffer_registration_state_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/types.h, строка 103 · function

```
bool iree_async_buffer_registration_state_is_empty(const iree_async_buffer_registration_state_t * state)
```

Результат определяет оператор == для левого операнда state->head и правого операнда NULL.

AST · строки 103–106

```
105 Возвращает state->head == NULL
```

<a id="sym-279490"></a>

## iree_async_buffer_registration_state_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/types.h, строка 110 · function

```
void iree_async_buffer_registration_state_add(iree_async_buffer_registration_state_t * state,iree_async_buffer_registration_entry_t * entry)
```

AST · строки 110–115

```
113 Записывает в entry->next значение state->head
114 Записывает в state->head значение entry
```

<a id="sym-279491"></a>

## iree_async_buffer_registration_state_remove

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/types.h, строка 119 · function

```
void iree_async_buffer_registration_state_remove(iree_async_buffer_registration_state_t * state,iree_async_buffer_registration_entry_t * entry)
```

AST · строки 119–131

```
122 Объявляет — iree_async_buffer_registration_entry_t** current = &state->head;
123 Цикл с условием — while (*current)
124   Если (*current == entry)
125     Записывает в *current значение entry->next
126     Записывает в entry->next значение NULL
127     Завершает вызов без значения
129   Записывает в current значение &(*current)->next
```

<a id="sym-279492"></a>

## iree_async_buffer_registration_state_find

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/types.h, строка 136 · function

```
iree_async_buffer_registration_entry_t * iree_async_buffer_registration_state_find(const iree_async_buffer_registration_state_t * state,const iree_async_proactor_t * proactor)
```

AST · строки 136–145

```
139 Объявляет — iree_async_buffer_registration_entry_t* entry = state->head;
140 Цикл с условием — while (entry)
141   Если (entry->proactor == proactor)
141     Возвращает entry
142   Записывает в entry значение entry->next
144 Возвращает NULL
```

<a id="sym-279493"></a>

## iree_async_posix_completion_pool_initialize_with_storage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/completion_pool.h, строка 41 · prototype

```
void iree_async_posix_completion_pool_initialize_with_storage(iree_host_size_t capacity,iree_async_posix_completion_t * entries,iree_async_posix_completion_pool_t * out_pool)
```

Комментарий исходника

```
Initializes a completion pool using externally-provided entry storage.
|entries| must point to |capacity| entries of storage that outlives the pool.
The pool does NOT free the entries on deinitialize (caller manages storage).
Use this when embedding pool entries in a larger allocation.
```

<a id="sym-279494"></a>

## iree_async_posix_completion_pool_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/completion_pool.h, строка 47 · prototype

```
void iree_async_posix_completion_pool_deinitialize(iree_async_posix_completion_pool_t * pool)
```

Комментарий исходника

```
Deinitializes the pool. Frees storage only if it was internally allocated.
All entries must have been released back to the pool.
```

<a id="sym-279495"></a>

## iree_async_posix_completion_pool_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/completion_pool.h, строка 52 · prototype

```
iree_async_posix_completion_t * iree_async_posix_completion_pool_acquire(iree_async_posix_completion_pool_t * pool)
```

Комментарий исходника

```
Acquires a completion entry from the pool.
Returns NULL if the pool is exhausted (caller should handle backpressure).
```

<a id="sym-279496"></a>

## iree_async_posix_completion_pool_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/completion_pool.h, строка 56 · prototype

```
void iree_async_posix_completion_pool_release(iree_async_posix_completion_pool_t * pool,iree_async_posix_completion_t * completion)
```

Комментарий исходника

```
Releases a completion entry back to the pool.
```

<a id="sym-279497"></a>

## iree_async_continuation_list_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/continuation.h, строка 49 · function

```
iree_async_continuation_list_t iree_async_continuation_list_empty(void)
```

AST · строки 49–53

```
51 Объявляет — iree_async_continuation_list_t list = {NULL, 0, 0};
52 Возвращает list
```

<a id="sym-279498"></a>

## iree_async_make_continuation_list

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/continuation.h, строка 56 · function

```
iree_async_continuation_list_t iree_async_make_continuation_list(iree_async_operation_t ** operations,iree_host_size_t start,iree_host_size_t count)
```

AST · строки 56–61

```
59 Объявляет — iree_async_continuation_list_t list = {operations, start, count};
60 Возвращает list
```

<a id="sym-279499"></a>

## iree_async_continuation_list_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/continuation.h, строка 64 · function

```
bool iree_async_continuation_list_is_empty(const iree_async_continuation_list_t * list)
```

Результат определяет оператор == для левого операнда list->count и правого операнда 0.

AST · строки 64–67

```
66 Возвращает list->count == 0
```

<a id="sym-279500"></a>

## iree_async_continuation_dispatch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/continuation.h, строка 108 · prototype

```
iree_host_size_t iree_async_continuation_dispatch(iree_async_continuation_submit_fn_t submit_fn,void * submit_context,iree_async_continuation_list_t * continuations,iree_status_t status)
```

Комментарий исходника

```
Dispatches continuation operations based on the triggering operation's
result.

On success (|status| is OK):
Submits continuation operations via |submit_fn|. If submit fails, invokes
callbacks directly with the submit error.

On failure (|status| is not OK):
Invokes all continuation callbacks directly with CANCELLED.

IMPORTANT: This function does NOT consume |status|. The caller retains
ownership and must pass it to the triggering operation's completion callback.
Continuations receive fresh CANCELLED statuses, not the original error.

|submit_fn|: Backend's submit function.
|submit_context|: Context for submit_fn (typically proactor pointer).
|continuations|: List of continuations (count cleared before dispatch).
|status|: Result of the triggering operation (not consumed).

Returns the number of callbacks invoked directly (not via CQE). This is used
for completion counting on backends that track completions.

Thread-safety: Must be called from the proactor's poll thread.
```

<a id="sym-279501"></a>

## iree_intrusive_list_entry_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/intrusive_list.h, строка 51 · function

```
void iree_intrusive_list_entry_initialize(iree_intrusive_list_entry_t * entry)
```

AST · строки 51–55

```
53 Записывает в entry->next значение NULL
54 Записывает в entry->prev значение NULL
```

<a id="sym-279502"></a>

## iree_intrusive_list_entry_is_linked

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/intrusive_list.h, строка 58 · function

```
bool iree_intrusive_list_entry_is_linked(const iree_intrusive_list_entry_t * entry)
```

AST · строки 58–63

```
62 Возвращает entry->next != NULL || entry->prev != NULL
```

<a id="sym-279503"></a>

## iree_intrusive_list_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/intrusive_list.h, строка 75 · function

```
iree_intrusive_list_t iree_intrusive_list_empty(void)
```

AST · строки 75–78

```
76 Объявляет — iree_intrusive_list_t list = {NULL};
77 Возвращает list
```

<a id="sym-279504"></a>

## iree_intrusive_list_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/intrusive_list.h, строка 81 · function

```
bool iree_intrusive_list_is_empty(const iree_intrusive_list_t * list)
```

Результат определяет оператор == для левого операнда list->head и правого операнда NULL.

AST · строки 81–84

```
83 Возвращает list->head == NULL
```

<a id="sym-279505"></a>

## iree_intrusive_list_push_front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/intrusive_list.h, строка 92 · function

```
void iree_intrusive_list_push_front(iree_intrusive_list_t * list,iree_intrusive_list_entry_t * entry)
```

AST · строки 92–100

```
94 Записывает в entry->prev значение NULL
95 Записывает в entry->next значение list->head
96 Если (list->head)
97   Записывает в list->head->prev значение entry
99 Записывает в list->head значение entry
```

<a id="sym-279506"></a>

## iree_intrusive_list_remove

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/intrusive_list.h, строка 105 · function

```
void iree_intrusive_list_remove(iree_intrusive_list_t * list,iree_intrusive_list_entry_t * entry)
```

AST · строки 105–119

```
107 Если (entry->prev)
108   Записывает в entry->prev->next значение entry->next
109 Иначе
109   Если (list->head == entry)
111     Записывает в list->head значение entry->next
113 Если (entry->next)
114   Записывает в entry->next->prev значение entry->prev
117 Записывает в entry->next значение NULL
118 Записывает в entry->prev значение NULL
```

<a id="sym-279507"></a>

## iree_async_message_pool_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/message_pool.h, строка 60 · prototype

```
void iree_async_message_pool_initialize(iree_host_size_t capacity,iree_async_message_pool_entry_t * entries,iree_async_message_pool_t * out_pool)
```

Комментарий исходника

```
Initializes a message pool using externally-provided entry storage.
|entries| must point to |capacity| contiguous entries that outlive the pool.
All entries are pushed onto the free list, ready for use by send.
```

<a id="sym-279508"></a>

## iree_async_message_pool_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/message_pool.h, строка 66 · prototype

```
void iree_async_message_pool_deinitialize(iree_async_message_pool_t * pool)
```

Комментарий исходника

```
Deinitializes the pool. All entries must have been flushed and released
back to the pool before calling this.
```

<a id="sym-279509"></a>

## iree_async_message_pool_send

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/message_pool.h, строка 76 · prototype

```
iree_status_t iree_async_message_pool_send(iree_async_message_pool_t * pool,uint64_t message_data)
```

Комментарий исходника

```
Sends a message by acquiring an entry from the free list, writing
|message_data| into it, and pushing it onto the pending list.

Thread-safe: may be called from any thread concurrently. The caller must
wake the target proactor's poll thread after a successful send so that
the message is delivered promptly.

Returns IREE_STATUS_RESOURCE_EXHAUSTED if the pool has no free entries.
```

<a id="sym-279510"></a>

## iree_async_message_pool_flush

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/message_pool.h, строка 85 · prototype

```
iree_async_message_pool_entry_t * iree_async_message_pool_flush(iree_async_message_pool_t * pool)
```

Комментарий исходника

```
Flushes all pending messages from the pool in approximate FIFO order.
Returns the head of the flushed entry list, or NULL if no messages were
pending. The caller owns the returned list and must release each entry
back to the pool via iree_async_message_pool_release() after processing.

Single-consumer: must be called from the poll thread only.
```

<a id="sym-279511"></a>

## iree_async_message_pool_entry_next

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/message_pool.h, строка 90 · function

```
iree_async_message_pool_entry_t * iree_async_message_pool_entry_next(iree_async_message_pool_entry_t * entry)
```

AST · строки 90–94

```
91 Объявляет — iree_atomic_slist_entry_t* next = entry->slist_entry.next;
92 Если (!next)
92   Возвращает NULL
93 Возвращает (iree_async_message_pool_entry_t*)next
```

<a id="sym-279512"></a>

## iree_async_message_pool_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/message_pool.h, строка 98 · prototype

```
void iree_async_message_pool_release(iree_async_message_pool_t * pool,iree_async_message_pool_entry_t * entry)
```

Комментарий исходника

```
Releases an entry back to the pool's free list after the caller has
finished processing it. The entry must have come from a prior flush.
```

<a id="sym-279513"></a>

## iree_async_operation_pool_options_default

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/operation_pool.h, строка 98 · function

```
iree_async_operation_pool_options_t iree_async_operation_pool_options_default(void)
```

AST · строки 98–101

```
99 Объявляет — iree_async_operation_pool_options_t options = {0};
100 Возвращает options
```

<a id="sym-279514"></a>

## iree_async_operation_pool_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/operation_pool.h, строка 106 · prototype

```
iree_status_t iree_async_operation_pool_allocate(iree_async_operation_pool_options_t options,iree_allocator_t allocator,iree_async_operation_pool_t ** out_pool)
```

Комментарий исходника

```
Allocates an operation pool with the given options.
The pool allocates operation structs from |allocator| as needed and
maintains freelists for reuse.
```

<a id="sym-279515"></a>

## iree_async_operation_pool_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/operation_pool.h, строка 114 · prototype

```
void iree_async_operation_pool_free(iree_async_operation_pool_t * pool)
```

Комментарий исходника

```
Frees an operation pool, releasing all cached operation structs.
All operations must have been released back to the pool (or their memory
ownership transferred elsewhere) before calling this. Operations still
in-flight will leak.
```

<a id="sym-279516"></a>

## iree_async_operation_pool_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/operation_pool.h, строка 134 · prototype

```
iree_status_t iree_async_operation_pool_acquire(iree_async_operation_pool_t * pool,iree_host_size_t size,iree_async_operation_t ** out_operation)
```

Комментарий исходника

```
Acquires an operation of at least |size| bytes from the pool.
The returned operation is zeroed and ready to fill. The base operation
fields are NOT pre-initialized; the caller must set type, completion_fn,
user_data, and flags before submitting.

Set operation->pool = pool for automatic release after the final callback.

Returns from the freelist if available (O(1)), otherwise allocates from
a new or existing block.

For fixed-size operations, use sizeof(subtype):
acquire(pool, sizeof(iree_async_socket_recv_operation_t), &op);

For variable-size operations, compute size with the _size() helper:
iree_host_size_t size = 0;
IREE_RETURN_IF_ERROR(
iree_async_sequence_operation_size(step_count, &size));
acquire(pool, size, &op);
```

<a id="sym-279517"></a>

## iree_async_operation_pool_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/operation_pool.h, строка 146 · prototype

```
void iree_async_operation_pool_release(iree_async_operation_pool_t * pool,iree_async_operation_t * operation)
```

Комментарий исходника

```
Releases an operation back to the pool for reuse.
The operation is returned to the freelist for its size class. The caller
must not access the operation after this call.

This is called automatically by the proactor after the final completion
callback if operation->pool is set. Manual calls are needed only when
the pool field is NULL or when an operation is being abandoned without
submission (e.g., error during setup after acquire).
```

<a id="sym-279518"></a>

## iree_async_operation_pool_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/operation_pool.h, строка 151 · prototype

```
iree_host_size_t iree_async_operation_pool_trim(iree_async_operation_pool_t * pool,iree_host_size_t max_to_trim)
```

Комментарий исходника

```
Trims the pool by releasing cached operations back to the allocator.
Currently a no-op (deferred implementation). Returns 0.
```

<a id="sym-279519"></a>

## iree_async_proactor_thread_options_default

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/proactor_thread.h, строка 72 · function

```
iree_async_proactor_thread_options_t iree_async_proactor_thread_options_default(void)
```

AST · строки 72–75

```
73 Объявляет — iree_async_proactor_thread_options_t options = {0};
74 Возвращает options
```

<a id="sym-279520"></a>

## iree_async_proactor_thread_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/proactor_thread.h, строка 133 · prototype

```
iree_status_t iree_async_proactor_thread_create(iree_async_proactor_t * proactor,iree_async_proactor_thread_options_t options,iree_allocator_t allocator,iree_async_proactor_thread_t ** out_thread)
```

Комментарий исходника

```
Creates a proactor thread that polls |proactor| in a loop.
The thread starts immediately after creation. |proactor| is retained for
the lifetime of the thread.
```

<a id="sym-279521"></a>

## iree_async_proactor_thread_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/proactor_thread.h, строка 139 · prototype

```
void iree_async_proactor_thread_retain(iree_async_proactor_thread_t * thread)
```

Комментарий исходника

```
Retains a reference to the proactor thread.
```

<a id="sym-279522"></a>

## iree_async_proactor_thread_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/proactor_thread.h, строка 144 · prototype

```
void iree_async_proactor_thread_release(iree_async_proactor_thread_t * thread)
```

Комментарий исходника

```
Releases a reference to the proactor thread. When the count reaches zero,
the thread must already be stopped (join must have returned). Releases the
retained proactor reference and frees the thread.
```

<a id="sym-279523"></a>

## iree_async_proactor_thread_request_stop

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/proactor_thread.h, строка 153 · prototype

```
void iree_async_proactor_thread_request_stop(iree_async_proactor_thread_t * thread)
```

Комментарий исходника

```
Requests the thread to stop after completing its current poll iteration.
Non-blocking: sets an internal flag and calls wake() on the proactor so
the thread sees the flag promptly even if poll() was blocking.

After this call, the thread will exit its poll loop. Pending operations
already in-flight may still complete (their callbacks will fire before the
thread exits).
```

<a id="sym-279524"></a>

## iree_async_proactor_thread_join

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/proactor_thread.h, строка 164 · prototype

```
iree_status_t iree_async_proactor_thread_join(iree_async_proactor_thread_t * thread,iree_duration_t timeout)
```

Комментарий исходника

```
Blocks the calling thread until the proactor thread exits.
Returns OK if the thread exited cleanly (either no work remaining or stop
requested). Returns IREE_STATUS_DEADLINE_EXCEEDED if |timeout| expires
before the thread exits.

Must not be called from the proactor thread itself (deadlock). After this
returns OK, the thread is guaranteed to have exited and no more callbacks
will fire from it.
```

<a id="sym-279525"></a>

## iree_async_proactor_thread_consume_status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/proactor_thread.h, строка 175 · prototype

```
iree_status_t iree_async_proactor_thread_consume_status(iree_async_proactor_thread_t * thread)
```

Комментарий исходника

```
Retrieves and clears the stored failure status.
If the thread stopped due to a fatal proactor error, returns that error
(ownership transfers to caller). If the thread stopped normally (via
request_stop or natural completion), returns iree_ok_status().

May only be called after join() returns. Calling before join is undefined.
Calling multiple times is safe: first call gets the error, subsequent calls
return OK.
```

<a id="sym-279526"></a>

## iree_async_posix_ready_pool_initialize_with_storage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/ready_pool.h, строка 41 · prototype

```
void iree_async_posix_ready_pool_initialize_with_storage(iree_host_size_t capacity,iree_async_posix_ready_op_t * entries,iree_async_posix_ready_pool_t * out_pool)
```

Комментарий исходника

```
Initializes a ready pool using externally-provided entry storage.
|entries| must point to |capacity| entries of storage that outlives the pool.
The pool does NOT free the entries on deinitialize (caller manages storage).
Use this when embedding pool entries in a larger allocation.
```

<a id="sym-279527"></a>

## iree_async_posix_ready_pool_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/ready_pool.h, строка 46 · prototype

```
void iree_async_posix_ready_pool_deinitialize(iree_async_posix_ready_pool_t * pool)
```

Комментарий исходника

```
Deinitializes the pool. Frees storage only if it was internally allocated.
```

<a id="sym-279528"></a>

## iree_async_posix_ready_pool_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/ready_pool.h, строка 51 · prototype

```
iree_async_posix_ready_op_t * iree_async_posix_ready_pool_acquire(iree_async_posix_ready_pool_t * pool)
```

Комментарий исходника

```
Acquires a ready entry from the pool.
Returns NULL if the pool is exhausted.
```

<a id="sym-279529"></a>

## iree_async_posix_ready_pool_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/ready_pool.h, строка 55 · prototype

```
void iree_async_posix_ready_pool_release(iree_async_posix_ready_pool_t * pool,iree_async_posix_ready_op_t * ready_op)
```

Комментарий исходника

```
Releases a ready entry back to the pool.
```

<a id="sym-279530"></a>

## iree_async_sequence_submit_as_linked

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/sequence_emulation.h, строка 90 · prototype

```
iree_status_t iree_async_sequence_submit_as_linked(iree_async_proactor_t * proactor,iree_async_sequence_operation_t * sequence)
```

Комментарий исходника

```
Submits a sequence's steps as a linked batch through the proactor's normal
submit path. Sets IREE_ASYNC_OPERATION_FLAG_LINKED on steps[0..N-2] and
installs link trampolines on all steps that coordinate completion counting.

The vtable submit call re-enters the backend's submit function, but the
expanded steps are not SEQUENCE type and proceed through normal processing.

Zero-step sequences complete immediately: the base callback fires with OK
before this function returns.

The caller (backend submit path) must not touch the sequence or its steps
after this call. The link trampolines own them until the base callback fires.
```

<a id="sym-279531"></a>

## iree_async_sequence_emulator_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/sequence_emulation.h, строка 129 · function

```
void iree_async_sequence_emulator_initialize(iree_async_sequence_emulator_t * emulator,iree_async_proactor_t * proactor,iree_async_sequence_submit_fn_t submit_fn)
```

AST · строки 129–134

```
132 Записывает в emulator->proactor значение proactor
133 Записывает в emulator->submit_fn значение submit_fn
```

<a id="sym-279532"></a>

## iree_async_sequence_emulation_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/sequence_emulation.h, строка 149 · prototype

```
iree_status_t iree_async_sequence_emulation_begin(iree_async_sequence_emulator_t * emulator,iree_async_sequence_operation_t * sequence)
```

Комментарий исходника

```
Begins execution of a sequence operation via the emulation path.
Submits step 0 and sets up internal trampolines for step advancement.
The sequence's current_step is reset to 0.

The caller (backend submit path) must not touch the sequence or its steps
after this call — the emulator owns them until the base callback fires.

Zero-step sequences complete immediately: the base callback fires with OK
before this function returns.

Returns OK if step 0 was submitted successfully, or the submission error
if it failed (in which case the sequence's base callback fires with that
error before this function returns).
```

<a id="sym-279533"></a>

## iree_async_sequence_emulation_step_completed

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/sequence_emulation.h, строка 159 · prototype

```
void iree_async_sequence_emulation_step_completed(iree_async_sequence_emulator_t * emulator,iree_async_sequence_operation_t * sequence,iree_status_t step_status)
```

Комментарий исходника

```
Called by the emulator's internal trampolines when a step completes.
Advances the sequence to the next step, calling step_fn if present.

Backend code does NOT call this directly — it is invoked through the
completion callback trampolines that _begin() installs on each step.
This function is exposed in the header for testing purposes only.
```

<a id="sym-279534"></a>

## iree_async_sequence_cancel

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/sequence_emulation.h, строка 189 · prototype

```
iree_status_t iree_async_sequence_cancel(iree_async_proactor_t * proactor,iree_async_sequence_operation_t * sequence)
```

Комментарий исходника

```
Requests cancellation of an in-flight sequence operation.
Sets CANCEL_REQUESTED on the sequence's internal_flags and attempts to
cancel the current in-flight step via iree_async_proactor_cancel().

Always returns iree_ok_status(). The actual cancellation is asynchronous:
the CANCEL_REQUESTED flag guarantees both the LINK and emulation trampolines
will produce IREE_STATUS_CANCELLED as the sequence's final status, even if
the cancel-step call is a no-op (step completed between the flag-set and
the cancel submission).

For the LINK path: the link trampoline checks CANCEL_REQUESTED on each step
completion. If set and no prior error, it stashes CANCELLED so the final
base callback reports cancellation even when the cancel-step call raced
with natural completion.

For the emulation path: the trampoline checks CANCEL_REQUESTED both before
calling step_fn and again before submitting the next step, minimizing the
window for cancel-step races.

Thread-safe: may be called from any thread. The CANCEL_REQUESTED flag is
read by the poll-thread trampoline after the cancel-step barriers provide
ordering.
```

<a id="sym-279535"></a>

## iree_async_signal_claim_ownership

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/signal.h, строка 34 · prototype

```
iree_status_t iree_async_signal_claim_ownership(iree_async_proactor_t * proactor)
```

Комментарий исходника

```
Claims global signal ownership for |proactor|.

Only one proactor per process may own signal subscriptions at a time. The
first to call this function claims ownership. Subsequent calls from the same
proactor return OK; calls from different proactors return
FAILED_PRECONDITION.

When a proactor that owns signals is destroyed, it should call
iree_async_signal_release_ownership() to allow another proactor to claim
ownership. This supports sequential ownership transfers while preventing
concurrent ownership which would cause race conditions.

Thread-safe: Uses atomic compare-exchange.
```

<a id="sym-279536"></a>

## iree_async_signal_release_ownership

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/signal.h, строка 46 · prototype

```
void iree_async_signal_release_ownership(iree_async_proactor_t * proactor)
```

Комментарий исходника

```
Releases signal ownership for |proactor| if it is the current owner.

Call this when a proactor that was handling signals is being destroyed.
After this call, another proactor may claim ownership.

The goal is to prevent multiple CONCURRENT owners. Sequential ownership
(proactor A claims, destroys, then proactor B claims) is allowed.

Thread-safe: Uses atomic compare-exchange.
```

<a id="sym-279537"></a>

## iree_async_signal_dispatch_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/signal.h, строка 74 · function

```
void iree_async_signal_dispatch_state_initialize(iree_async_signal_dispatch_state_t * state)
```

AST · строки 74–78

```
76 Записывает в state->dispatching значение false
77 Записывает в state->pending_unsubscribes значение NULL
```

<a id="sym-279538"></a>

## iree_async_signal_subscription_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/signal.h, строка 82 · prototype

```
void iree_async_signal_subscription_initialize(iree_async_signal_subscription_t * subscription,iree_async_proactor_t * proactor,iree_async_signal_t signal,iree_async_signal_callback_t callback)
```

Комментарий исходника

```
Initializes a subscription with the given parameters.
Does NOT link it into any list; call link() separately.
```

<a id="sym-279539"></a>

## iree_async_signal_subscription_link

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/signal.h, строка 90 · prototype

```
void iree_async_signal_subscription_link(iree_async_signal_subscription_t ** head_ptr,iree_async_signal_subscription_t * subscription)
```

Комментарий исходника

```
Links |subscription| at the tail of the list headed by |*head_ptr|.
Updates |*head_ptr| if the list was empty.
|subscription| must not already be linked.
```

<a id="sym-279540"></a>

## iree_async_signal_subscription_unlink

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/signal.h, строка 98 · prototype

```
bool iree_async_signal_subscription_unlink(iree_async_signal_subscription_t ** head_ptr,iree_async_signal_subscription_t * subscription)
```

Комментарий исходника

```
Unlinks |subscription| from the list headed by |*head_ptr|.
Updates |*head_ptr| if the head was removed.
Returns true if the subscription was actually unlinked, false if it was
already unlinked or NULL.
```

<a id="sym-279541"></a>

## iree_async_signal_subscription_dispatch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/signal.h, строка 111 · prototype

```
iree_async_signal_subscription_t * iree_async_signal_subscription_dispatch(iree_async_signal_subscription_t * head,iree_async_signal_dispatch_state_t * dispatch_state,iree_async_signal_t signal)
```

Комментарий исходника

```
Dispatches |signal| to all subscriptions in the list headed by |head|.
Callbacks fire in registration order.

Uses |dispatch_state| for deferred unsubscribe handling: if a callback
unsubscribes itself or another subscription, the actual unlink is deferred
until dispatch completes. This prevents list corruption during iteration.

After all callbacks have fired, processes any pending unsubscribes. Returns
the list of subscriptions that were unsubscribed (caller should free them).
```

<a id="sym-279542"></a>

## iree_async_signal_subscription_defer_unsubscribe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/signal.h, строка 119 · prototype

```
void iree_async_signal_subscription_defer_unsubscribe(iree_async_signal_dispatch_state_t * dispatch_state,iree_async_signal_subscription_t * subscription)
```

Комментарий исходника

```
Marks |subscription| for deferred unsubscribe.
Call this from unsubscribe_signal when dispatch_state->dispatching is true.
Sets callback.fn to NULL to prevent future invocations.
```

<a id="sym-279543"></a>

## iree_async_signal_to_posix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/signal.h, строка 131 · prototype

```
int iree_async_signal_to_posix(iree_async_signal_t signal)
```

Комментарий исходника

```
Converts an IREE signal enum to the corresponding POSIX signal number.
Returns 0 for IREE_ASYNC_SIGNAL_NONE or invalid signals.
```

<a id="sym-279544"></a>

## iree_async_signal_from_posix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/signal.h, строка 135 · prototype

```
iree_async_signal_t iree_async_signal_from_posix(int signo)
```

Комментарий исходника

```
Converts a POSIX signal number to the corresponding IREE signal enum.
Returns IREE_ASYNC_SIGNAL_NONE for unknown signals.
```

<a id="sym-279545"></a>

## iree_async_signal_build_sigset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/signal.h, строка 139 · prototype

```
void iree_async_signal_build_sigset(sigset_t * mask)
```

Комментарий исходника

```
Builds a sigset_t containing all signals that IREE handles.
This is used by signalfd and pthread_sigmask.
```

<a id="sym-279546"></a>

## iree::async::cts::BackendName::operator ()

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 58 · function

```
std::string iree::async::cts::BackendName::operator ()(const::testing::TestParamInfo<BackendInfo> & info) const
```

AST · строки 58–61

```
60 Возвращает info.param.name
```

<a id="sym-279547"></a>

## iree::async::cts::CompletionTracker::CompletionTracker

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 87 · prototype

```
iree::async::cts::CompletionTracker::CompletionTracker()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-279548"></a>

## iree::async::cts::CompletionTracker::~CompletionTracker

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 88 · function

```
iree::async::cts::CompletionTracker::~CompletionTracker()
```

Передаёт управление iree_status_ignore с аргументами last_status. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает iree_status_ignore(last_status)
```

<a id="sym-279549"></a>

## iree::async::cts::CompletionTracker::CompletionTracker

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 91 · prototype

```
iree::async::cts::CompletionTracker::CompletionTracker(const CompletionTracker &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-279550"></a>

## iree::async::cts::CompletionTracker::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 92 · prototype

```
CompletionTracker & iree::async::cts::CompletionTracker::operator =(const CompletionTracker &)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-279551"></a>

## iree::async::cts::CompletionTracker::ConsumeStatus

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 97 · function

```
iree_status_t iree::async::cts::CompletionTracker::ConsumeStatus()
```

AST · строки 97–101

```
98 Объявляет — iree_status_t result = last_status;
99 Записывает в last_status значение iree_ok_status()
100 Возвращает result
```

<a id="sym-279552"></a>

## iree::async::cts::CompletionTracker::Reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 106 · function

```
void iree::async::cts::CompletionTracker::Reset()
```

AST · строки 106–111

```
107 Записывает в last_status значение iree_status_ignore(last_status)
108 Записывает в call_count значение 0
109 Записывает в last_flags значение 0
110 Записывает в last_operation значение nullptr
```

<a id="sym-279553"></a>

## iree::async::cts::CompletionTracker::Callback

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 113 · function

```
void iree::async::cts::CompletionTracker::Callback(void * user_data,iree_async_operation_t * operation,iree_status_t status,iree_async_completion_flags_t flags)
```

AST · строки 113–123

```
116 Объявляет — auto* tracker = static_cast<CompletionTracker*>(user_data);
117 Операция — ++tracker->call_count
119 Записывает в tracker->last_status значение iree_status_ignore(tracker->last_status)
120 Записывает в tracker->last_status значение status
121 Записывает в tracker->last_flags значение flags
122 Записывает в tracker->last_operation значение operation
```

<a id="sym-279554"></a>

## iree::async::cts::CompletionLog::Entry::Entry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 138 · prototype

```
iree::async::cts::CompletionLog::Entry::Entry()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-279555"></a>

## iree::async::cts::CompletionLog::Entry::~Entry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 139 · function

```
iree::async::cts::CompletionLog::Entry::~Entry()
```

Передаёт управление iree_status_ignore с аргументами status. Сам вызов записан как отдельная инструкция.

AST · строки 139–139

```
139 Вызывает iree_status_ignore(status)
```

<a id="sym-279556"></a>

## iree::async::cts::CompletionLog::Entry::Entry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 142 · prototype

```
iree::async::cts::CompletionLog::Entry::Entry(const Entry &)
```

Явное объявление · строки 142–142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-279557"></a>

## iree::async::cts::CompletionLog::Entry::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 143 · prototype

```
Entry & iree::async::cts::CompletionLog::Entry::operator =(const Entry &)
```

Явное объявление · строки 143–143

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-279558"></a>

## iree::async::cts::CompletionLog::Entry::Entry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 146 · function

```
iree::async::cts::CompletionLog::Entry::Entry(Entry && other)
```

AST · строки 146–151

```
147 Инициализирует — : status(other.status), flags(other.flags), bytes_transferred(other.bytes_transferred)
150 Записывает в other.status значение iree_ok_status()
```

<a id="sym-279559"></a>

## iree::async::cts::CompletionLog::Entry::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 152 · function

```
Entry & iree::async::cts::CompletionLog::Entry::operator =(Entry && other)
```

Границы Ctags · строки 152–161

```
153 Если (this != &other)
154   Записывает в status значение iree_status_ignore(status)
155   Записывает в status значение other.status
156   Записывает в flags значение other.flags
157   Записывает в bytes_transferred значение other.bytes_transferred
158   Записывает в other.status значение iree_ok_status()
160 Возвращает *this
```

<a id="sym-279560"></a>

## iree::async::cts::CompletionLog::ConsumeStatus

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 167 · function

```
iree_status_t iree::async::cts::CompletionLog::ConsumeStatus(size_t index)
```

AST с фрагментами · строки 167–177

```
168 Если (index >= entries.size())
169   Возвращает iree_make_status(IREE_STATUS_OUT_OF_RANGE, "completion log index %" PRIu64 " out of range (size=%" PRIu64 ")", (uint64_t)index, (uint64_t)entries.size())
174 Объявляет — iree_status_t result = entries[index].status;
175 Записывает в entries[index].status значение iree_ok_status()
176 Возвращает result
```

<a id="sym-279561"></a>

## iree::async::cts::CompletionLog::Callback

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 179 · function

```
void iree::async::cts::CompletionLog::Callback(void * user_data,iree_async_operation_t * operation,iree_status_t status,iree_async_completion_flags_t flags)
```

AST · строки 179–191

```
182 Объявляет — auto* log = static_cast<CompletionLog*>(user_data);
183 Объявляет — Entry entry;
184 Записывает в entry.status значение status
185 Записывает в entry.flags значение flags
186 Записывает в entry.bytes_transferred значение 0
187 Вызывает log->entries.push_back(std::move(entry))
188 Если (!(flags & IREE_ASYNC_COMPLETION_FLAG_MORE))
189   Записывает в log->final_received значение true
```

<a id="sym-279562"></a>

## iree::async::cts::CtsTestBase::SetUp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 203 · function

```
void iree::async::cts::CtsTestBase::SetUp()
```

AST · строки 203–213

```
204 Объявляет — BackendInfo backend = this->GetParam();
205 Объявляет — auto result = backend.factory();
206 Если (!result.ok() && result.status().code() == iree::StatusCode::kUnavailable)
208   Операция — GTEST_SKIP() << "Backend '" << backend.name << "' unavailable on this system"
211 Вызывает IREE_ASSERT_OK_AND_ASSIGN(proactor_, std::move(result))
212 Записывает в capabilities_ значение iree_async_proactor_query_capabilities(proactor_)
```

<a id="sym-279563"></a>

## iree::async::cts::CtsTestBase::TearDown

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 215 · function

```
void iree::async::cts::CtsTestBase::TearDown()
```

AST · строки 215–225

```
216 Если (proactor_)
221   Вызывает DrainPending()
222   Вызывает iree_async_proactor_release(proactor_)
223   Записывает в proactor_ значение nullptr
```

<a id="sym-279564"></a>

## iree::async::cts::CtsTestBase::PollUntil

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 232 · function

```
void iree::async::cts::CtsTestBase::PollUntil(iree_host_size_t min_completions,iree_duration_t total_budget)
```

AST · строки 232–253

```
234 Объявляет — iree_host_size_t total = 0;
236 Объявляет — iree_time_t deadline_ns = iree_time_now() + total_budget;
237 Объявляет — iree_timeout_t timeout = iree_make_deadline(deadline_ns);
238 Цикл с условием — while (total < min_completions)
239   Если (iree_time_now() >= deadline_ns)
239     Выходит из ближайшего цикла или switch — break;
240   Объявляет — iree_host_size_t completed = 0;
241   Объявляет — iree_status_t status = iree_async_proactor_poll(proactor_, timeout, &completed);
243   Если (!iree_status_is_deadline_exceeded(status))
244     Вызывает IREE_ASSERT_OK(status)
245   Иначе
246     Вызывает iree_status_ignore(status)
248   Обновляет total операцией += с completed
250 Операция — ASSERT_GE(total, min_completions) << "Expected at least " << min_completions << " completions but got " << total << " within budget of " << total_budget << " ns"
```

<a id="sym-279565"></a>

## iree::async::cts::CtsTestBase::PollOnce

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 256 · function

```
void iree::async::cts::CtsTestBase::PollOnce()
```

AST · строки 256–265

```
257 Объявляет — iree_host_size_t completed = 0;
258 Объявляет — iree_status_t status = iree_async_proactor_poll( proactor_, iree_make_timeout_ms(100), &completed);
260 Если (iree_status_is_deadline_exceeded(status))
261   Вызывает iree_status_ignore(status)
262 Иначе
263   Вызывает IREE_ASSERT_OK(status)
```

<a id="sym-279566"></a>

## iree::async::cts::CtsTestBase::DrainPending

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 274 · function

```
void iree::async::cts::CtsTestBase::DrainPending(iree_duration_t budget=100* 1000000ll)
```

AST · строки 274–290

```
275 Объявляет — iree_time_t deadline_ns = iree_time_now() + budget;
276 Цикл — for (;;)
277   Если (iree_time_now() >= deadline_ns)
277     Выходит из ближайшего цикла или switch — break;
278   Объявляет — iree_host_size_t completed = 0;
279   Объявляет — iree_status_t status = iree_async_proactor_poll( proactor_, iree_immediate_timeout(), &completed);
281   Если (iree_status_is_deadline_exceeded(status))
282     Вызывает iree_status_ignore(status)
283     Выходит из ближайшего цикла или switch — break;
284   Иначе
284     Если (!iree_status_is_ok(status))
285       Вызывает iree_status_ignore(status)
286       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-279567"></a>

## iree::async::cts::CtsTestBase::CreateListener

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 295 · function

```
iree_async_socket_t * iree::async::cts::CtsTestBase::CreateListener(iree_async_address_t * out_address)
```

Возвращает результат CreateListenerWithOptions с аргументами out_address, IREE_ASYNC_SOCKET_OPTION_REUSE_ADDR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
296 Возвращает CreateListenerWithOptions(out_address, IREE_ASYNC_SOCKET_OPTION_REUSE_ADDR)
```

<a id="sym-279568"></a>

## iree::async::cts::CtsTestBase::CreateListenerWithOptions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 303 · function

```
iree_async_socket_t * iree::async::cts::CtsTestBase::CreateListenerWithOptions(iree_async_address_t * out_address,iree_async_socket_options_t options)
```

AST · строки 303–316

```
305 Объявляет — iree_async_socket_t* listener = nullptr;
306 Вызывает IREE_CHECK_OK(iree_async_socket_create( proactor_, IREE_ASYNC_SOCKET_TYPE_TCP, options | IREE_ASYNC_SOCKET_OPTION_REUSE_ADDR, &listener))
309 Объявляет — iree_async_address_t bind_address;
310 Вызывает IREE_CHECK_OK(iree_async_address_from_ipv4( iree_make_cstring_view("127.0.0.1"), 0, &bind_address))
312 Вызывает IREE_CHECK_OK(iree_async_socket_bind(listener, &bind_address))
313 Вызывает IREE_CHECK_OK(iree_async_socket_listen(listener, /*backlog=*/16))
314 Вызывает IREE_CHECK_OK(iree_async_socket_query_local_address(listener, out_address))
315 Возвращает listener
```

<a id="sym-279569"></a>

## iree::async::cts::CtsTestBase::EstablishConnection

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 321 · function

```
void iree::async::cts::CtsTestBase::EstablishConnection(iree_async_socket_t ** out_client,iree_async_socket_t ** out_server,iree_async_socket_t ** out_listener)
```

Передаёт управление EstablishConnectionWithOptions с аргументами out_client, out_server, out_listener, IREE_ASYNC_SOCKET_OPTION_NO_DELAY, IREE_ASYNC_SOCKET_OPTION_NONE. Сам вызов записан как отдельная инструкция.

AST · строки 321–327

```
324 Вызывает EstablishConnectionWithOptions(out_client, out_server, out_listener, IREE_ASYNC_SOCKET_OPTION_NO_DELAY, IREE_ASYNC_SOCKET_OPTION_NONE)
```

<a id="sym-279570"></a>

## iree::async::cts::CtsTestBase::EstablishConnectionWithOptions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/async/util/test_base.h, строка 333 · function

```
void iree::async::cts::CtsTestBase::EstablishConnectionWithOptions(iree_async_socket_t ** out_client,iree_async_socket_t ** out_server,iree_async_socket_t ** out_listener,iree_async_socket_options_t client_options,iree_async_socket_options_t listener_options)
```

AST · строки 333–362

```
338 Объявляет — iree_async_address_t listen_address;
339 Записывает в *out_listener значение CreateListenerWithOptions(&listen_address, listener_options)
342 Объявляет — iree_async_socket_accept_operation_t accept_op;
343 Объявляет — CompletionTracker accept_tracker;
344 Вызывает InitAcceptOperation(&accept_op, *out_listener, CompletionTracker::Callback, &accept_tracker)
346 Вызывает IREE_ASSERT_OK(iree_async_proactor_submit_one(proactor_, &accept_op.base))
348 Вызывает IREE_ASSERT_OK(iree_async_socket_create( proactor_, IREE_ASYNC_SOCKET_TYPE_TCP, client_options, out_client))
351 Объявляет — iree_async_socket_connect_operation_t connect_op;
352 Объявляет — CompletionTracker connect_tracker;
353 Вызывает InitConnectOperation(&connect_op, *out_client, listen_address, CompletionTracker::Callback, &connect_tracker)
355 Вызывает IREE_ASSERT_OK(iree_async_proactor_submit_one(proactor_, &connect_op.base))
357 Вызывает PollUntil(/*min_completions=*/2, /*total_budget=*/iree_make_duration_ms(5000))
360 Вызывает ASSERT_NE(accept_op.accepted_socket, nullptr)
361 Записывает в *out_server значение accept_op.accepted_socket
```

<a id="sym-279571"></a>

## iree_host_align

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 88 · function

```
iree_host_size_t iree_host_align(iree_host_size_t value,iree_host_size_t alignment)
```

AST · строки 88–91

```
90 Возвращает (value + (alignment - 1)) & ~(alignment - 1)
```

<a id="sym-279572"></a>

## iree_host_size_is_power_of_two

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 94 · function

```
bool iree_host_size_is_power_of_two(iree_host_size_t value)
```

AST · строки 94–96

```
95 Возвращает (value != 0) && ((value & (value - 1)) == 0)
```

<a id="sym-279573"></a>

## iree_host_size_is_valid_alignment

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 100 · function

```
bool iree_host_size_is_valid_alignment(iree_host_size_t alignment)
```

AST · строки 100–103

```
102 Возвращает alignment == 0 || iree_host_size_is_power_of_two(alignment)
```

<a id="sym-279574"></a>

## iree_host_size_has_alignment

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 106 · function

```
bool iree_host_size_has_alignment(iree_host_size_t value,iree_host_size_t alignment)
```

AST · строки 106–109

```
108 Возвращает iree_host_align(value, alignment) == value
```

<a id="sym-279575"></a>

## iree_host_size_next_power_of_two

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 114 · function

```
iree_host_size_t iree_host_size_next_power_of_two(iree_host_size_t value)
```

AST · строки 114–132

```
116 Если (value <= 1)
116   Возвращает 1
119 Если (value > ((~(iree_host_size_t)0) >> 1) + 1)
120   Возвращает ~(iree_host_size_t)0
122 Операция — value--
123 Обновляет value операцией |= с value >> 1
124 Обновляет value операцией |= с value >> 2
125 Обновляет value операцией |= с value >> 4
126 Обновляет value операцией |= с value >> 8
127 Обновляет value операцией |= с value >> 16
128 Если (sizeof(iree_host_size_t) == 8)
129   Обновляет value операцией |= с value >> 32
131 Возвращает value + 1
```

<a id="sym-279576"></a>

## iree_device_align

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 136 · function

```
iree_device_size_t iree_device_align(iree_device_size_t value,iree_device_size_t alignment)
```

AST · строки 136–139

```
138 Возвращает (value + (alignment - 1)) & ~(alignment - 1)
```

<a id="sym-279577"></a>

## iree_device_size_is_power_of_two

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 142 · function

```
bool iree_device_size_is_power_of_two(iree_device_size_t value)
```

AST · строки 142–144

```
143 Возвращает (value != 0) && ((value & (value - 1)) == 0)
```

<a id="sym-279578"></a>

## iree_device_size_is_valid_alignment

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 148 · function

```
bool iree_device_size_is_valid_alignment(iree_device_size_t alignment)
```

AST · строки 148–151

```
150 Возвращает alignment == 0 || iree_device_size_is_power_of_two(alignment)
```

<a id="sym-279579"></a>

## iree_device_size_has_alignment

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 154 · function

```
bool iree_device_size_has_alignment(iree_device_size_t value,iree_device_size_t alignment)
```

AST · строки 154–157

```
156 Возвращает iree_device_align(value, alignment) == value
```

<a id="sym-279580"></a>

## iree_device_size_next_power_of_two

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 162 · function

```
iree_device_size_t iree_device_size_next_power_of_two(iree_device_size_t value)
```

AST · строки 162–180

```
164 Если (value <= 1)
164   Возвращает 1
167 Если (value > ((~(iree_device_size_t)0) >> 1) + 1)
168   Возвращает ~(iree_device_size_t)0
170 Операция — value--
171 Обновляет value операцией |= с value >> 1
172 Обновляет value операцией |= с value >> 2
173 Обновляет value операцией |= с value >> 4
174 Обновляет value операцией |= с value >> 8
175 Обновляет value операцией |= с value >> 16
176 Если (sizeof(iree_device_size_t) == 8)
177   Обновляет value операцией |= с value >> 32
179 Возвращает value + 1
```

<a id="sym-279581"></a>

## iree_is_power_of_two_uint64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 183 · function

```
bool iree_is_power_of_two_uint64(uint64_t value)
```

AST · строки 183–185

```
184 Возвращает (value != 0) && ((value & (value - 1)) == 0)
```

<a id="sym-279582"></a>

## iree_align_uint64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 193 · function

```
uint64_t iree_align_uint64(uint64_t value,uint64_t alignment)
```

AST · строки 193–195

```
194 Возвращает (value + (alignment - 1)) & ~(alignment - 1)
```

<a id="sym-279583"></a>

## iree_host_size_ceil_div

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 212 · function

```
iree_host_size_t iree_host_size_ceil_div(iree_host_size_t lhs,iree_host_size_t rhs)
```

AST · строки 212–217

```
214 Возвращает ((lhs != 0) && (lhs > 0) == (rhs > 0)) ? ((lhs + ((rhs > 0) ? -1 : 1)) / rhs) + 1 : -(-lhs / rhs)
```

<a id="sym-279584"></a>

## iree_host_size_floor_div

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 220 · function

```
iree_host_size_t iree_host_size_floor_div(iree_host_size_t lhs,iree_host_size_t rhs)
```

AST · строки 220–225

```
222 Возвращает ((lhs != 0) && ((lhs < 0) != (rhs < 0))) ? -((-lhs + ((rhs < 0) ? 1 : -1)) / rhs) - 1 : lhs / rhs
```

<a id="sym-279585"></a>

## iree_device_size_ceil_div

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 228 · function

```
iree_device_size_t iree_device_size_ceil_div(iree_device_size_t lhs,iree_device_size_t rhs)
```

AST · строки 228–233

```
230 Возвращает ((lhs != 0) && (lhs > 0) == (rhs > 0)) ? ((lhs + ((rhs > 0) ? -1 : 1)) / rhs) + 1 : -(-lhs / rhs)
```

<a id="sym-279586"></a>

## iree_device_size_floor_div

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 236 · function

```
iree_device_size_t iree_device_size_floor_div(iree_device_size_t lhs,iree_device_size_t rhs)
```

AST · строки 236–241

```
238 Возвращает ((lhs != 0) && ((lhs < 0) != (rhs < 0))) ? -((-lhs + ((rhs < 0) ? 1 : -1)) / rhs) - 1 : lhs / rhs
```

<a id="sym-279587"></a>

## iree_device_size_gcd

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 250 · function

```
iree_device_size_t iree_device_size_gcd(iree_device_size_t a,iree_device_size_t b)
```

AST · строки 250–254

```
252 Если (b == 0)
252   Возвращает a
253 Возвращает iree_device_size_gcd(b, a % b)
```

<a id="sym-279588"></a>

## iree_device_size_lcm

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 264 · function

```
iree_device_size_t iree_device_size_lcm(iree_device_size_t a,iree_device_size_t b)
```

AST · строки 264–267

```
266 Возвращает a * (b / iree_device_size_gcd(a, b))
```

<a id="sym-279589"></a>

## iree_page_align_start

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 293 · function

```
uintptr_t iree_page_align_start(uintptr_t addr,iree_host_size_t page_alignment)
```

AST · строки 293–296

```
295 Возвращает addr & (~(page_alignment - 1))
```

<a id="sym-279590"></a>

## iree_page_align_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 299 · function

```
uintptr_t iree_page_align_end(uintptr_t addr,iree_host_size_t page_alignment)
```

AST · строки 299–302

```
301 Возвращает iree_page_align_start(addr + (page_alignment - 1), page_alignment)
```

<a id="sym-279591"></a>

## iree_page_range_union

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 305 · function

```
iree_page_range_t iree_page_range_union(const iree_page_range_t a,const iree_page_range_t b)
```

AST · строки 305–313

```
307 Объявляет — iree_host_size_t start = iree_min(a.offset, b.offset);
308 Объявляет — iree_host_size_t end = iree_max(a.offset + a.length, b.offset + b.length);
309 Объявляет — iree_page_range_t page_range = {0};
310 Записывает в page_range.offset значение start
311 Записывает в page_range.length значение end - start
312 Возвращает page_range
```

<a id="sym-279592"></a>

## iree_align_byte_range_to_pages

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 316 · function

```
iree_page_range_t iree_align_byte_range_to_pages(const iree_byte_range_t byte_range,iree_host_size_t page_alignment)
```

AST · строки 316–322

```
318 Объявляет — iree_page_range_t page_range = {0};
319 Записывает в page_range.offset значение iree_host_align(byte_range.offset, page_alignment)
320 Записывает в page_range.length значение iree_host_align(byte_range.length, page_alignment)
321 Возвращает page_range
```

<a id="sym-279593"></a>

## iree_page_align_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 327 · function

```
void iree_page_align_range(void * base_address,iree_byte_range_t range,iree_host_size_t page_alignment,void ** out_start_address,iree_host_size_t * out_aligned_length)
```

AST · строки 327–339

```
332 Объявляет — void* range_start = (void*)iree_page_align_start( (uintptr_t)base_address + range.offset, page_alignment);
334 Объявляет — void* range_end = (void*)iree_page_align_end( (uintptr_t)base_address + range.offset + range.length, page_alignment);
336 Записывает в *out_start_address значение range_start
337 Записывает в *out_aligned_length значение (iree_host_size_t)range_end - (iree_host_size_t)range_start
```

<a id="sym-279594"></a>

## iree_unaligned_load_le_u8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 384 · function

```
uint8_t iree_unaligned_load_le_u8(const uint8_t * ptr)
```

AST · строки 384–386

```
385 Возвращает *ptr
```

<a id="sym-279595"></a>

## iree_unaligned_store_le_u8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 388 · function

```
void iree_unaligned_store_le_u8(uint8_t * ptr,uint8_t value)
```

AST · строки 388–390

```
389 Записывает в *ptr значение value
```

<a id="sym-279596"></a>

## iree_unaligned_load_le_u16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 410 · function

```
uint16_t iree_unaligned_load_le_u16(const uint16_t * ptr)
```

AST · строки 410–414

```
411 Объявляет — uint16_t value;
412 Вызывает memcpy(&value, (const char*)ptr, sizeof(value))
413 Возвращает value
```

<a id="sym-279597"></a>

## iree_unaligned_store_le_u16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 416 · function

```
void iree_unaligned_store_le_u16(uint16_t * ptr,uint16_t value)
```

AST · строки 416–418

```
417 Вызывает memcpy((char*)ptr, &value, sizeof(value))
```

<a id="sym-279598"></a>

## iree_unaligned_load_le_u32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 438 · function

```
uint32_t iree_unaligned_load_le_u32(const uint32_t * ptr)
```

AST · строки 438–442

```
439 Объявляет — uint32_t value;
440 Вызывает memcpy(&value, (const char*)ptr, sizeof(value))
441 Возвращает value
```

<a id="sym-279599"></a>

## iree_unaligned_load_le_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 443 · function

```
float iree_unaligned_load_le_f32(const float * ptr)
```

AST · строки 443–447

```
444 Объявляет — float value;
445 Вызывает memcpy(&value, (const char*)ptr, sizeof(value))
446 Возвращает value
```

<a id="sym-279600"></a>

## iree_unaligned_store_le_u32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 449 · function

```
void iree_unaligned_store_le_u32(uint32_t * ptr,uint32_t value)
```

AST · строки 449–451

```
450 Вызывает memcpy((char*)ptr, &value, sizeof(value))
```

<a id="sym-279601"></a>

## iree_unaligned_store_le_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 452 · function

```
void iree_unaligned_store_le_f32(float * ptr,float value)
```

AST · строки 452–454

```
453 Вызывает memcpy((char*)ptr, &value, sizeof(value))
```

<a id="sym-279602"></a>

## iree_unaligned_load_le_u64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 476 · function

```
uint64_t iree_unaligned_load_le_u64(const uint64_t * ptr)
```

AST · строки 476–480

```
477 Объявляет — uint64_t value;
478 Вызывает memcpy(&value, (const char*)ptr, sizeof(value))
479 Возвращает value
```

<a id="sym-279603"></a>

## iree_unaligned_load_le_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 481 · function

```
double iree_unaligned_load_le_f64(const double * ptr)
```

AST · строки 481–485

```
482 Объявляет — double value;
483 Вызывает memcpy(&value, (const char*)ptr, sizeof(value))
484 Возвращает value
```

<a id="sym-279604"></a>

## iree_unaligned_store_le_u64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 487 · function

```
void iree_unaligned_store_le_u64(uint64_t * ptr,uint64_t value)
```

AST · строки 487–489

```
488 Вызывает memcpy((char*)ptr, &value, sizeof(value))
```

<a id="sym-279605"></a>

## iree_unaligned_store_le_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/alignment.h, строка 490 · function

```
void iree_unaligned_store_le_f64(double * ptr,double value)
```

AST · строки 490–492

```
491 Вызывает memcpy(&value, (char*)ptr, sizeof(value))
```

<a id="sym-279606"></a>

## iree_make_byte_span

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 54 · function

```
iree_byte_span_t iree_make_byte_span(void * data,iree_host_size_t data_length)
```

AST · строки 54–58

```
56 Объявляет — iree_byte_span_t v = {(uint8_t*)data, data_length};
57 Возвращает v
```

<a id="sym-279607"></a>

## iree_byte_span_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 60 · function

```
iree_byte_span_t iree_byte_span_empty()
```

AST · строки 60–63

```
61 Объявляет — iree_byte_span_t v = {NULL, 0};
62 Возвращает v
```

<a id="sym-279608"></a>

## iree_byte_span_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 65 · function

```
bool iree_byte_span_is_empty(iree_byte_span_t span)
```

AST · строки 65–67

```
66 Возвращает span.data == NULL || span.data_length == 0
```

<a id="sym-279609"></a>

## iree_make_const_byte_span

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 75 · function

```
iree_const_byte_span_t iree_make_const_byte_span(const void * data,iree_host_size_t data_length)
```

AST · строки 75–79

```
77 Объявляет — iree_const_byte_span_t v = {(const uint8_t*)data, data_length};
78 Возвращает v
```

<a id="sym-279610"></a>

## iree_const_byte_span_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 81 · function

```
iree_const_byte_span_t iree_const_byte_span_empty()
```

AST · строки 81–84

```
82 Объявляет — iree_const_byte_span_t v = {NULL, 0};
83 Возвращает v
```

<a id="sym-279611"></a>

## iree_const_byte_span_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 86 · function

```
bool iree_const_byte_span_is_empty(iree_const_byte_span_t span)
```

AST · строки 86–88

```
87 Возвращает span.data == NULL || span.data_length == 0
```

<a id="sym-279612"></a>

## iree_const_cast_byte_span

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 90 · function

```
iree_const_byte_span_t iree_const_cast_byte_span(iree_byte_span_t span)
```

Возвращает результат iree_make_const_byte_span с аргументами span.data, span.data_length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает iree_make_const_byte_span(span.data, span.data_length)
```

<a id="sym-279613"></a>

## iree_cast_const_byte_span

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 95 · function

```
iree_byte_span_t iree_cast_const_byte_span(iree_const_byte_span_t span)
```

AST · строки 95–98

```
97 Возвращает iree_make_byte_span((uint8_t*)span.data, span.data_length)
```

<a id="sym-279614"></a>

## iree_memcpy_stream_dst

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 102 · function

```
void iree_memcpy_stream_dst(void * IREE_RESTRICT dst,const void * IREE_RESTRICT src,iree_host_size_t size)
```

Передаёт управление memcpy с аргументами dst, src, size. Сам вызов записан как отдельная инструкция.

AST · строки 102–110

```
109 Вызывает memcpy(dst, src, size)
```

<a id="sym-279615"></a>

## iree_host_size_checked_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 119 · function

```
bool iree_host_size_checked_add(iree_host_size_t a,iree_host_size_t b,iree_host_size_t * out_result)
```

AST · строки 119–129

```
122 Ветка препроцессора — #if IREE_HAVE_BUILTIN(__builtin_add_overflow)
123   Возвращает !__builtin_add_overflow(a, b, out_result)
124   Ветка препроцессора — #else
125     Если (a > IREE_HOST_SIZE_MAX - b)
125       Возвращает false
126     Записывает в *out_result значение a + b
127     Возвращает true
```

<a id="sym-279616"></a>

## iree_host_size_checked_mul

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 134 · function

```
bool iree_host_size_checked_mul(iree_host_size_t a,iree_host_size_t b,iree_host_size_t * out_result)
```

AST · строки 134–144

```
137 Ветка препроцессора — #if IREE_HAVE_BUILTIN(__builtin_mul_overflow)
138   Возвращает !__builtin_mul_overflow(a, b, out_result)
139   Ветка препроцессора — #else
140     Если (b != 0 && a > IREE_HOST_SIZE_MAX / b)
140       Возвращает false
141     Записывает в *out_result значение a * b
142     Возвращает true
```

<a id="sym-279617"></a>

## iree_host_size_checked_mul_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 150 · function

```
bool iree_host_size_checked_mul_add(iree_host_size_t base,iree_host_size_t count,iree_host_size_t element_size,iree_host_size_t * out_result)
```

AST · строки 150–156

```
153 Объявляет — iree_host_size_t product = 0;
154 Если (!iree_host_size_checked_mul(count, element_size, &product))
154   Возвращает false
155 Возвращает iree_host_size_checked_add(base, product, out_result)
```

<a id="sym-279618"></a>

## iree_device_size_checked_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 160 · function

```
bool iree_device_size_checked_add(iree_device_size_t a,iree_device_size_t b,iree_device_size_t * out_result)
```

AST · строки 160–170

```
163 Ветка препроцессора — #if IREE_HAVE_BUILTIN(__builtin_add_overflow)
164   Возвращает !__builtin_add_overflow(a, b, out_result)
165   Ветка препроцессора — #else
166     Если (a > IREE_DEVICE_SIZE_MAX - b)
166       Возвращает false
167     Записывает в *out_result значение a + b
168     Возвращает true
```

<a id="sym-279619"></a>

## iree_device_size_checked_mul

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 172 · function

```
bool iree_device_size_checked_mul(iree_device_size_t a,iree_device_size_t b,iree_device_size_t * out_result)
```

AST · строки 172–182

```
175 Ветка препроцессора — #if IREE_HAVE_BUILTIN(__builtin_mul_overflow)
176   Возвращает !__builtin_mul_overflow(a, b, out_result)
177   Ветка препроцессора — #else
178     Если (b != 0 && a > IREE_DEVICE_SIZE_MAX / b)
178       Возвращает false
179     Записывает в *out_result значение a * b
180     Возвращает true
```

<a id="sym-279620"></a>

## iree_device_size_checked_mul_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 184 · function

```
bool iree_device_size_checked_mul_add(iree_device_size_t base,iree_device_size_t count,iree_device_size_t element_size,iree_device_size_t * out_result)
```

AST · строки 184–192

```
187 Объявляет — iree_device_size_t product = 0;
188 Если (!iree_device_size_checked_mul(count, element_size, &product))
189   Возвращает false
191 Возвращает iree_device_size_checked_add(base, product, out_result)
```

<a id="sym-279621"></a>

## iree_host_size_checked_align

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 198 · function

```
bool iree_host_size_checked_align(iree_host_size_t value,iree_host_size_t alignment,iree_host_size_t * out_aligned)
```

AST · строки 198–207

```
201 Объявляет — iree_host_size_t padded = 0;
202 Если (!iree_host_size_checked_add(value, alignment - 1, &padded))
203   Возвращает false
205 Записывает в *out_aligned значение padded & ~(alignment - 1)
206 Возвращает true
```

<a id="sym-279622"></a>

## iree_device_size_checked_align

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 209 · function

```
bool iree_device_size_checked_align(iree_device_size_t value,iree_device_size_t alignment,iree_device_size_t * out_aligned)
```

AST · строки 209–218

```
212 Объявляет — iree_device_size_t padded = 0;
213 Если (!iree_device_size_checked_add(value, alignment - 1, &padded))
214   Возвращает false
216 Записывает в *out_aligned значение padded & ~(alignment - 1)
217 Возвращает true
```

<a id="sym-279623"></a>

## iree_struct_layout_calculate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 263 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree_status_t iree_struct_layout_calculate(iree_host_size_t base_size,const iree_struct_field_t * fields,iree_host_size_t field_count,iree_host_size_t * out_total)
```

AST · строки 263–303

```
267 Объявляет — iree_host_size_t total = base_size;
268 Цикл — for (iree_host_size_t i = 0; i < field_count; ++i)
269   Объявляет — const iree_struct_field_t* field = &fields[i];
271   Если (field->alignment > 0)
272     Если (IREE_UNLIKELY( !iree_host_size_checked_align(total, field->alignment, &total)))
274       Возвращает iree_make_status(IREE_STATUS_OUT_OF_RANGE, "struct layout alignment overflow")
279   Если (field->out_offset)
280     Записывает в *field->out_offset значение total
283   Объявляет — iree_host_size_t element_count = 0;
284   Если (IREE_UNLIKELY(!iree_host_size_checked_mul( field->count[0], field->count[1], &element_count)))
286     Возвращает iree_make_status(IREE_STATUS_OUT_OF_RANGE, "struct layout field count overflow")
289   Объявляет — iree_host_size_t field_size = 0;
290   Если (IREE_UNLIKELY(!iree_host_size_checked_mul( element_count, field->element_size, &field_size)))
292     Возвращает iree_make_status(IREE_STATUS_OUT_OF_RANGE, "struct layout field size overflow")
296   Если (IREE_UNLIKELY(!iree_host_size_checked_add(total, field_size, &total)))
297     Возвращает iree_make_status(IREE_STATUS_OUT_OF_RANGE, "struct layout total size overflow")
301 Записывает в *out_total значение total
302 Возвращает iree_ok_status()
```

<a id="sym-279624"></a>

## iree_allocator_malloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 443 · prototype

```
IREE_API_EXPORT iree_status_t iree_allocator_malloc(iree_allocator_t allocator,iree_host_size_t byte_length,void ** out_ptr)
```

Комментарий исходника

```
Allocates a block of |byte_length| bytes from the given allocator.
The contents of the returned memory is guaranteed to be zeroed.
```

<a id="sym-279625"></a>

## iree_allocator_malloc_uninitialized

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 450 · prototype

```
IREE_API_EXPORT iree_status_t iree_allocator_malloc_uninitialized(iree_allocator_t allocator,iree_host_size_t byte_length,void ** out_ptr)
```

Комментарий исходника

```
Allocates a block of |byte_length| bytes from the given allocator.
The content of the buffer returned is undefined: it may be zeros, a
debug-fill pattern, or random memory from elsewhere in the process.
Only use this when immediately overwriting all memory.
```

<a id="sym-279626"></a>

## iree_allocator_realloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 458 · prototype

```
IREE_API_EXPORT iree_status_t iree_allocator_realloc(iree_allocator_t allocator,iree_host_size_t byte_length,void ** inout_ptr)
```

Комментарий исходника

```
Reallocates |inout_ptr| to |byte_length| bytes with the given allocator.
If the reallocation fails then the original |inout_ptr| is unmodified.

WARNING: when extending the newly allocated bytes are undefined.
TODO(benvanik): make them zeros; we should have an _uninitialized if needed.
```

<a id="sym-279627"></a>

## iree_allocator_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 463 · prototype

```
IREE_API_EXPORT iree_status_t iree_allocator_clone(iree_allocator_t allocator,iree_const_byte_span_t source_bytes,void ** out_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-279628"></a>

## iree_allocator_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 468 · prototype

```
IREE_API_EXPORT void iree_allocator_free(iree_allocator_t allocator,void * ptr)
```

Комментарий исходника

```
Frees a previously-allocated block of memory to the given allocator.
Safe to pass NULL (no-op).
```

<a id="sym-279629"></a>

## iree_allocator_malloc_array

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 478 · prototype

```
IREE_API_EXPORT iree_status_t iree_allocator_malloc_array(iree_allocator_t allocator,iree_host_size_t count,iree_host_size_t element_size,void ** out_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-279630"></a>

## iree_allocator_malloc_array_uninitialized

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 484 · prototype

```
IREE_API_EXPORT iree_status_t iree_allocator_malloc_array_uninitialized(iree_allocator_t allocator,iree_host_size_t count,iree_host_size_t element_size,void ** out_ptr)
```

Комментарий исходника

```
Allocates memory for |count| elements of |element_size| bytes each.
The content of the buffer returned is undefined.
Returns IREE_STATUS_OUT_OF_RANGE if the size calculation overflows.
```

<a id="sym-279631"></a>

## iree_allocator_realloc_array

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 491 · prototype

```
IREE_API_EXPORT iree_status_t iree_allocator_realloc_array(iree_allocator_t allocator,iree_host_size_t count,iree_host_size_t element_size,void ** inout_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-279632"></a>

## iree_allocator_malloc_with_trailing

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 498 · prototype

```
IREE_API_EXPORT iree_status_t iree_allocator_malloc_with_trailing(iree_allocator_t allocator,iree_host_size_t struct_size,iree_host_size_t trailing_size,void ** out_ptr)
```

Комментарий исходника

```
Allocates memory for a structure of |struct_size| bytes followed by
|trailing_size| bytes of additional data. The combined allocation is
aligned to iree_max_align_t.
Returns IREE_STATUS_OUT_OF_RANGE if the size calculation overflows.
```

<a id="sym-279633"></a>

## iree_allocator_malloc_struct_array

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 505 · prototype

```
IREE_API_EXPORT iree_status_t iree_allocator_malloc_struct_array(iree_allocator_t allocator,iree_host_size_t struct_size,iree_host_size_t count,iree_host_size_t element_size,void ** out_ptr)
```

Комментарий исходника

```
Allocates memory for a structure of |struct_size| bytes followed by an
array of |count| elements of |element_size| bytes each.
Returns IREE_STATUS_OUT_OF_RANGE if the size calculation overflows.
```

<a id="sym-279634"></a>

## iree_allocator_grow_array

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 513 · prototype

```
IREE_API_EXPORT iree_status_t iree_allocator_grow_array(iree_allocator_t allocator,iree_host_size_t minimum_capacity,iree_host_size_t element_size,iree_host_size_t * inout_capacity,void ** inout_ptr)
```

Комментарий исходника

```
Grows an array allocation using a 2x doubling strategy.
The new capacity is max(|minimum_capacity|, |*inout_capacity| * 2).
On success |*inout_capacity| is updated and |*inout_ptr| is reallocated.
Returns IREE_STATUS_OUT_OF_RANGE if the capacity calculation overflows.
```

<a id="sym-279635"></a>

## iree_allocator_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 524 · function

```
iree_allocator_t iree_allocator_null(void)
```

AST · строки 524–527

```
525 Объявляет — iree_allocator_t v = {NULL, NULL};
526 Возвращает v
```

<a id="sym-279636"></a>

## iree_allocator_is_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 530 · function

```
bool iree_allocator_is_null(iree_allocator_t allocator)
```

Результат определяет оператор == для левого операнда allocator.ctl и правого операнда NULL.

AST · строки 530–532

```
531 Возвращает allocator.ctl == NULL
```

<a id="sym-279637"></a>

## iree_allocator_inline_arena_ctl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 561 · prototype

```
IREE_API_EXPORT iree_status_t iree_allocator_inline_arena_ctl(void * self,iree_allocator_command_t command,const void * params,void ** inout_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-279638"></a>

## iree_allocator_inline_arena

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 568 · function

```
iree_allocator_t iree_allocator_inline_arena(iree_allocator_inline_storage_t * storage)
```

AST · строки 568–572

```
570 Объявляет — iree_allocator_t v = {storage, iree_allocator_inline_arena_ctl};
571 Возвращает v
```

<a id="sym-279639"></a>

## IREE_ALLOCATOR_SYSTEM_CTL

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 583 · prototype

```
IREE_API_EXPORT iree_status_t IREE_ALLOCATOR_SYSTEM_CTL(void * self,iree_allocator_command_t command,const void * params,void ** inout_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-279640"></a>

## iree_allocator_system

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 602 · function

```
iree_allocator_t iree_allocator_system(void)
```

AST · строки 602–608

```
603 Объявляет — iree_allocator_t v = { IREE_ALLOCATOR_SYSTEM_SELF, IREE_ALLOCATOR_SYSTEM_CTL, };
607 Возвращает v
```

<a id="sym-279641"></a>

## iree_allocator_malloc_aligned

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 633 · prototype

```
IREE_API_EXPORT iree_status_t iree_allocator_malloc_aligned(iree_allocator_t allocator,iree_host_size_t byte_length,iree_host_size_t min_alignment,iree_host_size_t offset,void ** out_ptr)
```

Комментарий исходника

```
Allocates memory of size |byte_length| where the byte starting at |offset|
has a minimum alignment of |min_alignment|. In many cases |offset| can be 0.

The |offset| can be used to ensure the alignment-sensitive portion of a
combined allocation is aligned while any prefix metadata has system
alignment. For example:
typedef struct {
uint32_t some_metadata;
uint8_t data[];
} buffer_t;
buffer_t* buffer = NULL;
iree_allocator_malloc_aligned(allocator, sizeof(buffer_t) + length,
4096, offsetof(buffer_t, data), &buffer);
// `buffer` has system alignment, but the `data` will be aligned on at
// least a 4096 boundary.

The contents of the returned memory is guaranteed to be zeroed.
```

<a id="sym-279642"></a>

## iree_allocator_realloc_aligned

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 641 · prototype

```
IREE_API_EXPORT iree_status_t iree_allocator_realloc_aligned(iree_allocator_t allocator,iree_host_size_t byte_length,iree_host_size_t min_alignment,iree_host_size_t offset,void ** inout_ptr)
```

Комментарий исходника

```
Reallocates memory to |byte_length|, growing or shrinking as needed.
Only valid on memory allocated with iree_allocator_malloc_aligned.
The newly reallocated memory will have the byte at |offset| aligned to at
least |min_alignment|.
```

<a id="sym-279643"></a>

## iree_allocator_free_aligned

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/allocator.h, строка 646 · prototype

```
IREE_API_EXPORT void iree_allocator_free_aligned(iree_allocator_t allocator,void * ptr)
```

Комментарий исходника

```
Frees a |ptr| previously returned from iree_allocator_malloc_aligned.
```

<a id="sym-279644"></a>

## iree_abort

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/assert.h, строка 26 · function

```
IREE_ATTRIBUTE_NORETURN void iree_abort(void)
```

Передаёт управление abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает abort()
```

<a id="sym-279645"></a>

## iree_bitfield_parse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitfield.h, строка 52 · prototype

```
IREE_API_EXPORT iree_status_t iree_bitfield_parse(iree_string_view_t value,iree_host_size_t mapping_count,const iree_bitfield_string_mapping_t * mappings,uint32_t * out_value)
```

Комментарий исходника

```
Parses the bitfield |value| from a string.
The provided |mappings| table is used for string lookup. Unknown values
result in a failure.

Usage:
// Static mapping table:
static const iree_bitfield_string_mapping_t my_bitfield_mappings[] = {
{MY_BITFIELD_ALL, IREE_SVL("ALL")},  // combined flags first
{MY_BITFIELD_A,   IREE_SVL("A")},
{MY_BITFIELD_B,   IREE_SVL("B")},
{MY_BITFIELD_C,   IREE_SVL("C")},
};

// Produces the bits MY_BITFIELD_A|MY_BITFIELD_B:
uint32_t value_ab = 0;
IREE_RETURN_IF_ERROR(iree_bitfield_parse(
IREE_SV("A|B"),
IREE_ARRAYSIZE(my_bitfield_mappings), my_bitfield_mappings,
&value_ab));
```

<a id="sym-279646"></a>

## iree_bitfield_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitfield.h, строка 81 · prototype

```
IREE_API_EXPORT iree_status_t iree_bitfield_format(uint32_t value,iree_host_size_t mapping_count,const iree_bitfield_string_mapping_t * mappings,iree_string_builder_t * string_builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-279647"></a>

## iree_bitfield_format_inline

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitfield.h, строка 102 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_bitfield_format_inline(uint32_t value,iree_host_size_t mapping_count,const iree_bitfield_string_mapping_t * mappings,iree_bitfield_string_temp_t * out_temp)
```

Реализация для этой записи пока не установлена.

<a id="sym-279648"></a>

## iree_bitmap_any_set

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitmap.h, строка 44 · prototype

```
IREE_API_EXPORT bool iree_bitmap_any_set(iree_bitmap_t bitmap)
```

Комментарий исходника

```
Returns true if any bits are set in the bitmap.
```

<a id="sym-279649"></a>

## iree_bitmap_none_set

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitmap.h, строка 47 · prototype

```
IREE_API_EXPORT bool iree_bitmap_none_set(iree_bitmap_t bitmap)
```

Комментарий исходника

```
Returns true if no bits are set in the bitmap.
```

<a id="sym-279650"></a>

## iree_bitmap_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitmap.h, строка 50 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_bitmap_count(iree_bitmap_t bitmap)
```

Комментарий исходника

```
Returns the number of set bits (population count) in the bitmap.
```

<a id="sym-279651"></a>

## iree_bitmap_test

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitmap.h, строка 54 · prototype

```
IREE_API_EXPORT bool iree_bitmap_test(iree_bitmap_t bitmap,iree_host_size_t bit_index)
```

Комментарий исходника

```
Returns true if the bit at |bit_index| is 1.
Expects |bit_index| to be in bounds.
```

<a id="sym-279652"></a>

## iree_bitmap_set

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitmap.h, строка 59 · prototype

```
IREE_API_EXPORT void iree_bitmap_set(iree_bitmap_t bitmap,iree_host_size_t bit_index)
```

Комментарий исходника

```
Sets the bit at |bit_index| to 1.
Expects |bit_index| to be in bounds.
```

<a id="sym-279653"></a>

## iree_bitmap_set_span

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitmap.h, строка 64 · prototype

```
IREE_API_EXPORT void iree_bitmap_set_span(iree_bitmap_t bitmap,iree_host_size_t bit_index,iree_host_size_t bit_length)
```

Комментарий исходника

```
Sets all bits between |bit_index| and |bit_index| + |bitmap_length| to 1.
Expects the entire range to be in bounds.
```

<a id="sym-279654"></a>

## iree_bitmap_set_all

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitmap.h, строка 69 · prototype

```
IREE_API_EXPORT void iree_bitmap_set_all(iree_bitmap_t bitmap)
```

Комментарий исходника

```
Sets all bits in the bitmap to 1.
```

<a id="sym-279655"></a>

## iree_bitmap_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitmap.h, строка 73 · prototype

```
IREE_API_EXPORT void iree_bitmap_reset(iree_bitmap_t bitmap,iree_host_size_t bit_index)
```

Комментарий исходника

```
Resets the bit at |bit_index| to 0.
Expects |bit_index| to be in bounds.
```

<a id="sym-279656"></a>

## iree_bitmap_reset_span

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitmap.h, строка 77 · prototype

```
IREE_API_EXPORT void iree_bitmap_reset_span(iree_bitmap_t bitmap,iree_host_size_t bit_index,iree_host_size_t bit_length)
```

Комментарий исходника

```
Resets all bits between |bit_index| and |bit_index| + |bitmap_length| to 0.
```

<a id="sym-279657"></a>

## iree_bitmap_reset_all

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitmap.h, строка 82 · prototype

```
IREE_API_EXPORT void iree_bitmap_reset_all(iree_bitmap_t bitmap)
```

Комментарий исходника

```
Resets all bits in the bitmap to 0.
```

<a id="sym-279658"></a>

## iree_bitmap_find_first_set

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitmap.h, строка 88 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_bitmap_find_first_set(iree_bitmap_t bitmap,iree_host_size_t bit_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-279659"></a>

## iree_bitmap_find_first_unset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitmap.h, строка 94 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_bitmap_find_first_unset(iree_bitmap_t bitmap,iree_host_size_t bit_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-279660"></a>

## iree_bitmap_find_first_unset_span

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/bitmap.h, строка 100 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_bitmap_find_first_unset_span(iree_bitmap_t bitmap,iree_host_size_t bit_offset,iree_host_size_t bit_length)
```

Комментарий исходника

```
Finds the first contiguous |bit_length| span of unset bits (value 0) starting
from |bit_offset|.
Returns the bitmap size if no span of unset bits is found.
Expects the entire range to be in bounds or |bit_offset|/|bit_length| as 0.
```

<a id="sym-279661"></a>

## IREE_TYPED_ATOMIC_SLIST_WRAPPER

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/arena.h, строка 34 · prototype

```
IREE_TYPED_ATOMIC_SLIST_WRAPPER(iree_atomic_arena_block,iree_arena_block_t,offsetof (iree_arena_block_t,next))
```

[Одноимённые определения макроса](macros.md#macro-700)

Комментарий исходника

```
An atomic approximately LIFO singly-linked list.
```

<a id="sym-279662"></a>

## iree_arena_block_pool_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/arena.h, строка 71 · prototype

```
void iree_arena_block_pool_initialize(iree_host_size_t total_block_size,iree_allocator_t block_allocator,iree_arena_block_pool_t * out_block_pool)
```

Комментарий исходника

```
Initializes a new block pool in |out_block_pool|.
|block_allocator| will be used to allocate and free blocks for the pool.
Each block allocated will be |total_block_size| but have a slightly smaller
usable size due to the tracking overhead. Prefer powers of two.
```

<a id="sym-279663"></a>

## iree_arena_block_pool_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/arena.h, строка 78 · prototype

```
void iree_arena_block_pool_deinitialize(iree_arena_block_pool_t * block_pool)
```

Комментарий исходника

```
Deinitializes a block pool and frees all allocations.
All blocks that were acquired from the pool must have already been released
back to it.
```

<a id="sym-279664"></a>

## iree_arena_block_pool_preallocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/arena.h, строка 81 · prototype

```
iree_status_t iree_arena_block_pool_preallocate(iree_arena_block_pool_t * block_pool,iree_host_size_t count)
```

Комментарий исходника

```
Preallocates |count| blocks and adds them to the pool free list.
```

<a id="sym-279665"></a>

## iree_arena_block_pool_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/arena.h, строка 86 · prototype

```
void iree_arena_block_pool_trim(iree_arena_block_pool_t * block_pool)
```

Комментарий исходника

```
Trims the pool by freeing unused blocks back to the allocator.
Acquired blocks are not freed and remain valid.
```

<a id="sym-279666"></a>

## iree_arena_block_pool_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/arena.h, строка 92 · prototype

```
iree_status_t iree_arena_block_pool_acquire(iree_arena_block_pool_t * block_pool,iree_arena_block_t ** out_block,void ** out_ptr)
```

Комментарий исходника

```
Acquires a single block from the pool and returns it in |out_block|.
The first usable byte of the block is returned in |out_ptr|.
The block may be either a new allocation with undefined contents or a reused
prior allocation with undefined contents.
```

<a id="sym-279667"></a>

## iree_arena_block_pool_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/arena.h, строка 99 · prototype

```
void iree_arena_block_pool_release(iree_arena_block_pool_t * block_pool,iree_arena_block_t * block_head,iree_arena_block_t * block_tail)
```

Комментарий исходника

```
Releases one or more blocks back to the block pool.
Any blocks chained in |block_head| will also be released allowing for
low-overhead resets when the blocks are already tracked in linked lists.
```

<a id="sym-279668"></a>

## iree_arena_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/arena.h, строка 145 · prototype

```
void iree_arena_initialize(iree_arena_block_pool_t * block_pool,iree_arena_allocator_t * out_arena)
```

Комментарий исходника

```
Initializes an arena that will use |block_pool| for allocating blocks as
needed.
```

<a id="sym-279669"></a>

## iree_arena_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/arena.h, строка 149 · prototype

```
void iree_arena_deinitialize(iree_arena_allocator_t * arena)
```

Комментарий исходника

```
Deinitializes the arena and returns allocated blocks to the parent pool.
```

<a id="sym-279670"></a>

## iree_arena_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/arena.h, строка 152 · prototype

```
void iree_arena_reset(iree_arena_allocator_t * arena)
```

Комментарий исходника

```
Resets the entire arena and returns allocated blocks to the parent pool.
```

<a id="sym-279671"></a>

## iree_arena_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/arena.h, строка 157 · prototype

```
iree_status_t iree_arena_allocate(iree_arena_allocator_t * arena,iree_host_size_t byte_length,void ** out_ptr)
```

Комментарий исходника

```
Allocates |byte_length| contiguous bytes from the arena.
The returned bytes will have undefined contents and must be initialized by
the caller.
```

<a id="sym-279672"></a>

## iree_arena_allocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/arena.h, строка 162 · prototype

```
iree_allocator_t iree_arena_allocator(iree_arena_allocator_t * arena)
```

Комментарий исходника

```
Returns an iree_allocator_t that allocates from the given |arena|.
Frees are ignored as arenas can only be reset as a whole.
```

<a id="sym-279673"></a>

## iree_atomic_freelist_pack

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_freelist.h, строка 80 · function

```
uint64_t iree_atomic_freelist_pack(iree_atomic_freelist_state_t state)
```

AST · строки 80–84

```
82 Возвращает ((uint64_t)state.generation << 32) | ((uint64_t)state.count << 16) | (uint64_t)state.head
```

<a id="sym-279674"></a>

## iree_atomic_freelist_unpack

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_freelist.h, строка 87 · function

```
iree_atomic_freelist_state_t iree_atomic_freelist_unpack(uint64_t packed)
```

AST · строки 87–94

```
89 Объявляет — iree_atomic_freelist_state_t state;
90 Записывает в state.generation значение (uint32_t)(packed >> 32)
91 Записывает в state.count значение (uint16_t)(packed >> 16)
92 Записывает в state.head значение (uint16_t)packed
93 Возвращает state
```

<a id="sym-279675"></a>

## iree_atomic_freelist_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_freelist.h, строка 109 · function

```
iree_status_t iree_atomic_freelist_initialize(iree_atomic_freelist_slot_t * slots,iree_host_size_t count,iree_atomic_freelist_t * out_freelist)
```

AST с фрагментами · строки 109–149

```
113 Если (count == 0)
114   Объявляет — iree_atomic_freelist_state_t state = {0, 0, IREE_ATOMIC_FREELIST_EMPTY};
115   Вызывает iree_atomic_store(&out_freelist->packed_state, iree_atomic_freelist_pack(state), iree_memory_order_relaxed)
118   Возвращает iree_ok_status()
124 Если (count > IREE_ATOMIC_FREELIST_MAX_COUNT)
125   Возвращает iree_make_status( IREE_STATUS_INVALID_ARGUMENT, "freelist count %" PRIhsz " exceeds maximum %" PRIhsz, count, (iree_host_size_t)IREE_ATOMIC_FREELIST_MAX_COUNT)
133 Цикл — for (iree_host_size_t i = 0; i < count - 1; ++i)
134   Вызывает iree_atomic_store(&slots[i], (uint32_t)(i + 1), iree_memory_order_relaxed)
136 Вызывает iree_atomic_store(&slots[count - 1], IREE_ATOMIC_FREELIST_EMPTY, iree_memory_order_relaxed)
140 Объявляет — iree_atomic_freelist_state_t state = { 0, // generation (uint16_t)count, // count 0 // head = first index };
145 Вызывает iree_atomic_store(&out_freelist->packed_state, iree_atomic_freelist_pack(state), iree_memory_order_release)
148 Возвращает iree_ok_status()
```

<a id="sym-279676"></a>

## iree_atomic_freelist_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_freelist.h, строка 157 · function

```
void iree_atomic_freelist_deinitialize(iree_atomic_freelist_t * freelist)
```

AST · строки 157–161

```
160 Операция — (void)freelist
```

<a id="sym-279677"></a>

## iree_atomic_freelist_try_pop

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_freelist.h, строка 168 · function

```
bool iree_atomic_freelist_try_pop(iree_atomic_freelist_t * freelist,const iree_atomic_freelist_slot_t * slots,uint16_t * out_index)
```

AST · строки 168–206

```
171 Объявляет — uint64_t current_packed = iree_atomic_load(&freelist->packed_state, iree_memory_order_acquire);
174 Цикл — for (;;)
175   Объявляет — iree_atomic_freelist_state_t current = iree_atomic_freelist_unpack(current_packed);
179   Если (current.head == IREE_ATOMIC_FREELIST_EMPTY)
180     Возвращает false
188   Объявляет — uint16_t next = (uint16_t)iree_atomic_load( (iree_atomic_uint32_t*)&slots[current.head], iree_memory_order_relaxed);
192   Объявляет — iree_atomic_freelist_state_t new_state = { current.generation + 1, // Increment generation (ABA prevention) (uint16_t)(current.count - 1), next};
197   Объявляет — uint64_t new_packed = iree_atomic_freelist_pack(new_state);
198   Если (iree_atomic_compare_exchange_weak( &freelist->packed_state, &current_packed, new_packed, iree_memory_order_acq_rel, iree_memory_order_acquire))
201     Записывает в *out_index значение current.head
202     Возвращает true
```

<a id="sym-279678"></a>

## iree_atomic_freelist_push

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_freelist.h, строка 213 · function

```
void iree_atomic_freelist_push(iree_atomic_freelist_t * freelist,iree_atomic_freelist_slot_t * slots,uint16_t index)
```

AST · строки 213–243

```
216 Объявляет — uint64_t current_packed = iree_atomic_load(&freelist->packed_state, iree_memory_order_acquire);
219 Цикл — for (;;)
220   Объявляет — iree_atomic_freelist_state_t current = iree_atomic_freelist_unpack(current_packed);
227   Вызывает iree_atomic_store(&slots[index], current.head, iree_memory_order_relaxed)
230   Объявляет — iree_atomic_freelist_state_t new_state = { current.generation + 1, // Increment generation (ABA prevention) (uint16_t)(current.count + 1), index};
235   Объявляет — uint64_t new_packed = iree_atomic_freelist_pack(new_state);
236   Если (iree_atomic_compare_exchange_weak( &freelist->packed_state, &current_packed, new_packed, iree_memory_order_acq_rel, iree_memory_order_acquire))
239     Завершает вызов без значения
```

<a id="sym-279679"></a>

## iree_atomic_freelist_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_freelist.h, строка 250 · function

```
iree_host_size_t iree_atomic_freelist_count(const iree_atomic_freelist_t * freelist)
```

AST · строки 250–257

```
252 Объявляет — uint64_t packed = iree_atomic_load((iree_atomic_uint64_t*)&freelist->packed_state, iree_memory_order_acquire);
255 Объявляет — iree_atomic_freelist_state_t state = iree_atomic_freelist_unpack(packed);
256 Возвращает (iree_host_size_t)state.count
```

<a id="sym-279680"></a>

## iree_atomic_slist_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_slist.h, строка 91 · prototype

```
void iree_atomic_slist_initialize(iree_atomic_slist_t * out_list)
```

Комментарий исходника

```
Initializes an slist handle to an empty list.
Lists must be flushed to empty and deinitialized when no longer needed with
iree_atomic_slist_deinitialize.

NOTE: not thread-safe; existing |out_list| contents are discarded.
```

<a id="sym-279681"></a>

## iree_atomic_slist_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_slist.h, строка 99 · prototype

```
void iree_atomic_slist_deinitialize(iree_atomic_slist_t * list)
```

Комментарий исходника

```
Deinitializes an slist.
The list must be empty; callers are expected to flush the list from the same
thread making this call when it is guaranteed no other thread may be trying
to use the list.

NOTE: not thread-safe; |list| must not be used by any other thread.
```

<a id="sym-279682"></a>

## iree_atomic_slist_concat

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_slist.h, строка 107 · prototype

```
void iree_atomic_slist_concat(iree_atomic_slist_t * list,iree_atomic_slist_entry_t * head,iree_atomic_slist_entry_t * tail)
```

Комментарий исходника

```
Concatenates a span of entries into the list in the order they are provided.

Example:
existing slist: C B A
provided span: 1 2 3
resulting slist: 1 2 3 C B A
```

<a id="sym-279683"></a>

## iree_atomic_slist_push

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_slist.h, строка 116 · prototype

```
void iree_atomic_slist_push(iree_atomic_slist_t * list,iree_atomic_slist_entry_t * entry)
```

Комментарий исходника

```
Pushes an entry into the list.

existing slist: C B A
provided entry: 1
resulting slist: 1 C B A
```

<a id="sym-279684"></a>

## iree_atomic_slist_push_unsafe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_slist.h, строка 122 · prototype

```
void iree_atomic_slist_push_unsafe(iree_atomic_slist_t * list,iree_atomic_slist_entry_t * entry)
```

Комментарий исходника

```
Pushes an entry into the list without using an atomic update.
This is useful for when |list| is known to be inaccessible to any other
thread, such as when populating a stack-local list prior to sharing it.
```

<a id="sym-279685"></a>

## iree_atomic_slist_pop

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_slist.h, строка 131 · prototype

```
iree_atomic_slist_entry_t * iree_atomic_slist_pop(iree_atomic_slist_t * list)
```

Комментарий исходника

```
Pops the most recently pushed entry from the list and returns it.
Returns NULL if the list was empty at the time it was queried.

existing slist: C B A
resulting slist: B A
returned entry: C
```

<a id="sym-279686"></a>

## iree_atomic_slist_flush

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomic_slist.h, строка 164 · prototype

```
bool iree_atomic_slist_flush(iree_atomic_slist_t * list,iree_atomic_slist_flush_order_t flush_order,iree_atomic_slist_entry_t ** out_head,iree_atomic_slist_entry_t ** out_tail)
```

Комментарий исходника

```
Removes all items from the list and returns them in **APPROXIMATELY** the
|flush_order| requested. As there are no order guarantees there may be slight
transpositions of entries that were pushed from multiple processors or even
interleaved entries within spans of entries pushed with
iree_atomic_slist_concat.

If |out_tail| is not required it can be omitted and this may avoid the
need for the flush to walk the list and touch each entry.

Returns true if any items were present and false if the output list is empty.
Note that because atomic data structures can race it's possible for there to
both be something in the list prior to this call and something in the list
after the call and yet the return can still be false.
```

<a id="sym-279687"></a>

## iree_atomic_fetch_add_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 64 · function

```
T iree_atomic_fetch_add_impl(volatile T * object,V operand)
```

AST · строки 64–68

```
65 Объявляет — T original = *object;
66 Обновляет *object операцией += с operand
67 Возвращает original
```

<a id="sym-279688"></a>

## iree_atomic_fetch_sub_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 71 · function

```
T iree_atomic_fetch_sub_impl(volatile T * object,V operand)
```

AST · строки 71–75

```
72 Объявляет — T original = *object;
73 Обновляет *object операцией -= с operand
74 Возвращает original
```

<a id="sym-279689"></a>

## iree_atomic_fetch_and_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 78 · function

```
T iree_atomic_fetch_and_impl(volatile T * object,V operand)
```

AST · строки 78–82

```
79 Объявляет — T original = *object;
80 Обновляет *object операцией &= с operand
81 Возвращает original
```

<a id="sym-279690"></a>

## iree_atomic_fetch_or_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 85 · function

```
T iree_atomic_fetch_or_impl(volatile T * object,V operand)
```

AST · строки 85–89

```
86 Объявляет — T original = *object;
87 Обновляет *object операцией |= с operand
88 Возвращает original
```

<a id="sym-279691"></a>

## iree_atomic_fetch_xor_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 92 · function

```
T iree_atomic_fetch_xor_impl(volatile T * object,V operand)
```

AST · строки 92–96

```
93 Объявляет — T original = *object;
94 Обновляет *object операцией ^= с operand
95 Возвращает original
```

<a id="sym-279692"></a>

## iree_atomic_fetch_exchange_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 99 · function

```
T iree_atomic_fetch_exchange_impl(volatile T * object,V desired)
```

AST · строки 99–103

```
100 Объявляет — T original = *object;
101 Записывает в *object значение desired
102 Возвращает original
```

<a id="sym-279693"></a>

## iree_atomic_compare_exchange_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 106 · function

```
bool iree_atomic_compare_exchange_impl(volatile T * object,V * expected,V desired)
```

AST · строки 106–115

```
108 Если (*object == *expected)
109   Записывает в *object значение desired
110   Возвращает true
111 Иначе
112   Записывает в *expected значение *object
113   Возвращает false
```

<a id="sym-279694"></a>

## iree_atomic_fetch_add_int32_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 200 · function

```
int32_t iree_atomic_fetch_add_int32_impl(volatile iree_atomic_int32_t * object,int32_t operand)
```

AST · строки 200–205

```
202 Объявляет — int32_t original = *object;
203 Обновляет *object операцией += с operand
204 Возвращает original
```

<a id="sym-279695"></a>

## iree_atomic_fetch_sub_int32_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 207 · function

```
int32_t iree_atomic_fetch_sub_int32_impl(volatile iree_atomic_int32_t * object,int32_t operand)
```

AST · строки 207–212

```
209 Объявляет — int32_t original = *object;
210 Обновляет *object операцией -= с operand
211 Возвращает original
```

<a id="sym-279696"></a>

## iree_atomic_fetch_add_uint32_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 214 · function

```
int32_t iree_atomic_fetch_add_uint32_impl(volatile iree_atomic_int32_t * object,uint32_t operand)
```

AST · строки 214–219

```
216 Объявляет — uint32_t original = *object;
217 Обновляет *object операцией += с operand
218 Возвращает original
```

<a id="sym-279697"></a>

## iree_atomic_fetch_sub_uint32_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 221 · function

```
int32_t iree_atomic_fetch_sub_uint32_impl(volatile iree_atomic_uint32_t * object,uint32_t operand)
```

AST · строки 221–226

```
223 Объявляет — uint32_t original = *object;
224 Обновляет *object операцией -= с operand
225 Возвращает original
```

<a id="sym-279698"></a>

## iree_atomic_fetch_and_int32_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 228 · function

```
int32_t iree_atomic_fetch_and_int32_impl(volatile iree_atomic_int32_t * object,int32_t operand)
```

AST · строки 228–233

```
230 Объявляет — int32_t original = *object;
231 Обновляет *object операцией &= с operand
232 Возвращает original
```

<a id="sym-279699"></a>

## iree_atomic_fetch_or_int32_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 235 · function

```
int32_t iree_atomic_fetch_or_int32_impl(volatile iree_atomic_int32_t * object,int32_t operand)
```

AST · строки 235–240

```
237 Объявляет — int32_t original = *object;
238 Обновляет *object операцией |= с operand
239 Возвращает original
```

<a id="sym-279700"></a>

## iree_atomic_fetch_xor_int32_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 242 · function

```
int32_t iree_atomic_fetch_xor_int32_impl(volatile iree_atomic_int32_t * object,int32_t operand)
```

AST · строки 242–247

```
244 Объявляет — int32_t original = *object;
245 Обновляет *object операцией ^= с operand
246 Возвращает original
```

<a id="sym-279701"></a>

## iree_atomic_fetch_exchange_int32_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 249 · function

```
int32_t iree_atomic_fetch_exchange_int32_impl(volatile iree_atomic_int32_t * object,int32_t desired)
```

AST · строки 249–254

```
251 Объявляет — int32_t original = *object;
252 Записывает в *object значение desired
253 Возвращает original
```

<a id="sym-279702"></a>

## iree_atomic_compare_exchange_int32_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 256 · function

```
bool iree_atomic_compare_exchange_int32_impl(volatile iree_atomic_int32_t * object,int32_t * expected,int32_t desired)
```

AST · строки 256–265

```
258 Если (*object == *expected)
259   Записывает в *object значение desired
260   Возвращает true
261 Иначе
262   Записывает в *expected значение *object
263   Возвращает false
```

<a id="sym-279703"></a>

## iree_atomic_fetch_add_int64_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 267 · function

```
int64_t iree_atomic_fetch_add_int64_impl(volatile iree_atomic_int64_t * object,int64_t operand)
```

AST · строки 267–272

```
269 Объявляет — int64_t original = *object;
270 Обновляет *object операцией += с operand
271 Возвращает original
```

<a id="sym-279704"></a>

## iree_atomic_fetch_sub_int64_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 274 · function

```
int64_t iree_atomic_fetch_sub_int64_impl(volatile iree_atomic_int64_t * object,int64_t operand)
```

AST · строки 274–279

```
276 Объявляет — int64_t original = *object;
277 Обновляет *object операцией -= с operand
278 Возвращает original
```

<a id="sym-279705"></a>

## iree_atomic_fetch_add_uint64_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 281 · function

```
int64_t iree_atomic_fetch_add_uint64_impl(volatile iree_atomic_uint64_t * object,uint64_t operand)
```

AST · строки 281–286

```
283 Объявляет — uint64_t original = *object;
284 Обновляет *object операцией += с operand
285 Возвращает original
```

<a id="sym-279706"></a>

## iree_atomic_fetch_sub_uint64_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 288 · function

```
int64_t iree_atomic_fetch_sub_uint64_impl(volatile iree_atomic_uint64_t * object,uint64_t operand)
```

AST · строки 288–293

```
290 Объявляет — uint64_t original = *object;
291 Обновляет *object операцией -= с operand
292 Возвращает original
```

<a id="sym-279707"></a>

## iree_atomic_fetch_and_int64_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 295 · function

```
int64_t iree_atomic_fetch_and_int64_impl(volatile iree_atomic_int64_t * object,int64_t operand)
```

AST · строки 295–300

```
297 Объявляет — int64_t original = *object;
298 Обновляет *object операцией &= с operand
299 Возвращает original
```

<a id="sym-279708"></a>

## iree_atomic_fetch_or_int64_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 302 · function

```
int64_t iree_atomic_fetch_or_int64_impl(volatile iree_atomic_int64_t * object,int64_t operand)
```

AST · строки 302–307

```
304 Объявляет — int64_t original = *object;
305 Обновляет *object операцией |= с operand
306 Возвращает original
```

<a id="sym-279709"></a>

## iree_atomic_fetch_xor_int64_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 309 · function

```
int64_t iree_atomic_fetch_xor_int64_impl(volatile iree_atomic_int64_t * object,int64_t operand)
```

AST · строки 309–314

```
311 Объявляет — int64_t original = *object;
312 Обновляет *object операцией ^= с operand
313 Возвращает original
```

<a id="sym-279710"></a>

## iree_atomic_fetch_exchange_int64_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 316 · function

```
int64_t iree_atomic_fetch_exchange_int64_impl(volatile iree_atomic_int64_t * object,int64_t desired)
```

AST · строки 316–321

```
318 Объявляет — int64_t original = *object;
319 Записывает в *object значение desired
320 Возвращает original
```

<a id="sym-279711"></a>

## iree_atomic_compare_exchange_int64_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_disabled.h, строка 323 · function

```
bool iree_atomic_compare_exchange_int64_impl(volatile iree_atomic_int64_t * object,int64_t * expected,int64_t desired)
```

AST · строки 323–332

```
325 Если (*object == *expected)
326   Записывает в *object значение desired
327   Возвращает true
328 Иначе
329   Записывает в *expected значение *object
330   Возвращает false
```

<a id="sym-279712"></a>

## iree_atomic_thread_fence

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_gcc.h, строка 50 · function

```
void iree_atomic_thread_fence(int order)
```

AST с фрагментами · строки 50–55

```
52 Вызывает IREE_DISABLE_COMPILER_TSAN_ERRORS()
53 Вызывает __atomic_thread_fence(order)
54 Вызывает IREE_RESTORE_COMPILER_TSAN_ERRORS()
```

<a id="sym-279713"></a>

## iree_atomic_compare_exchange_strong_int32_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_msvc.h, строка 276 · function

```
bool iree_atomic_compare_exchange_strong_int32_impl(volatile iree_atomic_int32_t * object,int32_t * expected,int32_t desired,iree_memory_order_t order_succ,iree_memory_order_t order_fail)
```

AST · строки 276–288

```
279 Объявляет — int32_t expected_value = *expected;
280 Объявляет — int32_t old_value = InterlockedCompareExchange((volatile LONG*)object, desired, expected_value);
282 Если (old_value == expected_value)
283   Возвращает true
284 Иначе
285   Записывает в *expected значение old_value
286   Возвращает false
```

<a id="sym-279714"></a>

## iree_atomic_compare_exchange_strong_int64_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/atomics_msvc.h, строка 290 · function

```
bool iree_atomic_compare_exchange_strong_int64_impl(volatile iree_atomic_int64_t * object,int64_t * expected,int64_t desired,iree_memory_order_t order_succ,iree_memory_order_t order_fail)
```

AST · строки 290–302

```
293 Объявляет — int64_t expected_value = *expected;
294 Объявляет — int64_t old_value = InterlockedCompareExchange64((volatile LONG64*)object, desired, expected_value);
296 Если (old_value == expected_value)
297   Возвращает true
298 Иначе
299   Записывает в *expected значение old_value
300   Возвращает false
```

<a id="sym-279715"></a>

## iree_base64_encoded_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/base64.h, строка 31 · function

```
iree_host_size_t iree_base64_encoded_size(iree_host_size_t data_length)
```

AST · строки 31–43

```
34 Объявляет — iree_host_size_t padded = 0;
35 Если (IREE_UNLIKELY(!iree_host_size_checked_add(data_length, 2, &padded)))
36   Возвращает IREE_HOST_SIZE_MAX
38 Объявляет — iree_host_size_t result = 0;
39 Если (IREE_UNLIKELY(!iree_host_size_checked_mul(padded / 3, 4, &result)))
40   Возвращает IREE_HOST_SIZE_MAX
42 Возвращает result
```

<a id="sym-279716"></a>

## iree_base64_encode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/base64.h, строка 54 · prototype

```
iree_status_t iree_base64_encode(iree_const_byte_span_t data,iree_mutable_string_view_t out_string,iree_host_size_t * out_string_length)
```

Комментарий исходника

```
Encodes binary data to base64 text with = padding.

|out_string.size| must be at least iree_base64_encoded_size() bytes.
On success, |out_string_length| receives the number of characters written.

The output is NOT null-terminated. If you need a null terminator, allocate
one extra byte and set it yourself.

Returns IREE_STATUS_OUT_OF_RANGE if |out_string.size| is too small.
```

<a id="sym-279717"></a>

## iree_base64_decoded_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/base64.h, строка 67 · function

```
iree_host_size_t iree_base64_decoded_size(iree_string_view_t encoded)
```

AST · строки 67–86

```
69 Если (encoded.size == 0)
69   Возвращает 0
71 Объявляет — iree_host_size_t length = encoded.size;
72 Цикл с условием — while (length > 0 && encoded.data[length - 1] == '=')
72   Операция — --length
75 Объявляет — iree_host_size_t groups_size = 0;
76 Если (IREE_UNLIKELY(!iree_host_size_checked_mul(length / 4, 3, &groups_size)))
77   Возвращает IREE_HOST_SIZE_MAX
79 Объявляет — iree_host_size_t remainder_size = (length % 4) ? (length % 4) - 1 : 0;
80 Объявляет — iree_host_size_t result = 0;
81 Если (IREE_UNLIKELY( !iree_host_size_checked_add(groups_size, remainder_size, &result)))
83   Возвращает IREE_HOST_SIZE_MAX
85 Возвращает result
```

<a id="sym-279718"></a>

## iree_base64_decode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/base64.h, строка 101 · prototype

```
iree_status_t iree_base64_decode(iree_string_view_t encoded,iree_byte_span_t out_buffer,iree_host_size_t * out_length)
```

Комментарий исходника

```
Decodes base64-encoded data into |out_buffer|.

|out_buffer.data_length| must be at least iree_base64_decoded_size(encoded)
bytes. On success, |out_length| receives the actual decoded byte count.

Empty input is valid and produces 0 decoded bytes.

Returns:
IREE_STATUS_OK on success.
IREE_STATUS_INVALID_ARGUMENT for invalid base64 characters, invalid
padding, or input length that cannot represent valid base64 (length
mod 4 == 1 without padding).
IREE_STATUS_OUT_OF_RANGE if |out_buffer.data_length| is too small.
```

<a id="sym-279719"></a>

## iree_cpu_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/cpu.h, строка 24 · prototype

```
void iree_cpu_initialize(iree_allocator_t temp_allocator)
```

Комментарий исходника

```
Initializes cached CPU data using |temp_allocator| for any temporary
allocations required during initialization.
```

<a id="sym-279720"></a>

## iree_cpu_initialize_with_data

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/cpu.h, строка 28 · prototype

```
void iree_cpu_initialize_with_data(iree_host_size_t field_count,const uint64_t * fields)
```

Комментарий исходника

```
Initializes cached CPU data with the given fields.
Extraneous fields will be ignored and unspecified fields will be set to zero.
```

<a id="sym-279721"></a>

## iree_cpu_data_fields

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/cpu.h, строка 34 · prototype

```
const uint64_t * iree_cpu_data_fields(void)
```

Комментарий исходника

```
Returns all fields up to IREE_CPU_DATA_FIELD_COUNT.
Data will be zeroed until initialized with iree_cpu_initialize.
See iree/schemas/cpu_data.h for interpretation.
```

<a id="sym-279722"></a>

## iree_cpu_data_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/cpu.h, строка 47 · prototype

```
uint64_t iree_cpu_data_field(iree_host_size_t field)
```

Комментарий исходника

```
Returns the CPU data field or zero if the field is not available.
Data will be zeroed until initialized with iree_cpu_initialize.
See iree/schemas/cpu_data.h for interpretation.

Common usage:
if (iree_all_bits_set(iree_cpu_data_field(0),
IREE_CPU_DATA0_ARM_64_DOTPROD)) {
// Bit is set and known true.
} else {
// Bit is unset but _may_ be true (CPU data not available, etc).
}
```

<a id="sym-279723"></a>

## iree_cpu_read_data

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/cpu.h, строка 53 · prototype

```
void iree_cpu_read_data(iree_host_size_t field_count,uint64_t * out_fields)
```

Комментарий исходника

```
Queries the CPU data from the system and stores it into |out_fields|.
Up to |field_count| fields will be written and if greater than the number
available the remaining fields will be set to zero.
See iree/schemas/cpu_data.h for interpretation.
```

<a id="sym-279724"></a>

## iree_cpu_lookup_data_by_key

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/cpu.h, строка 57 · prototype

```
iree_status_t iree_cpu_lookup_data_by_key(iree_string_view_t key,int64_t * IREE_RESTRICT out_value)
```

Комментарий исходника

```
Looks up a canonical value in the CPU data fields.
Keys are defined in iree/schemas/cpu_data.h.
```

<a id="sym-279725"></a>

## iree_cpu_query_processor_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/cpu.h, строка 68 · prototype

```
iree_cpu_processor_id_t iree_cpu_query_processor_id(void)
```

Комментарий исходника

```
Returns the ID of the logical processor executing this code.
```

<a id="sym-279726"></a>

## iree_cpu_requery_processor_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/cpu.h, строка 74 · prototype

```
void iree_cpu_requery_processor_id(iree_cpu_processor_tag_t * IREE_RESTRICT tag,iree_cpu_processor_id_t * IREE_RESTRICT processor_id)
```

Комментарий исходника

```
Returns the ID of the logical processor executing this code, using |tag| to
memoize the query in cases where it does not change frequently.
|tag| must be initialized to 0 on first call and may be reset to 0 by the
caller at any time to invalidate the cached result.
```

<a id="sym-279727"></a>

## iree_csprng_fill

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/csprng.h, строка 44 · prototype

```
IREE_API_EXPORT iree_status_t iree_csprng_fill(iree_byte_span_t buffer)
```

Комментарий исходника

```
Fills |buffer| with cryptographically random data.

This function blocks until all requested bytes are available. On modern
systems this completes immediately; blocking only occurs during early boot
before the entropy pool is initialized (extremely rare in practice).

Returns IREE_STATUS_INTERNAL on platform RNG failure (should not happen
on correctly configured systems).
```

<a id="sym-279728"></a>

## iree_debug_break

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/debugging.h, строка 37 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE void iree_debug_break(void)
```

AST · строки 37–54

```
38 Ветка препроцессора — #if IREE_HAVE_BUILTIN(__builtin_debugtrap)
39   Вызывает __builtin_debugtrap()
40   Ветка препроцессора — #elif defined(IREE_PLATFORM_WINDOWS)
41     Вызывает __debugbreak()
42     Ветка препроцессора — #elif defined(IREE_ARCH_ARM_32)
43       Операция — __asm__ volatile(".inst 0xe7f001f0")
44       Ветка препроцессора — #elif defined(IREE_ARCH_ARM_64)
45         Операция — __asm__ volatile(".inst 0xd4200000")
46         Ветка препроцессора — #elif defined(IREE_ARCH_X86_32) || defined(IREE_ARCH_X86_64)
47           Операция — __asm__ volatile("int $0x03")
48           Ветка препроцессора — #elif defined(IREE_PLATFORM_EMSCRIPTEN)
49             Вызывает EM_ASM({ debugger; })
50             Ветка препроцессора — #else
52               Вызывает __builtin_trap()
```

<a id="sym-279729"></a>

## iree_dynamic_library_load_from_file

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/dynamic_library.h, строка 33 · prototype

```
iree_status_t iree_dynamic_library_load_from_file(const char * file_path,iree_dynamic_library_flags_t flags,iree_allocator_t allocator,iree_dynamic_library_t ** out_library)
```

Комментарий исходника

```
Loads a system library using both the system library load paths and the given
file name. The path may may be absolute or relative.

For process-wide search control the LD_LIBRARY_PATH (Linux) or PATH (Windows)
is used in addition to the default search path rules of the platform.
```

<a id="sym-279730"></a>

## iree_dynamic_library_load_from_files

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/dynamic_library.h, строка 43 · prototype

```
iree_status_t iree_dynamic_library_load_from_files(iree_host_size_t search_path_count,const char * const * search_paths,iree_dynamic_library_flags_t flags,iree_allocator_t allocator,iree_dynamic_library_t ** out_library)
```

Комментарий исходника

```
Loads a system library using both the system library load paths and the given
search path/alternative file names. The paths may may be absolute or
relative.

For process-wide search control the LD_LIBRARY_PATH (Linux) or PATH (Windows)
is used in addition to the default search path rules of the platform.
```

<a id="sym-279731"></a>

## iree_dynamic_library_load_from_memory

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/dynamic_library.h, строка 51 · prototype

```
iree_status_t iree_dynamic_library_load_from_memory(iree_string_view_t identifier,iree_const_byte_span_t buffer,iree_dynamic_library_flags_t flags,iree_allocator_t allocator,iree_dynamic_library_t ** out_library)
```

Комментарий исходника

```
Opens a dynamic library from a range of bytes in memory.
|identifier| will be used as the module name in debugging/profiling tools.
|buffer| must remain live for the lifetime of the library.
```

<a id="sym-279732"></a>

## iree_dynamic_library_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/dynamic_library.h, строка 57 · prototype

```
void iree_dynamic_library_retain(iree_dynamic_library_t * library)
```

Комментарий исходника

```
Retains the given |library| for the caller.
```

<a id="sym-279733"></a>

## iree_dynamic_library_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/dynamic_library.h, строка 60 · prototype

```
void iree_dynamic_library_release(iree_dynamic_library_t * library)
```

Комментарий исходника

```
Releases the given |library| from the caller.
```

<a id="sym-279734"></a>

## iree_dynamic_library_lookup_symbol

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/dynamic_library.h, строка 63 · prototype

```
iree_status_t iree_dynamic_library_lookup_symbol(iree_dynamic_library_t * library,const char * symbol_name,void ** out_fn)
```

Комментарий исходника

```
Performs a symbol lookup in the dynamic library exports.
```

<a id="sym-279735"></a>

## iree_dynamic_library_try_lookup_symbol

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/dynamic_library.h, строка 69 · prototype

```
void * iree_dynamic_library_try_lookup_symbol(iree_dynamic_library_t * library,const char * symbol_name)
```

Комментарий исходника

```
Tries to lookup a symbol from the dynamic library exports without creating
a status. Returns NULL if the symbol is not found. Use
iree_dynamic_library_lookup_symbol if error details are needed.
```

<a id="sym-279736"></a>

## iree_dynamic_library_attach_symbols_from_file

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/dynamic_library.h, строка 74 · prototype

```
iree_status_t iree_dynamic_library_attach_symbols_from_file(iree_dynamic_library_t * library,const char * file_path)
```

Комментарий исходника

```
Loads a debug database (PDB/DWARF/etc) from the given path providing debug
symbols for this library and attaches it to the symbol store (if active).
```

<a id="sym-279737"></a>

## iree_dynamic_library_attach_symbols_from_memory

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/dynamic_library.h, строка 80 · prototype

```
iree_status_t iree_dynamic_library_attach_symbols_from_memory(iree_dynamic_library_t * library,iree_const_byte_span_t buffer)
```

Комментарий исходника

```
Loads a debug database (PDB/DWARF/etc) from a range of bytes in memory and
attaches it to the symbol store (if active). |buffer| must remain live for
the lifetime of the library.
```

<a id="sym-279738"></a>

## iree_dynamic_library_append_symbol_path_to_builder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/dynamic_library.h, строка 87 · prototype

```
iree_status_t iree_dynamic_library_append_symbol_path_to_builder(void * for_symbol,iree_string_builder_t * builder)
```

Комментарий исходника

```
Queries the operating system for the for the full path of the dynamic
library in which |for_symbol| is located. For symbols not in a dynamic
library, the behavior is implementation dependent (i.e. it may return
a failure status or it may return a path to an executable, etc).
```

<a id="sym-279739"></a>

## iree_event_pool_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/event_pool.h, строка 23 · prototype

```
iree_status_t iree_event_pool_allocate(iree_host_size_t available_capacity,iree_allocator_t host_allocator,iree_event_pool_t ** out_event_pool)
```

Комментарий исходника

```
Allocates a new event pool with up to |available_capacity| events.
```

<a id="sym-279740"></a>

## iree_event_pool_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/event_pool.h, строка 30 · prototype

```
void iree_event_pool_free(iree_event_pool_t * event_pool)
```

Комментарий исходника

```
Deallocates an event pool and destroys all events.
All events that were acquired from the pool must have already been released
back to it prior to deallocation.
```

<a id="sym-279741"></a>

## iree_event_pool_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/event_pool.h, строка 36 · prototype

```
iree_status_t iree_event_pool_acquire(iree_event_pool_t * event_pool,iree_host_size_t event_count,iree_event_t * out_events)
```

Комментарий исходника

```
Acquires one or more events from the event pool.
The returned events will be unsignaled and ready for use. Callers may set and
reset the events as much as they want prior to releasing them back to the
pool with iree_event_pool_release.
```

<a id="sym-279742"></a>

## iree_event_pool_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/event_pool.h, строка 41 · prototype

```
void iree_event_pool_release(iree_event_pool_t * event_pool,iree_host_size_t event_count,iree_event_t * events)
```

Комментарий исходника

```
Releases one or more events back to the block pool.
```

<a id="sym-279743"></a>

## iree_flatcc___IncludeWorkaround__const_ptr_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/flatcc/dummy_reader.h, строка 46 · function

```
const iree_flatcc___IncludeWorkaround_t * iree_flatcc___IncludeWorkaround__const_ptr_add(const iree_flatcc___IncludeWorkaround_t * p,size_t i)
```

AST · строки 46–46

```
46 Возвращает p + i
```

<a id="sym-279744"></a>

## iree_flatcc___IncludeWorkaround__ptr_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/flatcc/dummy_reader.h, строка 47 · function

```
iree_flatcc___IncludeWorkaround_t * iree_flatcc___IncludeWorkaround__ptr_add(iree_flatcc___IncludeWorkaround_t * p,size_t i)
```

AST · строки 47–47

```
47 Возвращает p + i
```

<a id="sym-279745"></a>

## iree_flatcc___IncludeWorkaround_vec_at

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/flatcc/dummy_reader.h, строка 48 · function

```
iree_flatcc___IncludeWorkaround_struct_t iree_flatcc___IncludeWorkaround_vec_at(iree_flatcc___IncludeWorkaround_vec_t vec,size_t i)
```

Границы Ctags · строки 48–50

```
50 Возвращает 4
```

<a id="sym-279746"></a>

## iree_flatcc___IncludeWorkaround_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/flatcc/dummy_verifier.h, строка 13 · function

```
int iree_flatcc___IncludeWorkaround_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_struct_as_root с аргументами buf, bufsiz, iree_flatcc___IncludeWorkaround_identifier, 4, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает flatcc_verify_struct_as_root(buf, bufsiz, iree_flatcc___IncludeWorkaround_identifier, 4, 4)
```

<a id="sym-279747"></a>

## iree_flatcc___IncludeWorkaround_verify_as_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/flatcc/dummy_verifier.h, строка 18 · function

```
int iree_flatcc___IncludeWorkaround_verify_as_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_struct_as_root_with_size с аргументами buf, bufsiz, iree_flatcc___IncludeWorkaround_identifier, 4, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает flatcc_verify_struct_as_root_with_size(buf, bufsiz, iree_flatcc___IncludeWorkaround_identifier, 4, 4)
```

<a id="sym-279748"></a>

## iree_flatcc___IncludeWorkaround_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/flatcc/dummy_verifier.h, строка 23 · function

```
int iree_flatcc___IncludeWorkaround_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_struct_as_typed_root с аргументами buf, bufsiz, iree_flatcc___IncludeWorkaround_type_hash, 4, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает flatcc_verify_struct_as_typed_root(buf, bufsiz, iree_flatcc___IncludeWorkaround_type_hash, 4, 4)
```

<a id="sym-279749"></a>

## iree_flatcc___IncludeWorkaround_verify_as_typed_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/flatcc/dummy_verifier.h, строка 28 · function

```
int iree_flatcc___IncludeWorkaround_verify_as_typed_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_struct_as_typed_root_with_size с аргументами buf, bufsiz, iree_flatcc___IncludeWorkaround_type_hash, 4, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает flatcc_verify_struct_as_typed_root_with_size(buf, bufsiz, iree_flatcc___IncludeWorkaround_type_hash, 4, 4)
```

<a id="sym-279750"></a>

## iree_flatcc___IncludeWorkaround_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/flatcc/dummy_verifier.h, строка 33 · function

```
int iree_flatcc___IncludeWorkaround_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_struct_as_typed_root с аргументами buf, bufsiz, thash, 4, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает flatcc_verify_struct_as_typed_root(buf, bufsiz, thash, 4, 4)
```

<a id="sym-279751"></a>

## iree_flatcc___IncludeWorkaround_verify_as_root_with_type_hash_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/flatcc/dummy_verifier.h, строка 38 · function

```
int iree_flatcc___IncludeWorkaround_verify_as_root_with_type_hash_and_size(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_struct_as_typed_root_with_size с аргументами buf, bufsiz, thash, 4, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает flatcc_verify_struct_as_typed_root_with_size(buf, bufsiz, thash, 4, 4)
```

<a id="sym-279752"></a>

## iree_flatcc___IncludeWorkaround_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/flatcc/dummy_verifier.h, строка 43 · function

```
int iree_flatcc___IncludeWorkaround_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_struct_as_root с аргументами buf, bufsiz, fid, 4, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает flatcc_verify_struct_as_root(buf, bufsiz, fid, 4, 4)
```

<a id="sym-279753"></a>

## iree_flatcc___IncludeWorkaround_verify_as_root_with_identifier_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/flatcc/dummy_verifier.h, строка 48 · function

```
int iree_flatcc___IncludeWorkaround_verify_as_root_with_identifier_and_size(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_struct_as_root_with_size с аргументами buf, bufsiz, fid, 4, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает flatcc_verify_struct_as_root_with_size(buf, bufsiz, fid, 4, 4)
```

<a id="sym-279754"></a>

## iree_fpu_state_push

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/fpu_state.h, строка 48 · prototype

```
iree_fpu_state_t iree_fpu_state_push(iree_fpu_state_flags_t flags)
```

Комментарий исходника

```
Pushes a new floating-point unit (FPU) state for the current thread.
May lead to a pipeline flush; avoid if possible.
```

<a id="sym-279755"></a>

## iree_fpu_state_pop

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/fpu_state.h, строка 52 · prototype

```
void iree_fpu_state_pop(iree_fpu_state_t state)
```

Комментарий исходника

```
Restores the FPU state of the thread to its original value.
May lead to a pipeline flush; avoid if possible.
```

<a id="sym-279756"></a>

## iree_json_infer_value_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 65 · function

```
iree_json_value_type_t iree_json_infer_value_type(char c)
```

AST · строки 65–82

```
66 Выбор ветви — switch (c)
67   Ветка '"'
68     Возвращает IREE_JSON_VALUE_TYPE_STRING
69   Ветка '{'
70     Возвращает IREE_JSON_VALUE_TYPE_OBJECT
71   Ветка '['
72     Возвращает IREE_JSON_VALUE_TYPE_ARRAY
73   Ветка 't'
74     Возвращает IREE_JSON_VALUE_TYPE_TRUE
75   Ветка 'f'
76     Возвращает IREE_JSON_VALUE_TYPE_FALSE
77   Ветка 'n'
78     Возвращает IREE_JSON_VALUE_TYPE_NULL
79   Ветка default
80     Возвращает IREE_JSON_VALUE_TYPE_NUMBER
```

<a id="sym-279757"></a>

## iree_json_consume_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 94 · prototype

```
iree_status_t iree_json_consume_value(iree_string_view_t * str,iree_string_view_t * out_value)
```

Комментарий исходника

```
Consumes any JSON value from |str| and returns it.
Handles strings, numbers, objects, arrays, true, false, and null.
Leading whitespace is trimmed. On success, |str| points after the value.
```

<a id="sym-279758"></a>

## iree_json_consume_keyword

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 99 · prototype

```
iree_status_t iree_json_consume_keyword(iree_string_view_t * str,iree_string_view_t keyword,iree_string_view_t * out_value)
```

Комментарий исходника

```
Consumes the literal |keyword| from |str|.
Returns the keyword in |out_value| on success.
```

<a id="sym-279759"></a>

## iree_json_consume_number

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 106 · prototype

```
iree_status_t iree_json_consume_number(iree_string_view_t * str,iree_string_view_t * out_value)
```

Комментарий исходника

```
Consumes a JSON number from |str|.
Handles integers, negative numbers, decimals, and scientific notation.
The returned value is the raw string span; use iree_json_parse_* to convert.
```

<a id="sym-279760"></a>

## iree_json_consume_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 112 · prototype

```
iree_status_t iree_json_consume_string(iree_string_view_t * str,iree_string_view_t * out_value)
```

Комментарий исходника

```
Consumes a JSON string from |str|.
The returned value excludes the surrounding quotes but includes any escape
sequences as-is. Use iree_json_unescape_string() to decode escape sequences.
```

<a id="sym-279761"></a>

## iree_json_consume_object

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 117 · prototype

```
iree_status_t iree_json_consume_object(iree_string_view_t * str,iree_string_view_t * out_value)
```

Комментарий исходника

```
Consumes a JSON object from |str|, including all nested content.
The returned value includes the surrounding braces: {"key": value}
```

<a id="sym-279762"></a>

## iree_json_consume_array

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 122 · prototype

```
iree_status_t iree_json_consume_array(iree_string_view_t * str,iree_string_view_t * out_value)
```

Комментарий исходника

```
Consumes a JSON array from |str|, including all nested content.
The returned value includes the surrounding brackets: [value, ...]
```

<a id="sym-279763"></a>

## iree_json_enumerate_object

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 145 · prototype

```
iree_status_t iree_json_enumerate_object(iree_string_view_t object_value,iree_json_object_visitor_fn_t visitor,void * user_data)
```

Комментарий исходника

```
Enumerates all key-value pairs in a JSON object.
|object_value| must include the surrounding braces.
The visitor is called for each key-value pair in order.
Returning IREE_STATUS_CANCELLED from the visitor stops enumeration early
(not treated as an error). Use iree_status_from_code(IREE_STATUS_CANCELLED)
to avoid allocation.
```

<a id="sym-279764"></a>

## iree_json_lookup_object_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 153 · prototype

```
iree_status_t iree_json_lookup_object_value(iree_string_view_t object_value,iree_string_view_t key,iree_string_view_t * out_value)
```

Комментарий исходника

```
Looks up a key in a JSON object and returns its value.
|object_value| must include the surrounding braces.
|key| is matched exactly (escape sequences are not compared semantically).
Returns IREE_STATUS_NOT_FOUND if the key is not present in the object.
```

<a id="sym-279765"></a>

## iree_json_try_lookup_object_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 166 · prototype

```
iree_status_t iree_json_try_lookup_object_value(iree_string_view_t object_value,iree_string_view_t key,iree_string_view_t * out_value)
```

Комментарий исходника

```
Looks up a key in a JSON object and returns its value, with missing key OK.
|object_value| must include the surrounding braces.
|key| is matched exactly (escape sequences are not compared semantically).
Returns an empty string view in |out_value| if the key is not found (not an
error). This variant is useful for optional fields where missing is valid.

NOTE: The returned iree_status_t MUST be handled (via IREE_RETURN_IF_ERROR or
iree_status_ignore) even though missing keys are not errors. Ignoring the
return value leaks status storage on parse errors.
```

<a id="sym-279766"></a>

## iree_json_enumerate_array

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 189 · prototype

```
iree_status_t iree_json_enumerate_array(iree_string_view_t array_value,iree_json_array_visitor_fn_t visitor,void * user_data)
```

Комментарий исходника

```
Enumerates all elements in a JSON array.
|array_value| must include the surrounding brackets.
The visitor is called for each element in order with its index.
Returning IREE_STATUS_CANCELLED from the visitor stops enumeration early
(not treated as an error). Use iree_status_from_code(IREE_STATUS_CANCELLED)
to avoid allocation.
```

<a id="sym-279767"></a>

## iree_json_enumerate_array_typed

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 213 · prototype

```
iree_status_t iree_json_enumerate_array_typed(iree_string_view_t array_value,iree_json_array_visitor_typed_fn_t visitor,void * user_data)
```

Комментарий исходника

```
Enumerates all elements in a JSON array with type information.
|array_value| must include the surrounding brackets.
The visitor is called for each element with its index and inferred type.
The type is determined from the first character of raw JSON before any
processing (e.g., before quotes are stripped from strings).
Returning IREE_STATUS_CANCELLED from the visitor stops enumeration early
(not treated as an error). Use iree_status_from_code(IREE_STATUS_CANCELLED)
to avoid allocation.
```

<a id="sym-279768"></a>

## iree_json_array_length

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 219 · prototype

```
iree_status_t iree_json_array_length(iree_string_view_t array_value,iree_host_size_t * out_length)
```

Комментарий исходника

```
Returns the number of elements in a JSON array.
|array_value| must include the surrounding brackets.
```

<a id="sym-279769"></a>

## iree_json_array_get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 225 · prototype

```
iree_status_t iree_json_array_get(iree_string_view_t array_value,iree_host_size_t index,iree_string_view_t * out_value)
```

Комментарий исходника

```
Gets the element at |index| from a JSON array.
|array_value| must include the surrounding brackets.
Returns IREE_STATUS_OUT_OF_RANGE if |index| is beyond the array bounds.
```

<a id="sym-279770"></a>

## iree_json_enumerate_lines

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 257 · prototype

```
iree_status_t iree_json_enumerate_lines(iree_string_view_t input,iree_json_line_visitor_fn_t visitor,void * user_data)
```

Комментарий исходника

```
Enumerates JSON values in a JSONL (newline-delimited JSON) input.
Each non-empty line is parsed as a complete JSON value.
Empty lines and lines containing only whitespace are skipped.
The visitor receives both the 1-based physical line number (for error
reporting) and the 0-based entry index (for array-like access).
Returning IREE_STATUS_CANCELLED from the visitor stops enumeration early
(not treated as an error). Use iree_status_from_code(IREE_STATUS_CANCELLED)
to avoid allocation.
```

<a id="sym-279771"></a>

## iree_json_unescape_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 282 · prototype

```
iree_status_t iree_json_unescape_string(iree_string_view_t escaped_string,iree_host_size_t out_string_capacity,char * out_string,iree_host_size_t * out_string_length)
```

Комментарий исходника

```
Unescapes a JSON string value, writing UTF-8 to the output buffer.
|escaped_string| is the raw string content (without surrounding quotes).
|out_string_capacity| is the size of the output buffer in bytes.
|out_string| receives the unescaped UTF-8 string (not NUL-terminated).
|out_string_length| receives the actual length written.

If |out_string_capacity| is 0 or |out_string| is NULL, only computes the
required length and returns it in |out_string_length|.

Handles all RFC 8259 escape sequences:
\" \\ \/ \b \f \n \r \t  - single character escapes
\uNNNN                   - basic multilingual plane codepoints
\uD800-\uDBFF \uDC00-\uDFFF - surrogate pairs for codepoints > U+FFFF

Returns IREE_STATUS_RESOURCE_EXHAUSTED if buffer is too small, with
|out_string_length| set to the required size.
Returns IREE_STATUS_INVALID_ARGUMENT for invalid escape sequences.
```

<a id="sym-279772"></a>

## iree_json_parse_int64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 293 · prototype

```
iree_status_t iree_json_parse_int64(iree_string_view_t value,int64_t * out)
```

Комментарий исходника

```
Parses a JSON number as a signed 64-bit integer.
Handles negative numbers. Returns error for floats or out-of-range values.
```

<a id="sym-279773"></a>

## iree_json_parse_uint64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 297 · prototype

```
iree_status_t iree_json_parse_uint64(iree_string_view_t value,uint64_t * out)
```

Комментарий исходника

```
Parses a JSON number as an unsigned 64-bit integer.
Returns error for negative numbers, floats, or out-of-range values.
```

<a id="sym-279774"></a>

## iree_json_parse_double

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 301 · prototype

```
iree_status_t iree_json_parse_double(iree_string_view_t value,double * out)
```

Комментарий исходника

```
Parses a JSON number as a double-precision float.
Handles integers, decimals, and scientific notation.
```

<a id="sym-279775"></a>

## iree_json_parse_bool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 305 · prototype

```
iree_status_t iree_json_parse_bool(iree_string_view_t value,bool * out)
```

Комментарий исходника

```
Parses a JSON boolean ("true" or "false") to a bool.
Returns error for any other value including "null".
```

<a id="sym-279776"></a>

## iree_json_lookup_bool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 310 · prototype

```
iree_status_t iree_json_lookup_bool(iree_string_view_t object_value,iree_string_view_t key,bool * out)
```

Комментарий исходника

```
Looks up a required boolean field.
Returns error if the key is not found, the value is "null", or the value is
not a valid boolean ("true" or "false").
```

<a id="sym-279777"></a>

## iree_json_lookup_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 319 · prototype

```
iree_status_t iree_json_lookup_string(iree_string_view_t object_value,iree_string_view_t key,iree_mutable_string_view_t buffer,iree_host_size_t * out_length)
```

Комментарий исходника

```
Looks up a required string field, unescapes it, and writes to |buffer|.
Returns error if the key is not found, the value is "null", or the buffer is
too small for the unescaped content.

|buffer| provides the output storage (data and capacity via size).
|out_length| receives the actual length written (not NUL-terminated).
```

<a id="sym-279778"></a>

## iree_json_try_lookup_bool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 327 · prototype

```
iree_status_t iree_json_try_lookup_bool(iree_string_view_t object_value,iree_string_view_t key,bool default_value,bool * out)
```

Комментарий исходника

```
Looks up an optional boolean field with a default value.
Returns |default_value| if the key is not found or the value is "null".
Returns error if the value is present but not a valid boolean.
```

<a id="sym-279779"></a>

## iree_json_try_lookup_int64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 334 · prototype

```
iree_status_t iree_json_try_lookup_int64(iree_string_view_t object_value,iree_string_view_t key,int64_t default_value,int64_t * out)
```

Комментарий исходника

```
Looks up an optional int64 field with a default value.
Returns |default_value| if the key is not found or the value is "null".
Returns error if the value is present but not a valid integer.
```

<a id="sym-279780"></a>

## iree_json_try_lookup_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 345 · prototype

```
iree_status_t iree_json_try_lookup_string(iree_string_view_t object_value,iree_string_view_t key,iree_string_view_t default_value,iree_mutable_string_view_t buffer,iree_host_size_t * out_length)
```

Комментарий исходника

```
Looks up an optional string field, unescapes it, and writes to |buffer|.
Returns |default_value| copied to buffer if key is not found or value is
"null". Returns error if value is present but not a string, or if the buffer
is too small for the unescaped content.

|buffer| provides the output storage (data and capacity via size).
|out_length| receives the actual length written (not NUL-terminated).
```

<a id="sym-279781"></a>

## iree_json_validate_object_keys

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 364 · prototype

```
iree_status_t iree_json_validate_object_keys(iree_string_view_t object_value,const iree_string_view_t * allowed_keys,iree_host_size_t allowed_key_count)
```

Комментарий исходника

```
Validates that a JSON object contains only allowed keys.
Returns error listing unknown keys if any are found.
Example error: "unknown keys in object: foo, bar (supported: type, vocab)"

|object_value| must include the surrounding braces: {"key": value, ...}
|allowed_keys| is an array of allowed key names.
|allowed_key_count| is the number of elements in the allowed_keys array.

Keys are matched exactly (escape sequences are not compared semantically).
```

<a id="sym-279782"></a>

## iree_json_parse_codepoint

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/json.h, строка 377 · prototype

```
iree_status_t iree_json_parse_codepoint(iree_string_view_t value,uint32_t default_codepoint,uint32_t * out_codepoint)
```

Комментарий исходника

```
Parses a single Unicode codepoint from a JSON string value.
First unescapes the string to handle \uNNNN sequences, then decodes the first
UTF-8 codepoint from the result.
Returns |default_codepoint| if |value| is empty or results in empty string.
Returns error if the string contains invalid UTF-8 or is too long.
```

<a id="sym-279783"></a>

## iree_math_rotl_u64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 48 · function

```
uint64_t iree_math_rotl_u64(const uint64_t n,uint32_t c)
```

AST · строки 48–53

```
49 Объявляет — const uint32_t mask = 8 * sizeof(n) - 1;
50 Обновляет c операцией &= с mask
51 Если (!c)
51   Возвращает n
52 Возвращает (n << c) | (n >> (64 - c))
```

<a id="sym-279784"></a>

## iree_math_rotr_u64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 60 · function

```
uint64_t iree_math_rotr_u64(const uint64_t n,uint32_t c)
```

AST · строки 60–65

```
61 Объявляет — const uint32_t mask = 8 * sizeof(n) - 1;
62 Обновляет c операцией &= с mask
63 Если (!c)
63   Возвращает n
64 Возвращает (n >> c) | (n << ((-c) & mask))
```

<a id="sym-279785"></a>

## iree_math_count_leading_zeros_u32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 71 · function

```
int iree_math_count_leading_zeros_u32(const uint32_t n)
```

AST · строки 71–98

```
72 Ветка препроцессора — #if defined(IREE_COMPILER_MSVC_COMPAT)
73   Объявляет — unsigned long result = 0;
74   Если (_BitScanReverse(&result, n))
75     Возвращает (int)(31 - result)
77   Возвращает 32
78   Ветка препроцессора — #elif defined(IREE_COMPILER_GCC_COMPAT)
79     Ветка препроцессора — #if defined(__LCZNT__)
85       Возвращает (int)__lzcnt32(n)
89     Если (n == 0)
89       Возвращает 32
94     Возвращает (int)__builtin_clz(n)
95     Ветка препроцессора — #else
96       Операция — #error No clz for this arch.
```

<a id="sym-279786"></a>

## iree_math_count_leading_zeros_u64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 100 · function

```
int iree_math_count_leading_zeros_u64(uint64_t n)
```

AST · строки 100–142

```
101 Ветка препроцессора — #if defined(IREE_COMPILER_MSVC_COMPAT) && \
104   Объявляет — unsigned long result = 0;
105   Если (_BitScanReverse64(&result, n))
106     Возвращает (int)(63 - result)
108   Возвращает 64
109   Ветка препроцессора — #elif defined(IREE_COMPILER_MSVC_COMPAT)
111     Объявляет — unsigned long result = 0;
112     Если ((n >> 32) && _BitScanReverse(&result, n >> 32))
113       Возвращает (int)(31 - result)
115     Если (_BitScanReverse(&result, n))
116       Возвращает (int)(63 - result)
118     Возвращает 64
119     Ветка препроцессора — #elif defined(IREE_COMPILER_GCC_COMPAT)
120       Ветка препроцессора — #if defined(__LCZNT__)
126         Возвращает __lzcnt64(n)
127         Ветка препроцессора — #elif defined(__aarch64__) || defined(__powerpc64__)
129           Возвращает (int)__builtin_clzll(n)
132       Если (!n)
132         Возвращает 64
138       Возвращает (int)__builtin_clzll(n)
139       Ветка препроцессора — #else
140         Операция — #error No clz for this arch.
```

<a id="sym-279787"></a>

## iree_math_count_trailing_zeros_u32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 144 · function

```
int iree_math_count_trailing_zeros_u32(uint32_t n)
```

AST · строки 144–161

```
145 Ветка препроцессора — #if defined(IREE_COMPILER_MSVC_COMPAT)
146   Объявляет — unsigned long result = 0;
147   Вызывает _BitScanForward(&result, n)
148   Возвращает (int)result
149   Ветка препроцессора — #elif defined(IREE_COMPILER_GCC_COMPAT)
150     Возвращает (int)__builtin_ctz(n)
151     Ветка препроцессора — #else
152       Объявляет — int c = 31;
153       Обновляет n операцией &= с ~n + 1
154       Если (n & 0x0000FFFFu)
154         Обновляет c операцией -= с 16
155       Если (n & 0x00FF00FFu)
155         Обновляет c операцией -= с 8
156       Если (n & 0x0F0F0F0Fu)
156         Обновляет c операцией -= с 4
157       Если (n & 0x33333333u)
157         Обновляет c операцией -= с 2
158       Если (n & 0x55555555u)
158         Обновляет c операцией -= с 1
159       Возвращает c
```

<a id="sym-279788"></a>

## iree_math_count_trailing_zeros_u64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 163 · function

```
int iree_math_count_trailing_zeros_u64(uint64_t n)
```

AST · строки 163–194

```
164 Ветка препроцессора — #if defined(IREE_COMPILER_MSVC_COMPAT) && defined(IREE_PTR_SIZE_64)
165   Объявляет — unsigned long result = 0;
166   Вызывает _BitScanForward64(&result, n)
167   Возвращает (int)result
168   Ветка препроцессора — #elif defined(IREE_COMPILER_MSVC_COMPAT) && defined(IREE_PTR_SIZE_32)
169     Объявляет — unsigned long result = 0;
170     Если ((uint32_t)(n) == 0)
171       Вызывает _BitScanForward(&result, n >> 32)
172       Возвращает result + 32
174     Вызывает _BitScanForward(&result, n)
175     Возвращает (int)result
176     Ветка препроцессора — #elif defined(IREE_COMPILER_GCC_COMPAT)
182       Возвращает __builtin_ctzll(n)
183       Ветка препроцессора — #else
184         Объявляет — int c = 63;
185         Обновляет n операцией &= с ~n + 1
186         Если (n & 0x00000000FFFFFFFFull)
186           Обновляет c операцией -= с 32
187         Если (n & 0x0000FFFF0000FFFFull)
187           Обновляет c операцией -= с 16
188         Если (n & 0x00FF00FF00FF00FFull)
188           Обновляет c операцией -= с 8
189         Если (n & 0x0F0F0F0F0F0F0F0Full)
189           Обновляет c операцией -= с 4
190         Если (n & 0x3333333333333333ull)
190           Обновляет c операцией -= с 2
191         Если (n & 0x5555555555555555ull)
191           Обновляет c операцией -= с 1
192         Возвращает c
```

<a id="sym-279789"></a>

## iree_math_count_ones_u32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 201 · function

```
int iree_math_count_ones_u32(uint32_t n)
```

AST · строки 201–211

```
202 Ветка препроцессора — #if defined(IREE_COMPILER_MSVC_COMPAT)
203   Возвращает __popcnt(n)
204   Ветка препроцессора — #elif defined(IREE_COMPILER_GCC_COMPAT)
205     Возвращает __builtin_popcount(n)
206     Ветка препроцессора — #else
207       Обновляет n операцией -= с ((n >> 1) & 0x55555555u)
208       Записывает в n значение ((n >> 2) & 0x33333333u) + (n & 0x33333333u)
209       Возвращает (int)((((n + (n >> 4)) & 0x0F0F0F0Fu) * 0x01010101u) >> 24)
```

<a id="sym-279790"></a>

## iree_math_count_ones_u64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 214 · function

```
int iree_math_count_ones_u64(uint64_t n)
```

AST · строки 214–223

```
215 Ветка препроцессора — #if defined(IREE_COMPILER_MSVC_COMPAT) && defined(IREE_PTR_SIZE_64)
216   Возвращает __popcnt64(n)
217   Ветка препроцессора — #elif defined(IREE_COMPILER_GCC_COMPAT)
218     Возвращает __builtin_popcountll(n)
219     Ветка препроцессора — #else
220       Возвращает iree_math_count_ones_u32(n >> 32) + iree_math_count_ones_u32(n & 0xFFFFFFFFu)
```

<a id="sym-279791"></a>

## iree_math_round_up_to_pow2_u32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 239 · function

```
uint32_t iree_math_round_up_to_pow2_u32(uint32_t n)
```

AST · строки 239–255

```
240 Ветка препроцессора — #if 0 // golf required; can be bloated
241   Объявляет — const uint32_t i = (n != 1);
242   Возвращает (1 + i) << ((iree_math_count_leading_zeros_u32(n - i) ^ 31))
243   Ветка препроцессора — #elif 0 // golf required; can be bloated
244     Возвращает n == 1 ? 1u : 2u << ((iree_math_count_leading_zeros_u32(n - 1) ^ 31))
245     Ветка препроцессора — #else
247       Операция — n--
248       Обновляет n операцией |= с n >> 1
249       Обновляет n операцией |= с n >> 2
250       Обновляет n операцией |= с n >> 4
251       Обновляет n операцией |= с n >> 8
252       Обновляет n операцией |= с n >> 16
253       Возвращает n + 1
```

<a id="sym-279792"></a>

## iree_math_round_up_to_pow2_u64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 259 · function

```
uint64_t iree_math_round_up_to_pow2_u64(uint64_t n)
```

AST · строки 259–277

```
260 Ветка препроцессора — #if 0 // golf required; can be bloated
261   Объявляет — const uint64_t i = (n != 1);
262   Возвращает (1 + i) << ((iree_math_count_leading_zeros_u64(n - i) ^ 63))
263   Ветка препроцессора — #elif 0 // golf required; can be bloated
264     Возвращает n == 1 ? 1ull : 2ull << ((iree_math_count_leading_zeros_u64(n - 1) ^ 63))
266     Ветка препроцессора — #else
268       Операция — n--
269       Обновляет n операцией |= с n >> 1
270       Обновляет n операцией |= с n >> 2
271       Обновляет n операцией |= с n >> 4
272       Обновляет n операцией |= с n >> 8
273       Обновляет n операцией |= с n >> 16
274       Обновляет n операцией |= с n >> 32
275       Возвращает n + 1
```

<a id="sym-279793"></a>

## iree_math_make_f32_from_bits

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 309 · function

```
float iree_math_make_f32_from_bits(uint32_t src,int exp_bits,int mantissa_bits,bool have_infinity,bool have_nan,int bias_tweak,bool nan_as_neg_zero)
```

AST с фрагментами · строки 309–347

```
314 Фрагмент с неоднозначным синтаксисом — IREE_MATH_FP_FORMAT_CONSTANTS(src_, exp_bits, mantissa_bits, bias_tweak) const
315 Объявляет — float float_sign = (src & src_sign_mask) ? -1.f : 1.f;
316 Объявляет — const uint32_t src_exp = src & src_exp_mask;
317 Объявляет — const uint32_t src_mantissa = src & src_mantissa_mask;
318 Если (src_exp == src_exp_mask)
320   Если (have_infinity)
322     Если (have_nan && src_mantissa)
323       Возвращает NAN
325     Возвращает float_sign * INFINITY
327   Если (have_nan)
329     Если (src_mantissa == src_mantissa_mask && !nan_as_neg_zero)
330       Возвращает NAN
333 Иначе
333   Если (have_nan && nan_as_neg_zero && src == src_sign_mask)
335     Возвращает NAN
336   Иначе
336     Если (src_exp == 0)
340       Возвращает float_sign * ldexpf(src_mantissa, 1 - src_exp_bias - src_mantissa_bits)
344 Возвращает float_sign * ldexpf(src_mantissa + (1 << src_mantissa_bits), (src_exp >> src_exp_shift) - src_exp_bias - src_mantissa_bits)
```

<a id="sym-279794"></a>

## bias_to_nearest_even

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 351 · function

```
uint32_t bias_to_nearest_even(uint32_t input,int shift_amount)
```

AST · строки 351–356

```
352 Объявляет — uint32_t even_bit = 1u << shift_amount;
353 Объявляет — uint32_t odd_bit = even_bit >> 1;
354 Объявляет — uint32_t bias = (input & even_bit) ? (odd_bit) : (odd_bit - 1);
355 Возвращает input + bias
```

<a id="sym-279795"></a>

## iree_math_truncate_f32_to_bits_rounding_to_nearest_even

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 362 · function

```
uint32_t iree_math_truncate_f32_to_bits_rounding_to_nearest_even(float value,int exp_bits,int mantissa_bits,bool have_infinity,bool have_nan,int bias_tweak,bool nan_as_neg_zero)
```

AST с фрагментами · строки 362–501

```
365 Вызывает IREE_MATH_FP_FORMAT_CONSTANTS(dst_, exp_bits, mantissa_bits, bias_tweak)
366 Вызывает IREE_MATH_FP_FORMAT_CONSTANTS(f32_, 8, 23, 0)
367 Объявляет — uint32_t u32_value;
368 Вызывает memcpy(&u32_value, &value, sizeof value)
369 Объявляет — const uint32_t f32_sign = u32_value & f32_sign_mask;
370 Объявляет — uint32_t dst_sign = f32_sign >> (f32_sign_shift - dst_sign_shift);
371 Объявляет — const uint32_t f32_exp = u32_value & f32_exp_mask;
372 Объявляет — const uint32_t f32_mantissa = u32_value & f32_mantissa_mask;
373 Объявляет — uint32_t dst_exp = 0;
374 Объявляет — uint32_t dst_mantissa = 0;
377 Объявляет — bool generate_nan = false;
378 Объявляет — bool generate_inf = false;
379 Если (f32_exp >= f32_exp_mask)
381   Записывает в dst_exp значение dst_exp_mask
382   Если (f32_mantissa)
383     Записывает в generate_nan значение true
384   Иначе
385     Записывает в generate_inf значение true
387 Иначе
387   Если (f32_exp == 0)
389     Если (dst_exp_bits == f32_exp_bits)
393       Объявляет — int shift_amount = f32_mantissa_bits - dst_mantissa_bits;
394       Записывает в dst_mantissa значение bias_to_nearest_even(f32_mantissa, shift_amount) >> shift_amount
399   Иначе
401     Объявляет — int arithmetic_exp = (f32_exp >> f32_exp_shift) - f32_exp_bias;
405     Если (arithmetic_exp > (1 << (dst_exp_bits - 1)) - have_infinity)
407       Записывает в generate_inf значение true
408     Иначе
408       Если (arithmetic_exp + dst_exp_bias <= 0)
410         Записывает в dst_exp значение 0
412         Объявляет — int dst_arithmetic_exp = 1 - dst_exp_bias;
416         Объявляет — int shift_amount = f32_mantissa_bits - dst_mantissa_bits - arithmetic_exp + dst_arithmetic_exp;
418         Если (shift_amount < 0 || shift_amount > f32_mantissa_bits)
419           Записывает в dst_mantissa значение 0
420         Иначе
422           Объявляет — uint32_t effective_f32_mantissa = (1u << f32_mantissa_bits) + f32_mantissa;
424           Записывает в dst_mantissa значение bias_to_nearest_even(effective_f32_mantissa, shift_amount) >> shift_amount
428       Иначе
431         Объявляет — int shift_amount = f32_mantissa_bits - dst_mantissa_bits;
432         Объявляет — uint32_t biased_f32_mantissa = bias_to_nearest_even(f32_mantissa, shift_amount);
435         Если (biased_f32_mantissa > f32_mantissa_mask)
446           Записывает в biased_f32_mantissa значение 0
447           Операция — ++arithmetic_exp
456         Записывает в dst_exp значение (arithmetic_exp + dst_exp_bias) << dst_exp_shift
457         Записывает в dst_mantissa значение biased_f32_mantissa >> (f32_mantissa_bits - dst_mantissa_bits)
459         Если (!have_infinity && dst_exp > dst_exp_mask)
460           Записывает в generate_nan значение true
467 Если (generate_inf)
468   Если (have_infinity)
469     Возвращает dst_sign | dst_exp_mask
471   Если (have_nan)
472     Записывает в generate_nan значение true
473   Иначе
477     Возвращает dst_sign | dst_exp_mask | dst_mantissa_mask
482 Если (generate_nan)
483   Если (!have_nan)
486     Возвращает 0
488   Если (nan_as_neg_zero)
489     Возвращает dst_sign_mask
491   Возвращает dst_sign | dst_exp_mask | dst_mantissa_mask
495 Если (nan_as_neg_zero && dst_exp == 0 && dst_mantissa == 0)
498   Возвращает 0
500 Возвращает dst_sign | dst_exp | dst_mantissa
```

<a id="sym-279796"></a>

## iree_math_f8e8m0fnu_to_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 603 · function

```
iree_math_f8e8m0fnu_to_f32(uint8_t src)
```

AST · строки 603–609

```
604 Если (src == 0xFF)
605   Возвращает NAN
606 Иначе
607   Возвращает ldexpf(1.0f, src - 127)
```

<a id="sym-279797"></a>

## iree_math_f32_to_f8e8m0fnu

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/math.h, строка 610 · function

```
uint8_t iree_math_f32_to_f8e8m0fnu(float value)
```

AST · строки 610–627

```
611 Если (!isfinite(value))
612   Возвращает 0xFF
614 Если (value <= 0.f)
615   Возвращает 0
617 Объявляет — int exp = 0;
619 Объявляет — float normalized = frexpf(value, &exp);
622 Объявляет — int rounded = exp - (normalized < 0.75f);
623 Объявляет — int biased = rounded + 127;
626 Возвращает biased < 0 ? 0 : biased > 0xFF ? 0xFF : biased
```

<a id="sym-279798"></a>

## iree_memory_query_info

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/memory.h, строка 56 · prototype

```
iree_memory_info_t iree_memory_query_info(void)
```

Комментарий исходника

```
Queries the system platform/environment memory information.
Callers should cache the results to avoid repeated queries, such as storing
the used fields in an allocator upon initialization to reuse during
allocations made via the allocator.
```

<a id="sym-279799"></a>

## iree_memory_jit_context_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/memory.h, строка 61 · prototype

```
void iree_memory_jit_context_begin(void)
```

Комментарий исходника

```
Enter a W^X region where pages will be changed RW->RX or RX->RW and write
protection should be suspended. Only effects the calling thread and must be
paired with iree_memory_jit_context_end.
```

<a id="sym-279800"></a>

## iree_memory_jit_context_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/memory.h, строка 64 · prototype

```
void iree_memory_jit_context_end(void)
```

Комментарий исходника

```
Exits a W^X region previously entered with iree_memory_jit_context_begin.
```

<a id="sym-279801"></a>

## iree_memory_flush_icache

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/memory.h, строка 69 · prototype

```
void iree_memory_flush_icache(void * base_address,iree_host_size_t length)
```

Комментарий исходника

```
Flushes the CPU instruction cache for a given range of bytes.
May be a no-op depending on architecture, but must be called prior to
executing code from any pages that have been written during load.
```

<a id="sym-279802"></a>

## iree_memory_lock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/memory.h, строка 87 · prototype

```
iree_status_t iree_memory_lock(void * ptr,iree_host_size_t size)
```

Комментарий исходника

```
Locks a memory region to prevent it from being paged to swap.
Use for sensitive data like cryptographic keys that should never be written
to disk. The region should be unlocked with iree_memory_unlock when no longer
needed.

Platform implementations:
Linux/BSD/macOS: mlock()
Windows:         VirtualLock()

May fail if the process has insufficient privileges or exceeds the locked
memory limit (RLIMIT_MEMLOCK on POSIX). Failure is not fatal for security
but reduces protection.
```

<a id="sym-279803"></a>

## iree_memory_unlock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/memory.h, строка 90 · prototype

```
void iree_memory_unlock(void * ptr,iree_host_size_t size)
```

Комментарий исходника

```
Unlocks a previously locked memory region, allowing paging.
```

<a id="sym-279804"></a>

## iree_memory_protect_sensitive

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/memory.h, строка 102 · prototype

```
void iree_memory_protect_sensitive(void * ptr,iree_host_size_t size)
```

Комментарий исходника

```
Advises the OS to exclude a memory region from core dumps.
Use for sensitive data that should not appear in crash dumps.

Platform implementations:
Linux:   madvise(MADV_DONTDUMP)
macOS:   Not available (no-op)
Windows: Not directly available (no-op)

This is best-effort; the call succeeds even if the platform doesn't support
the feature.
```

<a id="sym-279805"></a>

## iree_memory_wipe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/memory.h, строка 116 · prototype

```
void iree_memory_wipe(void * ptr,iree_host_size_t size)
```

Комментарий исходника

```
Securely wipes a memory region to prevent sensitive data recovery.
The wipe is performed in a way that the compiler cannot optimize away.

Platform implementations:
Windows:              SecureZeroMemory
C11 Annex K / macOS:  memset_s
Linux/Android/BSD:    explicit_bzero
Other platforms:      volatile writes with memory barrier

Use immediately before freeing memory that contained secrets (keys, tokens).
Note: This does not guarantee the data is unrecoverable from physical memory
or swap; use iree_memory_lock to prevent swapping of sensitive regions.
```

<a id="sym-279806"></a>

## iree_aligned_alloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/memory.h, строка 157 · prototype

```
iree_status_t iree_aligned_alloc(iree_host_size_t alignment,iree_host_size_t size,void ** out_ptr)
```

Комментарий исходника

```
Allocates |size| bytes of uninitialized storage whose alignment is specified
by |alignment|. The |size| parameter must be an integral multiple of
|alignment|. The returned pointer must be freed using iree_aligned_free.

This is a thin wrapper around C11's aligned_alloc when available:
https://en.cppreference.com/w/c/memory/aligned_alloc

When not available (such as on MSVC) a fallback will be used:
https://learn.microsoft.com/en-us/cpp/c-runtime-library/reference/aligned-malloc
https://pubs.opengroup.org/onlinepubs/9699919799/functions/posix_memalign.html
```

<a id="sym-279807"></a>

## iree_aligned_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/memory.h, строка 159 · prototype

```
void iree_aligned_free(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-279808"></a>

## iree_mpsc_queue_required_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/mpsc_queue.h, строка 183 · function

```
iree_host_size_t iree_mpsc_queue_required_size(uint32_t capacity)
```

AST · строки 183–186

```
185 Возвращает IREE_MPSC_QUEUE_HEADER_SIZE + (iree_host_size_t)capacity
```

<a id="sym-279809"></a>

## iree_mpsc_queue_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/mpsc_queue.h, строка 194 · prototype

```
iree_status_t iree_mpsc_queue_initialize(void * memory,iree_host_size_t memory_size,uint32_t capacity,iree_mpsc_queue_t * out_queue)
```

Комментарий исходника

```
Initializes a new queue in |memory| of |memory_size| bytes.

Writes the header (magic, version, capacity, entry_alignment) and zeroes
all positions. |capacity| must be a power of two and >=
IREE_MPSC_QUEUE_MIN_CAPACITY. |memory_size| must be >=
iree_mpsc_queue_required_size(capacity).
```

<a id="sym-279810"></a>

## iree_mpsc_queue_open

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/mpsc_queue.h, строка 204 · prototype

```
iree_status_t iree_mpsc_queue_open(void * memory,iree_host_size_t memory_size,iree_mpsc_queue_t * out_queue)
```

Комментарий исходника

```
Opens an existing queue from |memory| of |memory_size| bytes.

Validates magic and version. Does NOT reset positions — producers and
consumer resume from wherever positions are. Returns an error if the header
is invalid (bad magic, version mismatch, non-power-of-two capacity, etc.).
```

<a id="sym-279811"></a>

## iree_mpsc_queue_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/mpsc_queue.h, строка 218 · prototype

```
bool iree_mpsc_queue_write(iree_mpsc_queue_t * queue,const void * data,iree_host_size_t length)
```

Комментарий исходника

```
Writes |data| of |length| bytes into the queue as a single entry.

Returns true if the entry was written, false if there is insufficient space.
This is the simple one-shot API; for zero-copy writes use
iree_mpsc_queue_begin_write/commit_write.

Thread-safe: multiple producers may call this concurrently.
```

<a id="sym-279812"></a>

## iree_mpsc_queue_begin_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/mpsc_queue.h, строка 236 · prototype

```
void * iree_mpsc_queue_begin_write(iree_mpsc_queue_t * queue,iree_host_size_t length,iree_mpsc_queue_reservation_t * out_reservation)
```

Комментарий исходника

```
Atomically reserves space for an entry of |length| payload bytes.

On success, returns a pointer to the payload region where the caller writes
directly (zero-copy) and fills |*out_reservation| with a handle for
commit_write or cancel_write. On failure (insufficient space), returns NULL.

The caller MUST call either iree_mpsc_queue_commit_write() or
iree_mpsc_queue_cancel_write() after a successful begin_write.

|length| must be > 0 and <= IREE_MPSC_QUEUE_MAX_PAYLOAD_LENGTH. Returns
NULL for invalid lengths. Also returns NULL if the aligned entry size
exceeds the ring capacity (the message can never fit regardless of free
space — callers should check capacity before entering retry loops).

Thread-safe: multiple producers may call this concurrently.
```

<a id="sym-279813"></a>

## iree_mpsc_queue_commit_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/mpsc_queue.h, строка 246 · prototype

```
void iree_mpsc_queue_commit_write(iree_mpsc_queue_t * queue,iree_mpsc_queue_reservation_t reservation)
```

Комментарий исходника

```
Commits a previously reserved write, making it visible to the consumer.

The reservation handle is consumed and must not be reused. After this call,
the producer holds no queue resources.

Thread-safe: may be called concurrently with other producer operations.
```

<a id="sym-279814"></a>

## iree_mpsc_queue_cancel_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/mpsc_queue.h, строка 255 · prototype

```
void iree_mpsc_queue_cancel_write(iree_mpsc_queue_t * queue,iree_mpsc_queue_reservation_t reservation)
```

Комментарий исходника

```
Cancels a previously reserved write without publishing any data.

The consumer will skip past this entry. The reserved space is not reclaimed
until the consumer advances past it.

Thread-safe: may be called concurrently with other producer operations.
```

<a id="sym-279815"></a>

## iree_mpsc_queue_read

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/mpsc_queue.h, строка 271 · prototype

```
bool iree_mpsc_queue_read(iree_mpsc_queue_t * queue,void * out_data,iree_host_size_t out_capacity,iree_host_size_t * out_length)
```

Комментарий исходника

```
Reads the next entry from the queue into |out_data|.

Copies up to |out_capacity| bytes of payload into |out_data| and sets
|*out_length| to the actual payload length. Advances read_position.

Returns true if an entry was read, false if the queue is empty or the next
entry is not yet committed (head-of-line blocking).
If the payload exceeds |out_capacity|, the entry is consumed but the data
is truncated. Callers should size |out_data| to the maximum expected message.
```

<a id="sym-279816"></a>

## iree_mpsc_queue_peek

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/mpsc_queue.h, строка 283 · prototype

```
const void * iree_mpsc_queue_peek(iree_mpsc_queue_t * queue,iree_host_size_t * out_length)
```

Комментарий исходника

```
Returns a pointer to the next committed entry's payload without consuming it.

Sets |*out_length| to the payload length. Returns NULL if the queue is empty
or the next entry is not yet committed (head-of-line blocking). Skip markers
and canceled entries are silently advanced past.

The returned pointer is valid until the next call to
iree_mpsc_queue_consume() or iree_mpsc_queue_read().
```

<a id="sym-279817"></a>

## iree_mpsc_queue_consume

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/mpsc_queue.h, строка 288 · prototype

```
void iree_mpsc_queue_consume(iree_mpsc_queue_t * queue)
```

Комментарий исходника

```
Consumes the entry most recently returned by iree_mpsc_queue_peek().
Must be called exactly once after each successful peek.
```

<a id="sym-279818"></a>

## iree_mpsc_queue_can_read

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/mpsc_queue.h, строка 298 · function

```
bool iree_mpsc_queue_can_read(const iree_mpsc_queue_t * queue)
```

AST · строки 298–306

```
299 Объявляет — int64_t reserve_pos = iree_atomic_load((iree_atomic_int64_t*)&queue->reserve_position->value, iree_memory_order_acquire);
302 Объявляет — int64_t read_pos = iree_atomic_load((iree_atomic_int64_t*)&queue->read_position->value, iree_memory_order_acquire);
305 Возвращает reserve_pos > read_pos
```

<a id="sym-279819"></a>

## iree_mpsc_queue_read_available

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/mpsc_queue.h, строка 310 · function

```
iree_host_size_t iree_mpsc_queue_read_available(const iree_mpsc_queue_t * queue)
```

AST · строки 310–321

```
312 Объявляет — int64_t reserve_pos = iree_atomic_load((iree_atomic_int64_t*)&queue->reserve_position->value, iree_memory_order_acquire);
315 Объявляет — int64_t read_pos = iree_atomic_load((iree_atomic_int64_t*)&queue->read_position->value, iree_memory_order_acquire);
318 Объявляет — int64_t used = reserve_pos - read_pos;
319 Если (IREE_UNLIKELY(used < 0))
319   Возвращает 0
320 Возвращает (iree_host_size_t)used
```

<a id="sym-279820"></a>

## iree_mpsc_queue_write_available

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/mpsc_queue.h, строка 326 · function

```
iree_host_size_t iree_mpsc_queue_write_available(const iree_mpsc_queue_t * queue)
```

AST · строки 326–337

```
328 Объявляет — int64_t reserve_pos = iree_atomic_load((iree_atomic_int64_t*)&queue->reserve_position->value, iree_memory_order_acquire);
331 Объявляет — int64_t read_pos = iree_atomic_load((iree_atomic_int64_t*)&queue->read_position->value, iree_memory_order_acquire);
334 Объявляет — int64_t used = reserve_pos - read_pos;
335 Если (IREE_UNLIKELY(used < 0 || used > (int64_t)queue->capacity))
335   Возвращает 0
336 Возвращает (iree_host_size_t)((int64_t)queue->capacity - used)
```

<a id="sym-279821"></a>

## iree_file_path_canonicalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 30 · prototype

```
iree_host_size_t iree_file_path_canonicalize(char * path,iree_host_size_t path_length)
```

Комментарий исходника

```
Canonicalizes the given |path| to the platform convention by replacing `/`
with the appropriate character (`\` on Windows) and stripping extraneous
slashes that may have ended up in the filename.

NOTE: this is *not* the same as canonicalizing the path via system utilities
that may, for example, resolve network paths or symlinks.

|path| (of character length |path_length|) is mutated in-place and will have
the same or smaller length upon return. Returns the new length of the path. A
NUL terminator will be ensured at the end.
```

<a id="sym-279822"></a>

## iree_file_path_join

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 41 · prototype

```
iree_status_t iree_file_path_join(iree_string_view_t lhs,iree_string_view_t rhs,iree_allocator_t allocator,char ** out_path)
```

Комментарий исходника

```
Joins two paths together by inserting `/` as needed.

For example:
iree_file_path_join('foo', 'bar') --> 'foo/bar'
iree_file_path_join('/foo/', '/bar') --> '/foo/bar'

Returns the canonicalized path allocated from |allocator| in |out_path|.
Callers must free the string when they are done with it.
```

<a id="sym-279823"></a>

## iree_file_path_split

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 46 · prototype

```
void iree_file_path_split(iree_string_view_t path,iree_string_view_t * out_dirname,iree_string_view_t * out_basename)
```

Комментарий исходника

```
Splits |path| into the dirname and basename at the final `/`.
```

<a id="sym-279824"></a>

## iree_file_path_dirname

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 52 · prototype

```
iree_string_view_t iree_file_path_dirname(iree_string_view_t path)
```

Комментарий исходника

```
Gets the directory name component of a file |path| (everything before the
final `/`).
```

<a id="sym-279825"></a>

## iree_file_path_basename

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 55 · prototype

```
iree_string_view_t iree_file_path_basename(iree_string_view_t path)
```

Комментарий исходника

```
Returns the part of the |path| after the final `/`.
```

<a id="sym-279826"></a>

## iree_file_path_split_basename

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 60 · prototype

```
void iree_file_path_split_basename(iree_string_view_t path,iree_string_view_t * out_stem,iree_string_view_t * out_extension)
```

Комментарий исходника

```
Returns the parts of the basename of path, split on the final `.`.
If there is no `.` in the basename or `.` is the final character in the
basename the second value will be empty.
```

<a id="sym-279827"></a>

## iree_file_path_stem

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 65 · prototype

```
iree_string_view_t iree_file_path_stem(iree_string_view_t path)
```

Комментарий исходника

```
Returns the part of the basename of |path| prior to the final `.`.
```

<a id="sym-279828"></a>

## iree_file_path_extension

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 68 · prototype

```
iree_string_view_t iree_file_path_extension(iree_string_view_t path)
```

Комментарий исходника

```
Returns the part of the basename of |path| after the final `.`.
```

<a id="sym-279829"></a>

## iree_file_path_is_dynamic_library

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 71 · prototype

```
bool iree_file_path_is_dynamic_library(iree_string_view_t path)
```

Комментарий исходника

```
Returns true if |path| _likely_ represents a system dynamic library.
```

<a id="sym-279830"></a>

## iree_uri_split

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 79 · prototype

```
void iree_uri_split(iree_string_view_t uri,iree_string_view_t * out_schema,iree_string_view_t * out_path,iree_string_view_t * out_params)
```

Комментарий исходника

```
Splits a URI into schema://path?params components.
Returns empty strings for each component that is not present in the URI.
```

<a id="sym-279831"></a>

## iree_uri_schema

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 85 · prototype

```
iree_string_view_t iree_uri_schema(iree_string_view_t uri)
```

Комментарий исходника

```
Returns the `schema` from a `schema://path?params` URI.
Returns an empty string if no schema is present.
```

<a id="sym-279832"></a>

## iree_uri_path

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 89 · prototype

```
iree_string_view_t iree_uri_path(iree_string_view_t uri)
```

Комментарий исходника

```
Returns the `path` from a `schema://path?params` URI.
Returns an empty string if no path is present.
```

<a id="sym-279833"></a>

## iree_uri_params

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 93 · prototype

```
iree_string_view_t iree_uri_params(iree_string_view_t uri)
```

Комментарий исходника

```
Returns the `params` from a `schema://path?params` URI.
Returns an empty string if no params are present.
```

<a id="sym-279834"></a>

## iree_uri_split_params

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/path.h, строка 101 · prototype

```
bool iree_uri_split_params(iree_string_view_t params,iree_host_size_t capacity,iree_host_size_t * out_count,iree_string_pair_t * out_params)
```

Комментарий исходника

```
Splits a `key=value&key=value` params string into individual parameters.
|capacity| defines the number of elements in the |out_params| storage and
upon return |out_count| will contain the total number of parameters.
Returns true if |capacity| is sufficient and |out_params| contains the parsed
parameters and otherwise the caller should increase their storage capacity
and call again.
```

<a id="sym-279835"></a>

## iree_prng_splitmix64_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/prng.h, строка 45 · function

```
void iree_prng_splitmix64_initialize(uint64_t seed,iree_prng_splitmix64_state_t * out_state)
```

AST · строки 45–48

```
47 Записывает в *out_state значение seed
```

<a id="sym-279836"></a>

## iree_prng_splitmix64_next

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/prng.h, строка 51 · function

```
uint64_t iree_prng_splitmix64_next(iree_prng_splitmix64_state_t * state)
```

AST · строки 51–57

```
53 Объявляет — uint64_t z = (*state += 0x9E3779B97F4A7C15ull);
54 Записывает в z значение (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ull
55 Записывает в z значение (z ^ (z >> 27)) * 0x94D049BB133111EBull
56 Возвращает z ^ (z >> 31)
```

<a id="sym-279837"></a>

## iree_prng_xoroshiro128_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/prng.h, строка 67 · function

```
void iree_prng_xoroshiro128_initialize(uint64_t seed,iree_prng_xoroshiro128_state_t * out_state)
```

AST · строки 67–84

```
73 Объявляет — iree_prng_splitmix64_state_t init_state;
74 Вызывает iree_prng_splitmix64_initialize(seed, &init_state)
75 Записывает в out_state->value[0] значение iree_prng_splitmix64_next(&seed)
76 Записывает в out_state->value[1] значение iree_prng_splitmix64_next(&seed)
81 Если (!out_state->value[0] && !out_state->value[1])
82   Записывает в out_state->value[0] значение 1
```

<a id="sym-279838"></a>

## iree_prng_xoroshiro128plus_next_uint60

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/prng.h, строка 101 · function

```
uint64_t iree_prng_xoroshiro128plus_next_uint60(iree_prng_xoroshiro128_state_t * state)
```

AST · строки 101–110

```
103 Объявляет — uint64_t s0 = state->value[0];
104 Объявляет — uint64_t s1 = state->value[1];
105 Объявляет — const uint64_t result = s0 + s1;
106 Обновляет s1 операцией ^= с s0
107 Записывает в state->value[0] значение iree_math_rotl_u64(s0, 24) ^ s1 ^ (s1 << 16)
108 Записывает в state->value[1] значение iree_math_rotl_u64(s1, 37)
109 Возвращает result
```

<a id="sym-279839"></a>

## iree_prng_xoroshiro128plus_next_bool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/prng.h, строка 114 · function

```
bool iree_prng_xoroshiro128plus_next_bool(iree_prng_xoroshiro128_state_t * state)
```

AST · строки 114–117

```
116 Возвращает (bool)(iree_prng_xoroshiro128plus_next_uint60(state) >> (64 - 1))
```

<a id="sym-279840"></a>

## iree_prng_xoroshiro128plus_next_uint8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/prng.h, строка 121 · function

```
uint8_t iree_prng_xoroshiro128plus_next_uint8(iree_prng_xoroshiro128_state_t * state)
```

AST · строки 121–124

```
123 Возвращает (uint8_t)(iree_prng_xoroshiro128plus_next_uint60(state) >> (64 - 8))
```

<a id="sym-279841"></a>

## iree_prng_xoroshiro128plus_next_uint32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/prng.h, строка 128 · function

```
uint32_t iree_prng_xoroshiro128plus_next_uint32(iree_prng_xoroshiro128_state_t * state)
```

AST · строки 128–131

```
130 Возвращает (uint32_t)(iree_prng_xoroshiro128plus_next_uint60(state) >> (64 - 32))
```

<a id="sym-279842"></a>

## iree_prng_xoroshiro128starstar_next_uint64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/prng.h, строка 144 · function

```
uint64_t iree_prng_xoroshiro128starstar_next_uint64(iree_prng_xoroshiro128_state_t * state)
```

AST · строки 144–153

```
146 Объявляет — uint64_t s0 = state->value[0];
147 Объявляет — uint64_t s1 = state->value[1];
148 Объявляет — const uint64_t result = iree_math_rotl_u64(s0 * 5, 7) * 9;
149 Обновляет s1 операцией ^= с s0
150 Записывает в state->value[0] значение iree_math_rotl_u64(s0, 24) ^ s1 ^ (s1 << 16)
151 Записывает в state->value[1] значение iree_math_rotl_u64(s1, 37)
152 Возвращает result
```

<a id="sym-279843"></a>

## iree_prng_minilcg128_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/prng.h, строка 175 · function

```
void iree_prng_minilcg128_initialize(uint64_t seed,iree_prng_minilcg128_state_t * out_state)
```

AST · строки 175–184

```
177 Объявляет — uint8_t value = (seed ^ 11400714819323198485ull) & 0xFF;
178 Цикл — for (size_t i = 0; i < 16; ++i)
179   Записывает в out_state->value[i] значение value
180   Записывает в value значение value * IREE_PRNG_MINILCG_INIT_MUL_CONSTANT + IREE_PRNG_MINILCG_INIT_ADD_CONSTANT
183 Записывает в out_state->remaining значение 16
```

<a id="sym-279844"></a>

## iree_prng_minilcg128_next_uint8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/prng.h, строка 186 · function

```
uint8_t iree_prng_minilcg128_next_uint8(iree_prng_minilcg128_state_t * state)
```

AST · строки 186–202

```
188 Если (IREE_UNLIKELY(--state->remaining < 0))
189   Ветка препроцессора — #if defined(IREE_ARCH_ARM_64)
190     Объявляет — uint8x16_t kmul = vdupq_n_u8(IREE_PRNG_MINILCG_NEXT_MUL_CONSTANT);
191     Объявляет — uint8x16_t kadd = vdupq_n_u8(IREE_PRNG_MINILCG_NEXT_ADD_CONSTANT);
192     Вызывает vst1q_u8(state->value, vmlaq_u8(kadd, kmul, vld1q_u8(state->value)))
193     Ветка препроцессора — #else
194       Цикл — for (size_t i = 0; i < 16; ++i)
195         Записывает в state->value[i] значение state->value[i] * IREE_PRNG_MINILCG_NEXT_MUL_CONSTANT + IREE_PRNG_MINILCG_NEXT_ADD_CONSTANT
199   Записывает в state->remaining значение 15
201 Возвращает state->value[16 - state->remaining - 1]
```

<a id="sym-279845"></a>

## iree_shm_handle_is_valid

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/shm.h, строка 85 · function

```
bool iree_shm_handle_is_valid(iree_shm_handle_t handle)
```

Результат определяет оператор != для левого операнда handle.value и правого операнда IREE_SHM_HANDLE_INVALID.value.

AST · строки 85–87

```
86 Возвращает handle.value != IREE_SHM_HANDLE_INVALID.value
```

<a id="sym-279846"></a>

## iree_shm_required_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/shm.h, строка 123 · prototype

```
iree_host_size_t iree_shm_required_size(iree_host_size_t requested_size)
```

Комментарий исходника

```
Returns the actual allocation size for a given requested size.

The result is always a multiple of the system page size and is always at
least one page. Use this to determine the true size of a region before
creating it, or to compute the expected size when opening.
```

<a id="sym-279847"></a>

## iree_shm_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/shm.h, строка 137 · prototype

```
iree_status_t iree_shm_create(const iree_numa_alloc_options_t * options,iree_host_size_t minimum_size,iree_shm_mapping_t * out_mapping)
```

Комментарий исходника

```
Creates an anonymous shared memory region of at least |minimum_size| bytes.

The region has no filesystem-visible name. Sharing requires passing the
handle from |out_mapping| to another process via IPC (Unix domain sockets,
inherited file descriptors, DuplicateHandle, etc.).

The actual mapped size may be larger than |minimum_size| due to page
alignment. The caller can write to [base, base + size) immediately.

|minimum_size| must be > 0. Returns IREE_STATUS_INVALID_ARGUMENT for 0.
|options| controls NUMA placement and huge page backing for the region. Pass
NULL for default options (no NUMA preference, normal pages).
```

<a id="sym-279848"></a>

## iree_shm_create_named

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/shm.h, строка 153 · prototype

```
iree_status_t iree_shm_create_named(iree_string_view_t name,const iree_numa_alloc_options_t * options,iree_host_size_t minimum_size,iree_shm_mapping_t * out_mapping)
```

Комментарий исходника

```
Creates a named shared memory region of at least |minimum_size| bytes.

The |name| identifies the region for opening by other processes. On POSIX
this maps to a shm_open name (must start with '/'). On Windows this maps to
a named file mapping in the Local namespace.

Returns IREE_STATUS_ALREADY_EXISTS if a region with this name already exists.
Use iree_shm_open_named to attach to an existing named region.

|minimum_size| must be > 0. Returns IREE_STATUS_INVALID_ARGUMENT for 0.
|options| controls NUMA placement and huge page backing for the region. Pass
NULL for default options (no NUMA preference, normal pages).
```

<a id="sym-279849"></a>

## iree_shm_open_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/shm.h, строка 166 · prototype

```
iree_status_t iree_shm_open_handle(iree_shm_handle_t handle,iree_host_size_t size,iree_shm_mapping_t * out_mapping)
```

Комментарий исходника

```
Opens and maps an existing shared memory region from a handle.

The |handle| must be a valid handle obtained via iree_shm_handle_dup or
platform-specific IPC mechanisms. The handle is NOT consumed; the caller
retains ownership and must close it separately if desired.

|size| specifies the mapping size and must match the original region's size
(as returned by iree_shm_required_size of the original minimum_size).
```

<a id="sym-279850"></a>

## iree_shm_open_named

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/shm.h, строка 178 · prototype

```
iree_status_t iree_shm_open_named(iree_string_view_t name,iree_host_size_t size,iree_shm_mapping_t * out_mapping)
```

Комментарий исходника

```
Opens and maps an existing named shared memory region.

The |name| must match a region previously created with iree_shm_create_named
that has not been unlinked.

|size| specifies the mapping size and must match the original region's size.

Returns IREE_STATUS_NOT_FOUND if no region with this name exists.
```

<a id="sym-279851"></a>

## iree_shm_close

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/shm.h, строка 188 · prototype

```
void iree_shm_close(iree_shm_mapping_t * mapping)
```

Комментарий исходника

```
Unmaps the shared memory region and closes its handle.

After this call, |mapping| is zeroed and the base pointer is invalid. Other
processes that have mapped the same region are unaffected.

Safe to call on a zeroed/default-initialized mapping (no-op).
```

<a id="sym-279852"></a>

## iree_shm_handle_dup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/shm.h, строка 196 · prototype

```
iree_status_t iree_shm_handle_dup(iree_shm_handle_t source,iree_shm_handle_t * out_handle)
```

Комментарий исходника

```
Duplicates a shared memory handle for transfer to another process.

The returned handle in |out_handle| is independent of |source| and must be
closed separately via iree_shm_handle_close. This is used to prepare a
handle for IPC transfer (e.g., sending over a Unix domain socket or passing
to DuplicateHandle on Windows).
```

<a id="sym-279853"></a>

## iree_shm_handle_close

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/shm.h, строка 207 · prototype

```
void iree_shm_handle_close(iree_shm_handle_t * handle)
```

Комментарий исходника

```
Closes a standalone shared memory handle.

Use this for handles obtained from iree_shm_handle_dup that are not
associated with a mapping. For handles that are part of an iree_shm_mapping_t
use iree_shm_close instead (which closes the handle along with the mapping).

Safe to call on an invalid handle (no-op). Sets |handle->value| to the
invalid sentinel after closing.
```

<a id="sym-279854"></a>

## iree_shm_seal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/shm.h, строка 243 · prototype

```
iree_status_t iree_shm_seal(iree_shm_mapping_t * mapping,iree_shm_seal_flags_t flags)
```

Комментарий исходника

```
Applies seals to a shared memory mapping, preventing future modification.

Seals are additive and permanent: once a seal is applied it cannot be
removed. Applying a seal that is already set is a no-op.

The typical usage is to create a region, populate it with data, then seal it:
iree_shm_create(NULL, size, &mapping);
// ... write model weights into mapping.base ...
iree_shm_seal(&mapping, IREE_SHM_SEAL_WRITE);
// NOTE: mapping.base may have changed — use the updated value.

Thread safety: callers must ensure exclusive access to |mapping| during this
call. On Linux, IREE_SHM_SEAL_WRITE unmaps and remaps the region, so any
concurrent access to mapping->base from other threads will fault. Seal before
sharing or coordinate externally.

Platform behavior:
Linux:   Applies kernel-level seals via fcntl(F_ADD_SEALS) on the memfd.
Seals are enforced kernel-wide: no process can create a writable
mapping after F_SEAL_WRITE is applied.
Only anonymous (memfd-backed) regions support sealing; named
regions created via shm_open return IREE_STATUS_UNAVAILABLE.
IREE_SHM_SEAL_WRITE remaps the region read-only (base may change).
macOS:   Returns IREE_STATUS_UNAVAILABLE (no kernel sealing support).
Windows: IREE_SHM_SEAL_WRITE changes the view protection to PAGE_READONLY
via VirtualProtect. This is process-local only — other processes
can still map the section writable. Other seal flags are inherent
(Windows file mappings are fixed-size) and succeed as no-ops.
Large-page sections (SEC_LARGE_PAGES) do not support protection
changes; sealing returns IREE_STATUS_UNAVAILABLE in this case.

Returns IREE_STATUS_UNAVAILABLE when the platform or region type does not
support sealing. Callers implementing defense-in-depth can check for this
and proceed without sealing.
```

<a id="sym-279855"></a>

## iree_shm_query_seals

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/shm.h, строка 253 · prototype

```
iree_shm_seal_flags_t iree_shm_query_seals(const iree_shm_mapping_t * mapping)
```

Комментарий исходника

```
Returns the current seal flags on a shared memory mapping.

On Linux this queries the kernel via fcntl(F_GET_SEALS), reflecting seals
applied by any process. On Windows this checks the view protection via
VirtualQuery. On macOS this always returns IREE_SHM_SEAL_NONE.

Returns IREE_SHM_SEAL_NONE for NULL or unmapped regions.
```

<a id="sym-279856"></a>

## iree_spsc_queue_required_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/spsc_queue.h, строка 162 · function

```
iree_host_size_t iree_spsc_queue_required_size(uint32_t capacity)
```

AST · строки 162–165

```
164 Возвращает IREE_SPSC_QUEUE_HEADER_SIZE + (iree_host_size_t)capacity
```

<a id="sym-279857"></a>

## iree_spsc_queue_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/spsc_queue.h, строка 173 · prototype

```
iree_status_t iree_spsc_queue_initialize(void * memory,iree_host_size_t memory_size,uint32_t capacity,iree_spsc_queue_t * out_queue)
```

Комментарий исходника

```
Initializes a new queue in |memory| of |memory_size| bytes.

Writes the header (magic, version, capacity, entry_alignment) and zeroes
all positions. |capacity| must be a power of two and >=
IREE_SPSC_QUEUE_MIN_CAPACITY. |memory_size| must be >=
iree_spsc_queue_required_size(capacity).
```

<a id="sym-279858"></a>

## iree_spsc_queue_open

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/spsc_queue.h, строка 183 · prototype

```
iree_status_t iree_spsc_queue_open(void * memory,iree_host_size_t memory_size,iree_spsc_queue_t * out_queue)
```

Комментарий исходника

```
Opens an existing queue from |memory| of |memory_size| bytes.

Validates magic and version. Does NOT reset positions — the producer and
consumer resume from wherever positions are. Returns an error if the header
is invalid (bad magic, version mismatch, non-power-of-two capacity, etc.).
```

<a id="sym-279859"></a>

## iree_spsc_queue_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/spsc_queue.h, строка 195 · prototype

```
bool iree_spsc_queue_write(iree_spsc_queue_t * queue,const void * data,iree_host_size_t length)
```

Комментарий исходника

```
Writes |data| of |length| bytes into the queue as a single entry.

Returns true if the entry was written, false if there is insufficient space.
This is the simple one-shot API; for zero-copy writes use
iree_spsc_queue_begin_write/commit_write.
```

<a id="sym-279860"></a>

## iree_spsc_queue_begin_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/spsc_queue.h, строка 206 · prototype

```
void * iree_spsc_queue_begin_write(iree_spsc_queue_t * queue,iree_host_size_t length)
```

Комментарий исходника

```
Reserves space for an entry of |length| payload bytes.

On success, returns a pointer to the payload region where the caller writes
directly (zero-copy). On failure (insufficient space), returns NULL.

The caller MUST call iree_spsc_queue_commit_write() after writing the
payload. Between begin_write and commit_write, no other producer operations
may be called.
```

<a id="sym-279861"></a>

## iree_spsc_queue_commit_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/spsc_queue.h, строка 211 · prototype

```
void iree_spsc_queue_commit_write(iree_spsc_queue_t * queue,iree_host_size_t length)
```

Комментарий исходника

```
Commits a previously reserved write, making it visible to the consumer.
|length| must match the length passed to the preceding begin_write.
```

<a id="sym-279862"></a>

## iree_spsc_queue_cancel_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/spsc_queue.h, строка 222 · prototype

```
void iree_spsc_queue_cancel_write(iree_spsc_queue_t * queue)
```

Комментарий исходника

```
Cancels a previously reserved write without publishing.

The reserved space is silently reclaimed by the next begin_write, which
overwrites the pending write state. This function exists to document intent
at call sites and enable debug-mode assertions.

Must be called after a successful begin_write and before any subsequent
begin_write or commit_write.
```

<a id="sym-279863"></a>

## iree_spsc_queue_read

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/spsc_queue.h, строка 236 · prototype

```
bool iree_spsc_queue_read(iree_spsc_queue_t * queue,void * out_data,iree_host_size_t out_capacity,iree_host_size_t * out_length)
```

Комментарий исходника

```
Reads the next entry from the queue into |out_data|.

Copies up to |out_capacity| bytes of payload into |out_data| and sets
|*out_length| to the actual payload length. Advances read_position.

Returns true if an entry was read, false if the queue is empty.
If the payload exceeds |out_capacity|, the entry is consumed but the data
is truncated. Callers should size |out_data| to the maximum expected message.
```

<a id="sym-279864"></a>

## iree_spsc_queue_peek

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/spsc_queue.h, строка 245 · prototype

```
const void * iree_spsc_queue_peek(iree_spsc_queue_t * queue,iree_host_size_t * out_length)
```

Комментарий исходника

```
Returns a pointer to the next entry's payload without consuming it.

Sets |*out_length| to the payload length. Returns NULL if the queue is empty.
The returned pointer is valid until the next call to
iree_spsc_queue_consume() or iree_spsc_queue_read().
```

<a id="sym-279865"></a>

## iree_spsc_queue_consume

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/spsc_queue.h, строка 250 · prototype

```
void iree_spsc_queue_consume(iree_spsc_queue_t * queue)
```

Комментарий исходника

```
Consumes the entry most recently returned by iree_spsc_queue_peek().
Must be called exactly once after each successful peek.
```

<a id="sym-279866"></a>

## iree_spsc_queue_can_read

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/spsc_queue.h, строка 257 · function

```
bool iree_spsc_queue_can_read(const iree_spsc_queue_t * queue)
```

AST · строки 257–265

```
258 Объявляет — int64_t write_pos = iree_atomic_load((iree_atomic_int64_t*)&queue->write_position->value, iree_memory_order_acquire);
261 Объявляет — int64_t read_pos = iree_atomic_load((iree_atomic_int64_t*)&queue->read_position->value, iree_memory_order_acquire);
264 Возвращает write_pos > read_pos
```

<a id="sym-279867"></a>

## iree_spsc_queue_read_available

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/spsc_queue.h, строка 270 · function

```
iree_host_size_t iree_spsc_queue_read_available(const iree_spsc_queue_t * queue)
```

AST · строки 270–279

```
272 Объявляет — int64_t write_pos = iree_atomic_load((iree_atomic_int64_t*)&queue->write_position->value, iree_memory_order_acquire);
275 Объявляет — int64_t read_pos = iree_atomic_load((iree_atomic_int64_t*)&queue->read_position->value, iree_memory_order_acquire);
278 Возвращает (iree_host_size_t)(write_pos - read_pos)
```

<a id="sym-279868"></a>

## iree_spsc_queue_write_available

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/spsc_queue.h, строка 284 · function

```
iree_host_size_t iree_spsc_queue_write_available(const iree_spsc_queue_t * queue)
```

AST · строки 284–293

```
286 Объявляет — int64_t write_pos = iree_atomic_load((iree_atomic_int64_t*)&queue->write_position->value, iree_memory_order_acquire);
289 Объявляет — int64_t read_pos = iree_atomic_load((iree_atomic_int64_t*)&queue->read_position->value, iree_memory_order_acquire);
292 Возвращает (iree_host_size_t)(queue->capacity - (write_pos - read_pos))
```

<a id="sym-279869"></a>

## iree_sysfs_get_root_path

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/sysfs.h, строка 31 · prototype

```
const char * iree_sysfs_get_root_path(void)
```

Комментарий исходника

```
Returns the root path for sysfs system files.
Defaults to "/sys/devices/system" but can be overridden at compile time
by defining IREE_SYSFS_ROOT="/path/to/sysfs" for testing with mock
filesystem snapshots.
```

<a id="sym-279870"></a>

## iree_sysfs_read_small_file

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/sysfs.h, строка 48 · prototype

```
iree_status_t iree_sysfs_read_small_file(const char * path,char * buffer,size_t buffer_size,iree_host_size_t * out_length)
```

Комментарий исходника

```
Reads a small sysfs file into the provided buffer.
This is intended for small text files like those in /sys/devices/system/cpu/
that typically contain a single number or short list.

|path| must be a null-terminated filesystem path.
|buffer| must be at least |buffer_size| bytes.
|out_length| receives the number of bytes read (excluding any NUL added).

The buffer is always NUL-terminated on success.
Returns IREE_STATUS_NOT_FOUND if the file doesn't exist.
Returns IREE_STATUS_OUT_OF_RANGE if the file exceeds buffer_size.
```

<a id="sym-279871"></a>

## iree_sysfs_parse_cpu_list

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/sysfs.h, строка 68 · prototype

```
iree_status_t iree_sysfs_parse_cpu_list(iree_string_view_t text,iree_sysfs_cpu_list_callback_t callback,void * user_data)
```

Комментарий исходника

```
Parses a Linux CPU list format string.
Examples: "0-191", "0,2-5,8", "0-3,5,7-9"
Calls |callback| for each contiguous range.
Single CPUs are reported as [N, N+1) ranges.
```

<a id="sym-279872"></a>

## iree_sysfs_parse_size_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/sysfs.h, строка 79 · prototype

```
iree_status_t iree_sysfs_parse_size_string(iree_string_view_t text,uint64_t * out_size)
```

Комментарий исходника

```
Parses a size string with optional K suffix (case-insensitive).
Whitespace is trimmed before parsing.
Examples: "32K" -> 32768, "1024K" -> 1048576, "1024" -> 1024

Linux kernel cache size_show() only outputs K suffix and that's what we use
most frequently with CPU, but beware that other sysfs nodes are in unsuffixed
units of KB and we'll need to handle those differently.
```

<a id="sym-279873"></a>

## iree_sysfs_read_uint32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/sysfs.h, строка 87 · prototype

```
iree_status_t iree_sysfs_read_uint32(const char * path,uint32_t * out_value)
```

Комментарий исходника

```
Reads a sysfs file and parses it as a uint32.
```

<a id="sym-279874"></a>

## iree_sysfs_read_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/sysfs.h, строка 90 · prototype

```
iree_status_t iree_sysfs_read_size(const char * path,uint64_t * out_size)
```

Комментарий исходника

```
Reads a sysfs file and parses it as a size string (e.g., "32K").
```

<a id="sym-279875"></a>

## iree_platform_time_now

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/time.h, строка 25 · prototype

```
int64_t iree_platform_time_now(void)
```

Комментарий исходника

```
Returns monotonically increasing time in nanoseconds.
The epoch is arbitrary (typically system boot) and values are only meaningful
relative to other timestamps from the same process.

Implementations:
POSIX (Linux/Android/Apple/Emscripten): CLOCK_MONOTONIC
Windows: QueryPerformanceCounter

Also available to other libraries under base/ to avoid circular dependencies.
```

<a id="sym-279876"></a>

## iree_unicode_utf8_decode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 54 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE uint32_t iree_unicode_utf8_decode(iree_string_view_t text,iree_host_size_t * position)
```

AST · строки 54–123

```
56 Если (*position >= text.size)
57   Возвращает IREE_UNICODE_REPLACEMENT_CHAR
60 Объявляет — const uint8_t* data = (const uint8_t*)text.data;
61 Объявляет — uint8_t first_byte = data[*position];
64 Если ((first_byte & 0x80) == 0)
65   Операция — (*position)++
66   Возвращает first_byte
70 Объявляет — iree_host_size_t sequence_length;
71 Объявляет — uint32_t codepoint;
72 Если ((first_byte & 0xE0) == 0xC0)
73   Записывает в sequence_length значение 2
74   Записывает в codepoint значение first_byte & 0x1F
75 Иначе
75   Если ((first_byte & 0xF0) == 0xE0)
76     Записывает в sequence_length значение 3
77     Записывает в codepoint значение first_byte & 0x0F
78   Иначе
78     Если ((first_byte & 0xF8) == 0xF0)
79       Записывает в sequence_length значение 4
80       Записывает в codepoint значение first_byte & 0x07
81     Иначе
82       Операция — (*position)++
83       Возвращает IREE_UNICODE_REPLACEMENT_CHAR
87 Если (*position + sequence_length > text.size)
88   Операция — (*position)++
89   Возвращает IREE_UNICODE_REPLACEMENT_CHAR
93 Цикл — for (iree_host_size_t i = 1; i < sequence_length; ++i)
94   Объявляет — uint8_t continuation_byte = data[*position + i];
95   Если ((continuation_byte & 0xC0) != 0x80)
96     Операция — (*position)++
97     Возвращает IREE_UNICODE_REPLACEMENT_CHAR
99   Записывает в codepoint значение (codepoint << 6) | (continuation_byte & 0x3F)
103 Объявляет — bool valid = true;
104 Если (codepoint > IREE_UNICODE_MAX_CODEPOINT)
105   Записывает в valid значение false
106 Иначе
106   Если (codepoint >= 0xD800 && codepoint <= 0xDFFF)
107     Записывает в valid значение false
108   Иначе
108     Если (sequence_length == 2 && codepoint < 0x80)
109       Записывает в valid значение false
110     Иначе
110       Если (sequence_length == 3 && codepoint < 0x800)
111         Записывает в valid значение false
112       Иначе
112         Если (sequence_length == 4 && codepoint < 0x10000)
113           Записывает в valid значение false
116 Если (!valid)
117   Операция — (*position)++
118   Возвращает IREE_UNICODE_REPLACEMENT_CHAR
121 Обновляет *position операцией += с sequence_length
122 Возвращает codepoint
```

<a id="sym-279877"></a>

## iree_unicode_utf8_encode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 128 · prototype

```
int iree_unicode_utf8_encode(uint32_t codepoint,char * out_buffer)
```

Комментарий исходника

```
Encodes a single codepoint to UTF-8, writing to |out_buffer|.
Returns the number of bytes written (1-4), or 0 if |codepoint| is invalid.
|out_buffer| must have space for at least 4 bytes.
```

<a id="sym-279878"></a>

## iree_unicode_utf8_encoded_length

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 132 · prototype

```
int iree_unicode_utf8_encoded_length(uint32_t codepoint)
```

Комментарий исходника

```
Returns the number of bytes needed to encode |codepoint| in UTF-8 (1-4),
or 0 if |codepoint| is invalid.
```

<a id="sym-279879"></a>

## iree_unicode_utf8_sequence_length

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 138 · function

```
iree_host_size_t iree_unicode_utf8_sequence_length(uint8_t byte)
```

AST · строки 138–144

```
139 Если ((byte & 0x80) == 0)
139   Возвращает 1
140 Если ((byte & 0xE0) == 0xC0)
140   Возвращает 2
141 Если ((byte & 0xF0) == 0xE0)
141   Возвращает 3
142 Если ((byte & 0xF8) == 0xF0)
142   Возвращает 4
143 Возвращает 1
```

<a id="sym-279880"></a>

## iree_unicode_utf8_is_valid_sequence

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 149 · function

```
bool iree_unicode_utf8_is_valid_sequence(const uint8_t * bytes,iree_host_size_t length)
```

AST · строки 149–179

```
151 Если (length == 0 || length > 4)
151   Возвращает false
154 Если (length == 1)
154   Возвращает (bytes[0] & 0x80) == 0
157 Цикл — for (iree_host_size_t i = 1; i < length; ++i)
158   Если ((bytes[i] & 0xC0) != 0x80)
158     Возвращает false
162 Если (length == 2)
164   Возвращает (bytes[0] & 0x1E) != 0
166 Если (length == 3)
168   Объявляет — uint32_t codepoint = ((uint32_t)(bytes[0] & 0x0F) << 12) | ((uint32_t)(bytes[1] & 0x3F) << 6) | (uint32_t)(bytes[2] & 0x3F);
171   Возвращает codepoint >= 0x800 && (codepoint < 0xD800 || codepoint > 0xDFFF)
174 Объявляет — uint32_t codepoint = ((uint32_t)(bytes[0] & 0x07) << 18) | ((uint32_t)(bytes[1] & 0x3F) << 12) | ((uint32_t)(bytes[2] & 0x3F) << 6) | (uint32_t)(bytes[3] & 0x3F);
178 Возвращает codepoint >= 0x10000 && codepoint <= IREE_UNICODE_MAX_CODEPOINT
```

<a id="sym-279881"></a>

## iree_unicode_utf8_codepoint_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 183 · prototype

```
iree_host_size_t iree_unicode_utf8_codepoint_count(iree_string_view_t text)
```

Комментарий исходника

```
Returns the number of codepoints in a UTF-8 string.
Each invalid byte is counted as one codepoint (replacement character).
```

<a id="sym-279882"></a>

## iree_unicode_utf8_validate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 187 · prototype

```
bool iree_unicode_utf8_validate(iree_string_view_t text)
```

Комментарий исходника

```
Validates that |text| contains only valid UTF-8 sequences.
Returns true if valid, false if any invalid sequences are found.
```

<a id="sym-279883"></a>

## iree_unicode_utf8_incomplete_tail_length

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 203 · prototype

```
iree_host_size_t iree_unicode_utf8_incomplete_tail_length(const char * data,iree_host_size_t size)
```

Комментарий исходника

```
Returns the number of trailing bytes that form an incomplete UTF-8 sequence.
Used to detect multi-byte UTF-8 characters split across buffer boundaries.

When processing UTF-8 in fixed-size buffers, the last few bytes may be the
start of a multi-byte sequence whose continuation bytes haven't arrived yet.
This function detects such incomplete tails so callers can:
1. Flush only complete bytes
2. Carry over incomplete bytes to the next buffer

Returns 0 if the buffer ends with complete sequences (or is empty).
Returns 1-3 if the last 1-3 bytes form an incomplete sequence.

Example: Buffer ending with [0xC3] returns 1 (start of 2-byte sequence).
Example: Buffer ending with [0xE2, 0x80] returns 2 (incomplete 3-byte seq).
```

<a id="sym-279884"></a>

## iree_unicode_category_lookup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 311 · prototype

```
iree_unicode_category_t iree_unicode_category_lookup(uint32_t codepoint)
```

Комментарий исходника

```
Binary search fallback for category lookup (defined in unicode.c).
```

<a id="sym-279885"></a>

## iree_unicode_category

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 318 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree_unicode_category_t iree_unicode_category(uint32_t codepoint)
```

AST · строки 318–370

```
320 Если (codepoint < 0x80)
321   Если (codepoint >= 'A' && codepoint <= 'Z')
322     Возвращает IREE_UNICODE_CATEGORY_LETTER
324   Если (codepoint >= 'a' && codepoint <= 'z')
325     Возвращает IREE_UNICODE_CATEGORY_LETTER
327   Если (codepoint >= '0' && codepoint <= '9')
328     Возвращает IREE_UNICODE_CATEGORY_NUMBER
330   Если (codepoint < 0x20 || codepoint == 0x7F)
331     Возвращает IREE_UNICODE_CATEGORY_OTHER
333   Если (codepoint == ' ')
334     Возвращает IREE_UNICODE_CATEGORY_SEPARATOR
336   Если ((codepoint >= '!' && codepoint <= '/') || (codepoint >= ':' && codepoint <= '@') || (codepoint >= '[' && codepoint <= '`') || (codepoint >= '{' && codepoint <= '~'))
340     Если (codepoint == '$' || codepoint == '+' || codepoint == '<' || codepoint == '=' || codepoint == '>' || codepoint == '^' || codepoint == '`' || codepoint == '|' || codepoint == '~')
343       Возвращает IREE_UNICODE_CATEGORY_SYMBOL
345     Возвращает IREE_UNICODE_CATEGORY_PUNCTUATION
349 Если (codepoint <= 0xFF)
350   Возвращает (iree_unicode_category_t) iree_unicode_latin1_categories[codepoint - 0x80]
354 Если (codepoint <= 0x02C1)
355   Возвращает IREE_UNICODE_CATEGORY_LETTER
358 Если (codepoint >= 0x4E00 && codepoint <= 0x9FFF)
359   Возвращает IREE_UNICODE_CATEGORY_LETTER
362 Если (codepoint >= 0x3041 && codepoint <= 0x3096)
363   Возвращает IREE_UNICODE_CATEGORY_LETTER
366 Если (codepoint >= 0x30A1 && codepoint <= 0x30FA)
367   Возвращает IREE_UNICODE_CATEGORY_LETTER
369 Возвращает iree_unicode_category_lookup(codepoint)
```

<a id="sym-279886"></a>

## iree_unicode_is_letter

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 373 · function

```
bool iree_unicode_is_letter(uint32_t codepoint)
```

AST · строки 373–375

```
374 Возвращает (iree_unicode_category(codepoint) & IREE_UNICODE_CATEGORY_LETTER) != 0
```

<a id="sym-279887"></a>

## iree_unicode_is_mark

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 378 · function

```
bool iree_unicode_is_mark(uint32_t codepoint)
```

AST · строки 378–380

```
379 Возвращает (iree_unicode_category(codepoint) & IREE_UNICODE_CATEGORY_MARK) != 0
```

<a id="sym-279888"></a>

## iree_unicode_is_mark_nonspacing

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 386 · function

```
bool iree_unicode_is_mark_nonspacing(uint32_t codepoint)
```

AST · строки 386–389

```
387 Возвращает (iree_unicode_category(codepoint) & IREE_UNICODE_CATEGORY_MARK_NONSPACING) != 0
```

<a id="sym-279889"></a>

## iree_unicode_is_number

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 392 · function

```
bool iree_unicode_is_number(uint32_t codepoint)
```

AST · строки 392–394

```
393 Возвращает (iree_unicode_category(codepoint) & IREE_UNICODE_CATEGORY_NUMBER) != 0
```

<a id="sym-279890"></a>

## iree_unicode_is_punctuation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 397 · function

```
bool iree_unicode_is_punctuation(uint32_t codepoint)
```

AST · строки 397–400

```
398 Возвращает (iree_unicode_category(codepoint) & IREE_UNICODE_CATEGORY_PUNCTUATION) != 0
```

<a id="sym-279891"></a>

## iree_unicode_is_symbol

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 403 · function

```
bool iree_unicode_is_symbol(uint32_t codepoint)
```

AST · строки 403–405

```
404 Возвращает (iree_unicode_category(codepoint) & IREE_UNICODE_CATEGORY_SYMBOL) != 0
```

<a id="sym-279892"></a>

## iree_unicode_is_separator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 408 · function

```
bool iree_unicode_is_separator(uint32_t codepoint)
```

AST · строки 408–411

```
409 Возвращает (iree_unicode_category(codepoint) & IREE_UNICODE_CATEGORY_SEPARATOR) != 0
```

<a id="sym-279893"></a>

## iree_unicode_is_other

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 415 · function

```
bool iree_unicode_is_other(uint32_t codepoint)
```

AST · строки 415–417

```
416 Возвращает (iree_unicode_category(codepoint) & IREE_UNICODE_CATEGORY_OTHER) != 0
```

<a id="sym-279894"></a>

## iree_unicode_whitespace_lookup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 420 · prototype

```
bool iree_unicode_whitespace_lookup(uint32_t codepoint)
```

Комментарий исходника

```
Binary search fallback for whitespace lookup (defined in unicode.c).
```

<a id="sym-279895"></a>

## iree_unicode_is_whitespace

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 424 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE bool iree_unicode_is_whitespace(uint32_t codepoint)
```

AST · строки 424–436

```
426 Если (codepoint == ' ' || codepoint == '\t' || codepoint == '\n' || codepoint == '\r' || codepoint == '\f' || codepoint == '\v')
428   Возвращает true
430 Если (codepoint >= 0x80)
431   Если (codepoint == 0x85 || codepoint == 0xA0)
431     Возвращает true
432   Если (codepoint < 0x1680 || codepoint > 0x3000)
432     Возвращает false
433   Возвращает iree_unicode_whitespace_lookup(codepoint)
435 Возвращает false
```

<a id="sym-279896"></a>

## iree_unicode_is_control

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 439 · prototype

```
bool iree_unicode_is_control(uint32_t codepoint)
```

Комментарий исходника

```
Returns true if |codepoint| is a control character (Cc category).
```

<a id="sym-279897"></a>

## iree_unicode_is_invisible_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 458 · prototype

```
bool iree_unicode_is_invisible_format(uint32_t codepoint)
```

Комментарий исходника

```
Returns true if |codepoint| is a zero-width or invisible format character
that should be stripped during BERT-style text cleaning.

These are Unicode Format (Cf) category characters that are invisible and
used for text layout/formatting rather than content. HuggingFace's BERT
tokenizer strips these along with control characters when clean_text=true.

Includes:
- U+200B-U+200F: Zero-width space, joiners, directional marks
- U+202A-U+202E: Directional formatting (LRE, RLE, PDF, LRO, RLO)
- U+2060-U+2064: Word joiner, invisible operators
- U+FEFF: Byte Order Mark (also zero-width no-break space)

Does NOT include:
- U+00A0 (NBSP) - visible whitespace
- U+3000 (Ideographic Space) - visible CJK whitespace
- Combining marks - handled separately by accent stripping
```

<a id="sym-279898"></a>

## iree_unicode_is_han

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 464 · prototype

```
bool iree_unicode_is_han(uint32_t codepoint)
```

Комментарий исходника

```
Returns true if |codepoint| is a Han (Chinese) character.
This includes CJK Unified Ideographs and related blocks used for Chinese,
Japanese Kanji, and Korean Hanja. Does NOT include Hiragana, Katakana, or
Hangul (use the specific predicates for those scripts).
```

<a id="sym-279899"></a>

## iree_unicode_is_hiragana

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 467 · prototype

```
bool iree_unicode_is_hiragana(uint32_t codepoint)
```

Комментарий исходника

```
Returns true if |codepoint| is Hiragana (U+3040-U+309F).
```

<a id="sym-279900"></a>

## iree_unicode_is_katakana

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 470 · prototype

```
bool iree_unicode_is_katakana(uint32_t codepoint)
```

Комментарий исходника

```
Returns true if |codepoint| is Katakana (U+30A0-U+30FF, U+31F0-U+31FF).
```

<a id="sym-279901"></a>

## iree_unicode_is_hangul

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 474 · prototype

```
bool iree_unicode_is_hangul(uint32_t codepoint)
```

Комментарий исходника

```
Returns true if |codepoint| is Hangul (Korean).
Includes Hangul Syllables, Jamo, and Compatibility Jamo blocks.
```

<a id="sym-279902"></a>

## iree_unicode_to_lower

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 489 · prototype

```
iree_host_size_t iree_unicode_to_lower(uint32_t codepoint,uint32_t out[2])
```

Комментарий исходника

```
Returns the number of lowercase codepoints written to |out| (1 or 2).
|out| must have space for at least 2 codepoints.

For U+0130 (İ, Latin Capital Letter I With Dot Above), returns 2 codepoints:
[U+0069, U+0307] (i + combining dot above). This is the ONLY unconditional
1:N lowercase mapping in Unicode (per SpecialCasing.txt).

For all other codepoints, returns 1 codepoint (the lowercase equivalent,
or the input unchanged if it has no lowercase mapping).
```

<a id="sym-279903"></a>

## iree_unicode_to_upper

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 493 · prototype

```
uint32_t iree_unicode_to_upper(uint32_t codepoint)
```

Комментарий исходника

```
Returns the uppercase equivalent of |codepoint|, or |codepoint| unchanged
if it has no uppercase mapping.
```

<a id="sym-279904"></a>

## iree_unicode_nfd_base

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 506 · prototype

```
uint32_t iree_unicode_nfd_base(uint32_t codepoint)
```

Комментарий исходника

```
Returns the NFD base character of |codepoint| (strips combining marks).
For precomposed characters like 'é' (U+00E9), returns 'e' (U+0065).
For characters without decomposition, returns |codepoint| unchanged.

This is a simplified 1:1 mapping suitable for BERT-style accent stripping.
It handles common Latin, Greek, and Cyrillic accented characters.
For full decomposition (1:N mappings), use iree_unicode_decompose().
```

<a id="sym-279905"></a>

## iree_unicode_decompose

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 523 · prototype

```
iree_host_size_t iree_unicode_decompose(uint32_t codepoint,uint32_t * out_codepoints)
```

Комментарий исходника

```
Full canonical (NFD) decomposition of |codepoint| into constituent
codepoints. Writes decomposed codepoints to |out_codepoints| and returns the
count. |out_codepoints| must have space for at least 4 codepoints.

Handles:
- Hangul syllables (U+AC00-U+D7A3): algorithmic decomposition to 2-3 Jamo
- Precomposed Latin/Greek/Cyrillic: table lookup returning base + combining
- Characters without decomposition: returns the input unchanged (count=1)

Used for NFD normalization and accent stripping. For accent stripping,
decompose then filter out combining marks (codepoints with CCC > 0).

Example: '뮨' (U+BBA8) -> [U+1106, U+1172, U+11AB] (count=3)
Example: 'é' (U+00E9) -> [U+0065, U+0301] (count=2, base + combining acute)
Example: 'A' (U+0041) -> [U+0041] (count=1, unchanged)
```

<a id="sym-279906"></a>

## iree_unicode_ccc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 533 · prototype

```
uint8_t iree_unicode_ccc(uint32_t codepoint)
```

Комментарий исходника

```
Returns the Canonical Combining Class (CCC) for |codepoint|.
Returns 0 for base characters (starters), non-zero for combining marks.
CCC values are used to canonically order combining marks.
```

<a id="sym-279907"></a>

## iree_unicode_compose_pair

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 538 · prototype

```
uint32_t iree_unicode_compose_pair(uint32_t base,uint32_t combining)
```

Комментарий исходника

```
Looks up a canonical composition: base + combining -> composed.
Returns the composed codepoint, or 0 if no composition exists.
This is a building block for NFC normalization.
```

<a id="sym-279908"></a>

## iree_unicode_compose

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 578 · prototype

```
iree_status_t iree_unicode_compose(iree_string_view_t input,char * out_buffer,iree_host_size_t capacity,iree_host_size_t * out_length)
```

Комментарий исходника

```
Applies canonical ordering and composition to UTF-8 input.
Writes result to |out_buffer| (max |capacity| bytes).
Returns the output length in |*out_length|.

IMPORTANT: This is NOT full NFC normalization. It performs:
1. Canonical ordering (sort combining marks by CCC)
2. Canonical composition (combine base + combining -> precomposed)

It does NOT perform NFD decomposition first, which full NFC requires.
Full NFC is: Compose(Decompose(input)). This function only does Compose().

This is sufficient when:
- Input is already in NFD form (fully decomposed)
- Input is already in NFC form (nothing to compose)
- Input is from typical user keyboards (OS normalizes to NFC)

This may produce incorrect results when:
- Input has precomposed characters followed by additional combining marks
that would interact differently if the precomposed char were decomposed
- Example: é (U+00E9) + combining mark might need decomposition first

For tokenizer use cases (BERT, GPT, LLaMA), this limitation is acceptable:
- BERT uses NFD + accent stripping, not NFC
- GPT-2/LLaMA use no normalizer at all
- Real-world input text is typically already NFC from OS input methods

If full NFC is needed later, add iree_unicode_nfc() that decomposes first.

Buffer requirements:
|capacity| must be >= input.size (output can only shrink via composition).
Uses a small fixed internal buffer (~128 bytes) for processing.

Combining sequence limit:
Returns IREE_STATUS_RESOURCE_EXHAUSTED if any combining sequence exceeds
32 codepoints (starter + combining marks). This limit exceeds Unicode's
Stream-Safe Text Format (30 characters) and handles all real-world text.

Requires valid UTF-8 input. Behavior is undefined for invalid sequences.
```

<a id="sym-279909"></a>

## iree_unicode_nfc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 602 · prototype

```
iree_status_t iree_unicode_nfc(iree_string_view_t input,iree_host_size_t out_capacity,char * out_buffer,iree_host_size_t * out_length)
```

Комментарий исходника

```
Applies full NFC (Canonical Composition) normalization to UTF-8 input.
This performs the complete NFC algorithm:
1. NFD decomposition (canonically decompose all characters)
2. Canonical ordering (sort combining marks by CCC)
3. Canonical composition (combine base + combining -> precomposed)

Unlike iree_unicode_compose() which only performs steps 2-3, this function
handles characters that require decomposition first, such as:
- CJK Compatibility Ideographs (U+2F800-U+2FA1D)
- Characters with canonical decompositions that differ from their form

Use this function when processing text that may contain non-NFC characters,
such as tokenizer inputs from arbitrary sources.

Buffer requirements:
|out_capacity| should be >= input.size * 4 to handle worst-case NFD
expansion (Hangul syllables can decompose to 3 Jamo, each up to 3 bytes
UTF-8). In practice, most text does not expand significantly.

Requires valid UTF-8 input. Behavior is undefined for invalid sequences.
```

<a id="sym-279910"></a>

## iree_unicode_decompose_singleton

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 621 · prototype

```
iree_host_size_t iree_unicode_decompose_singleton(uint32_t codepoint,uint32_t * out_codepoints)
```

Комментарий исходника

```
Decomposes only singleton mappings and Hangul syllables.
Writes decomposed codepoints to |out_codepoints| (must have space for 4).
Returns the number of codepoints written (1-3).

This is a subset of full decomposition, handling only:
- Hangul syllables (U+AC00-U+D7A3): algorithmic decomposition to 2-3 Jamo
- CJK Compatibility Ideographs: singleton decomposition to canonical form
- All other characters: unchanged (including precomposed like é)

Used by NFC normalization where precomposed characters should be preserved,
but compatibility mappings and Hangul must still be decomposed for proper
canonical composition.

Unlike iree_unicode_decompose() which decomposes ALL precomposed characters
(for accent stripping), this function preserves them (é stays as é).
```

<a id="sym-279911"></a>

## iree_unicode_decompose_nfc_canonical

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 640 · prototype

```
iree_host_size_t iree_unicode_decompose_nfc_canonical(uint32_t codepoint,uint32_t * out_codepoints)
```

Комментарий исходника

```
Decomposes a codepoint for NFC canonical normalization.
Writes decomposed codepoints to |out_codepoints| (must have space for 4).
Returns the number of codepoints written (1-4).

Handles ALL NFC-required decompositions:
- Hangul syllables (U+AC00-U+D7A3): algorithmic decomposition to 2-3 Jamo
- CJK Compatibility Ideographs: singleton decomposition to canonical form
- NFC_QC=No characters: full recursive canonical decomposition (singletons,
Indic nukta combinations, Tibetan subjoined, Hebrew dagesh, Musical
symbols)
- All other characters: unchanged

Unlike iree_unicode_decompose_singleton, this function handles the complete
set of characters that must be decomposed for NFC correctness, including
multi-codepoint canonical decompositions and singleton NFC_QC=No characters
not in the CJK compatibility range.
```

<a id="sym-279912"></a>

## iree_unicode_decompose_nfkd

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/unicode.h, строка 659 · prototype

```
iree_host_size_t iree_unicode_decompose_nfkd(uint32_t codepoint,uint32_t * out_codepoints)
```

Комментарий исходника

```
NFKD (Normalization Form Compatibility Decomposition) of |codepoint|.
Writes decomposed codepoints to |out_codepoints|.
|out_codepoints| must have space for
IREE_UNICODE_NFKD_MAX_DECOMPOSITION_LENGTH codepoints (18). Returns the
number of codepoints written (1-18).

NFKD = NFD (canonical decomposition) + compatibility decomposition:
- Canonical (NFD): é → e + combining acute (preserves visual appearance)
- Compatibility (K): ﬁ → fi, ① → 1, ㎞ → km (normalizes for comparison)

Handles:
- Compatibility decompositions (table lookup)
- Hangul syllables (algorithmic to 2-3 Jamo)
- Recursive canonical decomposition on results

Used by NFKD normalizer for tokenizers like XLNet and ALBERT.
```

<a id="sym-279913"></a>

## iree_wait_handle_immediate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 47 · function

```
iree_wait_handle_t iree_wait_handle_immediate(void)
```

AST · строки 47–51

```
48 Объявляет — iree_wait_handle_t wait_handle;
49 Вызывает memset(&wait_handle, 0, sizeof(wait_handle))
50 Возвращает wait_handle
```

<a id="sym-279914"></a>

## iree_wait_handle_is_immediate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 54 · function

```
bool iree_wait_handle_is_immediate(iree_wait_handle_t handle)
```

Результат определяет оператор == для левого операнда handle.type и правого операнда IREE_WAIT_PRIMITIVE_TYPE_NONE.

AST · строки 54–56

```
55 Возвращает handle.type == IREE_WAIT_PRIMITIVE_TYPE_NONE
```

<a id="sym-279915"></a>

## iree_wait_handle_wrap_primitive

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 61 · prototype

```
void iree_wait_handle_wrap_primitive(iree_wait_primitive_type_t primitive_type,iree_wait_primitive_value_t primitive_value,iree_wait_handle_t * out_handle)
```

Комментарий исходника

```
Initializes a wait handle with the given primitive type and value.
Wait handles do not retain the provided primitives and they must be kept
valid (allocated and open) for the duration any wait handle references them.
```

<a id="sym-279916"></a>

## iree_wait_handle_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 69 · prototype

```
void iree_wait_handle_deinitialize(iree_wait_handle_t * handle)
```

Комментарий исходника

```
Deinitializes a wait handle.
Note that wait handles do not retain the underlying wait primitive and
deinitializing a handle will not close the resource.
```

<a id="sym-279917"></a>

## iree_wait_handle_close

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 72 · prototype

```
void iree_wait_handle_close(iree_wait_handle_t * handle)
```

Комментарий исходника

```
Closes a wait handle and resets |handle|.
```

<a id="sym-279918"></a>

## iree_wait_handle_ctl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 75 · prototype

```
iree_status_t iree_wait_handle_ctl(iree_wait_source_t wait_source,iree_wait_source_command_t command,const void * params,void ** inout_ptr)
```

Комментарий исходника

```
iree_wait_source_t control function.
```

<a id="sym-279919"></a>

## iree_wait_handle_from_source

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 81 · function

```
iree_wait_handle_t * iree_wait_handle_from_source(iree_wait_source_t * wait_source)
```

AST · строки 81–86

```
83 Возвращает wait_source->ctl == iree_wait_handle_ctl ? (iree_wait_handle_t*)wait_source->storage : NULL
```

<a id="sym-279920"></a>

## iree_wait_set_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 114 · prototype

```
iree_status_t iree_wait_set_allocate(iree_host_size_t capacity,iree_allocator_t allocator,iree_wait_set_t ** out_set)
```

Комментарий исходника

```
Allocates a wait set with the maximum |capacity| of unique handles.
```

<a id="sym-279921"></a>

## iree_wait_set_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 119 · prototype

```
void iree_wait_set_free(iree_wait_set_t * set)
```

Комментарий исходника

```
Frees a wait set. The wait set must not be being waited on.
```

<a id="sym-279922"></a>

## iree_wait_set_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 122 · prototype

```
bool iree_wait_set_is_empty(const iree_wait_set_t * set)
```

Комментарий исходника

```
Returns true if there are no handles registered with the set.
```

<a id="sym-279923"></a>

## iree_wait_set_insert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 127 · prototype

```
iree_status_t iree_wait_set_insert(iree_wait_set_t * set,iree_wait_handle_t handle)
```

Комментарий исходника

```
Inserts a wait handle into the set.
If the handle is already in the set it will be reference counted such that a
matching number of iree_wait_set_erase calls are required.
```

<a id="sym-279924"></a>

## iree_wait_set_erase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 133 · prototype

```
void iree_wait_set_erase(iree_wait_set_t * set,iree_wait_handle_t handle)
```

Комментарий исходника

```
Erases a single instance of a wait handle from the set.
Decrements the reference count; if the same handle was inserted multiple
times then it may still remain in the set after the call returns.
```

<a id="sym-279925"></a>

## iree_wait_set_clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 136 · prototype

```
void iree_wait_set_clear(iree_wait_set_t * set)
```

Комментарий исходника

```
Clears all handles from the wait set.
```

<a id="sym-279926"></a>

## iree_wait_all

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 159 · prototype

```
iree_status_t iree_wait_all(iree_wait_set_t * set,iree_time_t deadline_ns)
```

Комментарий исходника

```
Blocks the caller until all of the passed wait handles are signaled or the
|deadline_ns| elapses.

A deadline of IREE_DURATION_ZERO will act as a poll and not block the caller.
IREE_DURATION_INFINITE can be used to block until signaled.

Returns success if all handles were signaled either prior to the call or
during the wait.

Returns IREE_STATUS_DEADLINE_EXCEEDED if the deadline elapses without all
handles having been signaled. Note that zero or more handles may have
actually signaled even if the deadline is exceeded (such as if they signal
while the waiting thread is resuming from the failed wait).

iree_wait_set_t is thread-compatible; only one thread may be manipulating or
waiting on a set at any time.
```

<a id="sym-279927"></a>

## iree_wait_any

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 183 · prototype

```
iree_status_t iree_wait_any(iree_wait_set_t * set,iree_time_t deadline_ns,iree_wait_handle_t * out_wake_handle)
```

Комментарий исходника

```
Blocks the caller until at least one of the handles is signaled or the
|deadline_ns| elapses.

A deadline of IREE_TIME_INFINITE_PAST will act as a poll and not block the
caller. IREE_TIME_INFINITE_FUTURE can be used to block until signaled.

Returns success if all handles were signaled either prior to the call or
during the wait. A handle of one of the signaled handles will be returned in
the optional |out_wake_handle| argument; note however that one or more
handles may have signaled and which handle is returned is unspecified.
Callers are expected to use the handle to short-circuit scanning the handles
list but if a full scan is going to happen regardless it can be ignored.

|out_wake_handle| contains an optimization for wait-wake-erase set
operations; it is cheap to pass the woken handle to iree_wait_set_erase if
there are no interleaving operations that change the set layout.

Returns IREE_STATUS_DEADLINE_EXCEEDED if the deadline elapses without any
handle having been signaled.

iree_wait_set_t is thread-compatible; only one thread may be manipulating or
waiting on a set at any time.
```

<a id="sym-279928"></a>

## iree_wait_one

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 199 · prototype

```
iree_status_t iree_wait_one(iree_wait_handle_t * handle,iree_time_t deadline_ns)
```

Комментарий исходника

```
Blocks the caller until the given wait handle is signaled or |deadline_ns|
elapses. This is functionally equivalent to iree_wait_any/iree_wait_all used
on a set with a single handle in it but depending on the implementation may
not require additional allocations/state tracking.

A deadline of IREE_TIME_INFINITE_PAST will act as a poll and not block the
caller. IREE_TIME_INFINITE_FUTURE can be used to block until signaled.

Returns success if the handle was signaled either prior to the call or
during the wait.

Returns IREE_STATUS_DEADLINE_EXCEEDED if the deadline elapses without the
handle having been signaled.
```

<a id="sym-279929"></a>

## iree_event_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 218 · prototype

```
iree_status_t iree_event_initialize(bool initial_state,iree_event_t * out_event)
```

Комментарий исходника

```
Initializes an event in either the signaled or unsignaled state.
The event must be closed with iree_event_deinitialize.
```

<a id="sym-279930"></a>

## iree_event_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 222 · prototype

```
void iree_event_deinitialize(iree_event_t * event)
```

Комментарий исходника

```
Deinitializes an event.
```

<a id="sym-279931"></a>

## iree_event_set

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 228 · prototype

```
void iree_event_set(iree_event_t * event)
```

Комментарий исходника

```
Sets the event object to the signaled state.
The event stays signaled until iree_event_reset is called. Multiple waiters
will be woken and attempted waits while the event is set will succeed
immediately.
```

<a id="sym-279932"></a>

## iree_event_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 232 · prototype

```
void iree_event_reset(iree_event_t * event)
```

Комментарий исходника

```
Resets the event object to the unsignaled state.
Resetting an event that is already reset has no effect.
```

<a id="sym-279933"></a>

## iree_event_await

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle.h, строка 236 · prototype

```
iree_wait_source_t iree_event_await(iree_event_t * event)
```

Комментарий исходника

```
Returns a wait source reference to |event|.
The event must be kept live for as long as the reference is live.
```

<a id="sym-279934"></a>

## iree_wait_primitive_create_native

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle_posix.h, строка 38 · prototype

```
iree_status_t iree_wait_primitive_create_native(bool initial_state,iree_wait_handle_t * out_handle)
```

Комментарий исходника

```
Creates a wait primitive of the type native to the current platform.
May fail if resources are exhausted or wait handles are not supported.
The handle must be closed with iree_wait_handle_close to release its
resources.
```

<a id="sym-279935"></a>

## iree_wait_handle_close

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle_posix.h, строка 44 · prototype

```
void iree_wait_handle_close(iree_wait_handle_t * handle)
```

Комментарий исходника

```
Closes an existing handle from iree_wait_primitive_create_native or
iree_wait_primitive_clone. Must not be called while there are any waiters on
the handle.
```

<a id="sym-279936"></a>

## iree_wait_primitive_compare_identical

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle_posix.h, строка 49 · prototype

```
bool iree_wait_primitive_compare_identical(const iree_wait_handle_t * lhs,const iree_wait_handle_t * rhs)
```

Комментарий исходника

```
Returns true if the two handles are identical in representation.
Note that two unique handles may point to the same underlying primitive
object (such as when they have been cloned).
```

<a id="sym-279937"></a>

## iree_wait_primitive_get_read_fd

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle_posix.h, строка 54 · prototype

```
int iree_wait_primitive_get_read_fd(const iree_wait_handle_t * handle)
```

Комментарий исходника

```
Returns an fd that can be used to read/wait on the handle.
Returns -1 if the handle is invalid.
```

<a id="sym-279938"></a>

## iree_wait_primitive_read

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle_posix.h, строка 60 · prototype

```
iree_status_t iree_wait_primitive_read(iree_wait_handle_t * handle,iree_time_t deadline_ns)
```

Комментарий исходника

```
Reads a nonce from the given handle and blocks the caller if none are
available. IREE_TIME_INFINITE_PAST can be used to poll (the call will never
block) and IREE_TIME_INFINITE_FUTURE can be used to block until the primitive
is written.
```

<a id="sym-279939"></a>

## iree_wait_primitive_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle_posix.h, строка 65 · prototype

```
iree_status_t iree_wait_primitive_write(iree_wait_handle_t * handle)
```

Комментарий исходника

```
Writes a nonce to the given handle causing it to signal any waiters.
The exact value written is platform/primitive specific.
```

<a id="sym-279940"></a>

## iree_wait_primitive_clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/internal/wait_handle_posix.h, строка 69 · prototype

```
iree_status_t iree_wait_primitive_clear(iree_wait_handle_t * handle)
```

Комментарий исходника

```
Clears the wait primitive by repeatedly reading values until no more remain.
Never blocks the caller.
```

<a id="sym-279941"></a>

## iree_loop_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop.h, строка 117 · function

```
iree_loop_t iree_loop_null()
```

AST · строки 117–120

```
118 Объявляет — iree_loop_t loop = {NULL, NULL};
119 Возвращает loop
```

<a id="sym-279942"></a>

## iree_loop_call

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop.h, строка 126 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_call(iree_loop_t loop,iree_loop_priority_t priority,iree_loop_callback_fn_t callback,void * user_data)
```

Комментарий исходника

```
Executes |callback| from the loop at some point in the future.

The callback is guaranteed to be issued but in an undefined order.
|user_data| is not retained and must be live until the callback is issued.
```

<a id="sym-279943"></a>

## iree_loop_dispatch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop.h, строка 141 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_dispatch(iree_loop_t loop,const uint32_t workgroup_count_xyz[3],iree_loop_workgroup_fn_t workgroup_callback,iree_loop_callback_fn_t completion_callback,void * user_data)
```

Комментарий исходника

```
Executes |workgroup_callback| from the loop at some point in the future
with grid dispatch of |workgroup_count_xyz| workgroups. Each
|workgroup_callback| will receive its XYZ location in the grid and
|completion_callback| will be issued upon completion (or failure).
The dispatched workgroups are not guaranteed to run concurrently and must
not perform blocking operations.

The completion callback is guaranteed to be issued but in an undefined order.
The workgroup callback runs serially or concurrently from multiple threads.
|user_data| is not retained and must be live until the callback is issued.
```

<a id="sym-279944"></a>

## iree_loop_wait_until

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop.h, строка 153 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_wait_until(iree_loop_t loop,iree_timeout_t timeout,iree_loop_callback_fn_t callback,void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-279945"></a>

## iree_loop_wait_one

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop.h, строка 161 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_wait_one(iree_loop_t loop,iree_wait_source_t wait_source,iree_timeout_t timeout,iree_loop_callback_fn_t callback,void * user_data)
```

Комментарий исходника

```
Waits until the |wait_source| is satisfied or |timeout| is reached and then
issues |callback|.

The callback is guaranteed to be issued.
|user_data| is not retained and must be live until the callback is issued.
```

<a id="sym-279946"></a>

## iree_loop_wait_any

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop.h, строка 171 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_wait_any(iree_loop_t loop,iree_host_size_t count,iree_wait_source_t * wait_sources,iree_timeout_t timeout,iree_loop_callback_fn_t callback,void * user_data)
```

Комментарий исходника

```
Waits until one or more of the |wait_sources| is satisfied or |timeout| is
reached and then issues |callback|.

The callback is guaranteed to be issued.
|wait_sources| and |user_data| is not retained and must be live until the
callback is issued.
```

<a id="sym-279947"></a>

## iree_loop_wait_all

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop.h, строка 181 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_wait_all(iree_loop_t loop,iree_host_size_t count,iree_wait_source_t * wait_sources,iree_timeout_t timeout,iree_loop_callback_fn_t callback,void * user_data)
```

Комментарий исходника

```
Waits until all of the |wait_sources| is satisfied or |timeout| is reached
and then issues |callback|.

The callback is guaranteed to be issued.
|wait_sources| and |user_data| is not retained and must be live until the
callback is issued.
```

<a id="sym-279948"></a>

## iree_loop_drain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop.h, строка 190 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_drain(iree_loop_t loop,iree_timeout_t timeout)
```

Комментарий исходника

```
Blocks the caller and waits until the loop is idle or |timeout| is reached.

Not all implementations support this and may return
IREE_STATUS_DEADLINE_EXCEEDED immediately when work is still pending.
|user_data| is not retained and must be live until the callback is issued.
```

<a id="sym-279949"></a>

## iree_loop_emscripten_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_emscripten.h, строка 27 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_emscripten_allocate(iree_allocator_t allocator,iree_loop_emscripten_t ** out_loop)
```

Комментарий исходника

```
Allocates a loop using |allocator| stored into |out_loop|.
```

<a id="sym-279950"></a>

## iree_loop_emscripten_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_emscripten.h, строка 31 · prototype

```
IREE_API_EXPORT void iree_loop_emscripten_free(iree_loop_emscripten_t * loop)
```

Комментарий исходника

```
Frees |loop_emscripten|, aborting all pending operations.
```

<a id="sym-279951"></a>

## iree_loop_emscripten_ctl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_emscripten.h, строка 34 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_emscripten_ctl(void * self,iree_loop_command_t command,const void * params,void ** inout_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-279952"></a>

## iree_loop_emscripten

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_emscripten.h, строка 38 · function

```
iree_loop_t iree_loop_emscripten(iree_loop_emscripten_t * data)
```

AST · строки 38–44

```
39 Объявляет — iree_loop_t loop = { data, iree_loop_emscripten_ctl, };
43 Возвращает loop
```

<a id="sym-279953"></a>

## iree_loop_inline_ctl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_inline.h, строка 22 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_inline_ctl(void * self,iree_loop_command_t command,const void * params,void ** inout_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-279954"></a>

## iree_loop_inline_using_storage_ctl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_inline.h, строка 27 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_inline_using_storage_ctl(void * self,iree_loop_command_t command,const void * params,void ** inout_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-279955"></a>

## iree_loop_inline

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_inline.h, строка 50 · function

```
iree_loop_t iree_loop_inline(iree_status_t * out_status)
```

AST · строки 50–53

```
51 Объявляет — iree_loop_t loop = {out_status, iree_loop_inline_ctl};
52 Возвращает loop
```

<a id="sym-279956"></a>

## iree_loop_inline_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_inline.h, строка 75 · function

```
iree_loop_t iree_loop_inline_initialize(iree_loop_inline_storage_t * storage)
```

AST · строки 75–83

```
77 Записывает в storage->status значение iree_ok_status()
78 Объявляет — iree_loop_t loop = { storage, iree_loop_inline_using_storage_ctl, };
82 Возвращает loop
```

<a id="sym-279957"></a>

## iree_loop_inline_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_inline.h, строка 85 · function

```
void iree_loop_inline_deinitialize(iree_loop_inline_storage_t * storage)
```

AST · строки 85–90

```
87 Если (!storage)
87   Завершает вызов без значения
88 Вызывает iree_status_ignore(storage->status)
89 Записывает в storage->status значение iree_ok_status()
```

<a id="sym-279958"></a>

## iree_loop_sync_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_sync.h, строка 44 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_sync_allocate(iree_loop_sync_options_t options,iree_allocator_t allocator,iree_loop_sync_t ** out_loop_sync)
```

Комментарий исходника

```
Allocates a synchronous loop using |allocator| stored into |out_loop_sync|.
```

<a id="sym-279959"></a>

## iree_loop_sync_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_sync.h, строка 49 · prototype

```
IREE_API_EXPORT void iree_loop_sync_free(iree_loop_sync_t * loop_sync)
```

Комментарий исходника

```
Frees a synchronous |loop_sync|, aborting all pending operations.
```

<a id="sym-279960"></a>

## iree_loop_sync_wait_idle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_sync.h, строка 55 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_sync_wait_idle(iree_loop_sync_t * loop_sync,iree_timeout_t timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-279961"></a>

## iree_loop_sync_scope_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_sync.h, строка 81 · prototype

```
IREE_API_EXPORT void iree_loop_sync_scope_initialize(iree_loop_sync_t * loop_sync,iree_loop_sync_error_fn_t error_fn,void * error_user_data,iree_loop_sync_scope_t * out_scope)
```

Комментарий исходника

```
Initializes a loop scope that runs operations against |loop_sync|.
```

<a id="sym-279962"></a>

## iree_loop_sync_scope_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_sync.h, строка 86 · prototype

```
IREE_API_EXPORT void iree_loop_sync_scope_deinitialize(iree_loop_sync_scope_t * scope)
```

Комментарий исходника

```
Deinitializes a loop |scope| and aborts any pending operations.
```

<a id="sym-279963"></a>

## iree_loop_sync_ctl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_sync.h, строка 89 · prototype

```
IREE_API_EXPORT iree_status_t iree_loop_sync_ctl(void * self,iree_loop_command_t command,const void * params,void ** inout_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-279964"></a>

## iree_loop_sync_scope

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_sync.h, строка 97 · function

```
iree_loop_t iree_loop_sync_scope(iree_loop_sync_scope_t * scope)
```

AST · строки 97–103

```
98 Объявляет — iree_loop_t loop = { scope, iree_loop_sync_ctl, };
102 Возвращает loop
```

<a id="sym-279965"></a>

## AllocateLoop

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 18 · prototype

```
void AllocateLoop(iree_status_t * out_status,iree_allocator_t allocator,iree_loop_t * out_loop)
```

Комментарий исходника

```
NOTE: this file is meant to be included inside of a _test.cc source file.
The file must define these functions to allocate/free the loop.
|out_status| should receive the last global error encountered in the loop.
```

<a id="sym-279966"></a>

## FreeLoop

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 20 · prototype

```
void FreeLoop(iree_allocator_t allocator,iree_loop_t loop)
```

Реализация для этой записи пока не установлена.

<a id="sym-279967"></a>

## iree::testing::LoopTest::SetUp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 30 · function

```
void iree::testing::LoopTest::SetUp()
```

AST · строки 30–33

```
31 Вызывает IREE_TRACE_SCOPE()
32 Вызывает AllocateLoop(&loop_status, allocator, &loop)
```

<a id="sym-279968"></a>

## iree::testing::LoopTest::TearDown

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 34 · function

```
void iree::testing::LoopTest::TearDown()
```

AST · строки 34–38

```
35 Вызывает IREE_TRACE_SCOPE()
36 Вызывает FreeLoop(allocator, loop)
37 Вызывает iree_status_ignore(loop_status)
```

<a id="sym-279969"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 46 · function

```
iree::testing::TEST_F(LoopTest,Call)
```

AST · строки 46–64

```
47 Вызывает IREE_TRACE_SCOPE()
48 Объявляет — struct UserData { iree_status_t call_status = iree_status_from_code(IREE_STATUS_DATA_LOSS); } user_data;
51 Вызывает IREE_ASSERT_OK(iree_loop_call( loop, IREE_LOOP_PRIORITY_DEFAULT, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->call_status = status; return iree_ok_status(); }, &user_data))
61 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
62 Вызывает IREE_ASSERT_OK(loop_status)
63 Вызывает IREE_ASSERT_OK(user_data.call_status)
```

<a id="sym-279970"></a>

## iree::testing::TEST_F::__anond5d1aafa0102

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 53 · function

```
iree::testing::TEST_F::__anond5d1aafa0102(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 53–59

```
53 Захват лямбды — []
54 Вызывает IREE_TRACE_SCOPE()
55 Вызывает IREE_EXPECT_OK(status)
56 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
57 Записывает в user_data->call_status значение status
58 Возвращает iree_ok_status()
```

<a id="sym-279971"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 67 · function

```
iree::testing::TEST_F(LoopTest,CallFork)
```

AST · строки 67–117

```
68 Вызывает IREE_TRACE_SCOPE()
69 Объявляет — struct UserData { bool called_a = false; bool called_b = false; bool called_c = false; } user_data;
76 Вызывает IREE_ASSERT_OK(iree_loop_call( loop, IREE_LOOP_PRIORITY_DEFAULT, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->called_a = true; // B IREE_EXPECT_OK(iree_loop_call( loop, IREE_LOOP_PRIORITY_DEFAULT, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->called_b = true; return iree_ok_status(); }, user_data)); // C IREE_EXPECT_OK(iree_loop_call( loop, IREE_LOOP_PRIORITY_DEFAULT, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->called_c = true; return iree_ok_status(); }, user_data)); return iree_ok_status(); }, &user_data))
112 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
113 Вызывает IREE_ASSERT_OK(loop_status)
114 Вызывает EXPECT_TRUE(user_data.called_a)
115 Вызывает EXPECT_TRUE(user_data.called_b)
116 Вызывает EXPECT_TRUE(user_data.called_c)
```

<a id="sym-279972"></a>

## iree::testing::TEST_F::__anond5d1aafa0202

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 78 · function

```
iree::testing::TEST_F::__anond5d1aafa0202(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 78–109

```
78 Захват лямбды — []
79 Вызывает IREE_TRACE_SCOPE()
80 Вызывает IREE_EXPECT_OK(status)
81 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
82 Записывает в user_data->called_a значение true
85 Вызывает IREE_EXPECT_OK(iree_loop_call( loop, IREE_LOOP_PRIORITY_DEFAULT, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->called_b = true; return iree_ok_status(); }, user_data))
97 Вызывает IREE_EXPECT_OK(iree_loop_call( loop, IREE_LOOP_PRIORITY_DEFAULT, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->called_c = true; return iree_ok_status(); }, user_data))
108 Возвращает iree_ok_status()
```

<a id="sym-279973"></a>

## iree::testing::TEST_F::__anond5d1aafa0202::__anond5d1aafa0302

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 87 · function

```
iree::testing::TEST_F::__anond5d1aafa0202::__anond5d1aafa0302(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 87–93

```
87 Захват лямбды — []
88 Вызывает IREE_TRACE_SCOPE()
89 Вызывает IREE_EXPECT_OK(status)
90 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
91 Записывает в user_data->called_b значение true
92 Возвращает iree_ok_status()
```

<a id="sym-279974"></a>

## iree::testing::TEST_F::__anond5d1aafa0202::__anond5d1aafa0402

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 99 · function

```
iree::testing::TEST_F::__anond5d1aafa0202::__anond5d1aafa0402(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 99–105

```
99 Захват лямбды — []
100 Вызывает IREE_TRACE_SCOPE()
101 Вызывает IREE_EXPECT_OK(status)
102 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
103 Записывает в user_data->called_c значение true
104 Возвращает iree_ok_status()
```

<a id="sym-279975"></a>

## iree::testing::CallRepeatedFn

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 125 · function

```
iree_status_t iree::testing::CallRepeatedFn(void * user_data_ptr,iree_loop_t loop,iree_status_t status)
```

AST · строки 125–135

```
127 Вызывает IREE_TRACE_SCOPE()
128 Вызывает IREE_EXPECT_OK(status)
129 Объявляет — auto* user_data = reinterpret_cast<CallRepeatedData*>(user_data_ptr);
130 Если (--user_data->remaining)
131   Вызывает IREE_RETURN_IF_ERROR(iree_loop_call(loop, IREE_LOOP_PRIORITY_DEFAULT, CallRepeatedFn, user_data))
134 Возвращает iree_ok_status()
```

<a id="sym-279976"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 136 · function

```
iree::testing::TEST_F(LoopTest,CallRepeated)
```

AST · строки 136–144

```
137 Вызывает IREE_TRACE_SCOPE()
138 Объявляет — CallRepeatedData user_data;
139 Вызывает IREE_ASSERT_OK(iree_loop_call(loop, IREE_LOOP_PRIORITY_DEFAULT, CallRepeatedFn, &user_data))
141 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
142 Вызывает IREE_ASSERT_OK(loop_status)
143 Вызывает EXPECT_EQ(user_data.remaining, 0)
```

<a id="sym-279977"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 147 · function

```
iree::testing::TEST_F(LoopTest,CallFailure)
```

AST · строки 147–165

```
148 Вызывает IREE_TRACE_SCOPE()
149 Объявляет — struct UserData { bool completed = false; } user_data;
152 Вызывает IREE_ASSERT_OK(iree_loop_call( loop, IREE_LOOP_PRIORITY_DEFAULT, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); EXPECT_FALSE(user_data->completed); user_data->completed = true; return iree_status_from_code(IREE_STATUS_DATA_LOSS); }, &user_data))
163 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
164 Вызывает IREE_EXPECT_STATUS_IS(IREE_STATUS_DATA_LOSS, loop_status)
```

<a id="sym-279978"></a>

## iree::testing::TEST_F::__anond5d1aafa0502

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 154 · function

```
iree::testing::TEST_F::__anond5d1aafa0502(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 154–161

```
154 Захват лямбды — []
155 Вызывает IREE_TRACE_SCOPE()
156 Вызывает IREE_EXPECT_OK(status)
157 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
158 Вызывает EXPECT_FALSE(user_data->completed)
159 Записывает в user_data->completed значение true
160 Возвращает iree_status_from_code(IREE_STATUS_DATA_LOSS)
```

<a id="sym-279979"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 168 · function

```
iree::testing::TEST_F(LoopTest,CallFailureAborts)
```

AST · строки 168–207

```
169 Вызывает IREE_TRACE_SCOPE()
170 Объявляет — struct UserData { bool did_call_callback = false; bool did_wait_callback = false; } user_data;
176 Вызывает IREE_ASSERT_OK(iree_loop_call( loop, IREE_LOOP_PRIORITY_DEFAULT, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); EXPECT_FALSE(user_data->did_call_callback); user_data->did_call_callback = true; return iree_status_from_code(IREE_STATUS_DATA_LOSS); }, &user_data))
190 Вызывает IREE_ASSERT_OK(iree_loop_wait_until( loop, iree_make_timeout_ms(1 * 60 * 1000), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_STATUS_IS(IREE_STATUS_ABORTED, status); iree_status_ignore(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); EXPECT_FALSE(user_data->did_wait_callback); user_data->did_wait_callback = true; return iree_ok_status(); }, &user_data))
203 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
204 Вызывает IREE_EXPECT_STATUS_IS(IREE_STATUS_DATA_LOSS, loop_status)
205 Вызывает EXPECT_TRUE(user_data.did_call_callback)
206 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
```

<a id="sym-279980"></a>

## iree::testing::TEST_F::__anond5d1aafa0602

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 178 · function

```
iree::testing::TEST_F::__anond5d1aafa0602(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 178–185

```
178 Захват лямбды — []
179 Вызывает IREE_TRACE_SCOPE()
180 Вызывает IREE_EXPECT_OK(status)
181 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
182 Вызывает EXPECT_FALSE(user_data->did_call_callback)
183 Записывает в user_data->did_call_callback значение true
184 Возвращает iree_status_from_code(IREE_STATUS_DATA_LOSS)
```

<a id="sym-279981"></a>

## iree::testing::TEST_F::__anond5d1aafa0702

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 192 · function

```
iree::testing::TEST_F::__anond5d1aafa0702(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 192–200

```
192 Захват лямбды — []
193 Вызывает IREE_TRACE_SCOPE()
194 Вызывает IREE_EXPECT_STATUS_IS(IREE_STATUS_ABORTED, status)
195 Вызывает iree_status_ignore(status)
196 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
197 Вызывает EXPECT_FALSE(user_data->did_wait_callback)
198 Записывает в user_data->did_wait_callback значение true
199 Возвращает iree_ok_status()
```

<a id="sym-279982"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 211 · function

```
iree::testing::TEST_F(LoopTest,CallFailureAbortsNested)
```

AST · строки 211–252

```
212 Вызывает IREE_TRACE_SCOPE()
213 Объявляет — struct UserData { bool did_call_callback = false; bool did_wait_callback = false; } user_data;
219 Вызывает IREE_ASSERT_OK(iree_loop_call( loop, IREE_LOOP_PRIORITY_DEFAULT, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); EXPECT_FALSE(user_data->did_call_callback); user_data->did_call_callback = true; // Enqueue a wait that will never complete - if it runs it means we // didn't correctly abort it. We are enqueuing it reentrantly as a user // would before we encounter the error below. IREE_EXPECT_OK(iree_loop_wait_until( loop, iree_make_timeout_ms(1 * 60 * 1000), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_STATUS_IS(IREE_STATUS_ABORTED, status); iree_status_ignore(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); EXPECT_FALSE(user_data->did_wait_callback); user_data->did_wait_callback = true; return iree_ok_status(); }, user_data)); return iree_status_from_code(IREE_STATUS_DATA_LOSS); }, &user_data))
248 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
249 Вызывает IREE_EXPECT_STATUS_IS(IREE_STATUS_DATA_LOSS, loop_status)
250 Вызывает EXPECT_TRUE(user_data.did_call_callback)
251 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
```

<a id="sym-279983"></a>

## iree::testing::TEST_F::__anond5d1aafa0802

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 221 · function

```
iree::testing::TEST_F::__anond5d1aafa0802(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 221–245

```
221 Захват лямбды — []
222 Вызывает IREE_TRACE_SCOPE()
223 Вызывает IREE_EXPECT_OK(status)
224 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
225 Вызывает EXPECT_FALSE(user_data->did_call_callback)
226 Записывает в user_data->did_call_callback значение true
231 Вызывает IREE_EXPECT_OK(iree_loop_wait_until( loop, iree_make_timeout_ms(1 * 60 * 1000), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_STATUS_IS(IREE_STATUS_ABORTED, status); iree_status_ignore(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); EXPECT_FALSE(user_data->did_wait_callback); user_data->did_wait_callback = true; return iree_ok_status(); }, user_data))
244 Возвращает iree_status_from_code(IREE_STATUS_DATA_LOSS)
```

<a id="sym-279984"></a>

## iree::testing::TEST_F::__anond5d1aafa0802::__anond5d1aafa0902

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 233 · function

```
iree::testing::TEST_F::__anond5d1aafa0802::__anond5d1aafa0902(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 233–241

```
233 Захват лямбды — []
234 Вызывает IREE_TRACE_SCOPE()
235 Вызывает IREE_EXPECT_STATUS_IS(IREE_STATUS_ABORTED, status)
236 Вызывает iree_status_ignore(status)
237 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
238 Вызывает EXPECT_FALSE(user_data->did_wait_callback)
239 Записывает в user_data->did_wait_callback значение true
240 Возвращает iree_ok_status()
```

<a id="sym-279985"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 260 · function

```
iree::testing::TEST_F(LoopTest,DispatchEmpty)
```

AST · строки 260–289

```
261 Вызывает IREE_TRACE_SCOPE()
262 Объявляет — struct UserData { std::atomic<int> workgroup_count = {0}; bool completed = false; } user_data;
266 Объявляет — const uint32_t xyz[3] = {1, 0, 0};
267 Вызывает IREE_ASSERT_OK(iree_loop_dispatch( loop, xyz, +[](void* user_data_ptr, iree_loop_t loop, uint32_t workgroup_x, uint32_t workgroup_y, uint32_t workgroup_z) { IREE_TRACE_SCOPE(); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); ++user_data->workgroup_count; return iree_ok_status(); }, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); EXPECT_FALSE(user_data->completed); user_data->completed = true; return iree_ok_status(); }, &user_data))
285 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
286 Вызывает IREE_ASSERT_OK(loop_status)
287 Вызывает EXPECT_EQ(user_data.workgroup_count, 0)
288 Вызывает EXPECT_TRUE(user_data.completed)
```

<a id="sym-279986"></a>

## iree::testing::TEST_F::__anond5d1aafa0a02

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 270 · function

```
iree::testing::TEST_F::__anond5d1aafa0a02(void* user_data_ptr, iree_loop_t loop, uint32_t workgroup_x, uint32_t workgroup_y, uint32_t workgroup_z)
```

Лямбда AST · строки 270–275

```
269 Захват лямбды — []
271 Вызывает IREE_TRACE_SCOPE()
272 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
273 Операция — ++user_data->workgroup_count
274 Возвращает iree_ok_status()
```

<a id="sym-279987"></a>

## iree::testing::TEST_F::__anond5d1aafa0b02

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 276 · function

```
iree::testing::TEST_F::__anond5d1aafa0b02(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 276–283

```
276 Захват лямбды — []
277 Вызывает IREE_TRACE_SCOPE()
278 Вызывает IREE_EXPECT_OK(status)
279 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
280 Вызывает EXPECT_FALSE(user_data->completed)
281 Записывает в user_data->completed значение true
282 Возвращает iree_ok_status()
```

<a id="sym-279988"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 292 · function

```
iree::testing::TEST_F(LoopTest,DispatchGrid)
```

AST · строки 292–321

```
293 Вызывает IREE_TRACE_SCOPE()
294 Объявляет — struct UserData { std::atomic<int> workgroup_count = {0}; bool completed = false; } user_data;
298 Объявляет — const uint32_t xyz[3] = {4, 2, 1};
299 Вызывает IREE_ASSERT_OK(iree_loop_dispatch( loop, xyz, +[](void* user_data_ptr, iree_loop_t loop, uint32_t workgroup_x, uint32_t workgroup_y, uint32_t workgroup_z) { IREE_TRACE_SCOPE(); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); ++user_data->workgroup_count; return iree_ok_status(); }, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); EXPECT_FALSE(user_data->completed); user_data->completed = true; return iree_ok_status(); }, &user_data))
317 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
318 Вызывает IREE_ASSERT_OK(loop_status)
319 Вызывает EXPECT_EQ(user_data.workgroup_count, xyz[0] * xyz[1] * xyz[2])
320 Вызывает EXPECT_TRUE(user_data.completed)
```

<a id="sym-279989"></a>

## iree::testing::TEST_F::__anond5d1aafa0c02

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 302 · function

```
iree::testing::TEST_F::__anond5d1aafa0c02(void* user_data_ptr, iree_loop_t loop, uint32_t workgroup_x, uint32_t workgroup_y, uint32_t workgroup_z)
```

Лямбда AST · строки 302–307

```
301 Захват лямбды — []
303 Вызывает IREE_TRACE_SCOPE()
304 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
305 Операция — ++user_data->workgroup_count
306 Возвращает iree_ok_status()
```

<a id="sym-279990"></a>

## iree::testing::TEST_F::__anond5d1aafa0d02

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 308 · function

```
iree::testing::TEST_F::__anond5d1aafa0d02(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 308–315

```
308 Захват лямбды — []
309 Вызывает IREE_TRACE_SCOPE()
310 Вызывает IREE_EXPECT_OK(status)
311 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
312 Вызывает EXPECT_FALSE(user_data->completed)
313 Записывает в user_data->completed значение true
314 Возвращает iree_ok_status()
```

<a id="sym-279991"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 324 · function

```
iree::testing::TEST_F(LoopTest,DispatchWorkgroupFailure)
```

AST · строки 324–350

```
325 Вызывает IREE_TRACE_SCOPE()
326 Объявляет — struct UserData { bool completed = false; } user_data;
329 Объявляет — const uint32_t xyz[3] = {4, 2, 1};
330 Вызывает IREE_ASSERT_OK(iree_loop_dispatch( loop, xyz, +[](void* user_data_ptr, iree_loop_t loop, uint32_t workgroup_x, uint32_t workgroup_y, uint32_t workgroup_z) { IREE_TRACE_SCOPE(); return iree_status_from_code(IREE_STATUS_DATA_LOSS); }, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_STATUS_IS(IREE_STATUS_DATA_LOSS, status); iree_status_ignore(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); EXPECT_FALSE(user_data->completed); user_data->completed = true; return iree_ok_status(); }, &user_data))
347 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
348 Вызывает IREE_ASSERT_OK(loop_status)
349 Вызывает EXPECT_TRUE(user_data.completed)
```

<a id="sym-279992"></a>

## iree::testing::TEST_F::__anond5d1aafa0e02

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 333 · function

```
iree::testing::TEST_F::__anond5d1aafa0e02(void* user_data_ptr, iree_loop_t loop, uint32_t workgroup_x, uint32_t workgroup_y, uint32_t workgroup_z)
```

Лямбда AST · строки 333–336

```
332 Захват лямбды — []
334 Вызывает IREE_TRACE_SCOPE()
335 Возвращает iree_status_from_code(IREE_STATUS_DATA_LOSS)
```

<a id="sym-279993"></a>

## iree::testing::TEST_F::__anond5d1aafa0f02

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 337 · function

```
iree::testing::TEST_F::__anond5d1aafa0f02(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 337–345

```
337 Захват лямбды — []
338 Вызывает IREE_TRACE_SCOPE()
339 Вызывает IREE_EXPECT_STATUS_IS(IREE_STATUS_DATA_LOSS, status)
340 Вызывает iree_status_ignore(status)
341 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
342 Вызывает EXPECT_FALSE(user_data->completed)
343 Записывает в user_data->completed значение true
344 Возвращает iree_ok_status()
```

<a id="sym-279994"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 357 · function

```
iree::testing::TEST_F(LoopTest,WaitUntilImmediate)
```

AST · строки 357–375

```
358 Вызывает IREE_TRACE_SCOPE()
359 Объявляет — struct UserData { iree_status_t wait_status = iree_status_from_code(IREE_STATUS_DATA_LOSS); } user_data;
362 Вызывает IREE_ASSERT_OK(iree_loop_wait_until( loop, iree_immediate_timeout(), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->wait_status = status; return iree_ok_status(); }, &user_data))
372 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
373 Вызывает IREE_ASSERT_OK(loop_status)
374 Вызывает IREE_ASSERT_OK(user_data.wait_status)
```

<a id="sym-279995"></a>

## iree::testing::TEST_F::__anond5d1aafa1002

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 364 · function

```
iree::testing::TEST_F::__anond5d1aafa1002(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 364–370

```
364 Захват лямбды — []
365 Вызывает IREE_TRACE_SCOPE()
366 Вызывает IREE_EXPECT_OK(status)
367 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
368 Записывает в user_data->wait_status значение status
369 Возвращает iree_ok_status()
```

<a id="sym-279996"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 378 · function

```
iree::testing::TEST_F(LoopTest,WaitUntil)
```

AST · строки 378–401

```
379 Вызывает IREE_TRACE_SCOPE()
380 Объявляет — struct UserData { iree_time_t start_ns = iree_time_now(); iree_time_t end_ns = IREE_TIME_INFINITE_FUTURE; iree_status_t wait_status = iree_status_from_code(IREE_STATUS_DATA_LOSS); } user_data;
385 Вызывает IREE_ASSERT_OK(iree_loop_wait_until( loop, iree_make_timeout_ms(50), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->end_ns = iree_time_now(); user_data->wait_status = status; return iree_ok_status(); }, &user_data))
396 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
397 Вызывает IREE_ASSERT_OK(loop_status)
398 Вызывает IREE_ASSERT_OK(user_data.wait_status)
400 Вызывает EXPECT_GE(user_data.end_ns, user_data.start_ns)
```

<a id="sym-279997"></a>

## iree::testing::TEST_F::__anond5d1aafa1102

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 387 · function

```
iree::testing::TEST_F::__anond5d1aafa1102(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 387–394

```
387 Захват лямбды — []
388 Вызывает IREE_TRACE_SCOPE()
389 Вызывает IREE_EXPECT_OK(status)
390 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
391 Записывает в user_data->end_ns значение iree_time_now()
392 Записывает в user_data->wait_status значение status
393 Возвращает iree_ok_status()
```

<a id="sym-279998"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 405 · function

```
iree::testing::TEST_F(LoopTest,MultiWaitUntil)
```

AST · строки 405–438

```
406 Вызывает IREE_TRACE_SCOPE()
407 Объявляет — struct UserData { bool woke_a = false; bool woke_b = false; } user_data;
412 Вызывает IREE_ASSERT_OK(iree_loop_wait_until( loop, iree_make_timeout_ms(25), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->woke_a = true; return iree_ok_status(); }, &user_data))
423 Вызывает IREE_ASSERT_OK(iree_loop_wait_until( loop, iree_make_timeout_ms(50), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->woke_b = true; return iree_ok_status(); }, &user_data))
434 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
435 Вызывает IREE_ASSERT_OK(loop_status)
436 Вызывает EXPECT_TRUE(user_data.woke_a)
437 Вызывает EXPECT_TRUE(user_data.woke_b)
```

<a id="sym-279999"></a>

## iree::testing::TEST_F::__anond5d1aafa1202

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 414 · function

```
iree::testing::TEST_F::__anond5d1aafa1202(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 414–420

```
414 Захват лямбды — []
415 Вызывает IREE_TRACE_SCOPE()
416 Вызывает IREE_EXPECT_OK(status)
417 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
418 Записывает в user_data->woke_a значение true
419 Возвращает iree_ok_status()
```

<a id="sym-280000"></a>

## iree::testing::TEST_F::__anond5d1aafa1302

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 425 · function

```
iree::testing::TEST_F::__anond5d1aafa1302(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 425–431

```
425 Захват лямбды — []
426 Вызывает IREE_TRACE_SCOPE()
427 Вызывает IREE_EXPECT_OK(status)
428 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
429 Записывает в user_data->woke_b значение true
430 Возвращает iree_ok_status()
```

