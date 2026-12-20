# Типы нативного интерфейса

В ABI функция получения адреса по имени возвращает указатель на функцию. Указатели вида Uninitialized требуют хранилища перед конструированием значения. Для уже созданных значений спецификация применяет отдельные типы указателей. В каждой записи сохранены типы и порядок аргументов из спецификации 4.7.2.

## `GDExtensionVariantType`

Перечисление

- `GDEXTENSION_VARIANT_TYPE_NIL 0` 

- `GDEXTENSION_VARIANT_TYPE_BOOL 1` 

- `GDEXTENSION_VARIANT_TYPE_INT 2` 

- `GDEXTENSION_VARIANT_TYPE_FLOAT 3` 

- `GDEXTENSION_VARIANT_TYPE_STRING 4` 

- `GDEXTENSION_VARIANT_TYPE_VECTOR2 5` 

- `GDEXTENSION_VARIANT_TYPE_VECTOR2I 6` 

- `GDEXTENSION_VARIANT_TYPE_RECT2 7` 

- `GDEXTENSION_VARIANT_TYPE_RECT2I 8` 

- `GDEXTENSION_VARIANT_TYPE_VECTOR3 9` 

- `GDEXTENSION_VARIANT_TYPE_VECTOR3I 10` 

- `GDEXTENSION_VARIANT_TYPE_TRANSFORM2D 11` 

- `GDEXTENSION_VARIANT_TYPE_VECTOR4 12` 

- `GDEXTENSION_VARIANT_TYPE_VECTOR4I 13` 

- `GDEXTENSION_VARIANT_TYPE_PLANE 14` 

- `GDEXTENSION_VARIANT_TYPE_QUATERNION 15` 

- `GDEXTENSION_VARIANT_TYPE_AABB 16` 

- `GDEXTENSION_VARIANT_TYPE_BASIS 17` 

- `GDEXTENSION_VARIANT_TYPE_TRANSFORM3D 18` 

- `GDEXTENSION_VARIANT_TYPE_PROJECTION 19` 

- `GDEXTENSION_VARIANT_TYPE_COLOR 20` 

- `GDEXTENSION_VARIANT_TYPE_STRING_NAME 21` 

- `GDEXTENSION_VARIANT_TYPE_NODE_PATH 22` 

- `GDEXTENSION_VARIANT_TYPE_RID 23` 

- `GDEXTENSION_VARIANT_TYPE_OBJECT 24` 

- `GDEXTENSION_VARIANT_TYPE_CALLABLE 25` 

- `GDEXTENSION_VARIANT_TYPE_SIGNAL 26` 

- `GDEXTENSION_VARIANT_TYPE_DICTIONARY 27` 

- `GDEXTENSION_VARIANT_TYPE_ARRAY 28` 

- `GDEXTENSION_VARIANT_TYPE_PACKED_BYTE_ARRAY 29` 

- `GDEXTENSION_VARIANT_TYPE_PACKED_INT32_ARRAY 30` 

- `GDEXTENSION_VARIANT_TYPE_PACKED_INT64_ARRAY 31` 

- `GDEXTENSION_VARIANT_TYPE_PACKED_FLOAT32_ARRAY 32` 

- `GDEXTENSION_VARIANT_TYPE_PACKED_FLOAT64_ARRAY 33` 

- `GDEXTENSION_VARIANT_TYPE_PACKED_STRING_ARRAY 34` 

- `GDEXTENSION_VARIANT_TYPE_PACKED_VECTOR2_ARRAY 35` 

- `GDEXTENSION_VARIANT_TYPE_PACKED_VECTOR3_ARRAY 36` 

- `GDEXTENSION_VARIANT_TYPE_PACKED_COLOR_ARRAY 37` 

- `GDEXTENSION_VARIANT_TYPE_PACKED_VECTOR4_ARRAY 38` 

- `GDEXTENSION_VARIANT_TYPE_VARIANT_MAX 39` 

## `GDExtensionVariantOperator`

Перечисление

- `GDEXTENSION_VARIANT_OP_EQUAL 0` 

- `GDEXTENSION_VARIANT_OP_NOT_EQUAL 1` 

- `GDEXTENSION_VARIANT_OP_LESS 2` 

- `GDEXTENSION_VARIANT_OP_LESS_EQUAL 3` 

- `GDEXTENSION_VARIANT_OP_GREATER 4` 

- `GDEXTENSION_VARIANT_OP_GREATER_EQUAL 5` 

- `GDEXTENSION_VARIANT_OP_ADD 6` 

- `GDEXTENSION_VARIANT_OP_SUBTRACT 7` 

- `GDEXTENSION_VARIANT_OP_MULTIPLY 8` 

- `GDEXTENSION_VARIANT_OP_DIVIDE 9` 

- `GDEXTENSION_VARIANT_OP_NEGATE 10` 

- `GDEXTENSION_VARIANT_OP_POSITIVE 11` 

- `GDEXTENSION_VARIANT_OP_MODULE 12` 

- `GDEXTENSION_VARIANT_OP_POWER 13` 

- `GDEXTENSION_VARIANT_OP_SHIFT_LEFT 14` 

- `GDEXTENSION_VARIANT_OP_SHIFT_RIGHT 15` 

- `GDEXTENSION_VARIANT_OP_BIT_AND 16` 

- `GDEXTENSION_VARIANT_OP_BIT_OR 17` 

- `GDEXTENSION_VARIANT_OP_BIT_XOR 18` 

- `GDEXTENSION_VARIANT_OP_BIT_NEGATE 19` 

- `GDEXTENSION_VARIANT_OP_AND 20` 

- `GDEXTENSION_VARIANT_OP_OR 21` 

- `GDEXTENSION_VARIANT_OP_XOR 22` 

- `GDEXTENSION_VARIANT_OP_NOT 23` 

- `GDEXTENSION_VARIANT_OP_IN 24` 

- `GDEXTENSION_VARIANT_OP_MAX 25` 

## `GDExtensionVariantPtr`

Дескриптор

In this API there are multiple functions which expect the caller to pass a pointer
on return value as parameter.
In order to make it clear if the caller should initialize the return value or not
we have two flavor of types:
- `GDExtensionXXXPtr` for pointer on an initialized value
- `GDExtensionUninitializedXXXPtr` for pointer on uninitialized value

Notes:
- Not respecting those requirements can seems harmless, but will lead to unexpected
segfault or memory leak (for instance with a specific compiler/OS, or when two
native extensions start doing ptrcall on each other).
- Initialization must be done with the function pointer returned by `variant_get_ptr_constructor`,
zero-initializing the variable should not be considered a valid initialization method here !
- Some types have no destructor (see `extension_api.json`'s `has_destructor` field), for
them it is always safe to skip the constructor for the return value if you are in a hurry ;-)

## `GDExtensionConstVariantPtr`

Дескриптор

```json
{
  "parent": "GDExtensionVariantPtr",
  "is_const": true
}
```

## `GDExtensionUninitializedVariantPtr`

Дескриптор

```json
{
  "parent": "GDExtensionVariantPtr",
  "is_uninitialized": true
}
```

## `GDExtensionStringNamePtr`

Дескриптор

## `GDExtensionConstStringNamePtr`

Дескриптор

```json
{
  "parent": "GDExtensionStringNamePtr",
  "is_const": true
}
```

## `GDExtensionUninitializedStringNamePtr`

Дескриптор

```json
{
  "parent": "GDExtensionStringNamePtr",
  "is_uninitialized": true
}
```

## `GDExtensionStringPtr`

Дескриптор

## `GDExtensionConstStringPtr`

Дескриптор

```json
{
  "parent": "GDExtensionStringPtr",
  "is_const": true
}
```

## `GDExtensionUninitializedStringPtr`

Дескриптор

```json
{
  "parent": "GDExtensionStringPtr",
  "is_uninitialized": true
}
```

## `GDExtensionObjectPtr`

Дескриптор

## `GDExtensionConstObjectPtr`

Дескриптор

```json
{
  "parent": "GDExtensionObjectPtr",
  "is_const": true
}
```

## `GDExtensionUninitializedObjectPtr`

Дескриптор

```json
{
  "parent": "GDExtensionObjectPtr",
  "is_uninitialized": true
}
```

## `GDExtensionTypePtr`

