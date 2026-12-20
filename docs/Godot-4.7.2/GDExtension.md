# Нативный интерфейс GDExtension

Указатели на перечисленные функции расширение получает по имени. Метка since указывает версию появления. Описания параметров и правила владения приведены по спецификации релиза.

## `get_godot_version`

Gets the Godot version that the GDExtension was loaded into.

Доступна с 4.1

- `r_godot_version: GDExtensionGodotVersion*` — A pointer to the structure to write the version information into.

Устарела · 4.5 · get_godot_version2

## `get_godot_version2`

Gets the Godot version that the GDExtension was loaded into.

Доступна с 4.5

- `r_godot_version: GDExtensionGodotVersion2*` — A pointer to the structure to write the version information into.

## `mem_alloc`

Allocates memory.

Доступна с 4.1

- `p_bytes: size_t` — The amount of memory to allocate in bytes.

Результат `void*` — A pointer to the allocated memory, or NULL if unsuccessful.

Устарела · 4.6 · Does not allow explicitly requesting padding. · mem_alloc2

## `mem_realloc`

Reallocates memory.

Доступна с 4.1

- `p_ptr: void*` — A pointer to the previously allocated memory.

- `p_bytes: size_t` — The number of bytes to resize the memory block to.

Результат `void*` — A pointer to the allocated memory, or NULL if unsuccessful.

Устарела · 4.6 · Does not allow explicitly requesting padding. · mem_realloc2

## `mem_free`

Frees memory.

Доступна с 4.1

- `p_ptr: void*` — A pointer to the previously allocated memory.

Устарела · 4.6 · Does not allow explicitly requesting padding. · mem_free2

## `mem_alloc2`

Allocates memory.

Доступна с 4.6

- `p_bytes: size_t` — The amount of memory to allocate in bytes.

- `p_pad_align: GDExtensionBool` — If true, the returned memory will have prepadding of at least 8 bytes.

Результат `void*` — A pointer to the allocated memory, or NULL if unsuccessful.

## `mem_realloc2`

Reallocates memory.

Доступна с 4.6

- `p_ptr: void*` — A pointer to the previously allocated memory.

- `p_bytes: size_t` — The number of bytes to resize the memory block to.

- `p_pad_align: GDExtensionBool` — If true, the returned memory will have prepadding of at least 8 bytes.

Результат `void*` — A pointer to the allocated memory, or NULL if unsuccessful.

## `mem_free2`

Frees memory.

Доступна с 4.6

- `p_ptr: void*` — A pointer to the previously allocated memory.

- `p_pad_align: GDExtensionBool` — If true, the given memory was allocated with prepadding.

## `print_error`

Logs an error to Godot's built-in debugger and to the OS terminal.

Доступна с 4.1

- `p_description: const char*` — The code triggering the error.

- `p_function: const char*` — The function name where the error occurred.

- `p_file: const char*` — The file where the error occurred.

- `p_line: int32_t` — The line where the error occurred.

- `p_editor_notify: GDExtensionBool` — Whether or not to notify the editor.

## `print_error_with_message`

Logs an error with a message to Godot's built-in debugger and to the OS terminal.

Доступна с 4.1

- `p_description: const char*` — The code triggering the error.

- `p_message: const char*` — The message to show along with the error.

- `p_function: const char*` — The function name where the error occurred.

- `p_file: const char*` — The file where the error occurred.

- `p_line: int32_t` — The line where the error occurred.

- `p_editor_notify: GDExtensionBool` — Whether or not to notify the editor.

## `print_warning`

Logs a warning to Godot's built-in debugger and to the OS terminal.

Доступна с 4.1

- `p_description: const char*` — The code triggering the warning.

- `p_function: const char*` — The function name where the warning occurred.

- `p_file: const char*` — The file where the warning occurred.

- `p_line: int32_t` — The line where the warning occurred.

- `p_editor_notify: GDExtensionBool` — Whether or not to notify the editor.

## `print_warning_with_message`

Logs a warning with a message to Godot's built-in debugger and to the OS terminal.

Доступна с 4.1

- `p_description: const char*` — The code triggering the warning.

- `p_message: const char*` — The message to show along with the warning.

- `p_function: const char*` — The function name where the warning occurred.

- `p_file: const char*` — The file where the warning occurred.

- `p_line: int32_t` — The line where the warning occurred.

- `p_editor_notify: GDExtensionBool` — Whether or not to notify the editor.

## `print_script_error`

Logs a script error to Godot's built-in debugger and to the OS terminal.

Доступна с 4.1

- `p_description: const char*` — The code triggering the error.

- `p_function: const char*` — The function name where the error occurred.

- `p_file: const char*` — The file where the error occurred.

- `p_line: int32_t` — The line where the error occurred.

- `p_editor_notify: GDExtensionBool` — Whether or not to notify the editor.

## `print_script_error_with_message`

Logs a script error with a message to Godot's built-in debugger and to the OS terminal.

Доступна с 4.1

- `p_description: const char*` — The code triggering the error.

- `p_message: const char*` — The message to show along with the error.

- `p_function: const char*` — The function name where the error occurred.

- `p_file: const char*` — The file where the error occurred.

- `p_line: int32_t` — The line where the error occurred.

- `p_editor_notify: GDExtensionBool` — Whether or not to notify the editor.

## `get_native_struct_size`

Gets the size of a native struct (ex. ObjectID) in bytes.

Доступна с 4.1

- `p_name: GDExtensionConstStringNamePtr` — A pointer to a StringName identifying the struct name.

Результат `uint64_t` — The size in bytes.

## `variant_new_copy`

Copies one Variant into a another.

Доступна с 4.1

- `r_dest: GDExtensionUninitializedVariantPtr` — A pointer to the destination Variant.

- `p_src: GDExtensionConstVariantPtr` — A pointer to the source Variant.

## `variant_new_nil`

Creates a new Variant containing nil.

Доступна с 4.1

- `r_dest: GDExtensionUninitializedVariantPtr` — A pointer to the destination Variant.

## `variant_destroy`

Destroys a Variant.

Доступна с 4.1

- `p_self: GDExtensionVariantPtr` — A pointer to the Variant to destroy.

## `variant_call`

Calls a method on a Variant.

Доступна с 4.1

- `p_self: GDExtensionVariantPtr` — A pointer to the Variant.

- `p_method: GDExtensionConstStringNamePtr` — A pointer to a StringName identifying the method.

- `p_args: const GDExtensionConstVariantPtr*` — A pointer to a C array of Variant.

- `p_argument_count: GDExtensionInt` — The number of arguments.

- `r_return: GDExtensionUninitializedVariantPtr` — A pointer a Variant which will be assigned the return value.

- `r_error: GDExtensionCallError*` — A pointer the structure which will hold error information.

См. также · Variant::callp()

## `variant_call_static`

Calls a static method on a Variant.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The variant type.

- `p_method: GDExtensionConstStringNamePtr` — A pointer to a StringName identifying the method.

- `p_args: const GDExtensionConstVariantPtr*` — A pointer to a C array of Variant.

- `p_argument_count: GDExtensionInt` — The number of arguments.

- `r_return: GDExtensionUninitializedVariantPtr` — A pointer a Variant which will be assigned the return value.

- `r_error: GDExtensionCallError*` — A pointer the structure which will be updated with error information.

См. также · Variant::call_static()

## `variant_evaluate`

Evaluate an operator on two Variants.

Доступна с 4.1

- `p_op: GDExtensionVariantOperator` — The operator to evaluate.

- `p_a: GDExtensionConstVariantPtr` — The first Variant.

- `p_b: GDExtensionConstVariantPtr` — The second Variant.

- `r_return: GDExtensionUninitializedVariantPtr` — A pointer a Variant which will be assigned the return value.

- `r_valid: GDExtensionBool*` — A pointer to a boolean which will be set to false if the operation is invalid.

См. также · Variant::evaluate()

## `variant_set`

Sets a key on a Variant to a value.

Доступна с 4.1

- `p_self: GDExtensionVariantPtr` — A pointer to the Variant.

- `p_key: GDExtensionConstVariantPtr` — A pointer to a Variant representing the key.

- `p_value: GDExtensionConstVariantPtr` — A pointer to a Variant representing the value.

- `r_valid: GDExtensionBool*` — A pointer to a boolean which will be set to false if the operation is invalid.

См. также · Variant::set()

## `variant_set_named`

Sets a named key on a Variant to a value.

Доступна с 4.1

- `p_self: GDExtensionVariantPtr` — A pointer to the Variant.

