# Записи 1888001–1889000

[По модулям](README.md) · [Предыдущий том](symbols-1888.md) · [Следующий том](symbols-1890.md)

<a id="sym-1888001"></a>

## google_protobuf_FeatureSet_has_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5954 · function

```
UPB_INLINE bool google_protobuf_FeatureSet_has_json_format(const google_protobuf_FeatureSet * msg)
```

AST · строки 5954–5957

```
5955 Объявляет — const upb_MiniTableField field = {6, 32, 69, 5, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5956 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888002"></a>

## google_protobuf_FeatureSet_clear_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5958 · function

```
UPB_INLINE void google_protobuf_FeatureSet_clear_enforce_naming_style(google_protobuf_FeatureSet * msg)
```

AST · строки 5958–5961

```
5959 Объявляет — const upb_MiniTableField field = {7, 36, 70, 6, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5960 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888003"></a>

## google_protobuf_FeatureSet_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5962 · function

```
UPB_INLINE int32_t google_protobuf_FeatureSet_enforce_naming_style(const google_protobuf_FeatureSet * msg)
```

AST · строки 5962–5969

```
5963 Объявляет — int32_t default_val = 0;
5964 Объявляет — int32_t ret;
5965 Объявляет — const upb_MiniTableField field = {7, 36, 70, 6, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5966 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5968 Возвращает ret
```

<a id="sym-1888004"></a>

## google_protobuf_FeatureSet_has_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5970 · function

```
UPB_INLINE bool google_protobuf_FeatureSet_has_enforce_naming_style(const google_protobuf_FeatureSet * msg)
```

AST · строки 5970–5973

```
5971 Объявляет — const upb_MiniTableField field = {7, 36, 70, 6, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5972 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888005"></a>

## google_protobuf_FeatureSet_set_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5975 · function

```
UPB_INLINE void google_protobuf_FeatureSet_set_field_presence(google_protobuf_FeatureSet * msg,int32_t value)
```

AST · строки 5975–5978

```
5976 Объявляет — const upb_MiniTableField field = {1, 12, 64, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5977 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888006"></a>

## google_protobuf_FeatureSet_set_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5979 · function

```
UPB_INLINE void google_protobuf_FeatureSet_set_enum_type(google_protobuf_FeatureSet * msg,int32_t value)
```

AST · строки 5979–5982

```
5980 Объявляет — const upb_MiniTableField field = {2, 16, 65, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5981 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888007"></a>

## google_protobuf_FeatureSet_set_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5983 · function

```
UPB_INLINE void google_protobuf_FeatureSet_set_repeated_field_encoding(google_protobuf_FeatureSet * msg,int32_t value)
```

AST · строки 5983–5986

```
5984 Объявляет — const upb_MiniTableField field = {3, 20, 66, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5985 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888008"></a>

## google_protobuf_FeatureSet_set_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5987 · function

```
UPB_INLINE void google_protobuf_FeatureSet_set_utf8_validation(google_protobuf_FeatureSet * msg,int32_t value)
```

AST · строки 5987–5990

```
5988 Объявляет — const upb_MiniTableField field = {4, 24, 67, 3, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5989 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888009"></a>

## google_protobuf_FeatureSet_set_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5991 · function

```
UPB_INLINE void google_protobuf_FeatureSet_set_message_encoding(google_protobuf_FeatureSet * msg,int32_t value)
```

AST · строки 5991–5994

```
5992 Объявляет — const upb_MiniTableField field = {5, 28, 68, 4, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5993 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888010"></a>

## google_protobuf_FeatureSet_set_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5995 · function

```
UPB_INLINE void google_protobuf_FeatureSet_set_json_format(google_protobuf_FeatureSet * msg,int32_t value)
```

AST · строки 5995–5998

```
5996 Объявляет — const upb_MiniTableField field = {6, 32, 69, 5, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5997 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888011"></a>

## google_protobuf_FeatureSet_set_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5999 · function

```
UPB_INLINE void google_protobuf_FeatureSet_set_enforce_naming_style(google_protobuf_FeatureSet * msg,int32_t value)
```

AST · строки 5999–6002

```
6000 Объявляет — const upb_MiniTableField field = {7, 36, 70, 6, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6001 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888012"></a>

## google_protobuf_FeatureSetDefaults_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6006 · function

```
UPB_INLINE google_protobuf_FeatureSetDefaults * google_protobuf_FeatureSetDefaults_new(upb_Arena * arena)
```

Границы Ctags · строки 6006–6008

```
6007 Возвращает (google_protobuf_FeatureSetDefaults*)_upb_Message_New(&google__protobuf__FeatureSetDefaults_msg_init, arena)
```

<a id="sym-1888013"></a>

## google_protobuf_FeatureSetDefaults_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6009 · function

```
UPB_INLINE google_protobuf_FeatureSetDefaults * google_protobuf_FeatureSetDefaults_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 6009–6017

```
6010 Объявляет — google_protobuf_FeatureSetDefaults* ret = google_protobuf_FeatureSetDefaults_new(arena);
6011 Если (!ret)
6011   Возвращает NULL
6012 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FeatureSetDefaults_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
6014   Возвращает NULL
6016 Возвращает ret
```

<a id="sym-1888014"></a>

## google_protobuf_FeatureSetDefaults_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6018 · function

```
UPB_INLINE google_protobuf_FeatureSetDefaults * google_protobuf_FeatureSetDefaults_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 6018–6028

```
6021 Объявляет — google_protobuf_FeatureSetDefaults* ret = google_protobuf_FeatureSetDefaults_new(arena);
6022 Если (!ret)
6022   Возвращает NULL
6023 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FeatureSetDefaults_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
6025   Возвращает NULL
6027 Возвращает ret
```

<a id="sym-1888015"></a>

## google_protobuf_FeatureSetDefaults_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6029 · function

```
UPB_INLINE char * google_protobuf_FeatureSetDefaults_serialize(const google_protobuf_FeatureSetDefaults * msg,upb_Arena * arena,size_t * len)
```

AST · строки 6029–6033

```
6030 Объявляет — char* ptr;
6031 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FeatureSetDefaults_msg_init, 0, arena, &ptr, len)
6032 Возвращает ptr
```

<a id="sym-1888016"></a>

## google_protobuf_FeatureSetDefaults_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6034 · function

```
UPB_INLINE char * google_protobuf_FeatureSetDefaults_serialize_ex(const google_protobuf_FeatureSetDefaults * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 6034–6039

```
6036 Объявляет — char* ptr;
6037 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FeatureSetDefaults_msg_init, options, arena, &ptr, len)
6038 Возвращает ptr
```

<a id="sym-1888017"></a>

## google_protobuf_FeatureSetDefaults_clear_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6040 · function

```
UPB_INLINE void google_protobuf_FeatureSetDefaults_clear_defaults(google_protobuf_FeatureSetDefaults * msg)
```

AST · строки 6040–6043

```
6041 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 24), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6042 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888018"></a>

## google_protobuf_FeatureSetDefaults_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6044 · function

```
UPB_INLINE const google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * const * google_protobuf_FeatureSetDefaults_defaults(const google_protobuf_FeatureSetDefaults * msg,size_t * size)
```

Границы Ctags · строки 6044–6055

```
6045 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 24), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6046 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSetDefaults__FeatureSetEditionDefault_msg_init)
6047 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6048 Если (arr)
6049   Если (size)
6049     Записывает в *size значение arr->UPB_PRIVATE(size)
6050   Возвращает (const google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault* const*)upb_Array_DataPtr(arr)
6051 Иначе
6052   Если (size)
6052     Записывает в *size значение 0
6053   Возвращает NULL
```

<a id="sym-1888019"></a>

## _google_protobuf_FeatureSetDefaults_defaults_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6056 · function

```
UPB_INLINE const upb_Array * _google_protobuf_FeatureSetDefaults_defaults_upb_array(const google_protobuf_FeatureSetDefaults * msg,size_t * size)
```

AST · строки 6056–6064

```
6057 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 24), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6058 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSetDefaults__FeatureSetEditionDefault_msg_init)
6059 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6060 Если (size)
6061   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6063 Возвращает arr
```

<a id="sym-1888020"></a>

## _google_protobuf_FeatureSetDefaults_defaults_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6065 · function

```
UPB_INLINE upb_Array * _google_protobuf_FeatureSetDefaults_defaults_mutable_upb_array(google_protobuf_FeatureSetDefaults * msg,size_t * size,upb_Arena * arena)
```

AST · строки 6065–6074

```
6066 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 24), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6067 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSetDefaults__FeatureSetEditionDefault_msg_init)
6068 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
6070 Если (size)
6071   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6073 Возвращает arr
```

<a id="sym-1888021"></a>

## google_protobuf_FeatureSetDefaults_clear_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6075 · function

```
UPB_INLINE void google_protobuf_FeatureSetDefaults_clear_minimum_edition(google_protobuf_FeatureSetDefaults * msg)
```

AST · строки 6075–6078

```
6076 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(16, 12), 64, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6077 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888022"></a>

## google_protobuf_FeatureSetDefaults_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6079 · function

```
UPB_INLINE int32_t google_protobuf_FeatureSetDefaults_minimum_edition(const google_protobuf_FeatureSetDefaults * msg)
```

AST · строки 6079–6086

```
6080 Объявляет — int32_t default_val = 0;
6081 Объявляет — int32_t ret;
6082 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(16, 12), 64, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6083 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
6085 Возвращает ret
```

<a id="sym-1888023"></a>

## google_protobuf_FeatureSetDefaults_has_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6087 · function

```
UPB_INLINE bool google_protobuf_FeatureSetDefaults_has_minimum_edition(const google_protobuf_FeatureSetDefaults * msg)
```

AST · строки 6087–6090

```
6088 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(16, 12), 64, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6089 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888024"></a>

## google_protobuf_FeatureSetDefaults_clear_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6091 · function

```
UPB_INLINE void google_protobuf_FeatureSetDefaults_clear_maximum_edition(google_protobuf_FeatureSetDefaults * msg)
```

AST · строки 6091–6094

```
6092 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(20, 16), 65, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6093 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888025"></a>

## google_protobuf_FeatureSetDefaults_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6095 · function

```
UPB_INLINE int32_t google_protobuf_FeatureSetDefaults_maximum_edition(const google_protobuf_FeatureSetDefaults * msg)
```

AST · строки 6095–6102

```
6096 Объявляет — int32_t default_val = 0;
6097 Объявляет — int32_t ret;
6098 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(20, 16), 65, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6099 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
6101 Возвращает ret
```

<a id="sym-1888026"></a>

## google_protobuf_FeatureSetDefaults_has_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6103 · function

```
UPB_INLINE bool google_protobuf_FeatureSetDefaults_has_maximum_edition(const google_protobuf_FeatureSetDefaults * msg)
```

AST · строки 6103–6106

```
6104 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(20, 16), 65, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6105 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888027"></a>

## google_protobuf_FeatureSetDefaults_mutable_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6108 · function

```
UPB_INLINE google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault ** google_protobuf_FeatureSetDefaults_mutable_defaults(google_protobuf_FeatureSetDefaults * msg,size_t * size)
```

Границы Ctags · строки 6108–6119

```
6109 Объявляет — upb_MiniTableField field = {1, UPB_SIZE(12, 24), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6110 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSetDefaults__FeatureSetEditionDefault_msg_init)
6111 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
6112 Если (arr)
6113   Если (size)
6113     Записывает в *size значение arr->UPB_PRIVATE(size)
6114   Возвращает (google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault**)upb_Array_MutableDataPtr(arr)
6115 Иначе
6116   Если (size)
6116     Записывает в *size значение 0
6117   Возвращает NULL
```

<a id="sym-1888028"></a>

## google_protobuf_FeatureSetDefaults_resize_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6120 · function

```
UPB_INLINE google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault ** google_protobuf_FeatureSetDefaults_resize_defaults(google_protobuf_FeatureSetDefaults * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 6120–6124

```
6121 Объявляет — upb_MiniTableField field = {1, UPB_SIZE(12, 24), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6122 Возвращает (google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1888029"></a>

## google_protobuf_FeatureSetDefaults_add_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6125 · function

```
UPB_INLINE struct google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * google_protobuf_FeatureSetDefaults_add_defaults(google_protobuf_FeatureSetDefaults * msg,upb_Arena * arena)
```

AST · строки 6125–6139

```
6126 Объявляет — upb_MiniTableField field = {1, UPB_SIZE(12, 24), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6127 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSetDefaults__FeatureSetEditionDefault_msg_init)
6128 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
6130 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
6132   Возвращает NULL
6134 Объявляет — struct google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault* sub = (struct google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault*)_upb_Message_New(&google__protobuf__FeatureSetDefaults__FeatureSetEditionDefault_msg_init, arena);
6135 Если (!arr || !sub)
6135   Возвращает NULL
6136 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
6138 Возвращает sub
```

<a id="sym-1888030"></a>

## google_protobuf_FeatureSetDefaults_set_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6140 · function

```
UPB_INLINE void google_protobuf_FeatureSetDefaults_set_minimum_edition(google_protobuf_FeatureSetDefaults * msg,int32_t value)
```

AST · строки 6140–6143

```
6141 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(16, 12), 64, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6142 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888031"></a>

## google_protobuf_FeatureSetDefaults_set_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6144 · function

```
UPB_INLINE void google_protobuf_FeatureSetDefaults_set_maximum_edition(google_protobuf_FeatureSetDefaults * msg,int32_t value)
```

AST · строки 6144–6147

```
6145 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(20, 16), 65, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6146 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888032"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6151 · function

```
UPB_INLINE google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_new(upb_Arena * arena)
```

Границы Ctags · строки 6151–6153

```
6152 Возвращает (google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault*)_upb_Message_New(&google__protobuf__FeatureSetDefaults__FeatureSetEditionDefault_msg_init, arena)
```

<a id="sym-1888033"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6154 · function

```
UPB_INLINE google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 6154–6162

```
6155 Объявляет — google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault* ret = google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_new(arena);
6156 Если (!ret)
6156   Возвращает NULL
6157 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FeatureSetDefaults__FeatureSetEditionDefault_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
6159   Возвращает NULL
6161 Возвращает ret
```

<a id="sym-1888034"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6163 · function

```
UPB_INLINE google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 6163–6173

```
6166 Объявляет — google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault* ret = google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_new(arena);
6167 Если (!ret)
6167   Возвращает NULL
6168 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FeatureSetDefaults__FeatureSetEditionDefault_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
6170   Возвращает NULL
6172 Возвращает ret
```

<a id="sym-1888035"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6174 · function

```
UPB_INLINE char * google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_serialize(const google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg,upb_Arena * arena,size_t * len)
```

AST · строки 6174–6178

```
6175 Объявляет — char* ptr;
6176 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FeatureSetDefaults__FeatureSetEditionDefault_msg_init, 0, arena, &ptr, len)
6177 Возвращает ptr
```

<a id="sym-1888036"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6179 · function

```
UPB_INLINE char * google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_serialize_ex(const google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 6179–6184

```
6181 Объявляет — char* ptr;
6182 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FeatureSetDefaults__FeatureSetEditionDefault_msg_init, options, arena, &ptr, len)
6183 Возвращает ptr
```

<a id="sym-1888037"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_clear_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6185 · function

```
UPB_INLINE void google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_clear_edition(google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg)
```

AST · строки 6185–6188

```
6186 Объявляет — const upb_MiniTableField field = {3, 12, 64, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6187 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888038"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6189 · function

```
UPB_INLINE int32_t google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_edition(const google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg)
```

AST · строки 6189–6196

```
6190 Объявляет — int32_t default_val = 0;
6191 Объявляет — int32_t ret;
6192 Объявляет — const upb_MiniTableField field = {3, 12, 64, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6193 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
6195 Возвращает ret
```

<a id="sym-1888039"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_has_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6197 · function

```
UPB_INLINE bool google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_has_edition(const google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg)
```

AST · строки 6197–6200

```
6198 Объявляет — const upb_MiniTableField field = {3, 12, 64, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6199 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888040"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_clear_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6201 · function

```
UPB_INLINE void google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_clear_overridable_features(google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg)
```

AST · строки 6201–6204

```
6202 Объявляет — const upb_MiniTableField field = {4, 16, 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6203 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888041"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6205 · function

```
UPB_INLINE const google_protobuf_FeatureSet * google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_overridable_features(const google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg)
```

Границы Ctags · строки 6205–6213

```
6206 Объявляет — const google_protobuf_FeatureSet* default_val = NULL;
6207 Объявляет — const google_protobuf_FeatureSet* ret;
6208 Объявляет — const upb_MiniTableField field = {4, 16, 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6209 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
6210 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
6212 Возвращает ret
```

<a id="sym-1888042"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_has_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6214 · function

```
UPB_INLINE bool google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_has_overridable_features(const google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg)
```

AST · строки 6214–6217

```
6215 Объявляет — const upb_MiniTableField field = {4, 16, 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6216 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888043"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_clear_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6218 · function

```
UPB_INLINE void google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_clear_fixed_features(google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg)
```

AST · строки 6218–6221

```
6219 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(20, 24), 66, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6220 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888044"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6222 · function

```
UPB_INLINE const google_protobuf_FeatureSet * google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_fixed_features(const google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg)
```

Границы Ctags · строки 6222–6230

```
6223 Объявляет — const google_protobuf_FeatureSet* default_val = NULL;
6224 Объявляет — const google_protobuf_FeatureSet* ret;
6225 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(20, 24), 66, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6226 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
6227 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
6229 Возвращает ret
```

<a id="sym-1888045"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_has_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6231 · function

```
UPB_INLINE bool google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_has_fixed_features(const google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg)
```

AST · строки 6231–6234

```
6232 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(20, 24), 66, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6233 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888046"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_set_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6236 · function

```
UPB_INLINE void google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_set_edition(google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg,int32_t value)
```

AST · строки 6236–6239

```
6237 Объявляет — const upb_MiniTableField field = {3, 12, 64, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6238 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888047"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_set_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6240 · function

```
UPB_INLINE void google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_set_overridable_features(google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg,google_protobuf_FeatureSet * value)
```

AST · строки 6240–6244

```
6241 Объявляет — const upb_MiniTableField field = {4, 16, 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6242 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
6243 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888048"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_mutable_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6245 · function

```
UPB_INLINE struct google_protobuf_FeatureSet * google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_mutable_overridable_features(google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg,upb_Arena * arena)
```

AST · строки 6245–6252

```
6246 Объявляет — struct google_protobuf_FeatureSet* sub = (struct google_protobuf_FeatureSet*)google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_overridable_features(msg);
6247 Если (sub == NULL)
6248   Записывает в sub значение (struct google_protobuf_FeatureSet*)_upb_Message_New(&google__protobuf__FeatureSet_msg_init, arena)
6249   Если (sub)
6249     Вызывает google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_set_overridable_features(msg, sub)
6251 Возвращает sub
```

<a id="sym-1888049"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_set_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6253 · function

```
UPB_INLINE void google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_set_fixed_features(google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg,google_protobuf_FeatureSet * value)
```

AST · строки 6253–6257

```
6254 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(20, 24), 66, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6255 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
6256 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888050"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_mutable_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6258 · function

```
UPB_INLINE struct google_protobuf_FeatureSet * google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_mutable_fixed_features(google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault * msg,upb_Arena * arena)
```

AST · строки 6258–6265

```
6259 Объявляет — struct google_protobuf_FeatureSet* sub = (struct google_protobuf_FeatureSet*)google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_fixed_features(msg);
6260 Если (sub == NULL)
6261   Записывает в sub значение (struct google_protobuf_FeatureSet*)_upb_Message_New(&google__protobuf__FeatureSet_msg_init, arena)
6262   Если (sub)
6262     Вызывает google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault_set_fixed_features(msg, sub)
6264 Возвращает sub
```

<a id="sym-1888051"></a>

## google_protobuf_SourceCodeInfo_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6269 · function

```
UPB_INLINE google_protobuf_SourceCodeInfo * google_protobuf_SourceCodeInfo_new(upb_Arena * arena)
```

Границы Ctags · строки 6269–6271

```
6270 Возвращает (google_protobuf_SourceCodeInfo*)_upb_Message_New(&google__protobuf__SourceCodeInfo_msg_init, arena)
```

<a id="sym-1888052"></a>

## google_protobuf_SourceCodeInfo_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6272 · function

```
UPB_INLINE google_protobuf_SourceCodeInfo * google_protobuf_SourceCodeInfo_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 6272–6280

```
6273 Объявляет — google_protobuf_SourceCodeInfo* ret = google_protobuf_SourceCodeInfo_new(arena);
6274 Если (!ret)
6274   Возвращает NULL
6275 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__SourceCodeInfo_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
6277   Возвращает NULL
6279 Возвращает ret
```

<a id="sym-1888053"></a>

## google_protobuf_SourceCodeInfo_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6281 · function

```
UPB_INLINE google_protobuf_SourceCodeInfo * google_protobuf_SourceCodeInfo_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 6281–6291

```
6284 Объявляет — google_protobuf_SourceCodeInfo* ret = google_protobuf_SourceCodeInfo_new(arena);
6285 Если (!ret)
6285   Возвращает NULL
6286 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__SourceCodeInfo_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
6288   Возвращает NULL
6290 Возвращает ret
```

<a id="sym-1888054"></a>

## google_protobuf_SourceCodeInfo_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6292 · function

```
UPB_INLINE char * google_protobuf_SourceCodeInfo_serialize(const google_protobuf_SourceCodeInfo * msg,upb_Arena * arena,size_t * len)
```

AST · строки 6292–6296

```
6293 Объявляет — char* ptr;
6294 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__SourceCodeInfo_msg_init, 0, arena, &ptr, len)
6295 Возвращает ptr
```

<a id="sym-1888055"></a>

## google_protobuf_SourceCodeInfo_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6297 · function

```
UPB_INLINE char * google_protobuf_SourceCodeInfo_serialize_ex(const google_protobuf_SourceCodeInfo * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 6297–6302

```
6299 Объявляет — char* ptr;
6300 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__SourceCodeInfo_msg_init, options, arena, &ptr, len)
6301 Возвращает ptr
```

<a id="sym-1888056"></a>

## google_protobuf_SourceCodeInfo_clear_location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6303 · function

```
UPB_INLINE void google_protobuf_SourceCodeInfo_clear_location(google_protobuf_SourceCodeInfo * msg)
```

AST · строки 6303–6306

```
6304 Объявляет — const upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6305 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888057"></a>

## google_protobuf_SourceCodeInfo_location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6307 · function

```
UPB_INLINE const google_protobuf_SourceCodeInfo_Location * const * google_protobuf_SourceCodeInfo_location(const google_protobuf_SourceCodeInfo * msg,size_t * size)
```

Границы Ctags · строки 6307–6318

```
6308 Объявляет — const upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6309 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__SourceCodeInfo__Location_msg_init)
6310 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6311 Если (arr)
6312   Если (size)
6312     Записывает в *size значение arr->UPB_PRIVATE(size)
6313   Возвращает (const google_protobuf_SourceCodeInfo_Location* const*)upb_Array_DataPtr(arr)
6314 Иначе
6315   Если (size)
6315     Записывает в *size значение 0
6316   Возвращает NULL
```

<a id="sym-1888058"></a>

## _google_protobuf_SourceCodeInfo_location_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6319 · function

```
UPB_INLINE const upb_Array * _google_protobuf_SourceCodeInfo_location_upb_array(const google_protobuf_SourceCodeInfo * msg,size_t * size)
```

AST · строки 6319–6327

```
6320 Объявляет — const upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6321 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__SourceCodeInfo__Location_msg_init)
6322 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6323 Если (size)
6324   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6326 Возвращает arr
```

<a id="sym-1888059"></a>

## _google_protobuf_SourceCodeInfo_location_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6328 · function

```
UPB_INLINE upb_Array * _google_protobuf_SourceCodeInfo_location_mutable_upb_array(google_protobuf_SourceCodeInfo * msg,size_t * size,upb_Arena * arena)
```

AST · строки 6328–6337

```
6329 Объявляет — const upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6330 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__SourceCodeInfo__Location_msg_init)
6331 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
6333 Если (size)
6334   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6336 Возвращает arr
```

<a id="sym-1888060"></a>

## google_protobuf_SourceCodeInfo_mutable_location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6339 · function

```
UPB_INLINE google_protobuf_SourceCodeInfo_Location ** google_protobuf_SourceCodeInfo_mutable_location(google_protobuf_SourceCodeInfo * msg,size_t * size)
```

Границы Ctags · строки 6339–6350

```
6340 Объявляет — upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6341 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__SourceCodeInfo__Location_msg_init)
6342 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
6343 Если (arr)
6344   Если (size)
6344     Записывает в *size значение arr->UPB_PRIVATE(size)
6345   Возвращает (google_protobuf_SourceCodeInfo_Location**)upb_Array_MutableDataPtr(arr)
6346 Иначе
6347   Если (size)
6347     Записывает в *size значение 0
6348   Возвращает NULL
```

<a id="sym-1888061"></a>

## google_protobuf_SourceCodeInfo_resize_location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6351 · function

```
UPB_INLINE google_protobuf_SourceCodeInfo_Location ** google_protobuf_SourceCodeInfo_resize_location(google_protobuf_SourceCodeInfo * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 6351–6355

```
6352 Объявляет — upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6353 Возвращает (google_protobuf_SourceCodeInfo_Location**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1888062"></a>

## google_protobuf_SourceCodeInfo_add_location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6356 · function

```
UPB_INLINE struct google_protobuf_SourceCodeInfo_Location * google_protobuf_SourceCodeInfo_add_location(google_protobuf_SourceCodeInfo * msg,upb_Arena * arena)
```

AST · строки 6356–6370

```
6357 Объявляет — upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6358 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__SourceCodeInfo__Location_msg_init)
6359 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
6361 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
6363   Возвращает NULL
6365 Объявляет — struct google_protobuf_SourceCodeInfo_Location* sub = (struct google_protobuf_SourceCodeInfo_Location*)_upb_Message_New(&google__protobuf__SourceCodeInfo__Location_msg_init, arena);
6366 Если (!arr || !sub)
6366   Возвращает NULL
6367 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
6369 Возвращает sub
```

<a id="sym-1888063"></a>

## google_protobuf_SourceCodeInfo_Location_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6374 · function

```
UPB_INLINE google_protobuf_SourceCodeInfo_Location * google_protobuf_SourceCodeInfo_Location_new(upb_Arena * arena)
```

Границы Ctags · строки 6374–6376

```
6375 Возвращает (google_protobuf_SourceCodeInfo_Location*)_upb_Message_New(&google__protobuf__SourceCodeInfo__Location_msg_init, arena)
```

<a id="sym-1888064"></a>

## google_protobuf_SourceCodeInfo_Location_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6377 · function

```
UPB_INLINE google_protobuf_SourceCodeInfo_Location * google_protobuf_SourceCodeInfo_Location_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 6377–6385

```
6378 Объявляет — google_protobuf_SourceCodeInfo_Location* ret = google_protobuf_SourceCodeInfo_Location_new(arena);
6379 Если (!ret)
6379   Возвращает NULL
6380 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__SourceCodeInfo__Location_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
6382   Возвращает NULL
6384 Возвращает ret
```

<a id="sym-1888065"></a>

## google_protobuf_SourceCodeInfo_Location_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6386 · function

```
UPB_INLINE google_protobuf_SourceCodeInfo_Location * google_protobuf_SourceCodeInfo_Location_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 6386–6396

```
6389 Объявляет — google_protobuf_SourceCodeInfo_Location* ret = google_protobuf_SourceCodeInfo_Location_new(arena);
6390 Если (!ret)
6390   Возвращает NULL
6391 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__SourceCodeInfo__Location_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
6393   Возвращает NULL
6395 Возвращает ret
```

<a id="sym-1888066"></a>

## google_protobuf_SourceCodeInfo_Location_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6397 · function

```
UPB_INLINE char * google_protobuf_SourceCodeInfo_Location_serialize(const google_protobuf_SourceCodeInfo_Location * msg,upb_Arena * arena,size_t * len)
```

AST · строки 6397–6401

```
6398 Объявляет — char* ptr;
6399 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__SourceCodeInfo__Location_msg_init, 0, arena, &ptr, len)
6400 Возвращает ptr
```

<a id="sym-1888067"></a>

## google_protobuf_SourceCodeInfo_Location_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6402 · function

```
UPB_INLINE char * google_protobuf_SourceCodeInfo_Location_serialize_ex(const google_protobuf_SourceCodeInfo_Location * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 6402–6407

```
6404 Объявляет — char* ptr;
6405 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__SourceCodeInfo__Location_msg_init, options, arena, &ptr, len)
6406 Возвращает ptr
```

<a id="sym-1888068"></a>

## google_protobuf_SourceCodeInfo_Location_clear_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6408 · function

```
UPB_INLINE void google_protobuf_SourceCodeInfo_Location_clear_path(google_protobuf_SourceCodeInfo_Location * msg)
```

AST · строки 6408–6411

```
6409 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 48), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6410 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888069"></a>

## google_protobuf_SourceCodeInfo_Location_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6412 · function

```
UPB_INLINE int32_t const * google_protobuf_SourceCodeInfo_Location_path(const google_protobuf_SourceCodeInfo_Location * msg,size_t * size)
```

AST · строки 6412–6422

```
6413 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 48), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6414 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6415 Если (arr)
6416   Если (size)
6416     Записывает в *size значение arr->UPB_PRIVATE(size)
6417   Возвращает (int32_t const*)upb_Array_DataPtr(arr)
6418 Иначе
6419   Если (size)
6419     Записывает в *size значение 0
6420   Возвращает NULL
```

<a id="sym-1888070"></a>

## _google_protobuf_SourceCodeInfo_Location_path_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6423 · function

```
UPB_INLINE const upb_Array * _google_protobuf_SourceCodeInfo_Location_path_upb_array(const google_protobuf_SourceCodeInfo_Location * msg,size_t * size)
```

AST · строки 6423–6430

```
6424 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 48), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6425 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6426 Если (size)
6427   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6429 Возвращает arr
```

<a id="sym-1888071"></a>

## _google_protobuf_SourceCodeInfo_Location_path_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6431 · function

```
UPB_INLINE upb_Array * _google_protobuf_SourceCodeInfo_Location_path_mutable_upb_array(google_protobuf_SourceCodeInfo_Location * msg,size_t * size,upb_Arena * arena)
```

AST · строки 6431–6439

```
6432 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 48), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6433 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
6435 Если (size)
6436   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6438 Возвращает arr
```

<a id="sym-1888072"></a>

## google_protobuf_SourceCodeInfo_Location_clear_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6440 · function

```
UPB_INLINE void google_protobuf_SourceCodeInfo_Location_clear_span(google_protobuf_SourceCodeInfo_Location * msg)
```

AST · строки 6440–6443

```
6441 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(16, 56), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6442 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888073"></a>

## google_protobuf_SourceCodeInfo_Location_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6444 · function

```
UPB_INLINE int32_t const * google_protobuf_SourceCodeInfo_Location_span(const google_protobuf_SourceCodeInfo_Location * msg,size_t * size)
```

AST · строки 6444–6454

```
6445 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(16, 56), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6446 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6447 Если (arr)
6448   Если (size)
6448     Записывает в *size значение arr->UPB_PRIVATE(size)
6449   Возвращает (int32_t const*)upb_Array_DataPtr(arr)
6450 Иначе
6451   Если (size)
6451     Записывает в *size значение 0
6452   Возвращает NULL
```

<a id="sym-1888074"></a>

## _google_protobuf_SourceCodeInfo_Location_span_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6455 · function

```
UPB_INLINE const upb_Array * _google_protobuf_SourceCodeInfo_Location_span_upb_array(const google_protobuf_SourceCodeInfo_Location * msg,size_t * size)
```

AST · строки 6455–6462

```
6456 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(16, 56), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6457 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6458 Если (size)
6459   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6461 Возвращает arr
```

<a id="sym-1888075"></a>

## _google_protobuf_SourceCodeInfo_Location_span_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6463 · function

```
UPB_INLINE upb_Array * _google_protobuf_SourceCodeInfo_Location_span_mutable_upb_array(google_protobuf_SourceCodeInfo_Location * msg,size_t * size,upb_Arena * arena)
```

AST · строки 6463–6471

```
6464 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(16, 56), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6465 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
6467 Если (size)
6468   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6470 Возвращает arr
```

<a id="sym-1888076"></a>

## google_protobuf_SourceCodeInfo_Location_clear_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6472 · function

```
UPB_INLINE void google_protobuf_SourceCodeInfo_Location_clear_leading_comments(google_protobuf_SourceCodeInfo_Location * msg)
```

AST · строки 6472–6475

```
6473 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(24, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
6474 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888077"></a>

## google_protobuf_SourceCodeInfo_Location_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6476 · function

```
UPB_INLINE upb_StringView google_protobuf_SourceCodeInfo_Location_leading_comments(const google_protobuf_SourceCodeInfo_Location * msg)
```

AST · строки 6476–6483

```
6477 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
6478 Объявляет — upb_StringView ret;
6479 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(24, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
6480 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
6482 Возвращает ret
```

<a id="sym-1888078"></a>

## google_protobuf_SourceCodeInfo_Location_has_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6484 · function

```
UPB_INLINE bool google_protobuf_SourceCodeInfo_Location_has_leading_comments(const google_protobuf_SourceCodeInfo_Location * msg)
```

AST · строки 6484–6487

```
6485 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(24, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
6486 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888079"></a>

## google_protobuf_SourceCodeInfo_Location_clear_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6488 · function

```
UPB_INLINE void google_protobuf_SourceCodeInfo_Location_clear_trailing_comments(google_protobuf_SourceCodeInfo_Location * msg)
```

AST · строки 6488–6491

```
6489 Объявляет — const upb_MiniTableField field = {4, 32, 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
6490 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888080"></a>

## google_protobuf_SourceCodeInfo_Location_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6492 · function

```
UPB_INLINE upb_StringView google_protobuf_SourceCodeInfo_Location_trailing_comments(const google_protobuf_SourceCodeInfo_Location * msg)
```

AST · строки 6492–6499

```
6493 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
6494 Объявляет — upb_StringView ret;
6495 Объявляет — const upb_MiniTableField field = {4, 32, 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
6496 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
6498 Возвращает ret
```

<a id="sym-1888081"></a>

## google_protobuf_SourceCodeInfo_Location_has_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6500 · function

```
UPB_INLINE bool google_protobuf_SourceCodeInfo_Location_has_trailing_comments(const google_protobuf_SourceCodeInfo_Location * msg)
```

AST · строки 6500–6503

```
6501 Объявляет — const upb_MiniTableField field = {4, 32, 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
6502 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888082"></a>

## google_protobuf_SourceCodeInfo_Location_clear_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6504 · function

```
UPB_INLINE void google_protobuf_SourceCodeInfo_Location_clear_leading_detached_comments(google_protobuf_SourceCodeInfo_Location * msg)
```

AST · строки 6504–6507

```
6505 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(20, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6506 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888083"></a>

## google_protobuf_SourceCodeInfo_Location_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6508 · function

```
UPB_INLINE upb_StringView const * google_protobuf_SourceCodeInfo_Location_leading_detached_comments(const google_protobuf_SourceCodeInfo_Location * msg,size_t * size)
```

AST · строки 6508–6518

```
6509 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(20, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6510 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6511 Если (arr)
6512   Если (size)
6512     Записывает в *size значение arr->UPB_PRIVATE(size)
6513   Возвращает (upb_StringView const*)upb_Array_DataPtr(arr)
6514 Иначе
6515   Если (size)
6515     Записывает в *size значение 0
6516   Возвращает NULL
```

<a id="sym-1888084"></a>

## _google_protobuf_SourceCodeInfo_Location_leading_detached_comments_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6519 · function

```
UPB_INLINE const upb_Array * _google_protobuf_SourceCodeInfo_Location_leading_detached_comments_upb_array(const google_protobuf_SourceCodeInfo_Location * msg,size_t * size)
```

AST · строки 6519–6526

```
6520 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(20, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6521 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6522 Если (size)
6523   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6525 Возвращает arr
```

<a id="sym-1888085"></a>

## _google_protobuf_SourceCodeInfo_Location_leading_detached_comments_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6527 · function

```
UPB_INLINE upb_Array * _google_protobuf_SourceCodeInfo_Location_leading_detached_comments_mutable_upb_array(google_protobuf_SourceCodeInfo_Location * msg,size_t * size,upb_Arena * arena)
```

AST · строки 6527–6535

```
6528 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(20, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6529 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
6531 Если (size)
6532   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6534 Возвращает arr
```

<a id="sym-1888086"></a>

## google_protobuf_SourceCodeInfo_Location_mutable_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6537 · function

```
UPB_INLINE int32_t * google_protobuf_SourceCodeInfo_Location_mutable_path(google_protobuf_SourceCodeInfo_Location * msg,size_t * size)
```

AST · строки 6537–6547

```
6538 Объявляет — upb_MiniTableField field = {1, UPB_SIZE(12, 48), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6539 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
6540 Если (arr)
6541   Если (size)
6541     Записывает в *size значение arr->UPB_PRIVATE(size)
6542   Возвращает (int32_t*)upb_Array_MutableDataPtr(arr)
6543 Иначе
6544   Если (size)
6544     Записывает в *size значение 0
6545   Возвращает NULL
```

<a id="sym-1888087"></a>

## google_protobuf_SourceCodeInfo_Location_resize_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6548 · function

```
UPB_INLINE int32_t * google_protobuf_SourceCodeInfo_Location_resize_path(google_protobuf_SourceCodeInfo_Location * msg,size_t size,upb_Arena * arena)
```

AST · строки 6548–6552

```
6549 Объявляет — upb_MiniTableField field = {1, UPB_SIZE(12, 48), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6550 Возвращает (int32_t*)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1888088"></a>

## google_protobuf_SourceCodeInfo_Location_add_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6553 · function

```
UPB_INLINE bool google_protobuf_SourceCodeInfo_Location_add_path(google_protobuf_SourceCodeInfo_Location * msg,int32_t val,upb_Arena * arena)
```

AST · строки 6553–6564

```
6554 Объявляет — upb_MiniTableField field = {1, UPB_SIZE(12, 48), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6555 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
6557 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
6559   Возвращает false
6561 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &val, sizeof(val))
6563 Возвращает true
```

<a id="sym-1888089"></a>

## google_protobuf_SourceCodeInfo_Location_mutable_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6565 · function

```
UPB_INLINE int32_t * google_protobuf_SourceCodeInfo_Location_mutable_span(google_protobuf_SourceCodeInfo_Location * msg,size_t * size)
```

AST · строки 6565–6575

```
6566 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(16, 56), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6567 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
6568 Если (arr)
6569   Если (size)
6569     Записывает в *size значение arr->UPB_PRIVATE(size)
6570   Возвращает (int32_t*)upb_Array_MutableDataPtr(arr)
6571 Иначе
6572   Если (size)
6572     Записывает в *size значение 0
6573   Возвращает NULL
```

<a id="sym-1888090"></a>

## google_protobuf_SourceCodeInfo_Location_resize_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6576 · function

```
UPB_INLINE int32_t * google_protobuf_SourceCodeInfo_Location_resize_span(google_protobuf_SourceCodeInfo_Location * msg,size_t size,upb_Arena * arena)
```

AST · строки 6576–6580

```
6577 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(16, 56), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6578 Возвращает (int32_t*)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1888091"></a>

## google_protobuf_SourceCodeInfo_Location_add_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6581 · function

```
UPB_INLINE bool google_protobuf_SourceCodeInfo_Location_add_span(google_protobuf_SourceCodeInfo_Location * msg,int32_t val,upb_Arena * arena)
```

AST · строки 6581–6592

```
6582 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(16, 56), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6583 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
6585 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
6587   Возвращает false
6589 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &val, sizeof(val))
6591 Возвращает true
```

<a id="sym-1888092"></a>

## google_protobuf_SourceCodeInfo_Location_set_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6593 · function

```
UPB_INLINE void google_protobuf_SourceCodeInfo_Location_set_leading_comments(google_protobuf_SourceCodeInfo_Location * msg,upb_StringView value)
```

AST · строки 6593–6596

```
6594 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(24, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
6595 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888093"></a>

## google_protobuf_SourceCodeInfo_Location_set_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6597 · function

```
UPB_INLINE void google_protobuf_SourceCodeInfo_Location_set_trailing_comments(google_protobuf_SourceCodeInfo_Location * msg,upb_StringView value)
```

AST · строки 6597–6600

```
6598 Объявляет — const upb_MiniTableField field = {4, 32, 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
6599 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888094"></a>

## google_protobuf_SourceCodeInfo_Location_mutable_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6601 · function

```
UPB_INLINE upb_StringView * google_protobuf_SourceCodeInfo_Location_mutable_leading_detached_comments(google_protobuf_SourceCodeInfo_Location * msg,size_t * size)
```

Границы Ctags · строки 6601–6611

```
6602 Объявляет — upb_MiniTableField field = {6, UPB_SIZE(20, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6603 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
6604 Если (arr)
6605   Если (size)
6605     Записывает в *size значение arr->UPB_PRIVATE(size)
6606   Возвращает (upb_StringView*)upb_Array_MutableDataPtr(arr)
6607 Иначе
6608   Если (size)
6608     Записывает в *size значение 0
6609   Возвращает NULL
```

<a id="sym-1888095"></a>

## google_protobuf_SourceCodeInfo_Location_resize_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6612 · function

```
UPB_INLINE upb_StringView * google_protobuf_SourceCodeInfo_Location_resize_leading_detached_comments(google_protobuf_SourceCodeInfo_Location * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 6612–6616

```
6613 Объявляет — upb_MiniTableField field = {6, UPB_SIZE(20, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6614 Возвращает (upb_StringView*)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1888096"></a>

## google_protobuf_SourceCodeInfo_Location_add_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6617 · function

```
UPB_INLINE bool google_protobuf_SourceCodeInfo_Location_add_leading_detached_comments(google_protobuf_SourceCodeInfo_Location * msg,upb_StringView val,upb_Arena * arena)
```

AST · строки 6617–6628

```
6618 Объявляет — upb_MiniTableField field = {6, UPB_SIZE(20, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6619 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
6621 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
6623   Возвращает false
6625 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &val, sizeof(val))
6627 Возвращает true
```

<a id="sym-1888097"></a>

## google_protobuf_GeneratedCodeInfo_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6632 · function

```
UPB_INLINE google_protobuf_GeneratedCodeInfo * google_protobuf_GeneratedCodeInfo_new(upb_Arena * arena)
```

Границы Ctags · строки 6632–6634

```
6633 Возвращает (google_protobuf_GeneratedCodeInfo*)_upb_Message_New(&google__protobuf__GeneratedCodeInfo_msg_init, arena)
```

<a id="sym-1888098"></a>

## google_protobuf_GeneratedCodeInfo_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6635 · function

```
UPB_INLINE google_protobuf_GeneratedCodeInfo * google_protobuf_GeneratedCodeInfo_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 6635–6643

```
6636 Объявляет — google_protobuf_GeneratedCodeInfo* ret = google_protobuf_GeneratedCodeInfo_new(arena);
6637 Если (!ret)
6637   Возвращает NULL
6638 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__GeneratedCodeInfo_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
6640   Возвращает NULL
6642 Возвращает ret
```

<a id="sym-1888099"></a>

## google_protobuf_GeneratedCodeInfo_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6644 · function

```
UPB_INLINE google_protobuf_GeneratedCodeInfo * google_protobuf_GeneratedCodeInfo_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 6644–6654

```
6647 Объявляет — google_protobuf_GeneratedCodeInfo* ret = google_protobuf_GeneratedCodeInfo_new(arena);
6648 Если (!ret)
6648   Возвращает NULL
6649 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__GeneratedCodeInfo_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
6651   Возвращает NULL
6653 Возвращает ret
```

<a id="sym-1888100"></a>

## google_protobuf_GeneratedCodeInfo_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6655 · function

```
UPB_INLINE char * google_protobuf_GeneratedCodeInfo_serialize(const google_protobuf_GeneratedCodeInfo * msg,upb_Arena * arena,size_t * len)
```

AST · строки 6655–6659

```
6656 Объявляет — char* ptr;
6657 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__GeneratedCodeInfo_msg_init, 0, arena, &ptr, len)
6658 Возвращает ptr
```

<a id="sym-1888101"></a>

## google_protobuf_GeneratedCodeInfo_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6660 · function

```
UPB_INLINE char * google_protobuf_GeneratedCodeInfo_serialize_ex(const google_protobuf_GeneratedCodeInfo * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 6660–6665

```
6662 Объявляет — char* ptr;
6663 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__GeneratedCodeInfo_msg_init, options, arena, &ptr, len)
6664 Возвращает ptr
```

<a id="sym-1888102"></a>

## google_protobuf_GeneratedCodeInfo_clear_annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6666 · function

```
UPB_INLINE void google_protobuf_GeneratedCodeInfo_clear_annotation(google_protobuf_GeneratedCodeInfo * msg)
```

AST · строки 6666–6669

```
6667 Объявляет — const upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6668 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888103"></a>

## google_protobuf_GeneratedCodeInfo_annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6670 · function

```
UPB_INLINE const google_protobuf_GeneratedCodeInfo_Annotation * const * google_protobuf_GeneratedCodeInfo_annotation(const google_protobuf_GeneratedCodeInfo * msg,size_t * size)
```

Границы Ctags · строки 6670–6681

```
6671 Объявляет — const upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6672 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__GeneratedCodeInfo__Annotation_msg_init)
6673 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6674 Если (arr)
6675   Если (size)
6675     Записывает в *size значение arr->UPB_PRIVATE(size)
6676   Возвращает (const google_protobuf_GeneratedCodeInfo_Annotation* const*)upb_Array_DataPtr(arr)
6677 Иначе
6678   Если (size)
6678     Записывает в *size значение 0
6679   Возвращает NULL
```

<a id="sym-1888104"></a>

## _google_protobuf_GeneratedCodeInfo_annotation_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6682 · function

```
UPB_INLINE const upb_Array * _google_protobuf_GeneratedCodeInfo_annotation_upb_array(const google_protobuf_GeneratedCodeInfo * msg,size_t * size)
```

AST · строки 6682–6690

```
6683 Объявляет — const upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6684 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__GeneratedCodeInfo__Annotation_msg_init)
6685 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6686 Если (size)
6687   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6689 Возвращает arr
```

<a id="sym-1888105"></a>

## _google_protobuf_GeneratedCodeInfo_annotation_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6691 · function

```
UPB_INLINE upb_Array * _google_protobuf_GeneratedCodeInfo_annotation_mutable_upb_array(google_protobuf_GeneratedCodeInfo * msg,size_t * size,upb_Arena * arena)
```

AST · строки 6691–6700

```
6692 Объявляет — const upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6693 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__GeneratedCodeInfo__Annotation_msg_init)
6694 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
6696 Если (size)
6697   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6699 Возвращает arr
```

<a id="sym-1888106"></a>

## google_protobuf_GeneratedCodeInfo_mutable_annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6702 · function

```
UPB_INLINE google_protobuf_GeneratedCodeInfo_Annotation ** google_protobuf_GeneratedCodeInfo_mutable_annotation(google_protobuf_GeneratedCodeInfo * msg,size_t * size)
```

Границы Ctags · строки 6702–6713

```
6703 Объявляет — upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6704 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__GeneratedCodeInfo__Annotation_msg_init)
6705 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
6706 Если (arr)
6707   Если (size)
6707     Записывает в *size значение arr->UPB_PRIVATE(size)
6708   Возвращает (google_protobuf_GeneratedCodeInfo_Annotation**)upb_Array_MutableDataPtr(arr)
6709 Иначе
6710   Если (size)
6710     Записывает в *size значение 0
6711   Возвращает NULL
```

<a id="sym-1888107"></a>

## google_protobuf_GeneratedCodeInfo_resize_annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6714 · function

```
UPB_INLINE google_protobuf_GeneratedCodeInfo_Annotation ** google_protobuf_GeneratedCodeInfo_resize_annotation(google_protobuf_GeneratedCodeInfo * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 6714–6718

```
6715 Объявляет — upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6716 Возвращает (google_protobuf_GeneratedCodeInfo_Annotation**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1888108"></a>

## google_protobuf_GeneratedCodeInfo_add_annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6719 · function

```
UPB_INLINE struct google_protobuf_GeneratedCodeInfo_Annotation * google_protobuf_GeneratedCodeInfo_add_annotation(google_protobuf_GeneratedCodeInfo * msg,upb_Arena * arena)
```

AST · строки 6719–6733

```
6720 Объявляет — upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6721 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__GeneratedCodeInfo__Annotation_msg_init)
6722 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
6724 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
6726   Возвращает NULL
6728 Объявляет — struct google_protobuf_GeneratedCodeInfo_Annotation* sub = (struct google_protobuf_GeneratedCodeInfo_Annotation*)_upb_Message_New(&google__protobuf__GeneratedCodeInfo__Annotation_msg_init, arena);
6729 Если (!arr || !sub)
6729   Возвращает NULL
6730 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
6732 Возвращает sub
```

<a id="sym-1888109"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6737 · function

```
UPB_INLINE google_protobuf_GeneratedCodeInfo_Annotation * google_protobuf_GeneratedCodeInfo_Annotation_new(upb_Arena * arena)
```

Границы Ctags · строки 6737–6739

```
6738 Возвращает (google_protobuf_GeneratedCodeInfo_Annotation*)_upb_Message_New(&google__protobuf__GeneratedCodeInfo__Annotation_msg_init, arena)
```

<a id="sym-1888110"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6740 · function

```
UPB_INLINE google_protobuf_GeneratedCodeInfo_Annotation * google_protobuf_GeneratedCodeInfo_Annotation_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 6740–6748

```
6741 Объявляет — google_protobuf_GeneratedCodeInfo_Annotation* ret = google_protobuf_GeneratedCodeInfo_Annotation_new(arena);
6742 Если (!ret)
6742   Возвращает NULL
6743 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__GeneratedCodeInfo__Annotation_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
6745   Возвращает NULL
6747 Возвращает ret
```

<a id="sym-1888111"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6749 · function

```
UPB_INLINE google_protobuf_GeneratedCodeInfo_Annotation * google_protobuf_GeneratedCodeInfo_Annotation_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 6749–6759

```
6752 Объявляет — google_protobuf_GeneratedCodeInfo_Annotation* ret = google_protobuf_GeneratedCodeInfo_Annotation_new(arena);
6753 Если (!ret)
6753   Возвращает NULL
6754 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__GeneratedCodeInfo__Annotation_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
6756   Возвращает NULL
6758 Возвращает ret
```

<a id="sym-1888112"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6760 · function

```
UPB_INLINE char * google_protobuf_GeneratedCodeInfo_Annotation_serialize(const google_protobuf_GeneratedCodeInfo_Annotation * msg,upb_Arena * arena,size_t * len)
```

AST · строки 6760–6764

```
6761 Объявляет — char* ptr;
6762 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__GeneratedCodeInfo__Annotation_msg_init, 0, arena, &ptr, len)
6763 Возвращает ptr
```

<a id="sym-1888113"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6765 · function

```
UPB_INLINE char * google_protobuf_GeneratedCodeInfo_Annotation_serialize_ex(const google_protobuf_GeneratedCodeInfo_Annotation * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 6765–6770

```
6767 Объявляет — char* ptr;
6768 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__GeneratedCodeInfo__Annotation_msg_init, options, arena, &ptr, len)
6769 Возвращает ptr
```

<a id="sym-1888114"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_clear_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6771 · function

```
UPB_INLINE void google_protobuf_GeneratedCodeInfo_Annotation_clear_path(google_protobuf_GeneratedCodeInfo_Annotation * msg)
```

AST · строки 6771–6774

```
6772 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 40), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6773 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888115"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6775 · function

```
UPB_INLINE int32_t const * google_protobuf_GeneratedCodeInfo_Annotation_path(const google_protobuf_GeneratedCodeInfo_Annotation * msg,size_t * size)
```

AST · строки 6775–6785

```
6776 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 40), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6777 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6778 Если (arr)
6779   Если (size)
6779     Записывает в *size значение arr->UPB_PRIVATE(size)
6780   Возвращает (int32_t const*)upb_Array_DataPtr(arr)
6781 Иначе
6782   Если (size)
6782     Записывает в *size значение 0
6783   Возвращает NULL
```

<a id="sym-1888116"></a>

## _google_protobuf_GeneratedCodeInfo_Annotation_path_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6786 · function

```
UPB_INLINE const upb_Array * _google_protobuf_GeneratedCodeInfo_Annotation_path_upb_array(const google_protobuf_GeneratedCodeInfo_Annotation * msg,size_t * size)
```

AST · строки 6786–6793

```
6787 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 40), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6788 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
6789 Если (size)
6790   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6792 Возвращает arr
```

<a id="sym-1888117"></a>

## _google_protobuf_GeneratedCodeInfo_Annotation_path_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6794 · function

```
UPB_INLINE upb_Array * _google_protobuf_GeneratedCodeInfo_Annotation_path_mutable_upb_array(google_protobuf_GeneratedCodeInfo_Annotation * msg,size_t * size,upb_Arena * arena)
```

AST · строки 6794–6802

```
6795 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 40), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6796 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
6798 Если (size)
6799   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
6801 Возвращает arr
```

<a id="sym-1888118"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_clear_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6803 · function

```
UPB_INLINE void google_protobuf_GeneratedCodeInfo_Annotation_clear_source_file(google_protobuf_GeneratedCodeInfo_Annotation * msg)
```

AST · строки 6803–6806

```
6804 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(28, 24), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
6805 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888119"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6807 · function

```
UPB_INLINE upb_StringView google_protobuf_GeneratedCodeInfo_Annotation_source_file(const google_protobuf_GeneratedCodeInfo_Annotation * msg)
```

AST · строки 6807–6814

```
6808 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
6809 Объявляет — upb_StringView ret;
6810 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(28, 24), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
6811 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
6813 Возвращает ret
```

<a id="sym-1888120"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_has_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6815 · function

```
UPB_INLINE bool google_protobuf_GeneratedCodeInfo_Annotation_has_source_file(const google_protobuf_GeneratedCodeInfo_Annotation * msg)
```

AST · строки 6815–6818

```
6816 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(28, 24), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
6817 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888121"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_clear_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6819 · function

```
UPB_INLINE void google_protobuf_GeneratedCodeInfo_Annotation_clear_begin(google_protobuf_GeneratedCodeInfo_Annotation * msg)
```

AST · строки 6819–6822

```
6820 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 12), 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6821 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888122"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6823 · function

```
UPB_INLINE int32_t google_protobuf_GeneratedCodeInfo_Annotation_begin(const google_protobuf_GeneratedCodeInfo_Annotation * msg)
```

AST · строки 6823–6830

```
6824 Объявляет — int32_t default_val = (int32_t)0;
6825 Объявляет — int32_t ret;
6826 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 12), 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6827 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
6829 Возвращает ret
```

<a id="sym-1888123"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_has_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6831 · function

```
UPB_INLINE bool google_protobuf_GeneratedCodeInfo_Annotation_has_begin(const google_protobuf_GeneratedCodeInfo_Annotation * msg)
```

AST · строки 6831–6834

```
6832 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 12), 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6833 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888124"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_clear_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6835 · function

```
UPB_INLINE void google_protobuf_GeneratedCodeInfo_Annotation_clear_end(google_protobuf_GeneratedCodeInfo_Annotation * msg)
```

AST · строки 6835–6838

```
6836 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(20, 16), 66, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6837 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888125"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6839 · function

```
UPB_INLINE int32_t google_protobuf_GeneratedCodeInfo_Annotation_end(const google_protobuf_GeneratedCodeInfo_Annotation * msg)
```

AST · строки 6839–6846

```
6840 Объявляет — int32_t default_val = (int32_t)0;
6841 Объявляет — int32_t ret;
6842 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(20, 16), 66, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6843 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
6845 Возвращает ret
```

<a id="sym-1888126"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_has_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6847 · function

```
UPB_INLINE bool google_protobuf_GeneratedCodeInfo_Annotation_has_end(const google_protobuf_GeneratedCodeInfo_Annotation * msg)
```

AST · строки 6847–6850

```
6848 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(20, 16), 66, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6849 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888127"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_clear_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6851 · function

```
UPB_INLINE void google_protobuf_GeneratedCodeInfo_Annotation_clear_semantic(google_protobuf_GeneratedCodeInfo_Annotation * msg)
```

AST · строки 6851–6854

```
6852 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(24, 20), 67, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6853 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888128"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6855 · function

```
UPB_INLINE int32_t google_protobuf_GeneratedCodeInfo_Annotation_semantic(const google_protobuf_GeneratedCodeInfo_Annotation * msg)
```

AST · строки 6855–6862

```
6856 Объявляет — int32_t default_val = 0;
6857 Объявляет — int32_t ret;
6858 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(24, 20), 67, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6859 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
6861 Возвращает ret
```

<a id="sym-1888129"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_has_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6863 · function

```
UPB_INLINE bool google_protobuf_GeneratedCodeInfo_Annotation_has_semantic(const google_protobuf_GeneratedCodeInfo_Annotation * msg)
```

AST · строки 6863–6866

```
6864 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(24, 20), 67, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6865 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888130"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_mutable_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6868 · function

```
UPB_INLINE int32_t * google_protobuf_GeneratedCodeInfo_Annotation_mutable_path(google_protobuf_GeneratedCodeInfo_Annotation * msg,size_t * size)
```

AST · строки 6868–6878

```
6869 Объявляет — upb_MiniTableField field = {1, UPB_SIZE(12, 40), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6870 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
6871 Если (arr)
6872   Если (size)
6872     Записывает в *size значение arr->UPB_PRIVATE(size)
6873   Возвращает (int32_t*)upb_Array_MutableDataPtr(arr)
6874 Иначе
6875   Если (size)
6875     Записывает в *size значение 0
6876   Возвращает NULL
```

<a id="sym-1888131"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_resize_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6879 · function

```
UPB_INLINE int32_t * google_protobuf_GeneratedCodeInfo_Annotation_resize_path(google_protobuf_GeneratedCodeInfo_Annotation * msg,size_t size,upb_Arena * arena)
```

AST · строки 6879–6883

```
6880 Объявляет — upb_MiniTableField field = {1, UPB_SIZE(12, 40), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6881 Возвращает (int32_t*)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1888132"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_add_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6884 · function

```
UPB_INLINE bool google_protobuf_GeneratedCodeInfo_Annotation_add_path(google_protobuf_GeneratedCodeInfo_Annotation * msg,int32_t val,upb_Arena * arena)
```

AST · строки 6884–6895

```
6885 Объявляет — upb_MiniTableField field = {1, UPB_SIZE(12, 40), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsPacked | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
6886 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
6888 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
6890   Возвращает false
6892 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &val, sizeof(val))
6894 Возвращает true
```

<a id="sym-1888133"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_set_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6896 · function

```
UPB_INLINE void google_protobuf_GeneratedCodeInfo_Annotation_set_source_file(google_protobuf_GeneratedCodeInfo_Annotation * msg,upb_StringView value)
```

AST · строки 6896–6899

```
6897 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(28, 24), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
6898 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888134"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_set_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6900 · function

```
UPB_INLINE void google_protobuf_GeneratedCodeInfo_Annotation_set_begin(google_protobuf_GeneratedCodeInfo_Annotation * msg,int32_t value)
```

AST · строки 6900–6903

```
6901 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 12), 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6902 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888135"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_set_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6904 · function

```
UPB_INLINE void google_protobuf_GeneratedCodeInfo_Annotation_set_end(google_protobuf_GeneratedCodeInfo_Annotation * msg,int32_t value)
```

AST · строки 6904–6907

```
6905 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(20, 16), 66, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6906 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888136"></a>

## google_protobuf_GeneratedCodeInfo_Annotation_set_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 6908 · function

```
UPB_INLINE void google_protobuf_GeneratedCodeInfo_Annotation_set_semantic(google_protobuf_GeneratedCodeInfo_Annotation * msg,int32_t value)
```

AST · строки 6908–6911

```
6909 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(24, 20), 67, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
6910 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1888137"></a>

## google::protobuf::DescriptorDatabase::DescriptorDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 52 · function

```
google::protobuf::DescriptorDatabase::DescriptorDatabase()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1888138"></a>

## google::protobuf::DescriptorDatabase::DescriptorDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 53 · prototype

```
google::protobuf::DescriptorDatabase::DescriptorDatabase(const DescriptorDatabase &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1888139"></a>

## google::protobuf::DescriptorDatabase::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 54 · prototype

```
DescriptorDatabase & google::protobuf::DescriptorDatabase::operator =(const DescriptorDatabase &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1888140"></a>

## google::protobuf::DescriptorDatabase::~DescriptorDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 55 · prototype

```
google::protobuf::DescriptorDatabase::~DescriptorDatabase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888141"></a>

## google::protobuf::DescriptorDatabase::FindFileByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 59 · prototype

```
bool google::protobuf::DescriptorDatabase::FindFileByName(const std::string & filename,FileDescriptorProto * output)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888142"></a>

## google::protobuf::DescriptorDatabase::FindFileContainingSymbol

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 65 · prototype

```
bool google::protobuf::DescriptorDatabase::FindFileContainingSymbol(const std::string & symbol_name,FileDescriptorProto * output)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888143"></a>

## google::protobuf::DescriptorDatabase::FindFileContainingExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 72 · prototype

```
bool google::protobuf::DescriptorDatabase::FindFileContainingExtension(const std::string & containing_type,int field_number,FileDescriptorProto * output)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888144"></a>

## google::protobuf::DescriptorDatabase::FindAllExtensionNumbers

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 86 · function

```
bool google::protobuf::DescriptorDatabase::FindAllExtensionNumbers(const std::string &,std::vector<int> *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–89

```
88 Возвращает false
```

<a id="sym-1888145"></a>

## google::protobuf::DescriptorDatabase::FindAllFileNames

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 100 · function

```
bool google::protobuf::DescriptorDatabase::FindAllFileNames(std::vector<std::string> *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–102

```
101 Возвращает false
```

<a id="sym-1888146"></a>

## google::protobuf::DescriptorDatabase::FindAllPackageNames

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 109 · prototype

```
bool google::protobuf::DescriptorDatabase::FindAllPackageNames(std::vector<std::string> * output)
```

Комментарий исходника

```
Finds the package names and appends them to the output in an
undefined order. This method is best-effort: it's not guaranteed that the
database will find all packages. Returns true if the database supports
searching all package names, otherwise returns false and leaves output
unchanged.
```

<a id="sym-1888147"></a>

## google::protobuf::DescriptorDatabase::FindAllMessageNames

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 116 · prototype

```
bool google::protobuf::DescriptorDatabase::FindAllMessageNames(std::vector<std::string> * output)
```

Комментарий исходника

```
Finds the message names and appends them to the output in an
undefined order. This method is best-effort: it's not guaranteed that the
database will find all messages. Returns true if the database supports
searching all message names, otherwise returns false and leaves output
unchanged.
```

<a id="sym-1888148"></a>

## google::protobuf::SimpleDescriptorDatabase::SimpleDescriptorDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 142 · prototype

```
google::protobuf::SimpleDescriptorDatabase::SimpleDescriptorDatabase()
```

Вхождение вызова · строки 142–142

```
142 В теле другой функции вызывается SimpleDescriptorDatabase(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1888149"></a>

## google::protobuf::SimpleDescriptorDatabase::SimpleDescriptorDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 143 · prototype

```
google::protobuf::SimpleDescriptorDatabase::SimpleDescriptorDatabase(const SimpleDescriptorDatabase &)
```

Явное объявление · строки 143–143

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1888150"></a>

## google::protobuf::SimpleDescriptorDatabase::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 144 · prototype

```
SimpleDescriptorDatabase & google::protobuf::SimpleDescriptorDatabase::operator =(const SimpleDescriptorDatabase &)
```

Явное объявление · строки 144–144

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1888151"></a>

## google::protobuf::SimpleDescriptorDatabase::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 151 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::Add(const FileDescriptorProto & file)
```

Комментарий исходника

```
Adds the FileDescriptorProto to the database, making a copy.  The object
can be deleted after Add() returns.  Returns false if the file conflicted
with a file already in the database, in which case an error will have
been written to ABSL_LOG(ERROR).
```

<a id="sym-1888152"></a>

## google::protobuf::SimpleDescriptorDatabase::AddAndOwn

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 154 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::AddAndOwn(const FileDescriptorProto * file)
```

Комментарий исходника

```
Adds the FileDescriptorProto to the database and takes ownership of it.
```

<a id="sym-1888153"></a>

## google::protobuf::SimpleDescriptorDatabase::AddUnowned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 158 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::AddUnowned(const FileDescriptorProto * file)
```

Комментарий исходника

```
Adds the FileDescriptorProto to the database and not take ownership of it.
The owner must ensure file outlives the SimpleDescriptorDatabase.
```

<a id="sym-1888154"></a>

## google::protobuf::SimpleDescriptorDatabase::FindFileByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 161 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::FindFileByName(const std::string & filename,FileDescriptorProto * output)
```

Комментарий исходника

```
implements DescriptorDatabase -----------------------------------
```

<a id="sym-1888155"></a>

## google::protobuf::SimpleDescriptorDatabase::FindFileContainingSymbol

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 163 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::FindFileContainingSymbol(const std::string & symbol_name,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888156"></a>

## google::protobuf::SimpleDescriptorDatabase::FindFileContainingExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 165 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::FindFileContainingExtension(const std::string & containing_type,int field_number,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888157"></a>

## google::protobuf::SimpleDescriptorDatabase::FindAllExtensionNumbers

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 168 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::FindAllExtensionNumbers(const std::string & extendee_type,std::vector<int> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888158"></a>

## google::protobuf::SimpleDescriptorDatabase::FindAllFileNames

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 171 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::FindAllFileNames(std::vector<std::string> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888159"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 181 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddFile(const FileDescriptorProto & file,Value value)
```

Комментарий исходника

```
Helpers to recursively add particular descriptors and all their contents
to the index.
```

<a id="sym-1888160"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddSymbol

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 182 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddSymbol(absl::string_view name,Value value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888161"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddNestedExtensions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 183 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddNestedExtensions(const std::string & filename,const DescriptorProto & message_type,Value value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888162"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 185 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddExtension(const std::string & filename,const FieldDescriptorProto & field,Value value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888163"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 188 · prototype

```
Value google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindFile(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888164"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindSymbol

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 189 · prototype

```
Value google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindSymbol(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888165"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 190 · prototype

```
Value google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindExtension(const std::string & containing_type,int field_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888166"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindAllExtensionNumbers

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 191 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindAllExtensionNumbers(const std::string & containing_type,std::vector<int> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888167"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindAllFileNames

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 193 · prototype

```
void google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindAllFileNames(std::vector<std::string> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888168"></a>

## google::protobuf::SimpleDescriptorDatabase::MaybeCopy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 257 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::MaybeCopy(const FileDescriptorProto * file,FileDescriptorProto * output)
```

Комментарий исходника

```
If file is non-nullptr, copy it into *output and return true, otherwise
return false.
```

<a id="sym-1888169"></a>

## google::protobuf::EncodedDescriptorDatabase::EncodedDescriptorDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 267 · prototype

```
google::protobuf::EncodedDescriptorDatabase::EncodedDescriptorDatabase()
```

Вхождение вызова · строки 267–267

```
267 В теле другой функции вызывается EncodedDescriptorDatabase(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1888170"></a>

## google::protobuf::EncodedDescriptorDatabase::EncodedDescriptorDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 268 · prototype

```
google::protobuf::EncodedDescriptorDatabase::EncodedDescriptorDatabase(const EncodedDescriptorDatabase &)
```

Явное объявление · строки 268–268

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1888171"></a>

## google::protobuf::EncodedDescriptorDatabase::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 269 · prototype

```
EncodedDescriptorDatabase & google::protobuf::EncodedDescriptorDatabase::operator =(const EncodedDescriptorDatabase &)
```

Явное объявление · строки 269–269

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1888172"></a>

## google::protobuf::EncodedDescriptorDatabase::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 279 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::Add(const void * encoded_file_descriptor,int size)
```

Комментарий исходника

```
Adds the FileDescriptorProto to the database.  The descriptor is provided
in encoded form.  The database does not make a copy of the bytes, nor
does it take ownership; it's up to the caller to make sure the bytes
remain valid for the life of the database.  Returns false and logs an error
if the bytes are not a valid FileDescriptorProto or if the file conflicted
with a file already in the database.
```

<a id="sym-1888173"></a>

## google::protobuf::EncodedDescriptorDatabase::AddCopy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 283 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::AddCopy(const void * encoded_file_descriptor,int size)
```

Комментарий исходника

```
Like Add(), but makes a copy of the data, so that the caller does not
need to keep it around.
```

<a id="sym-1888174"></a>

## google::protobuf::EncodedDescriptorDatabase::FindNameOfFileContainingSymbol

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 286 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::FindNameOfFileContainingSymbol(const std::string & symbol_name,std::string * output)
```

Комментарий исходника

```
Like FindFileContainingSymbol but returns only the name of the file.
```

<a id="sym-1888175"></a>

## google::protobuf::EncodedDescriptorDatabase::FindFileByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 290 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::FindFileByName(const std::string & filename,FileDescriptorProto * output)
```

Комментарий исходника

```
implements DescriptorDatabase -----------------------------------
```

<a id="sym-1888176"></a>

## google::protobuf::EncodedDescriptorDatabase::FindFileContainingSymbol

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 292 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::FindFileContainingSymbol(const std::string & symbol_name,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888177"></a>

## google::protobuf::EncodedDescriptorDatabase::FindFileContainingExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 294 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::FindFileContainingExtension(const std::string & containing_type,int field_number,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888178"></a>

## google::protobuf::EncodedDescriptorDatabase::FindAllExtensionNumbers

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 297 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::FindAllExtensionNumbers(const std::string & extendee_type,std::vector<int> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888179"></a>

## google::protobuf::EncodedDescriptorDatabase::FindAllFileNames

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 299 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::FindAllFileNames(std::vector<std::string> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888180"></a>

## google::protobuf::EncodedDescriptorDatabase::MaybeParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 310 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::MaybeParse(std::pair<const void *,int> encoded_file,FileDescriptorProto * output)
```

Комментарий исходника

```
If encoded_file.first is non-nullptr, parse the data into *output and
return true, otherwise return false.
```

<a id="sym-1888181"></a>

## google::protobuf::DescriptorPoolDatabase::DescriptorPoolDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 323 · prototype

```
google::protobuf::DescriptorPoolDatabase::DescriptorPoolDatabase(const DescriptorPool & pool,DescriptorPoolDatabaseOptions options={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1888182"></a>

## google::protobuf::DescriptorPoolDatabase::DescriptorPoolDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 325 · prototype

```
google::protobuf::DescriptorPoolDatabase::DescriptorPoolDatabase(const DescriptorPoolDatabase &)
```

Явное объявление · строки 325–325

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1888183"></a>

## google::protobuf::DescriptorPoolDatabase::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 326 · prototype

```
DescriptorPoolDatabase & google::protobuf::DescriptorPoolDatabase::operator =(const DescriptorPoolDatabase &)
```

Явное объявление · строки 326–326

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1888184"></a>

## google::protobuf::DescriptorPoolDatabase::FindFileByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 330 · prototype

```
bool google::protobuf::DescriptorPoolDatabase::FindFileByName(const std::string & filename,FileDescriptorProto * output)
```

Комментарий исходника

```
implements DescriptorDatabase -----------------------------------
```

<a id="sym-1888185"></a>

## google::protobuf::DescriptorPoolDatabase::FindFileContainingSymbol

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 332 · prototype

```
bool google::protobuf::DescriptorPoolDatabase::FindFileContainingSymbol(const std::string & symbol_name,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888186"></a>

## google::protobuf::DescriptorPoolDatabase::FindFileContainingExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 334 · prototype

```
bool google::protobuf::DescriptorPoolDatabase::FindFileContainingExtension(const std::string & containing_type,int field_number,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888187"></a>

## google::protobuf::DescriptorPoolDatabase::FindAllExtensionNumbers

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 337 · prototype

```
bool google::protobuf::DescriptorPoolDatabase::FindAllExtensionNumbers(const std::string & extendee_type,std::vector<int> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888188"></a>

## google::protobuf::MergedDescriptorDatabase::MergedDescriptorDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 350 · prototype

```
google::protobuf::MergedDescriptorDatabase::MergedDescriptorDatabase(DescriptorDatabase * source1,DescriptorDatabase * source2)
```

Комментарий исходника

```
Merge just two databases.  The sources remain property of the caller.
```

<a id="sym-1888189"></a>

## google::protobuf::MergedDescriptorDatabase::MergedDescriptorDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 355 · prototype

```
google::protobuf::MergedDescriptorDatabase::MergedDescriptorDatabase(const std::vector<DescriptorDatabase * > & sources)
```

Комментарий исходника

```
Merge more than two databases.  The sources remain property of the caller.
The vector may be deleted after the constructor returns but the
DescriptorDatabases need to stick around.
```

<a id="sym-1888190"></a>

## google::protobuf::MergedDescriptorDatabase::MergedDescriptorDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 357 · prototype

```
google::protobuf::MergedDescriptorDatabase::MergedDescriptorDatabase(const MergedDescriptorDatabase &)
```

Явное объявление · строки 357–357

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1888191"></a>

## google::protobuf::MergedDescriptorDatabase::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 358 · prototype

```
MergedDescriptorDatabase & google::protobuf::MergedDescriptorDatabase::operator =(const MergedDescriptorDatabase &)
```

Явное объявление · строки 358–358

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1888192"></a>

## google::protobuf::MergedDescriptorDatabase::FindFileByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 362 · prototype

```
bool google::protobuf::MergedDescriptorDatabase::FindFileByName(const std::string & filename,FileDescriptorProto * output)
```

Комментарий исходника

```
implements DescriptorDatabase -----------------------------------
```

<a id="sym-1888193"></a>

## google::protobuf::MergedDescriptorDatabase::FindFileContainingSymbol

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 364 · prototype

```
bool google::protobuf::MergedDescriptorDatabase::FindFileContainingSymbol(const std::string & symbol_name,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888194"></a>

## google::protobuf::MergedDescriptorDatabase::FindFileContainingExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 366 · prototype

```
bool google::protobuf::MergedDescriptorDatabase::FindFileContainingExtension(const std::string & containing_type,int field_number,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888195"></a>

## google::protobuf::MergedDescriptorDatabase::FindAllExtensionNumbers

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 371 · prototype

```
bool google::protobuf::MergedDescriptorDatabase::FindAllExtensionNumbers(const std::string & extendee_type,std::vector<int> * output)
```

Комментарий исходника

```
Merges the results of calling all databases. Returns true iff any
of the databases returned true.
```

<a id="sym-1888196"></a>

## google::protobuf::MergedDescriptorDatabase::FindAllFileNames

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_database.h, строка 377 · prototype

```
bool google::protobuf::MergedDescriptorDatabase::FindAllFileNames(std::vector<std::string> * output)
```

Комментарий исходника

```
This function is best-effort. Returns true if at least one underlying
DescriptorDatabase returns true.
```

<a id="sym-1888197"></a>

## google::protobuf::FileDescriptorLegacy::FileDescriptorLegacy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_legacy.h, строка 13 · function

```
google::protobuf::FileDescriptorLegacy::FileDescriptorLegacy(const FileDescriptor * file)
```

AST · строки 13–13

```
13 Инициализирует — : file_(file)
13 Пустое тело функции.
```

<a id="sym-1888198"></a>

## google::protobuf::FileDescriptorLegacy::edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_legacy.h, строка 17 · function

```
Edition google::protobuf::FileDescriptorLegacy::edition() const
```

Возвращает результат file_->edition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает file_->edition()
```

<a id="sym-1888199"></a>

## google::protobuf::internal::VisitDescriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 23 · prototype

```
void google::protobuf::internal::VisitDescriptors(const FileDescriptor & file,const FileDescriptorProto & proto,Visitor visitor)
```

[Разбор связанной реализации](symbols-1889.md#sym-1888227)

Комментарий исходника

```
Visit every node in the descriptors calling `visitor(node, proto)`.
The visitor does not need to handle all possible node types. Types that are
not visitable via `visitor` will be ignored.
```

<a id="sym-1888200"></a>

## google::protobuf::internal::VisitDescriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 27 · prototype

```
void google::protobuf::internal::VisitDescriptors(const FileDescriptor & file,FileDescriptorProto & proto,Visitor visitor)
```

[Разбор связанной реализации](symbols-1889.md#sym-1888228)

<a id="sym-1888201"></a>

## google::protobuf::internal::VisitDescriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 32 · prototype

```
void google::protobuf::internal::VisitDescriptors(const FileDescriptor & file,Visitor visitor)
```

[Разбор связанной реализации](symbols-1889.md#sym-1888229)

Комментарий исходника

```
Visit just the descriptors, without a corresponding proto tree.
```

<a id="sym-1888202"></a>

## google::protobuf::internal::VisitImpl::Visit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 38 · function

```
void google::protobuf::internal::VisitImpl::Visit(const FieldDescriptor & descriptor,Proto &...proto)
```

Передаёт управление visitor с аргументами descriptor, proto.... Сам вызов записан как отдельная инструкция.

AST · строки 38–40

```
39 Вызывает visitor(descriptor, proto...)
```

<a id="sym-1888203"></a>

## google::protobuf::internal::VisitImpl::Visit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 43 · function

```
void google::protobuf::internal::VisitImpl::Visit(const EnumValueDescriptor & descriptor,Proto &...proto)
```

Передаёт управление visitor с аргументами descriptor, proto.... Сам вызов записан как отдельная инструкция.

AST · строки 43–45

```
44 Вызывает visitor(descriptor, proto...)
```

<a id="sym-1888204"></a>

## google::protobuf::internal::VisitImpl::Visit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 48 · function

```
void google::protobuf::internal::VisitImpl::Visit(const EnumDescriptor & descriptor,Proto &...proto)
```

AST · строки 48–53

```
49 Вызывает visitor(descriptor, proto...)
50 Цикл — for (int i = 0; i < descriptor.value_count(); i++)
51   Вызывает Visit(*descriptor.value(i), value(proto, i)...)
```

<a id="sym-1888205"></a>

## google::protobuf::internal::VisitImpl::Visit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 56 · function

```
void google::protobuf::internal::VisitImpl::Visit(const Descriptor::ExtensionRange & descriptor,Proto &...proto)
```

Передаёт управление visitor с аргументами descriptor, proto.... Сам вызов записан как отдельная инструкция.

AST · строки 56–58

```
57 Вызывает visitor(descriptor, proto...)
```

<a id="sym-1888206"></a>

## google::protobuf::internal::VisitImpl::Visit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 61 · function

```
void google::protobuf::internal::VisitImpl::Visit(const OneofDescriptor & descriptor,Proto &...proto)
```

Передаёт управление visitor с аргументами descriptor, proto.... Сам вызов записан как отдельная инструкция.

AST · строки 61–63

```
62 Вызывает visitor(descriptor, proto...)
```

<a id="sym-1888207"></a>

## google::protobuf::internal::VisitImpl::Visit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 66 · function

```
void google::protobuf::internal::VisitImpl::Visit(const Descriptor & descriptor,Proto &...proto)
```

AST · строки 66–92

```
67 Вызывает visitor(descriptor, proto...)
69 Цикл — for (int i = 0; i < descriptor.enum_type_count(); i++)
70   Вызывает Visit(*descriptor.enum_type(i), enum_type(proto, i)...)
73 Цикл — for (int i = 0; i < descriptor.oneof_decl_count(); i++)
74   Вызывает Visit(*descriptor.oneof_decl(i), oneof_decl(proto, i)...)
77 Цикл — for (int i = 0; i < descriptor.field_count(); i++)
78   Вызывает Visit(*descriptor.field(i), field(proto, i)...)
81 Цикл — for (int i = 0; i < descriptor.nested_type_count(); i++)
82   Вызывает Visit(*descriptor.nested_type(i), nested_type(proto, i)...)
85 Цикл — for (int i = 0; i < descriptor.extension_count(); i++)
86   Вызывает Visit(*descriptor.extension(i), extension(proto, i)...)
89 Цикл — for (int i = 0; i < descriptor.extension_range_count(); i++)
90   Вызывает Visit(*descriptor.extension_range(i), extension_range(proto, i)...)
```

<a id="sym-1888208"></a>

## google::protobuf::internal::VisitImpl::Visit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 95 · function

```
void google::protobuf::internal::VisitImpl::Visit(const MethodDescriptor & method,Proto &...proto)
```

Передаёт управление visitor с аргументами method, proto.... Сам вызов записан как отдельная инструкция.

AST · строки 95–97

```
96 Вызывает visitor(method, proto...)
```

<a id="sym-1888209"></a>

## google::protobuf::internal::VisitImpl::Visit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 100 · function

```
void google::protobuf::internal::VisitImpl::Visit(const ServiceDescriptor & descriptor,Proto &...proto)
```

AST · строки 100–105

```
101 Вызывает visitor(descriptor, proto...)
102 Цикл — for (int i = 0; i < descriptor.method_count(); i++)
103   Вызывает Visit(*descriptor.method(i), method(proto, i)...)
```

<a id="sym-1888210"></a>

## google::protobuf::internal::VisitImpl::Visit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 108 · function

```
void google::protobuf::internal::VisitImpl::Visit(const FileDescriptor & descriptor,Proto &...proto)
```

AST · строки 108–122

```
109 Вызывает visitor(descriptor, proto...)
110 Цикл — for (int i = 0; i < descriptor.message_type_count(); i++)
111   Вызывает Visit(*descriptor.message_type(i), message_type(proto, i)...)
113 Цикл — for (int i = 0; i < descriptor.enum_type_count(); i++)
114   Вызывает Visit(*descriptor.enum_type(i), enum_type(proto, i)...)
116 Цикл — for (int i = 0; i < descriptor.extension_count(); i++)
117   Вызывает Visit(*descriptor.extension(i), extension(proto, i)...)
119 Цикл — for (int i = 0; i < descriptor.service_count(); i++)
120   Вызывает Visit(*descriptor.service(i), service(proto, i)...)
```

<a id="sym-1888211"></a>

## google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 129 · prototype

```
google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER(DescriptorProto,enum_type)
```

[Одноимённые определения макроса](macros.md#macro-192)

<a id="sym-1888212"></a>

## google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 130 · prototype

```
google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER(DescriptorProto,extension)
```

[Одноимённые определения макроса](macros.md#macro-192)

<a id="sym-1888213"></a>

## google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 131 · prototype

```
google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER(DescriptorProto,extension_range)
```

[Одноимённые определения макроса](macros.md#macro-192)

<a id="sym-1888214"></a>

## google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 132 · prototype

```
google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER(DescriptorProto,field)
```

[Одноимённые определения макроса](macros.md#macro-192)

<a id="sym-1888215"></a>

## google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 133 · prototype

```
google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER(DescriptorProto,nested_type)
```

[Одноимённые определения макроса](macros.md#macro-192)

<a id="sym-1888216"></a>

## google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 134 · prototype

```
google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER(DescriptorProto,oneof_decl)
```

[Одноимённые определения макроса](macros.md#macro-192)

<a id="sym-1888217"></a>

## google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 135 · prototype

```
google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER(EnumDescriptorProto,value)
```

[Одноимённые определения макроса](macros.md#macro-192)

<a id="sym-1888218"></a>

## google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 136 · prototype

```
google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER(FileDescriptorProto,enum_type)
```

[Одноимённые определения макроса](macros.md#macro-192)

<a id="sym-1888219"></a>

## google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 137 · prototype

```
google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER(FileDescriptorProto,extension)
```

[Одноимённые определения макроса](macros.md#macro-192)

<a id="sym-1888220"></a>

## google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 138 · prototype

```
google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER(FileDescriptorProto,message_type)
```

[Одноимённые определения макроса](macros.md#macro-192)

<a id="sym-1888221"></a>

## google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 139 · prototype

```
google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER(FileDescriptorProto,service)
```

[Одноимённые определения макроса](macros.md#macro-192)

<a id="sym-1888222"></a>

## google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 140 · prototype

```
google::protobuf::internal::VisitImpl::CREATE_NESTED_GETTER(ServiceDescriptorProto,method)
```

[Одноимённые определения макроса](macros.md#macro-192)

<a id="sym-1888223"></a>

## google::protobuf::internal::VisitorImpl::VisitorImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 149 · function

```
google::protobuf::internal::VisitorImpl::VisitorImpl(Visitor visitor)
```

AST · строки 149–149

```
149 Инициализирует — : Visitor(visitor)
149 Пустое тело функции.
```

<a id="sym-1888224"></a>

## google::protobuf::internal::VisitorImpl::DescriptorEater::DescriptorEater

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 157 · function

```
google::protobuf::internal::VisitorImpl::DescriptorEater::DescriptorEater(T &&)
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-1888225"></a>

## google::protobuf::internal::VisitorImpl::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 159 · function

```
void google::protobuf::internal::VisitorImpl::operator ()(DescriptorEater,DescriptorEater) const
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1888226"></a>

## google::protobuf::internal::VisitorImpl::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 160 · function

```
void google::protobuf::internal::VisitorImpl::operator ()(DescriptorEater) const
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1888227"></a>

## google::protobuf::internal::VisitDescriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 164 · function

```
void google::protobuf::internal::VisitDescriptors(const FileDescriptor & file,const FileDescriptorProto & proto,Visitor visitor)
```

AST · строки 164–168

```
166 Операция — using VisitorImpl = internal::VisitorImpl<Visitor>;
167 Вызывает internal::VisitImpl<VisitorImpl>{VisitorImpl(visitor)}.Visit(file, proto)
```

<a id="sym-1888228"></a>

## google::protobuf::internal::VisitDescriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 171 · function

```
void google::protobuf::internal::VisitDescriptors(const FileDescriptor & file,FileDescriptorProto & proto,Visitor visitor)
```

AST · строки 171–175

```
173 Операция — using VisitorImpl = internal::VisitorImpl<Visitor>;
174 Вызывает internal::VisitImpl<VisitorImpl>{VisitorImpl(visitor)}.Visit(file, proto)
```

<a id="sym-1888229"></a>

## google::protobuf::internal::VisitDescriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor_visitor.h, строка 178 · function

```
void google::protobuf::internal::VisitDescriptors(const FileDescriptor & file,Visitor visitor)
```

AST · строки 178–181

```
179 Операция — using VisitorImpl = internal::VisitorImpl<Visitor>;
180 Вызывает internal::VisitImpl<VisitorImpl>{VisitorImpl(visitor)}.Visit(file)
```

<a id="sym-1888230"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 43 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1888231"></a>

## google::protobuf::Duration::Duration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 75 · function

```
google::protobuf::Duration::Duration()
```

AST · строки 75–75

```
75 Инициализирует — : Duration(nullptr)
75 Пустое тело функции.
```

<a id="sym-1888232"></a>

## google::protobuf::Duration::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 79 · function

```
void google::protobuf::Duration::operator delete(Duration * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 79–82

```
80 Вызывает SharedDtor(*msg)
81 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(Duration))
```

<a id="sym-1888233"></a>

## google::protobuf::Duration::Duration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 86 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::Duration::Duration(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888234"></a>

## google::protobuf::Duration::Duration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 88 · function

```
google::protobuf::Duration::Duration(const Duration & from)
```

AST · строки 88–88

```
88 Инициализирует — : Duration(nullptr, from)
88 Пустое тело функции.
```

<a id="sym-1888235"></a>

## google::protobuf::Duration::Duration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 89 · function

```
google::protobuf::Duration::Duration(Duration && from)
```

AST · строки 89–90

```
90 Инициализирует — : Duration(nullptr, std::move(from))
90 Пустое тело функции.
```

<a id="sym-1888236"></a>

## google::protobuf::Duration::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 91 · function

```
Duration & google::protobuf::Duration::operator =(const Duration & from)
```

Границы Ctags · строки 91–94

```
92 Вызывает CopyFrom(from)
93 Возвращает *this
```

<a id="sym-1888237"></a>

## google::protobuf::Duration::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 95 · function

```
Duration & google::protobuf::Duration::operator =(Duration && from)
```

Границы Ctags · строки 95–103

```
96 Если (this == &from)
96   Возвращает *this
97 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
98   Вызывает InternalSwap(&from)
99 Иначе
100   Вызывает CopyFrom(from)
102 Возвращает *this
```

<a id="sym-1888238"></a>

## google::protobuf::Duration::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 105 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::Duration::unknown_fields() const
```

Границы Ctags · строки 105–108

```
107 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1888239"></a>

## google::protobuf::Duration::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 109 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::Duration::mutable_unknown_fields()
```

AST · строки 109–112

```
111 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1888240"></a>

## google::protobuf::Duration::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 114 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Duration::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает GetDescriptor()
```

<a id="sym-1888241"></a>

## google::protobuf::Duration::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 117 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Duration::GetDescriptor()
```

AST · строки 117–119

```
118 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1888242"></a>

## google::protobuf::Duration::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 120 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::Duration::GetReflection()
```

AST · строки 120–122

```
121 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1888243"></a>

## google::protobuf::Duration::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 123 · function

```
const Duration & google::protobuf::Duration::default_instance()
```

Границы Ctags · строки 123–126

```
124 Возвращает *reinterpret_cast<const Duration*>( &_Duration_default_instance_)
```

<a id="sym-1888244"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 128 · function

```
void google::protobuf::swap(Duration & a,Duration & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает a.Swap(&b)
```

<a id="sym-1888245"></a>

## google::protobuf::Duration::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 129 · function

```
void google::protobuf::Duration::Swap(Duration * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 129–136

```
130 Если (other == this)
130   Завершает вызов без значения
131 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
132   Вызывает InternalSwap(other)
133 Иначе
134   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1888246"></a>

## google::protobuf::Duration::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 137 · function

```
void google::protobuf::Duration::UnsafeArenaSwap(Duration * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 137–141

```
138 Если (other == this)
138   Завершает вызов без значения
139 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
140 Вызывает InternalSwap(other)
```

<a id="sym-1888247"></a>

## google::protobuf::Duration::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 145 · function

```
Duration * PROTOBUF_NONNULL google::protobuf::Duration::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 145–147

```
146 Возвращает ::google::protobuf::Message::DefaultConstruct<Duration>(arena)
```

<a id="sym-1888248"></a>

## google::protobuf::Duration::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 149 · prototype

```
void google::protobuf::Duration::CopyFrom(const Duration & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 92](symbols-1889.md#sym-1888236) · [строка 100](symbols-1889.md#sym-1888237)

<a id="sym-1888249"></a>

## google::protobuf::Duration::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 151 · function

```
void google::protobuf::Duration::MergeFrom(const Duration & from)
```

Передаёт управление Duration::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 151–151

```
151 Вызывает Duration::MergeImpl(*this, from)
```

<a id="sym-1888250"></a>

## google::protobuf::Duration::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 154 · prototype

```
void google::protobuf::Duration::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888251"></a>

## google::protobuf::Duration::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 158 · function

```
bool google::protobuf::Duration::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–160

```
159 Возвращает true
```

<a id="sym-1888252"></a>

## google::protobuf::Duration::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 161 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::Duration::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888253"></a>

## google::protobuf::Duration::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 164 · prototype

```
::size_t google::protobuf::Duration::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888254"></a>

## google::protobuf::Duration::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 165 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Duration::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888255"></a>

## google::protobuf::Duration::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 170 · function

```
::size_t google::protobuf::Duration::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает ByteSizeLong(*this)
```

<a id="sym-1888256"></a>

## google::protobuf::Duration::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 171 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Duration::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–175

```
174 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1888257"></a>

## google::protobuf::Duration::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 177 · prototype

```
::size_t google::protobuf::Duration::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1889.md#sym-1888255)

<a id="sym-1888258"></a>

## google::protobuf::Duration::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 178 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Duration::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1889.md#sym-1888256)

<a id="sym-1888259"></a>

## google::protobuf::Duration::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 182 · function

```
int google::protobuf::Duration::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1888260"></a>

## google::protobuf::Duration::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 185 · prototype

```
void google::protobuf::Duration::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888261"></a>

## google::protobuf::Duration::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 186 · prototype

```
void google::protobuf::Duration::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 80](symbols-1889.md#sym-1888232)

<a id="sym-1888262"></a>

## google::protobuf::Duration::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 187 · prototype

```
void google::protobuf::Duration::InternalSwap(Duration * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 98](symbols-1889.md#sym-1888237) · [строка 132](symbols-1889.md#sym-1888245) · [строка 140](symbols-1889.md#sym-1888246)

<a id="sym-1888263"></a>

## google::protobuf::Duration::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 191 · function

```
::absl::string_view google::protobuf::Duration::FullMessageName()
```

AST · строки 191–191

```
191 Возвращает "google.protobuf.Duration"
```

<a id="sym-1888264"></a>

## google::protobuf::Duration::Duration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 194 · prototype

```
google::protobuf::Duration::Duration(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888265"></a>

## google::protobuf::Duration::Duration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 195 · prototype

```
google::protobuf::Duration::Duration(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Duration & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888266"></a>

## google::protobuf::Duration::Duration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 196 · function

```
google::protobuf::Duration::Duration(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,Duration && from)
```

Границы Ctags · строки 196–200

```
199 Записывает в *this значение ::std::move(from)
```

<a id="sym-1888267"></a>

## google::protobuf::Duration::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 201 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::Duration::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888268"></a>

## google::protobuf::Duration::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 202 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::Duration::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888269"></a>

## google::protobuf::Duration::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 205 · prototype

```
auto google::protobuf::Duration::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888270"></a>

## google::protobuf::Duration::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 208 · prototype

```
auto google::protobuf::Duration::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888271"></a>

## google::protobuf::Duration::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 210 · prototype

```
::google::protobuf::Metadata google::protobuf::Duration::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888272"></a>

## google::protobuf::Duration::clear_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 219 · prototype

```
void google::protobuf::Duration::clear_seconds()
```

[Разбор связанной реализации](symbols-1889.md#sym-1888285)

Комментарий исходника

```
int64 seconds = 1;
```

<a id="sym-1888273"></a>

## google::protobuf::Duration::seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 220 · prototype

```
::int64_t google::protobuf::Duration::seconds() const
```

[Разбор связанной реализации](symbols-1889.md#sym-1888286)

<a id="sym-1888274"></a>

## google::protobuf::Duration::set_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 221 · prototype

```
void google::protobuf::Duration::set_seconds(::int64_t value)
```

[Разбор связанной реализации](symbols-1889.md#sym-1888287)

<a id="sym-1888275"></a>

## google::protobuf::Duration::_internal_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 224 · prototype

```
::int64_t google::protobuf::Duration::_internal_seconds() const
```

[Разбор связанной реализации](symbols-1889.md#sym-1888288)

<a id="sym-1888276"></a>

## google::protobuf::Duration::_internal_set_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 225 · prototype

```
void google::protobuf::Duration::_internal_set_seconds(::int64_t value)
```

[Разбор связанной реализации](symbols-1889.md#sym-1888289)

<a id="sym-1888277"></a>

## google::protobuf::Duration::clear_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 229 · prototype

```
void google::protobuf::Duration::clear_nanos()
```

[Разбор связанной реализации](symbols-1889.md#sym-1888290)

Комментарий исходника

```
int32 nanos = 2;
```

<a id="sym-1888278"></a>

## google::protobuf::Duration::nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 230 · prototype

```
::int32_t google::protobuf::Duration::nanos() const
```

[Разбор связанной реализации](symbols-1889.md#sym-1888291)

<a id="sym-1888279"></a>

## google::protobuf::Duration::set_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 231 · prototype

```
void google::protobuf::Duration::set_nanos(::int32_t value)
```

[Разбор связанной реализации](symbols-1889.md#sym-1888292)

<a id="sym-1888280"></a>

## google::protobuf::Duration::_internal_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 234 · prototype

```
::int32_t google::protobuf::Duration::_internal_nanos() const
```

[Разбор связанной реализации](symbols-1889.md#sym-1888293)

<a id="sym-1888281"></a>

## google::protobuf::Duration::_internal_set_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 235 · prototype

```
void google::protobuf::Duration::_internal_set_nanos(::int32_t value)
```

[Разбор связанной реализации](symbols-1889.md#sym-1888294)

<a id="sym-1888282"></a>

## google::protobuf::Duration::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 254 · prototype

```
google::protobuf::Duration::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888283"></a>

## google::protobuf::Duration::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 255 · prototype

```
google::protobuf::Duration::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888284"></a>

## google::protobuf::Duration::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 258 · prototype

```
google::protobuf::Duration::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const Duration & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888285"></a>

## google::protobuf::Duration::clear_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 291 · function

```
void google::protobuf::Duration::clear_seconds()
```

AST · строки 291–295

```
292 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
293 Записывает в _impl_.seconds_ значение ::int64_t{0}
294 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1888286"></a>

## google::protobuf::Duration::seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 296 · function

```
::int64_t google::protobuf::Duration::seconds() const
```

Возвращает результат _internal_seconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает _internal_seconds()
```

<a id="sym-1888287"></a>

## google::protobuf::Duration::set_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 300 · function

```
void google::protobuf::Duration::set_seconds(::int64_t value)
```

AST · строки 300–304

```
301 Вызывает _internal_set_seconds(value)
302 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1888288"></a>

## google::protobuf::Duration::_internal_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 305 · function

```
::int64_t google::protobuf::Duration::_internal_seconds() const
```

AST · строки 305–308

```
306 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
307 Возвращает _impl_.seconds_
```

<a id="sym-1888289"></a>

## google::protobuf::Duration::_internal_set_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 309 · function

```
void google::protobuf::Duration::_internal_set_seconds(::int64_t value)
```

AST · строки 309–312

```
310 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
311 Записывает в _impl_.seconds_ значение value
```

<a id="sym-1888290"></a>

## google::protobuf::Duration::clear_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 315 · function

```
void google::protobuf::Duration::clear_nanos()
```

AST · строки 315–319

```
316 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
317 Записывает в _impl_.nanos_ значение 0
318 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1888291"></a>

## google::protobuf::Duration::nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 320 · function

```
::int32_t google::protobuf::Duration::nanos() const
```

Возвращает результат _internal_nanos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает _internal_nanos()
```

<a id="sym-1888292"></a>

## google::protobuf::Duration::set_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 324 · function

```
void google::protobuf::Duration::set_nanos(::int32_t value)
```

AST · строки 324–328

```
325 Вызывает _internal_set_nanos(value)
326 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1888293"></a>

## google::protobuf::Duration::_internal_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 329 · function

```
::int32_t google::protobuf::Duration::_internal_nanos() const
```

AST · строки 329–332

```
330 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
331 Возвращает _impl_.nanos_
```

<a id="sym-1888294"></a>

## google::protobuf::Duration::_internal_set_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/duration.pb.h, строка 333 · function

```
void google::protobuf::Duration::_internal_set_nanos(::int32_t value)
```

AST · строки 333–336

```
334 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
335 Записывает в _impl_.nanos_ значение value
```

<a id="sym-1888295"></a>

## google::protobuf::DynamicMessageFactory::DynamicMessageFactory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/dynamic_message.h, строка 70 · prototype

```
google::protobuf::DynamicMessageFactory::DynamicMessageFactory()
```

Комментарий исходника

```
Construct a DynamicMessageFactory that will search for extensions in
the DescriptorPool in which the extendee is defined.
```

<a id="sym-1888296"></a>

## google::protobuf::DynamicMessageFactory::DynamicMessageFactory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/dynamic_message.h, строка 82 · prototype

```
google::protobuf::DynamicMessageFactory::DynamicMessageFactory(const DescriptorPool * pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888297"></a>

## google::protobuf::DynamicMessageFactory::DynamicMessageFactory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/dynamic_message.h, строка 83 · prototype

```
google::protobuf::DynamicMessageFactory::DynamicMessageFactory(const DynamicMessageFactory &)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1888298"></a>

## google::protobuf::DynamicMessageFactory::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/dynamic_message.h, строка 84 · prototype

```
DynamicMessageFactory & google::protobuf::DynamicMessageFactory::operator =(const DynamicMessageFactory &)
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1888299"></a>

## google::protobuf::DynamicMessageFactory::SetDelegateToGeneratedFactory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/dynamic_message.h, строка 94 · function

```
void google::protobuf::DynamicMessageFactory::SetDelegateToGeneratedFactory(bool enable)
```

Выполняет присваивание delegate_to_generated_factory_ из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–96

```
95 Записывает в delegate_to_generated_factory_ значение enable
```

<a id="sym-1888300"></a>

## google::protobuf::DynamicMessageFactory::GetPrototype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/dynamic_message.h, строка 115 · prototype

```
const Message * google::protobuf::DynamicMessageFactory::GetPrototype(const Descriptor * type)
```

Комментарий исходника

```
Given a Descriptor, constructs the default (prototype) Message of that
type.  You can then call that message's New() method to construct a
mutable message of that type.

Calling this method twice with the same Descriptor returns the same
object.  The returned object remains property of the factory and will
be destroyed when the factory is destroyed.  Also, any objects created
by calling the prototype's New() method share some data with the
prototype, so these must be destroyed before the DynamicMessageFactory
is destroyed.

The given descriptor must be non-null and outlive the returned message, and
hence must outlive the DynamicMessageFactory.

The method is thread-safe.
```

<a id="sym-1888301"></a>

## google::protobuf::DynamicMessageFactory::GetPrototypeNoLock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/dynamic_message.h, строка 126 · prototype

```
const Message * google::protobuf::DynamicMessageFactory::GetPrototypeNoLock(const Descriptor * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888302"></a>

## google::protobuf::DynamicMapSorter::Sort

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/dynamic_message.h, строка 132 · function

```
std::vector<const Message * > google::protobuf::DynamicMapSorter::Sort(const Message & message,int map_size,const Reflection * reflection,const FieldDescriptor * field)
```

AST · строки 132–155

```
135 Объявляет — std::vector<const Message*> result;
136 Вызывает result.reserve(map_size)
137 Объявляет — RepeatedFieldRef<Message> map_field = reflection->GetRepeatedFieldRef<Message>(message, field);
139 Цикл — for (auto it = map_field.begin(); it != map_field.end(); ++it)
140   Вызывает result.push_back(&*it)
142 Объявляет — MapEntryMessageComparator comparator(field->message_type());
143 Вызывает std::stable_sort(result.begin(), result.end(), comparator)
145 Ветка препроцессора — #ifndef NDEBUG
146   Цикл — for (size_t j = 1; j < static_cast<size_t>(map_size); ++j)
147     Если (!comparator(result[j - 1], result[j]))
148       Операция — ABSL_LOG(ERROR) << (comparator(result[j], result[j - 1]) ? "internal error in map key sorting" : "map keys are not unique")
154 Возвращает result
```

<a id="sym-1888303"></a>

## google::protobuf::DynamicMapSorter::MapEntryMessageComparator::MapEntryMessageComparator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/dynamic_message.h, строка 160 · function

```
google::protobuf::DynamicMapSorter::MapEntryMessageComparator::MapEntryMessageComparator(const Descriptor * descriptor)
```

AST · строки 160–161

```
161 Инициализирует — : field_(descriptor->field(0))
161 Пустое тело функции.
```

<a id="sym-1888304"></a>

## google::protobuf::DynamicMapSorter::MapEntryMessageComparator::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/dynamic_message.h, строка 163 · function

```
bool google::protobuf::DynamicMapSorter::MapEntryMessageComparator::operator ()(const Message * a,const Message * b)
```

AST · строки 163–200

```
164 Объявляет — const Reflection* reflection = a->GetReflection();
165 Выбор ветви — switch (field_->cpp_type())
166   Ветка FieldDescriptor::CPPTYPE_BOOL
167     Объявляет — bool first = reflection->GetBool(*a, field_);
168     Объявляет — bool second = reflection->GetBool(*b, field_);
169     Возвращает first < second
171   Ветка FieldDescriptor::CPPTYPE_INT32
172     Объявляет — int32_t first = reflection->GetInt32(*a, field_);
173     Объявляет — int32_t second = reflection->GetInt32(*b, field_);
174     Возвращает first < second
176   Ветка FieldDescriptor::CPPTYPE_INT64
177     Объявляет — int64_t first = reflection->GetInt64(*a, field_);
178     Объявляет — int64_t second = reflection->GetInt64(*b, field_);
179     Возвращает first < second
181   Ветка FieldDescriptor::CPPTYPE_UINT32
182     Объявляет — uint32_t first = reflection->GetUInt32(*a, field_);
183     Объявляет — uint32_t second = reflection->GetUInt32(*b, field_);
184     Возвращает first < second
186   Ветка FieldDescriptor::CPPTYPE_UINT64
187     Объявляет — uint64_t first = reflection->GetUInt64(*a, field_);
188     Объявляет — uint64_t second = reflection->GetUInt64(*b, field_);
189     Возвращает first < second
191   Ветка FieldDescriptor::CPPTYPE_STRING
192     Объявляет — std::string first = reflection->GetString(*a, field_);
193     Объявляет — std::string second = reflection->GetString(*b, field_);
194     Возвращает first < second
196   Ветка default
197     Операция — ABSL_DLOG(FATAL) << "Invalid key for map field."
198     Возвращает true
```

<a id="sym-1888305"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 44 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1888306"></a>

## google::protobuf::Empty::Empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 76 · function

```
google::protobuf::Empty::Empty()
```

AST · строки 76–76

```
76 Инициализирует — : Empty(nullptr)
76 Пустое тело функции.
```

<a id="sym-1888307"></a>

## google::protobuf::Empty::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 79 · function

```
void google::protobuf::Empty::operator delete(Empty * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 79–82

```
80 Вызывает SharedDtor(*msg)
81 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(Empty))
```

<a id="sym-1888308"></a>

## google::protobuf::Empty::Empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 86 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::Empty::Empty(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888309"></a>

## google::protobuf::Empty::Empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 88 · function

```
google::protobuf::Empty::Empty(const Empty & from)
```

AST · строки 88–88

```
88 Инициализирует — : Empty(nullptr, from)
88 Пустое тело функции.
```

<a id="sym-1888310"></a>

## google::protobuf::Empty::Empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 89 · function

```
google::protobuf::Empty::Empty(Empty && from)
```

AST · строки 89–90

```
90 Инициализирует — : Empty(nullptr, std::move(from))
90 Пустое тело функции.
```

<a id="sym-1888311"></a>

## google::protobuf::Empty::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 91 · function

```
Empty & google::protobuf::Empty::operator =(const Empty & from)
```

Границы Ctags · строки 91–94

```
92 Вызывает CopyFrom(from)
93 Возвращает *this
```

<a id="sym-1888312"></a>

## google::protobuf::Empty::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 95 · function

```
Empty & google::protobuf::Empty::operator =(Empty && from)
```

Границы Ctags · строки 95–103

```
96 Если (this == &from)
96   Возвращает *this
97 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
98   Вызывает InternalSwap(&from)
99 Иначе
100   Вызывает CopyFrom(from)
102 Возвращает *this
```

<a id="sym-1888313"></a>

## google::protobuf::Empty::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 105 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::Empty::unknown_fields() const
```

Границы Ctags · строки 105–108

```
107 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1888314"></a>

## google::protobuf::Empty::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 109 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::Empty::mutable_unknown_fields()
```

AST · строки 109–112

```
111 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1888315"></a>

## google::protobuf::Empty::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 114 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Empty::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает GetDescriptor()
```

<a id="sym-1888316"></a>

## google::protobuf::Empty::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 117 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Empty::GetDescriptor()
```

AST · строки 117–119

```
118 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1888317"></a>

## google::protobuf::Empty::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 120 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::Empty::GetReflection()
```

AST · строки 120–122

```
121 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1888318"></a>

## google::protobuf::Empty::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 123 · function

```
const Empty & google::protobuf::Empty::default_instance()
```

Границы Ctags · строки 123–126

```
124 Возвращает *reinterpret_cast<const Empty*>( &_Empty_default_instance_)
```

<a id="sym-1888319"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 128 · function

```
void google::protobuf::swap(Empty & a,Empty & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает a.Swap(&b)
```

<a id="sym-1888320"></a>

## google::protobuf::Empty::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 129 · function

```
void google::protobuf::Empty::Swap(Empty * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 129–136

```
130 Если (other == this)
130   Завершает вызов без значения
131 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
132   Вызывает InternalSwap(other)
133 Иначе
134   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1888321"></a>

## google::protobuf::Empty::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 137 · function

```
void google::protobuf::Empty::UnsafeArenaSwap(Empty * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 137–141

```
138 Если (other == this)
138   Завершает вызов без значения
139 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
140 Вызывает InternalSwap(other)
```

<a id="sym-1888322"></a>

## google::protobuf::Empty::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 145 · function

```
Empty * PROTOBUF_NONNULL google::protobuf::Empty::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 145–147

```
146 Возвращает ::google::protobuf::internal::ZeroFieldsBase::DefaultConstruct<Empty>(arena)
```

<a id="sym-1888323"></a>

## google::protobuf::Empty::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 149 · function

```
void google::protobuf::Empty::CopyFrom(const Empty & from)
```

AST · строки 149–151

```
150 Вызывает ::google::protobuf::internal::ZeroFieldsBase::CopyImpl(*this, from)
```

<a id="sym-1888324"></a>

## google::protobuf::Empty::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 153 · function

```
void google::protobuf::Empty::MergeFrom(const Empty & from)
```

AST · строки 153–155

```
154 Вызывает ::google::protobuf::internal::ZeroFieldsBase::MergeImpl(*this, from)
```

<a id="sym-1888325"></a>

## google::protobuf::Empty::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 158 · function

```
bool google::protobuf::Empty::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–160

```
159 Возвращает true
```

<a id="sym-1888326"></a>

## google::protobuf::Empty::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 164 · function

```
::absl::string_view google::protobuf::Empty::FullMessageName()
```

AST · строки 164–164

```
164 Возвращает "google.protobuf.Empty"
```

<a id="sym-1888327"></a>

## google::protobuf::Empty::Empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 167 · prototype

```
google::protobuf::Empty::Empty(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888328"></a>

## google::protobuf::Empty::Empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 168 · prototype

```
google::protobuf::Empty::Empty(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Empty & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888329"></a>

## google::protobuf::Empty::Empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 169 · function

```
google::protobuf::Empty::Empty(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,Empty && from)
```

Границы Ctags · строки 169–173

```
172 Записывает в *this значение ::std::move(from)
```

<a id="sym-1888330"></a>

## google::protobuf::Empty::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 174 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::Empty::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888331"></a>

## google::protobuf::Empty::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 175 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::Empty::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888332"></a>

## google::protobuf::Empty::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 178 · prototype

```
auto google::protobuf::Empty::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888333"></a>

## google::protobuf::Empty::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 181 · prototype

```
auto google::protobuf::Empty::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888334"></a>

## google::protobuf::Empty::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 183 · prototype

```
::google::protobuf::Metadata google::protobuf::Empty::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888335"></a>

## google::protobuf::Empty::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 203 · prototype

```
google::protobuf::Empty::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888336"></a>

## google::protobuf::Empty::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 204 · prototype

```
google::protobuf::Empty::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888337"></a>

## google::protobuf::Empty::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/empty.pb.h, строка 207 · prototype

```
google::protobuf::Empty::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const Empty & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888338"></a>

## google::protobuf::internal::BSwap64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 26 · function

```
uint64_t google::protobuf::internal::BSwap64(uint64_t host_int)
```

AST · строки 26–41

```
27 Ветка препроцессора — #if defined(__GNUC__) || ABSL_HAVE_BUILTIN(__builtin_bswap64)
28   Возвращает __builtin_bswap64(host_int)
29   Ветка препроцессора — #elif defined(_MSC_VER)
30     Возвращает _byteswap_uint64(host_int)
31     Ветка препроцессора — #else
32       Возвращает (((host_int & uint64_t{0xFF}) << 56) | ((host_int & uint64_t{0xFF00}) << 40) | ((host_int & uint64_t{0xFF0000}) << 24) | ((host_int & uint64_t{0xFF000000}) << 8) | ((host_int & uint64_t{0xFF00000000}) >> 8) | ((host_int & uint64_t{0xFF0000000000}) >> 24) | ((host_int & uint64_t{0xFF000000000000}) >> 40) | ((host_int & uint64_t{0xFF00000000000000}) >> 56))
```

<a id="sym-1888339"></a>

## google::protobuf::internal::BSwap32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 43 · function

```
uint32_t google::protobuf::internal::BSwap32(uint32_t host_int)
```

AST · строки 43–54

```
44 Ветка препроцессора — #if defined(__GNUC__) || ABSL_HAVE_BUILTIN(__builtin_bswap32)
45   Возвращает __builtin_bswap32(host_int)
46   Ветка препроцессора — #elif defined(_MSC_VER)
47     Возвращает _byteswap_ulong(host_int)
48     Ветка препроцессора — #else
49       Возвращает (((host_int & uint32_t{0xFF}) << 24) | ((host_int & uint32_t{0xFF00}) << 8) | ((host_int & uint32_t{0xFF0000}) >> 8) | ((host_int & uint32_t{0xFF000000}) >> 24))
```

<a id="sym-1888340"></a>

## google::protobuf::internal::BSwap16

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 56 · function

```
uint16_t google::protobuf::internal::BSwap16(uint16_t host_int)
```

AST · строки 56–65

```
57 Ветка препроцессора — #if defined(__GNUC__) || ABSL_HAVE_BUILTIN(__builtin_bswap16)
58   Возвращает __builtin_bswap16(host_int)
59   Ветка препроцессора — #elif defined(_MSC_VER)
60     Возвращает _byteswap_ushort(host_int)
61     Ветка препроцессора — #else
62       Возвращает (((host_int & uint16_t{0xFF}) << 8) | ((host_int & uint16_t{0xFF00}) >> 8))
```

<a id="sym-1888341"></a>

## google::protobuf::internal::little_endian::FromHost

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 69 · function

```
uint16_t google::protobuf::internal::little_endian::FromHost(uint16_t value)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(ABSL_IS_BIG_ENDIAN)
71   Возвращает BSwap16(value)
72   Ветка препроцессора — #else
73     Возвращает value
```

<a id="sym-1888342"></a>

## google::protobuf::internal::little_endian::FromHost

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 77 · function

```
uint32_t google::protobuf::internal::little_endian::FromHost(uint32_t value)
```

AST · строки 77–83

```
78 Ветка препроцессора — #if defined(ABSL_IS_BIG_ENDIAN)
79   Возвращает BSwap32(value)
80   Ветка препроцессора — #else
81     Возвращает value
```

<a id="sym-1888343"></a>

## google::protobuf::internal::little_endian::FromHost

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 85 · function

```
uint64_t google::protobuf::internal::little_endian::FromHost(uint64_t value)
```

AST · строки 85–91

```
86 Ветка препроцессора — #if defined(ABSL_IS_BIG_ENDIAN)
87   Возвращает BSwap64(value)
88   Ветка препроцессора — #else
89     Возвращает value
```

<a id="sym-1888344"></a>

## google::protobuf::internal::little_endian::ToHost

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 93 · function

```
uint16_t google::protobuf::internal::little_endian::ToHost(uint16_t value)
```

AST · строки 93–99

```
94 Ветка препроцессора — #if defined(ABSL_IS_BIG_ENDIAN)
95   Возвращает BSwap16(value)
96   Ветка препроцессора — #else
97     Возвращает value
```

<a id="sym-1888345"></a>

## google::protobuf::internal::little_endian::ToHost

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 101 · function

```
uint32_t google::protobuf::internal::little_endian::ToHost(uint32_t value)
```

AST · строки 101–107

```
102 Ветка препроцессора — #if defined(ABSL_IS_BIG_ENDIAN)
103   Возвращает BSwap32(value)
104   Ветка препроцессора — #else
105     Возвращает value
```

<a id="sym-1888346"></a>

## google::protobuf::internal::little_endian::ToHost

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 109 · function

```
uint64_t google::protobuf::internal::little_endian::ToHost(uint64_t value)
```

AST · строки 109–115

```
110 Ветка препроцессора — #if defined(ABSL_IS_BIG_ENDIAN)
111   Возвращает BSwap64(value)
112   Ветка препроцессора — #else
113     Возвращает value
```

<a id="sym-1888347"></a>

## google::protobuf::internal::big_endian::FromHost

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 121 · function

```
uint16_t google::protobuf::internal::big_endian::FromHost(uint16_t value)
```

AST · строки 121–127

```
122 Ветка препроцессора — #if defined(ABSL_IS_BIG_ENDIAN)
123   Возвращает value
124   Ветка препроцессора — #else
125     Возвращает BSwap16(value)
```

<a id="sym-1888348"></a>

## google::protobuf::internal::big_endian::FromHost

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 129 · function

```
uint32_t google::protobuf::internal::big_endian::FromHost(uint32_t value)
```

AST · строки 129–135

```
130 Ветка препроцессора — #if defined(ABSL_IS_BIG_ENDIAN)
131   Возвращает value
132   Ветка препроцессора — #else
133     Возвращает BSwap32(value)
```

<a id="sym-1888349"></a>

## google::protobuf::internal::big_endian::FromHost

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 137 · function

```
uint64_t google::protobuf::internal::big_endian::FromHost(uint64_t value)
```

AST · строки 137–143

```
138 Ветка препроцессора — #if defined(ABSL_IS_BIG_ENDIAN)
139   Возвращает value
140   Ветка препроцессора — #else
141     Возвращает BSwap64(value)
```

<a id="sym-1888350"></a>

## google::protobuf::internal::big_endian::ToHost

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 145 · function

```
uint16_t google::protobuf::internal::big_endian::ToHost(uint16_t value)
```

AST · строки 145–151

```
146 Ветка препроцессора — #if defined(ABSL_IS_BIG_ENDIAN)
147   Возвращает value
148   Ветка препроцессора — #else
149     Возвращает BSwap16(value)
```

<a id="sym-1888351"></a>

## google::protobuf::internal::big_endian::ToHost

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 153 · function

```
uint32_t google::protobuf::internal::big_endian::ToHost(uint32_t value)
```

AST · строки 153–159

```
154 Ветка препроцессора — #if defined(ABSL_IS_BIG_ENDIAN)
155   Возвращает value
156   Ветка препроцессора — #else
157     Возвращает BSwap32(value)
```

<a id="sym-1888352"></a>

## google::protobuf::internal::big_endian::ToHost

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/endian.h, строка 161 · function

```
uint64_t google::protobuf::internal::big_endian::ToHost(uint64_t value)
```

AST · строки 161–167

```
162 Ветка препроцессора — #if defined(ABSL_IS_BIG_ENDIAN)
163   Возвращает value
164   Ветка препроцессора — #else
165     Возвращает BSwap64(value)
```

<a id="sym-1888353"></a>

## google::protobuf::internal::ExplicitlyConstructed::DefaultConstruct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/explicitly_constructed.h, строка 40 · function

```
void google::protobuf::internal::ExplicitlyConstructed::DefaultConstruct()
```

AST · строки 40–40

```
40 Операция — new (&union_) T()
```

<a id="sym-1888354"></a>

## google::protobuf::internal::ExplicitlyConstructed::Construct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/explicitly_constructed.h, строка 43 · function

```
void google::protobuf::internal::ExplicitlyConstructed::Construct(Args &&...args)
```

AST · строки 43–45

```
44 Операция — new (&union_) T(std::forward<Args>(args)...)
```

<a id="sym-1888355"></a>

## google::protobuf::internal::ExplicitlyConstructed::Destruct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/explicitly_constructed.h, строка 47 · function

```
void google::protobuf::internal::ExplicitlyConstructed::Destruct()
```

AST · строки 47–47

```
47 Вызывает get_mutable()->~T()
```

<a id="sym-1888356"></a>

## google::protobuf::internal::ExplicitlyConstructed::get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/explicitly_constructed.h, строка 49 · function

```
const T & google::protobuf::internal::ExplicitlyConstructed::get() const
```

Границы Ctags · строки 49–49

```
49 Возвращает reinterpret_cast<const T&>(union_)
```

<a id="sym-1888357"></a>

## google::protobuf::internal::ExplicitlyConstructed::get_mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/explicitly_constructed.h, строка 50 · function

```
T * google::protobuf::internal::ExplicitlyConstructed::get_mutable()
```

AST · строки 50–50

```
50 Возвращает reinterpret_cast<T*>(&union_)
```

<a id="sym-1888358"></a>

## google::protobuf::internal::InitializeLazyExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 73 · prototype

```
void google::protobuf::internal::InitializeLazyExtensionSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888359"></a>

## google::protobuf::internal::ExtensionInfo::ExtensionInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 109 · function

```
google::protobuf::internal::ExtensionInfo::ExtensionInfo()
```

AST · строки 109–109

```
109 Инициализирует — : enum_validity_check()
109 Пустое тело функции.
```

<a id="sym-1888360"></a>

## google::protobuf::internal::ExtensionInfo::ExtensionInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 110 · function

```
google::protobuf::internal::ExtensionInfo::ExtensionInfo(const MessageLite * extendee,int param_number,FieldType type_param,bool isrepeated,bool ispacked)
```

AST · строки 110–117

```
112 Инициализирует — : message(extendee), number(param_number), type(type_param), is_repeated(isrepeated), is_packed(ispacked), enum_validity_check()
117 Пустое тело функции.
```

<a id="sym-1888361"></a>

## google::protobuf::internal::ExtensionInfo::ExtensionInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 118 · function

```
google::protobuf::internal::ExtensionInfo::ExtensionInfo(const MessageLite * extendee,int param_number,FieldType type_param,bool isrepeated,bool ispacked,LazyEagerVerifyFnType verify_func,LazyAnnotation islazy=LazyAnnotation::kUndefined)
```

AST · строки 118–129

```
122 Инициализирует — : message(extendee), number(param_number), type(type_param), is_repeated(isrepeated), is_packed(ispacked), is_lazy(islazy), enum_validity_check(), lazy_eager_verify_func(verify_func)
129 Пустое тело функции.
```

<a id="sym-1888362"></a>

## google::protobuf::internal::ExtensionInfo::EnumValidityCheck::IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 144 · function

```
bool google::protobuf::internal::ExtensionInfo::EnumValidityCheck::IsValid(int value) const
```

AST · строки 144–148

```
145 Возвращает func != nullptr ? func(arg, value) : internal::ValidateEnum( value, static_cast<const uint32_t*>(arg))
```

<a id="sym-1888363"></a>

## google::protobuf::internal::GeneratedExtensionFinder::GeneratedExtensionFinder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 185 · function

```
google::protobuf::internal::GeneratedExtensionFinder::GeneratedExtensionFinder(const MessageLite * extendee)
```

AST · строки 185–186

```
186 Инициализирует — : extendee_(extendee)
186 Пустое тело функции.
```

<a id="sym-1888364"></a>

## google::protobuf::internal::GeneratedExtensionFinder::Find

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 189 · prototype

```
bool google::protobuf::internal::GeneratedExtensionFinder::Find(int number,ExtensionInfo * output)
```

Комментарий исходника

```
Returns true and fills in *output if found, otherwise returns false.
```

<a id="sym-1888365"></a>

## google::protobuf::internal::ExtensionSet::ExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 211 · function

```
google::protobuf::internal::ExtensionSet::ExtensionSet()
```

AST · строки 211–211

```
211 Инициализирует — : ExtensionSet(nullptr)
211 Пустое тело функции.
```

<a id="sym-1888366"></a>

## google::protobuf::internal::ExtensionSet::ExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 212 · prototype

```
google::protobuf::internal::ExtensionSet::ExtensionSet(const ExtensionSet & rhs)
```

Явное объявление · строки 212–212

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1888367"></a>

## google::protobuf::internal::ExtensionSet::ExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 215 · function

```
google::protobuf::internal::ExtensionSet::ExtensionSet(internal::InternalVisibility,Arena * arena)
```

AST · строки 215–216

```
216 Инициализирует — : ExtensionSet(arena)
216 Пустое тело функции.
```

<a id="sym-1888368"></a>

## google::protobuf::internal::ExtensionSet::ExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 220 · prototype

```
google::protobuf::internal::ExtensionSet::ExtensionSet(Arena * arena)
```

[Разбор связанной реализации](symbols-1889.md#sym-1888583)

Комментарий исходника

```
TODO: make constructor private, and migrate `ArenaInitialized`
to `InternalVisibility` overloaded constructor(s).
```

<a id="sym-1888369"></a>

## google::protobuf::internal::ExtensionSet::ExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 221 · function

```
google::protobuf::internal::ExtensionSet::ExtensionSet(ArenaInitialized,Arena * arena)
```

AST · строки 221–221

```
221 Инициализирует — : ExtensionSet(arena)
221 Пустое тело функции.
```

<a id="sym-1888370"></a>

## google::protobuf::internal::ExtensionSet::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 223 · prototype

```
ExtensionSet & google::protobuf::internal::ExtensionSet::operator =(const ExtensionSet &)
```

Явное объявление · строки 223–223

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1888371"></a>

## google::protobuf::internal::ExtensionSet::~ExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 224 · prototype

```
google::protobuf::internal::ExtensionSet::~ExtensionSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888372"></a>

## google::protobuf::internal::ExtensionSet::RegisterExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 231 · prototype

```
void google::protobuf::internal::ExtensionSet::RegisterExtension(const MessageLite * extendee,int number,FieldType type,bool is_repeated,bool is_packed)
```

Комментарий исходника

```
These are called at startup by protocol-compiler-generated code to
register known extensions.  The registrations are used by ParseField()
to look up extensions for parsed field numbers.  Note that dynamic parsing
does not use ParseField(); only protocol-compiler-generated parsing
methods do.
```

<a id="sym-1888373"></a>

## google::protobuf::internal::ExtensionSet::RegisterEnumExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 234 · prototype

```
void google::protobuf::internal::ExtensionSet::RegisterEnumExtension(const MessageLite * extendee,int number,FieldType type,bool is_repeated,bool is_packed,const uint32_t * validation_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888374"></a>

## google::protobuf::internal::ExtensionSet::RegisterMessageExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 238 · prototype

```
void google::protobuf::internal::ExtensionSet::RegisterMessageExtension(const MessageLite * extendee,int number,FieldType type,bool is_repeated,bool is_packed,const MessageLite * prototype,LazyEagerVerifyFnType verify_func,LazyAnnotation is_lazy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888375"></a>

## google::protobuf::internal::ExtensionSet::ShouldRegisterAtThisTime

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 254 · prototype

```
bool google::protobuf::internal::ExtensionSet::ShouldRegisterAtThisTime(std::initializer_list<WeakPrototypeRef> messages,bool is_preregistration)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888376"></a>

## google::protobuf::internal::ExtensionSet::AppendToList

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 263 · prototype

```
void google::protobuf::internal::ExtensionSet::AppendToList(const Descriptor * extendee,const DescriptorPool * pool,std::vector<const FieldDescriptor * > * output) const
```

Комментарий исходника

```
Add all fields which are currently present to the given vector.  This
is useful to implement Reflection::ListFields(). Descriptors are appended
in increasing tag order.
```

<a id="sym-1888377"></a>

## google::protobuf::internal::ExtensionSet::Has

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 296 · prototype

```
bool google::protobuf::internal::ExtensionSet::Has(int number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888378"></a>

## google::protobuf::internal::ExtensionSet::ExtensionSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 297 · prototype

```
int google::protobuf::internal::ExtensionSet::ExtensionSize(int number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888379"></a>

## google::protobuf::internal::ExtensionSet::NumExtensions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 298 · prototype

```
int google::protobuf::internal::ExtensionSet::NumExtensions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888380"></a>

## google::protobuf::internal::ExtensionSet::ExtensionType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 299 · prototype

```
FieldType google::protobuf::internal::ExtensionSet::ExtensionType(int number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888381"></a>

## google::protobuf::internal::ExtensionSet::ClearExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 300 · prototype

```
void google::protobuf::internal::ExtensionSet::ClearExtension(int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888382"></a>

## google::protobuf::internal::ExtensionSet::GetInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 304 · prototype

```
int32_t google::protobuf::internal::ExtensionSet::GetInt32(int number,int32_t default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888383"></a>

## google::protobuf::internal::ExtensionSet::GetInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 305 · prototype

```
int64_t google::protobuf::internal::ExtensionSet::GetInt64(int number,int64_t default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888384"></a>

## google::protobuf::internal::ExtensionSet::GetUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 306 · prototype

```
uint32_t google::protobuf::internal::ExtensionSet::GetUInt32(int number,uint32_t default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888385"></a>

## google::protobuf::internal::ExtensionSet::GetUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 307 · prototype

```
uint64_t google::protobuf::internal::ExtensionSet::GetUInt64(int number,uint64_t default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888386"></a>

## google::protobuf::internal::ExtensionSet::GetFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 308 · prototype

```
float google::protobuf::internal::ExtensionSet::GetFloat(int number,float default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888387"></a>

## google::protobuf::internal::ExtensionSet::GetDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 309 · prototype

```
double google::protobuf::internal::ExtensionSet::GetDouble(int number,double default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888388"></a>

## google::protobuf::internal::ExtensionSet::GetBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 310 · prototype

```
bool google::protobuf::internal::ExtensionSet::GetBool(int number,bool default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888389"></a>

## google::protobuf::internal::ExtensionSet::GetEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 311 · prototype

```
int google::protobuf::internal::ExtensionSet::GetEnum(int number,int default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888390"></a>

## google::protobuf::internal::ExtensionSet::GetString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 312 · prototype

```
const std::string & google::protobuf::internal::ExtensionSet::GetString(int number,const std::string & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888391"></a>

## google::protobuf::internal::ExtensionSet::GetMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 314 · prototype

```
const MessageLite & google::protobuf::internal::ExtensionSet::GetMessage(int number,const MessageLite & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888392"></a>

## google::protobuf::internal::ExtensionSet::GetMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 316 · prototype

```
const MessageLite & google::protobuf::internal::ExtensionSet::GetMessage(int number,const Descriptor * message_type,MessageFactory * factory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888393"></a>

## google::protobuf::internal::ExtensionSet::SetInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 323 · prototype

```
void google::protobuf::internal::ExtensionSet::SetInt32(int number,FieldType type,int32_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888394"></a>

## google::protobuf::internal::ExtensionSet::SetInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 324 · prototype

```
void google::protobuf::internal::ExtensionSet::SetInt64(int number,FieldType type,int64_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888395"></a>

## google::protobuf::internal::ExtensionSet::SetUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 325 · prototype

```
void google::protobuf::internal::ExtensionSet::SetUInt32(int number,FieldType type,uint32_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888396"></a>

## google::protobuf::internal::ExtensionSet::SetUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 326 · prototype

```
void google::protobuf::internal::ExtensionSet::SetUInt64(int number,FieldType type,uint64_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888397"></a>

## google::protobuf::internal::ExtensionSet::SetFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 327 · prototype

```
void google::protobuf::internal::ExtensionSet::SetFloat(int number,FieldType type,float value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888398"></a>

## google::protobuf::internal::ExtensionSet::SetDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 328 · prototype

```
void google::protobuf::internal::ExtensionSet::SetDouble(int number,FieldType type,double value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888399"></a>

## google::protobuf::internal::ExtensionSet::SetBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 329 · prototype

```
void google::protobuf::internal::ExtensionSet::SetBool(int number,FieldType type,bool value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888400"></a>

## google::protobuf::internal::ExtensionSet::SetEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 330 · prototype

```
void google::protobuf::internal::ExtensionSet::SetEnum(int number,FieldType type,int value,desc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 131](symbols-1889.md#sym-1888657)

<a id="sym-1888401"></a>

## google::protobuf::internal::ExtensionSet::SetString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 331 · prototype

```
void google::protobuf::internal::ExtensionSet::SetString(int number,FieldType type,std::string value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888402"></a>

## google::protobuf::internal::ExtensionSet::MutableString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 332 · prototype

```
std::string * google::protobuf::internal::ExtensionSet::MutableString(int number,FieldType type,desc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1142](symbols-1889.md#sym-1888584)

<a id="sym-1888403"></a>

## google::protobuf::internal::ExtensionSet::MutableMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 333 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::MutableMessage(int number,FieldType type,const MessageLite & prototype,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888404"></a>

## google::protobuf::internal::ExtensionSet::MutableMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 335 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::MutableMessage(const FieldDescriptor * descriptor,MessageFactory * factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888405"></a>

## google::protobuf::internal::ExtensionSet::SetAllocatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 340 · prototype

```
void google::protobuf::internal::ExtensionSet::SetAllocatedMessage(int number,FieldType type,const FieldDescriptor * descriptor,MessageLite * message)
```

Комментарий исходника

```
Adds the given message to the ExtensionSet, taking ownership of the
message object. Existing message with the same number will be deleted.
If "message" is nullptr, this is equivalent to "ClearExtension(number)".
```

<a id="sym-1888406"></a>

## google::protobuf::internal::ExtensionSet::UnsafeArenaSetAllocatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 343 · prototype

```
void google::protobuf::internal::ExtensionSet::UnsafeArenaSetAllocatedMessage(int number,FieldType type,const FieldDescriptor * descriptor,MessageLite * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888407"></a>

## google::protobuf::internal::ExtensionSet::ReleaseMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 346 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::ReleaseMessage(int number,const MessageLite & prototype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888408"></a>

## google::protobuf::internal::ExtensionSet::UnsafeArenaReleaseMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 348 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::UnsafeArenaReleaseMessage(int number,const MessageLite & prototype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888409"></a>

## google::protobuf::internal::ExtensionSet::ReleaseMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 351 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::ReleaseMessage(const FieldDescriptor * descriptor,MessageFactory * factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888410"></a>

## google::protobuf::internal::ExtensionSet::UnsafeArenaReleaseMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 353 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::UnsafeArenaReleaseMessage(const FieldDescriptor * descriptor,MessageFactory * factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888411"></a>

## google::protobuf::internal::ExtensionSet::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 356 · function

```
Arena * google::protobuf::internal::ExtensionSet::GetArena() const
```

AST · строки 356–356

```
356 Возвращает arena_
```

<a id="sym-1888412"></a>

## google::protobuf::internal::ExtensionSet::GetRawRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 363 · prototype

```
const void * google::protobuf::internal::ExtensionSet::GetRawRepeatedField(int number,const void * default_value) const
```

Комментарий исходника

```
Fetches a RepeatedField extension by number; returns |default_value|
if no such extension exists. User should not touch this directly; it is
used by the GetRepeatedExtension() method.
```

<a id="sym-1888413"></a>

## google::protobuf::internal::ExtensionSet::MutableRawRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 367 · prototype

```
void * google::protobuf::internal::ExtensionSet::MutableRawRepeatedField(int number,FieldType field_type,bool packed,const FieldDescriptor * desc)
```

Комментарий исходника

```
Fetches a mutable version of a RepeatedField extension by number,
instantiating one if none exists. Similar to above, user should not use
this directly; it underlies MutableRepeatedExtension().
```

<a id="sym-1888414"></a>

## google::protobuf::internal::ExtensionSet::MutableRawRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 374 · prototype

```
void * google::protobuf::internal::ExtensionSet::MutableRawRepeatedField(int number)
```

Комментарий исходника

```
This is an overload of MutableRawRepeatedField to maintain compatibility
with old code using a previous API. This version of
MutableRawRepeatedField() will ABSL_CHECK-fail on a missing extension.
(E.g.: borg/clients/internal/proto1/proto2_reflection.cc.)
```

<a id="sym-1888415"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 376 · prototype

```
int32_t google::protobuf::internal::ExtensionSet::GetRepeatedInt32(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888416"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 377 · prototype

```
int64_t google::protobuf::internal::ExtensionSet::GetRepeatedInt64(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888417"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 378 · prototype

```
uint32_t google::protobuf::internal::ExtensionSet::GetRepeatedUInt32(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888418"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 379 · prototype

```
uint64_t google::protobuf::internal::ExtensionSet::GetRepeatedUInt64(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888419"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 380 · prototype

```
float google::protobuf::internal::ExtensionSet::GetRepeatedFloat(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888420"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 381 · prototype

```
double google::protobuf::internal::ExtensionSet::GetRepeatedDouble(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888421"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 382 · prototype

```
bool google::protobuf::internal::ExtensionSet::GetRepeatedBool(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888422"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 383 · prototype

```
int google::protobuf::internal::ExtensionSet::GetRepeatedEnum(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888423"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 384 · prototype

```
const std::string & google::protobuf::internal::ExtensionSet::GetRepeatedString(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888424"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 385 · prototype

```
const MessageLite & google::protobuf::internal::ExtensionSet::GetRepeatedMessage(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888425"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 387 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedInt32(int number,int index,int32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888426"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 388 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedInt64(int number,int index,int64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888427"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 389 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedUInt32(int number,int index,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888428"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 390 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedUInt64(int number,int index,uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888429"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 391 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedFloat(int number,int index,float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888430"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 392 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedDouble(int number,int index,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888431"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 393 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedBool(int number,int index,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888432"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 394 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedEnum(int number,int index,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888433"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 395 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedString(int number,int index,std::string value)
```

[Разбор связанной реализации](symbols-1889.md#sym-1888585)

<a id="sym-1888434"></a>

## google::protobuf::internal::ExtensionSet::MutableRepeatedString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 396 · prototype

```
std::string * google::protobuf::internal::ExtensionSet::MutableRepeatedString(int number,int index)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1146](symbols-1889.md#sym-1888585)

<a id="sym-1888435"></a>

## google::protobuf::internal::ExtensionSet::MutableRepeatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 397 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::MutableRepeatedMessage(int number,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888436"></a>

## google::protobuf::internal::ExtensionSet::AddInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 400 · prototype

```
void google::protobuf::internal::ExtensionSet::AddInt32(int number,FieldType type,bool packed,int32_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888437"></a>

## google::protobuf::internal::ExtensionSet::AddInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 401 · prototype

```
void google::protobuf::internal::ExtensionSet::AddInt64(int number,FieldType type,bool packed,int64_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888438"></a>

## google::protobuf::internal::ExtensionSet::AddUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 402 · prototype

```
void google::protobuf::internal::ExtensionSet::AddUInt32(int number,FieldType type,bool packed,uint32_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888439"></a>

## google::protobuf::internal::ExtensionSet::AddUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 403 · prototype

```
void google::protobuf::internal::ExtensionSet::AddUInt64(int number,FieldType type,bool packed,uint64_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888440"></a>

## google::protobuf::internal::ExtensionSet::AddFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 404 · prototype

```
void google::protobuf::internal::ExtensionSet::AddFloat(int number,FieldType type,bool packed,float value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888441"></a>

## google::protobuf::internal::ExtensionSet::AddDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 405 · prototype

```
void google::protobuf::internal::ExtensionSet::AddDouble(int number,FieldType type,bool packed,double value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888442"></a>

## google::protobuf::internal::ExtensionSet::AddBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 406 · prototype

```
void google::protobuf::internal::ExtensionSet::AddBool(int number,FieldType type,bool packed,bool value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888443"></a>

## google::protobuf::internal::ExtensionSet::AddEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 407 · prototype

```
void google::protobuf::internal::ExtensionSet::AddEnum(int number,FieldType type,bool packed,int value,desc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 128](symbols-1889.md#sym-1888657)

<a id="sym-1888444"></a>

## google::protobuf::internal::ExtensionSet::AddString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 408 · prototype

```
void google::protobuf::internal::ExtensionSet::AddString(int number,FieldType type,std::string value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888445"></a>

## google::protobuf::internal::ExtensionSet::AddString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 409 · prototype

```
std::string * google::protobuf::internal::ExtensionSet::AddString(int number,FieldType type,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888446"></a>

## google::protobuf::internal::ExtensionSet::AddMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 410 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::AddMessage(int number,FieldType type,const MessageLite & prototype,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888447"></a>

## google::protobuf::internal::ExtensionSet::AddMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 412 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::AddMessage(const FieldDescriptor * descriptor,MessageFactory * factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888448"></a>

## google::protobuf::internal::ExtensionSet::AddAllocatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 414 · prototype

```
void google::protobuf::internal::ExtensionSet::AddAllocatedMessage(const FieldDescriptor * descriptor,MessageLite * new_entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888449"></a>

## google::protobuf::internal::ExtensionSet::UnsafeArenaAddAllocatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 416 · prototype

```
void google::protobuf::internal::ExtensionSet::UnsafeArenaAddAllocatedMessage(const FieldDescriptor * descriptor,MessageLite * new_entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888450"></a>

## google::protobuf::internal::ExtensionSet::RemoveLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 420 · prototype

```
void google::protobuf::internal::ExtensionSet::RemoveLast(int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888451"></a>

## google::protobuf::internal::ExtensionSet::ReleaseLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 421 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::ReleaseLast(int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888452"></a>

## google::protobuf::internal::ExtensionSet::UnsafeArenaReleaseLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 422 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::UnsafeArenaReleaseLast(int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888453"></a>

## google::protobuf::internal::ExtensionSet::SwapElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 423 · prototype

```
void google::protobuf::internal::ExtensionSet::SwapElements(int number,int index1,int index2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888454"></a>

## google::protobuf::internal::ExtensionSet::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 431 · prototype

```
void google::protobuf::internal::ExtensionSet::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888455"></a>

## google::protobuf::internal::ExtensionSet::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 432 · prototype

```
void google::protobuf::internal::ExtensionSet::MergeFrom(const MessageLite * extendee,const ExtensionSet & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888456"></a>

## google::protobuf::internal::ExtensionSet::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 433 · prototype

```
void google::protobuf::internal::ExtensionSet::Swap(const MessageLite * extendee,ExtensionSet * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888457"></a>

## google::protobuf::internal::ExtensionSet::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 434 · prototype

```
void google::protobuf::internal::ExtensionSet::InternalSwap(ExtensionSet * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888458"></a>

## google::protobuf::internal::ExtensionSet::SwapExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 435 · prototype

```
void google::protobuf::internal::ExtensionSet::SwapExtension(const MessageLite * extendee,ExtensionSet * other,int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888459"></a>

## google::protobuf::internal::ExtensionSet::UnsafeShallowSwapExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 437 · prototype

```
void google::protobuf::internal::ExtensionSet::UnsafeShallowSwapExtension(ExtensionSet * other,int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888460"></a>

## google::protobuf::internal::ExtensionSet::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 438 · prototype

```
bool google::protobuf::internal::ExtensionSet::IsInitialized(const MessageLite * extendee) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888461"></a>

## google::protobuf::internal::ExtensionSet::ParseField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 441 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseField(uint64_t tag,const char * ptr,const MessageLite * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

Комментарий исходника

```
Lite parser
```

<a id="sym-1888462"></a>

## google::protobuf::internal::ExtensionSet::ParseField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 446 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseField(uint64_t tag,const char * ptr,const Message * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

Комментарий исходника

```
Full parser
```

<a id="sym-1888463"></a>

## google::protobuf::internal::ExtensionSet::ParseMessageSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 450 · function

```
const char * google::protobuf::internal::ExtensionSet::ParseMessageSet(const char * ptr,const Msg * extendee,InternalMetadata * metadata,internal::ParseContext * ctx)
```

AST · строки 450–472

```
453 Цикл с условием — while (!ctx->Done(&ptr))
454   Объявляет — uint32_t tag;
455   Записывает в ptr значение ReadTag(ptr, &tag)
456   Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
457   Если (tag == WireFormatLite::kMessageSetItemStartTag)
458     Записывает в ptr значение ctx->ParseGroupInlined(ptr, tag, [&](const char* ptr) { return ParseMessageSetItem(ptr, extendee, metadata, ctx); })
461     Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
462   Иначе
463     Если (tag == 0 || (tag & 7) == 4)
464       Вызывает ctx->SetLastTag(tag)
465       Возвращает ptr
467     Записывает в ptr значение ParseField(tag, ptr, extendee, metadata, ctx)
468     Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
471 Возвращает ptr
```

<a id="sym-1888464"></a>

## google::protobuf::internal::ExtensionSet::ParseMessageSet::__anon0e23f7ac0202

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 458 · function

```
google::protobuf::internal::ExtensionSet::ParseMessageSet::__anon0e23f7ac0202(const char* ptr)
```

Лямбда AST · строки 458–460

```
458 Захват лямбды — [&]
459 Возвращает ParseMessageSetItem(ptr, extendee, metadata, ctx)
```

<a id="sym-1888465"></a>

## google::protobuf::internal::ExtensionSet::SerializeWithCachedSizes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 478 · function

```
void google::protobuf::internal::ExtensionSet::SerializeWithCachedSizes(const MessageLite * extendee,int start_field_number,int end_field_number,io::CodedOutputStream * output) const
```

AST · строки 478–484

```
481 Вызывает output->SetCur(_InternalSerialize(extendee, start_field_number, end_field_number, output->Cur(), output->EpsCopy()))
```

<a id="sym-1888466"></a>

## google::protobuf::internal::ExtensionSet::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 491 · function

```
uint8_t * google::protobuf::internal::ExtensionSet::_InternalSerialize(const MessageLite * extendee,int start_field_number,int end_field_number,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

AST · строки 491–501

```
495 Если (flat_size_ == 0)
496   Вызывает assert(!is_large())
497   Возвращает target
499 Возвращает _InternalSerializeImpl(extendee, start_field_number, end_field_number, target, stream)
```

<a id="sym-1888467"></a>

## google::protobuf::internal::ExtensionSet::_InternalSerializeAll

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 504 · function

```
uint8_t * google::protobuf::internal::ExtensionSet::_InternalSerializeAll(const MessageLite * extendee,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

AST · строки 504–511

```
506 Если (flat_size_ == 0)
507   Вызывает assert(!is_large())
508   Возвращает target
510 Возвращает _InternalSerializeAllImpl(extendee, target, stream)
```

<a id="sym-1888468"></a>

## google::protobuf::internal::ExtensionSet::SerializeMessageSetWithCachedSizes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 514 · function

```
void google::protobuf::internal::ExtensionSet::SerializeMessageSetWithCachedSizes(const MessageLite * extendee,io::CodedOutputStream * output) const
```

AST · строки 514–518

```
516 Вызывает output->SetCur(InternalSerializeMessageSetWithCachedSizesToArray( extendee, output->Cur(), output->EpsCopy()))
```

<a id="sym-1888469"></a>

## google::protobuf::internal::ExtensionSet::InternalSerializeMessageSetWithCachedSizesToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 519 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::InternalSerializeMessageSetWithCachedSizesToArray(const MessageLite * extendee,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888470"></a>

## google::protobuf::internal::ExtensionSet::SerializeWithCachedSizesToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 526 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::SerializeWithCachedSizesToArray(int start_field_number,int end_field_number,uint8_t * target) const
```

Комментарий исходника

```
For backward-compatibility, versions of two of the above methods that
serialize deterministically iff SetDefaultSerializationDeterministic()
has been called.
```

<a id="sym-1888471"></a>

## google::protobuf::internal::ExtensionSet::SerializeMessageSetWithCachedSizesToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 529 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::SerializeMessageSetWithCachedSizesToArray(const MessageLite * extendee,uint8_t * target) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888472"></a>

## google::protobuf::internal::ExtensionSet::ByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 533 · prototype

```
size_t google::protobuf::internal::ExtensionSet::ByteSize() const
```

Комментарий исходника

```
Returns the total serialized size of all the extensions.
```

<a id="sym-1888473"></a>

## google::protobuf::internal::ExtensionSet::MessageSetByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 536 · prototype

```
size_t google::protobuf::internal::ExtensionSet::MessageSetByteSize() const
```

Комментарий исходника

```
Like ByteSize() but uses MessageSet format.
```

<a id="sym-1888474"></a>

## google::protobuf::internal::ExtensionSet::SpaceUsedExcludingSelfLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 545 · prototype

```
size_t google::protobuf::internal::ExtensionSet::SpaceUsedExcludingSelfLong() const
```

Комментарий исходника

```
Returns (an estimate of) the total number of bytes used for storing the
extensions in memory, excluding sizeof(*this).  If the ExtensionSet is
for a lite message (and thus possibly contains lite messages), the results
are undefined (might work, might crash, might corrupt data, might not even
be linked in).  It's up to the protocol compiler to avoid calling this on
such ExtensionSets (easy enough since lite messages don't implement
SpaceUsed()).
```

<a id="sym-1888475"></a>

## google::protobuf::internal::ExtensionSet::SpaceUsedExcludingSelf

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 552 · prototype

```
int google::protobuf::internal::ExtensionSet::SpaceUsedExcludingSelf() const
```

Комментарий исходника

```
This method just calls SpaceUsedExcludingSelfLong() but it can not be
inlined because the definition of SpaceUsedExcludingSelfLong() is not
included in lite runtime and when an inline method refers to it MSVC
will complain about unresolved symbols when building the lite runtime
as .dll.
```

<a id="sym-1888476"></a>

## google::protobuf::internal::ExtensionSet::InternalGetArenaOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 554 · function

```
size_t google::protobuf::internal::ExtensionSet::InternalGetArenaOffset(internal::InternalVisibility)
```

Возвращает результат PROTOBUF_FIELD_OFFSET с аргументами ExtensionSet, arena_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–556

```
555 Возвращает PROTOBUF_FIELD_OFFSET(ExtensionSet, arena_)
```

<a id="sym-1888477"></a>

## google::protobuf::internal::ExtensionSet::FieldTypeIsPointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 579 · prototype

```
bool google::protobuf::internal::ExtensionSet::FieldTypeIsPointer(FieldType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888478"></a>

## google::protobuf::internal::ExtensionSet::GetRefInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 581 · prototype

```
const int32_t & google::protobuf::internal::ExtensionSet::GetRefInt32(int number,const int32_t & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888479"></a>

## google::protobuf::internal::ExtensionSet::GetRefInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 582 · prototype

```
const int64_t & google::protobuf::internal::ExtensionSet::GetRefInt64(int number,const int64_t & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888480"></a>

## google::protobuf::internal::ExtensionSet::GetRefUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 583 · prototype

```
const uint32_t & google::protobuf::internal::ExtensionSet::GetRefUInt32(int number,const uint32_t & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888481"></a>

## google::protobuf::internal::ExtensionSet::GetRefUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 584 · prototype

```
const uint64_t & google::protobuf::internal::ExtensionSet::GetRefUInt64(int number,const uint64_t & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888482"></a>

## google::protobuf::internal::ExtensionSet::GetRefFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 585 · prototype

```
const float & google::protobuf::internal::ExtensionSet::GetRefFloat(int number,const float & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888483"></a>

## google::protobuf::internal::ExtensionSet::GetRefDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 586 · prototype

```
const double & google::protobuf::internal::ExtensionSet::GetRefDouble(int number,const double & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888484"></a>

## google::protobuf::internal::ExtensionSet::GetRefBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 587 · prototype

```
const bool & google::protobuf::internal::ExtensionSet::GetRefBool(int number,const bool & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888485"></a>

## google::protobuf::internal::ExtensionSet::GetRefEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 588 · prototype

```
const int & google::protobuf::internal::ExtensionSet::GetRefEnum(int number,const int & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888486"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 589 · prototype

```
const int32_t & google::protobuf::internal::ExtensionSet::GetRefRepeatedInt32(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888487"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 590 · prototype

```
const int64_t & google::protobuf::internal::ExtensionSet::GetRefRepeatedInt64(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888488"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 591 · prototype

```
const uint32_t & google::protobuf::internal::ExtensionSet::GetRefRepeatedUInt32(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888489"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 592 · prototype

```
const uint64_t & google::protobuf::internal::ExtensionSet::GetRefRepeatedUInt64(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888490"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 593 · prototype

```
const float & google::protobuf::internal::ExtensionSet::GetRefRepeatedFloat(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888491"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 594 · prototype

```
const double & google::protobuf::internal::ExtensionSet::GetRefRepeatedDouble(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888492"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 595 · prototype

```
const bool & google::protobuf::internal::ExtensionSet::GetRefRepeatedBool(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888493"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 596 · prototype

```
const int & google::protobuf::internal::ExtensionSet::GetRefRepeatedEnum(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888494"></a>

## google::protobuf::internal::ExtensionSet::GetMessageByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 598 · prototype

```
size_t google::protobuf::internal::ExtensionSet::GetMessageByteSizeLong(int number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888495"></a>

## google::protobuf::internal::ExtensionSet::InternalSerializeMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 599 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::InternalSerializeMessage(int number,const MessageLite * prototype,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888496"></a>

## google::protobuf::internal::ExtensionSet::_InternalSerializeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 604 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::_InternalSerializeImpl(const MessageLite * extendee,int start_field_number,int end_field_number,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Комментарий исходника

```
Implementation of _InternalSerialize for non-empty map_.
```

<a id="sym-1888497"></a>

## google::protobuf::internal::ExtensionSet::_InternalSerializeAllImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 609 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::_InternalSerializeAllImpl(const MessageLite * extendee,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Комментарий исходника

```
Implementation of _InternalSerializeAll for non-empty map_.
```

<a id="sym-1888498"></a>

## google::protobuf::internal::ExtensionSet::_InternalSerializeImplLarge

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 615 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::_InternalSerializeImplLarge(const MessageLite * extendee,int start_field_number,int end_field_number,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Комментарий исходника

```
Implementation of _InternalSerialize for large map_.
Extracted as a separate method to avoid inlining and to reuse in
_InternalSerializeAllImpl.
```

<a id="sym-1888499"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::LazyMessageExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 622 · prototype

```
google::protobuf::internal::ExtensionSet::LazyMessageExtension::LazyMessageExtension()
```

Явное объявление · строки 622–622

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1888500"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::LazyMessageExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 623 · prototype

```
google::protobuf::internal::ExtensionSet::LazyMessageExtension::LazyMessageExtension(const LazyMessageExtension &)
```

Явное объявление · строки 623–623

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1888501"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 624 · prototype

```
LazyMessageExtension & google::protobuf::internal::ExtensionSet::LazyMessageExtension::operator =(const LazyMessageExtension &)
```

Явное объявление · строки 624–624

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1888502"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::~LazyMessageExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 625 · prototype

```
google::protobuf::internal::ExtensionSet::LazyMessageExtension::~LazyMessageExtension()
```

Явное объявление · строки 625–625

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1888503"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::Clone

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 627 · prototype

```
LazyMessageExtension * google::protobuf::internal::ExtensionSet::LazyMessageExtension::Clone(Arena * arena,const LazyMessageExtension & other,Arena * other_arena) const
```

Явное объявление · строки 627–627

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888504"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::GetMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 630 · prototype

```
const MessageLite & google::protobuf::internal::ExtensionSet::LazyMessageExtension::GetMessage(const MessageLite & prototype,Arena * arena) const
```

Явное объявление · строки 630–630

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888505"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::GetMessageIgnoreUnparsed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 632 · prototype

```
const MessageLite & google::protobuf::internal::ExtensionSet::LazyMessageExtension::GetMessageIgnoreUnparsed(const MessageLite & prototype,Arena * arena) const
```

Явное объявление · строки 632–632

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888506"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::MutableMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 634 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::LazyMessageExtension::MutableMessage(const MessageLite & prototype,Arena * arena)
```

Явное объявление · строки 634–634

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888507"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::SetAllocatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 636 · prototype

```
void google::protobuf::internal::ExtensionSet::LazyMessageExtension::SetAllocatedMessage(MessageLite * message,Arena * arena)
```

Явное объявление · строки 636–636

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888508"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnsafeArenaSetAllocatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 637 · prototype

```
void google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnsafeArenaSetAllocatedMessage(MessageLite * message,Arena * arena)
```

Явное объявление · строки 637–637

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888509"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::ReleaseMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 639 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::LazyMessageExtension::ReleaseMessage(const MessageLite & prototype,Arena * arena)
```

Явное объявление · строки 639–639

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888510"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnsafeArenaReleaseMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 641 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnsafeArenaReleaseMessage(const MessageLite & prototype,Arena * arena)
```

Явное объявление · строки 641–641

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888511"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 644 · prototype

```
bool google::protobuf::internal::ExtensionSet::LazyMessageExtension::IsInitialized(const MessageLite * prototype,Arena * arena) const
```

Явное объявление · строки 644–644

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888512"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::IsEagerSerializeSafe

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 646 · prototype

```
bool google::protobuf::internal::ExtensionSet::LazyMessageExtension::IsEagerSerializeSafe(const MessageLite * prototype,Arena * arena) const
```

Явное объявление · строки 646–646

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888513"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::ByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 649 · function

```
int google::protobuf::internal::ExtensionSet::LazyMessageExtension::ByteSize() const
```

AST · строки 649–652

```
651 Возвращает internal::ToIntSize(ByteSizeLong())
```

<a id="sym-1888514"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 653 · prototype

```
size_t google::protobuf::internal::ExtensionSet::LazyMessageExtension::ByteSizeLong() const
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888515"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::SpaceUsedLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 654 · prototype

```
size_t google::protobuf::internal::ExtensionSet::LazyMessageExtension::SpaceUsedLong() const
```

Явное объявление · строки 654–654

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888516"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnparsedSizeOrMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 656 · prototype

```
std::variant<size_t,const MessageLite * > google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnparsedSizeOrMessage() const
```

Явное объявление · строки 656–656

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888517"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 659 · prototype

```
void google::protobuf::internal::ExtensionSet::LazyMessageExtension::MergeFrom(const MessageLite * prototype,const LazyMessageExtension & other,Arena * arena,Arena * other_arena)
```

Явное объявление · строки 659–659

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888518"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::MergeFromMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 662 · prototype

```
void google::protobuf::internal::ExtensionSet::LazyMessageExtension::MergeFromMessage(const MessageLite & msg,Arena * arena)
```

Явное объявление · строки 662–662

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888519"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 663 · prototype

```
void google::protobuf::internal::ExtensionSet::LazyMessageExtension::Clear()
```

Явное объявление · строки 663–663

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888520"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::_InternalParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 665 · prototype

```
const char * google::protobuf::internal::ExtensionSet::LazyMessageExtension::_InternalParse(const MessageLite & prototype,Arena * arena,const char * ptr,ParseContext * ctx)
```

Явное объявление · строки 665–665

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888521"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::WriteMessageToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 668 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::LazyMessageExtension::WriteMessageToArray(const MessageLite * prototype,int number,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Явное объявление · строки 668–668

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1888522"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnusedKeyMethod

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 674 · prototype

```
void google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnusedKeyMethod()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888523"></a>

## google::protobuf::internal::ExtensionSet::MaybeCreateLazyExtensionImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 677 · prototype

```
LazyMessageExtension * google::protobuf::internal::ExtensionSet::MaybeCreateLazyExtensionImpl(Arena * arena)
```

Комментарий исходника

```
Give access to function defined below to see LazyMessageExtension.
```

<a id="sym-1888524"></a>

## google::protobuf::internal::ExtensionSet::MaybeCreateLazyExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 678 · function

```
LazyMessageExtension * google::protobuf::internal::ExtensionSet::MaybeCreateLazyExtension(Arena * arena)
```

AST · строки 678–681

```
679 Объявляет — auto* f = maybe_create_lazy_extension_.load(std::memory_order_relaxed);
680 Возвращает f != nullptr ? f(arena) : nullptr
```

<a id="sym-1888525"></a>

## google::protobuf::internal::ExtensionSet::TrivialAtomicInt::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 689 · function

```
int google::protobuf::internal::ExtensionSet::TrivialAtomicInt::operator ()() const
```

AST · строки 689–692

```
690 Возвращает reinterpret_cast<const AtomicT*>(int_)->load( std::memory_order_relaxed)
```

<a id="sym-1888526"></a>

## google::protobuf::internal::ExtensionSet::TrivialAtomicInt::set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 693 · function

```
void google::protobuf::internal::ExtensionSet::TrivialAtomicInt::set(int v)
```

AST · строки 693–695

```
694 Вызывает reinterpret_cast<AtomicT*>(int_)->store(v, std::memory_order_relaxed)
```

<a id="sym-1888527"></a>

## google::protobuf::internal::ExtensionSet::Extension::InternalSerializeFieldWithCachedSizesToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 704 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::Extension::InternalSerializeFieldWithCachedSizesToArray(const MessageLite * extendee,const ExtensionSet * extension_set,int number,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Комментарий исходника

```
Some helper methods for operations on a single Extension.
```

<a id="sym-1888528"></a>

## google::protobuf::internal::ExtensionSet::Extension::InternalSerializeMessageSetItemWithCachedSizesToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 707 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::Extension::InternalSerializeMessageSetItemWithCachedSizesToArray(const MessageLite * extendee,const ExtensionSet * extension_set,int number,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888529"></a>

## google::protobuf::internal::ExtensionSet::Extension::ByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 710 · prototype

```
size_t google::protobuf::internal::ExtensionSet::Extension::ByteSize(int number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888530"></a>

## google::protobuf::internal::ExtensionSet::Extension::MessageSetItemByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 711 · prototype

```
size_t google::protobuf::internal::ExtensionSet::Extension::MessageSetItemByteSize(int number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888531"></a>

## google::protobuf::internal::ExtensionSet::Extension::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 712 · prototype

```
void google::protobuf::internal::ExtensionSet::Extension::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888532"></a>

## google::protobuf::internal::ExtensionSet::Extension::GetSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 713 · prototype

```
int google::protobuf::internal::ExtensionSet::Extension::GetSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888533"></a>

## google::protobuf::internal::ExtensionSet::Extension::Free

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 714 · prototype

```
void google::protobuf::internal::ExtensionSet::Extension::Free()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888534"></a>

## google::protobuf::internal::ExtensionSet::Extension::SpaceUsedExcludingSelfLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 715 · prototype

```
size_t google::protobuf::internal::ExtensionSet::Extension::SpaceUsedExcludingSelfLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888535"></a>

## google::protobuf::internal::ExtensionSet::Extension::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 716 · prototype

```
bool google::protobuf::internal::ExtensionSet::Extension::IsInitialized(const ExtensionSet * ext_set,const MessageLite * extendee,int number,Arena * arena) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888536"></a>

## google::protobuf::internal::ExtensionSet::Extension::PrefetchPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 718 · function

```
const void * google::protobuf::internal::ExtensionSet::Extension::PrefetchPtr() const
```

AST · строки 718–723

```
719 Вызывает ABSL_DCHECK_EQ(is_pointer, is_repeated || FieldTypeIsPointer(type))
722 Возвращает is_pointer ? absl::bit_cast<const void*>(ptr) : this
```

<a id="sym-1888537"></a>

## google::protobuf::internal::ExtensionSet::FindOrNull

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 812 · prototype

```
const Extension * google::protobuf::internal::ExtensionSet::FindOrNull(int key) const
```

Комментарий исходника

```
Finds a key (if present) in the ExtensionSet.
```

<a id="sym-1888538"></a>

## google::protobuf::internal::ExtensionSet::FindOrNull

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 813 · prototype

```
Extension * google::protobuf::internal::ExtensionSet::FindOrNull(int key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888539"></a>

## google::protobuf::internal::ExtensionSet::FindOrNullInLargeMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 816 · prototype

```
const Extension * google::protobuf::internal::ExtensionSet::FindOrNullInLargeMap(int key) const
```

Комментарий исходника

```
Helper-functions that only inspect the LargeMap.
```

<a id="sym-1888540"></a>

## google::protobuf::internal::ExtensionSet::FindOrNullInLargeMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 817 · prototype

```
Extension * google::protobuf::internal::ExtensionSet::FindOrNullInLargeMap(int key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888541"></a>

## google::protobuf::internal::ExtensionSet::Insert

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 822 · prototype

```
std::pair<Extension *,bool> google::protobuf::internal::ExtensionSet::Insert(int key)
```

Комментарий исходника

```
Inserts a new (key, Extension) into the ExtensionSet (and returns true), or
finds the already-existing Extension for that key (returns false).
The Extension* will point to the new-or-found Extension.
```

<a id="sym-1888542"></a>

## google::protobuf::internal::ExtensionSet::InternalInsertIntoLargeMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 824 · prototype

```
std::pair<Extension *,bool> google::protobuf::internal::ExtensionSet::InternalInsertIntoLargeMap(int key)
```

Комментарий исходника

```
Same as insert for the large map.
```

<a id="sym-1888543"></a>

## google::protobuf::internal::ExtensionSet::GrowCapacity

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 828 · prototype

```
void google::protobuf::internal::ExtensionSet::GrowCapacity(size_t minimum_new_capacity)
```

Комментарий исходника

```
Grows the flat_capacity_.
If flat_capacity_ > kMaximumFlatCapacity, converts to LargeMap.
```

<a id="sym-1888544"></a>

## google::protobuf::internal::ExtensionSet::InternalReserveSmallCapacityFromEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 835 · prototype

```
void google::protobuf::internal::ExtensionSet::InternalReserveSmallCapacityFromEmpty(size_t minimum_new_capacity)
```

Комментарий исходника

```
Reserves capacity for the flat_capacity_ when the ExtensionSet is
IsCompletelyEmpty.
minimum_new_capacity must be <= kMaximumFlatCapacity.
```

<a id="sym-1888545"></a>

## google::protobuf::internal::ExtensionSet::is_large

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 837 · function

```
bool google::protobuf::internal::ExtensionSet::is_large() const
```

AST · строки 837–837

```
837 Возвращает static_cast<int16_t>(flat_size_) < 0
```

<a id="sym-1888546"></a>

## google::protobuf::internal::ExtensionSet::Erase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 840 · prototype

```
void google::protobuf::internal::ExtensionSet::Erase(int key)
```

Комментарий исходника

```
Removes a key from the ExtensionSet.
```

<a id="sym-1888547"></a>

## google::protobuf::internal::ExtensionSet::Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 844 · function

```
size_t google::protobuf::internal::ExtensionSet::Size() const
```

AST · строки 844–846

```
845 Возвращает ABSL_PREDICT_FALSE(is_large()) ? map_.large->size() : flat_size_
```

<a id="sym-1888548"></a>

## google::protobuf::internal::ExtensionSet::Prefetch::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 850 · function

```
void google::protobuf::internal::ExtensionSet::Prefetch::operator ()(const void * ptr) const
```

Передаёт управление absl::PrefetchToLocalCache с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 850–850

```
850 Вызывает absl::PrefetchToLocalCache(ptr)
```

<a id="sym-1888549"></a>

## google::protobuf::internal::ExtensionSet::PrefetchNta::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 853 · function

```
void google::protobuf::internal::ExtensionSet::PrefetchNta::operator ()(const void * ptr) const
```

Передаёт управление absl::PrefetchToLocalCacheNta с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 853–855

```
854 Вызывает absl::PrefetchToLocalCacheNta(ptr)
```

<a id="sym-1888550"></a>

## google::protobuf::internal::ExtensionSet::ForEachPrefetchImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 860 · function

```
void google::protobuf::internal::ExtensionSet::ForEachPrefetchImpl(Iterator it,Iterator end,KeyValueFunctor func,PrefetchFunctor prefetch_func)
```

AST · строки 860–879

```
865 Объявляет — constexpr int kPrefetchDistance = 16;
866 Объявляет — Iterator prefetch = it;
868 Цикл — for (int i = 0; prefetch != end && i < kPrefetchDistance; ++prefetch, ++i)
869   Вызывает prefetch_func(prefetch->second.PrefetchPtr())
873 Цикл — for (; prefetch != end; ++it, ++prefetch)
874   Вызывает func(it->first, it->second)
875   Вызывает prefetch_func(prefetch->second.PrefetchPtr())
878 Цикл — for (; it != end; ++it)
878   Вызывает func(it->first, it->second)
```

<a id="sym-1888551"></a>

## google::protobuf::internal::ExtensionSet::ForEach

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 887 · function

```
void google::protobuf::internal::ExtensionSet::ForEach(KeyValueFunctor func,PrefetchFunctor prefetch_func)
```

AST · строки 887–895

```
888 Если (ABSL_PREDICT_FALSE(is_large()))
889   Вызывает ForEachPrefetchImpl(map_.large->begin(), map_.large->end(), std::move(func), std::move(prefetch_func))
891   Завершает вызов без значения
893 Вызывает ForEachPrefetchImpl(flat_begin(), flat_end(), std::move(func), std::move(prefetch_func))
```

<a id="sym-1888552"></a>

## google::protobuf::internal::ExtensionSet::ForEach

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 898 · function

```
void google::protobuf::internal::ExtensionSet::ForEach(KeyValueFunctor func,PrefetchFunctor prefetch_func) const
```

AST · строки 898–906

```
899 Если (ABSL_PREDICT_FALSE(is_large()))
900   Вызывает ForEachPrefetchImpl(map_.large->begin(), map_.large->end(), std::move(func), std::move(prefetch_func))
902   Завершает вызов без значения
904 Вызывает ForEachPrefetchImpl(flat_begin(), flat_end(), std::move(func), std::move(prefetch_func))
```

<a id="sym-1888553"></a>

## google::protobuf::internal::ExtensionSet::ForEachNoPrefetch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 911 · function

```
void google::protobuf::internal::ExtensionSet::ForEachNoPrefetch(Iterator begin,Iterator end,KeyValueFunctor func)
```

AST · строки 911–914

```
913 Цикл — for (Iterator it = begin; it != end; ++it)
913   Вызывает func(it->first, it->second)
```

<a id="sym-1888554"></a>

## google::protobuf::internal::ExtensionSet::ForEachNoPrefetch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 918 · function

```
void google::protobuf::internal::ExtensionSet::ForEachNoPrefetch(KeyValueFunctor func)
```

AST · строки 918–925

```
919 Если (ABSL_PREDICT_FALSE(is_large()))
920   Вызывает ForEachNoPrefetch(map_.large->begin(), map_.large->end(), std::move(func))
922   Завершает вызов без значения
924 Вызывает ForEachNoPrefetch(flat_begin(), flat_end(), std::move(func))
```

<a id="sym-1888555"></a>

## google::protobuf::internal::ExtensionSet::ForEachNoPrefetch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 929 · function

```
void google::protobuf::internal::ExtensionSet::ForEachNoPrefetch(KeyValueFunctor func) const
```

AST · строки 929–936

```
930 Если (ABSL_PREDICT_FALSE(is_large()))
931   Вызывает ForEachNoPrefetch(map_.large->begin(), map_.large->end(), std::move(func))
933   Завершает вызов без значения
935 Вызывает ForEachNoPrefetch(flat_begin(), flat_end(), std::move(func))
```

<a id="sym-1888556"></a>

## google::protobuf::internal::ExtensionSet::IsCompletelyEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 939 · function

```
bool google::protobuf::internal::ExtensionSet::IsCompletelyEmpty() const
```

AST · строки 939–941

```
940 Возвращает flat_size_ == 0 && flat_capacity_ == 0
```

<a id="sym-1888557"></a>

## google::protobuf::internal::ExtensionSet::InternalMergeFromSmallToEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 949 · prototype

```
void google::protobuf::internal::ExtensionSet::InternalMergeFromSmallToEmpty(const MessageLite * extendee,const ExtensionSet & other)
```

Комментарий исходника

```
Implementation of MergeFrom into the empty ExtensionSet from a small
`other`.
This is used in all types of copy.
PRECONDITIONs:
1. `this.IsCompletelyEmpty()`.
2. `other` is small (!other.is_large()).
```

<a id="sym-1888558"></a>

## google::protobuf::internal::ExtensionSet::InternalMergeFromSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 952 · prototype

```
void google::protobuf::internal::ExtensionSet::InternalMergeFromSlow(const MessageLite * extendee,const ExtensionSet & other)
```

Комментарий исходника

```
Implementation of MergeFrom for general case.
```

<a id="sym-1888559"></a>

## google::protobuf::internal::ExtensionSet::InternalExtensionMergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 955 · prototype

```
void google::protobuf::internal::ExtensionSet::InternalExtensionMergeFrom(const MessageLite * extendee,int number,const Extension & other_extension,Arena * other_arena)
```

Комментарий исходника

```
Merges new or existing Extension from other_extension.
```

<a id="sym-1888560"></a>

## google::protobuf::internal::ExtensionSet::InternalExtensionMergeFromIntoUninitializedExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 959 · prototype

```
void google::protobuf::internal::ExtensionSet::InternalExtensionMergeFromIntoUninitializedExtension(Extension & dst_extension,const MessageLite * extendee,int number,const Extension & other_extension,Arena * other_arena)
```

Комментарий исходника

```
Merges newly created uninitialized Extension from other_extension.
```

<a id="sym-1888561"></a>

## google::protobuf::internal::ExtensionSet::is_packable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 963 · function

```
bool google::protobuf::internal::ExtensionSet::is_packable(WireFormatLite::WireType type)
```

AST · строки 963–980

```
964 Выбор ветви — switch (type)
965   Ветка WireFormatLite::WIRETYPE_VARINT
966   Ветка WireFormatLite::WIRETYPE_FIXED64
967   Ветка WireFormatLite::WIRETYPE_FIXED32
968     Возвращает true
969   Ветка WireFormatLite::WIRETYPE_LENGTH_DELIMITED
970   Ветка WireFormatLite::WIRETYPE_START_GROUP
971   Ветка WireFormatLite::WIRETYPE_END_GROUP
972     Возвращает false
978 Вызывает Unreachable()
979 Возвращает false
```

<a id="sym-1888562"></a>

## google::protobuf::internal::ExtensionSet::FindExtensionInfoFromTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 987 · function

```
bool google::protobuf::internal::ExtensionSet::FindExtensionInfoFromTag(uint32_t tag,ExtensionFinder * extension_finder,int * field_number,ExtensionInfo * extension,bool * was_packed_on_wire)
```

AST · строки 987–995

```
990 Записывает в *field_number значение WireFormatLite::GetTagFieldNumber(tag)
991 Объявляет — WireFormatLite::WireType wire_type = WireFormatLite::GetTagWireType(tag);
992 Возвращает FindExtensionInfoFromFieldNumber(wire_type, *field_number, extension_finder, extension, was_packed_on_wire)
```

<a id="sym-1888563"></a>

## google::protobuf::internal::ExtensionSet::FindExtensionInfoFromFieldNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1002 · function

```
bool google::protobuf::internal::ExtensionSet::FindExtensionInfoFromFieldNumber(int wire_type,int field_number,ExtensionFinder * extension_finder,ExtensionInfo * extension,bool * was_packed_on_wire) const
```

AST · строки 1002–1027

```
1006 Если (!extension_finder->Find(field_number, extension))
1007   Возвращает false
1010 Вызывает ABSL_DCHECK(extension->type > 0 && extension->type <= WireFormatLite::MAX_FIELD_TYPE)
1012 Объявляет — auto real_type = static_cast<WireFormatLite::FieldType>(extension->type);
1014 Объявляет — WireFormatLite::WireType expected_wire_type = WireFormatLite::WireTypeForFieldType(real_type);
1018 Записывает в *was_packed_on_wire значение false
1019 Если (extension->is_repeated && wire_type == WireFormatLite::WIRETYPE_LENGTH_DELIMITED && is_packable(expected_wire_type))
1022   Записывает в *was_packed_on_wire значение true
1023   Возвращает true
1026 Возвращает expected_wire_type == wire_type
```

<a id="sym-1888564"></a>

## google::protobuf::internal::ExtensionSet::GetPrototypeForLazyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1031 · prototype

```
const MessageLite * google::protobuf::internal::ExtensionSet::GetPrototypeForLazyMessage(const MessageLite * extendee,int number) const
```

Комментарий исходника

```
Find the prototype for a LazyMessage from the extension registry. Returns
null if the extension is not found.
```

<a id="sym-1888565"></a>

## google::protobuf::internal::ExtensionSet::HasLazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1035 · prototype

```
bool google::protobuf::internal::ExtensionSet::HasLazy(int number) const
```

Комментарий исходника

```
Returns true if extension is present and lazy.
```

<a id="sym-1888566"></a>

## google::protobuf::internal::ExtensionSet::MaybeNewExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1039 · prototype

```
bool google::protobuf::internal::ExtensionSet::MaybeNewExtension(int number,const FieldDescriptor * descriptor,Extension ** result)
```

Комментарий исходника

```
Gets the extension with the given number, creating it if it does not
already exist.  Returns true if the extension did not already exist.
```

<a id="sym-1888567"></a>

## google::protobuf::internal::ExtensionSet::MaybeNewRepeatedExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1044 · prototype

```
Extension * google::protobuf::internal::ExtensionSet::MaybeNewRepeatedExtension(const FieldDescriptor * descriptor)
```

Комментарий исходника

```
Gets the repeated extension for the given descriptor, creating it if
it does not exist.
```

<a id="sym-1888568"></a>

## google::protobuf::internal::ExtensionSet::FindExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1046 · function

```
bool google::protobuf::internal::ExtensionSet::FindExtension(int wire_type,uint32_t field,const MessageLite * extendee,const internal::ParseContext *,ExtensionInfo * extension,bool * was_packed_on_wire)
```

AST · строки 1046–1052

```
1049 Объявляет — GeneratedExtensionFinder finder(extendee);
1050 Возвращает FindExtensionInfoFromFieldNumber(wire_type, field, &finder, extension, was_packed_on_wire)
```

<a id="sym-1888569"></a>

## google::protobuf::internal::ExtensionSet::FindExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1053 · prototype

```
bool google::protobuf::internal::ExtensionSet::FindExtension(int wire_type,uint32_t field,const Message * extendee,const internal::ParseContext * ctx,ExtensionInfo * extension,bool * was_packed_on_wire)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888570"></a>

## google::protobuf::internal::ExtensionSet::ParseFieldMaybeLazily

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1058 · function

```
const char * google::protobuf::internal::ExtensionSet::ParseFieldMaybeLazily(uint64_t tag,const char * ptr,const MessageLite * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

Возвращает результат ParseField с аргументами tag, ptr, extendee, metadata, ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1058–1064

```
1063 Возвращает ParseField(tag, ptr, extendee, metadata, ctx)
```

<a id="sym-1888571"></a>

## google::protobuf::internal::ExtensionSet::ParseFieldMaybeLazily

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1065 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseFieldMaybeLazily(uint64_t tag,const char * ptr,const Message * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888572"></a>

## google::protobuf::internal::ExtensionSet::ParseMessageSetItem

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1069 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseMessageSetItem(const char * ptr,const MessageLite * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888573"></a>

## google::protobuf::internal::ExtensionSet::ParseMessageSetItem

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1072 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseMessageSetItem(const char * ptr,const Message * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888574"></a>

## google::protobuf::internal::ExtensionSet::ParseFieldWithExtensionInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1078 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseFieldWithExtensionInfo(int number,bool was_packed_on_wire,const ExtensionInfo & info,internal::InternalMetadata * metadata,const char * ptr,internal::ParseContext * ctx)
```

Комментарий исходника

```
Implemented in extension_set_inl.h to keep code out of the header file.
```

<a id="sym-1888575"></a>

## google::protobuf::internal::ExtensionSet::ParseMessageSetItemTmpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1084 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseMessageSetItemTmpl(const char * ptr,const Msg * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

[Разбор связанной реализации](symbols-1889.md#sym-1888658)

<a id="sym-1888576"></a>

## google::protobuf::internal::ExtensionSet::RepeatedMessage_SpaceUsedExcludingSelfLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1095 · prototype

```
size_t google::protobuf::internal::ExtensionSet::RepeatedMessage_SpaceUsedExcludingSelfLong(RepeatedPtrFieldBase * field)
```

Комментарий исходника

```
Defined in extension_set_heavy.cc.
```

<a id="sym-1888577"></a>

## google::protobuf::internal::ExtensionSet::flat_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1098 · function

```
KeyValue * google::protobuf::internal::ExtensionSet::flat_begin()
```

AST · строки 1098–1101

```
1099 Вызывает assert(!is_large())
1100 Возвращает map_.flat
```

<a id="sym-1888578"></a>

## google::protobuf::internal::ExtensionSet::flat_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1102 · function

```
const KeyValue * google::protobuf::internal::ExtensionSet::flat_begin() const
```

AST · строки 1102–1105

```
1103 Вызывает assert(!is_large())
1104 Возвращает map_.flat
```

<a id="sym-1888579"></a>

## google::protobuf::internal::ExtensionSet::flat_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1106 · function

```
KeyValue * google::protobuf::internal::ExtensionSet::flat_end()
```

AST · строки 1106–1109

```
1107 Вызывает assert(!is_large())
1108 Возвращает map_.flat + flat_size_
```

<a id="sym-1888580"></a>

## google::protobuf::internal::ExtensionSet::flat_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1110 · function

```
const KeyValue * google::protobuf::internal::ExtensionSet::flat_end() const
```

AST · строки 1110–1113

```
1111 Вызывает assert(!is_large())
1112 Возвращает map_.flat + flat_size_
```

<a id="sym-1888581"></a>

## google::protobuf::internal::ExtensionSet::AllocateFlatMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1115 · prototype

```
KeyValue * google::protobuf::internal::ExtensionSet::AllocateFlatMap(Arena * arena,uint16_t powerof2_flat_capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888582"></a>

## google::protobuf::internal::ExtensionSet::DeleteFlatMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1117 · prototype

```
void google::protobuf::internal::ExtensionSet::DeleteFlatMap(const KeyValue * flat,uint16_t flat_capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888583"></a>

## google::protobuf::internal::ExtensionSet::ExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1135 · function

```
google::protobuf::internal::ExtensionSet::ExtensionSet(Arena * arena)
```

AST · строки 1135–1136

```
1136 Инициализирует — : arena_(arena), flat_capacity_(0), flat_size_(0), map_{nullptr}
1136 Пустое тело функции.
```

<a id="sym-1888584"></a>

## google::protobuf::internal::ExtensionSet::SetString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1139 · function

```
void google::protobuf::internal::ExtensionSet::SetString(int number,FieldType type,std::string value,const FieldDescriptor * descriptor)
```

AST · строки 1139–1143

```
1142 Вызывает MutableString(number, type, descriptor)->assign(std::move(value))
```

<a id="sym-1888585"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1144 · function

```
void google::protobuf::internal::ExtensionSet::SetRepeatedString(int number,int index,std::string value)
```

AST · строки 1144–1147

```
1146 Вызывает MutableRepeatedString(number, index)->assign(std::move(value))
```

<a id="sym-1888586"></a>

## google::protobuf::internal::ExtensionSet::AddString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1148 · function

```
void google::protobuf::internal::ExtensionSet::AddString(int number,FieldType type,std::string value,const FieldDescriptor * descriptor)
```

AST · строки 1148–1152

```
1151 Вызывает AddString(number, type, descriptor)->assign(std::move(value))
```

<a id="sym-1888587"></a>

## google::protobuf::internal::PrimitiveTypeTraits::FromInitType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1220 · function

```
const ConstType & google::protobuf::internal::PrimitiveTypeTraits::FromInitType(const InitType & v)
```

Границы Ctags · строки 1220–1220

```
1220 Возвращает v
```

<a id="sym-1888588"></a>

## google::protobuf::internal::PrimitiveTypeTraits::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1224 · prototype

```
ConstType google::protobuf::internal::PrimitiveTypeTraits::Get(int number,const ExtensionSet & set,ConstType default_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888589"></a>

## google::protobuf::internal::PrimitiveTypeTraits::GetPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1227 · prototype

```
const ConstType * google::protobuf::internal::PrimitiveTypeTraits::GetPtr(int number,const ExtensionSet & set,const ConstType & default_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888590"></a>

## google::protobuf::internal::PrimitiveTypeTraits::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1229 · prototype

```
void google::protobuf::internal::PrimitiveTypeTraits::Set(int number,FieldType field_type,ConstType value,ExtensionSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888591"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::FromInitType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1239 · function

```
const ConstType & google::protobuf::internal::RepeatedPrimitiveTypeTraits::FromInitType(const InitType & v)
```

Границы Ctags · строки 1239–1239

```
1239 Возвращает v
```

<a id="sym-1888592"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1245 · prototype

```
Type google::protobuf::internal::RepeatedPrimitiveTypeTraits::Get(int number,const ExtensionSet & set,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888593"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1246 · prototype

```
const Type * google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetPtr(int number,const ExtensionSet & set,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888594"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetRepeatedPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1248 · prototype

```
const RepeatedField<ConstType> * google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetRepeatedPtr(int number,const ExtensionSet & set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888595"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1250 · prototype

```
void google::protobuf::internal::RepeatedPrimitiveTypeTraits::Set(int number,int index,Type value,ExtensionSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888596"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1251 · prototype

```
void google::protobuf::internal::RepeatedPrimitiveTypeTraits::Add(int number,FieldType field_type,bool is_packed,Type value,ExtensionSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888597"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetRepeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1254 · prototype

```
const RepeatedField<ConstType> & google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetRepeated(int number,const ExtensionSet & set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888598"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::MutableRepeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1256 · prototype

```
RepeatedField<Type> * google::protobuf::internal::RepeatedPrimitiveTypeTraits::MutableRepeated(int number,FieldType field_type,bool is_packed,ExtensionSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888599"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetDefaultRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1261 · prototype

```
const RepeatedFieldType * google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetDefaultRepeatedField()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888600"></a>

## google::protobuf::internal::RepeatedPrimitiveDefaults::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1268 · prototype

```
const RepeatedPrimitiveDefaults * google::protobuf::internal::RepeatedPrimitiveDefaults::default_instance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888601"></a>

## google::protobuf::internal::StringTypeTraits::FromInitType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1362 · function

```
ConstType google::protobuf::internal::StringTypeTraits::FromInitType(InitType v)
```

AST · строки 1362–1362

```
1362 Возвращает v
```

<a id="sym-1888602"></a>

## google::protobuf::internal::StringTypeTraits::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1366 · function

```
const std::string & google::protobuf::internal::StringTypeTraits::Get(int number,const ExtensionSet & set,ConstType default_value)
```

Возвращает результат set.GetString с аргументами number, default_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1366–1369

```
1368 Возвращает set.GetString(number, default_value)
```

<a id="sym-1888603"></a>

## google::protobuf::internal::StringTypeTraits::GetPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1370 · function

```
const std::string * google::protobuf::internal::StringTypeTraits::GetPtr(int number,const ExtensionSet & set,ConstType default_value)
```

AST · строки 1370–1373

```
1372 Возвращает &Get(number, set, default_value)
```

<a id="sym-1888604"></a>

## google::protobuf::internal::StringTypeTraits::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1374 · function

```
void google::protobuf::internal::StringTypeTraits::Set(int number,FieldType field_type,const std::string & value,ExtensionSet * set)
```

Передаёт управление set->SetString с аргументами number, field_type, value, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 1374–1377

```
1376 Вызывает set->SetString(number, field_type, value, nullptr)
```

<a id="sym-1888605"></a>

## google::protobuf::internal::StringTypeTraits::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1378 · function

```
std::string * google::protobuf::internal::StringTypeTraits::Mutable(int number,FieldType field_type,ExtensionSet * set)
```

Возвращает результат set->MutableString с аргументами number, field_type, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1378–1381

```
1380 Возвращает set->MutableString(number, field_type, nullptr)
```

<a id="sym-1888606"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::FromInitType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1389 · function

```
ConstType google::protobuf::internal::RepeatedStringTypeTraits::FromInitType(InitType v)
```

AST · строки 1389–1389

```
1389 Возвращает v
```

<a id="sym-1888607"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1395 · function

```
const std::string & google::protobuf::internal::RepeatedStringTypeTraits::Get(int number,const ExtensionSet & set,int index)
```

Возвращает результат set.GetRepeatedString с аргументами number, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1395–1398

```
1397 Возвращает set.GetRepeatedString(number, index)
```

<a id="sym-1888608"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::GetPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1399 · function

```
const std::string * google::protobuf::internal::RepeatedStringTypeTraits::GetPtr(int number,const ExtensionSet & set,int index)
```

AST · строки 1399–1402

```
1401 Возвращает &Get(number, set, index)
```

<a id="sym-1888609"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::GetRepeatedPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1403 · function

```
const RepeatedPtrField<std::string> * google::protobuf::internal::RepeatedStringTypeTraits::GetRepeatedPtr(int number,const ExtensionSet & set)
```

AST · строки 1403–1406

```
1405 Возвращает &GetRepeated(number, set)
```

<a id="sym-1888610"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1407 · function

```
void google::protobuf::internal::RepeatedStringTypeTraits::Set(int number,int index,const std::string & value,ExtensionSet * set)
```

Передаёт управление set->SetRepeatedString с аргументами number, index, value. Сам вызов записан как отдельная инструкция.

AST · строки 1407–1410

```
1409 Вызывает set->SetRepeatedString(number, index, value)
```

<a id="sym-1888611"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1411 · function

```
std::string * google::protobuf::internal::RepeatedStringTypeTraits::Mutable(int number,int index,ExtensionSet * set)
```

Возвращает результат set->MutableRepeatedString с аргументами number, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1411–1413

```
1412 Возвращает set->MutableRepeatedString(number, index)
```

<a id="sym-1888612"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1414 · function

```
void google::protobuf::internal::RepeatedStringTypeTraits::Add(int number,FieldType field_type,bool,const std::string & value,ExtensionSet * set)
```

Передаёт управление set->AddString с аргументами number, field_type, value, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 1414–1417

```
1416 Вызывает set->AddString(number, field_type, value, nullptr)
```

<a id="sym-1888613"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1418 · function

```
std::string * google::protobuf::internal::RepeatedStringTypeTraits::Add(int number,FieldType field_type,ExtensionSet * set)
```

Возвращает результат set->AddString с аргументами number, field_type, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1418–1421

```
1420 Возвращает set->AddString(number, field_type, nullptr)
```

<a id="sym-1888614"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::GetRepeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1422 · function

```
const RepeatedPtrField<std::string> & google::protobuf::internal::RepeatedStringTypeTraits::GetRepeated(int number,const ExtensionSet & set)
```

Границы Ctags · строки 1422–1426

```
1424 Возвращает *reinterpret_cast<const RepeatedPtrField<std::string>*>( set.GetRawRepeatedField(number, GetDefaultRepeatedField()))
```

<a id="sym-1888615"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::MutableRepeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1428 · function

```
RepeatedPtrField<std::string> * google::protobuf::internal::RepeatedStringTypeTraits::MutableRepeated(int number,FieldType field_type,bool is_packed,ExtensionSet * set)
```

AST · строки 1428–1432

```
1430 Возвращает reinterpret_cast<RepeatedPtrField<std::string>*>( set->MutableRawRepeatedField(number, field_type, is_packed, nullptr))
```

<a id="sym-1888616"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::GetDefaultRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1434 · prototype

```
const RepeatedFieldType * google::protobuf::internal::RepeatedStringTypeTraits::GetDefaultRepeatedField()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888617"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::InitializeDefaultRepeatedFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1437 · prototype

```
void google::protobuf::internal::RepeatedStringTypeTraits::InitializeDefaultRepeatedFields()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888618"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::DestroyDefaultRepeatedFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1438 · prototype

```
void google::protobuf::internal::RepeatedStringTypeTraits::DestroyDefaultRepeatedFields()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888619"></a>

## google::protobuf::internal::EnumTypeTraits::FromInitType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1452 · function

```
const ConstType & google::protobuf::internal::EnumTypeTraits::FromInitType(const InitType & v)
```

Границы Ctags · строки 1452–1452

```
1452 Возвращает v
```

<a id="sym-1888620"></a>

## google::protobuf::internal::EnumTypeTraits::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1456 · function

```
ConstType google::protobuf::internal::EnumTypeTraits::Get(int number,const ExtensionSet & set,ConstType default_value)
```

AST · строки 1456–1459

```
1458 Возвращает static_cast<Type>(set.GetEnum(number, default_value))
```

<a id="sym-1888621"></a>

## google::protobuf::internal::EnumTypeTraits::GetPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1460 · function

```
const ConstType * google::protobuf::internal::EnumTypeTraits::GetPtr(int number,const ExtensionSet & set,const ConstType & default_value)
```

AST · строки 1460–1464

```
1462 Возвращает reinterpret_cast<const Type*>( &set.GetRefEnum(number, default_value))
```

<a id="sym-1888622"></a>

## google::protobuf::internal::EnumTypeTraits::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1465 · function

```
void google::protobuf::internal::EnumTypeTraits::Set(int number,FieldType field_type,ConstType value,ExtensionSet * set)
```

AST · строки 1465–1470

```
1467 Вызывает ABSL_DCHECK( internal::ValidateEnum(value, EnumTraits<Type>::validation_data()))
1469 Вызывает set->SetEnum(number, field_type, value, nullptr)
```

<a id="sym-1888623"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::FromInitType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1479 · function

```
const ConstType & google::protobuf::internal::RepeatedEnumTypeTraits::FromInitType(const InitType & v)
```

Границы Ctags · строки 1479–1479

```
1479 Возвращает v
```

<a id="sym-1888624"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1485 · function

```
ConstType google::protobuf::internal::RepeatedEnumTypeTraits::Get(int number,const ExtensionSet & set,int index)
```

AST · строки 1485–1487

```
1486 Возвращает static_cast<Type>(set.GetRepeatedEnum(number, index))
```

<a id="sym-1888625"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::GetPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1488 · function

```
const ConstType * google::protobuf::internal::RepeatedEnumTypeTraits::GetPtr(int number,const ExtensionSet & set,int index)
```

AST · строки 1488–1492

```
1490 Возвращает reinterpret_cast<const Type*>( &set.GetRefRepeatedEnum(number, index))
```

<a id="sym-1888626"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1493 · function

```
void google::protobuf::internal::RepeatedEnumTypeTraits::Set(int number,int index,ConstType value,ExtensionSet * set)
```

AST · строки 1493–1498

```
1495 Вызывает ABSL_DCHECK( internal::ValidateEnum(value, EnumTraits<Type>::validation_data()))
1497 Вызывает set->SetRepeatedEnum(number, index, value)
```

<a id="sym-1888627"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1499 · function

```
void google::protobuf::internal::RepeatedEnumTypeTraits::Add(int number,FieldType field_type,bool is_packed,ConstType value,ExtensionSet * set)
```

AST · строки 1499–1504

```
1501 Вызывает ABSL_DCHECK( internal::ValidateEnum(value, EnumTraits<Type>::validation_data()))
1503 Вызывает set->AddEnum(number, field_type, is_packed, value, nullptr)
```

<a id="sym-1888628"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::GetRepeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1505 · function

```
const RepeatedField<Type> & google::protobuf::internal::RepeatedEnumTypeTraits::GetRepeated(int number,const ExtensionSet & set)
```

Границы Ctags · строки 1505–1513

```
1511 Возвращает *reinterpret_cast<const RepeatedField<Type>*>( set.GetRawRepeatedField(number, GetDefaultRepeatedField()))
```

<a id="sym-1888629"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::GetRepeatedPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1514 · function

```
const RepeatedField<Type> * google::protobuf::internal::RepeatedEnumTypeTraits::GetRepeatedPtr(int number,const ExtensionSet & set)
```

AST · строки 1514–1517

```
1516 Возвращает &GetRepeated(number, set)
```

<a id="sym-1888630"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::MutableRepeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1518 · function

```
RepeatedField<Type> * google::protobuf::internal::RepeatedEnumTypeTraits::MutableRepeated(int number,FieldType field_type,bool is_packed,ExtensionSet * set)
```

AST · строки 1518–1524

```
1522 Возвращает reinterpret_cast<RepeatedField<Type>*>( set->MutableRawRepeatedField(number, field_type, is_packed, nullptr))
```

<a id="sym-1888631"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::GetDefaultRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1526 · function

```
const RepeatedFieldType * google::protobuf::internal::RepeatedEnumTypeTraits::GetDefaultRepeatedField()
```

AST · строки 1526–1535

```
1533 Возвращает reinterpret_cast<const RepeatedField<Type>*>( RepeatedPrimitiveTypeTraits<int32_t>::GetDefaultRepeatedField())
```

<a id="sym-1888632"></a>

## google::protobuf::internal::MessageTypeTraits::FromInitType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1550 · function

```
ConstType google::protobuf::internal::MessageTypeTraits::FromInitType(InitType v)
```

AST · строки 1550–1552

```
1551 Возвращает *static_cast<const Type*>(v)
```

<a id="sym-1888633"></a>

## google::protobuf::internal::MessageTypeTraits::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1556 · function

```
ConstType google::protobuf::internal::MessageTypeTraits::Get(int number,const ExtensionSet & set,ConstType default_value)
```

AST · строки 1556–1559

```
1558 Возвращает static_cast<const Type&>(set.GetMessage(number, default_value))
```

<a id="sym-1888634"></a>

## google::protobuf::internal::MessageTypeTraits::GetPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1560 · function

```
std::nullptr_t google::protobuf::internal::MessageTypeTraits::GetPtr(int,const ExtensionSet &,ConstType)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1560–1565

```
1564 Возвращает nullptr
```

<a id="sym-1888635"></a>

## google::protobuf::internal::MessageTypeTraits::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1566 · function

```
MutableType google::protobuf::internal::MessageTypeTraits::Mutable(int number,FieldType field_type,ExtensionSet * set)
```

AST · строки 1566–1570

```
1568 Возвращает static_cast<Type*>(set->MutableMessage( number, field_type, Type::default_instance(), nullptr))
```

<a id="sym-1888636"></a>

## google::protobuf::internal::MessageTypeTraits::SetAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1571 · function

```
void google::protobuf::internal::MessageTypeTraits::SetAllocated(int number,FieldType field_type,MutableType message,ExtensionSet * set)
```

Передаёт управление set->SetAllocatedMessage с аргументами number, field_type, nullptr, message. Сам вызов записан как отдельная инструкция.

AST · строки 1571–1574

```
1573 Вызывает set->SetAllocatedMessage(number, field_type, nullptr, message)
```

<a id="sym-1888637"></a>

## google::protobuf::internal::MessageTypeTraits::UnsafeArenaSetAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1575 · function

```
void google::protobuf::internal::MessageTypeTraits::UnsafeArenaSetAllocated(int number,FieldType field_type,MutableType message,ExtensionSet * set)
```

Передаёт управление set->UnsafeArenaSetAllocatedMessage с аргументами number, field_type, nullptr, message. Сам вызов записан как отдельная инструкция.

AST · строки 1575–1579

```
1578 Вызывает set->UnsafeArenaSetAllocatedMessage(number, field_type, nullptr, message)
```

<a id="sym-1888638"></a>

## google::protobuf::internal::MessageTypeTraits::Release

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1580 · function

```
MutableType google::protobuf::internal::MessageTypeTraits::Release(int number,FieldType,ExtensionSet * set)
```

AST · строки 1580–1585

```
1583 Возвращает static_cast<Type*>( set->ReleaseMessage(number, Type::default_instance()))
```

<a id="sym-1888639"></a>

## google::protobuf::internal::MessageTypeTraits::UnsafeArenaRelease

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1586 · function

```
MutableType google::protobuf::internal::MessageTypeTraits::UnsafeArenaRelease(int number,FieldType,ExtensionSet * set)
```

AST · строки 1586–1591

```
1589 Возвращает static_cast<Type*>( set->UnsafeArenaReleaseMessage(number, Type::default_instance()))
```

<a id="sym-1888640"></a>

## google::protobuf::internal::FindExtensionLazyEagerVerifyFn

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1595 · prototype

```
LazyEagerVerifyFnType google::protobuf::internal::FindExtensionLazyEagerVerifyFn(const MessageLite * extendee,int number)
```

Комментарий исходника

```
Used by WireFormatVerify to extract the verify function from the registry.
```

<a id="sym-1888641"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::FromInitType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1607 · function

```
ConstType google::protobuf::internal::RepeatedMessageTypeTraits::FromInitType(InitType v)
```

AST · строки 1607–1609

```
1608 Возвращает *static_cast<const Type*>(v)
```

<a id="sym-1888642"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1615 · function

```
ConstType google::protobuf::internal::RepeatedMessageTypeTraits::Get(int number,const ExtensionSet & set,int index)
```

AST · строки 1615–1617

```
1616 Возвращает static_cast<const Type&>(set.GetRepeatedMessage(number, index))
```

<a id="sym-1888643"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::GetPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1618 · function

```
std::nullptr_t google::protobuf::internal::RepeatedMessageTypeTraits::GetPtr(int,const ExtensionSet &,int)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1618–1623

```
1622 Возвращает nullptr
```

<a id="sym-1888644"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::GetRepeatedPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1624 · function

```
std::nullptr_t google::protobuf::internal::RepeatedMessageTypeTraits::GetRepeatedPtr(int,const ExtensionSet &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1624–1628

```
1627 Возвращает nullptr
```

<a id="sym-1888645"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1629 · function

```
MutableType google::protobuf::internal::RepeatedMessageTypeTraits::Mutable(int number,int index,ExtensionSet * set)
```

AST · строки 1629–1631

```
1630 Возвращает static_cast<Type*>(set->MutableRepeatedMessage(number, index))
```

<a id="sym-1888646"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1632 · function

```
MutableType google::protobuf::internal::RepeatedMessageTypeTraits::Add(int number,FieldType field_type,ExtensionSet * set)
```

AST · строки 1632–1636

```
1634 Возвращает static_cast<Type*>( set->AddMessage(number, field_type, Type::default_instance(), nullptr))
```

<a id="sym-1888647"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::GetRepeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1637 · function

```
const RepeatedPtrField<Type> & google::protobuf::internal::RepeatedMessageTypeTraits::GetRepeated(int number,const ExtensionSet & set)
```

Границы Ctags · строки 1637–1646

```
1644 Возвращает *reinterpret_cast<const RepeatedPtrField<Type>*>( set.GetRawRepeatedField(number, GetDefaultRepeatedField()))
```

<a id="sym-1888648"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::MutableRepeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1647 · function

```
RepeatedPtrField<Type> * google::protobuf::internal::RepeatedMessageTypeTraits::MutableRepeated(int number,FieldType field_type,bool is_packed,ExtensionSet * set)
```

AST · строки 1647–1653

```
1651 Возвращает reinterpret_cast<RepeatedPtrField<Type>*>( set->MutableRawRepeatedField(number, field_type, is_packed, nullptr))
```

<a id="sym-1888649"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::GetDefaultRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1655 · prototype

```
const RepeatedFieldType * google::protobuf::internal::RepeatedMessageTypeTraits::GetDefaultRepeatedField()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888650"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::GetDefaultRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1660 · function

```
const typename RepeatedMessageTypeTraits<Type>::RepeatedFieldType * google::protobuf::internal::RepeatedMessageTypeTraits::GetDefaultRepeatedField()
```

AST · строки 1660–1663

```
1661 Объявляет — static auto instance = OnShutdownDelete(new RepeatedFieldType);
1662 Возвращает instance
```

<a id="sym-1888651"></a>

## google::protobuf::internal::ExtensionIdentifier::ExtensionIdentifier

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1691 · function

```
google::protobuf::internal::ExtensionIdentifier::ExtensionIdentifier(int number,typename TypeTraits::InitType default_value)
```

AST · строки 1691–1693

```
1693 Инициализирует — : number_(number), default_value_(default_value)
1693 Пустое тело функции.
```

<a id="sym-1888652"></a>

## google::protobuf::internal::ExtensionIdentifier::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1695 · function

```
int google::protobuf::internal::ExtensionIdentifier::number() const
```

AST · строки 1695–1695

```
1695 Возвращает number_
```

<a id="sym-1888653"></a>

## google::protobuf::internal::ExtensionIdentifier::default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1696 · function

```
TypeTraits::ConstType google::protobuf::internal::ExtensionIdentifier::default_value() const
```

Возвращает результат TypeTraits::FromInitType с аргументами default_value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1696–1698

```
1697 Возвращает TypeTraits::FromInitType(default_value_)
```

<a id="sym-1888654"></a>

## google::protobuf::internal::ExtensionIdentifier::default_value_ref

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1700 · function

```
TypeTraits::ConstType const & google::protobuf::internal::ExtensionIdentifier::default_value_ref() const
```

Возвращает результат TypeTraits::FromInitType с аргументами default_value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1700–1702

```
1701 Возвращает TypeTraits::FromInitType(default_value_)
```

<a id="sym-1888655"></a>

## google::protobuf::LinkExtensionReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1739 · function

```
void google::protobuf::LinkExtensionReflection(const google::protobuf::internal::ExtensionIdentifier<ExtendeeType,TypeTraitsType,field_type,is_packed> & extension)
```

Передаёт управление internal::StrongReference с аргументами extension. Сам вызов записан как отдельная инструкция.

AST · строки 1739–1743

```
1742 Вызывает internal::StrongReference(extension)
```

<a id="sym-1888656"></a>

## google::protobuf::GetExtensionReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set.h, строка 1750 · function

```
const FieldDescriptor * google::protobuf::GetExtensionReflection(const google::protobuf::internal::ExtensionIdentifier<ExtendeeType,TypeTraitsType,field_type,is_packed> & extension)
```

AST · строки 1750–1758

```
1753 Возвращает PoolType::generated_pool()->FindExtensionByNumber( google::protobuf::internal::ExtensionIdentifier<ExtendeeType, TypeTraitsType, field_type, is_packed>::Extendee::descriptor(), extension.number())
```

<a id="sym-1888657"></a>

## google::protobuf::internal::ExtensionSet::ParseFieldWithExtensionInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set_inl.h, строка 20 · function

```
const char * google::protobuf::internal::ExtensionSet::ParseFieldWithExtensionInfo(int number,bool was_packed_on_wire,const ExtensionInfo & extension,InternalMetadata * metadata,const char * ptr,internal::ParseContext * ctx)
```

AST с фрагментами · строки 20–177

```
23 Если (was_packed_on_wire)
24   Выбор ветви — switch (extension.type)
25     Операция — #define HANDLE_TYPE(UPPERCASE, CPP_CAMELCASE) \ case WireFormatLite::TYPE_##UPPERCASE: \ return internal::Packed##CPP_CAMELCASE##Parser( \ MutableRawRepeatedField(number, extension.type, extension.is_packed, \ extension.descriptor), \ ptr, ctx);
31     Вызывает HANDLE_TYPE(INT32, Int32)
32     Вызывает HANDLE_TYPE(INT64, Int64)
33     Вызывает HANDLE_TYPE(UINT32, UInt32)
34     Вызывает HANDLE_TYPE(UINT64, UInt64)
35     Вызывает HANDLE_TYPE(SINT32, SInt32)
36     Вызывает HANDLE_TYPE(SINT64, SInt64)
37     Вызывает HANDLE_TYPE(FIXED32, Fixed32)
38     Вызывает HANDLE_TYPE(FIXED64, Fixed64)
39     Вызывает HANDLE_TYPE(SFIXED32, SFixed32)
40     Вызывает HANDLE_TYPE(SFIXED64, SFixed64)
41     Вызывает HANDLE_TYPE(FLOAT, Float)
42     Вызывает HANDLE_TYPE(DOUBLE, Double)
43     Вызывает HANDLE_TYPE(BOOL, Bool)
44     Операция — #undef HANDLE_TYPE
46     Ветка WireFormatLite::TYPE_ENUM
47       Возвращает internal::PackedEnumParserArg<T>( MutableRawRepeatedField(number, extension.type, extension.is_packed, extension.descriptor), ptr, ctx, extension.enum_validity_check, metadata, number)
51     Ветка WireFormatLite::TYPE_STRING
52     Ветка WireFormatLite::TYPE_BYTES
53     Ветка WireFormatLite::TYPE_GROUP
54     Ветка WireFormatLite::TYPE_MESSAGE
55       Операция — ABSL_LOG(FATAL) << "Non-primitive types can't be packed."
56       Выходит из ближайшего цикла или switch — break;
58 Иначе
59   Выбор ветви — switch (extension.type)
60     Операция — #define HANDLE_VARINT_TYPE(UPPERCASE, CPP_CAMELCASE) \ case WireFormatLite::TYPE_##UPPERCASE: { \ uint64_t value; \ ptr = VarintParse(ptr, &value); \ GOOGLE_PROTOBUF_PARSER_ASSERT(ptr); \ if (extension.is_repeated) { \ Add##CPP_CAMELCASE(number, WireFormatLite::TYPE_##UPPERCASE, \ extension.is_packed, value, extension.descriptor); \ } else { \ Set##CPP_CAMELCASE(number, WireFormatLite::TYPE_##UPPERCASE, value, \ extension.descriptor); \ } \ } break
74     Вызывает HANDLE_VARINT_TYPE(INT32, Int32)
75     Вызывает HANDLE_VARINT_TYPE(INT64, Int64)
76     Вызывает HANDLE_VARINT_TYPE(UINT32, UInt32)
77     Вызывает HANDLE_VARINT_TYPE(UINT64, UInt64)
78     Вызывает HANDLE_VARINT_TYPE(BOOL, Bool)
79     Операция — #undef HANDLE_VARINT_TYPE
80     Операция — #define HANDLE_SVARINT_TYPE(UPPERCASE, CPP_CAMELCASE, SIZE) \ case WireFormatLite::TYPE_##UPPERCASE: { \ uint64_t val; \ ptr = VarintParse(ptr, &val); \ GOOGLE_PROTOBUF_PARSER_ASSERT(ptr); \ auto value = WireFormatLite::ZigZagDecode##SIZE(val); \ if (extension.is_repeated) { \ Add##CPP_CAMELCASE(number, WireFormatLite::TYPE_##UPPERCASE, \ extension.is_packed, value, extension.descriptor); \ } else { \ Set##CPP_CAMELCASE(number, WireFormatLite::TYPE_##UPPERCASE, value, \ extension.descriptor); \ } \ } break
95     Вызывает HANDLE_SVARINT_TYPE(SINT32, Int32, 32)
96     Вызывает HANDLE_SVARINT_TYPE(SINT64, Int64, 64)
97     Операция — #undef HANDLE_SVARINT_TYPE
98     Операция — #define HANDLE_FIXED_TYPE(UPPERCASE, CPP_CAMELCASE, CPPTYPE) \ case WireFormatLite::TYPE_##UPPERCASE: { \ auto value = UnalignedLoad<CPPTYPE>(ptr); \ ptr += sizeof(CPPTYPE); \ if (extension.is_repeated) { \ Add##CPP_CAMELCASE(number, WireFormatLite::TYPE_##UPPERCASE, \ extension.is_packed, value, extension.descriptor); \ } else { \ Set##CPP_CAMELCASE(number, WireFormatLite::TYPE_##UPPERCASE, value, \ extension.descriptor); \ } \ } break
111     Фрагмент с неоднозначным синтаксисом — HANDLE_FIXED_TYPE(FIXED32, UInt32, uint32_t)
111     Операция — ;
112     Фрагмент с неоднозначным синтаксисом — HANDLE_FIXED_TYPE(FIXED64, UInt64, uint64_t)
112     Операция — ;
113     Фрагмент с неоднозначным синтаксисом — HANDLE_FIXED_TYPE(SFIXED32, Int32, int32_t)
113     Операция — ;
114     Фрагмент с неоднозначным синтаксисом — HANDLE_FIXED_TYPE(SFIXED64, Int64, int64_t)
114     Операция — ;
115     Фрагмент с неоднозначным синтаксисом — HANDLE_FIXED_TYPE(FLOAT, Float, float)
115     Операция — ;
116     Фрагмент с неоднозначным синтаксисом — HANDLE_FIXED_TYPE(DOUBLE, Double, double)
116     Операция — ;
117     Операция — #undef HANDLE_FIXED_TYPE
119     Ветка WireFormatLite::TYPE_ENUM
120       Объявляет — uint64_t tmp;
121       Записывает в ptr значение VarintParse(ptr, &tmp)
122       Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
123       Объявляет — int value = tmp;
125       Если (!extension.enum_validity_check.IsValid(value))
126         Вызывает WriteVarint(number, value, metadata->mutable_unknown_fields<T>())
127       Иначе
127         Если (extension.is_repeated)
128           Вызывает AddEnum(number, WireFormatLite::TYPE_ENUM, extension.is_packed, value, extension.descriptor)
130         Иначе
131           Вызывает SetEnum(number, WireFormatLite::TYPE_ENUM, value, extension.descriptor)
134       Выходит из ближайшего цикла или switch — break;
137     Ветка WireFormatLite::TYPE_BYTES
138     Ветка WireFormatLite::TYPE_STRING
139       Объявляет — std::string* value = extension.is_repeated ? AddString(number, WireFormatLite::TYPE_STRING, extension.descriptor) : MutableString(number, WireFormatLite::TYPE_STRING, extension.descriptor);
145       Объявляет — int size = ReadSize(&ptr);
146       Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
147       Возвращает ctx->ReadString(ptr, size, value)
150     Ветка WireFormatLite::TYPE_GROUP
151       Объявляет — MessageLite* value = extension.is_repeated ? AddMessage(number, WireFormatLite::TYPE_GROUP, *extension.message_info.prototype, extension.descriptor) : MutableMessage(number, WireFormatLite::TYPE_GROUP, *extension.message_info.prototype, extension.descriptor);
159       Объявляет — uint32_t tag = (number << 3) + WireFormatLite::WIRETYPE_START_GROUP;
160       Возвращает ctx->ParseGroup(value, ptr, tag)
163     Ветка WireFormatLite::TYPE_MESSAGE
164       Объявляет — MessageLite* value = extension.is_repeated ? AddMessage(number, WireFormatLite::TYPE_MESSAGE, *extension.message_info.prototype, extension.descriptor) : MutableMessage(number, WireFormatLite::TYPE_MESSAGE, *extension.message_info.prototype, extension.descriptor);
172       Возвращает ctx->ParseMessage(value, ptr)
176 Возвращает ptr
```

<a id="sym-1888658"></a>

## google::protobuf::internal::ExtensionSet::ParseMessageSetItemTmpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/extension_set_inl.h, строка 180 · function

```
const char * google::protobuf::internal::ExtensionSet::ParseMessageSetItemTmpl(const char * ptr,const Msg * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

AST · строки 180–255

```
183 Объявляет — std::string payload;
184 Объявляет — uint32_t type_id = 0;
185 Операция — enum class State { kNoTag, kHasType, kHasPayload, kDone }
186 Объявляет — State state = State::kNoTag;
188 Цикл с условием — while (!ctx->Done(&ptr))
189   Объявляет — uint32_t tag = static_cast<uint8_t>(*ptr++);
190   Если (tag == WireFormatLite::kMessageSetTypeIdTag)
191     Объявляет — uint64_t tmp;
192     Записывает в ptr значение ParseBigVarint(ptr, &tmp)
194     Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr != nullptr && static_cast<uint32_t>(tmp) != 0)
196     Если (state == State::kNoTag)
197       Записывает в type_id значение static_cast<uint32_t>(tmp)
198       Записывает в state значение State::kHasType
199     Иначе
199       Если (state == State::kHasPayload)
200         Записывает в type_id значение static_cast<uint32_t>(tmp)
201         Объявляет — ExtensionInfo extension;
202         Объявляет — bool was_packed_on_wire;
203         Если (!FindExtension(2, type_id, extendee, ctx, &extension, &was_packed_on_wire))
205           Вызывает WriteLengthDelimited(type_id, payload, metadata->mutable_unknown_fields<T>())
207         Иначе
208           Объявляет — MessageLite* value = extension.is_repeated ? AddMessage(type_id, WireFormatLite::TYPE_MESSAGE, *extension.message_info.prototype, extension.descriptor) : MutableMessage(type_id, WireFormatLite::TYPE_MESSAGE, *extension.message_info.prototype, extension.descriptor);
217           Объявляет — const char* p;
221           Объявляет — ParseContext tmp_ctx(ParseContext::kSpawn, *ctx, &p, payload);
222           Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(value->_InternalParse(p, &tmp_ctx) && tmp_ctx.EndedAtLimit())
225         Записывает в state значение State::kDone
227   Иначе
227     Если (tag == WireFormatLite::kMessageSetMessageTag)
228       Если (state == State::kHasType)
229         Записывает в ptr значение ParseFieldMaybeLazily(static_cast<uint64_t>(type_id) * 8 + 2, ptr, extendee, metadata, ctx)
231         Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr != nullptr)
232         Записывает в state значение State::kDone
233       Иначе
234         Объявляет — std::string tmp;
235         Объявляет — int32_t size = ReadSize(&ptr);
236         Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
237         Записывает в ptr значение ctx->ReadString(ptr, size, &tmp)
238         Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
239         Если (state == State::kNoTag)
240           Записывает в payload значение std::move(tmp)
241           Записывает в state значение State::kHasPayload
244     Иначе
245       Записывает в ptr значение ReadTag(ptr - 1, &tag)
246       Если (tag == 0 || (tag & 7) == 4)
247         Вызывает ctx->SetLastTag(tag)
248         Возвращает ptr
250       Записывает в ptr значение ParseField(tag, ptr, extendee, metadata, ctx)
251       Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
254 Возвращает ptr
```

<a id="sym-1888659"></a>

## google::protobuf::FeatureResolver::FeatureResolver

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/feature_resolver.h, строка 35 · prototype

```
google::protobuf::FeatureResolver::FeatureResolver(FeatureResolver &&)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1888660"></a>

## google::protobuf::FeatureResolver::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/feature_resolver.h, строка 36 · prototype

```
FeatureResolver & google::protobuf::FeatureResolver::operator =(FeatureResolver &&)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1888661"></a>

## google::protobuf::FeatureResolver::CompileDefaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/feature_resolver.h, строка 42 · prototype

```
absl::StatusOr<FeatureSetDefaults> google::protobuf::FeatureResolver::CompileDefaults(const Descriptor * feature_set,absl::Span<const FieldDescriptor * const> extensions,Edition minimum_edition,Edition maximum_edition)
```

Комментарий исходника

```
Compiles a set of FeatureSet extensions into a mapping of edition to unique
defaults.  This is the most complicated part of feature resolution, and by
abstracting this out into an intermediate message, we can make feature
resolution significantly more portable.
```

<a id="sym-1888662"></a>

## google::protobuf::FeatureResolver::Create

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/feature_resolver.h, строка 49 · prototype

```
absl::StatusOr<FeatureResolver> google::protobuf::FeatureResolver::Create(Edition edition,const FeatureSetDefaults & defaults)
```

Комментарий исходника

```
Creates a new FeatureResolver at a specific edition.  This calculates the
default feature set for that edition, using the output of CompileDefaults.
```

<a id="sym-1888663"></a>

## google::protobuf::FeatureResolver::MergeFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/feature_resolver.h, строка 56 · prototype

```
absl::StatusOr<FeatureSet> google::protobuf::FeatureResolver::MergeFeatures(const FeatureSet & merged_parent,const FeatureSet & unmerged_child) const
```

Комментарий исходника

```
Creates a new feature set using inheritance and default behavior. This is
designed to be called recursively, and the parent feature set is expected
to be a fully merged one.  The returned FeatureSet will be fully resolved
for any extensions that were used to construct the defaults.
```

<a id="sym-1888664"></a>

## google::protobuf::FeatureResolver::ValidateFeatureLifetimes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/feature_resolver.h, строка 72 · prototype

```
ValidationResults google::protobuf::FeatureResolver::ValidateFeatureLifetimes(Edition edition,const FeatureSet & features,const Descriptor * pool_descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888665"></a>

## google::protobuf::FeatureResolver::FeatureResolver

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/feature_resolver.h, строка 77 · function

```
google::protobuf::FeatureResolver::FeatureResolver(FeatureSet defaults)
```

AST · строки 77–78

```
78 Инициализирует — : defaults_(std::move(defaults))
78 Пустое тело функции.
```

<a id="sym-1888666"></a>

## google::protobuf::NoOpAccessListener::NoOpAccessListener

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 37 · function

```
google::protobuf::NoOpAccessListener::NoOpAccessListener(absl::string_view (*)())
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1888667"></a>

## google::protobuf::NoOpAccessListener::OnSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 41 · function

```
void google::protobuf::NoOpAccessListener::OnSerialize(const MessageLite *)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1888668"></a>

## google::protobuf::NoOpAccessListener::OnDeserialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 42 · function

```
void google::protobuf::NoOpAccessListener::OnDeserialize(const MessageLite *)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1888669"></a>

## google::protobuf::NoOpAccessListener::OnByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 43 · function

```
void google::protobuf::NoOpAccessListener::OnByteSize(const MessageLite *)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1888670"></a>

## google::protobuf::NoOpAccessListener::OnMergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 44 · function

```
void google::protobuf::NoOpAccessListener::OnMergeFrom(const MessageLite *,const MessageLite *)
```

AST · строки 44–45

```
45 Пустое тело функции.
```

<a id="sym-1888671"></a>

## google::protobuf::NoOpAccessListener::OnGetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 49 · function

```
void google::protobuf::NoOpAccessListener::OnGetMetadata()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1888672"></a>

## google::protobuf::NoOpAccessListener::OnAdd

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 67 · function

```
void google::protobuf::NoOpAccessListener::OnAdd(const MessageLite *,const void *)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1888673"></a>

## google::protobuf::NoOpAccessListener::OnAddMutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 71 · function

```
void google::protobuf::NoOpAccessListener::OnAddMutable(const MessageLite *,const void *)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1888674"></a>

## google::protobuf::NoOpAccessListener::OnGet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 75 · function

```
void google::protobuf::NoOpAccessListener::OnGet(const MessageLite *,const void *)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1888675"></a>

## google::protobuf::NoOpAccessListener::OnClear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 79 · function

```
void google::protobuf::NoOpAccessListener::OnClear(const MessageLite *,const void *)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1888676"></a>

## google::protobuf::NoOpAccessListener::OnHas

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 83 · function

```
void google::protobuf::NoOpAccessListener::OnHas(const MessageLite *,const void *)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1888677"></a>

## google::protobuf::NoOpAccessListener::OnList

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 87 · function

```
void google::protobuf::NoOpAccessListener::OnList(const MessageLite *,const void *)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1888678"></a>

## google::protobuf::NoOpAccessListener::OnMutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 91 · function

```
void google::protobuf::NoOpAccessListener::OnMutable(const MessageLite *,const void *)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1888679"></a>

## google::protobuf::NoOpAccessListener::OnMutableList

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 95 · function

```
void google::protobuf::NoOpAccessListener::OnMutableList(const MessageLite *,const void *)
```

AST · строки 95–96

```
95 Пустое тело функции.
```

<a id="sym-1888680"></a>

## google::protobuf::NoOpAccessListener::OnRelease

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 100 · function

```
void google::protobuf::NoOpAccessListener::OnRelease(const MessageLite *,const void *)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1888681"></a>

## google::protobuf::NoOpAccessListener::OnSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 104 · function

```
void google::protobuf::NoOpAccessListener::OnSet(const MessageLite *,const void *)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1888682"></a>

## google::protobuf::NoOpAccessListener::OnSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 108 · function

```
void google::protobuf::NoOpAccessListener::OnSize(const MessageLite *,const void *)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1888683"></a>

## google::protobuf::NoOpAccessListener::OnUnknownFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 111 · function

```
void google::protobuf::NoOpAccessListener::OnUnknownFields(const MessageLite *)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1888684"></a>

## google::protobuf::NoOpAccessListener::OnMutableUnknownFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 114 · function

```
void google::protobuf::NoOpAccessListener::OnMutableUnknownFields(const MessageLite *)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1888685"></a>

## google::protobuf::NoOpAccessListener::OnHasExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 116 · function

```
void google::protobuf::NoOpAccessListener::OnHasExtension(const MessageLite *,int,const void *)
```

AST · строки 116–117

```
117 Пустое тело функции.
```

<a id="sym-1888686"></a>

## google::protobuf::NoOpAccessListener::OnClearExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 119 · function

```
void google::protobuf::NoOpAccessListener::OnClearExtension(const MessageLite *,int,const void *)
```

AST · строки 119–120

```
120 Пустое тело функции.
```

<a id="sym-1888687"></a>

## google::protobuf::NoOpAccessListener::OnExtensionSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 121 · function

```
void google::protobuf::NoOpAccessListener::OnExtensionSize(const MessageLite *,int,const void *)
```

AST · строки 121–122

```
122 Пустое тело функции.
```

<a id="sym-1888688"></a>

## google::protobuf::NoOpAccessListener::OnGetExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 123 · function

```
void google::protobuf::NoOpAccessListener::OnGetExtension(const MessageLite *,int,const void *)
```

AST · строки 123–124

```
124 Пустое тело функции.
```

<a id="sym-1888689"></a>

## google::protobuf::NoOpAccessListener::OnMutableExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 125 · function

```
void google::protobuf::NoOpAccessListener::OnMutableExtension(const MessageLite *,int,const void *)
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-1888690"></a>

## google::protobuf::NoOpAccessListener::OnSetExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 128 · function

```
void google::protobuf::NoOpAccessListener::OnSetExtension(const MessageLite *,int,const void *)
```

AST · строки 128–129

```
129 Пустое тело функции.
```

<a id="sym-1888691"></a>

## google::protobuf::NoOpAccessListener::OnReleaseExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 130 · function

```
void google::protobuf::NoOpAccessListener::OnReleaseExtension(const MessageLite *,int,const void *)
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-1888692"></a>

## google::protobuf::NoOpAccessListener::OnAddExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 133 · function

```
void google::protobuf::NoOpAccessListener::OnAddExtension(const MessageLite *,int,const void *)
```

AST · строки 133–134

```
134 Пустое тело функции.
```

<a id="sym-1888693"></a>

## google::protobuf::NoOpAccessListener::OnAddMutableExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 135 · function

```
void google::protobuf::NoOpAccessListener::OnAddMutableExtension(const MessageLite *,int,const void *)
```

AST · строки 135–137

```
137 Пустое тело функции.
```

<a id="sym-1888694"></a>

## google::protobuf::NoOpAccessListener::OnListExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 138 · function

```
void google::protobuf::NoOpAccessListener::OnListExtension(const MessageLite *,int,const void *)
```

AST · строки 138–139

```
139 Пустое тело функции.
```

<a id="sym-1888695"></a>

## google::protobuf::NoOpAccessListener::OnMutableListExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_access_listener.h, строка 140 · function

```
void google::protobuf::NoOpAccessListener::OnMutableListExtension(const MessageLite *,int,const void *)
```

AST · строки 140–142

```
142 Пустое тело функции.
```

<a id="sym-1888696"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 43 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1888697"></a>

## google::protobuf::FieldMask::FieldMask

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 75 · function

```
google::protobuf::FieldMask::FieldMask()
```

AST · строки 75–75

```
75 Инициализирует — : FieldMask(nullptr)
75 Пустое тело функции.
```

<a id="sym-1888698"></a>

## google::protobuf::FieldMask::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 79 · function

```
void google::protobuf::FieldMask::operator delete(FieldMask * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 79–82

```
80 Вызывает SharedDtor(*msg)
81 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(FieldMask))
```

<a id="sym-1888699"></a>

## google::protobuf::FieldMask::FieldMask

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 86 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::FieldMask::FieldMask(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888700"></a>

## google::protobuf::FieldMask::FieldMask

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 88 · function

```
google::protobuf::FieldMask::FieldMask(const FieldMask & from)
```

AST · строки 88–88

```
88 Инициализирует — : FieldMask(nullptr, from)
88 Пустое тело функции.
```

<a id="sym-1888701"></a>

## google::protobuf::FieldMask::FieldMask

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 89 · function

```
google::protobuf::FieldMask::FieldMask(FieldMask && from)
```

AST · строки 89–90

```
90 Инициализирует — : FieldMask(nullptr, std::move(from))
90 Пустое тело функции.
```

<a id="sym-1888702"></a>

## google::protobuf::FieldMask::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 91 · function

```
FieldMask & google::protobuf::FieldMask::operator =(const FieldMask & from)
```

Границы Ctags · строки 91–94

```
92 Вызывает CopyFrom(from)
93 Возвращает *this
```

<a id="sym-1888703"></a>

## google::protobuf::FieldMask::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 95 · function

```
FieldMask & google::protobuf::FieldMask::operator =(FieldMask && from)
```

Границы Ctags · строки 95–103

```
96 Если (this == &from)
96   Возвращает *this
97 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
98   Вызывает InternalSwap(&from)
99 Иначе
100   Вызывает CopyFrom(from)
102 Возвращает *this
```

<a id="sym-1888704"></a>

## google::protobuf::FieldMask::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 105 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::FieldMask::unknown_fields() const
```

Границы Ctags · строки 105–108

```
107 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1888705"></a>

## google::protobuf::FieldMask::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 109 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::FieldMask::mutable_unknown_fields()
```

AST · строки 109–112

```
111 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1888706"></a>

## google::protobuf::FieldMask::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 114 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::FieldMask::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает GetDescriptor()
```

<a id="sym-1888707"></a>

## google::protobuf::FieldMask::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 117 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::FieldMask::GetDescriptor()
```

AST · строки 117–119

```
118 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1888708"></a>

## google::protobuf::FieldMask::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 120 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::FieldMask::GetReflection()
```

AST · строки 120–122

```
121 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1888709"></a>

## google::protobuf::FieldMask::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 123 · function

```
const FieldMask & google::protobuf::FieldMask::default_instance()
```

Границы Ctags · строки 123–126

```
124 Возвращает *reinterpret_cast<const FieldMask*>( &_FieldMask_default_instance_)
```

<a id="sym-1888710"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 128 · function

```
void google::protobuf::swap(FieldMask & a,FieldMask & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает a.Swap(&b)
```

<a id="sym-1888711"></a>

## google::protobuf::FieldMask::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 129 · function

```
void google::protobuf::FieldMask::Swap(FieldMask * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 129–136

```
130 Если (other == this)
130   Завершает вызов без значения
131 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
132   Вызывает InternalSwap(other)
133 Иначе
134   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1888712"></a>

## google::protobuf::FieldMask::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 137 · function

```
void google::protobuf::FieldMask::UnsafeArenaSwap(FieldMask * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 137–141

```
138 Если (other == this)
138   Завершает вызов без значения
139 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
140 Вызывает InternalSwap(other)
```

<a id="sym-1888713"></a>

## google::protobuf::FieldMask::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 145 · function

```
FieldMask * PROTOBUF_NONNULL google::protobuf::FieldMask::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 145–147

```
146 Возвращает ::google::protobuf::Message::DefaultConstruct<FieldMask>(arena)
```

<a id="sym-1888714"></a>

## google::protobuf::FieldMask::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 149 · prototype

```
void google::protobuf::FieldMask::CopyFrom(const FieldMask & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 92](symbols-1889.md#sym-1888702) · [строка 100](symbols-1889.md#sym-1888703)

<a id="sym-1888715"></a>

## google::protobuf::FieldMask::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 151 · function

```
void google::protobuf::FieldMask::MergeFrom(const FieldMask & from)
```

Передаёт управление FieldMask::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 151–151

```
151 Вызывает FieldMask::MergeImpl(*this, from)
```

<a id="sym-1888716"></a>

## google::protobuf::FieldMask::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 154 · prototype

```
void google::protobuf::FieldMask::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888717"></a>

## google::protobuf::FieldMask::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 158 · function

```
bool google::protobuf::FieldMask::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–160

```
159 Возвращает true
```

<a id="sym-1888718"></a>

## google::protobuf::FieldMask::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 161 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::FieldMask::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888719"></a>

## google::protobuf::FieldMask::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 164 · prototype

```
::size_t google::protobuf::FieldMask::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888720"></a>

## google::protobuf::FieldMask::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 165 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FieldMask::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888721"></a>

## google::protobuf::FieldMask::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 170 · function

```
::size_t google::protobuf::FieldMask::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает ByteSizeLong(*this)
```

<a id="sym-1888722"></a>

## google::protobuf::FieldMask::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 171 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FieldMask::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–175

```
174 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1888723"></a>

## google::protobuf::FieldMask::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 177 · prototype

```
::size_t google::protobuf::FieldMask::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1889.md#sym-1888721)

<a id="sym-1888724"></a>

## google::protobuf::FieldMask::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 178 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FieldMask::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1889.md#sym-1888722)

<a id="sym-1888725"></a>

## google::protobuf::FieldMask::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 182 · function

```
int google::protobuf::FieldMask::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1888726"></a>

## google::protobuf::FieldMask::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 185 · prototype

```
void google::protobuf::FieldMask::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888727"></a>

## google::protobuf::FieldMask::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 186 · prototype

```
void google::protobuf::FieldMask::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 80](symbols-1889.md#sym-1888698)

<a id="sym-1888728"></a>

## google::protobuf::FieldMask::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 187 · prototype

```
void google::protobuf::FieldMask::InternalSwap(FieldMask * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 98](symbols-1889.md#sym-1888703) · [строка 132](symbols-1889.md#sym-1888711) · [строка 140](symbols-1889.md#sym-1888712)

<a id="sym-1888729"></a>

## google::protobuf::FieldMask::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 191 · function

```
::absl::string_view google::protobuf::FieldMask::FullMessageName()
```

AST · строки 191–191

```
191 Возвращает "google.protobuf.FieldMask"
```

<a id="sym-1888730"></a>

## google::protobuf::FieldMask::FieldMask

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 194 · prototype

```
google::protobuf::FieldMask::FieldMask(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888731"></a>

## google::protobuf::FieldMask::FieldMask

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 195 · prototype

```
google::protobuf::FieldMask::FieldMask(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const FieldMask & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888732"></a>

## google::protobuf::FieldMask::FieldMask

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 196 · function

```
google::protobuf::FieldMask::FieldMask(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,FieldMask && from)
```

Границы Ctags · строки 196–200

```
199 Записывает в *this значение ::std::move(from)
```

<a id="sym-1888733"></a>

## google::protobuf::FieldMask::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 201 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::FieldMask::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888734"></a>

## google::protobuf::FieldMask::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 202 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::FieldMask::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888735"></a>

## google::protobuf::FieldMask::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 205 · prototype

```
auto google::protobuf::FieldMask::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888736"></a>

## google::protobuf::FieldMask::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 208 · prototype

```
auto google::protobuf::FieldMask::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888737"></a>

## google::protobuf::FieldMask::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 210 · prototype

```
::google::protobuf::Metadata google::protobuf::FieldMask::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1888738"></a>

## google::protobuf::FieldMask::paths_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 218 · prototype

```
int google::protobuf::FieldMask::paths_size() const
```

[Разбор связанной реализации](symbols-1889.md#sym-1888754)

Комментарий исходника

```
repeated string paths = 1;
```

<a id="sym-1888739"></a>

## google::protobuf::FieldMask::_internal_paths_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 220 · prototype

```
int google::protobuf::FieldMask::_internal_paths_size() const
```

[Разбор связанной реализации](symbols-1889.md#sym-1888753)

<a id="sym-1888740"></a>

## google::protobuf::FieldMask::clear_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 223 · prototype

```
void google::protobuf::FieldMask::clear_paths()
```

[Разбор связанной реализации](symbols-1889.md#sym-1888755)

<a id="sym-1888741"></a>

## google::protobuf::FieldMask::paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 224 · prototype

```
const std::string & google::protobuf::FieldMask::paths(int index) const
```

[Разбор связанной реализации](symbols-1889.md#sym-1888757)

<a id="sym-1888742"></a>

## google::protobuf::FieldMask::mutable_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 225 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldMask::mutable_paths(int index)
```

[Разбор связанной реализации](symbols-1889.md#sym-1888758)

<a id="sym-1888743"></a>

## google::protobuf::FieldMask::set_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 227 · prototype

```
void google::protobuf::FieldMask::set_paths(int index,Arg_ && value,Args_...args)
```

[Разбор связанной реализации](symbols-1889.md#sym-1888759)

<a id="sym-1888744"></a>

## google::protobuf::FieldMask::add_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 228 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldMask::add_paths()
```

[Разбор связанной реализации](symbols-1889.md#sym-1888756)

<a id="sym-1888745"></a>

## google::protobuf::FieldMask::add_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 230 · prototype

```
void google::protobuf::FieldMask::add_paths(Arg_ && value,Args_...args)
```

[Разбор связанной реализации](symbols-1889.md#sym-1888760)

<a id="sym-1888746"></a>

## google::protobuf::FieldMask::paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 231 · prototype

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::FieldMask::paths() const
```

[Разбор связанной реализации](symbols-1889.md#sym-1888761)

<a id="sym-1888747"></a>

## google::protobuf::FieldMask::mutable_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 232 · prototype

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::FieldMask::mutable_paths()
```

[Разбор связанной реализации](symbols-1889.md#sym-1888762)

<a id="sym-1888748"></a>

## google::protobuf::FieldMask::_internal_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 235 · prototype

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::FieldMask::_internal_paths() const
```

[Разбор связанной реализации](symbols-1889.md#sym-1888763)

<a id="sym-1888749"></a>

## google::protobuf::FieldMask::_internal_mutable_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 236 · prototype

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::FieldMask::_internal_mutable_paths()
```

[Разбор связанной реализации](symbols-1889.md#sym-1888764)

<a id="sym-1888750"></a>

## google::protobuf::FieldMask::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 255 · prototype

```
google::protobuf::FieldMask::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888751"></a>

## google::protobuf::FieldMask::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 256 · prototype

```
google::protobuf::FieldMask::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888752"></a>

## google::protobuf::FieldMask::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 259 · prototype

```
google::protobuf::FieldMask::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const FieldMask & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888753"></a>

## google::protobuf::FieldMask::_internal_paths_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 290 · function

```
int google::protobuf::FieldMask::_internal_paths_size() const
```

AST · строки 290–292

```
291 Возвращает _internal_paths().size()
```

<a id="sym-1888754"></a>

## google::protobuf::FieldMask::paths_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 293 · function

```
int google::protobuf::FieldMask::paths_size() const
```

Возвращает результат _internal_paths_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–295

```
294 Возвращает _internal_paths_size()
```

<a id="sym-1888755"></a>

## google::protobuf::FieldMask::clear_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 296 · function

```
void google::protobuf::FieldMask::clear_paths()
```

AST · строки 296–299

```
297 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
298 Вызывает _impl_.paths_.Clear()
```

<a id="sym-1888756"></a>

## google::protobuf::FieldMask::add_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 300 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldMask::add_paths()
```

AST · строки 300–306

```
302 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
303 Объявляет — std::string* _s = _internal_mutable_paths()->Add();
305 Возвращает _s
```

<a id="sym-1888757"></a>

## google::protobuf::FieldMask::paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 307 · function

```
const std::string & google::protobuf::FieldMask::paths(int index) const
```

Границы Ctags · строки 307–311

```
310 Возвращает _internal_paths().Get(index)
```

<a id="sym-1888758"></a>

## google::protobuf::FieldMask::mutable_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 312 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldMask::mutable_paths(int index)
```

AST · строки 312–316

```
315 Возвращает _internal_mutable_paths()->Mutable(index)
```

<a id="sym-1888759"></a>

## google::protobuf::FieldMask::set_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 318 · function

```
void google::protobuf::FieldMask::set_paths(int index,Arg_ && value,Args_...args)
```

AST · строки 318–322

```
319 Вызывает ::google::protobuf::internal::AssignToString(*_internal_mutable_paths()->Mutable(index), std::forward<Arg_>(value), args... )
```

<a id="sym-1888760"></a>

## google::protobuf::FieldMask::add_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 324 · function

```
void google::protobuf::FieldMask::add_paths(Arg_ && value,Args_...args)
```

AST · строки 324–330

```
325 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
326 Вызывает ::google::protobuf::internal::AddToRepeatedPtrField(*_internal_mutable_paths(), std::forward<Arg_>(value), args... )
```

<a id="sym-1888761"></a>

## google::protobuf::FieldMask::paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 331 · function

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::FieldMask::paths() const
```

Возвращает результат _internal_paths без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 331–335

```
334 Возвращает _internal_paths()
```

<a id="sym-1888762"></a>

## google::protobuf::FieldMask::mutable_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 337 · function

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::FieldMask::mutable_paths()
```

Границы Ctags · строки 337–341

```
339 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
340 Возвращает _internal_mutable_paths()
```

<a id="sym-1888763"></a>

## google::protobuf::FieldMask::_internal_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 343 · function

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::FieldMask::_internal_paths() const
```

AST · строки 343–346

```
344 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
345 Возвращает _impl_.paths_
```

<a id="sym-1888764"></a>

## google::protobuf::FieldMask::_internal_mutable_paths

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/field_mask.pb.h, строка 348 · function

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::FieldMask::_internal_mutable_paths()
```

AST · строки 348–351

```
349 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
350 Возвращает &_impl_.paths_
```

<a id="sym-1888765"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_enum_reflection.h, строка 45 · prototype

```
const EnumDescriptor * google::protobuf::GetEnumDescriptor()
```

Комментарий исходника

```
Returns the EnumDescriptor for enum type E, which must be a
proto-declared enum type.  Code generated by the protocol compiler
will include specializations of this template for each enum type declared.
```

<a id="sym-1888766"></a>

## google::protobuf::internal::ParseNamedEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_enum_reflection.h, строка 52 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::ParseNamedEnum(const EnumDescriptor * descriptor,absl::string_view name,int * value)
```

Комментарий исходника

```
Helper for EnumType_Parse functions: try to parse the string 'name' as
an enum name of the given type, returning true and filling in value on
success, or returning false and leaving value unchanged on failure.
```

<a id="sym-1888767"></a>

## google::protobuf::internal::ParseNamedEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_enum_reflection.h, строка 56 · function

```
bool google::protobuf::internal::ParseNamedEnum(const EnumDescriptor * descriptor,absl::string_view name,EnumType * value)
```

AST · строки 56–62

```
58 Объявляет — int tmp;
59 Если (!ParseNamedEnum(descriptor, name, &tmp))
59   Возвращает false
60 Записывает в *value значение static_cast<EnumType>(tmp)
61 Возвращает true
```

<a id="sym-1888768"></a>

## google::protobuf::internal::NameOfEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_enum_reflection.h, строка 67 · prototype

```
PROTOBUF_EXPORT const std::string & google::protobuf::internal::NameOfEnum(const EnumDescriptor * descriptor,int value)
```

Комментарий исходника

```
Just a wrapper around printing the name of a value. The main point of this
function is not to be inlined, so that you can do this without including
descriptor.h.
```

<a id="sym-1888769"></a>

## google::protobuf::internal::LookUpEnumValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_enum_util.h, строка 48 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::LookUpEnumValue(const EnumEntry * enums,size_t size,absl::string_view name,int * value)
```

Комментарий исходника

```
Looks up a numeric enum value given the string name.
```

<a id="sym-1888770"></a>

## google::protobuf::internal::LookUpEnumName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_enum_util.h, строка 52 · prototype

```
PROTOBUF_EXPORT int google::protobuf::internal::LookUpEnumName(const EnumEntry * enums,const int * sorted_indices,size_t size,int value)
```

Комментарий исходника

```
Looks up an enum name given the numeric value.
```

<a id="sym-1888771"></a>

## google::protobuf::internal::InitializeEnumStrings

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_enum_util.h, строка 57 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::InitializeEnumStrings(const EnumEntry * enums,const int * sorted_indices,size_t size,internal::ExplicitlyConstructed<std::string> * enum_strings)
```

Комментарий исходника

```
Initializes the list of enum names in std::string form.
```

<a id="sym-1888772"></a>

## google::protobuf::internal::ValidateEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_enum_util.h, строка 74 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::ValidateEnum(int value,const uint32_t * data)
```

Комментарий исходника

```
The enum validation format is split in 3 parts:
- A dense sequence, with start+length
- A variable size presence bitmap (in increments of 32 bits)
- A variable size sorted int32_t set for everything else.

The values are as follows:

0 - [ sequence start (int16_t) ] | [ sequence size (uint16_t) ] << 16
1 - [ bitmap size in bits (uint16_t) ] | [ ordered size (uint16_t) ] << 16
x - [ variable length bitmap ]
y - [ variable length of int32_t values ]

where the bitmap starts right after the end of the sequence.
```

<a id="sym-1888773"></a>

## google::protobuf::internal::GenerateEnumData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_enum_util.h, строка 75 · prototype

```
PROTOBUF_EXPORT std::vector<uint32_t> google::protobuf::internal::GenerateEnumData(absl::Span<const int32_t> values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888774"></a>

## google::protobuf::internal::ValidateEnumInlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_enum_util.h, строка 78 · function

```
PROTOBUF_ALWAYS_INLINE bool google::protobuf::internal::ValidateEnumInlined(int value,const uint32_t * data)
```

AST · строки 78–106

```
80 Объявляет — const int16_t min_seq = static_cast<int16_t>(data[0] & 0xFFFF);
81 Объявляет — const uint16_t length_seq = static_cast<uint16_t>(data[0] >> 16);
82 Объявляет — uint64_t adjusted = static_cast<uint64_t>(static_cast<int64_t>(value)) - min_seq;
85 Если (ABSL_PREDICT_TRUE(adjusted < length_seq))
86   Возвращает true
89 Объявляет — const uint16_t length_bitmap = static_cast<uint16_t>(data[1] & 0xFFFF);
90 Обновляет adjusted операцией -= с length_seq
92 Если (ABSL_PREDICT_TRUE(adjusted < length_bitmap))
93   Возвращает ((data[2 + (adjusted / 32)] >> (adjusted % 32)) & 1) == 1
97 Объявляет — const uint16_t num_ordered = static_cast<uint16_t>(data[1] >> 16);
98 Обновляет data операцией += с 2 + length_bitmap / 32
99 Объявляет — size_t pos = 0;
100 Цикл с условием — while (pos < num_ordered)
101   Объявляет — const int32_t sample = static_cast<int32_t>(data[pos]);
102   Если (sample == value)
102     Возвращает true
103   Записывает в pos значение 2 * pos + (sample > value ? 1 : 2)
105 Возвращает false
```

<a id="sym-1888775"></a>

## google::protobuf::internal::ZeroFieldsBase::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_bases.h, строка 34 · function

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::internal::ZeroFieldsBase::Clear()
```

Передаёт управление Clear с аргументами *this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 34–34

```
34 Вызывает Clear(*this)
```

<a id="sym-1888776"></a>

## google::protobuf::internal::ZeroFieldsBase::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_bases.h, строка 35 · function

```
size_t google::protobuf::internal::ZeroFieldsBase::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает ByteSizeLong(*this)
```

<a id="sym-1888777"></a>

## google::protobuf::internal::ZeroFieldsBase::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_bases.h, строка 36 · function

```
int google::protobuf::internal::ZeroFieldsBase::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1888778"></a>

## google::protobuf::internal::ZeroFieldsBase::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_bases.h, строка 37 · function

```
::uint8_t * google::protobuf::internal::ZeroFieldsBase::_InternalSerialize(::uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1888779"></a>

## google::protobuf::internal::ZeroFieldsBase::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_bases.h, строка 46 · prototype

```
void google::protobuf::internal::ZeroFieldsBase::SharedDtor(MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888780"></a>

## google::protobuf::internal::ZeroFieldsBase::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_bases.h, строка 47 · prototype

```
void google::protobuf::internal::ZeroFieldsBase::MergeImpl(MessageLite & to,const MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888781"></a>

## google::protobuf::internal::ZeroFieldsBase::CopyImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_bases.h, строка 48 · prototype

```
void google::protobuf::internal::ZeroFieldsBase::CopyImpl(Message & to,const Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888782"></a>

## google::protobuf::internal::ZeroFieldsBase::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_bases.h, строка 49 · prototype

```
void google::protobuf::internal::ZeroFieldsBase::InternalSwap(ZeroFieldsBase * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888783"></a>

## google::protobuf::internal::ZeroFieldsBase::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_bases.h, строка 50 · prototype

```
void google::protobuf::internal::ZeroFieldsBase::Clear(MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888784"></a>

## google::protobuf::internal::ZeroFieldsBase::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_bases.h, строка 51 · prototype

```
size_t google::protobuf::internal::ZeroFieldsBase::ByteSizeLong(const MessageLite & base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888785"></a>

## google::protobuf::internal::ZeroFieldsBase::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_bases.h, строка 52 · prototype

```
::uint8_t * google::protobuf::internal::ZeroFieldsBase::_InternalSerialize(const MessageLite & msg,::uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888786"></a>

## google::protobuf::internal::ReflectionSchema::GetObjectSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 115 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::GetObjectSize() const
```

AST · строки 115–115

```
115 Возвращает static_cast<uint32_t>(object_size_)
```

<a id="sym-1888787"></a>

## google::protobuf::internal::ReflectionSchema::InRealOneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 117 · function

```
bool google::protobuf::internal::ReflectionSchema::InRealOneof(const FieldDescriptor * field) const
```

Возвращает результат field->real_containing_oneof без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–119

```
118 Возвращает field->real_containing_oneof()
```

<a id="sym-1888788"></a>

## google::protobuf::internal::ReflectionSchema::GetFieldOffsetNonOneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 123 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::GetFieldOffsetNonOneof(const FieldDescriptor * field) const
```

AST · строки 123–126

```
124 Вызывает ABSL_DCHECK(!InRealOneof(field))
125 Возвращает OffsetValue(offsets_[field->index()], field->type())
```

<a id="sym-1888789"></a>

## google::protobuf::internal::ReflectionSchema::GetFieldOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 129 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::GetFieldOffset(const FieldDescriptor * field) const
```

AST · строки 129–138

```
130 Если (InRealOneof(field))
131   Объявляет — size_t offset = static_cast<size_t>(field->containing_type()->field_count()) + field->containing_oneof()->index();
134   Возвращает OffsetValue(offsets_[offset], field->type())
135 Иначе
136   Возвращает GetFieldOffsetNonOneof(field)
```

<a id="sym-1888790"></a>

## google::protobuf::internal::ReflectionSchema::IsFieldInlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 140 · function

```
bool google::protobuf::internal::ReflectionSchema::IsFieldInlined(const FieldDescriptor * field) const
```

AST · строки 140–142

```
141 Возвращает Inlined(offsets_[field->index()], field->type())
```

<a id="sym-1888791"></a>

## google::protobuf::internal::ReflectionSchema::GetOneofCaseOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 144 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::GetOneofCaseOffset(const OneofDescriptor * oneof_descriptor) const
```

AST · строки 144–149

```
145 Возвращает static_cast<uint32_t>(oneof_case_offset_) + static_cast<uint32_t>( static_cast<size_t>(oneof_descriptor->index()) * sizeof(uint32_t))
```

<a id="sym-1888792"></a>

## google::protobuf::internal::ReflectionSchema::HasHasbits

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 155 · function

```
bool google::protobuf::internal::ReflectionSchema::HasHasbits() const
```

Результат определяет оператор != для левого операнда has_bits_offset_ и правого операнда -1.

AST · строки 155–155

```
155 Возвращает has_bits_offset_ != -1
```

<a id="sym-1888793"></a>

## google::protobuf::internal::ReflectionSchema::HasBitIndex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 158 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::HasBitIndex(const FieldDescriptor * field) const
```

AST · строки 158–163

```
159 Вызывает ABSL_DCHECK(!field->is_extension())
160 Если (has_bits_offset_ == -1)
160   Возвращает static_cast<uint32_t>(-1)
161 Вызывает ABSL_DCHECK(HasHasbits())
162 Возвращает has_bit_indices_[field->index()]
```

<a id="sym-1888794"></a>

## google::protobuf::internal::ReflectionSchema::HasBitsOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 166 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::HasBitsOffset() const
```

AST · строки 166–169

```
167 Вызывает ABSL_DCHECK(HasHasbits())
168 Возвращает static_cast<uint32_t>(has_bits_offset_)
```

<a id="sym-1888795"></a>

## google::protobuf::internal::ReflectionSchema::HasInlinedString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 171 · function

```
bool google::protobuf::internal::ReflectionSchema::HasInlinedString() const
```

Результат определяет оператор != для левого операнда inlined_string_donated_offset_ и правого операнда -1.

AST · строки 171–171

```
171 Возвращает inlined_string_donated_offset_ != -1
```

<a id="sym-1888796"></a>

## google::protobuf::internal::ReflectionSchema::InlinedStringIndex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 175 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::InlinedStringIndex(const FieldDescriptor * field) const
```

AST · строки 175–178

```
176 Вызывает ABSL_DCHECK(HasInlinedString())
177 Возвращает inlined_string_indices_[field->index()]
```

<a id="sym-1888797"></a>

## google::protobuf::internal::ReflectionSchema::InlinedStringDonatedOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 181 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::InlinedStringDonatedOffset() const
```

AST · строки 181–184

```
182 Вызывает ABSL_DCHECK(HasInlinedString())
183 Возвращает static_cast<uint32_t>(inlined_string_donated_offset_)
```

<a id="sym-1888798"></a>

## google::protobuf::internal::ReflectionSchema::GetMetadataOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 190 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::GetMetadataOffset() const
```

AST · строки 190–192

```
191 Возвращает static_cast<uint32_t>(metadata_offset_)
```

<a id="sym-1888799"></a>

## google::protobuf::internal::ReflectionSchema::HasExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 195 · function

```
bool google::protobuf::internal::ReflectionSchema::HasExtensionSet() const
```

Результат определяет оператор != для левого операнда extensions_offset_ и правого операнда -1.

AST · строки 195–195

```
195 Возвращает extensions_offset_ != -1
```

<a id="sym-1888800"></a>

## google::protobuf::internal::ReflectionSchema::GetExtensionSetOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 198 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::GetExtensionSetOffset() const
```

AST · строки 198–201

```
199 Вызывает ABSL_DCHECK(HasExtensionSet())
200 Возвращает static_cast<uint32_t>(extensions_offset_)
```

<a id="sym-1888801"></a>

## google::protobuf::internal::ReflectionSchema::GetWeakFieldMapOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 205 · function

```
int google::protobuf::internal::ReflectionSchema::GetWeakFieldMapOffset() const
```

AST · строки 205–205

```
205 Возвращает weak_field_map_offset_
```

<a id="sym-1888802"></a>

## google::protobuf::internal::ReflectionSchema::IsDefaultInstance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 207 · function

```
bool google::protobuf::internal::ReflectionSchema::IsDefaultInstance(const Message & message) const
```

AST · строки 207–209

```
208 Возвращает &message == default_instance_
```

<a id="sym-1888803"></a>

## google::protobuf::internal::ReflectionSchema::GetFieldDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 213 · function

```
const void * google::protobuf::internal::ReflectionSchema::GetFieldDefault(const FieldDescriptor * field) const
```

AST · строки 213–216

```
214 Возвращает reinterpret_cast<const uint8_t*>(default_instance_) + OffsetValue(offsets_[field->index()], field->type())
```

<a id="sym-1888804"></a>

## google::protobuf::internal::ReflectionSchema::IsEagerlyVerifiedLazyField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 219 · function

```
bool google::protobuf::internal::ReflectionSchema::IsEagerlyVerifiedLazyField(const FieldDescriptor * field) const
```

AST · строки 219–223

```
220 Вызывает ABSL_DCHECK_EQ(field->type(), FieldDescriptor::TYPE_MESSAGE)
221 Операция — (void)field
222 Возвращает false
```

<a id="sym-1888805"></a>

## google::protobuf::internal::ReflectionSchema::IsSplit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 225 · function

```
bool google::protobuf::internal::ReflectionSchema::IsSplit() const
```

Результат определяет оператор != для левого операнда split_offset_ и правого операнда -1.

AST · строки 225–225

```
225 Возвращает split_offset_ != -1
```

<a id="sym-1888806"></a>

## google::protobuf::internal::ReflectionSchema::IsSplit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 227 · function

```
bool google::protobuf::internal::ReflectionSchema::IsSplit(const FieldDescriptor * field) const
```

AST · строки 227–230

```
228 Возвращает split_offset_ != -1 && (offsets_[field->index()] & kSplitFieldOffsetMask) != 0
```

<a id="sym-1888807"></a>

## google::protobuf::internal::ReflectionSchema::SplitOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 233 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::SplitOffset() const
```

AST · строки 233–236

```
234 Вызывает ABSL_DCHECK(IsSplit())
235 Возвращает static_cast<uint32_t>(split_offset_)
```

<a id="sym-1888808"></a>

## google::protobuf::internal::ReflectionSchema::SizeofSplit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 238 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::SizeofSplit() const
```

AST · строки 238–241

```
239 Вызывает ABSL_DCHECK(IsSplit())
240 Возвращает static_cast<uint32_t>(sizeof_split_)
```

<a id="sym-1888809"></a>

## google::protobuf::internal::ReflectionSchema::HasWeakFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 244 · function

```
bool google::protobuf::internal::ReflectionSchema::HasWeakFields() const
```

Результат определяет оператор > для левого операнда weak_field_map_offset_ и правого операнда 0.

AST · строки 244–244

```
244 Возвращает weak_field_map_offset_ > 0
```

<a id="sym-1888810"></a>

## google::protobuf::internal::ReflectionSchema::OffsetValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 268 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::OffsetValue(uint32_t v,FieldDescriptor::Type type)
```

AST · строки 268–275

```
269 Если (type == FieldDescriptor::TYPE_MESSAGE || type == FieldDescriptor::TYPE_STRING || type == FieldDescriptor::TYPE_BYTES)
272   Возвращает v & (~kSplitFieldOffsetMask) & (~kInlinedMask) & (~kLazyMask)
274 Возвращает v & (~kSplitFieldOffsetMask)
```

<a id="sym-1888811"></a>

## google::protobuf::internal::ReflectionSchema::Inlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 277 · function

```
bool google::protobuf::internal::ReflectionSchema::Inlined(uint32_t v,FieldDescriptor::Type type)
```

AST · строки 277–285

```
278 Если (type == FieldDescriptor::TYPE_STRING || type == FieldDescriptor::TYPE_BYTES)
280   Возвращает (v & kInlinedMask) != 0u
281 Иначе
283   Возвращает false
```

<a id="sym-1888812"></a>

## google::protobuf::internal::AssignDescriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 327 · prototype

```
void PROTOBUF_EXPORT google::protobuf::internal::AssignDescriptors(const DescriptorTable * table)
```

Комментарий исходника

```
AssignDescriptors() pulls the compiled FileDescriptor from the DescriptorPool
and uses it to populate all of the global variables which store pointers to
the descriptor objects.  It also constructs the reflection objects.  It is
called the first time anyone calls descriptor() or GetReflection() on one of
the types defined in the file.  AssignDescriptors() is thread-safe.
```

<a id="sym-1888813"></a>

## google::protobuf::internal::AssignDescriptorsOnceInnerCall

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 330 · prototype

```
void PROTOBUF_EXPORT google::protobuf::internal::AssignDescriptorsOnceInnerCall(const DescriptorTable * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888814"></a>

## google::protobuf::internal::UnknownFieldSetSerializer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 333 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::UnknownFieldSetSerializer(const uint8_t * base,uint32_t offset,uint32_t tag,uint32_t has_offset,io::CodedOutputStream * output)
```

Комментарий исходника

```
These cannot be in lite so we put them in the reflection.
```

<a id="sym-1888815"></a>

## google::protobuf::internal::InitializeFileDescriptorDefaultInstances

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 338 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InitializeFileDescriptorDefaultInstances()
```

Реализация для этой записи пока не установлена.

<a id="sym-1888816"></a>

## google::protobuf::internal::AddDescriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 340 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::AddDescriptors(const DescriptorTable * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888817"></a>

## google::protobuf::internal::AddDescriptorsRunner::AddDescriptorsRunner

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 343 · prototype

```
google::protobuf::internal::AddDescriptorsRunner::AddDescriptorsRunner(const DescriptorTable * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888818"></a>

## google::protobuf::internal::GetPrototypeForWeakDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 350 · prototype

```
const Message * google::protobuf::internal::GetPrototypeForWeakDescriptor(const DescriptorTable * table,int index,bool force_build)
```

Комментарий исходника

```
Retrieves the existing prototype out of a descriptor table.
If it doesn't exist:
- If force_build is true, asks the generated message factory for one.
- Otherwise, return null
```

<a id="sym-1888819"></a>

## google::protobuf::internal::NameOfDenseEnumSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 359 · prototype

```
PROTOBUF_EXPORT const std::string & google::protobuf::internal::NameOfDenseEnumSlow(int v,DenseEnumCacheInfo *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 378](symbols-1889.md#sym-1888820)

<a id="sym-1888820"></a>

## google::protobuf::internal::NameOfDenseEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 368 · function

```
const std::string & google::protobuf::internal::NameOfDenseEnum(int v)
```

Границы Ctags · строки 368–379

```
369 Операция — static_assert(max_val - min_val >= 0, "Too many enums between min and max.");
370 Объявляет — static DenseEnumCacheInfo deci = {/* atomic ptr */ {}, min_val, max_val, descriptor_fn};
372 Объявляет — const std::string** cache = deci.cache.load(std::memory_order_acquire );
373 Если (ABSL_PREDICT_TRUE(cache != nullptr))
374   Если (ABSL_PREDICT_TRUE(v >= min_val && v <= max_val))
375     Возвращает *cache[v - min_val]
378 Возвращает NameOfDenseEnumSlow(v, &deci)
```

<a id="sym-1888821"></a>

## google::protobuf::internal::SplitFieldHasExtraIndirection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_reflection.h, строка 383 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::SplitFieldHasExtraIndirection(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns whether this type of field is stored in the split struct as a raw
pointer.
```

<a id="sym-1888822"></a>

## google::protobuf::internal::TcFieldData::TcFieldData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 37 · function

```
google::protobuf::internal::TcFieldData::TcFieldData()
```

AST · строки 37–37

```
37 Инициализирует — : data(0)
37 Пустое тело функции.
```

<a id="sym-1888823"></a>

## google::protobuf::internal::TcFieldData::TcFieldData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 38 · function

```
google::protobuf::internal::TcFieldData::TcFieldData(uint64_t data)
```

AST · строки 38–38

```
38 Инициализирует — : data(data)
38 Пустое тело функции.
```

<a id="sym-1888824"></a>

## google::protobuf::internal::TcFieldData::TcFieldData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 41 · function

```
google::protobuf::internal::TcFieldData::TcFieldData(uint16_t coded_tag,uint8_t hasbit_idx,uint8_t aux_idx,uint16_t offset)
```

AST · строки 41–46

```
43 Инициализирует — : data(uint64_t{offset} << 48 | // uint64_t{aux_idx} << 24 | // uint64_t{hasbit_idx} << 16 | // uint64_t{coded_tag})
46 Пустое тело функции.
```

<a id="sym-1888825"></a>

## google::protobuf::internal::TcFieldData::TcFieldData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 64 · function

```
google::protobuf::internal::TcFieldData::TcFieldData(DefaultInit)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1888826"></a>

## google::protobuf::internal::TcFieldData::coded_tag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 82 · function

```
TagType google::protobuf::internal::TcFieldData::coded_tag() const
```

AST · строки 82–84

```
83 Возвращает static_cast<TagType>(data)
```

<a id="sym-1888827"></a>

## google::protobuf::internal::TcFieldData::hasbit_idx

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 85 · function

```
uint8_t google::protobuf::internal::TcFieldData::hasbit_idx() const
```

AST · строки 85–85

```
85 Возвращает static_cast<uint8_t>(data >> 16)
```

<a id="sym-1888828"></a>

## google::protobuf::internal::TcFieldData::aux_idx

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 86 · function

```
uint8_t google::protobuf::internal::TcFieldData::aux_idx() const
```

AST · строки 86–86

```
86 Возвращает static_cast<uint8_t>(data >> 24)
```

<a id="sym-1888829"></a>

## google::protobuf::internal::TcFieldData::offset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 87 · function

```
uint16_t google::protobuf::internal::TcFieldData::offset() const
```

AST · строки 87–87

```
87 Возвращает static_cast<uint16_t>(data >> 48)
```

<a id="sym-1888830"></a>

## google::protobuf::internal::TcFieldData::TcFieldData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 91 · function

```
google::protobuf::internal::TcFieldData::TcFieldData(uint16_t coded_tag,uint16_t nonfield_info)
```

AST · строки 91–93

```
92 Инициализирует — : data(uint64_t{nonfield_info} << 16 | // uint64_t{coded_tag})
93 Пустое тело функции.
```

<a id="sym-1888831"></a>

## google::protobuf::internal::TcFieldData::decoded_tag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 108 · function

```
uint16_t google::protobuf::internal::TcFieldData::decoded_tag() const
```

AST · строки 108–108

```
108 Возвращает static_cast<uint16_t>(data >> 16)
```

<a id="sym-1888832"></a>

## google::protobuf::internal::TcFieldData::tag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 122 · function

```
uint32_t google::protobuf::internal::TcFieldData::tag() const
```

AST · строки 122–122

```
122 Возвращает static_cast<uint32_t>(data)
```

<a id="sym-1888833"></a>

## google::protobuf::internal::TcFieldData::entry_offset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 123 · function

```
uint32_t google::protobuf::internal::TcFieldData::entry_offset() const
```

AST · строки 123–123

```
123 Возвращает static_cast<uint32_t>(data >> 32)
```

<a id="sym-1888834"></a>

## google::protobuf::internal::MapTypeCard::MapTypeCard

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 155 · prototype

```
google::protobuf::internal::MapTypeCard::MapTypeCard()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1888835"></a>

## google::protobuf::internal::MapTypeCard::MapTypeCard

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 156 · function

```
google::protobuf::internal::MapTypeCard::MapTypeCard(int number,WireFormatLite::WireType wiretype,bool is_signed,bool is_zigzag,bool is_utf8)
```

AST · строки 156–161

```
158 Инициализирует — : tag_(static_cast<uint8_t>(WireFormatLite::MakeTag(number, wiretype))), is_signed_(is_signed), is_zigzag_(is_zigzag), is_utf8_(is_utf8)
161 Пустое тело функции.
```

<a id="sym-1888836"></a>

## google::protobuf::internal::MapTypeCard::tag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 163 · function

```
uint8_t google::protobuf::internal::MapTypeCard::tag() const
```

AST · строки 163–163

```
163 Возвращает tag_
```

<a id="sym-1888837"></a>

## google::protobuf::internal::MapTypeCard::wiretype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 165 · function

```
WireFormatLite::WireType google::protobuf::internal::MapTypeCard::wiretype() const
```

AST · строки 165–167

```
166 Возвращает static_cast<WireFormatLite::WireType>(tag_ & 7)
```

<a id="sym-1888838"></a>

## google::protobuf::internal::MapTypeCard::is_signed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 169 · function

```
bool google::protobuf::internal::MapTypeCard::is_signed() const
```

AST · строки 169–169

```
169 Возвращает is_signed_
```

<a id="sym-1888839"></a>

## google::protobuf::internal::MapTypeCard::is_zigzag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 171 · function

```
bool google::protobuf::internal::MapTypeCard::is_zigzag() const
```

AST · строки 171–174

```
172 Вызывает ABSL_DCHECK(wiretype() == WireFormatLite::WIRETYPE_VARINT)
173 Возвращает is_zigzag_
```

<a id="sym-1888840"></a>

## google::protobuf::internal::MapTypeCard::is_utf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 175 · function

```
bool google::protobuf::internal::MapTypeCard::is_utf8() const
```

AST · строки 175–178

```
176 Вызывает ABSL_DCHECK(wiretype() == WireFormatLite::WIRETYPE_LENGTH_DELIMITED)
177 Возвращает is_utf8_
```

<a id="sym-1888841"></a>

## google::protobuf::internal::MakeMapTypeCard

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 188 · function

```
MapTypeCard google::protobuf::internal::MakeMapTypeCard(int number,WireFormatLite::FieldType type)
```

AST · строки 188–241

```
190 Выбор ветви — switch (type)
191   Ветка WireFormatLite::TYPE_FLOAT
192     Возвращает {number, WireFormatLite::WIRETYPE_FIXED32, true, false, false}
193   Ветка WireFormatLite::TYPE_FIXED32
194     Возвращает {number, WireFormatLite::WIRETYPE_FIXED32, false, false, false}
195   Ветка WireFormatLite::TYPE_SFIXED32
196     Возвращает {number, WireFormatLite::WIRETYPE_FIXED32, true, false, false}
198   Ветка WireFormatLite::TYPE_DOUBLE
199     Возвращает {number, WireFormatLite::WIRETYPE_FIXED64, true, false, false}
200   Ветка WireFormatLite::TYPE_FIXED64
201     Возвращает {number, WireFormatLite::WIRETYPE_FIXED64, false, false, false}
202   Ветка WireFormatLite::TYPE_SFIXED64
203     Возвращает {number, WireFormatLite::WIRETYPE_FIXED64, true, false, false}
205   Ветка WireFormatLite::TYPE_BOOL
206     Возвращает {number, WireFormatLite::WIRETYPE_VARINT, false, false, false}
208   Ветка WireFormatLite::TYPE_ENUM
210     Возвращает {number, WireFormatLite::WIRETYPE_VARINT, true, false, false}
211   Ветка WireFormatLite::TYPE_INT32
212     Возвращает {number, WireFormatLite::WIRETYPE_VARINT, true, false, false}
213   Ветка WireFormatLite::TYPE_UINT32
214     Возвращает {number, WireFormatLite::WIRETYPE_VARINT, false, false, false}
216   Ветка WireFormatLite::TYPE_INT64
217     Возвращает {number, WireFormatLite::WIRETYPE_VARINT, true, false, false}
218   Ветка WireFormatLite::TYPE_UINT64
219     Возвращает {number, WireFormatLite::WIRETYPE_VARINT, false, false, false}
221   Ветка WireFormatLite::TYPE_SINT32
222     Возвращает {number, WireFormatLite::WIRETYPE_VARINT, true, true, false}
223   Ветка WireFormatLite::TYPE_SINT64
224     Возвращает {number, WireFormatLite::WIRETYPE_VARINT, true, true, false}
226   Ветка WireFormatLite::TYPE_STRING
227     Возвращает {number, WireFormatLite::WIRETYPE_LENGTH_DELIMITED, false, false, true}
229   Ветка WireFormatLite::TYPE_BYTES
230     Возвращает {number, WireFormatLite::WIRETYPE_LENGTH_DELIMITED, false, false, false}
233   Ветка WireFormatLite::TYPE_MESSAGE
234     Возвращает {number, WireFormatLite::WIRETYPE_LENGTH_DELIMITED, false, false, false}
237   Ветка WireFormatLite::TYPE_GROUP
238   Ветка default
239     Вызывает Unreachable()
```

<a id="sym-1888842"></a>

## google::protobuf::internal::TcParseTableBase::TcParseTableBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 299 · function

```
google::protobuf::internal::TcParseTableBase::TcParseTableBase(uint16_t has_bits_offset,uint16_t extension_offset,uint32_t max_field_number,uint8_t fast_idx_mask,uint16_t lookup_table_offset,uint32_t skipmap32,uint32_t field_entries_offset,uint16_t num_field_entries,uint16_t num_aux_entries,uint32_t aux_offset,const ClassData * class_data,PostLoopHandler post_loop_handler,TailCallParseFunc fallback,const TcParseTableBase * to_prefetch)
```

AST · строки 299–333

```
314 Инициализирует — : has_bits_offset(has_bits_offset), extension_offset(extension_offset), max_field_number(max_field_number), fast_idx_mask(fast_idx_mask), has_post_loop_handler(post_loop_handler != nullptr), lookup_table_offset(lookup_table_offset), skipmap32(skipmap32), field_entries_offset(field_entries_offset), num_field_entries(num_field_entries), num_aux_entries(num_aux_entries), aux_offset(aux_offset), class_data(class_data), post_loop_handler(post_loop_handler), fallback(fallback) #ifdef PROTOBUF_PREFETCH_PARSE_TABLE , to_prefetch(to_prefetch)
332 Пустое тело функции.
```

<a id="sym-1888843"></a>

## google::protobuf::internal::TcParseTableBase::FastFieldEntry::FastFieldEntry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 344 · prototype

```
google::protobuf::internal::TcParseTableBase::FastFieldEntry::FastFieldEntry()
```

Явное объявление · строки 344–344

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1888844"></a>

## google::protobuf::internal::TcParseTableBase::FastFieldEntry::FastFieldEntry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 347 · function

```
google::protobuf::internal::TcParseTableBase::FastFieldEntry::FastFieldEntry(TailCallParseFunc func,TcFieldData bits)
```

AST · строки 347–348

```
348 Инициализирует — : target_atomic(func), bits(bits)
348 Пустое тело функции.
```

<a id="sym-1888845"></a>

## google::protobuf::internal::TcParseTableBase::FastFieldEntry::FastFieldEntry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 352 · function

```
google::protobuf::internal::TcParseTableBase::FastFieldEntry::FastFieldEntry(const FastFieldEntry & rhs)
```

AST · строки 352–353

```
353 Инициализирует — : FastFieldEntry(rhs.target(), rhs.bits)
353 Пустое тело функции.
```

<a id="sym-1888846"></a>

## google::protobuf::internal::TcParseTableBase::FastFieldEntry::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 354 · function

```
FastFieldEntry & google::protobuf::internal::TcParseTableBase::FastFieldEntry::operator =(const FastFieldEntry & rhs)
```

Границы Ctags · строки 354–358

```
355 Вызывает SetTarget(rhs.target())
356 Записывает в bits значение rhs.bits
357 Возвращает *this
```

<a id="sym-1888847"></a>

## google::protobuf::internal::TcParseTableBase::FastFieldEntry::target

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 361 · function

```
TailCallParseFunc google::protobuf::internal::TcParseTableBase::FastFieldEntry::target() const
```

Возвращает результат target_atomic.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–363

```
362 Возвращает target_atomic.load(std::memory_order_relaxed)
```

<a id="sym-1888848"></a>

## google::protobuf::internal::TcParseTableBase::FastFieldEntry::SetTarget

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 364 · function

```
void google::protobuf::internal::TcParseTableBase::FastFieldEntry::SetTarget(TailCallParseFunc func) const
```

Возвращает результат target_atomic.store с аргументами func, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–366

```
365 Возвращает target_atomic.store(func, std::memory_order_relaxed)
```

<a id="sym-1888849"></a>

## google::protobuf::internal::TcParseTableBase::fast_entry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 369 · function

```
const FastFieldEntry * google::protobuf::internal::TcParseTableBase::fast_entry(size_t idx) const
```

AST · строки 369–371

```
370 Возвращает reinterpret_cast<const FastFieldEntry*>(this + 1) + idx
```

<a id="sym-1888850"></a>

## google::protobuf::internal::TcParseTableBase::fast_entry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 372 · function

```
FastFieldEntry * google::protobuf::internal::TcParseTableBase::fast_entry(size_t idx)
```

AST · строки 372–374

```
373 Возвращает reinterpret_cast<FastFieldEntry*>(this + 1) + idx
```

<a id="sym-1888851"></a>

## google::protobuf::internal::TcParseTableBase::field_lookup_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 377 · function

```
const uint16_t * google::protobuf::internal::TcParseTableBase::field_lookup_begin() const
```

AST · строки 377–380

```
378 Возвращает reinterpret_cast<const uint16_t*>(reinterpret_cast<uintptr_t>(this) + lookup_table_offset)
```

<a id="sym-1888852"></a>

## google::protobuf::internal::TcParseTableBase::field_lookup_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 381 · function

```
uint16_t * google::protobuf::internal::TcParseTableBase::field_lookup_begin()
```

AST · строки 381–384

```
382 Возвращает reinterpret_cast<uint16_t*>(reinterpret_cast<uintptr_t>(this) + lookup_table_offset)
```

<a id="sym-1888853"></a>

## google::protobuf::internal::TcParseTableBase::field_entries_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 397 · function

```
const FieldEntry * google::protobuf::internal::TcParseTableBase::field_entries_begin() const
```

AST · строки 397–400

```
398 Возвращает reinterpret_cast<const FieldEntry*>( reinterpret_cast<uintptr_t>(this) + field_entries_offset)
```

<a id="sym-1888854"></a>

## google::protobuf::internal::TcParseTableBase::field_entries

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 401 · function

```
absl::Span<const FieldEntry> google::protobuf::internal::TcParseTableBase::field_entries() const
```

AST · строки 401–403

```
402 Возвращает {field_entries_begin(), num_field_entries}
```

<a id="sym-1888855"></a>

## google::protobuf::internal::TcParseTableBase::field_entries_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 404 · function

```
FieldEntry * google::protobuf::internal::TcParseTableBase::field_entries_begin()
```

AST · строки 404–407

```
405 Возвращает reinterpret_cast<FieldEntry*>(reinterpret_cast<uintptr_t>(this) + field_entries_offset)
```

<a id="sym-1888856"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 411 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux()
```

AST · строки 411–411

```
411 Инициализирует — : message_default_p(nullptr)
411 Пустое тело функции.
```

<a id="sym-1888857"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 412 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux(FieldAuxEnumData,const uint32_t * enum_data)
```

AST · строки 412–413

```
413 Инициализирует — : enum_data(enum_data)
413 Пустое тело функции.
```

<a id="sym-1888858"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 414 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux(field_layout::Offset off)
```

AST · строки 414–414

```
414 Инициализирует — : offset(off.off)
414 Пустое тело функции.
```

<a id="sym-1888859"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 415 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux(int16_t range_start,uint16_t range_length)
```

AST · строки 415–416

```
416 Инициализирует — : enum_range{range_start, range_length}
416 Пустое тело функции.
```

<a id="sym-1888860"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 417 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux(const MessageLite * msg)
```

AST · строки 417–417

```
417 Инициализирует — : message_default_p(msg)
417 Пустое тело функции.
```

<a id="sym-1888861"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 418 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux(FieldAuxDefaultMessage,const void * msg)
```

AST · строки 418–419

```
419 Инициализирует — : message_default_p(msg)
419 Пустое тело функции.
```

<a id="sym-1888862"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 420 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux(const TcParseTableBase * table)
```

AST · строки 420–420

```
420 Инициализирует — : table(table)
420 Пустое тело функции.
```

<a id="sym-1888863"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 421 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux(MapAuxInfo map_info)
```

AST · строки 421–421

```
421 Инициализирует — : map_info(map_info)
421 Пустое тело функции.
```

<a id="sym-1888864"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 422 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux(LazyEagerVerifyFnType verify_func)
```

AST · строки 422–423

```
423 Инициализирует — : verify_func(verify_func)
423 Пустое тело функции.
```

<a id="sym-1888865"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::message_default

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 435 · function

```
const MessageLite * google::protobuf::internal::TcParseTableBase::FieldAux::message_default() const
```

AST · строки 435–437

```
436 Возвращает static_cast<const MessageLite*>(message_default_p)
```

<a id="sym-1888866"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::message_default_weak

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 438 · function

```
const MessageLite * google::protobuf::internal::TcParseTableBase::FieldAux::message_default_weak() const
```

AST · строки 438–440

```
439 Возвращает *static_cast<const MessageLite* const*>(message_default_p)
```

<a id="sym-1888867"></a>

## google::protobuf::internal::TcParseTableBase::field_aux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 442 · function

```
const FieldAux * google::protobuf::internal::TcParseTableBase::field_aux(uint32_t idx) const
```

AST · строки 442–446

```
443 Возвращает reinterpret_cast<const FieldAux*>(reinterpret_cast<uintptr_t>(this) + aux_offset) + idx
```

<a id="sym-1888868"></a>

## google::protobuf::internal::TcParseTableBase::field_aux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 447 · function

```
FieldAux * google::protobuf::internal::TcParseTableBase::field_aux(uint32_t idx)
```

AST · строки 447–451

```
448 Возвращает reinterpret_cast<FieldAux*>(reinterpret_cast<uintptr_t>(this) + aux_offset) + idx
```

<a id="sym-1888869"></a>

## google::protobuf::internal::TcParseTableBase::field_aux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 452 · function

```
const FieldAux * google::protobuf::internal::TcParseTableBase::field_aux(const FieldEntry * entry) const
```

Возвращает результат field_aux с аргументами entry->aux_idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–454

```
453 Возвращает field_aux(entry->aux_idx)
```

<a id="sym-1888870"></a>

## google::protobuf::internal::TcParseTableBase::name_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 457 · function

```
const char * google::protobuf::internal::TcParseTableBase::name_data() const
```

AST · строки 457–461

```
458 Возвращает reinterpret_cast<const char*>(reinterpret_cast<uintptr_t>(this) + aux_offset + num_aux_entries * sizeof(FieldAux))
```

<a id="sym-1888871"></a>

## google::protobuf::internal::TcParseTableBase::name_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 462 · function

```
char * google::protobuf::internal::TcParseTableBase::name_data()
```

AST · строки 462–466

```
463 Возвращает reinterpret_cast<char*>(reinterpret_cast<uintptr_t>(this) + aux_offset + num_aux_entries * sizeof(FieldAux))
```

<a id="sym-1888872"></a>

## google::protobuf::internal::TcParseTableBase::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 468 · function

```
const MessageLite * google::protobuf::internal::TcParseTableBase::default_instance() const
```

AST · строки 468–468

```
468 Возвращает class_data->prototype
```

<a id="sym-1888873"></a>

## google::protobuf::internal::offsetof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 534 · prototype

```
static_assert (==sizeof (TcParseTableBase),"Table entries must be laid out after TcParseTableBase.") google::protobuf::internal::offsetof(TcParseTable<1>,fast_entries)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-1888874"></a>

## google::protobuf::internal::StubParseImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 540 · function

```
PROTOBUF_CC const char * google::protobuf::internal::StubParseImpl(PROTOBUF_TC_PARAM_DECL)
```

AST · строки 540–542

```
541 Возвращает func(static_cast<T*>(msg), ptr, ctx)
```

<a id="sym-1888875"></a>

## google::protobuf::internal::CreateStubTcParseTable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_decl.h, строка 546 · function

```
TcParseTable<0> google::protobuf::internal::CreateStubTcParseTable(const ClassData * class_data,TcParseTableBase::PostLoopHandler post_loop_handler=nullptr)
```

AST с фрагментами · строки 546–570

```
549 Возвращает { { 0, // has_bits_offset 0, // extension_offset 0, // max_field_number 0, // fast_idx_mask 0, // lookup_table_offset 0, // skipmap32 0, // field_entries_offset 0, // num_field_entries 0, // num_aux_entries 0, // aux_offset class_data, // post_loop_handler, // nullptr, // fallback #ifdef PROTOBUF_PREFETCH_PARSE_TABLE nullptr, // to_prefetch #endif // PROTOBUF_PREFETCH_PARSE_TABLE }, {{{StubParseImpl<T, func>, {}}}}, }
```

<a id="sym-1888876"></a>

## google::protobuf::internal::TailCallTableInfo::TailCallTableInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_gen.h, строка 56 · prototype

```
google::protobuf::internal::TailCallTableInfo::TailCallTableInfo(const Descriptor * descriptor,const MessageOptions & message_options,absl::Span<const FieldOptions> ordered_fields)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888877"></a>

## google::protobuf::internal::TailCallTableInfo::FastFieldInfo::is_empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_gen.h, строка 82 · function

```
bool google::protobuf::internal::TailCallTableInfo::FastFieldInfo::is_empty() const
```

AST · строки 82–82

```
82 Возвращает absl::holds_alternative<Empty>(data)
```

<a id="sym-1888878"></a>

## google::protobuf::internal::TailCallTableInfo::FastFieldInfo::AsField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_gen.h, строка 83 · function

```
const Field * google::protobuf::internal::TailCallTableInfo::FastFieldInfo::AsField() const
```

AST · строки 83–83

```
83 Возвращает absl::get_if<Field>(&data)
```

<a id="sym-1888879"></a>

## google::protobuf::internal::TailCallTableInfo::FastFieldInfo::AsNonField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_gen.h, строка 84 · function

```
const NonField * google::protobuf::internal::TailCallTableInfo::FastFieldInfo::AsNonField() const
```

AST · строки 84–84

```
84 Возвращает absl::get_if<NonField>(&data)
```

<a id="sym-1888880"></a>

## google::protobuf::internal::TailCallTableInfo::NumToEntryTable::size16

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_gen.h, строка 143 · function

```
int google::protobuf::internal::TailCallTableInfo::NumToEntryTable::size16() const
```

AST · строки 143–150

```
144 Объявляет — int size = 2;
145 Перебор — for (const auto& block : blocks)
147   Обновляет size операцией += с static_cast<int>(3 + block.entries.size() * 2)
149 Возвращает size
```

<a id="sym-1888881"></a>

## google::protobuf::internal::AlignFail

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 255 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::AlignFail(std::integral_constant<size_t,4>,std::uintptr_t address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888882"></a>

## google::protobuf::internal::AlignFail

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 257 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::AlignFail(std::integral_constant<size_t,8>,std::uintptr_t address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888883"></a>

## google::protobuf::internal::AlignFail

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 259 · function

```
void google::protobuf::internal::AlignFail(std::integral_constant<size_t,1>,std::uintptr_t address)
```

AST · строки 259–260

```
260 Пустое тело функции.
```

<a id="sym-1888884"></a>

## google::protobuf::internal::TcParser::GetTable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 380 · function

```
decltype(& T::_table_.header) google::protobuf::internal::TcParser::GetTable()
```

Применяет унарный оператор & к T::_table_.header и возвращает результат.

AST · строки 380–382

```
381 Возвращает &T::_table_.header
```

<a id="sym-1888885"></a>

## google::protobuf::internal::TcParser::ParseMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 384 · function

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::TcParser::ParseMessage(MessageLite * msg,const char * ptr,ParseContext * ctx,const TcParseTableBase * tc_table)
```

AST · строки 384–390

```
387 Возвращает ctx->ParseLengthDelimitedInlined(ptr, [&](const char* ptr) { return ParseLoop(msg, ptr, ctx, tc_table); })
```

<a id="sym-1888886"></a>

## google::protobuf::internal::TcParser::ParseMessage::__anon8ceb1ba60202

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 387 · function

```
google::protobuf::internal::TcParser::ParseMessage::__anon8ceb1ba60202(const char* ptr)
```

Лямбда AST · строки 387–389

```
387 Захват лямбды — [&]
388 Возвращает ParseLoop(msg, ptr, ctx, tc_table)
```

<a id="sym-1888887"></a>

## google::protobuf::internal::TcParser::ParseGroup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 392 · function

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::TcParser::ParseGroup(MessageLite * msg,const char * ptr,ParseContext * ctx,const TcParseTableBase * tc_table,uint32_t start_tag)
```

AST · строки 392–398

```
395 Возвращает ctx->ParseGroupInlined(ptr, start_tag, [&](const char* ptr) { return ParseLoop(msg, ptr, ctx, tc_table); })
```

<a id="sym-1888888"></a>

## google::protobuf::internal::TcParser::ParseGroup::__anon8ceb1ba60302

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 395 · function

```
google::protobuf::internal::TcParser::ParseGroup::__anon8ceb1ba60302(const char* ptr)
```

Лямбда AST · строки 395–397

```
395 Захват лямбды — [&]
396 Возвращает ParseLoop(msg, ptr, ctx, tc_table)
```

<a id="sym-1888889"></a>

## google::protobuf::internal::TcParser::GenericFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 417 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::GenericFallback(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888890"></a>

## google::protobuf::internal::TcParser::GenericFallbackLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 418 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::GenericFallbackLite(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888891"></a>

## google::protobuf::internal::TcParser::ReflectionFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 419 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::ReflectionFallback(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888892"></a>

## google::protobuf::internal::TcParser::ReflectionParseLoop

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 420 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::ReflectionParseLoop(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888893"></a>

## google::protobuf::internal::TcParser::DiscardEverythingFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 425 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::DiscardEverythingFallback(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
This fallback will discard any field that reaches there.
Note that fields parsed via fast/MiniParse are not going to be discarded
even when this is enabled.
```

<a id="sym-1888894"></a>

## google::protobuf::internal::TcParser::MessageSetWireFormatParseLoop

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 430 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::MessageSetWireFormatParseLoop(PROTOBUF_TC_PARAM_NO_DATA_DECL)
```

Комментарий исходника

```
These follow the "fast" function ABI but implement the whole loop for
message_set_wire_format types.
```

<a id="sym-1888895"></a>

## google::protobuf::internal::TcParser::MessageSetWireFormatParseLoopLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 432 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::MessageSetWireFormatParseLoopLite(PROTOBUF_TC_PARAM_NO_DATA_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888896"></a>

## google::protobuf::internal::TcParser::ParseLoop

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 435 · prototype

```
const char * google::protobuf::internal::TcParser::ParseLoop(MessageLite * msg,const char * ptr,ParseContext * ctx,const TcParseTableBase * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888897"></a>

## google::protobuf::internal::TcParser::ParseLoopPreserveNone

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 438 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::ParseLoopPreserveNone(MessageLite * msg,const char * ptr,ParseContext * ctx,const TcParseTableBase * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888898"></a>

## google::protobuf::internal::TcParser::FastF32S1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 449 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastF32S1(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Fixed:
```

<a id="sym-1888899"></a>

## google::protobuf::internal::TcParser::FastF32S2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 451 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastF32S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888900"></a>

## google::protobuf::internal::TcParser::FastF32R1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 453 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastF32R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888901"></a>

## google::protobuf::internal::TcParser::FastF32R2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 455 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastF32R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888902"></a>

## google::protobuf::internal::TcParser::FastF32P1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 457 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastF32P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888903"></a>

## google::protobuf::internal::TcParser::FastF32P2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 459 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastF32P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888904"></a>

## google::protobuf::internal::TcParser::FastF64S1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 461 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastF64S1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888905"></a>

## google::protobuf::internal::TcParser::FastF64S2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 463 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastF64S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888906"></a>

## google::protobuf::internal::TcParser::FastF64R1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 465 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastF64R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888907"></a>

## google::protobuf::internal::TcParser::FastF64R2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 467 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastF64R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888908"></a>

## google::protobuf::internal::TcParser::FastF64P1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 469 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastF64P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888909"></a>

## google::protobuf::internal::TcParser::FastF64P2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 471 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastF64P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888910"></a>

## google::protobuf::internal::TcParser::FastV8S1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 475 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV8S1(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Varint:
```

<a id="sym-1888911"></a>

## google::protobuf::internal::TcParser::FastV8S2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 477 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV8S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888912"></a>

## google::protobuf::internal::TcParser::FastV8R1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 479 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV8R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888913"></a>

## google::protobuf::internal::TcParser::FastV8R2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 481 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV8R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888914"></a>

## google::protobuf::internal::TcParser::FastV8P1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 483 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV8P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888915"></a>

## google::protobuf::internal::TcParser::FastV8P2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 485 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV8P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888916"></a>

## google::protobuf::internal::TcParser::FastV32S1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 487 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV32S1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888917"></a>

## google::protobuf::internal::TcParser::FastV32S2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 489 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV32S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888918"></a>

## google::protobuf::internal::TcParser::FastV32R1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 491 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV32R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888919"></a>

## google::protobuf::internal::TcParser::FastV32R2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 493 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV32R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888920"></a>

## google::protobuf::internal::TcParser::FastV32P1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 495 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV32P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888921"></a>

## google::protobuf::internal::TcParser::FastV32P2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 497 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV32P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888922"></a>

## google::protobuf::internal::TcParser::FastV64S1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 499 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV64S1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888923"></a>

## google::protobuf::internal::TcParser::FastV64S2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 501 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV64S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888924"></a>

## google::protobuf::internal::TcParser::FastV64R1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 503 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV64R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888925"></a>

## google::protobuf::internal::TcParser::FastV64R2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 505 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV64R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888926"></a>

## google::protobuf::internal::TcParser::FastV64P1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 507 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV64P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888927"></a>

## google::protobuf::internal::TcParser::FastV64P2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 509 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastV64P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888928"></a>

## google::protobuf::internal::TcParser::FastZ32S1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 513 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastZ32S1(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Varint (with zigzag):
```

<a id="sym-1888929"></a>

## google::protobuf::internal::TcParser::FastZ32S2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 515 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastZ32S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888930"></a>

## google::protobuf::internal::TcParser::FastZ32R1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 517 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastZ32R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888931"></a>

## google::protobuf::internal::TcParser::FastZ32R2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 519 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastZ32R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888932"></a>

## google::protobuf::internal::TcParser::FastZ32P1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 521 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastZ32P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888933"></a>

## google::protobuf::internal::TcParser::FastZ32P2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 523 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastZ32P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888934"></a>

## google::protobuf::internal::TcParser::FastZ64S1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 525 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastZ64S1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888935"></a>

## google::protobuf::internal::TcParser::FastZ64S2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 527 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastZ64S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888936"></a>

## google::protobuf::internal::TcParser::FastZ64R1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 529 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastZ64R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888937"></a>

## google::protobuf::internal::TcParser::FastZ64R2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 531 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastZ64R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888938"></a>

## google::protobuf::internal::TcParser::FastZ64P1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 533 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastZ64P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888939"></a>

## google::protobuf::internal::TcParser::FastZ64P2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 535 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastZ64P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888940"></a>

## google::protobuf::internal::TcParser::SingularVarintNoZag1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 539 · function

```
TailCallParseFunc google::protobuf::internal::TcParser::SingularVarintNoZag1()
```

AST · строки 539–553

```
540 Если (sizeof(FieldType) == 1)
541   Возвращает &FastV8S1
543 Если (sizeof(FieldType) == 4)
544   Возвращает &FastV32S1
546 Если (sizeof(FieldType) == 8)
547   Возвращает &FastV64S1
549 Операция — static_assert(sizeof(FieldType) == 1 || sizeof(FieldType) == 4 || sizeof(FieldType) == 8, "");
552 Операция — ABSL_LOG(FATAL) << "This should be unreachable"
```

<a id="sym-1888941"></a>

## google::protobuf::internal::TcParser::FastErS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 560 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastErS1(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Functions referenced by generated fast tables (closed enum):
E: closed enum (N.B.: open enums use V32, above)
r: enum range  v: enum validator (ValidateEnum function)
S: singular   R: repeated   P: packed
1/2: tag length (bytes)
```

<a id="sym-1888942"></a>

## google::protobuf::internal::TcParser::FastErS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 562 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastErS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888943"></a>

## google::protobuf::internal::TcParser::FastErR1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 564 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastErR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888944"></a>

## google::protobuf::internal::TcParser::FastErR2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 566 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastErR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888945"></a>

## google::protobuf::internal::TcParser::FastErP1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 568 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastErP1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888946"></a>

## google::protobuf::internal::TcParser::FastErP2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 570 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastErP2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888947"></a>

## google::protobuf::internal::TcParser::FastEvS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 572 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEvS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888948"></a>

## google::protobuf::internal::TcParser::FastEvS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 574 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEvS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888949"></a>

## google::protobuf::internal::TcParser::FastEvR1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 576 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEvR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888950"></a>

## google::protobuf::internal::TcParser::FastEvR2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 578 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEvR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888951"></a>

## google::protobuf::internal::TcParser::FastEvP1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 580 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEvP1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888952"></a>

## google::protobuf::internal::TcParser::FastEvP2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 582 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEvP2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888953"></a>

## google::protobuf::internal::TcParser::FastEr0S1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 585 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEr0S1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888954"></a>

## google::protobuf::internal::TcParser::FastEr0S2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 587 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEr0S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888955"></a>

## google::protobuf::internal::TcParser::FastEr0R1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 589 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEr0R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888956"></a>

## google::protobuf::internal::TcParser::FastEr0R2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 591 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEr0R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888957"></a>

## google::protobuf::internal::TcParser::FastEr0P1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 593 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEr0P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888958"></a>

## google::protobuf::internal::TcParser::FastEr0P2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 595 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEr0P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888959"></a>

## google::protobuf::internal::TcParser::FastEr1S1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 597 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEr1S1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888960"></a>

## google::protobuf::internal::TcParser::FastEr1S2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 599 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEr1S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888961"></a>

## google::protobuf::internal::TcParser::FastEr1R1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 601 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEr1R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888962"></a>

## google::protobuf::internal::TcParser::FastEr1R2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 603 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEr1R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888963"></a>

## google::protobuf::internal::TcParser::FastEr1P1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 605 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEr1P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888964"></a>

## google::protobuf::internal::TcParser::FastEr1P2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 607 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEr1P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888965"></a>

## google::protobuf::internal::TcParser::FastBS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 615 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastBS1(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Functions referenced by generated fast tables (string types):
B: bytes      S: string     U: UTF-8 string
(empty): ArenaStringPtr     i: InlinedString
S: singular   R: repeated
1/2: tag length (bytes)
```

<a id="sym-1888966"></a>

## google::protobuf::internal::TcParser::FastBS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 617 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastBS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888967"></a>

## google::protobuf::internal::TcParser::FastBR1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 619 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastBR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888968"></a>

## google::protobuf::internal::TcParser::FastBR2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 621 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastBR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888969"></a>

## google::protobuf::internal::TcParser::FastSS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 623 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastSS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888970"></a>

## google::protobuf::internal::TcParser::FastSS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 625 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastSS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888971"></a>

## google::protobuf::internal::TcParser::FastSR1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 627 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastSR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888972"></a>

## google::protobuf::internal::TcParser::FastSR2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 629 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastSR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888973"></a>

## google::protobuf::internal::TcParser::FastUS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 631 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastUS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888974"></a>

## google::protobuf::internal::TcParser::FastUS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 633 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastUS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888975"></a>

## google::protobuf::internal::TcParser::FastUR1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 635 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastUR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888976"></a>

## google::protobuf::internal::TcParser::FastUR2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 637 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastUR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888977"></a>

## google::protobuf::internal::TcParser::FastBiS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 640 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastBiS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888978"></a>

## google::protobuf::internal::TcParser::FastBiS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 642 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastBiS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888979"></a>

## google::protobuf::internal::TcParser::FastSiS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 644 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastSiS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888980"></a>

## google::protobuf::internal::TcParser::FastSiS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 646 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastSiS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888981"></a>

## google::protobuf::internal::TcParser::FastUiS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 648 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastUiS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888982"></a>

## google::protobuf::internal::TcParser::FastUiS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 650 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastUiS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888983"></a>

## google::protobuf::internal::TcParser::FastBcS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 653 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastBcS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888984"></a>

## google::protobuf::internal::TcParser::FastBcS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 655 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastBcS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888985"></a>

## google::protobuf::internal::TcParser::FastScS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 657 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastScS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888986"></a>

## google::protobuf::internal::TcParser::FastScS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 659 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastScS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888987"></a>

## google::protobuf::internal::TcParser::FastUcS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 661 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastUcS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888988"></a>

## google::protobuf::internal::TcParser::FastUcS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 663 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastUcS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888989"></a>

## google::protobuf::internal::TcParser::FastMdS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 671 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastMdS1(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Functions referenced by generated fast tables (message types):
M: message    G: group
d: default*   t: TcParseTable* (the contents of aux)  l: lazy
S: singular   R: repeated
1/2: tag length (bytes)
```

<a id="sym-1888990"></a>

## google::protobuf::internal::TcParser::FastMdS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 673 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastMdS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888991"></a>

## google::protobuf::internal::TcParser::FastGdS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 675 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastGdS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888992"></a>

## google::protobuf::internal::TcParser::FastGdS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 677 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastGdS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888993"></a>

## google::protobuf::internal::TcParser::FastMtS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 679 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastMtS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888994"></a>

## google::protobuf::internal::TcParser::FastMtS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 681 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastMtS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888995"></a>

## google::protobuf::internal::TcParser::FastGtS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 683 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastGtS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888996"></a>

## google::protobuf::internal::TcParser::FastGtS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 685 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastGtS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888997"></a>

## google::protobuf::internal::TcParser::FastMdR1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 688 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastMdR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888998"></a>

## google::protobuf::internal::TcParser::FastMdR2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 690 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastMdR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1888999"></a>

## google::protobuf::internal::TcParser::FastGdR1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 692 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastGdR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889000"></a>

## google::protobuf::internal::TcParser::FastGdR2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 694 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastGdR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