Дескриптор

## `GDExtensionConstTypePtr`

Дескриптор

```json
{
  "parent": "GDExtensionTypePtr",
  "is_const": true
}
```

## `GDExtensionUninitializedTypePtr`

Дескриптор

```json
{
  "parent": "GDExtensionTypePtr",
  "is_uninitialized": true
}
```

## `GDExtensionMethodBindPtr`

Дескриптор

```json
{
  "is_const": true
}
```

## `GDExtensionInt`

Псевдоним типа

```json
{
  "type": "int64_t"
}
```

## `GDExtensionBool`

Псевдоним типа

```json
{
  "type": "uint8_t"
}
```

## `GDObjectInstanceID`

Псевдоним типа

```json
{
  "type": "uint64_t"
}
```

## `GDExtensionRefPtr`

Дескриптор

## `GDExtensionConstRefPtr`

Дескриптор

```json
{
  "parent": "GDExtensionRefPtr",
  "is_const": true
}
```

## `GDExtensionCallErrorType`

Перечисление

- `GDEXTENSION_CALL_OK 0` 

- `GDEXTENSION_CALL_ERROR_INVALID_METHOD 1` 

- `GDEXTENSION_CALL_ERROR_INVALID_ARGUMENT 2` Expected a different variant type.

- `GDEXTENSION_CALL_ERROR_TOO_MANY_ARGUMENTS 3` Expected lower number of arguments.

- `GDEXTENSION_CALL_ERROR_TOO_FEW_ARGUMENTS 4` Expected higher number of arguments.

- `GDEXTENSION_CALL_ERROR_INSTANCE_IS_NULL 5` 

- `GDEXTENSION_CALL_ERROR_METHOD_NOT_CONST 6` Used for const call.

## `GDExtensionCallError`

Структура

- `error GDExtensionCallErrorType` 

- `argument int32_t` 

- `expected int32_t` 

## `GDExtensionVariantFromTypeConstructorFunc`

Тип указателя на функцию

`void (GDExtensionUninitializedVariantPtr , GDExtensionTypePtr )`

- ` GDExtensionUninitializedVariantPtr` 

- ` GDExtensionTypePtr` 

## `GDExtensionTypeFromVariantConstructorFunc`

Тип указателя на функцию

`void (GDExtensionUninitializedTypePtr , GDExtensionVariantPtr )`

- ` GDExtensionUninitializedTypePtr` 

- ` GDExtensionVariantPtr` 

## `GDExtensionVariantGetInternalPtrFunc`

Тип указателя на функцию

`void* (GDExtensionVariantPtr )`

- ` GDExtensionVariantPtr` 

## `GDExtensionPtrOperatorEvaluator`

Тип указателя на функцию

`void (GDExtensionConstTypePtr p_left, GDExtensionConstTypePtr p_right, GDExtensionTypePtr r_result)`

- `p_left GDExtensionConstTypePtr` 

- `p_right GDExtensionConstTypePtr` 

- `r_result GDExtensionTypePtr` 

## `GDExtensionPtrBuiltInMethod`

Тип указателя на функцию

`void (GDExtensionTypePtr p_base, const GDExtensionConstTypePtr* p_args, GDExtensionTypePtr r_return, int32_t p_argument_count)`

- `p_base GDExtensionTypePtr` 

- `p_args const GDExtensionConstTypePtr*` 

- `r_return GDExtensionTypePtr` 

- `p_argument_count int32_t` 

## `GDExtensionPtrConstructor`

Тип указателя на функцию

`void (GDExtensionUninitializedTypePtr p_base, const GDExtensionConstTypePtr* p_args)`

- `p_base GDExtensionUninitializedTypePtr` 

- `p_args const GDExtensionConstTypePtr*` 

## `GDExtensionPtrDestructor`

Тип указателя на функцию

`void (GDExtensionTypePtr p_base)`

- `p_base GDExtensionTypePtr` 

## `GDExtensionPtrSetter`

Тип указателя на функцию

`void (GDExtensionTypePtr p_base, GDExtensionConstTypePtr p_value)`

- `p_base GDExtensionTypePtr` 

- `p_value GDExtensionConstTypePtr` 

## `GDExtensionPtrGetter`

Тип указателя на функцию

`void (GDExtensionConstTypePtr p_base, GDExtensionTypePtr r_value)`

- `p_base GDExtensionConstTypePtr` 

- `r_value GDExtensionTypePtr` 

## `GDExtensionPtrIndexedSetter`

Тип указателя на функцию

`void (GDExtensionTypePtr p_base, GDExtensionInt p_index, GDExtensionConstTypePtr p_value)`

- `p_base GDExtensionTypePtr` 

- `p_index GDExtensionInt` 

- `p_value GDExtensionConstTypePtr` 

## `GDExtensionPtrIndexedGetter`

Тип указателя на функцию

`void (GDExtensionConstTypePtr p_base, GDExtensionInt p_index, GDExtensionTypePtr r_value)`

- `p_base GDExtensionConstTypePtr` 

- `p_index GDExtensionInt` 

- `r_value GDExtensionTypePtr` 

## `GDExtensionPtrKeyedSetter`

Тип указателя на функцию

`void (GDExtensionTypePtr p_base, GDExtensionConstTypePtr p_key, GDExtensionConstTypePtr p_value)`

- `p_base GDExtensionTypePtr` 

- `p_key GDExtensionConstTypePtr` 

- `p_value GDExtensionConstTypePtr` 

## `GDExtensionPtrKeyedGetter`

Тип указателя на функцию

`void (GDExtensionConstTypePtr p_base, GDExtensionConstTypePtr p_key, GDExtensionTypePtr r_value)`

- `p_base GDExtensionConstTypePtr` 

- `p_key GDExtensionConstTypePtr` 

- `r_value GDExtensionTypePtr` 

## `GDExtensionPtrKeyedChecker`

Тип указателя на функцию

`uint32_t (GDExtensionConstVariantPtr p_base, GDExtensionConstVariantPtr p_key)`

- `p_base GDExtensionConstVariantPtr` 

- `p_key GDExtensionConstVariantPtr` 

## `GDExtensionPtrUtilityFunction`

Тип указателя на функцию

`void (GDExtensionTypePtr r_return, const GDExtensionConstTypePtr* p_args, int32_t p_argument_count)`

- `r_return GDExtensionTypePtr` 

- `p_args const GDExtensionConstTypePtr*` 

- `p_argument_count int32_t` 

## `GDExtensionClassConstructor`

Тип указателя на функцию

`GDExtensionObjectPtr ()`

## `GDExtensionInstanceBindingCreateCallback`

Тип указателя на функцию

`void* (void* p_token, void* p_instance)`

- `p_token void*` 

- `p_instance void*` 

## `GDExtensionInstanceBindingFreeCallback`

Тип указателя на функцию

`void (void* p_token, void* p_instance, void* p_binding)`

- `p_token void*` 

- `p_instance void*` 

- `p_binding void*` 

## `GDExtensionInstanceBindingReferenceCallback`

Тип указателя на функцию

`GDExtensionBool (void* p_token, void* p_binding, GDExtensionBool p_reference)`

- `p_token void*` 

- `p_binding void*` 

- `p_reference GDExtensionBool` 

## `GDExtensionInstanceBindingCallbacks`

Структура

- `create_callback GDExtensionInstanceBindingCreateCallback` 

- `free_callback GDExtensionInstanceBindingFreeCallback` 

- `reference_callback GDExtensionInstanceBindingReferenceCallback` 

## `GDExtensionClassInstancePtr`

Дескриптор

## `GDExtensionClassSet`

Тип указателя на функцию

`GDExtensionBool (GDExtensionClassInstancePtr p_instance, GDExtensionConstStringNamePtr p_name, GDExtensionConstVariantPtr p_value)`

- `p_instance GDExtensionClassInstancePtr` 

- `p_name GDExtensionConstStringNamePtr` 

- `p_value GDExtensionConstVariantPtr` 

## `GDExtensionClassGet`

Тип указателя на функцию

`GDExtensionBool (GDExtensionClassInstancePtr p_instance, GDExtensionConstStringNamePtr p_name, GDExtensionVariantPtr r_ret)`

- `p_instance GDExtensionClassInstancePtr` 