- `p_key: GDExtensionConstStringNamePtr` — A pointer to a StringName representing the key.

- `p_value: GDExtensionConstVariantPtr` — A pointer to a Variant representing the value.

- `r_valid: GDExtensionBool*` — A pointer to a boolean which will be set to false if the operation is invalid.

См. также · Variant::set_named()

## `variant_set_keyed`

Sets a keyed property on a Variant to a value.

Доступна с 4.1

- `p_self: GDExtensionVariantPtr` — A pointer to the Variant.

- `p_key: GDExtensionConstVariantPtr` — A pointer to a Variant representing the key.

- `p_value: GDExtensionConstVariantPtr` — A pointer to a Variant representing the value.

- `r_valid: GDExtensionBool*` — A pointer to a boolean which will be set to false if the operation is invalid.

См. также · Variant::set_keyed()

## `variant_set_indexed`

Sets an index on a Variant to a value.

Доступна с 4.1

- `p_self: GDExtensionVariantPtr` — A pointer to the Variant.

- `p_index: GDExtensionInt` — The index.

- `p_value: GDExtensionConstVariantPtr` — A pointer to a Variant representing the value.

- `r_valid: GDExtensionBool*` — A pointer to a boolean which will be set to false if the operation is invalid.

- `r_oob: GDExtensionBool*` — A pointer to a boolean which will be set to true if the index is out of bounds.

## `variant_get`

Gets the value of a key from a Variant.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

- `p_key: GDExtensionConstVariantPtr` — A pointer to a Variant representing the key.

- `r_ret: GDExtensionUninitializedVariantPtr` — A pointer to a Variant which will be assigned the value.

- `r_valid: GDExtensionBool*` — A pointer to a boolean which will be set to false if the operation is invalid.

## `variant_get_named`

Gets the value of a named key from a Variant.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

- `p_key: GDExtensionConstStringNamePtr` — A pointer to a StringName representing the key.

- `r_ret: GDExtensionUninitializedVariantPtr` — A pointer to a Variant which will be assigned the value.

- `r_valid: GDExtensionBool*` — A pointer to a boolean which will be set to false if the operation is invalid.

## `variant_get_keyed`

Gets the value of a keyed property from a Variant.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

- `p_key: GDExtensionConstVariantPtr` — A pointer to a Variant representing the key.

- `r_ret: GDExtensionUninitializedVariantPtr` — A pointer to a Variant which will be assigned the value.

- `r_valid: GDExtensionBool*` — A pointer to a boolean which will be set to false if the operation is invalid.

## `variant_get_indexed`

Gets the value of an index from a Variant.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

- `p_index: GDExtensionInt` — The index.

- `r_ret: GDExtensionUninitializedVariantPtr` — A pointer to a Variant which will be assigned the value.

- `r_valid: GDExtensionBool*` — A pointer to a boolean which will be set to false if the operation is invalid.

- `r_oob: GDExtensionBool*` — A pointer to a boolean which will be set to true if the index is out of bounds.

## `variant_iter_init`

Initializes an iterator over a Variant.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

- `r_iter: GDExtensionUninitializedVariantPtr` — A pointer to a Variant which will be assigned the iterator.

- `r_valid: GDExtensionBool*` — A pointer to a boolean which will be set to false if the operation is invalid.

Результат `GDExtensionBool` — true if the operation is valid; otherwise false.

См. также · Variant::iter_init()

## `variant_iter_next`

Gets the next value for an iterator over a Variant.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

- `r_iter: GDExtensionVariantPtr` — A pointer to a Variant which will be assigned the iterator.

- `r_valid: GDExtensionBool*` — A pointer to a boolean which will be set to false if the operation is invalid.

Результат `GDExtensionBool` — true if the operation is valid; otherwise false.

См. также · Variant::iter_next()

## `variant_iter_get`

Gets the next value for an iterator over a Variant.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

- `r_iter: GDExtensionVariantPtr` — A pointer to a Variant which will be assigned the iterator.

- `r_ret: GDExtensionUninitializedVariantPtr` — A pointer to a Variant which will be assigned false if the operation is invalid.

- `r_valid: GDExtensionBool*` — A pointer to a boolean which will be set to false if the operation is invalid.

См. также · Variant::iter_get()

## `variant_hash`

Gets the hash of a Variant.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

Результат `GDExtensionInt` — The hash value.

См. также · Variant::hash()

## `variant_recursive_hash`

Gets the recursive hash of a Variant.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

- `p_recursion_count: GDExtensionInt` — The number of recursive loops so far.

Результат `GDExtensionInt` — The hash value.

См. также · Variant::recursive_hash()

## `variant_hash_compare`

Compares two Variants by their hash.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

- `p_other: GDExtensionConstVariantPtr` — A pointer to the other Variant to compare it to.

Результат `GDExtensionBool` — The hash value.

См. также · Variant::hash_compare()

## `variant_booleanize`

Converts a Variant to a boolean.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

Результат `GDExtensionBool` — The boolean value of the Variant.

## `variant_duplicate`

Duplicates a Variant.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

- `r_ret: GDExtensionVariantPtr` — A pointer to a Variant to store the duplicated value.

- `p_deep: GDExtensionBool` — Whether or not to duplicate deeply (when supported by the Variant type).

## `variant_stringify`

Converts a Variant to a string.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

- `r_ret: GDExtensionStringPtr` — A pointer to a String to store the resulting value.

## `variant_get_type`

Gets the type of a Variant.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

Результат `GDExtensionVariantType` — The variant type.

## `variant_has_method`

Checks if a Variant has the given method.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

- `p_method: GDExtensionConstStringNamePtr` — A pointer to a StringName with the method name.

Результат `GDExtensionBool` — true if the variant has the given method; otherwise false.

## `variant_has_member`

Checks if a type of Variant has the given member.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

- `p_member: GDExtensionConstStringNamePtr` — A pointer to a StringName with the member name.

Результат `GDExtensionBool` — true if the variant has the given method; otherwise false.

## `variant_has_key`

Checks if a Variant has a key.

Доступна с 4.1

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

- `p_key: GDExtensionConstVariantPtr` — A pointer to a Variant representing the key.

- `r_valid: GDExtensionBool*` — A pointer to a boolean which will be set to false if the key doesn't exist.

Результат `GDExtensionBool` — true if the key exists; otherwise false.

## `variant_get_object_instance_id`

Gets the object instance ID from a variant of type GDEXTENSION_VARIANT_TYPE_OBJECT. If the variant isn't of type GDEXTENSION_VARIANT_TYPE_OBJECT, then zero will be returned. The instance ID will be returned even if the object is no longer valid - use `object_get_instance_by_id()` to check if the object is still valid.

Доступна с 4.4

- `p_self: GDExtensionConstVariantPtr` — A pointer to the Variant.

Результат `GDObjectInstanceID` — The instance ID for the contained object.

## `variant_get_type_name`

Gets the name of a Variant type.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

- `r_name: GDExtensionUninitializedStringPtr` — A pointer to a String to store the Variant type name.

## `variant_get_type_by_name`

Gets the Variant type by name.

Доступна с 4.7

- `p_type_name: GDExtensionConstStringPtr` — The variant type name.

Результат `GDExtensionVariantType` — The variant type for the given name; otherwise VARIANT_MAX if name is invalid.

## `variant_can_convert`

Checks if Variants can be converted from one type to another.

Доступна с 4.1

- `p_from: GDExtensionVariantType` — The Variant type to convert from.

- `p_to: GDExtensionVariantType` — The Variant type to convert to.

Результат `GDExtensionBool` — true if the conversion is possible; otherwise false.

## `variant_can_convert_strict`

Checks if Variant can be converted from one type to another using stricter rules.

Доступна с 4.1

- `p_from: GDExtensionVariantType` — The Variant type to convert from.

- `p_to: GDExtensionVariantType` — The Variant type to convert to.

Результат `GDExtensionBool` — true if the conversion is possible; otherwise false.

## `get_variant_from_type_constructor`

Gets a pointer to a function that can create a Variant of the given type from a raw value.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

Результат `GDExtensionVariantFromTypeConstructorFunc` — A pointer to a function that can create a Variant of the given type from a raw value.

## `get_variant_to_type_constructor`

Gets a pointer to a function that can get the raw value from a Variant of the given type.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

Результат `GDExtensionTypeFromVariantConstructorFunc` — A pointer to a function that can get the raw value from a Variant of the given type.

## `variant_get_ptr_internal_getter`

Provides a function pointer for retrieving a pointer to a variant's internal value. Access to a variant's internal value can be used to modify it in-place, or to retrieve its value without the overhead of variant conversion functions. It is recommended to cache the getter for all variant types in a function table to avoid retrieval overhead upon use.  Each function assumes the variant's type has already been determined and matches the function. Invoking the function with a variant of a mismatched type has undefined behavior, and may lead to a segmentation fault.

Доступна с 4.4

- `p_type: GDExtensionVariantType` — The Variant type.

Результат `GDExtensionVariantGetInternalPtrFunc` — A pointer to a type-specific function that returns a pointer to the internal value of a variant. Check the implementation of this function (gdextension_variant_get_ptr_internal_getter) for pointee type info of each variant type.

## `variant_get_ptr_operator_evaluator`

Gets a pointer to a function that can evaluate the given Variant operator on the given Variant types.

Доступна с 4.1

- `p_operator: GDExtensionVariantOperator` — The variant operator.

- `p_type_a: GDExtensionVariantType` — The type of the first Variant.

- `p_type_b: GDExtensionVariantType` — The type of the second Variant.

Результат `GDExtensionPtrOperatorEvaluator` — A pointer to a function that can evaluate the given Variant operator on the given Variant types.

## `variant_get_ptr_builtin_method`

Gets a pointer to a function that can call a builtin method on a type of Variant.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

- `p_method: GDExtensionConstStringNamePtr` — A pointer to a StringName with the method name.

- `p_hash: GDExtensionInt` — A hash representing the method signature.

Результат `GDExtensionPtrBuiltInMethod` — A pointer to a function that can call a builtin method on a type of Variant.

## `variant_get_ptr_constructor`

Gets a pointer to a function that can call one of the constructors for a type of Variant.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

- `p_constructor: int32_t` — The index of the constructor.

Результат `GDExtensionPtrConstructor` — A pointer to a function that can call one of the constructors for a type of Variant.

## `variant_get_ptr_destructor`

Gets a pointer to a function than can call the destructor for a type of Variant.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

Результат `GDExtensionPtrDestructor` — A pointer to a function than can call the destructor for a type of Variant.

## `variant_construct`

Constructs a Variant of the given type, using the first constructor that matches the given arguments.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

- `r_base: GDExtensionUninitializedVariantPtr` — A pointer to a Variant to store the constructed value.

- `p_args: const GDExtensionConstVariantPtr*` — A pointer to a C array of Variant pointers representing the arguments for the constructor.

- `p_argument_count: int32_t` — The number of arguments to pass to the constructor.

- `r_error: GDExtensionCallError*` — A pointer the structure which will be updated with error information.

## `variant_get_ptr_setter`

Gets a pointer to a function that can call a member's setter on the given Variant type.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

- `p_member: GDExtensionConstStringNamePtr` — A pointer to a StringName with the member name.

Результат `GDExtensionPtrSetter` — A pointer to a function that can call a member's setter on the given Variant type.

## `variant_get_ptr_getter`

Gets a pointer to a function that can call a member's getter on the given Variant type.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

- `p_member: GDExtensionConstStringNamePtr` — A pointer to a StringName with the member name.

Результат `GDExtensionPtrGetter` — A pointer to a function that can call a member's getter on the given Variant type.

## `variant_get_ptr_indexed_setter`

Gets a pointer to a function that can set an index on the given Variant type.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

Результат `GDExtensionPtrIndexedSetter` — A pointer to a function that can set an index on the given Variant type.

## `variant_get_ptr_indexed_getter`

Gets a pointer to a function that can get an index on the given Variant type.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

Результат `GDExtensionPtrIndexedGetter` — A pointer to a function that can get an index on the given Variant type.

## `variant_get_ptr_keyed_setter`

Gets a pointer to a function that can set a key on the given Variant type.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

Результат `GDExtensionPtrKeyedSetter` — A pointer to a function that can set a key on the given Variant type.

## `variant_get_ptr_keyed_getter`

Gets a pointer to a function that can get a key on the given Variant type.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

Результат `GDExtensionPtrKeyedGetter` — A pointer to a function that can get a key on the given Variant type.

## `variant_get_ptr_keyed_checker`

Gets a pointer to a function that can check a key on the given Variant type.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

Результат `GDExtensionPtrKeyedChecker` — A pointer to a function that can check a key on the given Variant type.

## `variant_get_constant_value`

Gets the value of a constant from the given Variant type.

Доступна с 4.1

- `p_type: GDExtensionVariantType` — The Variant type.

- `p_constant: GDExtensionConstStringNamePtr` — A pointer to a StringName with the constant name.

- `r_ret: GDExtensionUninitializedVariantPtr` — A pointer to a Variant to store the value.

## `variant_get_ptr_utility_function`

Gets a pointer to a function that can call a Variant utility function.

Доступна с 4.1

- `p_function: GDExtensionConstStringNamePtr` — A pointer to a StringName with the function name.

- `p_hash: GDExtensionInt` — A hash representing the function signature.

Результат `GDExtensionPtrUtilityFunction` — A pointer to a function that can call a Variant utility function.

## `string_new_with_latin1_chars`

Creates a String from a Latin-1 encoded C string.

Доступна с 4.1

- `r_dest: GDExtensionUninitializedStringPtr` — A pointer to a Variant to hold the newly created String.

- `p_contents: const char*` — A pointer to a Latin-1 encoded C string (null terminated).

## `string_new_with_utf8_chars`

Creates a String from a UTF-8 encoded C string.

Доступна с 4.1

- `r_dest: GDExtensionUninitializedStringPtr` — A pointer to a Variant to hold the newly created String.

- `p_contents: const char*` — A pointer to a UTF-8 encoded C string (null terminated).

## `string_new_with_utf16_chars`

Creates a String from a UTF-16 encoded C string.

Доступна с 4.1

- `r_dest: GDExtensionUninitializedStringPtr` — A pointer to a Variant to hold the newly created String.

- `p_contents: const char16_t*` — A pointer to a UTF-16 encoded C string (null terminated).

## `string_new_with_utf32_chars`

Creates a String from a UTF-32 encoded C string.

Доступна с 4.1

- `r_dest: GDExtensionUninitializedStringPtr` — A pointer to a Variant to hold the newly created String.

- `p_contents: const char32_t*` — A pointer to a UTF-32 encoded C string (null terminated).

## `string_new_with_wide_chars`

Creates a String from a wide C string.

Доступна с 4.1

- `r_dest: GDExtensionUninitializedStringPtr` — A pointer to a Variant to hold the newly created String.

- `p_contents: const wchar_t*` — A pointer to a wide C string (null terminated).

## `string_new_with_latin1_chars_and_len`

Creates a String from a Latin-1 encoded C string with the given length.

Доступна с 4.1

- `r_dest: GDExtensionUninitializedStringPtr` — A pointer to a Variant to hold the newly created String.

- `p_contents: const char*` — A pointer to a Latin-1 encoded C string.

- `p_size: GDExtensionInt` — The number of characters (= number of bytes).

## `string_new_with_utf8_chars_and_len`

Creates a String from a UTF-8 encoded C string with the given length.

Доступна с 4.1

- `r_dest: GDExtensionUninitializedStringPtr` — A pointer to a Variant to hold the newly created String.

- `p_contents: const char*` — A pointer to a UTF-8 encoded C string.

- `p_size: GDExtensionInt` — The number of bytes (not code units).

Устарела · 4.3 · string_new_with_utf8_chars_and_len2

## `string_new_with_utf8_chars_and_len2`

Creates a String from a UTF-8 encoded C string with the given length.

Доступна с 4.3

- `r_dest: GDExtensionUninitializedStringPtr` — A pointer to a Variant to hold the newly created String.

- `p_contents: const char*` — A pointer to a UTF-8 encoded C string.

- `p_size: GDExtensionInt` — The number of bytes (not code units).

Результат `GDExtensionInt` — Error code signifying if the operation successful.

## `string_new_with_utf16_chars_and_len`

Creates a String from a UTF-16 encoded C string with the given length.

Доступна с 4.1

- `r_dest: GDExtensionUninitializedStringPtr` — A pointer to a Variant to hold the newly created String.

- `p_contents: const char16_t*` — A pointer to a UTF-16 encoded C string.

- `p_char_count: GDExtensionInt` — The number of characters (not bytes).

Устарела · 4.3 · string_new_with_utf16_chars_and_len2

## `string_new_with_utf16_chars_and_len2`

Creates a String from a UTF-16 encoded C string with the given length.