- `p_name GDExtensionConstStringNamePtr` 

- `r_ret GDExtensionVariantPtr` 

## `GDExtensionClassGetRID`

Тип указателя на функцию

`uint64_t (GDExtensionClassInstancePtr p_instance)`

- `p_instance GDExtensionClassInstancePtr` 

## `GDExtensionPropertyInfo`

Структура

- `type GDExtensionVariantType` 

- `name GDExtensionStringNamePtr` 

- `class_name GDExtensionStringNamePtr` 

- `hint uint32_t` Bitfield of `PropertyHint` (defined in `extension_api.json`).

- `hint_string GDExtensionStringPtr` 

- `usage uint32_t` Bitfield of `PropertyUsageFlags` (defined in `extension_api.json`).

## `GDExtensionMethodInfo`

Структура

- `name GDExtensionStringNamePtr` 

- `return_value GDExtensionPropertyInfo` 

- `flags uint32_t` Bitfield of `GDExtensionClassMethodFlags`.

- `id int32_t` 

- `argument_count uint32_t` Arguments: `default_arguments` is an array of size `argument_count`.

- `arguments GDExtensionPropertyInfo*` 

- `default_argument_count uint32_t` Default arguments: `default_arguments` is an array of size `default_argument_count`.

- `default_arguments GDExtensionVariantPtr*` 

## `GDExtensionClassGetPropertyList`

Тип указателя на функцию

`const GDExtensionPropertyInfo* (GDExtensionClassInstancePtr p_instance, uint32_t* r_count)`

- `p_instance GDExtensionClassInstancePtr` 

- `r_count uint32_t*` 

## `GDExtensionClassFreePropertyList`

Тип указателя на функцию

`void (GDExtensionClassInstancePtr p_instance, const GDExtensionPropertyInfo* p_list)`

- `p_instance GDExtensionClassInstancePtr` 

- `p_list const GDExtensionPropertyInfo*` 

```json
{
  "deprecated": {
    "since": "4.3",
    "replace_with": "GDExtensionClassFreePropertyList2"
  }
}
```

## `GDExtensionClassFreePropertyList2`

Тип указателя на функцию

`void (GDExtensionClassInstancePtr p_instance, const GDExtensionPropertyInfo* p_list, uint32_t p_count)`

- `p_instance GDExtensionClassInstancePtr` 

- `p_list const GDExtensionPropertyInfo*` 

- `p_count uint32_t` 

## `GDExtensionClassPropertyCanRevert`

Тип указателя на функцию

`GDExtensionBool (GDExtensionClassInstancePtr p_instance, GDExtensionConstStringNamePtr p_name)`

- `p_instance GDExtensionClassInstancePtr` 

- `p_name GDExtensionConstStringNamePtr` 

## `GDExtensionClassPropertyGetRevert`

Тип указателя на функцию

`GDExtensionBool (GDExtensionClassInstancePtr p_instance, GDExtensionConstStringNamePtr p_name, GDExtensionVariantPtr r_ret)`

- `p_instance GDExtensionClassInstancePtr` 

- `p_name GDExtensionConstStringNamePtr` 

- `r_ret GDExtensionVariantPtr` 

## `GDExtensionClassValidateProperty`

Тип указателя на функцию

`GDExtensionBool (GDExtensionClassInstancePtr p_instance, GDExtensionPropertyInfo* p_property)`

- `p_instance GDExtensionClassInstancePtr` 

- `p_property GDExtensionPropertyInfo*` 

## `GDExtensionClassNotification`

Тип указателя на функцию

`void (GDExtensionClassInstancePtr p_instance, int32_t p_what)`

- `p_instance GDExtensionClassInstancePtr` 

- `p_what int32_t` 

```json
{
  "deprecated": {
    "since": "4.2",
    "replace_with": "GDExtensionClassNotification2"
  }
}
```

## `GDExtensionClassNotification2`

Тип указателя на функцию

`void (GDExtensionClassInstancePtr p_instance, int32_t p_what, GDExtensionBool p_reversed)`

- `p_instance GDExtensionClassInstancePtr` 

- `p_what int32_t` 

- `p_reversed GDExtensionBool` 

## `GDExtensionClassToString`

Тип указателя на функцию

`void (GDExtensionClassInstancePtr p_instance, GDExtensionBool* r_is_valid, GDExtensionStringPtr p_out)`

- `p_instance GDExtensionClassInstancePtr` 

- `r_is_valid GDExtensionBool*` 

- `p_out GDExtensionStringPtr` 

## `GDExtensionClassReference`

Тип указателя на функцию

`void (GDExtensionClassInstancePtr p_instance)`

- `p_instance GDExtensionClassInstancePtr` 

## `GDExtensionClassUnreference`

Тип указателя на функцию

`void (GDExtensionClassInstancePtr p_instance)`

- `p_instance GDExtensionClassInstancePtr` 

## `GDExtensionClassCallVirtual`

Тип указателя на функцию

`void (GDExtensionClassInstancePtr p_instance, const GDExtensionConstTypePtr* p_args, GDExtensionTypePtr r_ret)`

- `p_instance GDExtensionClassInstancePtr` 

- `p_args const GDExtensionConstTypePtr*` 

- `r_ret GDExtensionTypePtr` 

## `GDExtensionClassCreateInstance`

Тип указателя на функцию

Called to construct an instance of the class.
For classes descending from RefCounted, the reference count should be zero.

`GDExtensionObjectPtr (void* p_class_userdata)`

- `p_class_userdata void*` 

```json
{
  "deprecated": {
    "since": "4.4",
    "replace_with": "GDExtensionClassCreateInstance3"
  }
}
```

## `GDExtensionClassCreateInstance2`

Тип указателя на функцию

Called to construct an instance of the class.
For classes descending from RefCounted, the reference count should be zero.

`GDExtensionObjectPtr (void* p_class_userdata, GDExtensionBool p_notify_postinitialize)`

- `p_class_userdata void*` 

- `p_notify_postinitialize GDExtensionBool` 

```json
{
  "deprecated": {
    "since": "4.7",
    "replace_with": "GDExtensionClassCreateInstance3"
  }
}
```

## `GDExtensionClassCreateInstance3`

Тип указателя на функцию

Called to construct an instance of the class.
For classes descending from RefCounted, the reference count should already be incremented by 1.

`GDExtensionObjectPtr (void* p_class_userdata, GDExtensionBool p_notify_postinitialize)`

- `p_class_userdata void*` 

- `p_notify_postinitialize GDExtensionBool` 

## `GDExtensionClassFreeInstance`

Тип указателя на функцию

`void (void* p_class_userdata, GDExtensionClassInstancePtr p_instance)`

- `p_class_userdata void*` 

- `p_instance GDExtensionClassInstancePtr` 

## `GDExtensionClassRecreateInstance`

Тип указателя на функцию

`GDExtensionClassInstancePtr (void* p_class_userdata, GDExtensionObjectPtr p_object)`

- `p_class_userdata void*` 

- `p_object GDExtensionObjectPtr` 

## `GDExtensionClassGetVirtual`

Тип указателя на функцию

`GDExtensionClassCallVirtual (void* p_class_userdata, GDExtensionConstStringNamePtr p_name)`

- `p_class_userdata void*` 

- `p_name GDExtensionConstStringNamePtr` 

```json
{
  "deprecated": {
    "since": "4.4",
    "replace_with": "GDExtensionClassGetVirtual2"
  }
}
```

## `GDExtensionClassGetVirtual2`

Тип указателя на функцию

`GDExtensionClassCallVirtual (void* p_class_userdata, GDExtensionConstStringNamePtr p_name, uint32_t p_hash)`

- `p_class_userdata void*` 

- `p_name GDExtensionConstStringNamePtr` 

- `p_hash uint32_t` 

## `GDExtensionClassGetVirtualCallData`

Тип указателя на функцию

`void* (void* p_class_userdata, GDExtensionConstStringNamePtr p_name)`

- `p_class_userdata void*` 

- `p_name GDExtensionConstStringNamePtr` 

```json
{
  "deprecated": {
    "since": "4.4",
    "replace_with": "GDExtensionClassGetVirtualCallData2"
  }
}
```

## `GDExtensionClassGetVirtualCallData2`

Тип указателя на функцию