Доступна с 4.3

- `r_dest: GDExtensionUninitializedStringPtr` — A pointer to a Variant to hold the newly created String.

- `p_contents: const char16_t*` — A pointer to a UTF-16 encoded C string.

- `p_char_count: GDExtensionInt` — The number of characters (not bytes).

- `p_default_little_endian: GDExtensionBool` — If true, UTF-16 use little endian.

Результат `GDExtensionInt` — Error code signifying if the operation successful.

## `string_new_with_utf32_chars_and_len`

Creates a String from a UTF-32 encoded C string with the given length.

Доступна с 4.1

- `r_dest: GDExtensionUninitializedStringPtr` — A pointer to a Variant to hold the newly created String.

- `p_contents: const char32_t*` — A pointer to a UTF-32 encoded C string.

- `p_char_count: GDExtensionInt` — The number of characters (not bytes).

## `string_new_with_wide_chars_and_len`

Creates a String from a wide C string with the given length.

Доступна с 4.1

- `r_dest: GDExtensionUninitializedStringPtr` — A pointer to a Variant to hold the newly created String.

- `p_contents: const wchar_t*` — A pointer to a wide C string.

- `p_char_count: GDExtensionInt` — The number of characters (not bytes).

## `string_to_latin1_chars`

Converts a String to a Latin-1 encoded C string. It doesn't write a null terminator.

Доступна с 4.1

- `p_self: GDExtensionConstStringPtr` — A pointer to the String.

- `r_text: char*` — A pointer to the buffer to hold the resulting data. If NULL is passed in, only the length will be computed.

- `p_max_write_length: GDExtensionInt` — The maximum number of characters that can be written to r_text. It has no affect on the return value.

Результат `GDExtensionInt` — The resulting encoded string length in characters, not including a null terminator. Characters that cannot be converted to Latin-1 are replaced with a space.

## `string_to_utf8_chars`

Converts a String to a UTF-8 encoded C string. It doesn't write a null terminator.

Доступна с 4.1

- `p_self: GDExtensionConstStringPtr` — A pointer to the String.

- `r_text: char*` — A pointer to the buffer to hold the resulting data. If NULL is passed in, only the length will be computed.

- `p_max_write_length: GDExtensionInt` — The maximum number of characters that can be written to r_text. It has no affect on the return value.

Результат `GDExtensionInt` — The resulting encoded string length in bytes (not characters), not including a null terminator.

## `string_to_utf16_chars`

Converts a String to a UTF-16 encoded C string. It doesn't write a null terminator.

Доступна с 4.1

- `p_self: GDExtensionConstStringPtr` — A pointer to the String.

- `r_text: char16_t*` — A pointer to the buffer to hold the resulting data. If NULL is passed in, only the length will be computed.

- `p_max_write_length: GDExtensionInt` — The maximum number of characters that can be written to r_text. It has no affect on the return value.

Результат `GDExtensionInt` — The resulting encoded string length in 16-bit code units (not bytes or characters), not including a null terminator.

## `string_to_utf32_chars`

Converts a String to a UTF-32 encoded C string. It doesn't write a null terminator.

Доступна с 4.1

- `p_self: GDExtensionConstStringPtr` — A pointer to the String.

- `r_text: char32_t*` — A pointer to the buffer to hold the resulting data. If NULL is passed in, only the length will be computed.

- `p_max_write_length: GDExtensionInt` — The maximum number of characters that can be written to r_text. It has no affect on the return value.

Результат `GDExtensionInt` — The resulting encoded string length in characters (not bytes), not including a null terminator.

## `string_to_wide_chars`

Converts a String to a wide C string. It doesn't write a null terminator.

Доступна с 4.1

- `p_self: GDExtensionConstStringPtr` — A pointer to the String.

- `r_text: wchar_t*` — A pointer to the buffer to hold the resulting data. If NULL is passed in, only the length will be computed.

- `p_max_write_length: GDExtensionInt` — The maximum number of characters that can be written to r_text. It has no affect on the return value.

Результат `GDExtensionInt` — The resulting encoded string length in characters (for UTF-32) or 16-bit code units (for UTF-16), depending on the wchar_t representation. Does not include a null terminator.

## `string_operator_index`

Gets a pointer to the character at the given index from a String.

Доступна с 4.1

- `p_self: GDExtensionStringPtr` — A pointer to the String.

- `p_index: GDExtensionInt` — The index.

Результат `char32_t*` — A pointer to the requested character.

## `string_operator_index_const`

Gets a const pointer to the character at the given index from a String.

Доступна с 4.1

- `p_self: GDExtensionConstStringPtr` — A pointer to the String.

- `p_index: GDExtensionInt` — The index.

Результат `const char32_t*` — A const pointer to the requested character.

## `string_operator_plus_eq_string`

Appends another String to a String.

Доступна с 4.1

- `p_self: GDExtensionStringPtr` — A pointer to the String.

- `p_b: GDExtensionConstStringPtr` — A pointer to the other String to append.

## `string_operator_plus_eq_char`

Appends a character to a String.

Доступна с 4.1

- `p_self: GDExtensionStringPtr` — A pointer to the String.

- `p_b: char32_t` — A pointer to the character to append.

## `string_operator_plus_eq_cstr`

Appends a Latin-1 encoded C string to a String.

Доступна с 4.1

- `p_self: GDExtensionStringPtr` — A pointer to the String.

- `p_b: const char*` — A pointer to a Latin-1 encoded C string (null terminated).

## `string_operator_plus_eq_wcstr`

Appends a wide C string to a String.

Доступна с 4.1

- `p_self: GDExtensionStringPtr` — A pointer to the String.

- `p_b: const wchar_t*` — A pointer to a wide C string (null terminated).

## `string_operator_plus_eq_c32str`

Appends a UTF-32 encoded C string to a String.

Доступна с 4.1

- `p_self: GDExtensionStringPtr` — A pointer to the String.

- `p_b: const char32_t*` — A pointer to a UTF-32 encoded C string (null terminated).

## `string_resize`

Resizes the underlying string data to the given number of characters. Space needs to be allocated for the null terminating character ('\0') which also must be added manually, in order for all string functions to work correctly.  Warning: This is an error-prone operation - only use it if there's no other efficient way to accomplish your goal.

Доступна с 4.2

- `p_self: GDExtensionStringPtr` — A pointer to the String.

- `p_resize: GDExtensionInt` — The new length for the String.

Результат `GDExtensionInt` — Error code signifying if the operation successful.

## `string_name_new_with_latin1_chars`

Creates a StringName from a Latin-1 encoded C string. If `p_is_static` is true, then: - The StringName will reuse the `p_contents` buffer instead of copying it. - You must guarantee that the buffer remains valid for the duration of the application (e.g. string literal). - You must not call a destructor for this StringName. Incrementing the initial reference once should achieve this.  `p_is_static` is purely an optimization and can easily introduce undefined behavior if used wrong. In case of doubt, set it to false.

Доступна с 4.2

- `r_dest: GDExtensionUninitializedStringNamePtr` — A pointer to uninitialized storage, into which the newly created StringName is constructed.

- `p_contents: const char*` — A pointer to a C string (null terminated and Latin-1 or ASCII encoded).

- `p_is_static: GDExtensionBool` — Whether the StringName reuses the buffer directly (see above).

## `string_name_new_with_utf8_chars`

Creates a StringName from a UTF-8 encoded C string.

Доступна с 4.2

- `r_dest: GDExtensionUninitializedStringNamePtr` — A pointer to uninitialized storage, into which the newly created StringName is constructed.

- `p_contents: const char*` — A pointer to a C string (null terminated and UTF-8 encoded).

## `string_name_new_with_utf8_chars_and_len`

Creates a StringName from a UTF-8 encoded string with a given number of characters.

Доступна с 4.2

- `r_dest: GDExtensionUninitializedStringNamePtr` — A pointer to uninitialized storage, into which the newly created StringName is constructed.

- `p_contents: const char*` — A pointer to a C string (null terminated and UTF-8 encoded).

- `p_size: GDExtensionInt` — The number of bytes (not UTF-8 code points).

## `xml_parser_open_buffer`

Opens a raw XML buffer on an XMLParser instance.

Доступна с 4.1

- `p_instance: GDExtensionObjectPtr` — A pointer to an XMLParser object.

- `p_buffer: const uint8_t*` — A pointer to the buffer.

- `p_size: size_t` — The size of the buffer.