`void* (void* p_class_userdata, GDExtensionConstStringNamePtr p_name, uint32_t p_hash)`

- `p_class_userdata void*` 

- `p_name GDExtensionConstStringNamePtr` 

- `p_hash uint32_t` 

## `GDExtensionClassCallVirtualWithData`

Тип указателя на функцию

`void (GDExtensionClassInstancePtr p_instance, GDExtensionConstStringNamePtr p_name, void* p_virtual_call_userdata, const GDExtensionConstTypePtr* p_args, GDExtensionTypePtr r_ret)`

- `p_instance GDExtensionClassInstancePtr` 

- `p_name GDExtensionConstStringNamePtr` 

- `p_virtual_call_userdata void*` 

- `p_args const GDExtensionConstTypePtr*` 

- `r_ret GDExtensionTypePtr` 

## `GDExtensionClassCreationInfo`

Структура

- `is_virtual GDExtensionBool` 

- `is_abstract GDExtensionBool` 

- `set_func GDExtensionClassSet` 

- `get_func GDExtensionClassGet` 

- `get_property_list_func GDExtensionClassGetPropertyList` 

- `free_property_list_func GDExtensionClassFreePropertyList` 

- `property_can_revert_func GDExtensionClassPropertyCanRevert` 

- `property_get_revert_func GDExtensionClassPropertyGetRevert` 

- `notification_func GDExtensionClassNotification` 

- `to_string_func GDExtensionClassToString` 

- `reference_func GDExtensionClassReference` 

- `unreference_func GDExtensionClassUnreference` 

- `create_instance_func GDExtensionClassCreateInstance` Class constructor. Required unless the class is virtual or abstract.

- `free_instance_func GDExtensionClassFreeInstance` Destructor; mandatory.

- `get_virtual_func GDExtensionClassGetVirtual` Queries a virtual function by name and returns a callback to invoke the requested virtual function.

- `get_rid_func GDExtensionClassGetRID` 

- `class_userdata void*` Per-class user data, later accessible in instance bindings.

```json
{
  "deprecated": {
    "since": "4.2",
    "replace_with": "GDExtensionClassCreationInfo6"
  }
}
```

## `GDExtensionClassCreationInfo2`

Структура

- `is_virtual GDExtensionBool` 

- `is_abstract GDExtensionBool` 

- `is_exposed GDExtensionBool` 

- `set_func GDExtensionClassSet` 

- `get_func GDExtensionClassGet` 

- `get_property_list_func GDExtensionClassGetPropertyList` 

- `free_property_list_func GDExtensionClassFreePropertyList` 

- `property_can_revert_func GDExtensionClassPropertyCanRevert` 

- `property_get_revert_func GDExtensionClassPropertyGetRevert` 

- `validate_property_func GDExtensionClassValidateProperty` 

- `notification_func GDExtensionClassNotification2` 

- `to_string_func GDExtensionClassToString` 

- `reference_func GDExtensionClassReference` 

- `unreference_func GDExtensionClassUnreference` 

- `create_instance_func GDExtensionClassCreateInstance` Class constructor. Required unless the class is virtual or abstract.

- `free_instance_func GDExtensionClassFreeInstance` Destructor; mandatory.

- `recreate_instance_func GDExtensionClassRecreateInstance` 

- `get_virtual_func GDExtensionClassGetVirtual` Queries a virtual function by name and returns a callback to invoke the requested virtual function.

- `get_virtual_call_data_func GDExtensionClassGetVirtualCallData` Paired with `call_virtual_with_data_func`, this is an alternative to `get_virtual_func` for extensions that need or benefit from extra data when calling virtual functions. Returns user data that will be passed to `call_virtual_with_data_func`. Returning `NULL` from this function signals to Godot that the virtual function is not overridden. Data returned from this function should be managed by the extension and must be valid until the extension is deinitialized. You should supply either `get_virtual_func`, or `get_virtual_call_data_func` with `call_virtual_with_data_func`.

- `call_virtual_with_data_func GDExtensionClassCallVirtualWithData` Used to call virtual functions when `get_virtual_call_data_func` is not null.

- `get_rid_func GDExtensionClassGetRID` 

- `class_userdata void*` Per-class user data, later accessible in instance bindings.

```json
{
  "deprecated": {
    "since": "4.3",
    "replace_with": "GDExtensionClassCreationInfo6"
  }
}
```

## `GDExtensionClassCreationInfo3`

Структура

- `is_virtual GDExtensionBool` 

- `is_abstract GDExtensionBool` 

- `is_exposed GDExtensionBool` 

- `is_runtime GDExtensionBool` 

- `set_func GDExtensionClassSet` 

- `get_func GDExtensionClassGet` 

- `get_property_list_func GDExtensionClassGetPropertyList` 

- `free_property_list_func GDExtensionClassFreePropertyList2` 

- `property_can_revert_func GDExtensionClassPropertyCanRevert` 

- `property_get_revert_func GDExtensionClassPropertyGetRevert` 

- `validate_property_func GDExtensionClassValidateProperty` 

- `notification_func GDExtensionClassNotification2` 

- `to_string_func GDExtensionClassToString` 

- `reference_func GDExtensionClassReference` 

- `unreference_func GDExtensionClassUnreference` 

- `create_instance_func GDExtensionClassCreateInstance` Class constructor. Required unless the class is virtual or abstract.

- `free_instance_func GDExtensionClassFreeInstance` Destructor; mandatory.

- `recreate_instance_func GDExtensionClassRecreateInstance` 

- `get_virtual_func GDExtensionClassGetVirtual` Queries a virtual function by name and returns a callback to invoke the requested virtual function.

- `get_virtual_call_data_func GDExtensionClassGetVirtualCallData` Paired with `call_virtual_with_data_func`, this is an alternative to `get_virtual_func` for extensions that need or benefit from extra data when calling virtual functions. Returns user data that will be passed to `call_virtual_with_data_func`. Returning `NULL` from this function signals to Godot that the virtual function is not overridden. Data returned from this function should be managed by the extension and must be valid until the extension is deinitialized. You should supply either `get_virtual_func`, or `get_virtual_call_data_func` with `call_virtual_with_data_func`.

- `call_virtual_with_data_func GDExtensionClassCallVirtualWithData` Used to call virtual functions when `get_virtual_call_data_func` is not null.

- `get_rid_func GDExtensionClassGetRID` 

- `class_userdata void*` Per-class user data, later accessible in instance bindings.

```json
{
  "deprecated": {
    "since": "4.4",
    "replace_with": "GDExtensionClassCreationInfo6"
  }
}
```

## `GDExtensionClassCreationInfo4`

Структура

- `is_virtual GDExtensionBool` 

- `is_abstract GDExtensionBool` 

- `is_exposed GDExtensionBool` 

- `is_runtime GDExtensionBool` 

- `icon_path GDExtensionConstStringPtr` 

- `set_func GDExtensionClassSet` 

- `get_func GDExtensionClassGet` 

- `get_property_list_func GDExtensionClassGetPropertyList` 

- `free_property_list_func GDExtensionClassFreePropertyList2` 

- `property_can_revert_func GDExtensionClassPropertyCanRevert` 

- `property_get_revert_func GDExtensionClassPropertyGetRevert` 

- `validate_property_func GDExtensionClassValidateProperty` 

- `notification_func GDExtensionClassNotification2` 

- `to_string_func GDExtensionClassToString` 

- `reference_func GDExtensionClassReference` 

- `unreference_func GDExtensionClassUnreference` 

- `create_instance_func GDExtensionClassCreateInstance2` Class constructor. Required unless the class is virtual or abstract.

- `free_instance_func GDExtensionClassFreeInstance` Destructor; mandatory.

- `recreate_instance_func GDExtensionClassRecreateInstance` 

- `get_virtual_func GDExtensionClassGetVirtual2` Queries a virtual function by name and returns a callback to invoke the requested virtual function.

- `get_virtual_call_data_func GDExtensionClassGetVirtualCallData2` Paired with `call_virtual_with_data_func`, this is an alternative to `get_virtual_func` for extensions that need or benefit from extra data when calling virtual functions. Returns user data that will be passed to `call_virtual_with_data_func`. Returning `NULL` from this function signals to Godot that the virtual function is not overridden. Data returned from this function should be managed by the extension and must be valid until the extension is deinitialized. You should supply either `get_virtual_func`, or `get_virtual_call_data_func` with `call_virtual_with_data_func`.