Результат `GDExtensionInt` — A Godot error code (ex. OK, ERR_INVALID_DATA, etc).

См. также · XMLParser::open_buffer()

## `file_access_store_buffer`

Stores the given buffer using an instance of FileAccess.

Доступна с 4.1

- `p_instance: GDExtensionObjectPtr` — A pointer to a FileAccess object.

- `p_src: const uint8_t*` — A pointer to the buffer.

- `p_length: uint64_t` — The size of the buffer.

См. также · FileAccess::store_buffer()

## `file_access_get_buffer`

Reads the next p_length bytes into the given buffer using an instance of FileAccess.

Доступна с 4.1

- `p_instance: GDExtensionConstObjectPtr` — A pointer to a FileAccess object.

- `p_dst: uint8_t*` — A pointer to the buffer to store the data.

- `p_length: uint64_t` — The requested number of bytes to read.

Результат `uint64_t` — The actual number of bytes read (may be less than requested).

## `image_ptrw`

Returns writable pointer to internal Image buffer.

Доступна с 4.3

- `p_instance: GDExtensionObjectPtr` — A pointer to a Image object.

Результат `uint8_t*` — Pointer to internal Image buffer.

См. также · Image::ptrw()

## `image_ptr`

Returns read only pointer to internal Image buffer.

Доступна с 4.3

- `p_instance: GDExtensionObjectPtr` — A pointer to a Image object.

Результат `const uint8_t*` — Pointer to internal Image buffer.

См. также · Image::ptr()

## `worker_thread_pool_add_native_group_task`

Adds a group task to an instance of WorkerThreadPool.

Доступна с 4.1

- `p_instance: GDExtensionObjectPtr` — A pointer to a WorkerThreadPool object.

- `p_func: GDExtensionWorkerThreadPoolGroupTask` — A pointer to a function to run in the thread pool.

- `p_userdata: void*` — A pointer to arbitrary data which will be passed to p_func.

- `p_elements: int32_t` — The number of element needed in the group.

- `p_tasks: int32_t` — The number of tasks needed in the group.

- `p_high_priority: GDExtensionBool` — Whether or not this is a high priority task.

- `p_description: GDExtensionConstStringPtr` — A pointer to a String with the task description.

Результат `int64_t` — The task group ID.

См. также · WorkerThreadPool::add_group_task()

## `worker_thread_pool_add_native_task`

Adds a task to an instance of WorkerThreadPool.

Доступна с 4.1

- `p_instance: GDExtensionObjectPtr` — A pointer to a WorkerThreadPool object.

- `p_func: GDExtensionWorkerThreadPoolTask` — A pointer to a function to run in the thread pool.

- `p_userdata: void*` — A pointer to arbitrary data which will be passed to p_func.

- `p_high_priority: GDExtensionBool` — Whether or not this is a high priority task.

- `p_description: GDExtensionConstStringPtr` — A pointer to a String with the task description.

Результат `int64_t` — The task ID.

## `packed_byte_array_operator_index`

Gets a pointer to a byte in a PackedByteArray.

Доступна с 4.1

- `p_self: GDExtensionTypePtr` — A pointer to a PackedByteArray object.

- `p_index: GDExtensionInt` — The index of the byte to get.

Результат `uint8_t*` — A pointer to the requested byte.

## `packed_byte_array_operator_index_const`

Gets a const pointer to a byte in a PackedByteArray.

Доступна с 4.1

- `p_self: GDExtensionConstTypePtr` — A const pointer to a PackedByteArray object.

- `p_index: GDExtensionInt` — The index of the byte to get.

Результат `const uint8_t*` — A const pointer to the requested byte.

## `packed_float32_array_operator_index`

Gets a pointer to a 32-bit float in a PackedFloat32Array.

Доступна с 4.1

- `p_self: GDExtensionTypePtr` — A pointer to a PackedFloat32Array object.

- `p_index: GDExtensionInt` — The index of the float to get.

Результат `float*` — A pointer to the requested 32-bit float.

## `packed_float32_array_operator_index_const`

Gets a const pointer to a 32-bit float in a PackedFloat32Array.

Доступна с 4.1

- `p_self: GDExtensionConstTypePtr` — A const pointer to a PackedFloat32Array object.

- `p_index: GDExtensionInt` — The index of the float to get.

Результат `const float*` — A const pointer to the requested 32-bit float.

## `packed_float64_array_operator_index`

Gets a pointer to a 64-bit float in a PackedFloat64Array.

Доступна с 4.1

- `p_self: GDExtensionTypePtr` — A pointer to a PackedFloat64Array object.

- `p_index: GDExtensionInt` — The index of the float to get.

Результат `double*` — A pointer to the requested 64-bit float.

## `packed_float64_array_operator_index_const`

Gets a const pointer to a 64-bit float in a PackedFloat64Array.

Доступна с 4.1

- `p_self: GDExtensionConstTypePtr` — A const pointer to a PackedFloat64Array object.

- `p_index: GDExtensionInt` — The index of the float to get.

Результат `const double*` — A const pointer to the requested 64-bit float.

## `packed_int32_array_operator_index`

Gets a pointer to a 32-bit integer in a PackedInt32Array.

Доступна с 4.1

- `p_self: GDExtensionTypePtr` — A pointer to a PackedInt32Array object.

- `p_index: GDExtensionInt` — The index of the integer to get.

Результат `int32_t*` — A pointer to the requested 32-bit integer.

## `packed_int32_array_operator_index_const`

Gets a const pointer to a 32-bit integer in a PackedInt32Array.

Доступна с 4.1

- `p_self: GDExtensionConstTypePtr` — A const pointer to a PackedInt32Array object.

- `p_index: GDExtensionInt` — The index of the integer to get.

Результат `const int32_t*` — A const pointer to the requested 32-bit integer.

## `packed_int64_array_operator_index`

Gets a pointer to a 64-bit integer in a PackedInt64Array.

Доступна с 4.1

- `p_self: GDExtensionTypePtr` — A pointer to a PackedInt64Array object.

- `p_index: GDExtensionInt` — The index of the integer to get.

Результат `int64_t*` — A pointer to the requested 64-bit integer.

## `packed_int64_array_operator_index_const`

Gets a const pointer to a 64-bit integer in a PackedInt64Array.

Доступна с 4.1

- `p_self: GDExtensionConstTypePtr` — A const pointer to a PackedInt64Array object.

- `p_index: GDExtensionInt` — The index of the integer to get.

Результат `const int64_t*` — A const pointer to the requested 64-bit integer.

## `packed_string_array_operator_index`

Gets a pointer to a string in a PackedStringArray.

Доступна с 4.1

- `p_self: GDExtensionTypePtr` — A pointer to a PackedStringArray object.

- `p_index: GDExtensionInt` — The index of the String to get.

Результат `GDExtensionStringPtr` — A pointer to the requested String.

## `packed_string_array_operator_index_const`

Gets a const pointer to a string in a PackedStringArray.

Доступна с 4.1

- `p_self: GDExtensionConstTypePtr` — A const pointer to a PackedStringArray object.

- `p_index: GDExtensionInt` — The index of the String to get.

Результат `GDExtensionStringPtr` — A const pointer to the requested String.

## `packed_vector2_array_operator_index`

Gets a pointer to a Vector2 in a PackedVector2Array.

Доступна с 4.1

- `p_self: GDExtensionTypePtr` — A pointer to a PackedVector2Array object.

- `p_index: GDExtensionInt` — The index of the Vector2 to get.

Результат `GDExtensionTypePtr` — A pointer to the requested Vector2.

## `packed_vector2_array_operator_index_const`

Gets a const pointer to a Vector2 in a PackedVector2Array.

Доступна с 4.1

- `p_self: GDExtensionConstTypePtr` — A const pointer to a PackedVector2Array object.

- `p_index: GDExtensionInt` — The index of the Vector2 to get.

Результат `GDExtensionTypePtr` — A const pointer to the requested Vector2.

## `packed_vector3_array_operator_index`

Gets a pointer to a Vector3 in a PackedVector3Array.

Доступна с 4.1

- `p_self: GDExtensionTypePtr` — A pointer to a PackedVector3Array object.

- `p_index: GDExtensionInt` — The index of the Vector3 to get.

Результат `GDExtensionTypePtr` — A pointer to the requested Vector3.

## `packed_vector3_array_operator_index_const`

Gets a const pointer to a Vector3 in a PackedVector3Array.

Доступна с 4.1

- `p_self: GDExtensionConstTypePtr` — A const pointer to a PackedVector3Array object.