- `call_virtual_with_data_func GDExtensionClassCallVirtualWithData` Used to call virtual functions when `get_virtual_call_data_func` is not null.

- `class_userdata void*` Per-class user data, later accessible in instance bindings.

```json
{
  "deprecated": {
    "since": "4.5",
    "replace_with": "GDExtensionClassCreationInfo6"
  }
}
```

## `GDExtensionClassCreationInfo5`

Псевдоним типа

```json
{
  "type": "GDExtensionClassCreationInfo4",
  "deprecated": {
    "since": "4.7",
    "replace_with": "GDExtensionClassCreationInfo6"
  }
}
```

## `GDExtensionClassCreationInfo6`

Структура

- `is_virtual GDExtensionBool` 

- `is_abstract GDExtensionBool` 

- `is_exposed GDExtensionBool` 

- `is_runtime GDExtensionBool` 

- `icon_path GDExtensionConstStringPtr` 

- `set_func GDExtensionClassSet` 

- `get_func GDExtensionClassGet` 

- `get_property_list_func GDExtensionClassGetPropertyList` 

- `free_property_list_func GDExtensionClassFreePropertyList2` 

- `property_can_revert_func GDExtensionClassPropertyCanRevert` 

- `property_get_revert_func GDExtensionClassPropertyGetRevert` 

- `validate_property_func GDExtensionClassValidateProperty` 

- `notification_func GDExtensionClassNotification2` 

- `to_string_func GDExtensionClassToString` 

- `reference_func GDExtensionClassReference` 

- `unreference_func GDExtensionClassUnreference` 

- `create_instance_func GDExtensionClassCreateInstance3` Class constructor. Required unless the class is virtual or abstract.

- `free_instance_func GDExtensionClassFreeInstance` Destructor; mandatory.

- `recreate_instance_func GDExtensionClassRecreateInstance` 

- `get_virtual_func GDExtensionClassGetVirtual2` Queries a virtual function by name and returns a callback to invoke the requested virtual function.

- `get_virtual_call_data_func GDExtensionClassGetVirtualCallData2` Paired with `call_virtual_with_data_func`, this is an alternative to `get_virtual_func` for extensions that need or benefit from extra data when calling virtual functions. Returns user data that will be passed to `call_virtual_with_data_func`. Returning `NULL` from this function signals to Godot that the virtual function is not overridden. Data returned from this function should be managed by the extension and must be valid until the extension is deinitialized. You should supply either `get_virtual_func`, or `get_virtual_call_data_func` with `call_virtual_with_data_func`.

- `call_virtual_with_data_func GDExtensionClassCallVirtualWithData` Used to call virtual functions when `get_virtual_call_data_func` is not null.

- `class_userdata void*` Per-class user data, later accessible in instance bindings.

## `GDExtensionClassLibraryPtr`

Дескриптор

## `GDExtensionEditorGetClassesUsedCallback`

Тип указателя на функцию

Passed a pointer to a PackedStringArray that should be filled with the classes that may be used by the GDExtension.

`void (GDExtensionTypePtr p_packed_string_array)`

- `p_packed_string_array GDExtensionTypePtr` 

## `GDExtensionClassMethodFlags`

Перечисление

- `GDEXTENSION_METHOD_FLAG_NORMAL 1` 

- `GDEXTENSION_METHOD_FLAG_EDITOR 2` 

- `GDEXTENSION_METHOD_FLAG_CONST 4` 

- `GDEXTENSION_METHOD_FLAG_VIRTUAL 8` 

- `GDEXTENSION_METHOD_FLAG_VARARG 16` 

- `GDEXTENSION_METHOD_FLAG_STATIC 32` 

- `GDEXTENSION_METHOD_FLAG_VIRTUAL_REQUIRED 128` 

- `GDEXTENSION_METHOD_FLAGS_DEFAULT 1` 

```json
{
  "is_bitfield": true
}
```

## `GDExtensionClassMethodArgumentMetadata`