- `p_index: GDExtensionInt` — The index of the Vector3 to get.

Результат `GDExtensionTypePtr` — A const pointer to the requested Vector3.

## `packed_vector4_array_operator_index`

Gets a pointer to a Vector4 in a PackedVector4Array.

Доступна с 4.3

- `p_self: GDExtensionTypePtr` — A pointer to a PackedVector4Array object.

- `p_index: GDExtensionInt` — The index of the Vector4 to get.

Результат `GDExtensionTypePtr` — A pointer to the requested Vector4.

## `packed_vector4_array_operator_index_const`

Gets a const pointer to a Vector4 in a PackedVector4Array.

Доступна с 4.3

- `p_self: GDExtensionConstTypePtr` — A const pointer to a PackedVector4Array object.

- `p_index: GDExtensionInt` — The index of the Vector4 to get.

Результат `GDExtensionTypePtr` — A const pointer to the requested Vector4.

## `packed_color_array_operator_index`

Gets a pointer to a color in a PackedColorArray.

Доступна с 4.1

- `p_self: GDExtensionTypePtr` — A pointer to a PackedColorArray object.

- `p_index: GDExtensionInt` — The index of the Color to get.

Результат `GDExtensionTypePtr` — A pointer to the requested Color.

## `packed_color_array_operator_index_const`

Gets a const pointer to a color in a PackedColorArray.

Доступна с 4.1

- `p_self: GDExtensionConstTypePtr` — A const pointer to a PackedColorArray object.

- `p_index: GDExtensionInt` — The index of the Color to get.

Результат `GDExtensionTypePtr` — A const pointer to the requested Color.

## `array_operator_index`

Gets a pointer to a Variant in an Array.

Доступна с 4.1

- `p_self: GDExtensionTypePtr` — A pointer to an Array object.

- `p_index: GDExtensionInt` — The index of the Variant to get.

Результат `GDExtensionVariantPtr` — A pointer to the requested Variant.

## `array_operator_index_const`

Gets a const pointer to a Variant in an Array.

Доступна с 4.1

- `p_self: GDExtensionConstTypePtr` — A const pointer to an Array object.

- `p_index: GDExtensionInt` — The index of the Variant to get.

Результат `GDExtensionVariantPtr` — A const pointer to the requested Variant.

## `array_ref`

Sets an Array to be a reference to another Array object.

Доступна с 4.1

- `p_self: GDExtensionTypePtr` — A pointer to the Array object to update.

- `p_from: GDExtensionConstTypePtr` — A pointer to the Array object to reference.

Устарела · 4.5 · Removed from interface. Use copy constructor instead.

## `array_set_typed`

Makes an Array into a typed Array.

Доступна с 4.1

- `p_self: GDExtensionTypePtr` — A pointer to the Array.

- `p_type: GDExtensionVariantType` — The type of Variant the Array will store.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the name of the object (if p_type is GDEXTENSION_VARIANT_TYPE_OBJECT).

- `p_script: GDExtensionConstVariantPtr` — A pointer to a Script object (if p_type is GDEXTENSION_VARIANT_TYPE_OBJECT and the base class is extended by a script).

## `dictionary_operator_index`

Gets a pointer to a Variant in a Dictionary with the given key.

Доступна с 4.1

- `p_self: GDExtensionTypePtr` — A pointer to a Dictionary object.

- `p_key: GDExtensionConstVariantPtr` — A pointer to a Variant representing the key.

Результат `GDExtensionVariantPtr` — A pointer to a Variant representing the value at the given key.

## `dictionary_operator_index_const`

Gets a const pointer to a Variant in a Dictionary with the given key.

Доступна с 4.1

- `p_self: GDExtensionConstTypePtr` — A const pointer to a Dictionary object.

- `p_key: GDExtensionConstVariantPtr` — A pointer to a Variant representing the key.

Результат `GDExtensionVariantPtr` — A const pointer to a Variant representing the value at the given key.

## `dictionary_set_typed`

Makes a Dictionary into a typed Dictionary.

Доступна с 4.4

- `p_self: GDExtensionTypePtr` — A pointer to the Dictionary.

- `p_key_type: GDExtensionVariantType` — The type of Variant the Dictionary key will store.

- `p_key_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the name of the object (if p_key_type is GDEXTENSION_VARIANT_TYPE_OBJECT).

- `p_key_script: GDExtensionConstVariantPtr` — A pointer to a Script object (if p_key_type is GDEXTENSION_VARIANT_TYPE_OBJECT and the base class is extended by a script).

- `p_value_type: GDExtensionVariantType` — The type of Variant the Dictionary value will store.

- `p_value_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the name of the object (if p_value_type is GDEXTENSION_VARIANT_TYPE_OBJECT).

- `p_value_script: GDExtensionConstVariantPtr` — A pointer to a Script object (if p_value_type is GDEXTENSION_VARIANT_TYPE_OBJECT and the base class is extended by a script).

## `object_method_bind_call`

Calls a method on an Object.

Доступна с 4.1

- `p_method_bind: GDExtensionMethodBindPtr` — A pointer to the MethodBind representing the method on the Object's class.

- `p_instance: GDExtensionObjectPtr` — A pointer to the Object.

- `p_args: const GDExtensionConstVariantPtr*` — A pointer to a C array of Variants representing the arguments.

- `p_arg_count: GDExtensionInt` — The number of arguments.

- `r_ret: GDExtensionUninitializedVariantPtr` — A pointer to Variant which will receive the return value.

- `r_error: GDExtensionCallError*` — A pointer to a GDExtensionCallError struct that will receive error information.

## `object_method_bind_ptrcall`

Calls a method on an Object (using a "ptrcall").

Доступна с 4.1

- `p_method_bind: GDExtensionMethodBindPtr` — A pointer to the MethodBind representing the method on the Object's class.

- `p_instance: GDExtensionObjectPtr` — A pointer to the Object.

- `p_args: const GDExtensionConstTypePtr*` — A pointer to a C array representing the arguments.

- `r_ret: GDExtensionTypePtr` — A pointer to the Object that will receive the return value.

## `object_destroy`

Destroys an Object.

Доступна с 4.1

- `p_o: GDExtensionObjectPtr` — A pointer to the Object.

## `global_get_singleton`

Gets a global singleton by name.

Доступна с 4.1