Перечисление

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_NONE 0` 

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_INT_IS_INT8 1` 

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_INT_IS_INT16 2` 

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_INT_IS_INT32 3` 

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_INT_IS_INT64 4` 

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_INT_IS_UINT8 5` 

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_INT_IS_UINT16 6` 

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_INT_IS_UINT32 7` 

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_INT_IS_UINT64 8` 

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_REAL_IS_FLOAT 9` 

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_REAL_IS_DOUBLE 10` 

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_INT_IS_CHAR16 11` 

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_INT_IS_CHAR32 12` 

- `GDEXTENSION_METHOD_ARGUMENT_METADATA_OBJECT_IS_REQUIRED 13` 

## `GDExtensionClassMethodCall`

Тип указателя на функцию

`void (void* method_userdata, GDExtensionClassInstancePtr p_instance, const GDExtensionConstVariantPtr* p_args, GDExtensionInt p_argument_count, GDExtensionVariantPtr r_return, GDExtensionCallError* r_error)`

- `method_userdata void*` 

- `p_instance GDExtensionClassInstancePtr` 

- `p_args const GDExtensionConstVariantPtr*` 

- `p_argument_count GDExtensionInt` 

- `r_return GDExtensionVariantPtr` 

- `r_error GDExtensionCallError*` 

## `GDExtensionClassMethodValidatedCall`

Тип указателя на функцию

`void (void* method_userdata, GDExtensionClassInstancePtr p_instance, const GDExtensionConstVariantPtr* p_args, GDExtensionVariantPtr r_return)`

- `method_userdata void*` 

- `p_instance GDExtensionClassInstancePtr` 

- `p_args const GDExtensionConstVariantPtr*` 

- `r_return GDExtensionVariantPtr` 

## `GDExtensionClassMethodPtrCall`

Тип указателя на функцию

`void (void* method_userdata, GDExtensionClassInstancePtr p_instance, const GDExtensionConstTypePtr* p_args, GDExtensionTypePtr r_ret)`

- `method_userdata void*` 

- `p_instance GDExtensionClassInstancePtr` 

- `p_args const GDExtensionConstTypePtr*` 

- `r_ret GDExtensionTypePtr` 

## `GDExtensionClassMethodInfo`

Структура

- `name GDExtensionStringNamePtr` 

- `method_userdata void*` 

- `call_func GDExtensionClassMethodCall` 

- `ptrcall_func GDExtensionClassMethodPtrCall` 

- `method_flags uint32_t` Bitfield of `GDExtensionClassMethodFlags`.

- `has_return_value GDExtensionBool` If `has_return_value` is false, `return_value_info` and `return_value_metadata` are ignored.  @todo Consider dropping `has_return_value` and making the other two properties match `GDExtensionMethodInfo` and `GDExtensionClassVirtualMethod` for consistency in future version of this struct.

- `return_value_info GDExtensionPropertyInfo*` 

- `return_value_metadata GDExtensionClassMethodArgumentMetadata` 

- `argument_count uint32_t` Arguments: `arguments_info` and `arguments_metadata` are array of size `argument_count`. Name and hint information for the argument can be omitted in release builds. Class name should always be present if it applies.  @todo Consider renaming `arguments_info` to `arguments` for consistency in future version of this struct.

- `arguments_info GDExtensionPropertyInfo*` 

- `arguments_metadata GDExtensionClassMethodArgumentMetadata*` 

- `default_argument_count uint32_t` Default arguments: `default_arguments` is an array of size `default_argument_count`.

- `default_arguments GDExtensionVariantPtr*` 

## `GDExtensionClassVirtualMethodInfo`

Структура

- `name GDExtensionStringNamePtr` 

- `method_flags uint32_t` Bitfield of `GDExtensionClassMethodFlags`.

- `return_value GDExtensionPropertyInfo` 

- `return_value_metadata GDExtensionClassMethodArgumentMetadata` 

- `argument_count uint32_t` 

- `arguments GDExtensionPropertyInfo*` 

- `arguments_metadata GDExtensionClassMethodArgumentMetadata*` 

## `GDExtensionCallableCustomCall`

Тип указателя на функцию

`void (void* callable_userdata, const GDExtensionConstVariantPtr* p_args, GDExtensionInt p_argument_count, GDExtensionVariantPtr r_return, GDExtensionCallError* r_error)`

- `callable_userdata void*` 

- `p_args const GDExtensionConstVariantPtr*` 

- `p_argument_count GDExtensionInt` 

- `r_return GDExtensionVariantPtr` 

- `r_error GDExtensionCallError*` 

## `GDExtensionCallableCustomIsValid`

Тип указателя на функцию

`GDExtensionBool (void* callable_userdata)`

- `callable_userdata void*` 

## `GDExtensionCallableCustomFree`

Тип указателя на функцию

`void (void* callable_userdata)`

- `callable_userdata void*` 

## `GDExtensionCallableCustomHash`

Тип указателя на функцию

`uint32_t (void* callable_userdata)`

- `callable_userdata void*` 

## `GDExtensionCallableCustomEqual`

Тип указателя на функцию

`GDExtensionBool (void* callable_userdata_a, void* callable_userdata_b)`

- `callable_userdata_a void*` 

- `callable_userdata_b void*` 

## `GDExtensionCallableCustomLessThan`

Тип указателя на функцию

`GDExtensionBool (void* callable_userdata_a, void* callable_userdata_b)`

- `callable_userdata_a void*` 

- `callable_userdata_b void*` 

## `GDExtensionCallableCustomToString`

Тип указателя на функцию

`void (void* callable_userdata, GDExtensionBool* r_is_valid, GDExtensionStringPtr r_out)`

- `callable_userdata void*` 

- `r_is_valid GDExtensionBool*` 

- `r_out GDExtensionStringPtr` 

## `GDExtensionCallableCustomGetArgumentCount`

Тип указателя на функцию

`GDExtensionInt (void* callable_userdata, GDExtensionBool* r_is_valid)`

- `callable_userdata void*` 

- `r_is_valid GDExtensionBool*` 

## `GDExtensionCallableCustomInfo`

Структура

Only `call_func` and `token` are strictly required, however, `object_id` should be passed if its not a static method.

`token` should point to an address that uniquely identifies the GDExtension (for example, the
`GDExtensionClassLibraryPtr` passed to the entry symbol function.

`hash_func`, `equal_func`, and `less_than_func` are optional. If not provided both `call_func` and
`callable_userdata` together are used as the identity of the callable for hashing and comparison purposes.

The hash returned by `hash_func` is cached, `hash_func` will not be called more than once per callable.

`is_valid_func` is necessary if the validity of the callable can change before destruction.

`free_func` is necessary if `callable_userdata` needs to be cleaned up when the callable is freed.

- `callable_userdata void*` 

- `token void*` 

- `object_id GDObjectInstanceID` 

- `call_func GDExtensionCallableCustomCall` 

- `is_valid_func GDExtensionCallableCustomIsValid` 

- `free_func GDExtensionCallableCustomFree` 

- `hash_func GDExtensionCallableCustomHash` 

- `equal_func GDExtensionCallableCustomEqual` 

- `less_than_func GDExtensionCallableCustomLessThan` 

- `to_string_func GDExtensionCallableCustomToString` 

```json
{
  "deprecated": {
    "since": "4.3",
    "replace_with": "GDExtensionCallableCustomInfo2"
  }
}
```

## `GDExtensionCallableCustomInfo2`

Структура

Only `call_func` and `token` are strictly required, however, `object_id` should be passed if its not a static method.

`token` should point to an address that uniquely identifies the GDExtension (for example, the
`GDExtensionClassLibraryPtr` passed to the entry symbol function.

`hash_func`, `equal_func`, and `less_than_func` are optional. If not provided both `call_func` and
`callable_userdata` together are used as the identity of the callable for hashing and comparison purposes.

The hash returned by `hash_func` is cached, `hash_func` will not be called more than once per callable.

`is_valid_func` is necessary if the validity of the callable can change before destruction.

`free_func` is necessary if `callable_userdata` needs to be cleaned up when the callable is freed.

- `callable_userdata void*` 

- `token void*` 

- `object_id GDObjectInstanceID` 

- `call_func GDExtensionCallableCustomCall` 

- `is_valid_func GDExtensionCallableCustomIsValid` 

- `free_func GDExtensionCallableCustomFree` 

- `hash_func GDExtensionCallableCustomHash` 

- `equal_func GDExtensionCallableCustomEqual` 

- `less_than_func GDExtensionCallableCustomLessThan` 

- `to_string_func GDExtensionCallableCustomToString` 

- `get_argument_count_func GDExtensionCallableCustomGetArgumentCount` 

## `GDExtensionScriptInstanceDataPtr`

Дескриптор

Pointer to custom ScriptInstance native implementation.

## `GDExtensionScriptInstanceSet`

Тип указателя на функцию

`GDExtensionBool (GDExtensionScriptInstanceDataPtr p_instance, GDExtensionConstStringNamePtr p_name, GDExtensionConstVariantPtr p_value)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_name GDExtensionConstStringNamePtr` 

- `p_value GDExtensionConstVariantPtr` 

## `GDExtensionScriptInstanceGet`

Тип указателя на функцию

`GDExtensionBool (GDExtensionScriptInstanceDataPtr p_instance, GDExtensionConstStringNamePtr p_name, GDExtensionVariantPtr r_ret)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_name GDExtensionConstStringNamePtr` 

- `r_ret GDExtensionVariantPtr` 

## `GDExtensionScriptInstanceGetPropertyList`

Тип указателя на функцию

`const GDExtensionPropertyInfo* (GDExtensionScriptInstanceDataPtr p_instance, uint32_t* r_count)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `r_count uint32_t*` 

## `GDExtensionScriptInstanceFreePropertyList`

Тип указателя на функцию

`void (GDExtensionScriptInstanceDataPtr p_instance, const GDExtensionPropertyInfo* p_list)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_list const GDExtensionPropertyInfo*` 

```json
{
  "deprecated": {
    "since": "4.3",
    "replace_with": "GDExtensionScriptInstanceFreePropertyList2"
  }
}
```

## `GDExtensionScriptInstanceFreePropertyList2`

Тип указателя на функцию

`void (GDExtensionScriptInstanceDataPtr p_instance, const GDExtensionPropertyInfo* p_list, uint32_t p_count)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_list const GDExtensionPropertyInfo*` 

- `p_count uint32_t` 

## `GDExtensionScriptInstanceGetClassCategory`

Тип указателя на функцию

`GDExtensionBool (GDExtensionScriptInstanceDataPtr p_instance, GDExtensionPropertyInfo* p_class_category)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_class_category GDExtensionPropertyInfo*` 

## `GDExtensionScriptInstanceGetPropertyType`

Тип указателя на функцию

`GDExtensionVariantType (GDExtensionScriptInstanceDataPtr p_instance, GDExtensionConstStringNamePtr p_name, GDExtensionBool* r_is_valid)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_name GDExtensionConstStringNamePtr` 

- `r_is_valid GDExtensionBool*` 

## `GDExtensionScriptInstanceValidateProperty`

Тип указателя на функцию

`GDExtensionBool (GDExtensionScriptInstanceDataPtr p_instance, GDExtensionPropertyInfo* p_property)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_property GDExtensionPropertyInfo*` 

## `GDExtensionScriptInstancePropertyCanRevert`

Тип указателя на функцию

`GDExtensionBool (GDExtensionScriptInstanceDataPtr p_instance, GDExtensionConstStringNamePtr p_name)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_name GDExtensionConstStringNamePtr` 

## `GDExtensionScriptInstancePropertyGetRevert`

Тип указателя на функцию

`GDExtensionBool (GDExtensionScriptInstanceDataPtr p_instance, GDExtensionConstStringNamePtr p_name, GDExtensionVariantPtr r_ret)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_name GDExtensionConstStringNamePtr` 

- `r_ret GDExtensionVariantPtr` 

## `GDExtensionScriptInstanceGetOwner`

Тип указателя на функцию