- `p_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the singleton name.

Результат `GDExtensionObjectPtr` — A pointer to the singleton Object.

## `object_get_instance_binding`

Gets a pointer representing an Object's instance binding.

Доступна с 4.1

- `p_o: GDExtensionObjectPtr` — A pointer to the Object.

- `p_token: void*` — A token the library received by the GDExtension's entry point function.

- `p_callbacks: const GDExtensionInstanceBindingCallbacks*` — A pointer to a GDExtensionInstanceBindingCallbacks struct.

Результат `void*` — A pointer to the instance binding.

## `object_set_instance_binding`

Sets an Object's instance binding.

Доступна с 4.1

- `p_o: GDExtensionObjectPtr` — A pointer to the Object.

- `p_token: void*` — A token the library received by the GDExtension's entry point function.

- `p_binding: void*` — A pointer to the instance binding.

- `p_callbacks: const GDExtensionInstanceBindingCallbacks*` — A pointer to a GDExtensionInstanceBindingCallbacks struct.

## `object_free_instance_binding`

Free an Object's instance binding.

Доступна с 4.2

- `p_o: GDExtensionObjectPtr` — A pointer to the Object.

- `p_token: void*` — A token the library received by the GDExtension's entry point function.

## `object_set_instance`

Sets an extension class instance on a Object. `p_classname` should be a registered extension class and should extend the `p_o` Object's class.

Доступна с 4.1

- `p_o: GDExtensionObjectPtr` — A pointer to the Object.

- `p_classname: GDExtensionConstStringNamePtr` — A pointer to a StringName with the registered extension class's name.

- `p_instance: GDExtensionClassInstancePtr` — A pointer to the extension class instance.

## `object_get_class_name`

Gets the class name of an Object. If the GDExtension wraps the Godot object in an abstraction specific to its class, this is the function that should be used to determine which wrapper to use.

Доступна с 4.1

- `p_object: GDExtensionConstObjectPtr` — A pointer to the Object.

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `r_class_name: GDExtensionUninitializedStringNamePtr` — A pointer to a String to receive the class name.

Результат `GDExtensionBool` — true if successful in getting the class name; otherwise false.

## `object_cast_to`

Casts an Object to a different type.

Доступна с 4.1

- `p_object: GDExtensionConstObjectPtr` — A pointer to the Object.

- `p_class_tag: void*` — A pointer uniquely identifying a built-in class in the ClassDB.

Результат `GDExtensionObjectPtr` — Returns a pointer to the Object, or NULL if it can't be cast to the requested type.

Устарела · 4.7 · Use the `is_class` method on `Object` to check if an object can be cast instead. If true, the previous pointer can be reinterpreted as a pointer to the target type.

## `object_get_instance_from_id`

Gets an Object by its instance ID.

Доступна с 4.1

- `p_instance_id: GDObjectInstanceID` — The instance ID.

Результат `GDExtensionObjectPtr` — A pointer to the Object.

## `object_get_instance_id`

Gets the instance ID from an Object.

Доступна с 4.1

- `p_object: GDExtensionConstObjectPtr` — A pointer to the Object.

Результат `GDObjectInstanceID` — The instance ID.

## `object_has_script_method`

Checks if this object has a script with the given method.

Доступна с 4.3

- `p_object: GDExtensionConstObjectPtr` — A pointer to the Object.

- `p_method: GDExtensionConstStringNamePtr` — A pointer to a StringName identifying the method.

Результат `GDExtensionBool` — true if the object has a script and that script has a method with the given name. Returns false if the object has no script.

## `object_call_script_method`

Call the given script method on this object.

Доступна с 4.3

- `p_object: GDExtensionObjectPtr` — A pointer to the Object.

- `p_method: GDExtensionConstStringNamePtr` — A pointer to a StringName identifying the method.

- `p_args: const GDExtensionConstVariantPtr*` — A pointer to a C array of Variant.

- `p_argument_count: GDExtensionInt` — The number of arguments.

- `r_return: GDExtensionUninitializedVariantPtr` — A pointer a Variant which will be assigned the return value.

- `r_error: GDExtensionCallError*` — A pointer the structure which will hold error information.

## `ref_get_object`

Gets the Object from a reference.

Доступна с 4.1

- `p_ref: GDExtensionConstRefPtr` — A pointer to the reference.

Результат `GDExtensionObjectPtr` — A pointer to the Object from the reference or NULL.

## `ref_set_object`

Sets the Object referred to by a reference.

Доступна с 4.1

- `p_ref: GDExtensionRefPtr` — A pointer to the reference.

- `p_object: GDExtensionObjectPtr` — A pointer to the Object to refer to.

## `script_instance_create`

Creates a script instance that contains the given info and instance data.

Доступна с 4.1

- `p_info: const GDExtensionScriptInstanceInfo*` — A pointer to a GDExtensionScriptInstanceInfo struct.

- `p_instance_data: GDExtensionScriptInstanceDataPtr` — A pointer to a data representing the script instance in the GDExtension. This will be passed to all the function pointers on p_info.

Результат `GDExtensionScriptInstancePtr` — A pointer to a ScriptInstanceExtension object.

Устарела · 4.2 · script_instance_create3

## `script_instance_create2`

Creates a script instance that contains the given info and instance data.

Доступна с 4.2

- `p_info: const GDExtensionScriptInstanceInfo2*` — A pointer to a GDExtensionScriptInstanceInfo2 struct.

- `p_instance_data: GDExtensionScriptInstanceDataPtr` — A pointer to a data representing the script instance in the GDExtension. This will be passed to all the function pointers on p_info.

Результат `GDExtensionScriptInstancePtr` — A pointer to a ScriptInstanceExtension object.

Устарела · 4.3 · script_instance_create3

## `script_instance_create3`

Creates a script instance that contains the given info and instance data.

Доступна с 4.3

- `p_info: const GDExtensionScriptInstanceInfo3*` — A pointer to a GDExtensionScriptInstanceInfo3 struct.

- `p_instance_data: GDExtensionScriptInstanceDataPtr` — A pointer to a data representing the script instance in the GDExtension. This will be passed to all the function pointers on p_info.

Результат `GDExtensionScriptInstancePtr` — A pointer to a ScriptInstanceExtension object.

## `placeholder_script_instance_create`

Creates a placeholder script instance for a given script and instance. This interface is optional as a custom placeholder could also be created with script_instance_create().

Доступна с 4.2

- `p_language: GDExtensionObjectPtr` — A pointer to a ScriptLanguage.

- `p_script: GDExtensionObjectPtr` — A pointer to a Script.

- `p_owner: GDExtensionObjectPtr` — A pointer to an Object.

Результат `GDExtensionScriptInstancePtr` — A pointer to a PlaceHolderScriptInstance object.

## `placeholder_script_instance_update`

Updates a placeholder script instance with the given properties and values. The passed in placeholder must be an instance of PlaceHolderScriptInstance such as the one returned by placeholder_script_instance_create().

Доступна с 4.2

- `p_placeholder: GDExtensionScriptInstancePtr` — A pointer to a PlaceHolderScriptInstance.

- `p_properties: GDExtensionConstTypePtr` — A pointer to an Array of Dictionary representing PropertyInfo.

- `p_values: GDExtensionConstTypePtr` — A pointer to a Dictionary mapping StringName to Variant values.

## `object_get_script_instance`

Get the script instance data attached to this object.

Доступна с 4.2

- `p_object: GDExtensionConstObjectPtr` — A pointer to the Object.

- `p_language: GDExtensionObjectPtr` — A pointer to the language expected for this script instance.

Результат `GDExtensionScriptInstanceDataPtr` — A GDExtensionScriptInstanceDataPtr that was attached to this object as part of script_instance_create.

## `object_set_script_instance`

Set the script instance data attached to this object.

Доступна с 4.5

- `p_object: GDExtensionObjectPtr` — A pointer to the Object.

- `p_script_instance: GDExtensionScriptInstanceDataPtr` — A pointer to the script instance data to attach to this object.

## `callable_custom_create`

Creates a custom Callable object from a function pointer. Provided struct can be safely freed once the function returns.

Доступна с 4.2

- `r_callable: GDExtensionUninitializedTypePtr` — A pointer that will receive the new Callable.

- `p_callable_custom_info: GDExtensionCallableCustomInfo*` — The info required to construct a Callable.

Устарела · 4.3 · callable_custom_create2

## `callable_custom_create2`

Creates a custom Callable object from a function pointer. Provided struct can be safely freed once the function returns.

Доступна с 4.3

- `r_callable: GDExtensionUninitializedTypePtr` — A pointer that will receive the new Callable.

- `p_callable_custom_info: GDExtensionCallableCustomInfo2*` — The info required to construct a Callable.

## `callable_custom_get_userdata`

Retrieves the userdata pointer from a custom Callable. If the Callable is not a custom Callable or the token does not match the one provided to callable_custom_create() via GDExtensionCallableCustomInfo then NULL will be returned.

Доступна с 4.2

- `p_callable: GDExtensionConstTypePtr` — A pointer to a Callable.

- `p_token: void*` — A pointer to an address that uniquely identifies the GDExtension.

Результат `void*` — The userdata pointer given when creating this custom Callable.

## `classdb_construct_object`

Constructs an Object of the requested class. The passed class must be a built-in godot class, or an already-registered extension class. In both cases, object_set_instance() should be called to fully initialize the object.

Доступна с 4.1

- `p_classname: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

Результат `GDExtensionObjectPtr` — A pointer to the newly created Object.

Устарела · 4.4 · classdb_construct_object3

## `classdb_construct_object2`

Constructs an Object of the requested class. The passed class must be a built-in godot class, or an already-registered extension class. In both cases, object_set_instance() should be called to fully initialize the object.  "NOTIFICATION_POSTINITIALIZE" must be sent after construction.

Доступна с 4.4

- `p_classname: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

Результат `GDExtensionObjectPtr` — A pointer to the newly created Object.

Устарела · 4.7 · classdb_construct_object3

## `classdb_construct_object3`

Constructs an Object of the requested class. The passed class must be a built-in godot class, or an already-registered extension class. In both cases, object_set_instance() should be called to fully initialize the object. If the type is a subtype of RefCounted, it already has a refcount of 1. The caller must take ownership the refcount and is responsible for decrementing it again when the object is no longer needed.  "NOTIFICATION_POSTINITIALIZE" must be sent after construction.

Доступна с 4.7

- `p_classname: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

Результат `GDExtensionObjectPtr` — A pointer to the newly created Object.

## `classdb_get_method_bind`

Gets a pointer to the MethodBind in ClassDB for the given class, method and hash.

Доступна с 4.1

- `p_classname: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_methodname: GDExtensionConstStringNamePtr` — A pointer to a StringName with the method name.