`GDExtensionObjectPtr (GDExtensionScriptInstanceDataPtr p_instance)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

## `GDExtensionScriptInstancePropertyStateAdd`

Тип указателя на функцию

`void (GDExtensionConstStringNamePtr p_name, GDExtensionConstVariantPtr p_value, void* p_userdata)`

- `p_name GDExtensionConstStringNamePtr` 

- `p_value GDExtensionConstVariantPtr` 

- `p_userdata void*` 

## `GDExtensionScriptInstanceGetPropertyState`

Тип указателя на функцию

`void (GDExtensionScriptInstanceDataPtr p_instance, GDExtensionScriptInstancePropertyStateAdd p_add_func, void* p_userdata)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_add_func GDExtensionScriptInstancePropertyStateAdd` 

- `p_userdata void*` 

## `GDExtensionScriptInstanceGetMethodList`

Тип указателя на функцию

`const GDExtensionMethodInfo* (GDExtensionScriptInstanceDataPtr p_instance, uint32_t* r_count)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `r_count uint32_t*` 

## `GDExtensionScriptInstanceFreeMethodList`

Тип указателя на функцию

`void (GDExtensionScriptInstanceDataPtr p_instance, const GDExtensionMethodInfo* p_list)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_list const GDExtensionMethodInfo*` 

```json
{
  "deprecated": {
    "since": "4.3",
    "replace_with": "GDExtensionScriptInstanceFreeMethodList2"
  }
}
```

## `GDExtensionScriptInstanceFreeMethodList2`

Тип указателя на функцию

`void (GDExtensionScriptInstanceDataPtr p_instance, const GDExtensionMethodInfo* p_list, uint32_t p_count)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_list const GDExtensionMethodInfo*` 

- `p_count uint32_t` 

## `GDExtensionScriptInstanceHasMethod`

Тип указателя на функцию

`GDExtensionBool (GDExtensionScriptInstanceDataPtr p_instance, GDExtensionConstStringNamePtr p_name)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_name GDExtensionConstStringNamePtr` 

## `GDExtensionScriptInstanceGetMethodArgumentCount`

Тип указателя на функцию

`GDExtensionInt (GDExtensionScriptInstanceDataPtr p_instance, GDExtensionConstStringNamePtr p_name, GDExtensionBool* r_is_valid)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_name GDExtensionConstStringNamePtr` 

- `r_is_valid GDExtensionBool*` 

## `GDExtensionScriptInstanceCall`

Тип указателя на функцию

`void (GDExtensionScriptInstanceDataPtr p_self, GDExtensionConstStringNamePtr p_method, const GDExtensionConstVariantPtr* p_args, GDExtensionInt p_argument_count, GDExtensionVariantPtr r_return, GDExtensionCallError* r_error)`

- `p_self GDExtensionScriptInstanceDataPtr` 

- `p_method GDExtensionConstStringNamePtr` 

- `p_args const GDExtensionConstVariantPtr*` 

- `p_argument_count GDExtensionInt` 

- `r_return GDExtensionVariantPtr` 

- `r_error GDExtensionCallError*` 

## `GDExtensionScriptInstanceNotification`

Тип указателя на функцию

`void (GDExtensionScriptInstanceDataPtr p_instance, int32_t p_what)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_what int32_t` 

```json
{
  "deprecated": {
    "since": "4.2",
    "replace_with": "GDExtensionScriptInstanceNotification2"
  }
}
```

## `GDExtensionScriptInstanceNotification2`

Тип указателя на функцию

`void (GDExtensionScriptInstanceDataPtr p_instance, int32_t p_what, GDExtensionBool p_reversed)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `p_what int32_t` 

- `p_reversed GDExtensionBool` 

## `GDExtensionScriptInstanceToString`

Тип указателя на функцию

`void (GDExtensionScriptInstanceDataPtr p_instance, GDExtensionBool* r_is_valid, GDExtensionStringPtr r_out)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

- `r_is_valid GDExtensionBool*` 

- `r_out GDExtensionStringPtr` 

## `GDExtensionScriptInstanceRefCountIncremented`

Тип указателя на функцию

`void (GDExtensionScriptInstanceDataPtr p_instance)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

## `GDExtensionScriptInstanceRefCountDecremented`

Тип указателя на функцию

`GDExtensionBool (GDExtensionScriptInstanceDataPtr p_instance)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

## `GDExtensionScriptInstanceGetScript`

Тип указателя на функцию

`GDExtensionObjectPtr (GDExtensionScriptInstanceDataPtr p_instance)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

## `GDExtensionScriptInstanceIsPlaceholder`

Тип указателя на функцию

`GDExtensionBool (GDExtensionScriptInstanceDataPtr p_instance)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

## `GDExtensionScriptLanguagePtr`

Дескриптор

## `GDExtensionScriptInstanceGetLanguage`

Тип указателя на функцию