- `p_hash: GDExtensionInt` — A hash representing the function signature.

Результат `GDExtensionMethodBindPtr` — A pointer to the MethodBind from ClassDB.

## `classdb_get_class_tag`

Gets a pointer uniquely identifying the given built-in class in the ClassDB.

Доступна с 4.1

- `p_classname: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

Результат `void*` — A pointer uniquely identifying the built-in class in the ClassDB.

Устарела · 4.7 · No longer needed. Use the `is_class` method on `Object` instead.

## `classdb_register_extension_class`

Registers an extension class in the ClassDB. Provided struct can be safely freed once the function returns.

Доступна с 4.1

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_parent_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the parent class name.

- `p_extension_funcs: const GDExtensionClassCreationInfo*` — A pointer to a GDExtensionClassCreationInfo struct.

Устарела · 4.2 · classdb_register_extension_class6

## `classdb_register_extension_class2`

Registers an extension class in the ClassDB. Provided struct can be safely freed once the function returns.

Доступна с 4.2

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_parent_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the parent class name.

- `p_extension_funcs: const GDExtensionClassCreationInfo2*` — A pointer to a GDExtensionClassCreationInfo2 struct.

Устарела · 4.3 · classdb_register_extension_class6

## `classdb_register_extension_class3`

Registers an extension class in the ClassDB. Provided struct can be safely freed once the function returns.

Доступна с 4.3

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_parent_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the parent class name.

- `p_extension_funcs: const GDExtensionClassCreationInfo3*` — A pointer to a GDExtensionClassCreationInfo3 struct.

Устарела · 4.4 · classdb_register_extension_class6

## `classdb_register_extension_class4`

Registers an extension class in the ClassDB. Provided struct can be safely freed once the function returns.

Доступна с 4.4

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_parent_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the parent class name.

- `p_extension_funcs: const GDExtensionClassCreationInfo4*` — A pointer to a GDExtensionClassCreationInfo4 struct.

Устарела · 4.5 · classdb_register_extension_class6

## `classdb_register_extension_class5`

Registers an extension class in the ClassDB. Provided struct can be safely freed once the function returns.

Доступна с 4.5

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_parent_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the parent class name.

- `p_extension_funcs: const GDExtensionClassCreationInfo5*` — A pointer to a GDExtensionClassCreationInfo5 struct.

Устарела · 4.7 · classdb_register_extension_class6

## `classdb_register_extension_class6`

Registers an extension class in the ClassDB. Provided struct can be safely freed once the function returns.

Доступна с 4.7

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_parent_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the parent class name.

- `p_extension_funcs: const GDExtensionClassCreationInfo6*` — A pointer to a GDExtensionClassCreationInfo6 struct.

## `classdb_register_extension_class_method`

Registers a method on an extension class in the ClassDB. Provided struct can be safely freed once the function returns.

Доступна с 4.1

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_method_info: const GDExtensionClassMethodInfo*` — A pointer to a GDExtensionClassMethodInfo struct.

## `classdb_register_extension_class_virtual_method`

Registers a virtual method on an extension class in ClassDB, that can be implemented by scripts or other extensions. Provided struct can be safely freed once the function returns.

Доступна с 4.3

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_method_info: const GDExtensionClassVirtualMethodInfo*` — A pointer to a GDExtensionClassMethodInfo struct.

## `classdb_register_extension_class_integer_constant`

Registers an integer constant on an extension class in the ClassDB. Note about registering bitfield values (if p_is_bitfield is true): even though p_constant_value is signed, language bindings are advised to treat bitfields as uint64_t, since this is generally clearer and can prevent mistakes like using -1 for setting all bits. Language APIs should thus provide an abstraction that registers bitfields (uint64_t) separately from regular constants (int64_t).

Доступна с 4.1

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_enum_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the enum name.

- `p_constant_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the constant name.

- `p_constant_value: GDExtensionInt` — The constant value.

- `p_is_bitfield: GDExtensionBool` — Whether or not this constant is part of a bitfield.

## `classdb_register_extension_class_property`

Registers a property on an extension class in the ClassDB. Provided struct can be safely freed once the function returns.

Доступна с 4.1

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_info: const GDExtensionPropertyInfo*` — A pointer to a GDExtensionPropertyInfo struct.

- `p_setter: GDExtensionConstStringNamePtr` — A pointer to a StringName with the name of the setter method.

- `p_getter: GDExtensionConstStringNamePtr` — A pointer to a StringName with the name of the getter method.

## `classdb_register_extension_class_property_indexed`

Registers an indexed property on an extension class in the ClassDB. Provided struct can be safely freed once the function returns.

Доступна с 4.2

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_info: const GDExtensionPropertyInfo*` — A pointer to a GDExtensionPropertyInfo struct.

- `p_setter: GDExtensionConstStringNamePtr` — A pointer to a StringName with the name of the setter method.

- `p_getter: GDExtensionConstStringNamePtr` — A pointer to a StringName with the name of the getter method.

- `p_index: GDExtensionInt` — The index to pass as the first argument to the getter and setter methods.

## `classdb_register_extension_class_property_group`

Registers a property group on an extension class in the ClassDB.

Доступна с 4.1

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_group_name: GDExtensionConstStringPtr` — A pointer to a String with the group name.

- `p_prefix: GDExtensionConstStringPtr` — A pointer to a String with the prefix used by properties in this group.

## `classdb_register_extension_class_property_subgroup`

Registers a property subgroup on an extension class in the ClassDB.

Доступна с 4.1

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_subgroup_name: GDExtensionConstStringPtr` — A pointer to a String with the subgroup name.

- `p_prefix: GDExtensionConstStringPtr` — A pointer to a String with the prefix used by properties in this subgroup.

## `classdb_register_extension_class_signal`

Registers a signal on an extension class in the ClassDB. Provided structs can be safely freed once the function returns.

Доступна с 4.1

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

- `p_signal_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the signal name.

- `p_argument_info: const GDExtensionPropertyInfo*` — A pointer to a GDExtensionPropertyInfo struct.

- `p_argument_count: GDExtensionInt` — The number of arguments the signal receives.

## `classdb_unregister_extension_class`

Unregisters an extension class in the ClassDB. Unregistering a parent class before a class that inherits it will result in failure. Inheritors must be unregistered first.

Доступна с 4.1

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the class name.

## `get_library_path`

Gets the path to the current GDExtension library.

Доступна с 4.1

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `r_path: GDExtensionUninitializedStringPtr` — A pointer to a String which will receive the path.

## `editor_add_plugin`

Adds an editor plugin. It's safe to call during initialization.

Доступна с 4.1

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the name of a class (descending from EditorPlugin) which is already registered with ClassDB.

## `editor_remove_plugin`

Removes an editor plugin.

Доступна с 4.1

- `p_class_name: GDExtensionConstStringNamePtr` — A pointer to a StringName with the name of a class that was previously added as an editor plugin.

## `editor_help_load_xml_from_utf8_chars`

Loads new XML-formatted documentation data in the editor. The provided pointer can be immediately freed once the function returns.

Доступна с 4.3

- `p_data: const char*` — A pointer to a UTF-8 encoded C string (null terminated).

## `editor_help_load_xml_from_utf8_chars_and_len`

Loads new XML-formatted documentation data in the editor. The provided pointer can be immediately freed once the function returns.

Доступна с 4.3

- `p_data: const char*` — A pointer to a UTF-8 encoded C string.

- `p_size: GDExtensionInt` — The number of bytes (not code units).

## `editor_register_get_classes_used_callback`

Registers a callback that Godot can call to get the list of all classes (from ClassDB) that may be used by the calling GDExtension. This is used by the editor to generate a build profile (in "Tools" > "Engine Compilation Configuration Editor..." > "Detect from project"), in order to recompile Godot with only the classes used. In the provided callback, the GDExtension should provide the list of classes that _may_ be used statically, thus the time of invocation shouldn't matter. If a GDExtension doesn't register a callback, Godot will assume that it could be using any classes.

Доступна с 4.5

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_callback: GDExtensionEditorGetClassesUsedCallback` — The callback to retrieve the list of classes used.

## `register_main_loop_callbacks`

Registers callbacks to be called at different phases of the main loop.

Доступна с 4.5

- `p_library: GDExtensionClassLibraryPtr` — A pointer the library received by the GDExtension's entry point function.

- `p_callbacks: const GDExtensionMainLoopCallbacks*` — A pointer to the structure that contains the callbacks.