`GDExtensionScriptLanguagePtr (GDExtensionScriptInstanceDataPtr p_instance)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

## `GDExtensionScriptInstanceFree`

Тип указателя на функцию

`void (GDExtensionScriptInstanceDataPtr p_instance)`

- `p_instance GDExtensionScriptInstanceDataPtr` 

## `GDExtensionScriptInstancePtr`

Дескриптор

Pointer to ScriptInstance.

## `GDExtensionScriptInstanceInfo`

Структура

- `set_func GDExtensionScriptInstanceSet` 

- `get_func GDExtensionScriptInstanceGet` 

- `get_property_list_func GDExtensionScriptInstanceGetPropertyList` 

- `free_property_list_func GDExtensionScriptInstanceFreePropertyList` 

- `property_can_revert_func GDExtensionScriptInstancePropertyCanRevert` 

- `property_get_revert_func GDExtensionScriptInstancePropertyGetRevert` 

- `get_owner_func GDExtensionScriptInstanceGetOwner` 

- `get_property_state_func GDExtensionScriptInstanceGetPropertyState` 

- `get_method_list_func GDExtensionScriptInstanceGetMethodList` 

- `free_method_list_func GDExtensionScriptInstanceFreeMethodList` 

- `get_property_type_func GDExtensionScriptInstanceGetPropertyType` 

- `has_method_func GDExtensionScriptInstanceHasMethod` 

- `call_func GDExtensionScriptInstanceCall` 

- `notification_func GDExtensionScriptInstanceNotification` 

- `to_string_func GDExtensionScriptInstanceToString` 

- `refcount_incremented_func GDExtensionScriptInstanceRefCountIncremented` 

- `refcount_decremented_func GDExtensionScriptInstanceRefCountDecremented` 

- `get_script_func GDExtensionScriptInstanceGetScript` 

- `is_placeholder_func GDExtensionScriptInstanceIsPlaceholder` 

- `set_fallback_func GDExtensionScriptInstanceSet` 

- `get_fallback_func GDExtensionScriptInstanceGet` 

- `get_language_func GDExtensionScriptInstanceGetLanguage` 

- `free_func GDExtensionScriptInstanceFree` 

```json
{
  "deprecated": {
    "since": "4.2",
    "replace_with": "GDExtensionScriptInstanceInfo3"
  }
}
```

## `GDExtensionScriptInstanceInfo2`

Структура

- `set_func GDExtensionScriptInstanceSet` 

- `get_func GDExtensionScriptInstanceGet` 

- `get_property_list_func GDExtensionScriptInstanceGetPropertyList` 

- `free_property_list_func GDExtensionScriptInstanceFreePropertyList` 

- `get_class_category_func GDExtensionScriptInstanceGetClassCategory` Optional. Set to NULL for the default behavior.

- `property_can_revert_func GDExtensionScriptInstancePropertyCanRevert` 

- `property_get_revert_func GDExtensionScriptInstancePropertyGetRevert` 

- `get_owner_func GDExtensionScriptInstanceGetOwner` 

- `get_property_state_func GDExtensionScriptInstanceGetPropertyState` 

- `get_method_list_func GDExtensionScriptInstanceGetMethodList` 

- `free_method_list_func GDExtensionScriptInstanceFreeMethodList` 

- `get_property_type_func GDExtensionScriptInstanceGetPropertyType` 

- `validate_property_func GDExtensionScriptInstanceValidateProperty` 

- `has_method_func GDExtensionScriptInstanceHasMethod` 

- `call_func GDExtensionScriptInstanceCall` 

- `notification_func GDExtensionScriptInstanceNotification2` 

- `to_string_func GDExtensionScriptInstanceToString` 

- `refcount_incremented_func GDExtensionScriptInstanceRefCountIncremented` 

- `refcount_decremented_func GDExtensionScriptInstanceRefCountDecremented` 

- `get_script_func GDExtensionScriptInstanceGetScript` 

- `is_placeholder_func GDExtensionScriptInstanceIsPlaceholder` 

- `set_fallback_func GDExtensionScriptInstanceSet` 

- `get_fallback_func GDExtensionScriptInstanceGet` 

- `get_language_func GDExtensionScriptInstanceGetLanguage` 

- `free_func GDExtensionScriptInstanceFree` 

```json
{
  "deprecated": {
    "since": "4.3",
    "replace_with": "GDExtensionScriptInstanceInfo3"
  }
}
```

## `GDExtensionScriptInstanceInfo3`

Структура

- `set_func GDExtensionScriptInstanceSet` 

- `get_func GDExtensionScriptInstanceGet` 

- `get_property_list_func GDExtensionScriptInstanceGetPropertyList` 

- `free_property_list_func GDExtensionScriptInstanceFreePropertyList2` 

- `get_class_category_func GDExtensionScriptInstanceGetClassCategory` Optional. Set to NULL for the default behavior.

- `property_can_revert_func GDExtensionScriptInstancePropertyCanRevert` 

- `property_get_revert_func GDExtensionScriptInstancePropertyGetRevert` 

- `get_owner_func GDExtensionScriptInstanceGetOwner` 

- `get_property_state_func GDExtensionScriptInstanceGetPropertyState` 

- `get_method_list_func GDExtensionScriptInstanceGetMethodList` 

- `free_method_list_func GDExtensionScriptInstanceFreeMethodList2` 

- `get_property_type_func GDExtensionScriptInstanceGetPropertyType` 

- `validate_property_func GDExtensionScriptInstanceValidateProperty` 

- `has_method_func GDExtensionScriptInstanceHasMethod` 

- `get_method_argument_count_func GDExtensionScriptInstanceGetMethodArgumentCount` 

- `call_func GDExtensionScriptInstanceCall` 

- `notification_func GDExtensionScriptInstanceNotification2` 

- `to_string_func GDExtensionScriptInstanceToString` 

- `refcount_incremented_func GDExtensionScriptInstanceRefCountIncremented` 

- `refcount_decremented_func GDExtensionScriptInstanceRefCountDecremented` 

- `get_script_func GDExtensionScriptInstanceGetScript` 

- `is_placeholder_func GDExtensionScriptInstanceIsPlaceholder` 

- `set_fallback_func GDExtensionScriptInstanceSet` 

- `get_fallback_func GDExtensionScriptInstanceGet` 

- `get_language_func GDExtensionScriptInstanceGetLanguage` 

- `free_func GDExtensionScriptInstanceFree` 

## `GDExtensionWorkerThreadPoolGroupTask`

Тип указателя на функцию

`void (void* , uint32_t )`

- ` void*` 

- ` uint32_t` 

## `GDExtensionWorkerThreadPoolTask`

Тип указателя на функцию

`void (void* )`

- ` void*` 

## `GDExtensionInitializationLevel`

Перечисление

- `GDEXTENSION_INITIALIZATION_CORE 0` 

- `GDEXTENSION_INITIALIZATION_SERVERS 1` 

- `GDEXTENSION_INITIALIZATION_SCENE 2` 

- `GDEXTENSION_INITIALIZATION_EDITOR 3` 

- `GDEXTENSION_MAX_INITIALIZATION_LEVEL 4` 

## `GDExtensionInitializeCallback`

Тип указателя на функцию

`void (void* p_userdata, GDExtensionInitializationLevel p_level)`

- `p_userdata void*` 

- `p_level GDExtensionInitializationLevel` 

## `GDExtensionDeinitializeCallback`

Тип указателя на функцию

`void (void* p_userdata, GDExtensionInitializationLevel p_level)`

- `p_userdata void*` 

- `p_level GDExtensionInitializationLevel` 

## `GDExtensionInitialization`

Структура

- `minimum_initialization_level GDExtensionInitializationLevel` Minimum initialization level required. If Core or Servers, the extension needs editor or game restart to take effect

- `userdata void*` Up to the user to supply when initializing

- `initialize GDExtensionInitializeCallback` This function will be called multiple times for each initialization level.

- `deinitialize GDExtensionDeinitializeCallback` 

## `GDExtensionInterfaceFunctionPtr`

Тип указателя на функцию

`void ()`

## `GDExtensionInterfaceGetProcAddress`

Тип указателя на функцию

`GDExtensionInterfaceFunctionPtr (const char* p_function_name)`

- `p_function_name const char*` 

## `GDExtensionInitializationFunction`

Тип указателя на функцию

Each GDExtension should define a C function that matches the signature of GDExtensionInitializationFunction,
and export it so that it can be loaded via dlopen() or equivalent for the given platform.

For example:

  GDExtensionBool my_extension_init(GDExtensionInterfaceGetProcAddress p_get_proc_address, GDExtensionClassLibraryPtr p_library, GDExtensionInitialization *r_initialization);

This function's name must be specified as the 'entry_symbol' in the .gdextension file.

This makes it the entry point of the GDExtension and will be called on initialization.

The GDExtension can then modify the r_initialization structure, setting the minimum initialization level,
and providing pointers to functions that will be called at various stages of initialization/shutdown.

The rest of the GDExtension's interface to Godot consists of function pointers that can be loaded
by calling p_get_proc_address("...") with the name of the function.

For example:

  GDExtensionInterfaceGetGodotVersion get_godot_version = (GDExtensionInterfaceGetGodotVersion)p_get_proc_address("get_godot_version");

(Note that snippet may cause "cast between incompatible function types" on some compilers, you can
silence this by adding an intermediary `void*` cast.)

You can then call it like a normal function:

  GDExtensionGodotVersion godot_version;
  get_godot_version(&godot_version);
  printf("Godot v%d.%d.%d\n", godot_version.major, godot_version.minor, godot_version.patch);

All of these interface functions are described below, together with the name that's used to load it,
and the function pointer typedef that shows its signature.

`GDExtensionBool (GDExtensionInterfaceGetProcAddress p_get_proc_address, GDExtensionClassLibraryPtr p_library, GDExtensionInitialization* r_initialization)`

- `p_get_proc_address GDExtensionInterfaceGetProcAddress` 

- `p_library GDExtensionClassLibraryPtr` 

- `r_initialization GDExtensionInitialization*` 

## `GDExtensionGodotVersion`

Структура

- `major uint32_t` 

- `minor uint32_t` 

- `patch uint32_t` 

- `string const char*` 

```json
{
  "deprecated": {
    "since": "4.5",
    "replace_with": "GDExtensionGodotVersion2"
  }
}
```

## `GDExtensionGodotVersion2`

Структура

- `major uint32_t` 

- `minor uint32_t` 

- `patch uint32_t` 

- `hex uint32_t` Full version encoded as hexadecimal with one byte (2 hex digits) per number (e.g. for "3.1.12" it would be 0x03010C)

- `status const char*` (e.g. "stable", "beta", "rc1", "rc2")

- `build const char*` (e.g. "custom_build")

- `hash const char*` Full Git commit hash.

- `timestamp uint64_t` Git commit date UNIX timestamp in seconds, or 0 if unavailable.

- `string const char*` (e.g. "Godot v3.1.4.stable.official.mono")

## `GDExtensionMainLoopStartupCallback`

Тип указателя на функцию

Called when starting the main loop.

`void ()`

## `GDExtensionMainLoopShutdownCallback`

Тип указателя на функцию

Called when shutting down the main loop.

`void ()`

## `GDExtensionMainLoopFrameCallback`

Тип указателя на функцию

Called for every frame iteration of the main loop.

`void ()`

## `GDExtensionMainLoopCallbacks`

Структура

- `startup_func GDExtensionMainLoopStartupCallback` Will be called after Godot is started and is fully initialized.

- `shutdown_func GDExtensionMainLoopShutdownCallback` Will be called before Godot is shutdown when it is still fully initialized.

- `frame_func GDExtensionMainLoopFrameCallback` Will be called for each process frame. This will run after all `_process()` methods on Node, and before `ScriptServer::frame()`. This is intended to be the equivalent of `ScriptLanguage::frame()` for GDExtension language bindings that don't use the script API.
