# Записи 283001–284000

[По модулям](README.md) · [Предыдущий том](symbols-0283.md) · [Следующий том](symbols-0285.md)

<a id="sym-283001"></a>

## iree_vm_context_resolve_function

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 135 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_context_resolve_function(const iree_vm_context_t * context,iree_string_view_t full_name,iree_vm_function_t * out_function)
```

Комментарий исходника

```
Sets |out_function| to an exported function with the fully-qualified name
of |full_name| or returns IREE_STATUS_NOT_FOUND. The function reference is
valid for the lifetime of |context|.
```

<a id="sym-283002"></a>

## iree_vm_context_notify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 140 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_context_notify(iree_vm_context_t * context,iree_vm_signal_t signal)
```

Комментарий исходника

```
Notifies all modules in the context of a system signal.
```

<a id="sym-283003"></a>

## IREE_VM_DECLARE_CC_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 147 · prototype

```
IREE_VM_DECLARE_CC_TYPE_ADAPTERS(iree_vm_context,iree_vm_context_t)
```

[Одноимённые определения макроса](macros.md#macro-702)

<a id="sym-283004"></a>

## iree_vm_dynamic_module_load_from_file

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/dynamic/module.h, строка 28 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_dynamic_module_load_from_file(iree_vm_instance_t * instance,iree_string_view_t path,iree_string_view_t export_name,iree_host_size_t param_count,const iree_string_pair_t * params,iree_allocator_t allocator,iree_vm_module_t ** out_module)
```

Комментарий исходника

```
Creates a VM module from a dynamically loaded shared library at |path|.
The exported symbol with |export_name| matching the signature of
iree_vm_dynamic_module_create_fn_t will be used to create the module.

Optionally key-value parameters may be provided to the module on
initialization. They strings referenced need only exist during creation and
modules will clone any they need to retain.

|allocator| will be passed to the module to serve its allocations and must
remain valid for the module lifetime.
```

<a id="sym-283005"></a>

## iree_vm_instance_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/instance.h, строка 44 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_instance_create(iree_host_size_t type_capacity,iree_allocator_t allocator,iree_vm_instance_t ** out_instance)
```

Комментарий исходника

```
Creates a new instance. This should be shared with all contexts in an
application to ensure that resources are tracked properly and threads are
managed correctly.

|type_capacity| specifies the maximum number of types that can be
simultaneously registered with the instance. Callers can use
IREE_VM_TYPE_CAPACITY_DEFAULT if they have a reasonable number of types.

|out_instance| must be released by the caller.
```

<a id="sym-283006"></a>

## iree_vm_instance_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/instance.h, строка 49 · prototype

```
IREE_API_EXPORT void iree_vm_instance_retain(iree_vm_instance_t * instance)
```

Комментарий исходника

```
Retains the given |instance| for the caller.
```

<a id="sym-283007"></a>

## iree_vm_instance_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/instance.h, строка 52 · prototype

```
IREE_API_EXPORT void iree_vm_instance_release(iree_vm_instance_t * instance)
```

Комментарий исходника

```
Releases the given |instance| from the caller.
```

<a id="sym-283008"></a>

## iree_vm_instance_allocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/instance.h, строка 56 · prototype

```
IREE_API_EXPORT iree_allocator_t iree_vm_instance_allocator(iree_vm_instance_t * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-283009"></a>

## iree_vm_instance_register_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/instance.h, строка 78 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_instance_register_type(iree_vm_instance_t * instance,const iree_vm_ref_type_descriptor_t * descriptor,iree_vm_ref_type_t * out_registration)
```

Реализация для этой записи пока не установлена.

<a id="sym-283010"></a>

## iree_vm_instance_unregister_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/instance.h, строка 84 · prototype

```
IREE_API_EXPORT void iree_vm_instance_unregister_type(iree_vm_instance_t * instance,const iree_vm_ref_type_descriptor_t * descriptor)
```

Комментарий исходника

```
Unregisters a user-defined type with the IREE C ref system.
No iree_vm_ref_t instances must be live in the program referencing the type.
```

<a id="sym-283011"></a>

## iree_vm_instance_lookup_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/instance.h, строка 90 · prototype

```
IREE_API_EXPORT iree_vm_ref_type_t iree_vm_instance_lookup_type(iree_vm_instance_t * instance,iree_string_view_t full_name)
```

Комментарий исходника

```
Returns the registered type descriptor for the given type, if found.
Returns 0 if the type is not found or if it is a placeholder type.
```

<a id="sym-283012"></a>

## iree_vm_instance_register_type_placeholder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/instance.h, строка 105 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_instance_register_type_placeholder(iree_vm_instance_t * instance,iree_string_view_t type_name)
```

Комментарий исходника

```
Registers a placeholder type with the given name.
Placeholder types can be looked up for name-based operations but MUST NOT
be used for actual ref operations (retain/release/destroy). They are useful
for tooling that needs type name resolution without requiring full runtime
type registration (e.g., bytecode disassembly, VMFB-to-C conversion).

If a real type with the same name is later registered via
iree_vm_instance_register_type it will replace the placeholder while
maintaining the same iree_vm_ref_type_t value.

The |type_name| string is not copied and must remain valid until the
type is unregistered or replaced with a non-placeholder value.
```

<a id="sym-283013"></a>

## iree_vm_instance_lookup_type_placeholder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/instance.h, строка 112 · prototype

```
IREE_API_EXPORT iree_vm_ref_type_t iree_vm_instance_lookup_type_placeholder(iree_vm_instance_t * instance,iree_string_view_t full_name)
```

Комментарий исходника

```
Looks up a type including placeholders. Returns the type regardless of
whether it's a real type or placeholder. Callers MUST NOT use placeholder
types for ref operations (retain/release/destroy) - only for name lookup
via iree_vm_ref_type_name().
```

<a id="sym-283014"></a>

## iree_vm_resolve_builtin_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/instance.h, строка 118 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_resolve_builtin_types(iree_vm_instance_t * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-283015"></a>

## IREE_VM_DECLARE_CC_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/instance.h, строка 124 · prototype

```
IREE_VM_DECLARE_CC_TYPE_ADAPTERS(iree_vm_instance,iree_vm_instance_t)
```

[Одноимённые определения макроса](macros.md#macro-702)

<a id="sym-283016"></a>

## iree_vm_invoke

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 45 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_invoke(iree_vm_context_t * context,iree_vm_function_t function,iree_vm_invocation_flags_t flags,const iree_vm_invocation_policy_t * policy,const iree_vm_list_t * inputs,iree_vm_list_t * outputs,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Synchronously invokes a function in the VM.
The function will be run to completion and may block on external resources.
If more control is required or callers want to have multiple invocations
in-flight then iree_vm_invocation_t should be used.

|policy| is used to schedule the invocation relative to other pending or
in-flight invocations. It may be omitted to leave the behavior up to the
implementation.

|inputs| is used to pass values and objects into the target function and must
match the signature defined by the compiled function. List ownership remains
with the caller.

|outputs| is populated after the function completes execution with the
output values and objects of the function. List ownership remains with the
caller.
```

<a id="sym-283017"></a>

## iree_vm_begin_invoke

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 117 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_begin_invoke(iree_vm_invoke_state_t * state,iree_vm_context_t * context,iree_vm_function_t function,iree_vm_invocation_flags_t flags,const iree_vm_invocation_policy_t * policy,const iree_vm_list_t * inputs,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Begins an invocation of |function| in |context| with the given |inputs|.

|state| is caller-provided uninitialized storage for the stack and other
invocation resources and must always be passed to iree_vm_end_invoke to
clean up resources from the sequence.

|policy| is used to schedule the invocation relative to other pending or
in-flight invocations. It may be omitted to leave the behavior up to the
implementation.

|inputs| is used to pass values and objects into the target function and must
match the signature defined by the target |function|. List contents are
captured and the caller can reuse it immediately upon return.

Returns OK if the invocation began regardless of the invocation result.
When OK iree_vm_end_invoke is used to retrieve the invocation result.
If IREE_STATUS_DEFERRED is returned one of iree_vm_resume_invoke or
iree_vm_wait_invoke (or other wait frame handling) must be performed by the
caller.
```

<a id="sym-283018"></a>

## iree_vm_resume_invoke

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 133 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_resume_invoke(iree_vm_invoke_state_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-283019"></a>

## iree_vm_wait_invoke

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 149 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_wait_invoke(iree_vm_invoke_state_t * state,iree_vm_wait_frame_t * wait_frame,iree_time_t deadline_ns)
```

Реализация для этой записи пока не установлена.

<a id="sym-283020"></a>

## iree_vm_end_invoke

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 161 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_end_invoke(iree_vm_invoke_state_t * state,iree_vm_list_t * outputs,iree_status_t * out_status)
```

Комментарий исходника

```
Ends the invocation sequence and appends the returned values to |outputs|.
Invocation resources in |state| will be released and upon return the storage
can be reused for another invocation. Note that the context the invocation is
operating in may be released and all pointers to stack resources will be
invalid if they had not been previously retained by the caller.

Returns OK if the invocation has ended and |state| has been cleaned up.
The status of the invocation will be stored in |out_status| and ownership of
the status handle is transferred to the caller.
```

<a id="sym-283021"></a>

## iree_vm_abort_invoke

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 179 · prototype

```
IREE_API_EXPORT void iree_vm_abort_invoke(iree_vm_invoke_state_t * state)
```

Комментарий исходника

```
Aborts an invocation sequence prior to it having successfully ended.
Invocation resources in |state| will be released and upon return the storage
can be reused for another invocation. Note that the context the invocation is
operating in may be released and all pointers to stack resources will be
invalid if they had not been previously retained by the caller.

This is not to be used for signaling; user-level cancellation of invocations
must happen via user-level mechanisms (such as HAL semaphores). The function
invocation will not be notified of the abort and instead will just wink out
of existence and comes with whatever implications that has for the program.

Only use this if the invocation sequence failed and calling
iree_vm_end_invoke would be invalid. If all iree_vm_*_invoke calls have
succeeded then iree_vm_end_invoke must be used instead.
```

<a id="sym-283022"></a>

## iree_vm_async_invoke

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 285 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_async_invoke(iree_loop_t loop,iree_vm_async_invoke_state_t * state,iree_vm_context_t * context,iree_vm_function_t function,iree_vm_invocation_flags_t flags,const iree_vm_invocation_policy_t * policy,iree_vm_list_t * inputs,iree_vm_list_t * outputs,iree_allocator_t host_allocator,iree_vm_async_invoke_callback_fn_t callback,void * user_data)
```

Комментарий исходника

```
Asynchronously invokes |function| in |context| on the given |loop|.
The call will return immediately with the invocation pending on the loop.
Note that the |callback| may be issued before this function returns (such as
when using an inline loop or one running on another thread).

|state| is opaque storage that must remain live until the callback is issued.
Callers should either allocate this from the heap to then free in the
callback or embed the storage within their higher-level invocation data
structures.

|inputs| will be retained until no longer needed by the invocation and should
generally not be modified until the callback is issued. |outputs| will be
retained until the callback is made and must be released by the callback.

The |callback| will receive |user_data| and is guaranteed to be called even
if the invocation fails due to an internal error. If the loop is aborted due
to a propagated scope failure the status passed to the callback will be
IREE_STATUS_ABORTED and no new work can be scheduled to the provided loop.

Multiple invocations to the same context are only allowed to overlap if the
context was created with the IREE_VM_CONTEXT_FLAG_CONCURRENT flag set.

Usage:
iree_vm_async_invoke_state_t* state = malloc(...);
iree_vm_async_invoke(
loop,                  // loop to run in
state,                 // state storage, must live until callback
...function...,        // target function
inputs, outputs, ...,  // input values and output storage (if needed)
callback, state);      // user callback and user_data
...
iree_status_t callback(
void* user_data,            // as passed to iree_vm_async_invoke
iree_loop_t loop,           // if needing to schedule continuations
iree_status_t status,       // result of invocation
iree_vm_list_t* outputs) {  // retained output storage w/ result values
if (iree_status_is_ok(status)) {
// completed successfully! process outputs:
do_something_with_outputs(outputs);
}
iree_vm_list_release(outputs);  // must be released!
free(user_data);                // in this example the state storage
return iree_ok_status();        // result propagated to loop scope
}
```

<a id="sym-283023"></a>

## iree_vm_invocation_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 298 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_invocation_create(iree_vm_context_t * context,iree_vm_function_t function,iree_vm_invocation_flags_t flags,const iree_vm_invocation_policy_t * policy,const iree_vm_list_t * inputs,iree_allocator_t allocator,iree_vm_invocation_t ** out_invocation)
```

Комментарий исходника

```
TODO(benvanik): document and implement.
```

<a id="sym-283024"></a>

## iree_vm_invocation_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 306 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_invocation_retain(iree_vm_invocation_t * invocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-283025"></a>

## iree_vm_invocation_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 310 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_invocation_release(iree_vm_invocation_t * invocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-283026"></a>

## iree_vm_invocation_query_status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 320 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_invocation_query_status(iree_vm_invocation_t * invocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-283027"></a>

## iree_vm_invocation_outputs

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 328 · prototype

```
IREE_API_EXPORT const iree_vm_list_t * iree_vm_invocation_outputs(iree_vm_invocation_t * invocation)
```

Комментарий исходника

```
Returns a reference to the outputs of the invocation.
The returned structure is valid for the lifetime of the invocation and
callers must retain any refs they want to outlive the invocation once
released.

Returns NULL if the invocation has not yet completed or if it failed.
```

<a id="sym-283028"></a>

## iree_vm_invocation_await

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 335 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_invocation_await(iree_vm_invocation_t * invocation,iree_time_t deadline)
```

Комментарий исходника

```
Blocks the caller until the invocation completes (successfully or otherwise).

Returns IREE_STATUS_DEADLINE_EXCEEDED if |deadline| elapses before the
invocation completes and otherwise returns iree_vm_invocation_query_status.
```

<a id="sym-283029"></a>

## iree_vm_invocation_cancel

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 341 · prototype

```
IREE_API_EXPORT void iree_vm_invocation_cancel(iree_vm_invocation_t * invocation)
```

Комментарий исходника

```
Attempts to cancel the invocation if it is in-flight.
Cancellation is not guaranteed to work and should be considered a hint.
A no-op if the invocation has already completed.
```

<a id="sym-283030"></a>

## IREE_VM_DECLARE_CC_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/invocation.h, строка 348 · prototype

```
IREE_VM_DECLARE_CC_TYPE_ADAPTERS(iree_vm_invocation,iree_vm_invocation_t)
```

[Одноимённые определения макроса](macros.md#macro-702)

<a id="sym-283031"></a>

## iree_vm_list_storage_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 40 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_vm_list_storage_size(const iree_vm_type_def_t * element_type,iree_host_size_t capacity)
```

Комментарий исходника

```
Returns the size in bytes required to store a list with the given element
type and capacity. This storage size can be used to stack allocate or reserve
memory that is then used by iree_vm_list_initialize to avoid dynamic
allocations.
```

<a id="sym-283032"></a>

## iree_vm_list_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 51 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_initialize(iree_byte_span_t storage,const iree_vm_type_def_t * element_type,iree_host_size_t capacity,iree_vm_list_t ** out_list)
```

Комментарий исходника

```
Initializes a statically-allocated list in the |storage| memory.
The storage capacity must be large enough to hold the list internals and
its contents which may vary across compilers/platforms/etc; use
iree_vm_list_storage_size to query the required capacity.

Statically-allocated lists have their lifetime controlled by the caller and
must be deinitialized with iree_vm_list_deinitialize only when there are no
more users of the list.
```

<a id="sym-283033"></a>

## iree_vm_list_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 57 · prototype

```
IREE_API_EXPORT void iree_vm_list_deinitialize(iree_vm_list_t * list)
```

Комментарий исходника

```
Deinitializes a statically-allocated |list| previously initialized with
iree_vm_list_initialize. Aborts if there are still references remaining.
```

<a id="sym-283034"></a>

## iree_vm_list_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 67 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_create(const iree_vm_type_def_t element_type,iree_host_size_t initial_capacity,iree_allocator_t allocator,iree_vm_list_t ** out_list)
```

Комментарий исходника

```
Creates a growable list containing the given |element_type|, which may either
be a primitive iree_vm_value_type_t value (like i32) or a ref type. When
storing ref types the list may either store a specific iree_vm_ref_type_t
and ensure that all elements set match the type or IREE_VM_REF_TYPE_ANY to
indicate that any ref type is allowed.

|element_type| can be set to iree_vm_make_undefined_type_def to indicate that
the list stores variants (each element can differ in type).
```

<a id="sym-283035"></a>

## iree_vm_list_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 74 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_clone(iree_vm_list_t * source,iree_allocator_t host_allocator,iree_vm_list_t ** out_target)
```

Реализация для этой записи пока не установлена.

<a id="sym-283036"></a>

## iree_vm_list_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 78 · prototype

```
IREE_API_EXPORT void iree_vm_list_retain(iree_vm_list_t * list)
```

Комментарий исходника

```
Retains the given |list| for the caller.
```

<a id="sym-283037"></a>

## iree_vm_list_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 81 · prototype

```
IREE_API_EXPORT void iree_vm_list_release(iree_vm_list_t * list)
```

Комментарий исходника

```
Releases the given |list| from the caller.
```

<a id="sym-283038"></a>

## iree_vm_list_element_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 85 · prototype

```
IREE_API_EXPORT iree_vm_type_def_t iree_vm_list_element_type(const iree_vm_list_t * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-283039"></a>

## iree_vm_list_capacity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 89 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_vm_list_capacity(const iree_vm_list_t * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-283040"></a>

## iree_vm_list_reserve

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 94 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_reserve(iree_vm_list_t * list,iree_host_size_t minimum_capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-283041"></a>

## iree_vm_list_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 97 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_vm_list_size(const iree_vm_list_t * list)
```

Комментарий исходника

```
Returns the current size of the list in elements.
```

<a id="sym-283042"></a>

## iree_vm_list_resize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 103 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_resize(iree_vm_list_t * list,iree_host_size_t new_size)
```

Комментарий исходника

```
Resizes the list to contain new_size elements. This will either truncate
the list if the existing size is greater than new_size or extend the list
with the default list value of 0 if storing primitives, null if refs, or
empty if variants.
```

<a id="sym-283043"></a>

## iree_vm_list_clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 107 · prototype

```
IREE_API_EXPORT void iree_vm_list_clear(iree_vm_list_t * list)
```

Комментарий исходника

```
Clears the list contents. Equivalent to resizing to 0.
```

<a id="sym-283044"></a>

## iree_vm_list_swap_storage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 118 · prototype

```
IREE_API_EXPORT void iree_vm_list_swap_storage(iree_vm_list_t * list_a,iree_vm_list_t * list_b)
```

Комментарий исходника

```
Swaps the storage of |list_a| and |list_b|. The list references remain the
same but the count, capacity, and underlying storage will be swapped. This
can be used to treat lists as persistent stable references to dynamically
mutated storage such as when emulating structs or dicts.

WARNING: if a list is initialized in-place with iree_vm_list_initialize this
will still perform the storage swap but may lead to unexpected issues if the
lifetime of the storage is shorter than the lifetime of the newly-swapped
list.
```

<a id="sym-283045"></a>

## iree_vm_list_copy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 129 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_copy(iree_vm_list_t * src_list,iree_host_size_t src_i,iree_vm_list_t * dst_list,iree_host_size_t dst_i,iree_host_size_t count)
```

Комментарий исходника

```
Copies |count| elements from |src_list| starting at |src_i| to |dst_list|
starting at |dst_i|. The ranges specified must be valid in both lists.

Supported list types:
any type -> variant list
variant list -> compatible element types only
same value type -> same value type
same ref type -> same ref type
```

<a id="sym-283046"></a>

## iree_vm_list_get_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 138 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_get_value(const iree_vm_list_t * list,iree_host_size_t i,iree_vm_value_t * out_value)
```

Комментарий исходника

```
Returns the value of the element at the given index.
Note that the value type may vary from element to element in variant lists
and callers should check the |out_value| type.
```

<a id="sym-283047"></a>

## iree_vm_list_get_value_as

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 144 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_get_value_as(const iree_vm_list_t * list,iree_host_size_t i,iree_vm_value_type_t value_type,iree_vm_value_t * out_value)
```

Комментарий исходника

```
Returns the value of the element at the given index. If the specified
|value_type| differs from the list storage type the value will be converted
using the value type semantics (such as sign/zero extend, etc).
```

<a id="sym-283048"></a>

## iree_vm_list_set_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 151 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_set_value(iree_vm_list_t * list,iree_host_size_t i,const iree_vm_value_t * value)
```

Комментарий исходника

```
Sets the value of the element at the given index. If the specified |value|
type differs from the list storage type the value will be converted using the
value type semantics (such as sign/zero extend, etc).
```

<a id="sym-283049"></a>

## iree_vm_list_push_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 159 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_push_value(iree_vm_list_t * list,const iree_vm_value_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-283050"></a>

## iree_vm_list_get_ref_deref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 163 · prototype

```
IREE_API_EXPORT void * iree_vm_list_get_ref_deref(const iree_vm_list_t * list,iree_host_size_t i,iree_vm_ref_type_t type)
```

Комментарий исходника

```
Returns a dereferenced pointer to the given type if the element at the
given index |i| matches the |type|. Returns NULL on error.
```

<a id="sym-283051"></a>

## iree_vm_list_get_ref_assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 170 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_get_ref_assign(const iree_vm_list_t * list,iree_host_size_t i,iree_vm_ref_t * out_value)
```

Комментарий исходника

```
Returns the ref value of the element at the given index.
The ref will not be retained and must be retained by the caller to extend
its lifetime.
```

<a id="sym-283052"></a>

## iree_vm_list_get_ref_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 175 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_get_ref_retain(const iree_vm_list_t * list,iree_host_size_t i,iree_vm_ref_t * out_value)
```

Комментарий исходника

```
Returns the ref value of the element at the given index.
The ref will be retained and must be released by the caller.
```

<a id="sym-283053"></a>

## iree_vm_list_get_ref_retain_or_move

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 183 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_get_ref_retain_or_move(iree_vm_list_t * list,iree_host_size_t i,bool is_move,iree_vm_ref_t * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-283054"></a>

## iree_vm_list_get_ref_move

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 188 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_get_ref_move(iree_vm_list_t * list,iree_host_size_t i,iree_vm_ref_t * out_value)
```

Комментарий исходника

```
Returns the ref value of the element at the given index.
The ref will be moved out of the list and the list element will be cleared.
```

<a id="sym-283055"></a>

## iree_vm_list_set_ref_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 193 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_set_ref_retain(iree_vm_list_t * list,iree_host_size_t i,const iree_vm_ref_t * value)
```

Комментарий исходника

```
Sets the ref value of the element at the given index, retaining a reference
in the list until the element is cleared or the list is disposed.
```

<a id="sym-283056"></a>

## iree_vm_list_push_ref_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 199 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_push_ref_retain(iree_vm_list_t * list,const iree_vm_ref_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-283057"></a>

## iree_vm_list_set_ref_move

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 203 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_set_ref_move(iree_vm_list_t * list,iree_host_size_t i,iree_vm_ref_t * value)
```

Комментарий исходника

```
Sets the ref value of the element at the given index, moving ownership of the
|value| reference to the list.
```

<a id="sym-283058"></a>

## iree_vm_list_push_ref_move

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 209 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_push_ref_move(iree_vm_list_t * list,iree_vm_ref_t * value)
```

Комментарий исходника

```
Pushes the ref value of the element to the end of the list, moving ownership
of the |value| reference to the list.
```

<a id="sym-283059"></a>

## iree_vm_list_pop_front_ref_move

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 214 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_pop_front_ref_move(iree_vm_list_t * list,iree_vm_ref_t * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-283060"></a>

## iree_vm_list_get_variant_assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 220 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_get_variant_assign(const iree_vm_list_t * list,iree_host_size_t i,iree_vm_variant_t * out_variant)
```

Реализация для этой записи пока не установлена.

<a id="sym-283061"></a>

## iree_vm_list_get_variant_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 226 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_get_variant_retain(const iree_vm_list_t * list,iree_host_size_t i,iree_vm_variant_t * out_variant)
```

Реализация для этой записи пока не установлена.

<a id="sym-283062"></a>

## iree_vm_list_get_variant_move

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 232 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_get_variant_move(const iree_vm_list_t * list,iree_host_size_t i,iree_vm_variant_t * out_variant)
```

Реализация для этой записи пока не установлена.

<a id="sym-283063"></a>

## iree_vm_list_set_variant_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 239 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_set_variant_retain(iree_vm_list_t * list,iree_host_size_t i,const iree_vm_variant_t * variant)
```

Комментарий исходника

```
Sets the value of the element at the given index. If the specified |value|
type differs from the list storage type the value will be converted using the
value type semantics (such as sign/zero extend, etc). If the variant is a ref
then it will be retained.
```

<a id="sym-283064"></a>

## iree_vm_list_set_variant_move

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 246 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_set_variant_move(iree_vm_list_t * list,iree_host_size_t i,iree_vm_variant_t * variant)
```

Комментарий исходника

```
Sets the value of the element at the given index. If the specified |value|
type differs from the list storage type the value will be converted using the
value type semantics (such as sign/zero extend, etc). If the variant is a ref
then it will be moved.
```

<a id="sym-283065"></a>

## iree_vm_list_push_variant_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 253 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_push_variant_retain(iree_vm_list_t * list,const iree_vm_variant_t * variant)
```

Комментарий исходника

```
Pushes the value of the element to the end of the list. If the specified
|variant| type differs from the list storage type the value will be converted
using the value type semantics (such as sign/zero extend, etc). If the
variant is a ref then it will be retained.
```

<a id="sym-283066"></a>

## iree_vm_list_push_variant_move

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 260 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_push_variant_move(iree_vm_list_t * list,iree_vm_variant_t * variant)
```

Комментарий исходника

```
Pushes the value of the element to the end of the list. If the specified
|variant| type differs from the list storage type the value will be converted
using the value type semantics (such as sign/zero extend, etc). If the
variant is a ref then it will be moved.
```

<a id="sym-283067"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/list.h, строка 267 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_vm_list,iree_vm_list_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-283068"></a>

## iree_vm_function_is_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 67 · function

```
bool iree_vm_function_is_null(iree_vm_function_t function)
```

Результат определяет оператор == для левого операнда function.module и правого операнда NULL.

AST · строки 67–69

```
68 Возвращает function.module == NULL
```

<a id="sym-283069"></a>

## iree_alignof

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 167 · prototype

```
static_assert (==2,"expecting byte alignment (to avoid padding)") iree_alignof(iree_vm_register_list_t)
```

[Одноимённые определения макроса](macros.md#macro-2306)

<a id="sym-283070"></a>

## offsetof

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 169 · prototype

```
static_assert (==2,"expect no padding in the struct") offsetof(iree_vm_register_list_t,registers)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-283071"></a>

## iree_vm_function_call_get_cconv_fragments

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 261 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_function_call_get_cconv_fragments(const iree_vm_function_signature_t * signature,iree_string_view_t * out_arguments,iree_string_view_t * out_results)
```

Комментарий исходника

```
Returns the arguments and results fragments from the function signature.
Either may be empty if they have no values.

Example:
``          -> arguments = ``, results = ``
`0`         -> arguments = ``, results = ``
`0v`        -> arguments = ``, results = ``
`0ri`       -> arguments = `ri`, results = ``
`0_ir`      -> arguments = ``, results = `ir`
`0v_ir`     -> arguments = ``, results = `ir`
`0iCiD_rr`  -> arguments = `iCiD`, results = `rr`
```

<a id="sym-283072"></a>

## iree_vm_function_call_is_variadic_cconv

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 266 · prototype

```
IREE_API_EXPORT bool iree_vm_function_call_is_variadic_cconv(iree_string_view_t cconv)
```

Комментарий исходника

```
Returns true if the given cconv contains one or more variadic types.
```

<a id="sym-283073"></a>

## iree_vm_function_call_count_arguments_and_results

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 271 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_function_call_count_arguments_and_results(const iree_vm_function_signature_t * signature,iree_host_size_t * out_argument_count,iree_host_size_t * out_result_count)
```

Комментарий исходника

```
Counts the total number of arguments and results of a function.
Fails if the function is variadic.
```

<a id="sym-283074"></a>

## iree_vm_function_call_compute_cconv_fragment_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 283 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_function_call_compute_cconv_fragment_size(iree_string_view_t cconv_fragment,const iree_vm_register_list_t * segment_size_list,iree_host_size_t * out_required_size)
```

Комментарий исходника

```
Returns the required size, in bytes, to store the data in the given cconv
fragment (like `iICriDr`).

The provided |segment_size_list| is used for variadic arguments/results. Each
entry represents one of the top level arguments with spans being flattened.

The returned size may be padded with C alignment rules to have trailing
unused bytes. For example, the size to store `Ii` would be 8+4+(4)=16B.
```

<a id="sym-283075"></a>

## iree_vm_source_location_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 315 · prototype

```
iree_vm_source_location_t::iree_status_t(IREE_API_PTR * format)
```

Реализация для этой записи пока не установлена.

<a id="sym-283076"></a>

## iree_vm_source_location_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 323 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_source_location_format(iree_vm_source_location_t * source_location,iree_vm_source_location_format_flags_t flags,iree_string_builder_t * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-283077"></a>

## iree_vm_module_t::iree_string_view_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 377 · prototype

```
iree_vm_module_t::iree_string_view_t(IREE_API_PTR * name)
```

Комментарий исходника

```
Returns the name of the module (used during resolution).
```

<a id="sym-283078"></a>

## iree_vm_module_t::iree_vm_module_signature_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 380 · prototype

```
iree_vm_module_t::iree_vm_module_signature_t(IREE_API_PTR * signature)
```

Комментарий исходника

```
Returns the reflected signature of the module.
```

<a id="sym-283079"></a>

## iree_vm_module_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 383 · prototype

```
iree_vm_module_t::iree_status_t(IREE_API_PTR * enumerate_dependencies)
```

Комментарий исходника

```
Enumerates all module dependencies.
```

<a id="sym-283080"></a>

## iree_vm_module_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 391 · prototype

```
iree_vm_module_t::iree_status_t(IREE_API_PTR * get_module_attr)
```

Комментарий исходника

```
Gets a reflection attribute for the module by attribute index.
The returned key and value strings are guaranteed valid for the life
of the module. Note that not all modules have reflection attributes.
Returns IREE_STATUS_OUT_OF_RANGE if index >= the number of attributes.
```

<a id="sym-283081"></a>

## iree_vm_module_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 400 · prototype

```
iree_vm_module_t::iree_status_t(IREE_API_PTR * lookup_function)
```

Комментарий исходника

```
Looks up a function with the given name and linkage in the module.
This may perform a linear scan and results should be cached.
An optional |expected_signature| can be specified in cases where the
module may be able to provide additional validation or versioning based on
it. Implementations should not assume all lookups will include a signature.
```

<a id="sym-283082"></a>

## iree_vm_module_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 409 · prototype

```
iree_vm_module_t::iree_status_t(IREE_API_PTR * get_function)
```

Комментарий исходника

```
Gets one or more pieces of function information:
- |out_function| set to the function reference.
- |out_name| set to the function name.
- |out_signature| set to the function signature.
```

<a id="sym-283083"></a>

## iree_vm_module_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 420 · prototype

```
iree_vm_module_t::iree_status_t(IREE_API_PTR * get_function_attr)
```

Комментарий исходника

```
Gets a reflection attribute for a function by attribute index.
The returned key and value strings are guaranteed valid for the life
of the module. Note that not all modules and functions have reflection
attributes.
Returns IREE_STATUS_OUT_OF_RANGE if index >= the number of attributes for
the function.
```

<a id="sym-283084"></a>

## iree_vm_module_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 426 · prototype

```
iree_vm_module_t::iree_status_t(IREE_API_PTR * resolve_source_location)
```

Комментарий исходника

```
Resolves a |function| at |pc| from the module to a |out_source_location|,
if debug information is available.
```

<a id="sym-283085"></a>

## iree_vm_module_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 431 · prototype

```
iree_vm_module_t::iree_status_t(IREE_API_PTR * alloc_state)
```

Комментарий исходника

```
Allocates module state data.
```

<a id="sym-283086"></a>

## iree_vm_module_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 444 · prototype

```
iree_vm_module_t::iree_status_t(IREE_API_PTR * fork_state)
```

Комментарий исходника

```
Forks the module state into a new state. All global resources should be
retained by-reference. After all module state is cloned the fork signal
will be sent to all modules that have been forked. The provided |allocator|
must be used for the new child state though any referenced resources may
still use the original allocator used during alloc_state.
```

<a id="sym-283087"></a>

## iree_vm_module_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 451 · prototype

```
iree_vm_module_t::iree_status_t(IREE_API_PTR * resolve_import)
```

Комментарий исходника

```
Resolves the import with the given ordinal to |function|.
The function is guaranteed to remain valid for the lifetime of the module
state.
```

<a id="sym-283088"></a>

## iree_vm_module_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 457 · prototype

```
iree_vm_module_t::iree_status_t(IREE_API_PTR * notify)
```

Комментарий исходника

```
Notifies the module of a system signal.
```

<a id="sym-283089"></a>

## iree_vm_module_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 469 · prototype

```
iree_vm_module_t::iree_status_t(IREE_API_PTR * begin_call)
```

Комментарий исходника

```
Begins a function call with the given |call| arguments.

Returns OK if execution completes immediately. If the call completes
immediately the results will be written to |call|->results.

Returns IREE_STATUS_DEFERRED if execution yielded and the call needs to be
resumed. Depending on the program it may be unsafe to begin any other calls
without first completing prior ones.
```

<a id="sym-283090"></a>

## iree_vm_module_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 480 · prototype

```
iree_vm_module_t::iree_status_t(IREE_API_PTR * resume_call)
```

Комментарий исходника

```
Resumes execution of a previously-yielded call.

Returns OK if execution completes immediately. If the call completes
immediately the results will be written to |call|->results.

Returns IREE_STATUS_DEFERRED if execution yielded and the call needs to be
resumed. Depending on the program it may be unsafe to begin any other calls
without first completing prior ones.
```

<a id="sym-283091"></a>

## iree_vm_module_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 491 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_module_initialize(iree_vm_module_t * module,void * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-283092"></a>

## iree_vm_module_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 494 · prototype

```
IREE_API_EXPORT void iree_vm_module_retain(iree_vm_module_t * module)
```

Комментарий исходника

```
Retains the given |module| for the caller.
```

<a id="sym-283093"></a>

## iree_vm_module_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 497 · prototype

```
IREE_API_EXPORT void iree_vm_module_release(iree_vm_module_t * module)
```

Комментарий исходника

```
Releases the given |module| from the caller.
```

<a id="sym-283094"></a>

## iree_vm_module_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 501 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_vm_module_name(const iree_vm_module_t * module)
```

Реализация для этой записи пока не установлена.

<a id="sym-283095"></a>

## iree_vm_module_signature

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 505 · prototype

```
IREE_API_EXPORT iree_vm_module_signature_t iree_vm_module_signature(const iree_vm_module_t * module)
```

Реализация для этой записи пока не установлена.

<a id="sym-283096"></a>

## iree_vm_module_lookup_attr_by_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 510 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_vm_module_lookup_attr_by_name(const iree_vm_module_t * module,iree_string_view_t key)
```

Комментарий исходника

```
Returns a value for the given reflection attribute |key|, if found.
Returns the empty string if the reflection data in general or the specific
key is not found.
```

<a id="sym-283097"></a>

## iree_vm_module_get_attr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 520 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_module_get_attr(const iree_vm_module_t * module,iree_host_size_t index,iree_string_pair_t * out_attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-283098"></a>

## iree_vm_module_enumerate_dependencies

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 526 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_module_enumerate_dependencies(iree_vm_module_t * module,iree_vm_module_dependency_callback_t callback,void * user_data)
```

Комментарий исходника

```
Enumerates all modules that |module| depends on, calling the provided
|callback| once per module.
Failures from the callback will be propagated to the caller.
```

<a id="sym-283099"></a>

## iree_vm_module_lookup_function_by_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 532 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_module_lookup_function_by_name(const iree_vm_module_t * module,iree_vm_function_linkage_t linkage,iree_string_view_t name,iree_vm_function_t * out_function)
```

Комментарий исходника

```
Looks up a function with the given name and linkage in the |module|.
This may perform a linear scan and results should be cached.
```

<a id="sym-283100"></a>

## iree_vm_module_lookup_function_by_ordinal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 537 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_module_lookup_function_by_ordinal(const iree_vm_module_t * module,iree_vm_function_linkage_t linkage,iree_host_size_t ordinal,iree_vm_function_t * out_function)
```

Комментарий исходника

```
Looks up a function with the given ordinal and linkage in the |module|.
```

<a id="sym-283101"></a>

## iree_vm_module_resolve_source_location

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 543 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_module_resolve_source_location(const iree_vm_module_t * module,iree_vm_function_t function,iree_vm_source_offset_t pc,iree_vm_source_location_t * out_source_location)
```

Комментарий исходника

```
Resolves a |function| at |pc| from the module to a |out_source_location|, if
debug information is available.
```

<a id="sym-283102"></a>

## iree_vm_function_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 553 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_vm_function_name(const iree_vm_function_t * function)
```

Реализация для этой записи пока не установлена.

<a id="sym-283103"></a>

## iree_vm_function_signature

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 557 · prototype

```
IREE_API_EXPORT iree_vm_function_signature_t iree_vm_function_signature(const iree_vm_function_t * function)
```

Реализация для этой записи пока не установлена.

<a id="sym-283104"></a>

## iree_vm_function_lookup_attr_by_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 562 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_vm_function_lookup_attr_by_name(const iree_vm_function_t * function,iree_string_view_t key)
```

Комментарий исходника

```
Returns a value for the given reflection attribute |key|, if found.
Returns the empty string if the reflection data in general or the specific
key is not found.
```

<a id="sym-283105"></a>

## iree_vm_function_get_attr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 579 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_function_get_attr(iree_vm_function_t function,iree_host_size_t index,iree_string_pair_t * out_attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-283106"></a>

## IREE_VM_DECLARE_CC_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/module.h, строка 586 · prototype

```
IREE_VM_DECLARE_CC_TYPE_ADAPTERS(iree_vm_module,iree_vm_module_t)
```

[Одноимённые определения макроса](macros.md#macro-702)

<a id="sym-283107"></a>

## iree_vm_native_module_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module.h, строка 123 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_vm_native_module_size(void)
```

Комментарий исходника

```
Returns the size, in bytes, of the allocation required for native modules.
Callers may allocate more memory if they need additional storage.
```

<a id="sym-283108"></a>

## iree_vm_native_module_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module.h, строка 137 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_native_module_create(const iree_vm_module_t * module_interface,const iree_vm_native_module_descriptor_t * module_descriptor,iree_vm_instance_t * instance,iree_allocator_t allocator,iree_vm_module_t ** out_module)
```

Комментарий исходника

```
Creates a new native module with the metadata tables in |module_descriptor|.
These tables will be used for reflection and function lookup, and the
provided function pointers will be called when state needs to be managed or
exported functions need to be called.

An implementation |module_interface| providing functions for state management
and function calls can be provided to override default implementations of
functions. The structure will be copied and the self pointer will be passed
to all |module_interface| functions.

The provided |module_descriptor| will be referenced by the created module and
must be kept live for the lifetime of the module.
```

<a id="sym-283109"></a>

## iree_vm_native_module_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module.h, строка 143 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_native_module_initialize(const iree_vm_module_t * module_interface,const iree_vm_native_module_descriptor_t * module_descriptor,iree_vm_instance_t * instance,iree_allocator_t allocator,iree_vm_module_t * module)
```

Реализация для этой записи пока не установлена.

<a id="sym-283110"></a>

## iree::vm::NativeModule::NativeModule

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 70 · function

```
iree::vm::NativeModule::NativeModule(const char * name,uint32_t version,iree_vm_instance_t * instance,iree_allocator_t allocator,iree::span<const NativeFunction<State>> dispatch_table)
```

AST · строки 70–96

```
73 Инициализирует — : name_(name), version_(version), instance_(instance), allocator_(allocator), dispatch_table_(dispatch_table)
78 Вызывает iree_vm_instance_retain(instance)
79 Вызывает IREE_CHECK_OK(iree_vm_module_initialize(&interface_, this))
80 Записывает в interface_.destroy значение NativeModule::ModuleDestroy
81 Записывает в interface_.name значение NativeModule::ModuleName
82 Записывает в interface_.signature значение NativeModule::ModuleSignature
84 Записывает в interface_.enumerate_dependencies значение NativeModule::ModuleEnumerateDependencies
86 Записывает в interface_.lookup_function значение NativeModule::ModuleLookupFunction
87 Записывает в interface_.get_function значение NativeModule::ModuleGetFunction
89 Записывает в interface_.alloc_state значение NativeModule::ModuleAllocState
90 Записывает в interface_.free_state значение NativeModule::ModuleFreeState
91 Записывает в interface_.fork_state значение NativeModule::ModuleForkState
92 Записывает в interface_.resolve_import значение NativeModule::ModuleResolveImport
93 Записывает в interface_.notify значение NativeModule::ModuleNotify
94 Записывает в interface_.begin_call значение NativeModule::ModuleBeginCall
```

<a id="sym-283111"></a>

## iree::vm::NativeModule::~NativeModule

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 98 · function

```
iree::vm::NativeModule::~NativeModule()
```

Передаёт управление iree_vm_instance_release с аргументами instance_. Сам вызов записан как отдельная инструкция.

AST · строки 98–98

```
98 Вызывает iree_vm_instance_release(instance_)
```

<a id="sym-283112"></a>

## iree::vm::NativeModule::instance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 100 · function

```
iree_vm_instance_t * iree::vm::NativeModule::instance() const
```

AST · строки 100–100

```
100 Возвращает instance_
```

<a id="sym-283113"></a>

## iree::vm::NativeModule::interface

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 103 · function

```
iree_vm_module_t * iree::vm::NativeModule::interface()
```

Применяет унарный оператор & к interface_ и возвращает результат.

AST · строки 103–103

```
103 Возвращает &interface_
```

<a id="sym-283114"></a>

## iree::vm::NativeModule::EnumerateDependencies

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 107 · function

```
Status iree::vm::NativeModule::EnumerateDependencies(std::function<Status (const iree_vm_module_dependency_t *)> callback)
```

Возвращает результат OkStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает OkStatus()
```

<a id="sym-283115"></a>

## iree::vm::NativeModule::CreateState

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 113 · prototype

```
StatusOr<std::unique_ptr<State>> iree::vm::NativeModule::CreateState(iree_allocator_t allocator)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-283116"></a>

## iree::vm::NativeModule::ForkState

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 119 · prototype

```
StatusOr<std::unique_ptr<State>> iree::vm::NativeModule::ForkState(State * parent_state,iree_allocator_t allocator)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-283117"></a>

## iree::vm::NativeModule::Notify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 123 · function

```
Status iree::vm::NativeModule::Notify(State * state,iree_vm_signal_t signal)
```

Возвращает результат OkStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–125

```
124 Возвращает OkStatus()
```

<a id="sym-283118"></a>

## iree::vm::NativeModule::FromModulePointer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 128 · function

```
NativeModule * iree::vm::NativeModule::FromModulePointer(void * self)
```

AST · строки 128–130

```
129 Возвращает reinterpret_cast<NativeModule*>(self)
```

<a id="sym-283119"></a>

## iree::vm::NativeModule::FromStatePointer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 131 · function

```
State * iree::vm::NativeModule::FromStatePointer(void * self)
```

AST · строки 131–133

```
132 Возвращает reinterpret_cast<State*>(self)
```

<a id="sym-283120"></a>

## iree::vm::NativeModule::ModuleDestroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 135 · function

```
void iree::vm::NativeModule::ModuleDestroy(void * self)
```

AST · строки 135–135

```
135 Операция — delete FromModulePointer(self)
```

<a id="sym-283121"></a>

## iree::vm::NativeModule::ModuleName

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 137 · function

```
iree_string_view_t iree::vm::NativeModule::ModuleName(void * self)
```

AST · строки 137–140

```
138 Объявляет — auto* module = FromModulePointer(self);
139 Возвращает iree_make_cstring_view(module->name_)
```

<a id="sym-283122"></a>

## iree::vm::NativeModule::ModuleSignature

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 142 · function

```
iree_vm_module_signature_t iree::vm::NativeModule::ModuleSignature(void * self)
```

AST · строки 142–151

```
143 Объявляет — auto* module = FromModulePointer(self);
144 Объявляет — iree_vm_module_signature_t signature = {0};
145 Записывает в signature.version значение module->version_
146 Записывает в signature.attr_count значение 0
147 Записывает в signature.import_function_count значение 0
148 Записывает в signature.export_function_count значение module->dispatch_table_.size()
149 Записывает в signature.internal_function_count значение 0
150 Возвращает signature
```

<a id="sym-283123"></a>

## iree::vm::NativeModule::ModuleEnumerateDependencies

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 153 · function

```
iree_status_t iree::vm::NativeModule::ModuleEnumerateDependencies(void * self,iree_vm_module_dependency_callback_t callback,void * user_data)
```

AST · строки 153–163

```
156 Объявляет — auto* module = FromModulePointer(self);
157 Объявляет — auto callback_fn = [callback, user_data](const iree_vm_module_dependency_t* dependency) { return Status(callback(user_data, dependency)); };
161 Вызывает IREE_RETURN_IF_ERROR(module->EnumerateDependencies(std::move(callback_fn)))
162 Возвращает OkStatus()
```

<a id="sym-283124"></a>

## iree::vm::NativeModule::ModuleEnumerateDependencies::__anonf2cc815a0102

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 158 · function

```
iree::vm::NativeModule::ModuleEnumerateDependencies::__anonf2cc815a0102(const iree_vm_module_dependency_t* dependency)
```

Лямбда AST · строки 158–160

```
158 Захват лямбды — [callback, user_data]
159 Возвращает Status(callback(user_data, dependency))
```

<a id="sym-283125"></a>

## iree::vm::NativeModule::ModuleGetFunction

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 165 · function

```
iree_status_t iree::vm::NativeModule::ModuleGetFunction(void * self,iree_vm_function_linkage_t linkage,iree_host_size_t ordinal,iree_vm_function_t * out_function,iree_string_view_t * out_name,iree_vm_function_signature_t * out_signature)
```

AST с фрагментами · строки 165–199

```
169 Если (out_function)
170   Вызывает std::memset(out_function, 0, sizeof(*out_function))
172 Если (out_name)
173   Записывает в out_name->data значение nullptr
174   Записывает в out_name->size значение 0
176 Если (out_signature)
177   Вызывает std::memset(out_signature, 0, sizeof(*out_signature))
179 Объявляет — auto* module = FromModulePointer(self);
180 Если (IREE_UNLIKELY(ordinal > module->dispatch_table_.size()))
181   Возвращает iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "function out of bounds: 0 < %" PRIhsz " < %" PRIhsz, ordinal, module->dispatch_table_.size())
186 Объявляет — const auto& dispatch_function = module->dispatch_table_[ordinal];
187 Если (out_function)
188   Записывает в out_function->module значение module->interface()
189   Записывает в out_function->linkage значение IREE_VM_FUNCTION_LINKAGE_EXPORT
190   Записывает в out_function->ordinal значение static_cast<uint16_t>(ordinal)
192 Если (out_name)
193   Записывает в *out_name значение dispatch_function.name
195 Если (out_signature)
196   Записывает в out_signature->calling_convention значение dispatch_function.cconv
198 Возвращает iree_ok_status()
```

<a id="sym-283126"></a>

## iree::vm::NativeModule::ModuleLookupFunction

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 201 · function

```
iree_status_t iree::vm::NativeModule::ModuleLookupFunction(void * self,iree_vm_function_linkage_t linkage,iree_string_view_t name,const iree_vm_function_signature_t * expected_signature,iree_vm_function_t * out_function)
```

AST · строки 201–224

```
205 Вызывает IREE_ASSERT_ARGUMENT(out_function)
206 Вызывает std::memset(out_function, 0, sizeof(*out_function))
207 Если (IREE_UNLIKELY(!name.data || !name.size))
208   Возвращает iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "function name empty")
212 Объявляет — auto* module = FromModulePointer(self);
213 Записывает в out_function->module значение module->interface()
214 Записывает в out_function->linkage значение IREE_VM_FUNCTION_LINKAGE_EXPORT
215 Цикл — for (int i = 0; i < module->dispatch_table_.size(); ++i)
216   Если (iree_string_view_equal(name, module->dispatch_table_[i].name))
217     Записывает в out_function->ordinal значение i
218     Возвращает iree_ok_status()
222 Возвращает iree_make_status(IREE_STATUS_NOT_FOUND, "function %.*s not exported", (int)name.size, name.data)
```

<a id="sym-283127"></a>

## iree::vm::NativeModule::ModuleAllocState

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 226 · function

```
iree_status_t iree::vm::NativeModule::ModuleAllocState(void * self,iree_allocator_t allocator,iree_vm_module_state_t ** out_module_state)
```

AST с фрагментами · строки 226–238

```
229 Вызывает IREE_ASSERT_ARGUMENT(out_module_state)
230 Записывает в *out_module_state значение nullptr
232 Объявляет — auto* module = FromModulePointer(self);
233 Фрагмент с неоднозначным синтаксисом — IREE_ASSIGN_OR_RETURN(auto module_state, module->CreateState(allocator))
233 Операция — ;
235 Записывает в *out_module_state значение reinterpret_cast<iree_vm_module_state_t*>(module_state.release())
237 Возвращает iree_ok_status()
```

<a id="sym-283128"></a>

## iree::vm::NativeModule::ModuleFreeState

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 240 · function

```
void iree::vm::NativeModule::ModuleFreeState(void * self,iree_vm_module_state_t * module_state)
```

AST · строки 240–243

```
242 Если (module_state)
242   Операция — delete FromStatePointer(module_state)
```

<a id="sym-283129"></a>

## iree::vm::NativeModule::ModuleForkState

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 245 · function

```
iree_status_t iree::vm::NativeModule::ModuleForkState(void * self,iree_vm_module_state_t * parent_state,iree_allocator_t allocator,iree_vm_module_state_t ** out_child_state)
```

AST с фрагментами · строки 245–264

```
248 Вызывает IREE_ASSERT_ARGUMENT(out_child_state)
249 Записывает в *out_child_state значение nullptr
252 Если (!parent_state)
253   Возвращает iree_ok_status()
256 Объявляет — auto* module = FromModulePointer(self);
257 Фрагмент с неоднозначным синтаксисом — IREE_ASSIGN_OR_RETURN( auto child_state, module->ForkState(reinterpret_cast<State*>(parent_state), allocator))
259 Операция — ;
261 Записывает в *out_child_state значение reinterpret_cast<iree_vm_module_state_t*>(child_state.release())
263 Возвращает iree_ok_status()
```

<a id="sym-283130"></a>

## iree::vm::NativeModule::ModuleResolveImport

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 266 · function

```
iree_status_t iree::vm::NativeModule::ModuleResolveImport(void * self,iree_vm_module_state_t * module_state,iree_host_size_t ordinal,const iree_vm_function_t * function,const iree_vm_function_signature_t * signature)
```

Возвращает результат iree_make_status с аргументами IREE_STATUS_UNIMPLEMENTED, "C++ API does not support imports". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–272

```
270 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "C++ API does not support imports")
```

<a id="sym-283131"></a>

## iree::vm::NativeModule::ModuleNotify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 274 · function

```
iree_status_t iree::vm::NativeModule::ModuleNotify(void * self,iree_vm_module_state_t * module_state,iree_vm_signal_t signal)
```

AST · строки 274–279

```
277 Объявляет — auto* module = FromModulePointer(self);
278 Возвращает module->Notify(FromStatePointer(module_state), signal)
```

<a id="sym-283132"></a>

## iree::vm::NativeModule::ModuleBeginCall

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_cc.h, строка 281 · function

```
iree_status_t iree::vm::NativeModule::ModuleBeginCall(void * self,iree_vm_stack_t * stack,iree_vm_function_call_t call)
```

AST с фрагментами · строки 281–312

```
283 Объявляет — auto* module = FromModulePointer(self);
284 Если (IREE_UNLIKELY(call.function.ordinal >= module->dispatch_table_.size()))
286   Возвращает iree_make_status( IREE_STATUS_INVALID_ARGUMENT, "function ordinal out of bounds: 0 < %u < %" PRIhsz, call.function.ordinal, module->dispatch_table_.size())
291 Объявляет — const auto& info = module->dispatch_table_[call.function.ordinal];
295 Объявляет — iree_host_size_t frame_size = 0;
297 Объявляет — iree_vm_stack_frame_t* callee_frame = NULL;
298 Вызывает IREE_RETURN_IF_ERROR(iree_vm_stack_function_enter( stack, &call.function, IREE_VM_STACK_FRAME_NATIVE, frame_size, /*frame_cleanup_fn=*/nullptr, &callee_frame))
302 Объявляет — auto* state = FromStatePointer(callee_frame->module_state);
303 Объявляет — iree_status_t status = info.call(info.ptr, state, stack, call);
304 Если (IREE_UNLIKELY(!iree_status_is_ok(status)))
305   Записывает в status значение iree_status_annotate_f( status, "while invoking C++ function %s.%.*s", module->name_, (int)info.name.size, info.name.data)
308   Возвращает status
311 Возвращает iree_vm_stack_function_leave(stack)
```

<a id="sym-283133"></a>

## iree::vm::packing::impl::order_sequence::order_sequence

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 50 · function

```
iree::vm::packing::impl::order_sequence::order_sequence(T &&...)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-283134"></a>

## iree::vm::packing::const_string::const_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 94 · function

```
iree::vm::packing::const_string::const_string(const char (& data)[N+1])
```

AST · строки 94–95

```
95 Инициализирует — : const_string(data, std::make_index_sequence<N>())
95 Пустое тело функции.
```

<a id="sym-283135"></a>

## iree::vm::packing::const_string::const_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 97 · function

```
iree::vm::packing::const_string::const_string(const const_string<N1> & lhs,const const_string<N-N1> & rhs)
```

AST · строки 97–100

```
99 Инициализирует — : const_string{lhs, rhs, std::make_index_sequence<N1>{}, std::make_index_sequence<N - N1>{}}
100 Пустое тело функции.
```

<a id="sym-283136"></a>

## iree::vm::packing::const_string::size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 102 · function

```
std::size_t iree::vm::packing::const_string::size() const
```

AST · строки 102–102

```
102 Возвращает N
```

<a id="sym-283137"></a>

## iree::vm::packing::const_string::data

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 103 · function

```
const char * iree::vm::packing::const_string::data() const
```

AST · строки 103–103

```
103 Возвращает data_
```

<a id="sym-283138"></a>

## iree::vm::packing::const_string::c_str

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 104 · function

```
const char * iree::vm::packing::const_string::c_str() const
```

AST · строки 104–104

```
104 Возвращает data_
```

<a id="sym-283139"></a>

## iree::vm::packing::const_string::operator const char*

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 105 · function

```
iree::vm::packing::const_string::operator const char*() const
```

Границы Ctags · строки 105–105

```
105 Возвращает data_
```

<a id="sym-283140"></a>

## iree::vm::packing::const_string::operator []

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 106 · function

```
char iree::vm::packing::const_string::operator [](size_t i) const
```

Возвращает результат индексирования data_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа data_.

AST · строки 106–106

```
106 Возвращает data_[i]
```

<a id="sym-283141"></a>

## iree::vm::packing::const_string::const_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 110 · function

```
iree::vm::packing::const_string::const_string(const char (& data)[N+1],std::index_sequence<PACK...>)
```

AST · строки 110–112

```
112 Инициализирует — : data_{data[PACK]..., '\0'}
112 Пустое тело функции.
```

<a id="sym-283142"></a>

## iree::vm::packing::const_string::const_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 114 · function

```
iree::vm::packing::const_string::const_string(const const_string<N1> & lhs,const const_string<N-N1> & rhs,std::index_sequence<PACK1...>,std::index_sequence<PACK2...>)
```

AST · строки 114–118

```
118 Инициализирует — : data_{lhs[PACK1]..., rhs[PACK2]..., '\0'}
118 Пустое тело функции.
```

<a id="sym-283143"></a>

## iree::vm::packing::operator +

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 124 · function

```
auto iree::vm::packing::operator +(const const_string<N1> & lhs,const const_string<N2> & rhs)
```

AST · строки 124–127

```
126 Возвращает const_string<N1 + N2>(lhs, rhs)
```

<a id="sym-283144"></a>

## iree::vm::packing::literal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 131 · function

```
auto iree::vm::packing::literal(const char (& data)[N_PLUS_1])
```

AST · строки 131–133

```
132 Возвращает const_string<N_PLUS_1 - 1>(data)
```

<a id="sym-283145"></a>

## iree::vm::packing::concat_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 135 · function

```
auto iree::vm::packing::concat_impl()
```

Возвращает результат literal с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает literal("")
```

<a id="sym-283146"></a>

## iree::vm::packing::concat_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 137 · function

```
auto iree::vm::packing::concat_impl(const T & lhs)
```

AST · строки 137–139

```
138 Возвращает lhs
```

<a id="sym-283147"></a>

## iree::vm::packing::concat_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 141 · function

```
auto iree::vm::packing::concat_impl(const T & lhs,const Ts &...s)
```

AST · строки 141–143

```
142 Возвращает lhs + concat_impl(s...)
```

<a id="sym-283148"></a>

## iree::vm::packing::concat_literals

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 152 · function

```
auto iree::vm::packing::concat_literals(const Ts &...s)
```

Возвращает результат concat_impl с аргументами s.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–154

```
153 Возвращает concat_impl(s...)
```

<a id="sym-283149"></a>

## iree::vm::packing::splat_impl::apply

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 158 · function

```
auto iree::vm::packing::splat_impl::apply(const T & v)
```

AST · строки 158–160

```
159 Возвращает concat_literals(v, splat_impl<C - 1, T>::apply(v))
```

<a id="sym-283150"></a>

## iree::vm::packing::splat_impl::apply

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 164 · function

```
auto iree::vm::packing::splat_impl::apply(const T & v)
```

AST · строки 164–164

```
164 Возвращает v
```

<a id="sym-283151"></a>

## iree::vm::packing::splat_literal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 172 · function

```
auto iree::vm::packing::splat_literal(const T & v)
```

AST · строки 172–174

```
173 Возвращает splat_impl<C, T>::apply(v)
```

<a id="sym-283152"></a>

## iree::vm::packing::cconv_storage::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 255 · function

```
const iree_string_view_t iree::vm::packing::cconv_storage::value()
```

AST · строки 255–267

```
256 Объявляет — static constexpr const auto value = concat_literals( literal("0"), concat_literals( cconv_map< typename impl::remove_cvref<Params>::type>::conv_chars...), literal("_"), concat_literals( cconv_map<typename impl::remove_cvref<Result>::type>::conv_chars));
264 Объявляет — static constexpr const auto str = iree_string_view_t{value.data(), value.size()};
266 Возвращает str
```

<a id="sym-283153"></a>

## iree::vm::packing::cconv_storage::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 272 · function

```
const iree_string_view_t iree::vm::packing::cconv_storage::value()
```

AST · строки 272–280

```
273 Объявляет — static constexpr const auto value = concat_literals( literal("0v_"), concat_literals( cconv_map<typename impl::remove_cvref<Result>::type>::conv_chars));
277 Объявляет — static constexpr const auto str = iree_string_view_t{value.data(), value.size()};
279 Возвращает str
```

<a id="sym-283154"></a>

## iree::vm::packing::cconv_storage_void::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 285 · function

```
const iree_string_view_t iree::vm::packing::cconv_storage_void::value()
```

AST · строки 285–295

```
286 Объявляет — static constexpr const auto value = concat_literals( literal("0"), concat_literals( cconv_map< typename impl::remove_cvref<Params>::type>::conv_chars...), literal("_v"));
292 Объявляет — static constexpr const auto str = iree_string_view_t{value.data(), value.size()};
294 Возвращает str
```

<a id="sym-283155"></a>

## iree::vm::packing::cconv_storage_void::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 300 · function

```
const iree_string_view_t iree::vm::packing::cconv_storage_void::value()
```

AST · строки 300–305

```
301 Объявляет — static constexpr const auto value = concat_literals(literal("0v_v"));
302 Объявляет — static constexpr const auto str = iree_string_view_t{value.data(), value.size()};
304 Возвращает str
```

<a id="sym-283156"></a>

## iree::vm::packing::impl::align_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 325 · function

```
params_ptr_t iree::vm::packing::impl::align_ptr(params_ptr_t ptr)
```

AST · строки 325–330

```
326 Если (alignof(T) > sizeof(int32_t))
327   Возвращает (params_ptr_t)iree_host_align((uintptr_t)ptr, alignof(T))
329 Возвращает ptr
```

<a id="sym-283157"></a>

## iree::vm::packing::impl::Unpacker::LoadSequence

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 396 · function

```
StatusOr<std::tuple<typename impl::ParamUnpack<typename std::remove_reference<Ts>::type>::storage_type...>> iree::vm::packing::impl::Unpacker::LoadSequence(iree_byte_span_t storage)
```

AST с фрагментами · строки 396–422

```
397 Объявляет — auto params = std::make_tuple( typename impl::ParamUnpack< typename impl::remove_cvref<Ts>::type>::storage_type()...);
400 Объявляет — Status status;
401 Объявляет — params_ptr_t ptr = storage.data;
402 Объявляет — params_ptr_t limit = storage.data + storage.data_length;
403 Вызывает ApplyLoad<Ts...>(status, ptr, limit, params, std::make_index_sequence<sizeof...(Ts)>())
405 Вызывает IREE_RETURN_IF_ERROR(std::move(status))
410 Объявляет — constexpr iree_host_size_t max_alignment = impl::MaxParamAlignment<Ts...>::value;
412 Объявляет — iree_host_size_t remaining = static_cast<iree_host_size_t>(limit - ptr);
413 Если (IREE_UNLIKELY(ptr > limit || remaining >= max_alignment))
414   Возвращает iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "argument buffer unpacking failure; %" PRIhsz " bytes remaining in %" PRIhsz " byte buffer (max valid padding: %" PRIhsz ")", remaining, storage.data_length, max_alignment - 1)
421 Возвращает std::move(params)
```

<a id="sym-283158"></a>

## iree::vm::packing::impl::Unpacker::ApplyLoad

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 426 · function

```
void iree::vm::packing::impl::Unpacker::ApplyLoad(Status & status,params_ptr_t & ptr,params_ptr_t limit,T && params,std::index_sequence<I...>)
```

AST · строки 426–433

```
428 Операция — impl::order_sequence{ (impl::ParamUnpack<typename impl::remove_cvref< typename std::tuple_element<I, std::tuple<Ts...>>::type>::type>:: Load(status, ptr, limit, std::get<I>(params)), 0)...}
```

<a id="sym-283159"></a>

## iree::vm::packing::impl::ParamUnpack::Load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 440 · function

```
void iree::vm::packing::impl::ParamUnpack::Load(Status & status,params_ptr_t & ptr,params_ptr_t limit,storage_type & out_param)
```

AST · строки 440–451

```
442 Если (!status.ok())
442   Завершает вызов без значения
443 Записывает в ptr значение align_ptr<T>(ptr)
444 Если (IREE_UNLIKELY(ptr + sizeof(T) > limit))
445   Записывает в status значение iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "argument buffer overflow reading primitive")
447   Завершает вызов без значения
449 Записывает в out_param значение *reinterpret_cast<const T*>(ptr)
450 Обновляет ptr операцией += с sizeof(T)
```

<a id="sym-283160"></a>

## iree::vm::packing::impl::ParamUnpack::Load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 458 · function

```
void iree::vm::packing::impl::ParamUnpack::Load(Status & status,params_ptr_t & ptr,params_ptr_t limit,storage_type & out_param)
```

AST · строки 458–469

```
460 Если (!status.ok())
460   Завершает вызов без значения
461 Записывает в ptr значение align_ptr<iree_vm_ref_t>(ptr)
462 Если (IREE_UNLIKELY(ptr + sizeof(iree_vm_ref_t) > limit))
463   Записывает в status значение iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "argument buffer overflow reading ref")
465   Завершает вызов без значения
467 Вызывает iree_vm_ref_retain(reinterpret_cast<iree_vm_ref_t*>(ptr), &out_param)
468 Обновляет ptr операцией += с sizeof(iree_vm_ref_t)
```

<a id="sym-283161"></a>

## iree::vm::packing::impl::ParamUnpack::Load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 478 · function

```
void iree::vm::packing::impl::ParamUnpack::Load(Status & status,params_ptr_t & ptr,params_ptr_t limit,storage_type & out_param)
```

AST · строки 478–504

```
480 Если (!status.ok())
480   Завершает вызов без значения
481 Записывает в ptr значение align_ptr<iree_vm_ref_t>(ptr)
482 Если (IREE_UNLIKELY(ptr + sizeof(iree_vm_ref_t) > limit))
483   Записывает в status значение iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "argument buffer overflow reading ref")
485   Завершает вызов без значения
487 Объявляет — auto* reg_ptr = reinterpret_cast<iree_vm_ref_t*>(ptr);
488 Обновляет ptr операцией += с sizeof(iree_vm_ref_t)
489 Если (reg_ptr->type == ref_type_descriptor<T>::type())
490   Записывает в out_param значение vm::assign_ref(reinterpret_cast<T*>(reg_ptr->ptr))
491   Вызывает memset(reg_ptr, 0, sizeof(*reg_ptr))
492 Иначе
492   Если (IREE_UNLIKELY(reg_ptr->type != IREE_VM_REF_TYPE_NULL))
493     Записывает в status значение iree_make_status( IREE_STATUS_INVALID_ARGUMENT, "parameter contains a reference to the wrong type; " "have %.*s but expected %.*s", (int)iree_vm_ref_type_name(reg_ptr->type).size, iree_vm_ref_type_name(reg_ptr->type).data, (int)iree_vm_ref_type_name(ref_type_descriptor<T>::type()).size, iree_vm_ref_type_name(ref_type_descriptor<T>::type()).data)
501   Иначе
502     Записывает в out_param значение {}
```

<a id="sym-283162"></a>

## iree::vm::packing::impl::ParamUnpack::Load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 511 · function

```
void iree::vm::packing::impl::ParamUnpack::Load(Status & status,params_ptr_t & ptr,params_ptr_t limit,storage_type & out_param)
```

AST · строки 511–537

```
513 Если (!status.ok())
513   Завершает вызов без значения
514 Записывает в ptr значение align_ptr<iree_vm_ref_t>(ptr)
515 Если (IREE_UNLIKELY(ptr + sizeof(iree_vm_ref_t) > limit))
516   Записывает в status значение iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "argument buffer overflow reading ref")
518   Завершает вызов без значения
520 Объявляет — auto* reg_ptr = reinterpret_cast<iree_vm_ref_t*>(ptr);
521 Обновляет ptr операцией += с sizeof(iree_vm_ref_t)
522 Если (reg_ptr->type == ref_type_descriptor<T>::type())
523   Записывает в out_param значение vm::assign_ref(reinterpret_cast<T*>(reg_ptr->ptr))
524   Вызывает memset(reg_ptr, 0, sizeof(*reg_ptr))
525 Иначе
525   Если (IREE_UNLIKELY(reg_ptr->type != IREE_VM_REF_TYPE_NULL))
526     Записывает в status значение iree_make_status( IREE_STATUS_INVALID_ARGUMENT, "parameter contains a reference to the wrong type; " "have %.*s but expected %.*s", (int)iree_vm_ref_type_name(reg_ptr->type).size, iree_vm_ref_type_name(reg_ptr->type).data, (int)iree_vm_ref_type_name(ref_type_descriptor<T>::type()).size, iree_vm_ref_type_name(ref_type_descriptor<T>::type()).data)
534   Иначе
535     Записывает в out_param значение {}
```

<a id="sym-283163"></a>

## iree::vm::packing::impl::ParamUnpack::Load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 545 · function

```
void iree::vm::packing::impl::ParamUnpack::Load(Status & status,params_ptr_t & ptr,params_ptr_t limit,storage_type & out_param)
```

AST · строки 545–570

```
547 Если (!status.ok())
547   Завершает вызов без значения
548 Записывает в ptr значение align_ptr<iree_vm_ref_t>(ptr)
549 Если (IREE_UNLIKELY(ptr + sizeof(iree_vm_ref_t) > limit))
550   Записывает в status значение iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "argument buffer overflow reading ref")
552   Завершает вызов без значения
554 Объявляет — auto* reg_ptr = reinterpret_cast<iree_vm_ref_t*>(ptr);
555 Обновляет ptr операцией += с sizeof(iree_vm_ref_t)
556 Если (reg_ptr->type == ref_type_descriptor<T>::type())
557   Записывает в out_param значение reinterpret_cast<T*>(reg_ptr->ptr)
558 Иначе
558   Если (IREE_UNLIKELY(reg_ptr->type != IREE_VM_REF_TYPE_NULL))
559     Записывает в status значение iree_make_status( IREE_STATUS_INVALID_ARGUMENT, "parameter contains a reference to the wrong type; " "have %.*s but expected %.*s", (int)iree_vm_ref_type_name(reg_ptr->type).size, iree_vm_ref_type_name(reg_ptr->type).data, (int)iree_vm_ref_type_name(ref_type_descriptor<T>::type()).size, iree_vm_ref_type_name(ref_type_descriptor<T>::type()).data)
567   Иначе
568     Записывает в out_param значение nullptr
```

<a id="sym-283164"></a>

## iree::vm::packing::impl::ParamUnpack::Load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 578 · function

```
void iree::vm::packing::impl::ParamUnpack::Load(Status & status,params_ptr_t & ptr,params_ptr_t limit,storage_type & out_param)
```

AST · строки 578–609

```
580 Если (!status.ok())
580   Завершает вызов без значения
581 Записывает в ptr значение align_ptr<iree_vm_ref_t>(ptr)
582 Если (IREE_UNLIKELY(ptr + sizeof(iree_vm_ref_t) > limit))
583   Записывает в status значение iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "argument buffer overflow reading ref")
585   Завершает вызов без значения
587 Объявляет — auto* reg_ptr = reinterpret_cast<iree_vm_ref_t*>(ptr);
588 Обновляет ptr операцией += с sizeof(iree_vm_ref_t)
589 Если (reg_ptr->type == ref_type_descriptor<iree_vm_buffer_t>::type())
590   Объявляет — auto byte_span = reinterpret_cast<iree_vm_buffer_t*>(reg_ptr->ptr)->data;
591   Записывает в out_param значение iree_make_string_view( reinterpret_cast<const char*>(byte_span.data), byte_span.data_length)
593 Иначе
593   Если (IREE_UNLIKELY(reg_ptr->type != IREE_VM_REF_TYPE_NULL))
594     Записывает в status значение iree_make_status( IREE_STATUS_INVALID_ARGUMENT, "parameter contains a reference to the wrong type; " "have %.*s but expected %.*s", (int)iree_vm_ref_type_name(reg_ptr->type).size, iree_vm_ref_type_name(reg_ptr->type).data, (int)iree_vm_ref_type_name( ref_type_descriptor<iree_vm_buffer_t>::type()) .size, iree_vm_ref_type_name(ref_type_descriptor<iree_vm_buffer_t>::type()) .data)
605   Иначе
607     Записывает в out_param значение iree_string_view_empty()
```

<a id="sym-283165"></a>

## iree::vm::packing::impl::ParamUnpack::Load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 615 · function

```
void iree::vm::packing::impl::ParamUnpack::Load(Status & status,params_ptr_t & ptr,params_ptr_t limit,storage_type & out_param)
```

AST · строки 615–646

```
617 Если (!status.ok())
617   Завершает вызов без значения
618 Записывает в ptr значение align_ptr<iree_vm_ref_t>(ptr)
619 Если (IREE_UNLIKELY(ptr + sizeof(iree_vm_ref_t) > limit))
620   Записывает в status значение iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "argument buffer overflow reading ref")
622   Завершает вызов без значения
624 Объявляет — auto* reg_ptr = reinterpret_cast<iree_vm_ref_t*>(ptr);
625 Обновляет ptr операцией += с sizeof(iree_vm_ref_t)
626 Если (reg_ptr->type == ref_type_descriptor<iree_vm_buffer_t>::type())
627   Объявляет — auto byte_span = reinterpret_cast<iree_vm_buffer_t*>(reg_ptr->ptr)->data;
628   Записывает в out_param значение std::string_view{ reinterpret_cast<const char*>(byte_span.data), byte_span.data_length}
630 Иначе
630   Если (IREE_UNLIKELY(reg_ptr->type != IREE_VM_REF_TYPE_NULL))
631     Записывает в status значение iree_make_status( IREE_STATUS_INVALID_ARGUMENT, "parameter contains a reference to the wrong type; " "have %.*s but expected %.*s", (int)iree_vm_ref_type_name(reg_ptr->type).size, iree_vm_ref_type_name(reg_ptr->type).data, (int)iree_vm_ref_type_name( ref_type_descriptor<iree_vm_buffer_t>::type()) .size, iree_vm_ref_type_name(ref_type_descriptor<iree_vm_buffer_t>::type()) .data)
642   Иначе
644     Записывает в out_param значение {}
```

<a id="sym-283166"></a>

## iree::vm::packing::impl::ParamUnpack::Load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 655 · function

```
void iree::vm::packing::impl::ParamUnpack::Load(Status & status,params_ptr_t & ptr,params_ptr_t limit,storage_type & out_param)
```

AST · строки 655–660

```
657 Цикл — for (size_t i = 0; i < S; ++i)
658   Вызывает ParamUnpack<element_type>::Load(status, ptr, limit, out_param[i])
```

<a id="sym-283167"></a>

## iree::vm::packing::impl::ParamUnpack::Load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 667 · function

```
void iree::vm::packing::impl::ParamUnpack::Load(Status & status,params_ptr_t & ptr,params_ptr_t limit,storage_type & out_param)
```

AST · строки 667–671

```
669 Вызывает UnpackTuple(status, ptr, limit, out_param, std::make_index_sequence<sizeof...(Ts)>())
```

<a id="sym-283168"></a>

## iree::vm::packing::impl::ParamUnpack::UnpackTuple

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 673 · function

```
void iree::vm::packing::impl::ParamUnpack::UnpackTuple(Status & status,params_ptr_t & ptr,params_ptr_t limit,storage_type & params,std::index_sequence<I...>)
```

AST · строки 673–679

```
675 Операция — impl::order_sequence{ (ParamUnpack<typename std::tuple_element<I, std::tuple<Ts...>>::type>:: Load(status, ptr, limit, std::get<I>(params)), 0)...}
```

<a id="sym-283169"></a>

## iree::vm::packing::impl::ParamUnpack::Load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 690 · function

```
void iree::vm::packing::impl::ParamUnpack::Load(Status & status,params_ptr_t & ptr,params_ptr_t limit,storage_type & out_param)
```

AST · строки 690–705

```
692 Если (!status.ok())
692   Завершает вызов без значения
693 Если (IREE_UNLIKELY(ptr + sizeof(int32_t) > limit))
694   Записывает в status значение iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "argument buffer overflow reading span count")
696   Завершает вызов без значения
698 Объявляет — iree_host_size_t count = *reinterpret_cast<const int32_t*>(ptr);
699 Обновляет ptr операцией += с sizeof(int32_t)
700 Вызывает out_param.resize(count)
701 Цикл — for (iree_host_size_t i = 0; i < count; ++i)
702   Вызывает ParamUnpack<element_type>::Load(status, ptr, limit, out_param[i])
703   Если (!status.ok())
703     Завершает вызов без значения
```

<a id="sym-283170"></a>

## iree::vm::packing::impl::ParamUnpack::Load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 714 · function

```
void iree::vm::packing::impl::ParamUnpack::Load(Status & status,params_ptr_t & ptr,params_ptr_t limit,storage_type & out_param)
```

AST · строки 714–735

```
716 Если (!status.ok())
716   Завершает вызов без значения
717 Если (IREE_UNLIKELY(ptr + sizeof(int32_t) > limit))
718   Записывает в status значение iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "argument buffer overflow reading span count")
720   Завершает вызов без значения
722 Объявляет — iree_host_size_t count = *reinterpret_cast<const int32_t*>(ptr);
723 Обновляет ptr операцией += с sizeof(int32_t)
724 Записывает в ptr значение align_ptr<element_type>(ptr)
725 Если (IREE_UNLIKELY(ptr + sizeof(element_type) * count > limit))
726   Записывает в status значение iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "argument buffer overflow reading span elements" " (count=%" PRIhsz ")", count)
730   Завершает вызов без значения
732 Записывает в out_param значение iree::span<U>(reinterpret_cast<const element_type*>(ptr), count)
734 Обновляет ptr операцией += с sizeof(element_type) * count
```

<a id="sym-283171"></a>

## iree::vm::packing::impl::align_result_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 752 · function

```
result_ptr_t iree::vm::packing::impl::align_result_ptr(result_ptr_t ptr)
```

AST · строки 752–757

```
753 Если (alignof(T) > sizeof(int32_t))
754   Возвращает (result_ptr_t)iree_host_align((uintptr_t)ptr, alignof(T))
756 Возвращает ptr
```

<a id="sym-283172"></a>

## iree::vm::packing::impl::ResultPack::Store

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 761 · function

```
void iree::vm::packing::impl::ResultPack::Store(result_ptr_t & ptr,T value)
```

AST · строки 761–765

```
762 Записывает в ptr значение align_result_ptr<T>(ptr)
763 Записывает в *reinterpret_cast<T*>(ptr) значение value
764 Обновляет ptr операцией += с sizeof(T)
```

<a id="sym-283173"></a>

## iree::vm::packing::impl::ResultPack::Store

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 770 · function

```
void iree::vm::packing::impl::ResultPack::Store(result_ptr_t & ptr,opaque_ref value)
```

AST · строки 770–774

```
771 Записывает в ptr значение align_result_ptr<iree_vm_ref_t>(ptr)
772 Вызывает iree_vm_ref_move(value.get(), reinterpret_cast<iree_vm_ref_t*>(ptr))
773 Обновляет ptr операцией += с sizeof(iree_vm_ref_t)
```

<a id="sym-283174"></a>

## iree::vm::packing::impl::ResultPack::Store

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 779 · function

```
void iree::vm::packing::impl::ResultPack::Store(result_ptr_t & ptr,ref<T> value)
```

AST · строки 779–785

```
780 Записывает в ptr значение align_result_ptr<iree_vm_ref_t>(ptr)
781 Вызывает iree_vm_ref_wrap_assign(value.get(), value.type(), reinterpret_cast<iree_vm_ref_t*>(ptr))
783 Вызывает value.release()
784 Обновляет ptr операцией += с sizeof(iree_vm_ref_t)
```

<a id="sym-283175"></a>

## iree::vm::packing::impl::ResultPack::Store

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 795 · function

```
void iree::vm::packing::impl::ResultPack::Store(result_ptr_t & ptr,std::array<U,S> value)
```

AST · строки 795–799

```
796 Цикл — for (size_t i = 0; i < S; ++i)
797   Вызывает ResultPack<U>::Store(ptr, std::move(value[i]))
```

<a id="sym-283176"></a>

## iree::vm::packing::impl::ResultPack::Store

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 804 · function

```
void iree::vm::packing::impl::ResultPack::Store(result_ptr_t & ptr,std::tuple<Ts...> results)
```

AST · строки 804–806

```
805 Вызывает PackTuple(ptr, results, std::make_index_sequence<sizeof...(Ts)>())
```

<a id="sym-283177"></a>

## iree::vm::packing::impl::ResultPack::PackTuple

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 808 · function

```
void iree::vm::packing::impl::ResultPack::PackTuple(result_ptr_t & ptr,std::tuple<T...> & value,std::index_sequence<I...>)
```

AST · строки 808–814

```
810 Операция — impl::order_sequence{ (ResultPack<typename std::tuple_element<I, std::tuple<T...>>::type>:: Store(ptr, std::move(std::get<I>(value))), 0)...}
```

<a id="sym-283178"></a>

## iree::vm::packing::DispatchFunctor::Call

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 827 · function

```
Status iree::vm::packing::DispatchFunctor::Call(void (Owner::* ptr)(),Owner * self,iree_vm_stack_t * stack,iree_vm_function_call_t call)
```

AST с фрагментами · строки 827–844

```
830 Фрагмент с неоднозначным синтаксисом — IREE_ASSIGN_OR_RETURN( auto params, impl::Unpacker::LoadSequence<Params...>(call.arguments))
831 Операция — ;
834 Фрагмент с неоднозначным синтаксисом — IREE_ASSIGN_OR_RETURN( auto results, ApplyFn(reinterpret_cast<FnPtr>(ptr), self, std::move(params), std::make_index_sequence<sizeof...(Params)>()))
837 Операция — ;
840 Объявляет — impl::result_ptr_t result_ptr = call.results.data;
841 Вызывает impl::ResultPack<Results>::Store(result_ptr, std::move(results))
843 Возвращает OkStatus()
```

<a id="sym-283179"></a>

## iree::vm::packing::DispatchFunctor::ApplyFn

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 847 · function

```
StatusOr<Results> iree::vm::packing::DispatchFunctor::ApplyFn(FnPtr ptr,Owner * self,T && params,std::index_sequence<I...>)
```

AST с фрагментами · строки 847–850

```
849 Возвращает (self->*ptr)(std::move(std::get<I>(params))...)
```

<a id="sym-283180"></a>

## iree::vm::packing::DispatchFunctorVoid::Call

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 858 · function

```
Status iree::vm::packing::DispatchFunctorVoid::Call(void (Owner::* ptr)(),Owner * self,iree_vm_stack_t * stack,iree_vm_function_call_t call)
```

AST с фрагментами · строки 858–864

```
860 Фрагмент с неоднозначным синтаксисом — IREE_ASSIGN_OR_RETURN( auto params, impl::Unpacker::LoadSequence<Params...>(call.arguments))
861 Операция — ;
862 Возвращает ApplyFn(reinterpret_cast<FnPtr>(ptr), self, std::move(params), std::make_index_sequence<sizeof...(Params)>())
```

<a id="sym-283181"></a>

## iree::vm::packing::DispatchFunctorVoid::ApplyFn

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 867 · function

```
Status iree::vm::packing::DispatchFunctorVoid::ApplyFn(FnPtr ptr,Owner * self,T && params,std::index_sequence<I...>)
```

AST с фрагментами · строки 867–870

```
869 Возвращает (self->*ptr)(std::move(std::get<I>(params))...)
```

<a id="sym-283182"></a>

## iree::vm::MakeNativeFunction

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 885 · function

```
NativeFunction<Owner> iree::vm::MakeNativeFunction(const char * name,StatusOr<Result> (Owner::* fn)(Params...))
```

AST с фрагментами · строки 885–891

```
887 Операция — using dispatch_functor_t = packing::DispatchFunctor<Owner, Result, Params...>;
888 Возвращает {iree_make_cstring_view(name), packing::cconv_storage<Result, sizeof...(Params), Params...>::value(), (void (Owner::*)())fn, &dispatch_functor_t::Call}
```

<a id="sym-283183"></a>

## iree::vm::MakeNativeFunction

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_packing.h, строка 894 · function

```
NativeFunction<Owner> iree::vm::MakeNativeFunction(const char * name,Status (Owner::* fn)(Params...))
```

AST с фрагментами · строки 894–900

```
896 Операция — using dispatch_functor_t = packing::DispatchFunctorVoid<Owner, Params...>;
897 Возвращает {iree_make_cstring_view(name), packing::cconv_storage_void<sizeof...(Params), Params...>::value(), (void (Owner::*)())fn, &dispatch_functor_t::Call}
```

<a id="sym-283184"></a>

## call_import_i32_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 29 · function

```
iree_status_t call_import_i32_i32(iree_vm_stack_t * stack,const iree_vm_function_t * import,int32_t arg0,int32_t * out_ret0)
```

AST · строки 29–37

```
32 Объявляет — iree_vm_function_call_t call;
33 Записывает в call.function значение *import
34 Записывает в call.arguments значение iree_make_byte_span(&arg0, sizeof(arg0))
35 Записывает в call.results значение iree_make_byte_span(out_ret0, sizeof(*out_ret0))
36 Возвращает import->module->begin_call(import->module, stack, call)
```

<a id="sym-283185"></a>

## call_shim_i32_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 49 · function

```
iree_status_t call_shim_i32_i32(iree_vm_stack_t * stack,iree_vm_native_function_flags_t flags,iree_byte_span_t args_storage,iree_byte_span_t rets_storage,call_i32_i32_t target_fn,void * module,void * module_state)
```

AST · строки 49–70

```
58 Операция — typedef struct { int32_t arg0; } args_t;
61 Операция — typedef struct { int32_t ret0; } results_t;
65 Объявляет — const args_t* args = (const args_t*)args_storage.data;
66 Объявляет — results_t* results = (results_t*)rets_storage.data;
69 Возвращает target_fn(stack, module, module_state, args->arg0, &results->ret0)
```

<a id="sym-283186"></a>

## module_a_add_1

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 86 · function

```
iree_status_t module_a_add_1(iree_vm_stack_t * stack,module_a_t * module,module_a_state_t * module_state,int32_t arg0,int32_t * out_ret0)
```

AST · строки 86–92

```
90 Записывает в *out_ret0 значение arg0 + 1
91 Возвращает iree_ok_status()
```

<a id="sym-283187"></a>

## module_a_sub_1

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 95 · function

```
iree_status_t module_a_sub_1(iree_vm_stack_t * stack,module_a_t * module,module_a_state_t * module_state,int32_t arg0,int32_t * out_ret0)
```

AST · строки 95–101

```
99 Записывает в *out_ret0 значение arg0 - 1
100 Возвращает iree_ok_status()
```

<a id="sym-283188"></a>

## IREE_ARRAYSIZE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 113 · prototype

```
static_assert (==IREE_ARRAYSIZE (module_a_exports_),"function pointer table must be 1:1 with exports") IREE_ARRAYSIZE(module_a_funcs_)
```

[Одноимённые определения макроса](macros.md#macro-696)

<a id="sym-283189"></a>

## module_a_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 131 · function

```
iree_status_t module_a_create(iree_vm_instance_t * instance,iree_allocator_t allocator,iree_vm_module_t ** out_module)
```

AST · строки 131–139

```
135 Объявляет — iree_vm_module_t interface;
136 Вызывает IREE_RETURN_IF_ERROR(iree_vm_module_initialize(&interface, NULL))
137 Возвращает iree_vm_native_module_create(&interface, &module_a_descriptor_, instance, allocator, out_module)
```

<a id="sym-283190"></a>

## module_b_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 178 · function

```
void IREE_API_PTR module_b_destroy(void * self)
```

AST · строки 178–181

```
179 Объявляет — module_b_t* module = (module_b_t*)self;
180 Вызывает iree_allocator_free(module->allocator, module)
```

<a id="sym-283191"></a>

## module_b_alloc_state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 186 · function

```
iree_status_t IREE_API_PTR module_b_alloc_state(void * self,iree_allocator_t allocator,iree_vm_module_state_t ** out_module_state)
```

AST · строки 186–195

```
188 Объявляет — module_b_state_t* state = NULL;
189 Вызывает IREE_RETURN_IF_ERROR( iree_allocator_malloc(allocator, sizeof(*state), (void**)&state))
191 Вызывает memset(state, 0, sizeof(*state))
192 Записывает в state->allocator значение allocator
193 Записывает в *out_module_state значение (iree_vm_module_state_t*)state
194 Возвращает iree_ok_status()
```

<a id="sym-283192"></a>

## module_b_free_state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 199 · function

```
void IREE_API_PTR module_b_free_state(void * self,iree_vm_module_state_t * module_state)
```

AST · строки 199–202

```
200 Объявляет — module_b_state_t* state = (module_b_state_t*)module_state;
201 Вызывает iree_allocator_free(state->allocator, state)
```

<a id="sym-283193"></a>

## module_b_fork_state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 205 · function

```
iree_status_t IREE_API_PTR module_b_fork_state(void * self,iree_vm_module_state_t * parent_state,iree_allocator_t allocator,iree_vm_module_state_t ** out_child_state)
```

AST · строки 205–217

```
208 Объявляет — module_b_state_t* child_state = NULL;
209 Вызывает IREE_RETURN_IF_ERROR(iree_allocator_malloc(allocator, sizeof(*child_state), (void**)&child_state))
212 Вызывает memcpy(child_state, parent_state, sizeof(*child_state))
214 Записывает в child_state->allocator значение allocator
215 Записывает в *out_child_state значение (iree_vm_module_state_t*)child_state
216 Возвращает iree_ok_status()
```

<a id="sym-283194"></a>

## module_b_resolve_import

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 220 · function

```
iree_status_t IREE_API_PTR module_b_resolve_import(void * self,iree_vm_module_state_t * module_state,iree_host_size_t ordinal,const iree_vm_function_t * function,const iree_vm_function_signature_t * signature)
```

AST · строки 220–227

```
224 Объявляет — module_b_state_t* state = (module_b_state_t*)module_state;
225 Записывает в state->imports[ordinal] значение *function
226 Возвращает iree_ok_status()
```

<a id="sym-283195"></a>

## module_b_entry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 235 · function

```
iree_status_t module_b_entry(iree_vm_stack_t * stack,module_b_t * module,module_b_state_t * module_state,int32_t arg0,int32_t * out_ret0)
```

AST · строки 235–256

```
239 Вызывает assert(module->types[0])
242 Вызывает IREE_RETURN_IF_ERROR( call_import_i32_i32(stack, &module_state->imports[0], arg0, &arg0))
247 Обновляет module_state->counter операцией += с arg0
248 Объявляет — int32_t ret0 = module_state->counter;
251 Вызывает IREE_RETURN_IF_ERROR( call_import_i32_i32(stack, &module_state->imports[1], ret0, &ret0))
254 Записывает в *out_ret0 значение ret0
255 Возвращает iree_ok_status()
```

<a id="sym-283196"></a>

## IREE_ARRAYSIZE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 280 · prototype

```
static_assert (==IREE_ARRAYSIZE (module_b_exports_),"function pointer table must be 1:1 with exports") IREE_ARRAYSIZE(module_b_funcs_)
```

[Одноимённые определения макроса](macros.md#macro-696)

<a id="sym-283197"></a>

## module_b_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 298 · function

```
iree_status_t module_b_create(iree_vm_instance_t * instance,iree_allocator_t allocator,iree_vm_module_t ** out_module)
```

AST · строки 298–337

```
302 Объявляет — module_b_t* module = NULL;
303 Вызывает IREE_RETURN_IF_ERROR( iree_allocator_malloc(allocator, sizeof(*module), (void**)&module))
305 Вызывает memset(module, 0, sizeof(*module))
306 Записывает в module->allocator значение allocator
313 Записывает в module->types[0] значение iree_vm_instance_lookup_type( instance, iree_make_cstring_view("vm.buffer"))
315 Если (!module->types[0])
316   Вызывает iree_allocator_free(allocator, module)
317   Возвращает iree_make_status( IREE_STATUS_NOT_FOUND, "required type vm.buffer not registered with the type system")
324 Объявляет — iree_vm_module_t interface;
325 Объявляет — iree_status_t status = iree_vm_module_initialize(&interface, module);
326 Если (!iree_status_is_ok(status))
327   Вызывает iree_allocator_free(allocator, module)
328   Возвращает status
330 Записывает в interface.destroy значение module_b_destroy
331 Записывает в interface.alloc_state значение module_b_alloc_state
332 Записывает в interface.free_state значение module_b_free_state
333 Записывает в interface.fork_state значение module_b_fork_state
334 Записывает в interface.resolve_import значение module_b_resolve_import
335 Возвращает iree_vm_native_module_create(&interface, &module_b_descriptor_, instance, allocator, out_module)
```

<a id="sym-283198"></a>

## module_c_align_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 355 · function

```
void IREE_API_PTR module_c_align_destroy(void * self)
```

AST · строки 355–358

```
356 Объявляет — module_c_align_t* module = (module_c_align_t*)self;
357 Вызывает iree_allocator_free(module->allocator, module)
```

<a id="sym-283199"></a>

## module_c_align_alloc_state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 361 · function

```
iree_status_t IREE_API_PTR module_c_align_alloc_state(void * self,iree_allocator_t allocator,iree_vm_module_state_t ** out_module_state)
```

AST · строки 361–370

```
363 Объявляет — module_c_align_state_t* state = NULL;
364 Вызывает IREE_RETURN_IF_ERROR( iree_allocator_malloc(allocator, sizeof(*state), (void**)&state))
366 Вызывает memset(state, 0, sizeof(*state))
367 Записывает в state->allocator значение allocator
368 Записывает в *out_module_state значение (iree_vm_module_state_t*)state
369 Возвращает iree_ok_status()
```

<a id="sym-283200"></a>

## module_c_align_free_state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 373 · function

```
void IREE_API_PTR module_c_align_free_state(void * self,iree_vm_module_state_t * module_state)
```

AST · строки 373–376

```
374 Объявляет — module_c_align_state_t* state = (module_c_align_state_t*)module_state;
375 Вызывает iree_allocator_free(state->allocator, state)
```

<a id="sym-283201"></a>

## IREE_VM_ABI_EXPORT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 379 · function

```
IREE_VM_ABI_EXPORT(module_c_align_entry,module_c_align_state_t,i,i)
```

AST · строки 379–383

```
380 Обновляет state->counter операцией += с args->i0 + 1
381 Записывает в rets->i0 значение state->counter - 1
382 Возвращает iree_ok_status()
```

<a id="sym-283202"></a>

## IREE_VM_ABI_EXPORT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 386 · function

```
IREE_VM_ABI_EXPORT(module_c_align_mixed_i32_ref,module_c_align_state_t,ir,i)
```

AST · строки 386–394

```
388 Объявляет — iree_host_size_t buf_len = iree_vm_ref_is_null(&args->r1) ? 0 : iree_vm_buffer_length((iree_vm_buffer_t*)args->r1.ptr);
392 Записывает в rets->i0 значение args->i0 + (int32_t)buf_len
393 Возвращает iree_ok_status()
```

<a id="sym-283203"></a>

## IREE_VM_ABI_EXPORT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 397 · function

```
IREE_VM_ABI_EXPORT(module_c_align_mixed_ref_i32_ref,module_c_align_state_t,rir,i)
```

AST · строки 397–409

```
399 Объявляет — iree_host_size_t len1 = iree_vm_ref_is_null(&args->r0) ? 0 : iree_vm_buffer_length((iree_vm_buffer_t*)args->r0.ptr);
403 Объявляет — iree_host_size_t len2 = iree_vm_ref_is_null(&args->r2) ? 0 : iree_vm_buffer_length((iree_vm_buffer_t*)args->r2.ptr);
407 Записывает в rets->i0 значение (int32_t)len1 + args->i1 + (int32_t)len2
408 Возвращает iree_ok_status()
```

<a id="sym-283204"></a>

## IREE_VM_ABI_EXPORT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 412 · function

```
IREE_VM_ABI_EXPORT(module_c_align_mixed_i32_i64,module_c_align_state_t,iI,I)
```

AST · строки 412–416

```
414 Записывает в rets->i0 значение args->i0 + args->i1
415 Возвращает iree_ok_status()
```

<a id="sym-283205"></a>

## IREE_VM_ABI_EXPORT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 419 · function

```
IREE_VM_ABI_EXPORT(module_c_align_mixed_i32x3_ref,module_c_align_state_t,iiir,i)
```

AST · строки 419–427

```
421 Объявляет — iree_host_size_t buf_len = iree_vm_ref_is_null(&args->r3) ? 0 : iree_vm_buffer_length((iree_vm_buffer_t*)args->r3.ptr);
425 Записывает в rets->i0 значение args->i0 + args->i1 + args->i2 + (int32_t)buf_len
426 Возвращает iree_ok_status()
```

<a id="sym-283206"></a>

## IREE_VM_ABI_EXPORT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 430 · function

```
IREE_VM_ABI_EXPORT(module_c_align_mixed_i64_i32,module_c_align_state_t,Ii,i)
```

AST · строки 430–434

```
432 Записывает в rets->i0 значение (int32_t)args->i0 + args->i1
433 Возвращает iree_ok_status()
```

<a id="sym-283207"></a>

## IREE_VM_ABI_EXPORT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 437 · function

```
IREE_VM_ABI_EXPORT(module_c_align_mixed_i32_i64_i32,module_c_align_state_t,iIi,I)
```

AST · строки 437–441

```
439 Записывает в rets->i0 значение args->i0 + args->i1 + args->i2
440 Возвращает iree_ok_status()
```

<a id="sym-283208"></a>

## IREE_ARRAYSIZE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 471 · prototype

```
static_assert (==IREE_ARRAYSIZE (module_c_align_exports_),"function pointer table must be 1:1 with exports") IREE_ARRAYSIZE(module_c_align_funcs_)
```

[Одноимённые определения макроса](macros.md#macro-696)

<a id="sym-283209"></a>

## module_c_align_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 490 · function

```
iree_status_t module_c_align_create(iree_vm_instance_t * instance,iree_allocator_t allocator,iree_vm_module_t ** out_module)
```

AST · строки 490–510

```
493 Объявляет — module_c_align_t* module = NULL;
494 Вызывает IREE_RETURN_IF_ERROR( iree_allocator_malloc(allocator, sizeof(*module), (void**)&module))
496 Вызывает memset(module, 0, sizeof(*module))
497 Записывает в module->allocator значение allocator
499 Объявляет — iree_vm_module_t interface;
500 Объявляет — iree_status_t status = iree_vm_module_initialize(&interface, module);
501 Если (!iree_status_is_ok(status))
502   Вызывает iree_allocator_free(allocator, module)
503   Возвращает status
505 Записывает в interface.destroy значение module_c_align_destroy
506 Записывает в interface.alloc_state значение module_c_align_alloc_state
507 Записывает в interface.free_state значение module_c_align_free_state
508 Возвращает iree_vm_native_module_create(&interface, &module_c_align_descriptor_, instance, allocator, out_module)
```

<a id="sym-283210"></a>

## __anonffe433140311::ModuleCppState::Entry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 525 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::Entry(int32_t arg0)
```

AST · строки 525–528

```
526 Обновляет counter операцией += с arg0 + 1
527 Возвращает counter - 1
```

<a id="sym-283211"></a>

## __anonffe433140311::ModuleCppState::MixedI32Ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 531 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::MixedI32Ref(int32_t arg0,iree::vm::ref<iree_vm_buffer_t> buf)
```

AST · строки 531–536

```
534 Объявляет — iree_host_size_t buf_len = buf ? iree_vm_buffer_length(buf.get()) : 0;
535 Возвращает arg0 + static_cast<int32_t>(buf_len)
```

<a id="sym-283212"></a>

## __anonffe433140311::ModuleCppState::MixedRefI32Ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 539 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::MixedRefI32Ref(iree::vm::ref<iree_vm_buffer_t> buf1,int32_t arg0,iree::vm::ref<iree_vm_buffer_t> buf2)
```

AST · строки 539–545

```
542 Объявляет — iree_host_size_t len1 = buf1 ? iree_vm_buffer_length(buf1.get()) : 0;
543 Объявляет — iree_host_size_t len2 = buf2 ? iree_vm_buffer_length(buf2.get()) : 0;
544 Возвращает static_cast<int32_t>(len1) + arg0 + static_cast<int32_t>(len2)
```

<a id="sym-283213"></a>

## __anonffe433140311::ModuleCppState::MixedI32I64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 548 · function

```
iree::StatusOr<int64_t> __anonffe433140311::ModuleCppState::MixedI32I64(int32_t a,int64_t b)
```

AST · строки 548–548

```
548 Возвращает a + b
```

<a id="sym-283214"></a>

## __anonffe433140311::ModuleCppState::MixedI32x3Ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 551 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::MixedI32x3Ref(int32_t a,int32_t b,int32_t c,iree::vm::ref<iree_vm_buffer_t> buf)
```

AST · строки 551–555

```
553 Объявляет — iree_host_size_t buf_len = buf ? iree_vm_buffer_length(buf.get()) : 0;
554 Возвращает a + b + c + static_cast<int32_t>(buf_len)
```

<a id="sym-283215"></a>

## __anonffe433140311::ModuleCppState::MixedI64I32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 558 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::MixedI64I32(int64_t a,int32_t b)
```

AST · строки 558–560

```
559 Возвращает static_cast<int32_t>(a) + b
```

<a id="sym-283216"></a>

## __anonffe433140311::ModuleCppState::MixedI32I64I32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 563 · function

```
iree::StatusOr<int64_t> __anonffe433140311::ModuleCppState::MixedI32I64I32(int32_t a,int64_t b,int32_t c)
```

AST · строки 563–565

```
564 Возвращает a + b + c
```

<a id="sym-283217"></a>

## __anonffe433140311::ModuleCppState::BorrowedI32Ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 574 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::BorrowedI32Ref(int32_t arg0,iree_vm_buffer_t * buf)
```

AST · строки 574–577

```
575 Объявляет — iree_host_size_t buf_len = buf ? iree_vm_buffer_length(buf) : 0;
576 Возвращает arg0 + static_cast<int32_t>(buf_len)
```

<a id="sym-283218"></a>

## __anonffe433140311::ModuleCppState::BorrowedI32x2Ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 580 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::BorrowedI32x2Ref(int32_t a,int32_t b,iree_vm_buffer_t * buf)
```

AST · строки 580–584

```
582 Объявляет — iree_host_size_t buf_len = buf ? iree_vm_buffer_length(buf) : 0;
583 Возвращает a + b + static_cast<int32_t>(buf_len)
```

<a id="sym-283219"></a>

## __anonffe433140311::ModuleCppState::BorrowedI32x3Ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 588 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::BorrowedI32x3Ref(int32_t a,int32_t b,int32_t c,iree_vm_buffer_t * buf)
```

AST · строки 588–592

```
590 Объявляет — iree_host_size_t buf_len = buf ? iree_vm_buffer_length(buf) : 0;
591 Возвращает a + b + c + static_cast<int32_t>(buf_len)
```

<a id="sym-283220"></a>

## __anonffe433140311::ModuleCppState::BorrowedI32x4Ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 596 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::BorrowedI32x4Ref(int32_t a,int32_t b,int32_t c,int32_t d,iree_vm_buffer_t * buf)
```

AST · строки 596–600

```
598 Объявляет — iree_host_size_t buf_len = buf ? iree_vm_buffer_length(buf) : 0;
599 Возвращает a + b + c + d + static_cast<int32_t>(buf_len)
```

<a id="sym-283221"></a>

## __anonffe433140311::ModuleCppState::BorrowedI32x5Ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 603 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::BorrowedI32x5Ref(int32_t a,int32_t b,int32_t c,int32_t d,int32_t e,iree_vm_buffer_t * buf)
```

AST · строки 603–608

```
606 Объявляет — iree_host_size_t buf_len = buf ? iree_vm_buffer_length(buf) : 0;
607 Возвращает a + b + c + d + e + static_cast<int32_t>(buf_len)
```

<a id="sym-283222"></a>

## __anonffe433140311::ModuleCppState::BorrowedRefI32Ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 611 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::BorrowedRefI32Ref(iree_vm_buffer_t * buf1,int32_t arg0,iree_vm_buffer_t * buf2)
```

AST · строки 611–617

```
614 Объявляет — iree_host_size_t len1 = buf1 ? iree_vm_buffer_length(buf1) : 0;
615 Объявляет — iree_host_size_t len2 = buf2 ? iree_vm_buffer_length(buf2) : 0;
616 Возвращает static_cast<int32_t>(len1) + arg0 + static_cast<int32_t>(len2)
```

<a id="sym-283223"></a>

## __anonffe433140311::ModuleCppState::BorrowedRefRef

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 620 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::BorrowedRefRef(iree_vm_buffer_t * buf1,iree_vm_buffer_t * buf2)
```

AST · строки 620–625

```
622 Объявляет — iree_host_size_t len1 = buf1 ? iree_vm_buffer_length(buf1) : 0;
623 Объявляет — iree_host_size_t len2 = buf2 ? iree_vm_buffer_length(buf2) : 0;
624 Возвращает static_cast<int32_t>(len1) + static_cast<int32_t>(len2)
```

<a id="sym-283224"></a>

## __anonffe433140311::ModuleCppState::BorrowedI64Ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 628 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::BorrowedI64Ref(int64_t a,iree_vm_buffer_t * buf)
```

AST · строки 628–631

```
629 Объявляет — iree_host_size_t buf_len = buf ? iree_vm_buffer_length(buf) : 0;
630 Возвращает static_cast<int32_t>(a) + static_cast<int32_t>(buf_len)
```

<a id="sym-283225"></a>

## __anonffe433140311::ModuleCppState::BorrowedI32I64Ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 634 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::BorrowedI32I64Ref(int32_t a,int64_t b,iree_vm_buffer_t * buf)
```

AST · строки 634–638

```
636 Объявляет — iree_host_size_t buf_len = buf ? iree_vm_buffer_length(buf) : 0;
637 Возвращает a + static_cast<int32_t>(b) + static_cast<int32_t>(buf_len)
```

<a id="sym-283226"></a>

## __anonffe433140311::ModuleCppState::BorrowedRefI64Ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 641 · function

```
iree::StatusOr<int32_t> __anonffe433140311::ModuleCppState::BorrowedRefI64Ref(iree_vm_buffer_t * buf1,int64_t a,iree_vm_buffer_t * buf2)
```

AST · строки 641–647

```
643 Объявляет — iree_host_size_t len1 = buf1 ? iree_vm_buffer_length(buf1) : 0;
644 Объявляет — iree_host_size_t len2 = buf2 ? iree_vm_buffer_length(buf2) : 0;
645 Возвращает static_cast<int32_t>(len1) + static_cast<int32_t>(a) + static_cast<int32_t>(len2)
```

<a id="sym-283227"></a>

## __anonffe433140311::ModuleCpp::CreateState

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 690 · function

```
iree::StatusOr<std::unique_ptr<ModuleCppState>> __anonffe433140311::ModuleCpp::CreateState(iree_allocator_t allocator)
```

AST · строки 690–693

```
692 Возвращает std::make_unique<ModuleCppState>()
```

<a id="sym-283228"></a>

## __anonffe433140311::ModuleCpp::ForkState

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 695 · function

```
iree::StatusOr<std::unique_ptr<ModuleCppState>> __anonffe433140311::ModuleCpp::ForkState(ModuleCppState * parent_state,iree_allocator_t allocator)
```

AST · строки 695–700

```
697 Объявляет — auto child_state = std::make_unique<ModuleCppState>();
698 Записывает в child_state->counter значение parent_state->counter
699 Возвращает child_state
```

<a id="sym-283229"></a>

## module_cpp_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/native_module_test.h, строка 705 · function

```
iree_status_t module_cpp_create(iree_vm_instance_t * instance,iree_allocator_t allocator,iree_vm_module_t ** out_module)
```

AST · строки 705–714

```
708 Объявляет — auto module = std::make_unique<ModuleCpp>( "module_cpp", /*version=*/0, instance, allocator, iree::span<const iree::vm::NativeFunction<ModuleCppState>>{ kModuleCppFunctions});
712 Записывает в *out_module значение module.release()->interface()
713 Возвращает iree_ok_status()
```

<a id="sym-283230"></a>

## vm_ext_i8i32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 27 · prototype

```
int32_t vm_ext_i8i32u(int32_t)
```

[Разбор связанной реализации](symbols-0284.md#sym-283273)

<a id="sym-283231"></a>

## vm_ext_i8i32s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 28 · prototype

```
int32_t vm_ext_i8i32s(int32_t)
```

[Разбор связанной реализации](symbols-0284.md#sym-283272)

<a id="sym-283232"></a>

## vm_ext_i16i32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 29 · prototype

```
int32_t vm_ext_i16i32u(int32_t)
```

[Разбор связанной реализации](symbols-0284.md#sym-283275)

<a id="sym-283233"></a>

## vm_ext_i16i32s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 30 · prototype

```
int32_t vm_ext_i16i32s(int32_t)
```

[Разбор связанной реализации](symbols-0284.md#sym-283274)

<a id="sym-283234"></a>

## vm_global_load_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 36 · function

```
int32_t vm_global_load_i32(uint8_t * base,uint32_t byte_offset)
```

AST · строки 36–39

```
37 Объявляет — const int32_t* global_ptr = (const int32_t*)(base + byte_offset);
38 Возвращает *global_ptr
```

<a id="sym-283235"></a>

## vm_global_store_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 41 · function

```
void vm_global_store_i32(uint8_t * base,uint32_t byte_offset,int32_t value)
```

AST · строки 41–45

```
43 Объявляет — int32_t* global_ptr = (int32_t*)(base + byte_offset);
44 Записывает в *global_ptr значение value
```

<a id="sym-283236"></a>

## vm_buffer_compare

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 51 · function

```
iree_status_t vm_buffer_compare(const iree_vm_buffer_t * lhs_buffer,iree_host_size_t lhs_offset,const iree_vm_buffer_t * rhs_buffer,iree_host_size_t rhs_offset,iree_host_size_t length,int32_t * result)
```

AST · строки 51–60

```
55 Объявляет — bool bool_result = false;
56 Вызывает IREE_RETURN_IF_ERROR(iree_vm_buffer_compare_bytes( lhs_buffer, lhs_offset, rhs_buffer, rhs_offset, length, &bool_result))
58 Записывает в *result значение bool_result ? 1 : 0
59 Возвращает iree_ok_status()
```

<a id="sym-283237"></a>

## vm_buffer_fill_i8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 76 · function

```
iree_status_t vm_buffer_fill_i8(iree_vm_buffer_t * buffer,iree_host_size_t offset,iree_host_size_t length,uint8_t value)
```

AST · строки 76–82

```
80 Вызывает vm_buffer_fill_i8_inline(buffer, offset, length, value)
81 Возвращает iree_ok_status()
```

<a id="sym-283238"></a>

## vm_buffer_fill_i16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 87 · function

```
iree_status_t vm_buffer_fill_i16(iree_vm_buffer_t * buffer,iree_host_size_t offset,iree_host_size_t length,uint16_t value)
```

AST · строки 87–93

```
91 Вызывает vm_buffer_fill_i16_inline(buffer, offset, length, value)
92 Возвращает iree_ok_status()
```

<a id="sym-283239"></a>

## vm_buffer_fill_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 98 · function

```
iree_status_t vm_buffer_fill_i32(iree_vm_buffer_t * buffer,iree_host_size_t offset,iree_host_size_t length,uint32_t value)
```

AST · строки 98–104

```
102 Вызывает vm_buffer_fill_i32_inline(buffer, offset, length, value)
103 Возвращает iree_ok_status()
```

<a id="sym-283240"></a>

## vm_buffer_fill_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 109 · function

```
iree_status_t vm_buffer_fill_i64(iree_vm_buffer_t * buffer,iree_host_size_t offset,iree_host_size_t length,uint64_t value)
```

AST · строки 109–115

```
113 Вызывает vm_buffer_fill_i64_inline(buffer, offset, length, value)
114 Возвращает iree_ok_status()
```

<a id="sym-283241"></a>

## vm_buffer_load_i8u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 121 · function

```
iree_status_t vm_buffer_load_i8u(iree_vm_buffer_t * buffer,iree_host_size_t offset,int32_t * result)
```

AST · строки 121–126

```
124 Вызывает vm_buffer_load_i8u_inline(buffer, offset, result)
125 Возвращает iree_ok_status()
```

<a id="sym-283242"></a>

## vm_buffer_load_i8s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 132 · function

```
iree_status_t vm_buffer_load_i8s(iree_vm_buffer_t * buffer,iree_host_size_t offset,int32_t * result)
```

AST · строки 132–137

```
135 Вызывает vm_buffer_load_i8s_inline(buffer, offset, result)
136 Возвращает iree_ok_status()
```

<a id="sym-283243"></a>

## vm_buffer_load_i16u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 143 · function

```
iree_status_t vm_buffer_load_i16u(iree_vm_buffer_t * buffer,iree_host_size_t offset,int32_t * result)
```

AST · строки 143–148

```
146 Вызывает vm_buffer_load_i16u_inline(buffer, offset, result)
147 Возвращает iree_ok_status()
```

<a id="sym-283244"></a>

## vm_buffer_load_i16s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 154 · function

```
iree_status_t vm_buffer_load_i16s(iree_vm_buffer_t * buffer,iree_host_size_t offset,int32_t * result)
```

AST · строки 154–159

```
157 Вызывает vm_buffer_load_i16s_inline(buffer, offset, result)
158 Возвращает iree_ok_status()
```

<a id="sym-283245"></a>

## vm_buffer_load_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 165 · function

```
iree_status_t vm_buffer_load_i32(iree_vm_buffer_t * buffer,iree_host_size_t offset,int32_t * result)
```

AST · строки 165–170

```
168 Вызывает vm_buffer_load_i32_inline(buffer, offset, result)
169 Возвращает iree_ok_status()
```

<a id="sym-283246"></a>

## vm_buffer_load_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 176 · function

```
iree_status_t vm_buffer_load_i64(iree_vm_buffer_t * buffer,iree_host_size_t offset,int64_t * result)
```

AST · строки 176–181

```
179 Вызывает vm_buffer_load_i64_inline(buffer, offset, result)
180 Возвращает iree_ok_status()
```

<a id="sym-283247"></a>

## vm_buffer_store_i8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 187 · function

```
iree_status_t vm_buffer_store_i8(iree_vm_buffer_t * buffer,iree_host_size_t offset,uint8_t value)
```

AST · строки 187–192

```
190 Вызывает vm_buffer_store_i8_inline(buffer, offset, value)
191 Возвращает iree_ok_status()
```

<a id="sym-283248"></a>

## vm_buffer_store_i16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 198 · function

```
iree_status_t vm_buffer_store_i16(iree_vm_buffer_t * buffer,iree_host_size_t offset,uint16_t value)
```

AST · строки 198–203

```
201 Вызывает vm_buffer_store_i16_inline(buffer, offset, value)
202 Возвращает iree_ok_status()
```

<a id="sym-283249"></a>

## vm_buffer_store_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 209 · function

```
iree_status_t vm_buffer_store_i32(iree_vm_buffer_t * buffer,iree_host_size_t offset,uint32_t value)
```

AST · строки 209–214

```
212 Вызывает vm_buffer_store_i32_inline(buffer, offset, value)
213 Возвращает iree_ok_status()
```

<a id="sym-283250"></a>

## vm_buffer_store_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 220 · function

```
iree_status_t vm_buffer_store_i64(iree_vm_buffer_t * buffer,iree_host_size_t offset,uint64_t value)
```

AST · строки 220–225

```
223 Вызывает vm_buffer_store_i64_inline(buffer, offset, value)
224 Возвращает iree_ok_status()
```

<a id="sym-283251"></a>

## vm_select_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 231 · function

```
int32_t vm_select_i32(int32_t condition,int32_t true_value,int32_t false_value)
```

Выбирает возвращаемое выражение по условию condition. При истинном условии вычисляется true_value, при ложном — false_value.

AST · строки 231–234

```
233 Возвращает condition ? true_value : false_value
```

<a id="sym-283252"></a>

## vm_add_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 240 · function

```
int32_t vm_add_i32(int32_t lhs,int32_t rhs)
```

AST · строки 240–240

```
240 Возвращает lhs + rhs
```

<a id="sym-283253"></a>

## vm_sub_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 241 · function

```
int32_t vm_sub_i32(int32_t lhs,int32_t rhs)
```

AST · строки 241–241

```
241 Возвращает lhs - rhs
```

<a id="sym-283254"></a>

## vm_mul_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 242 · function

```
int32_t vm_mul_i32(int32_t lhs,int32_t rhs)
```

AST · строки 242–242

```
242 Возвращает lhs * rhs
```

<a id="sym-283255"></a>

## vm_div_i32s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 243 · function

```
int32_t vm_div_i32s(int32_t lhs,int32_t rhs)
```

AST · строки 243–245

```
244 Возвращает lhs / rhs
```

<a id="sym-283256"></a>

## vm_div_i32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 246 · function

```
int32_t vm_div_i32u(int32_t lhs,int32_t rhs)
```

AST · строки 246–248

```
247 Возвращает (int32_t)(((uint32_t)lhs) / ((uint32_t)rhs))
```

<a id="sym-283257"></a>

## vm_rem_i32s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 249 · function

```
int32_t vm_rem_i32s(int32_t lhs,int32_t rhs)
```

AST · строки 249–251

```
250 Возвращает lhs % rhs
```

<a id="sym-283258"></a>

## vm_rem_i32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 252 · function

```
int32_t vm_rem_i32u(int32_t lhs,int32_t rhs)
```

AST · строки 252–254

```
253 Возвращает (int32_t)(((uint32_t)lhs) % ((uint32_t)rhs))
```

<a id="sym-283259"></a>

## vm_fma_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 255 · function

```
int32_t vm_fma_i32(int32_t a,int32_t b,int32_t c)
```

AST · строки 255–257

```
256 Возвращает a * b + c
```

<a id="sym-283260"></a>

## vm_abs_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 258 · function

```
int32_t vm_abs_i32(int32_t operand)
```

Возвращает результат abs с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает abs(operand)
```

<a id="sym-283261"></a>

## vm_min_i32s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 259 · function

```
int32_t vm_min_i32s(int32_t lhs,int32_t rhs)
```

AST · строки 259–261

```
260 Возвращает rhs < lhs ? rhs : lhs
```

<a id="sym-283262"></a>

## vm_min_i32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 262 · function

```
int32_t vm_min_i32u(int32_t lhs,int32_t rhs)
```

AST · строки 262–264

```
263 Возвращает (uint32_t)rhs < (uint32_t)lhs ? rhs : lhs
```

<a id="sym-283263"></a>

## vm_max_i32s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 265 · function

```
int32_t vm_max_i32s(int32_t lhs,int32_t rhs)
```

AST · строки 265–267

```
266 Возвращает lhs < rhs ? rhs : lhs
```

<a id="sym-283264"></a>

## vm_max_i32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 268 · function

```
int32_t vm_max_i32u(int32_t lhs,int32_t rhs)
```

AST · строки 268–270

```
269 Возвращает (uint32_t)lhs < (uint32_t)rhs ? rhs : lhs
```

<a id="sym-283265"></a>

## vm_not_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 271 · function

```
int32_t vm_not_i32(int32_t operand)
```

AST · строки 271–273

```
272 Возвращает (int32_t)(~((uint32_t)operand))
```

<a id="sym-283266"></a>

## vm_and_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 274 · function

```
int32_t vm_and_i32(int32_t lhs,int32_t rhs)
```

AST · строки 274–274

```
274 Возвращает lhs & rhs
```

<a id="sym-283267"></a>

## vm_or_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 275 · function

```
int32_t vm_or_i32(int32_t lhs,int32_t rhs)
```

AST · строки 275–275

```
275 Возвращает lhs | rhs
```

<a id="sym-283268"></a>

## vm_xor_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 276 · function

```
int32_t vm_xor_i32(int32_t lhs,int32_t rhs)
```

AST · строки 276–276

```
276 Возвращает lhs ^ rhs
```

<a id="sym-283269"></a>

## vm_ctlz_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 277 · function

```
int32_t vm_ctlz_i32(int32_t operand)
```

AST · строки 277–279

```
278 Возвращает (int32_t)iree_math_count_leading_zeros_u32((uint32_t)operand)
```

<a id="sym-283270"></a>

## vm_trunc_i32i8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 285 · function

```
int32_t vm_trunc_i32i8(int32_t operand)
```

AST · строки 285–287

```
286 Возвращает (uint8_t)((uint32_t)operand)
```

<a id="sym-283271"></a>

## vm_trunc_i32i16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 288 · function

```
int32_t vm_trunc_i32i16(int32_t operand)
```

AST · строки 288–290

```
289 Возвращает (uint16_t)((uint32_t)operand)
```

<a id="sym-283272"></a>

## vm_ext_i8i32s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 291 · function

```
int32_t vm_ext_i8i32s(int32_t operand)
```

AST · строки 291–293

```
292 Возвращает (int32_t)((int8_t)operand)
```

<a id="sym-283273"></a>

## vm_ext_i8i32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 294 · function

```
int32_t vm_ext_i8i32u(int32_t operand)
```

AST · строки 294–296

```
295 Возвращает (uint32_t)((uint8_t)operand)
```

<a id="sym-283274"></a>

## vm_ext_i16i32s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 297 · function

```
int32_t vm_ext_i16i32s(int32_t operand)
```

AST · строки 297–299

```
298 Возвращает (int32_t)((int16_t)operand)
```

<a id="sym-283275"></a>

## vm_ext_i16i32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 300 · function

```
int32_t vm_ext_i16i32u(int32_t operand)
```

AST · строки 300–302

```
301 Возвращает (uint32_t)((uint16_t)operand)
```

<a id="sym-283276"></a>

## vm_shl_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 308 · function

```
int32_t vm_shl_i32(int32_t operand,int32_t amount)
```

AST · строки 308–311

```
309 Обновляет amount операцией &= с 0x1F
310 Возвращает (int32_t)(operand << amount)
```

<a id="sym-283277"></a>

## vm_shr_i32s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 312 · function

```
int32_t vm_shr_i32s(int32_t operand,int32_t amount)
```

AST · строки 312–315

```
313 Обновляет amount операцией &= с 0x1F
314 Возвращает (int32_t)(operand >> amount)
```

<a id="sym-283278"></a>

## vm_shr_i32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 316 · function

```
int32_t vm_shr_i32u(int32_t operand,int32_t amount)
```

AST · строки 316–319

```
317 Обновляет amount операцией &= с 0x1F
318 Возвращает (int32_t)(((uint32_t)operand) >> amount)
```

<a id="sym-283279"></a>

## vm_cmp_eq_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 325 · function

```
int32_t vm_cmp_eq_i32(int32_t lhs,int32_t rhs)
```

AST · строки 325–327

```
326 Возвращает (lhs == rhs) ? 1 : 0
```

<a id="sym-283280"></a>

## vm_cmp_ne_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 328 · function

```
int32_t vm_cmp_ne_i32(int32_t lhs,int32_t rhs)
```

AST · строки 328–330

```
329 Возвращает (lhs != rhs) ? 1 : 0
```

<a id="sym-283281"></a>

## vm_cmp_lt_i32s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 331 · function

```
int32_t vm_cmp_lt_i32s(int32_t lhs,int32_t rhs)
```

AST · строки 331–333

```
332 Возвращает (lhs < rhs) ? 1 : 0
```

<a id="sym-283282"></a>

## vm_cmp_lt_i32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 334 · function

```
int32_t vm_cmp_lt_i32u(int32_t lhs,int32_t rhs)
```

AST · строки 334–336

```
335 Возвращает (((uint32_t)lhs) < ((uint32_t)rhs)) ? 1 : 0
```

<a id="sym-283283"></a>

## vm_cmp_nz_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 337 · function

```
int32_t vm_cmp_nz_i32(int32_t operand)
```

AST · строки 337–339

```
338 Возвращает (operand != 0) ? 1 : 0
```

<a id="sym-283284"></a>

## vm_cmp_eq_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 340 · function

```
int32_t vm_cmp_eq_ref(iree_vm_ref_t * lhs,iree_vm_ref_t * rhs)
```

AST · строки 340–342

```
341 Возвращает iree_vm_ref_equal(lhs, rhs) ? 1 : 0
```

<a id="sym-283285"></a>

## vm_cmp_ne_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 343 · function

```
int32_t vm_cmp_ne_ref(iree_vm_ref_t * lhs,iree_vm_ref_t * rhs)
```

AST · строки 343–345

```
344 Возвращает (!iree_vm_ref_equal(lhs, rhs)) ? 1 : 0
```

<a id="sym-283286"></a>

## vm_cmp_nz_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 346 · function

```
int32_t vm_cmp_nz_ref(iree_vm_ref_t * operand)
```

AST · строки 346–348

```
347 Возвращает (operand->ptr != NULL) ? 1 : 0
```

<a id="sym-283287"></a>

## vm_global_load_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 354 · function

```
int64_t vm_global_load_i64(uint8_t * base,uint32_t byte_offset)
```

AST · строки 354–357

```
355 Объявляет — const int64_t* global_ptr = (const int64_t*)(base + byte_offset);
356 Возвращает *global_ptr
```

<a id="sym-283288"></a>

## vm_global_store_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 359 · function

```
void vm_global_store_i64(uint8_t * base,uint32_t byte_offset,int64_t value)
```

AST · строки 359–363

```
361 Объявляет — int64_t* global_ptr = (int64_t*)(base + byte_offset);
362 Записывает в *global_ptr значение value
```

<a id="sym-283289"></a>

## vm_select_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 369 · function

```
int64_t vm_select_i64(int32_t condition,int64_t true_value,int64_t false_value)
```

Выбирает возвращаемое выражение по условию condition. При истинном условии вычисляется true_value, при ложном — false_value.

AST · строки 369–372

```
371 Возвращает condition ? true_value : false_value
```

<a id="sym-283290"></a>

## vm_add_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 378 · function

```
int64_t vm_add_i64(int64_t lhs,int64_t rhs)
```

AST · строки 378–378

```
378 Возвращает lhs + rhs
```

<a id="sym-283291"></a>

## vm_sub_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 379 · function

```
int64_t vm_sub_i64(int64_t lhs,int64_t rhs)
```

AST · строки 379–379

```
379 Возвращает lhs - rhs
```

<a id="sym-283292"></a>

## vm_mul_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 380 · function

```
int64_t vm_mul_i64(int64_t lhs,int64_t rhs)
```

AST · строки 380–380

```
380 Возвращает lhs * rhs
```

<a id="sym-283293"></a>

## vm_div_i64s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 381 · function

```
int64_t vm_div_i64s(int64_t lhs,int64_t rhs)
```

AST · строки 381–383

```
382 Возвращает lhs / rhs
```

<a id="sym-283294"></a>

## vm_div_i64u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 384 · function

```
int64_t vm_div_i64u(int64_t lhs,int64_t rhs)
```

AST · строки 384–386

```
385 Возвращает (int64_t)(((uint64_t)lhs) / ((uint64_t)rhs))
```

<a id="sym-283295"></a>

## vm_rem_i64s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 387 · function

```
int64_t vm_rem_i64s(int64_t lhs,int64_t rhs)
```

AST · строки 387–389

```
388 Возвращает lhs % rhs
```

<a id="sym-283296"></a>

## vm_rem_i64u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 390 · function

```
int64_t vm_rem_i64u(int64_t lhs,int64_t rhs)
```

AST · строки 390–392

```
391 Возвращает (int64_t)(((uint64_t)lhs) % ((uint64_t)rhs))
```

<a id="sym-283297"></a>

## vm_fma_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 393 · function

```
int64_t vm_fma_i64(int64_t a,int64_t b,int64_t c)
```

AST · строки 393–395

```
394 Возвращает a * b + c
```

<a id="sym-283298"></a>

## vm_abs_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 396 · function

```
int64_t vm_abs_i64(int64_t operand)
```

Возвращает результат llabs с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–396

```
396 Возвращает llabs(operand)
```

<a id="sym-283299"></a>

## vm_min_i64s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 397 · function

```
int64_t vm_min_i64s(int64_t lhs,int64_t rhs)
```

AST · строки 397–399

```
398 Возвращает rhs < lhs ? rhs : lhs
```

<a id="sym-283300"></a>

## vm_min_i64u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 400 · function

```
int64_t vm_min_i64u(int64_t lhs,int64_t rhs)
```

AST · строки 400–402

```
401 Возвращает (uint64_t)rhs < (uint64_t)lhs ? rhs : lhs
```

<a id="sym-283301"></a>

## vm_max_i64s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 403 · function

```
int64_t vm_max_i64s(int64_t lhs,int64_t rhs)
```

AST · строки 403–405

```
404 Возвращает lhs < rhs ? rhs : lhs
```

<a id="sym-283302"></a>

## vm_max_i64u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 406 · function

```
int64_t vm_max_i64u(int64_t lhs,int64_t rhs)
```

AST · строки 406–408

```
407 Возвращает (uint64_t)lhs < (uint64_t)rhs ? rhs : lhs
```

<a id="sym-283303"></a>

## vm_not_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 409 · function

```
int64_t vm_not_i64(int64_t operand)
```

AST · строки 409–411

```
410 Возвращает (int64_t)(~((uint64_t)operand))
```

<a id="sym-283304"></a>

## vm_and_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 412 · function

```
int64_t vm_and_i64(int64_t lhs,int64_t rhs)
```

AST · строки 412–412

```
412 Возвращает lhs & rhs
```

<a id="sym-283305"></a>

## vm_or_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 413 · function

```
int64_t vm_or_i64(int64_t lhs,int64_t rhs)
```

AST · строки 413–413

```
413 Возвращает lhs | rhs
```

<a id="sym-283306"></a>

## vm_xor_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 414 · function

```
int64_t vm_xor_i64(int64_t lhs,int64_t rhs)
```

AST · строки 414–414

```
414 Возвращает lhs ^ rhs
```

<a id="sym-283307"></a>

## vm_ctlz_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 415 · function

```
int64_t vm_ctlz_i64(int64_t operand)
```

AST · строки 415–417

```
416 Возвращает (int64_t)iree_math_count_leading_zeros_u64((uint64_t)operand)
```

<a id="sym-283308"></a>

## vm_trunc_i64i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 423 · function

```
int32_t vm_trunc_i64i32(int64_t operand)
```

AST · строки 423–425

```
424 Возвращает (uint32_t)((uint64_t)operand)
```

<a id="sym-283309"></a>

## vm_ext_i32i64s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 426 · function

```
int64_t vm_ext_i32i64s(int32_t operand)
```

AST · строки 426–428

```
427 Возвращает (int64_t)((int32_t)operand)
```

<a id="sym-283310"></a>

## vm_ext_i32i64u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 429 · function

```
int64_t vm_ext_i32i64u(int32_t operand)
```

AST · строки 429–431

```
430 Возвращает (uint64_t)((uint32_t)operand)
```

<a id="sym-283311"></a>

## vm_shl_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 437 · function

```
int64_t vm_shl_i64(int64_t operand,int32_t amount)
```

AST · строки 437–440

```
438 Обновляет amount операцией &= с 0x3F
439 Возвращает (int64_t)(operand << amount)
```

<a id="sym-283312"></a>

## vm_shr_i64s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 441 · function

```
int64_t vm_shr_i64s(int64_t operand,int32_t amount)
```

AST · строки 441–444

```
442 Обновляет amount операцией &= с 0x3F
443 Возвращает (int64_t)(operand >> amount)
```

<a id="sym-283313"></a>

## vm_shr_i64u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 445 · function

```
int64_t vm_shr_i64u(int64_t operand,int32_t amount)
```

AST · строки 445–448

```
446 Обновляет amount операцией &= с 0x3F
447 Возвращает (int64_t)(((uint64_t)operand) >> amount)
```

<a id="sym-283314"></a>

## vm_cmp_eq_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 454 · function

```
int32_t vm_cmp_eq_i64(int64_t lhs,int64_t rhs)
```

AST · строки 454–456

```
455 Возвращает (lhs == rhs) ? 1 : 0
```

<a id="sym-283315"></a>

## vm_cmp_ne_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 457 · function

```
int32_t vm_cmp_ne_i64(int64_t lhs,int64_t rhs)
```

AST · строки 457–459

```
458 Возвращает (lhs != rhs) ? 1 : 0
```

<a id="sym-283316"></a>

## vm_cmp_lt_i64s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 460 · function

```
int32_t vm_cmp_lt_i64s(int64_t lhs,int64_t rhs)
```

AST · строки 460–462

```
461 Возвращает (lhs < rhs) ? 1 : 0
```

<a id="sym-283317"></a>

## vm_cmp_lt_i64u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 463 · function

```
int32_t vm_cmp_lt_i64u(int64_t lhs,int64_t rhs)
```

AST · строки 463–465

```
464 Возвращает (((uint64_t)lhs) < ((uint64_t)rhs)) ? 1 : 0
```

<a id="sym-283318"></a>

## vm_cmp_nz_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 466 · function

```
int32_t vm_cmp_nz_i64(int64_t operand)
```

AST · строки 466–468

```
467 Возвращает (operand != 0) ? 1 : 0
```

<a id="sym-283319"></a>

## vm_global_load_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 474 · function

```
float vm_global_load_f32(uint8_t * base,uint32_t byte_offset)
```

AST · строки 474–477

```
475 Объявляет — const float* global_ptr = (const float*)(base + byte_offset);
476 Возвращает *global_ptr
```

<a id="sym-283320"></a>

## vm_global_store_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 479 · function

```
void vm_global_store_f32(uint8_t * base,uint32_t byte_offset,float value)
```

AST · строки 479–483

```
481 Объявляет — float* global_ptr = (float*)(base + byte_offset);
482 Записывает в *global_ptr значение value
```

<a id="sym-283321"></a>

## vm_buffer_fill_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 492 · function

```
iree_status_t vm_buffer_fill_f32(iree_vm_buffer_t * buffer,iree_host_size_t offset,iree_host_size_t length,float value)
```

AST · строки 492–498

```
496 Вызывает vm_buffer_fill_f32_inline(buffer, offset, length, value)
497 Возвращает iree_ok_status()
```

<a id="sym-283322"></a>

## vm_buffer_load_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 504 · function

```
iree_status_t vm_buffer_load_f32(iree_vm_buffer_t * buffer,iree_host_size_t offset,float * result)
```

AST · строки 504–509

```
507 Вызывает vm_buffer_load_f32_inline(buffer, offset, result)
508 Возвращает iree_ok_status()
```

<a id="sym-283323"></a>

## vm_buffer_store_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 515 · function

```
iree_status_t vm_buffer_store_f32(iree_vm_buffer_t * buffer,iree_host_size_t offset,float value)
```

AST · строки 515–520

```
518 Вызывает vm_buffer_store_f32_inline(buffer, offset, value)
519 Возвращает iree_ok_status()
```

<a id="sym-283324"></a>

## vm_select_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 526 · function

```
float vm_select_f32(int32_t condition,float true_value,float false_value)
```

Выбирает возвращаемое выражение по условию condition. При истинном условии вычисляется true_value, при ложном — false_value.

AST · строки 526–529

```
528 Возвращает condition ? true_value : false_value
```

<a id="sym-283325"></a>

## vm_add_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 535 · function

```
float vm_add_f32(float lhs,float rhs)
```

AST · строки 535–535

```
535 Возвращает lhs + rhs
```

<a id="sym-283326"></a>

## vm_sub_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 536 · function

```
float vm_sub_f32(float lhs,float rhs)
```

AST · строки 536–536

```
536 Возвращает lhs - rhs
```

<a id="sym-283327"></a>

## vm_mul_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 537 · function

```
float vm_mul_f32(float lhs,float rhs)
```

AST · строки 537–537

```
537 Возвращает lhs * rhs
```

<a id="sym-283328"></a>

## vm_div_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 538 · function

```
float vm_div_f32(float lhs,float rhs)
```

AST · строки 538–538

```
538 Возвращает lhs / rhs
```

<a id="sym-283329"></a>

## vm_rem_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 539 · function

```
float vm_rem_f32(float lhs,float rhs)
```

Возвращает результат remainderf с аргументами lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–541

```
540 Возвращает remainderf(lhs, rhs)
```

<a id="sym-283330"></a>

## vm_fma_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 542 · function

```
float vm_fma_f32(float a,float b,float c)
```

AST · строки 542–548

```
543 Ветка препроцессора — #ifdef FP_FAST_FMAF
544   Возвращает fmaf(a, b, c)
545   Ветка препроцессора — #else
546     Возвращает a * b + c
```

<a id="sym-283331"></a>

## vm_abs_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 549 · function

```
float vm_abs_f32(float operand)
```

Возвращает результат fabsf с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–549

```
549 Возвращает fabsf(operand)
```

<a id="sym-283332"></a>

## vm_neg_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 550 · function

```
float vm_neg_f32(float operand)
```

AST · строки 550–550

```
550 Возвращает -operand
```

<a id="sym-283333"></a>

## vm_ceil_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 551 · function

```
float vm_ceil_f32(float operand)
```

Возвращает результат ceilf с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–551

```
551 Возвращает ceilf(operand)
```

<a id="sym-283334"></a>

## vm_floor_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 552 · function

```
float vm_floor_f32(float operand)
```

Возвращает результат floorf с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–552

```
552 Возвращает floorf(operand)
```

<a id="sym-283335"></a>

## vm_round_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 553 · function

```
float vm_round_f32(float operand)
```

Возвращает результат roundf с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–553

```
553 Возвращает roundf(operand)
```

<a id="sym-283336"></a>

## vm_round_f32_even

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 554 · function

```
float vm_round_f32_even(float operand)
```

AST · строки 554–570

```
555 Ветка препроцессора — #if __STC_VERSION__ >= 202300L // C23
556   Возвращает roundevenf(operand)
557   Ветка препроцессора — #else
558     Объявляет — float rounded = roundf(operand);
559     Если (fabsf(operand - rounded) == 0.5f)
560       Если (fmodf(rounded, 2.0f) != 0)
561         Если (rounded > 0.0f)
562           Обновляет rounded операцией -= с 1.0f
563         Иначе
564           Обновляет rounded операцией += с 1.0f
568     Возвращает rounded
```

<a id="sym-283337"></a>

## vm_min_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 571 · function

```
float vm_min_f32(float lhs,float rhs)
```

AST · строки 571–573

```
572 Возвращает rhs < lhs ? rhs : lhs
```

<a id="sym-283338"></a>

## vm_max_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 574 · function

```
float vm_max_f32(float lhs,float rhs)
```

AST · строки 574–576

```
575 Возвращает lhs < rhs ? rhs : lhs
```

<a id="sym-283339"></a>

## vm_atan_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 578 · function

```
float vm_atan_f32(float operand)
```

Возвращает результат atanf с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–578

```
578 Возвращает atanf(operand)
```

<a id="sym-283340"></a>

## vm_atan2_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 579 · function

```
float vm_atan2_f32(float y,float x)
```

Возвращает результат atan2f с аргументами y, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–579

```
579 Возвращает atan2f(y, x)
```

<a id="sym-283341"></a>

## vm_cos_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 580 · function

```
float vm_cos_f32(float operand)
```

Возвращает результат cosf с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–580

```
580 Возвращает cosf(operand)
```

<a id="sym-283342"></a>

## vm_sin_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 581 · function

```
float vm_sin_f32(float operand)
```

Возвращает результат sinf с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–581

```
581 Возвращает sinf(operand)
```

<a id="sym-283343"></a>

## vm_exp_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 582 · function

```
float vm_exp_f32(float operand)
```

Возвращает результат expf с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–582

```
582 Возвращает expf(operand)
```

<a id="sym-283344"></a>

## vm_exp2_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 583 · function

```
float vm_exp2_f32(float operand)
```

Возвращает результат exp2f с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–583

```
583 Возвращает exp2f(operand)
```

<a id="sym-283345"></a>

## vm_expm1_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 584 · function

```
float vm_expm1_f32(float operand)
```

Возвращает результат expm1f с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–584

```
584 Возвращает expm1f(operand)
```

<a id="sym-283346"></a>

## vm_log_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 585 · function

```
float vm_log_f32(float operand)
```

Возвращает результат logf с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–585

```
585 Возвращает logf(operand)
```

<a id="sym-283347"></a>

## vm_log10_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 586 · function

```
float vm_log10_f32(float operand)
```

Возвращает результат log10f с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–586

```
586 Возвращает log10f(operand)
```

<a id="sym-283348"></a>

## vm_log1p_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 587 · function

```
float vm_log1p_f32(float operand)
```

Возвращает результат log1pf с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–587

```
587 Возвращает log1pf(operand)
```

<a id="sym-283349"></a>

## vm_log2_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 588 · function

```
float vm_log2_f32(float operand)
```

Возвращает результат log2f с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–588

```
588 Возвращает log2f(operand)
```

<a id="sym-283350"></a>

## vm_pow_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 589 · function

```
float vm_pow_f32(float b,float e)
```

Возвращает результат powf с аргументами b, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–589

```
589 Возвращает powf(b, e)
```

<a id="sym-283351"></a>

## vm_rsqrt_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 590 · function

```
float vm_rsqrt_f32(float operand)
```

AST · строки 590–592

```
591 Возвращает 1.0f / sqrtf(operand)
```

<a id="sym-283352"></a>

## vm_sqrt_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 593 · function

```
float vm_sqrt_f32(float operand)
```

Возвращает результат sqrtf с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–593

```
593 Возвращает sqrtf(operand)
```

<a id="sym-283353"></a>

## vm_tanh_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 594 · function

```
float vm_tanh_f32(float operand)
```

Возвращает результат tanhf с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–594

```
594 Возвращает tanhf(operand)
```

<a id="sym-283354"></a>

## vm_erf_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 595 · function

```
float vm_erf_f32(float operand)
```

Возвращает результат erff с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–595

```
595 Возвращает erff(operand)
```

<a id="sym-283355"></a>

## vm_cast_si32f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 601 · function

```
float vm_cast_si32f32(int32_t operand)
```

AST · строки 601–601

```
601 Возвращает (float)operand
```

<a id="sym-283356"></a>

## vm_cast_si64f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 602 · function

```
float vm_cast_si64f32(int64_t operand)
```

AST · строки 602–602

```
602 Возвращает (float)operand
```

<a id="sym-283357"></a>

## vm_cast_ui32f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 603 · function

```
float vm_cast_ui32f32(uint32_t operand)
```

AST · строки 603–603

```
603 Возвращает (float)operand
```

<a id="sym-283358"></a>

## vm_cast_ui64f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 604 · function

```
float vm_cast_ui64f32(uint64_t operand)
```

AST · строки 604–604

```
604 Возвращает (float)operand
```

<a id="sym-283359"></a>

## vm_cast_f32si32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 605 · function

```
int32_t vm_cast_f32si32(float operand)
```

AST · строки 605–607

```
606 Возвращает (int32_t)lroundf(operand)
```

<a id="sym-283360"></a>

## vm_cast_f32si64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 608 · function

```
int64_t vm_cast_f32si64(float operand)
```

AST · строки 608–610

```
609 Возвращает (int64_t)llroundf(operand)
```

<a id="sym-283361"></a>

## vm_cast_f32ui32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 611 · function

```
int32_t vm_cast_f32ui32(float operand)
```

AST · строки 611–613

```
612 Возвращает (uint32_t)llroundf(operand)
```

<a id="sym-283362"></a>

## vm_cast_f32ui64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 614 · function

```
int64_t vm_cast_f32ui64(float operand)
```

AST · строки 614–619

```
618 Возвращает (uint64_t)roundf(operand)
```

<a id="sym-283363"></a>

## vm_bitcast_i32f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 620 · function

```
float vm_bitcast_i32f32(int32_t operand)
```

AST · строки 620–624

```
621 Объявляет — float result;
622 Вызывает memcpy(&result, &operand, sizeof(result))
623 Возвращает result
```

<a id="sym-283364"></a>

## vm_bitcast_f32i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 625 · function

```
int32_t vm_bitcast_f32i32(float operand)
```

AST · строки 625–629

```
626 Объявляет — int32_t result;
627 Вызывает memcpy(&result, &operand, sizeof(result))
628 Возвращает result
```

<a id="sym-283365"></a>

## vm_cmp_eq_f32o

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 635 · function

```
int32_t vm_cmp_eq_f32o(float lhs,float rhs)
```

AST · строки 635–637

```
636 Возвращает (lhs == rhs) ? 1 : 0
```

<a id="sym-283366"></a>

## vm_cmp_eq_f32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 638 · function

```
int32_t vm_cmp_eq_f32u(float lhs,float rhs)
```

AST · строки 638–640

```
639 Возвращает (isunordered(lhs, rhs) || (lhs == rhs)) ? 1 : 0
```

<a id="sym-283367"></a>

## vm_cmp_ne_f32o

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 641 · function

```
int32_t vm_cmp_ne_f32o(float lhs,float rhs)
```

AST · строки 641–643

```
642 Возвращает (lhs != rhs) ? 1 : 0
```

<a id="sym-283368"></a>

## vm_cmp_ne_f32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 644 · function

```
int32_t vm_cmp_ne_f32u(float lhs,float rhs)
```

AST · строки 644–646

```
645 Возвращает (isunordered(lhs, rhs) || (lhs != rhs)) ? 1 : 0
```

<a id="sym-283369"></a>

## vm_cmp_lt_f32o

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 647 · function

```
int32_t vm_cmp_lt_f32o(float lhs,float rhs)
```

AST · строки 647–649

```
648 Возвращает isless(lhs, rhs) ? 1 : 0
```

<a id="sym-283370"></a>

## vm_cmp_lt_f32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 650 · function

```
int32_t vm_cmp_lt_f32u(float lhs,float rhs)
```

AST · строки 650–652

```
651 Возвращает (isunordered(lhs, rhs) || isless(lhs, rhs)) ? 1 : 0
```

<a id="sym-283371"></a>

## vm_cmp_lte_f32o

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 653 · function

```
int32_t vm_cmp_lte_f32o(float lhs,float rhs)
```

AST · строки 653–655

```
654 Возвращает islessequal(lhs, rhs) ? 1 : 0
```

<a id="sym-283372"></a>

## vm_cmp_lte_f32u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 656 · function

```
int32_t vm_cmp_lte_f32u(float lhs,float rhs)
```

AST · строки 656–658

```
657 Возвращает (isunordered(lhs, rhs) || islessequal(lhs, rhs)) ? 1 : 0
```

<a id="sym-283373"></a>

## vm_cmp_nan_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 659 · function

```
int32_t vm_cmp_nan_f32(float operand)
```

AST · строки 659–661

```
660 Возвращает isnan(operand) ? 1 : 0
```

<a id="sym-283374"></a>

## vm_global_load_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 667 · function

```
double vm_global_load_f64(uint8_t * base,uint32_t byte_offset)
```

AST · строки 667–670

```
668 Объявляет — const double* global_ptr = (const double*)(base + byte_offset);
669 Возвращает *global_ptr
```

<a id="sym-283375"></a>

## vm_global_store_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 672 · function

```
void vm_global_store_f64(uint8_t * base,uint32_t byte_offset,double value)
```

AST · строки 672–676

```
674 Объявляет — double* global_ptr = (double*)(base + byte_offset);
675 Записывает в *global_ptr значение value
```

<a id="sym-283376"></a>

## vm_buffer_fill_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 685 · function

```
iree_status_t vm_buffer_fill_f64(iree_vm_buffer_t * buffer,iree_host_size_t offset,iree_host_size_t length,double value)
```

AST · строки 685–691

```
689 Вызывает vm_buffer_fill_f64_inline(buffer, offset, length, value)
690 Возвращает iree_ok_status()
```

<a id="sym-283377"></a>

## vm_buffer_load_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 697 · function

```
iree_status_t vm_buffer_load_f64(iree_vm_buffer_t * buffer,iree_host_size_t offset,double * result)
```

AST · строки 697–702

```
700 Вызывает vm_buffer_load_f64_inline(buffer, offset, result)
701 Возвращает iree_ok_status()
```

<a id="sym-283378"></a>

## vm_buffer_store_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 708 · function

```
iree_status_t vm_buffer_store_f64(iree_vm_buffer_t * buffer,iree_host_size_t offset,double value)
```

AST · строки 708–713

```
711 Вызывает vm_buffer_store_f64_inline(buffer, offset, value)
712 Возвращает iree_ok_status()
```

<a id="sym-283379"></a>

## vm_select_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 719 · function

```
double vm_select_f64(int32_t condition,double true_value,double false_value)
```

Выбирает возвращаемое выражение по условию condition. При истинном условии вычисляется true_value, при ложном — false_value.

AST · строки 719–722

```
721 Возвращает condition ? true_value : false_value
```

<a id="sym-283380"></a>

## vm_add_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 728 · function

```
double vm_add_f64(double lhs,double rhs)
```

AST · строки 728–728

```
728 Возвращает lhs + rhs
```

<a id="sym-283381"></a>

## vm_sub_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 729 · function

```
double vm_sub_f64(double lhs,double rhs)
```

AST · строки 729–729

```
729 Возвращает lhs - rhs
```

<a id="sym-283382"></a>

## vm_mul_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 730 · function

```
double vm_mul_f64(double lhs,double rhs)
```

AST · строки 730–730

```
730 Возвращает lhs * rhs
```

<a id="sym-283383"></a>

## vm_div_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 731 · function

```
double vm_div_f64(double lhs,double rhs)
```

AST · строки 731–731

```
731 Возвращает lhs / rhs
```

<a id="sym-283384"></a>

## vm_rem_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 732 · function

```
double vm_rem_f64(double lhs,double rhs)
```

Возвращает результат remainder с аргументами lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–734

```
733 Возвращает remainder(lhs, rhs)
```

<a id="sym-283385"></a>

## vm_fma_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 735 · function

```
double vm_fma_f64(double a,double b,double c)
```

AST · строки 735–741

```
736 Ветка препроцессора — #ifdef FP_FAST_FMA
737   Возвращает fma(a, b, c)
738   Ветка препроцессора — #else
739     Возвращает a * b + c
```

<a id="sym-283386"></a>

## vm_abs_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 742 · function

```
double vm_abs_f64(double operand)
```

Возвращает результат fabs с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–742

```
742 Возвращает fabs(operand)
```

<a id="sym-283387"></a>

## vm_neg_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 743 · function

```
double vm_neg_f64(double operand)
```

AST · строки 743–743

```
743 Возвращает -operand
```

<a id="sym-283388"></a>

## vm_ceil_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 744 · function

```
double vm_ceil_f64(double operand)
```

Возвращает результат ceil с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–744

```
744 Возвращает ceil(operand)
```

<a id="sym-283389"></a>

## vm_floor_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 745 · function

```
double vm_floor_f64(double operand)
```

Возвращает результат floor с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–745

```
745 Возвращает floor(operand)
```

<a id="sym-283390"></a>

## vm_round_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 746 · function

```
double vm_round_f64(double operand)
```

Возвращает результат round с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–746

```
746 Возвращает round(operand)
```

<a id="sym-283391"></a>

## vm_round_f64_even

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 747 · function

```
double vm_round_f64_even(double operand)
```

AST · строки 747–763

```
748 Ветка препроцессора — #if __STC_VERSION__ >= 202300L // C23
749   Возвращает roundeven(operand)
750   Ветка препроцессора — #else
751     Объявляет — double rounded = round(operand);
752     Если (fabs(operand - rounded) == 0.5)
753       Если (fmod(rounded, 2.0) != 0)
754         Если (rounded > 0.0)
755           Обновляет rounded операцией -= с 1.0
756         Иначе
757           Обновляет rounded операцией += с 1.0
761     Возвращает rounded
```

<a id="sym-283392"></a>

## vm_min_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 764 · function

```
double vm_min_f64(double lhs,double rhs)
```

AST · строки 764–766

```
765 Возвращает rhs < lhs ? rhs : lhs
```

<a id="sym-283393"></a>

## vm_max_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 767 · function

```
double vm_max_f64(double lhs,double rhs)
```

AST · строки 767–769

```
768 Возвращает lhs < rhs ? rhs : lhs
```

<a id="sym-283394"></a>

## vm_atan_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 771 · function

```
double vm_atan_f64(double operand)
```

Возвращает результат atan с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–771

```
771 Возвращает atan(operand)
```

<a id="sym-283395"></a>

## vm_atan2_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 772 · function

```
double vm_atan2_f64(double y,double x)
```

Возвращает результат atan2 с аргументами y, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 772–772

```
772 Возвращает atan2(y, x)
```

<a id="sym-283396"></a>

## vm_cos_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 773 · function

```
double vm_cos_f64(double operand)
```

Возвращает результат cos с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–773

```
773 Возвращает cos(operand)
```

<a id="sym-283397"></a>

## vm_sin_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 774 · function

```
double vm_sin_f64(double operand)
```

Возвращает результат sin с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–774

```
774 Возвращает sin(operand)
```

<a id="sym-283398"></a>

## vm_exp_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 775 · function

```
double vm_exp_f64(double operand)
```

Возвращает результат exp с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–775

```
775 Возвращает exp(operand)
```

<a id="sym-283399"></a>

## vm_exp2_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 776 · function

```
double vm_exp2_f64(double operand)
```

Возвращает результат exp2 с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 776–776

```
776 Возвращает exp2(operand)
```

<a id="sym-283400"></a>

## vm_expm1_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 777 · function

```
double vm_expm1_f64(double operand)
```

Возвращает результат expm1 с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–777

```
777 Возвращает expm1(operand)
```

<a id="sym-283401"></a>

## vm_log_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 778 · function

```
double vm_log_f64(double operand)
```

Возвращает результат log с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–778

```
778 Возвращает log(operand)
```

<a id="sym-283402"></a>

## vm_log10_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 779 · function

```
double vm_log10_f64(double operand)
```

Возвращает результат log10 с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–779

```
779 Возвращает log10(operand)
```

<a id="sym-283403"></a>

## vm_log1p_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 780 · function

```
double vm_log1p_f64(double operand)
```

Возвращает результат log1p с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–780

```
780 Возвращает log1p(operand)
```

<a id="sym-283404"></a>

## vm_log2_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 781 · function

```
double vm_log2_f64(double operand)
```

Возвращает результат log2 с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–781

```
781 Возвращает log2(operand)
```

<a id="sym-283405"></a>

## vm_pow_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 782 · function

```
double vm_pow_f64(double b,double e)
```

Возвращает результат pow с аргументами b, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–782

```
782 Возвращает pow(b, e)
```

<a id="sym-283406"></a>

## vm_rsqrt_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 783 · function

```
double vm_rsqrt_f64(double operand)
```

AST · строки 783–785

```
784 Возвращает 1.0 / sqrt(operand)
```

<a id="sym-283407"></a>

## vm_sqrt_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 786 · function

```
double vm_sqrt_f64(double operand)
```

Возвращает результат sqrt с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–786

```
786 Возвращает sqrt(operand)
```

<a id="sym-283408"></a>

## vm_tanh_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 787 · function

```
double vm_tanh_f64(double operand)
```

Возвращает результат tanh с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–787

```
787 Возвращает tanh(operand)
```

<a id="sym-283409"></a>

## vm_erf_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 788 · function

```
double vm_erf_f64(double operand)
```

Возвращает результат erf с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 788–788

```
788 Возвращает erf(operand)
```

<a id="sym-283410"></a>

## vm_trunc_f64f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 794 · function

```
double vm_trunc_f64f32(double operand)
```

AST · строки 794–794

```
794 Возвращает (float)operand
```

<a id="sym-283411"></a>

## vm_ext_f32f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 795 · function

```
double vm_ext_f32f64(float operand)
```

AST · строки 795–795

```
795 Возвращает (double)operand
```

<a id="sym-283412"></a>

## vm_cast_si32f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 796 · function

```
double vm_cast_si32f64(int32_t operand)
```

AST · строки 796–798

```
797 Возвращает (double)operand
```

<a id="sym-283413"></a>

## vm_cast_ui32f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 799 · function

```
double vm_cast_ui32f64(int32_t operand)
```

AST · строки 799–801

```
800 Возвращает (double)(uint32_t)operand
```

<a id="sym-283414"></a>

## vm_cast_f64si32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 802 · function

```
int32_t vm_cast_f64si32(double operand)
```

AST · строки 802–804

```
803 Возвращает (int32_t)lroundf(operand)
```

<a id="sym-283415"></a>

## vm_cast_f64ui32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 805 · function

```
int32_t vm_cast_f64ui32(double operand)
```

AST · строки 805–807

```
806 Возвращает (uint32_t)llroundf(operand)
```

<a id="sym-283416"></a>

## vm_cast_si64f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 808 · function

```
double vm_cast_si64f64(int64_t operand)
```

AST · строки 808–810

```
809 Возвращает (double)operand
```

<a id="sym-283417"></a>

## vm_cast_ui64f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 811 · function

```
double vm_cast_ui64f64(uint64_t operand)
```

AST · строки 811–813

```
812 Возвращает (double)(uint64_t)operand
```

<a id="sym-283418"></a>

## vm_cast_f64si64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 814 · function

```
int64_t vm_cast_f64si64(double operand)
```

AST · строки 814–816

```
815 Возвращает (int64_t)lround(operand)
```

<a id="sym-283419"></a>

## vm_cast_f64ui64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 817 · function

```
int64_t vm_cast_f64ui64(double operand)
```

AST · строки 817–819

```
818 Возвращает (uint64_t)llround(operand)
```

<a id="sym-283420"></a>

## vm_bitcast_i64f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 820 · function

```
double vm_bitcast_i64f64(int64_t operand)
```

AST · строки 820–824

```
821 Объявляет — double result;
822 Вызывает memcpy(&result, &operand, sizeof(result))
823 Возвращает result
```

<a id="sym-283421"></a>

## vm_bitcast_f64i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 825 · function

```
int64_t vm_bitcast_f64i64(double operand)
```

AST · строки 825–829

```
826 Объявляет — int64_t result;
827 Вызывает memcpy(&result, &operand, sizeof(result))
828 Возвращает result
```

<a id="sym-283422"></a>

## vm_cmp_eq_f64o

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 835 · function

```
int32_t vm_cmp_eq_f64o(double lhs,double rhs)
```

AST · строки 835–837

```
836 Возвращает (lhs == rhs) ? 1 : 0
```

<a id="sym-283423"></a>

## vm_cmp_eq_f64u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 838 · function

```
int32_t vm_cmp_eq_f64u(double lhs,double rhs)
```

AST · строки 838–840

```
839 Возвращает (isunordered(lhs, rhs) || (lhs == rhs)) ? 1 : 0
```

<a id="sym-283424"></a>

## vm_cmp_ne_f64o

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 841 · function

```
int32_t vm_cmp_ne_f64o(double lhs,double rhs)
```

AST · строки 841–843

```
842 Возвращает (lhs != rhs) ? 1 : 0
```

<a id="sym-283425"></a>

## vm_cmp_ne_f64u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 844 · function

```
int32_t vm_cmp_ne_f64u(double lhs,double rhs)
```

AST · строки 844–846

```
845 Возвращает (isunordered(lhs, rhs) || (lhs != rhs)) ? 1 : 0
```

<a id="sym-283426"></a>

## vm_cmp_lt_f64o

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 847 · function

```
int32_t vm_cmp_lt_f64o(double lhs,double rhs)
```

AST · строки 847–849

```
848 Возвращает isless(lhs, rhs) ? 1 : 0
```

<a id="sym-283427"></a>

## vm_cmp_lt_f64u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 850 · function

```
int32_t vm_cmp_lt_f64u(double lhs,double rhs)
```

AST · строки 850–852

```
851 Возвращает (isunordered(lhs, rhs) || isless(lhs, rhs)) ? 1 : 0
```

<a id="sym-283428"></a>

## vm_cmp_lte_f64o

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 853 · function

```
int32_t vm_cmp_lte_f64o(double lhs,double rhs)
```

AST · строки 853–855

```
854 Возвращает islessequal(lhs, rhs) ? 1 : 0
```

<a id="sym-283429"></a>

## vm_cmp_lte_f64u

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 856 · function

```
int32_t vm_cmp_lte_f64u(double lhs,double rhs)
```

AST · строки 856–858

```
857 Возвращает (isunordered(lhs, rhs) || islessequal(lhs, rhs)) ? 1 : 0
```

<a id="sym-283430"></a>

## vm_cmp_nan_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ops.h, строка 859 · function

```
int32_t vm_cmp_nan_f64(double operand)
```

AST · строки 859–861

```
860 Возвращает isnan(operand) ? 1 : 0
```

<a id="sym-283431"></a>

## iree_vm_make_ref_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 106 · function

```
iree_vm_ref_type_t iree_vm_make_ref_type(const iree_vm_ref_type_descriptor_t * descriptor)
```

AST · строки 106–110

```
108 Возвращает (iree_vm_ref_type_t)descriptor | (iree_vm_ref_type_t)descriptor->offsetof_counter
```

<a id="sym-283432"></a>

## iree_vm_ref_type_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 114 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_vm_ref_type_name(iree_vm_ref_type_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-283433"></a>

## iree_vm_ref_type_descriptor

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 118 · function

```
const iree_vm_ref_type_descriptor_t * iree_vm_ref_type_descriptor(iree_vm_ref_type_t type)
```

AST · строки 118–122

```
120 Возвращает (const iree_vm_ref_type_descriptor_t*)(type & IREE_VM_REF_TYPE_PTR_BIT_MASK)
```

<a id="sym-283434"></a>

## iree_vm_ref_object_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 172 · prototype

```
IREE_API_EXPORT void iree_vm_ref_object_retain(void * ptr,iree_vm_ref_type_t type)
```

Комментарий исходника

```
Directly retains the object with base |ptr| with the given |type|.

Note that this avoids any kind of type checking; for untrusted inputs use
the iree_vm_ref_t-based methods.
```

<a id="sym-283435"></a>

## iree_vm_ref_object_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 181 · prototype

```
IREE_API_EXPORT void iree_vm_ref_object_release(void * ptr,iree_vm_ref_type_t type)
```

Комментарий исходника

```
Directly release the object with base |ptr| with the given |type|,
possibly destroying it if it is the last reference. Assume that |ptr| is
invalid after this function returns.

Note that this avoids any kind of type checking; for untrusted inputs use
the iree_vm_ref_t-based methods.
```

<a id="sym-283436"></a>

## iree_vm_ref_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 185 · function

```
iree_vm_ref_t iree_vm_ref_null(void)
```

AST · строки 185–188

```
186 Объявляет — iree_vm_ref_t ref = {0};
187 Возвращает ref
```

<a id="sym-283437"></a>

## iree_vm_ref_wrap_assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 205 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_ref_wrap_assign(void * ptr,iree_vm_ref_type_t type,iree_vm_ref_t * out_ref)
```

Комментарий исходника

```
Wraps a raw pointer in a iree_vm_ref_t reference and assigns it to |out_ref|.
|out_ref| will be released if it already contains a reference. The target
object will not be retained and must come in with a count >= 1.

Usage (C):
my_type_t* my_type = (my_type_t*)malloc(sizeof(my_type_t));
my_type.ref_object.counter = IREE_ATOMIC_VAR_INIT(1);
iree_vm_ref_t my_ref;
iree_vm_ref_wrap_assign(my_type, IREE_VM_REF_TYPE_MY_TYPE, &my_ref);
iree_vm_ref_release(&my_ref);

Usage (C++):
iree_vm_ref_t my_ref;
iree_vm_ref_wrap_assign(new MyType(), IREE_VM_REF_TYPE_MY_TYPE, &my_ref);
iree_vm_ref_release(&my_ref);
```

<a id="sym-283438"></a>

## iree_vm_ref_wrap_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 211 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_ref_wrap_retain(void * ptr,iree_vm_ref_type_t type,iree_vm_ref_t * out_ref)
```

Комментарий исходника

```
Wraps a raw pointer in a iree_vm_ref_t reference and retains it in |out_ref|.
|out_ref| will be released if it already contains a reference.
```

<a id="sym-283439"></a>

## iree_vm_ref_check

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 216 · function

```
iree_status_t iree_vm_ref_check(const iree_vm_ref_t ref,iree_vm_ref_type_t type)
```

AST · строки 216–224

```
218 Возвращает IREE_LIKELY(ref.type == type) ? iree_ok_status() : iree_make_status(IREE_STATUS_INVALID_ARGUMENT, ref.type == IREE_VM_REF_TYPE_NULL ? "ref is null" : "ref type mismatch")
```

<a id="sym-283440"></a>

## iree_vm_ref_retain_inplace

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 228 · prototype

```
IREE_API_EXPORT void iree_vm_ref_retain_inplace(iree_vm_ref_t * ref)
```

Комментарий исходника

```
Retains the reference-counted pointer |ref|.
Unsafe to call on unaligned refs.
```

<a id="sym-283441"></a>

## iree_vm_ref_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 233 · prototype

```
IREE_API_EXPORT void iree_vm_ref_retain(iree_vm_ref_t * ref,iree_vm_ref_t * out_ref)
```

Комментарий исходника

```
Retains the reference-counted pointer |ref|.
|out_ref| will be released if it already contains a reference.
Safe to call on unaligned refs.
```

<a id="sym-283442"></a>

## iree_vm_ref_retain_checked

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 239 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_ref_retain_checked(iree_vm_ref_t * ref,iree_vm_ref_type_t type,iree_vm_ref_t * out_ref)
```

Комментарий исходника

```
Retains the reference-counted pointer |ref| and checks that it is of |type|.
|out_ref| will be released if it already contains a reference.
Safe to call on unaligned refs.
```

<a id="sym-283443"></a>

## iree_vm_ref_retain_or_move

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 245 · prototype

```
IREE_API_EXPORT void iree_vm_ref_retain_or_move(int is_move,iree_vm_ref_t * ref,iree_vm_ref_t * out_ref)
```

Комментарий исходника

```
Retains or moves |ref| to |out_ref|.
|out_ref| will be released if it already contains a reference.
Safe to call on unaligned refs.
```

<a id="sym-283444"></a>

## iree_vm_ref_retain_or_move_checked

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 251 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_ref_retain_or_move_checked(int is_move,iree_vm_ref_t * ref,iree_vm_ref_type_t type,iree_vm_ref_t * out_ref)
```

Комментарий исходника

```
Retains or moves |ref| to |out_ref| and checks that |ref| is of |type|.
|out_ref| will be released if it already contains a reference.
Safe to call on unaligned refs.
```

<a id="sym-283445"></a>

## iree_vm_ref_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 257 · prototype

```
IREE_API_EXPORT void iree_vm_ref_release(iree_vm_ref_t * ref)
```

Комментарий исходника

```
Releases the reference-counted pointer |ref|, possibly freeing it.
Safe to call on unaligned refs.
```

<a id="sym-283446"></a>

## iree_vm_ref_assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 262 · prototype

```
IREE_API_EXPORT void iree_vm_ref_assign(iree_vm_ref_t * ref,iree_vm_ref_t * out_ref)
```

Комментарий исходника

```
Assigns the reference-counted pointer |ref| without incrementing the count.
|out_ref| will be released if it already contains a reference.
Safe to call on unaligned refs.
```

<a id="sym-283447"></a>

## iree_vm_ref_move

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 268 · prototype

```
IREE_API_EXPORT void iree_vm_ref_move(iree_vm_ref_t * ref,iree_vm_ref_t * out_ref)
```

Комментарий исходника

```
Moves one reference to another without changing the reference count.
|out_ref| will be released if it already contains a reference.
Safe to call on unaligned refs.
```

<a id="sym-283448"></a>

## iree_vm_ref_is_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 273 · prototype

```
IREE_API_EXPORT bool iree_vm_ref_is_null(const iree_vm_ref_t * ref)
```

Комментарий исходника

```
Returns true if the given |ref| is NULL.
Safe to call on unaligned refs.
```

<a id="sym-283449"></a>

## iree_vm_ref_equal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref.h, строка 278 · prototype

```
IREE_API_EXPORT bool iree_vm_ref_equal(const iree_vm_ref_t * lhs,const iree_vm_ref_t * rhs)
```

Комментарий исходника

```
Returns true if the two references point at the same value (or are both
null).
Safe to call on unaligned refs.
```

<a id="sym-283450"></a>

## iree::vm::ref_type_descriptor::type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 36 · prototype

```
iree_vm_ref_type_t iree::vm::ref_type_descriptor::type()
```

Реализация для этой записи пока не установлена.

<a id="sym-283451"></a>

## iree::vm::ref_type_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 42 · function

```
void iree::vm::ref_type_retain(T * p)
```

AST · строки 42–44

```
43 Вызывает iree_vm_ref_object_retain(p, ref_type_descriptor<T>::type())
```

<a id="sym-283452"></a>

## iree::vm::ref_type_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 47 · function

```
void iree::vm::ref_type_release(T * p)
```

AST · строки 47–49

```
48 Вызывает iree_vm_ref_object_release(p, ref_type_descriptor<T>::type())
```

<a id="sym-283453"></a>

## iree::vm::RefObject::has_custom_deleter::Test

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 90 · prototype

```
decltype(C::Delete (nullptr),std::true_type ()) iree::vm::RefObject::has_custom_deleter::Test(C * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-283454"></a>

## iree::vm::RefObject::has_custom_deleter::Test

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 92 · prototype

```
std::false_type iree::vm::RefObject::has_custom_deleter::Test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-283455"></a>

## iree::vm::RefObject::delete_thunk::Delete

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 99 · function

```
void iree::vm::RefObject::delete_thunk::Delete(V * p)
```

AST · строки 99–106

```
100 Объявляет — auto ref_obj = static_cast<RefObject<V>*>(p);
101 Объявляет — int previous_count = ref_obj->counter_.fetch_sub(1);
102 Если (previous_count == 1)
104   Вызывает V::Delete(p)
```

<a id="sym-283456"></a>

## iree::vm::RefObject::delete_thunk::Destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 107 · function

```
void iree::vm::RefObject::delete_thunk::Destroy(V * p)
```

Передаёт управление V::Delete с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает V::Delete(p)
```

<a id="sym-283457"></a>

## iree::vm::RefObject::delete_thunk::Delete

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 112 · function

```
void iree::vm::RefObject::delete_thunk::Delete(V * p)
```

AST · строки 112–119

```
113 Объявляет — auto ref_obj = static_cast<RefObject<V>*>(p);
114 Объявляет — int previous_count = ref_obj->counter_.fetch_sub(1);
115 Если (previous_count == 1)
117   Операция — delete p
```

<a id="sym-283458"></a>

## iree::vm::RefObject::delete_thunk::Destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 120 · function

```
void iree::vm::RefObject::delete_thunk::Destroy(V * p)
```

AST · строки 120–120

```
120 Операция — delete p
```

<a id="sym-283459"></a>

## iree::vm::ref_ptr_add_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 125 · function

```
void iree::vm::ref_ptr_add_ref(T * p)
```

AST · строки 125–128

```
126 Объявляет — auto ref_obj = static_cast<RefObject*>(p);
127 Операция — ++ref_obj->counter_
```

<a id="sym-283460"></a>

## iree::vm::ref_ptr_release_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 131 · function

```
void iree::vm::ref_ptr_release_ref(T * p)
```

AST · строки 131–133

```
132 Вызывает delete_thunk<T, has_custom_deleter::value>::Delete(p)
```

<a id="sym-283461"></a>

## iree::vm::ref_ptr_destroy_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 136 · function

```
void iree::vm::ref_ptr_destroy_ref(T * p)
```

AST · строки 136–138

```
137 Вызывает delete_thunk<T, has_custom_deleter::value>::Destroy(p)
```

<a id="sym-283462"></a>

## iree::vm::RefObject::DirectDestroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 141 · function

```
void iree::vm::RefObject::DirectDestroy(void * p)
```

AST · строки 141–143

```
142 Вызывает ref_ptr_destroy_ref(reinterpret_cast<T*>(p))
```

<a id="sym-283463"></a>

## iree::vm::RefObject::AddReference

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 148 · function

```
void iree::vm::RefObject::AddReference()
```

AST · строки 148–148

```
148 Вызывает ref_ptr_add_ref(static_cast<T*>(this))
```

<a id="sym-283464"></a>

## iree::vm::RefObject::ReleaseReference

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 153 · function

```
void iree::vm::RefObject::ReleaseReference()
```

AST · строки 153–153

```
153 Вызывает ref_ptr_release_ref(static_cast<T*>(this))
```

<a id="sym-283465"></a>

## iree::vm::RefObject::offsetof_counter

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 166 · function

```
size_t iree::vm::RefObject::offsetof_counter()
```

AST · строки 166–168

```
167 Возвращает offsetof(T, counter_) / IREE_VM_REF_COUNTER_ALIGNMENT
```

<a id="sym-283466"></a>

## iree::vm::RefObject::RefObject

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 171 · function

```
iree::vm::RefObject::RefObject()
```

AST · строки 171–171

```
171 Вызывает ref_ptr_add_ref(static_cast<T*>(this))
```

<a id="sym-283467"></a>

## iree::vm::RefObject::RefObject

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 172 · prototype

```
iree::vm::RefObject::RefObject(const RefObject &)
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-283468"></a>

## iree::vm::RefObject::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 173 · function

```
RefObject & iree::vm::RefObject::operator =(const RefObject &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 173–173

```
173 Возвращает *this
```

<a id="sym-283469"></a>

## iree::vm::ref::type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 240 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree_vm_ref_type_t iree::vm::ref::type() const
```

AST · строки 240–242

```
241 Возвращает ref_.type
```

<a id="sym-283470"></a>

## iree::vm::ref::ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 244 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree::vm::ref::ref()
```

Границы Ctags · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-283471"></a>

## iree::vm::ref::ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 245 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree::vm::ref::ref(std::nullptr_t)
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-283472"></a>

## iree::vm::ref::ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 246 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree::vm::ref::ref(T * p)
```

AST · строки 246–250

```
247 Если (!p)
247   Завершает вызов без значения
248 Записывает в ref_.ptr значение p
249 Записывает в ref_.type значение ref_type_descriptor<T>::type()
```

<a id="sym-283473"></a>

## iree::vm::ref::~ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 254 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree::vm::ref::~ref()
```

AST · строки 254–254

```
254 Вызывает ref_type_release<T>(get())
```

<a id="sym-283474"></a>

## iree::vm::ref::ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 259 · function

```
iree::vm::ref::ref(const ref & rhs)
```

AST · строки 259–259

```
259 Инициализирует — : ref_(rhs.ref_)
259 Вызывает ref_type_retain<T>(get())
```

<a id="sym-283475"></a>

## iree::vm::ref::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 260 · prototype

```
ref & iree::vm::ref::operator =(const ref &)
```

Явное объявление · строки 260–260

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-283476"></a>

## iree::vm::ref::ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 263 · function

```
iree::vm::ref::ref(ref && rhs)
```

AST · строки 263–263

```
263 Инициализирует — : ref_(rhs.ref_)
263 Вызывает rhs.release()
```

<a id="sym-283477"></a>

## iree::vm::ref::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 264 · function

```
ref & iree::vm::ref::operator =(ref && rhs)
```

Границы Ctags · строки 264–271

```
265 Если (get() != rhs.get())
266   Вызывает ref_type_release<T>(get())
267   Записывает в ref_ значение rhs.ref_
268   Вызывает rhs.release()
270 Возвращает *this
```

<a id="sym-283478"></a>

## iree::vm::ref::ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 275 · function

```
iree::vm::ref::ref(ref<U> && rhs)
```

AST · строки 275–278

```
276 Записывает в ref_.ptr значение static_cast<T*>(rhs.release())
277 Записывает в ref_.type значение rhs.ref_.type
```

<a id="sym-283479"></a>

## iree::vm::ref::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 280 · function

```
ref & iree::vm::ref::operator =(ref<U> && rhs)
```

Границы Ctags · строки 280–286

```
281 Если (get() != rhs.get())
282   Вызывает ref_type_release<T>(get())
283   Записывает в ref_.ptr значение static_cast<T*>(rhs.release())
285 Возвращает *this
```

<a id="sym-283480"></a>

## iree::vm::ref::reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 290 · function

```
void iree::vm::ref::reset()
```

AST · строки 290–293

```
291 Вызывает ref_type_release<T>(get())
292 Записывает в ref_ значение iree_vm_ref_null()
```

<a id="sym-283481"></a>

## iree::vm::ref::release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 300 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE T * iree::vm::ref::release()
```

AST · строки 300–304

```
301 Объявляет — T* p = get();
302 Записывает в ref_ значение iree_vm_ref_null()
303 Возвращает p
```

<a id="sym-283482"></a>

## iree::vm::ref::assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 309 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE void iree::vm::ref::assign(T * value)
```

AST · строки 309–313

```
310 Вызывает reset()
311 Записывает в ref_.ptr значение value
312 Записывает в ref_.type значение ref_type_descriptor<T>::type()
```

<a id="sym-283483"></a>

## iree::vm::ref::get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 317 · function

```
T * iree::vm::ref::get() const
```

AST · строки 317–317

```
317 Возвращает reinterpret_cast<T*>(ref_.ptr)
```

<a id="sym-283484"></a>

## iree::vm::ref::operator *

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 318 · function

```
T & iree::vm::ref::operator *() const
```

Границы Ctags · строки 318–318

```
318 Возвращает *get()
```

<a id="sym-283485"></a>

## iree::vm::ref::operator ->

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 319 · function

```
T * iree::vm::ref::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает get()
```

<a id="sym-283486"></a>

## iree::vm::ref::Assignment::Assignment

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 324 · function

```
iree::vm::ref::Assignment::Assignment(iree_vm_ref_t * ref)
```

AST · строки 324–324

```
324 Инициализирует — : ref_(ref)
324 Пустое тело функции.
```

<a id="sym-283487"></a>

## iree::vm::ref::Assignment::~Assignment

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 325 · function

```
iree::vm::ref::Assignment::~Assignment()
```

AST · строки 325–328

```
326 Записывает в ref_->type значение ref_->ptr ? ref_type_descriptor<T>::type() : IREE_VM_REF_TYPE_NULL
```

<a id="sym-283488"></a>

## iree::vm::ref::Assignment::operator T**

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 329 · function

```
iree::vm::ref::Assignment::operator T**()
```

Границы Ctags · строки 329–331

```
330 Возвращает reinterpret_cast<T**>(&ref_->ptr)
```

<a id="sym-283489"></a>

## iree::vm::ref::operator &

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 340 · function

```
Assignment iree::vm::ref::operator &()
```

Возвращает результат Assignment с аргументами &ref_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–342

```
341 Возвращает Assignment(&ref_)
```

<a id="sym-283490"></a>

## iree::vm::ref::operator bool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 346 · function

```
iree::vm::ref::operator bool() const
```

Границы Ctags · строки 346–348

```
347 Возвращает get() != nullptr
```

<a id="sym-283491"></a>

## iree::vm::ref::operator !

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 350 · function

```
bool iree::vm::ref::operator !() const
```

AST · строки 350–350

```
350 Возвращает !get()
```

<a id="sym-283492"></a>

## iree::vm::ref::swap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 353 · function

```
void iree::vm::ref::swap(ref & rhs)
```

Передаёт управление std::swap с аргументами ref_, rhs.ref_. Сам вызов записан как отдельная инструкция.

AST · строки 353–353

```
353 Вызывает std::swap(ref_, rhs.ref_)
```

<a id="sym-283493"></a>

## iree::vm::ref::operator iree_vm_ref_t*

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 359 · function

```
iree::vm::ref::operator iree_vm_ref_t*() const
```

Применяет унарный оператор & к ref_ и возвращает результат.

Границы Ctags · строки 359–361

```
360 Возвращает &ref_
```

<a id="sym-283494"></a>

## iree::vm::make_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 372 · function

```
ref<T> iree::vm::make_ref(Args &&...args)
```

AST · строки 372–374

```
373 Возвращает ref<T>(new T(std::forward<Args>(args)...))
```

<a id="sym-283495"></a>

## iree::vm::retain_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 383 · function

```
ref<T> iree::vm::retain_ref(const ref<T> & value)
```

AST · строки 383–386

```
384 Вызывает ref_type_retain<T>(value.get())
385 Возвращает ref<T>(value.get())
```

<a id="sym-283496"></a>

## iree::vm::retain_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 394 · function

```
ref<T> iree::vm::retain_ref(T * value)
```

AST · строки 394–397

```
395 Вызывает ref_type_retain<T>(value)
396 Возвращает ref<T>(value)
```

<a id="sym-283497"></a>

## iree::vm::assign_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 404 · function

```
ref<T> iree::vm::assign_ref(T * value)
```

AST · строки 404–406

```
405 Возвращает ref<T>(value)
```

<a id="sym-283498"></a>

## iree::vm::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 409 · function

```
bool iree::vm::operator ==(ref<T> const & a,ref<U> const & b)
```

AST · строки 409–411

```
410 Возвращает a.get() == b.get()
```

<a id="sym-283499"></a>

## iree::vm::operator !=

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 414 · function

```
bool iree::vm::operator !=(ref<T> const & a,ref<U> const & b)
```

AST · строки 414–416

```
415 Возвращает a.get() != b.get()
```

<a id="sym-283500"></a>

## iree::vm::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 419 · function

```
bool iree::vm::operator ==(ref<T> const & a,U * b)
```

AST · строки 419–421

```
420 Возвращает a.get() == b
```

<a id="sym-283501"></a>

## iree::vm::operator !=

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 424 · function

```
bool iree::vm::operator !=(ref<T> const & a,U * b)
```

AST · строки 424–426

```
425 Возвращает a.get() != b
```

<a id="sym-283502"></a>

## iree::vm::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 429 · function

```
bool iree::vm::operator ==(T * a,ref<U> const & b)
```

AST · строки 429–431

```
430 Возвращает a == b.get()
```

<a id="sym-283503"></a>

## iree::vm::operator !=

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 434 · function

```
bool iree::vm::operator !=(T * a,ref<U> const & b)
```

AST · строки 434–436

```
435 Возвращает a != b.get()
```

<a id="sym-283504"></a>

## iree::vm::operator <

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 439 · function

```
bool iree::vm::operator <(ref<T> const & a,ref<T> const & b)
```

AST · строки 439–441

```
440 Возвращает a.get() < b.get()
```

<a id="sym-283505"></a>

## iree::vm::swap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 445 · function

```
void iree::vm::swap(ref<T> & lhs,ref<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 445–447

```
446 Вызывает lhs.swap(rhs)
```

<a id="sym-283506"></a>

## iree::vm::opaque_ref::opaque_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 458 · prototype

```
iree::vm::opaque_ref::opaque_ref()
```

Явное объявление · строки 458–458

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-283507"></a>

## iree::vm::opaque_ref::opaque_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 459 · prototype

```
iree::vm::opaque_ref::opaque_ref(const opaque_ref &)
```

Явное объявление · строки 459–459

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-283508"></a>

## iree::vm::opaque_ref::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 460 · prototype

```
opaque_ref & iree::vm::opaque_ref::operator =(const opaque_ref &)
```

Явное объявление · строки 460–460

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-283509"></a>

## iree::vm::opaque_ref::opaque_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 461 · function

```
iree::vm::opaque_ref::opaque_ref(opaque_ref && rhs)
```

Передаёт управление iree_vm_ref_move с аргументами &rhs.value_, &value_. Сам вызов записан как отдельная инструкция.

AST · строки 461–463

```
462 Вызывает iree_vm_ref_move(&rhs.value_, &value_)
```

<a id="sym-283510"></a>

## iree::vm::opaque_ref::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 464 · function

```
opaque_ref & iree::vm::opaque_ref::operator =(opaque_ref && rhs)
```

Границы Ctags · строки 464–467

```
465 Вызывает iree_vm_ref_move(&rhs.value_, &value_)
466 Возвращает *this
```

<a id="sym-283511"></a>

## iree::vm::opaque_ref::~opaque_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 468 · function

```
iree::vm::opaque_ref::~opaque_ref()
```

Передаёт управление iree_vm_ref_release с аргументами &value_. Сам вызов записан как отдельная инструкция.

AST · строки 468–468

```
468 Вызывает iree_vm_ref_release(&value_)
```

<a id="sym-283512"></a>

## iree::vm::opaque_ref::get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 470 · function

```
iree_vm_ref_t * iree::vm::opaque_ref::get() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 470–470

```
470 Возвращает &value_
```

<a id="sym-283513"></a>

## iree::vm::opaque_ref::operator iree_vm_ref_t*

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 471 · function

```
iree::vm::opaque_ref::operator iree_vm_ref_t*() const
```

Применяет унарный оператор & к value_ и возвращает результат.

Границы Ctags · строки 471–473

```
472 Возвращает &value_
```

<a id="sym-283514"></a>

## iree::vm::opaque_ref::operator !

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 474 · function

```
bool iree::vm::opaque_ref::operator !() const
```

Возвращает результат применения оператора ! к value_.ptr.

AST · строки 474–474

```
474 Возвращает !value_.ptr
```

<a id="sym-283515"></a>

## iree::vm::opaque_ref::operator &

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/ref_cc.h, строка 479 · function

```
iree_vm_ref_t * iree::vm::opaque_ref::operator &()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 479–479

```
479 Возвращает &value_
```

<a id="sym-283516"></a>

## iree_vm_abi_v_checked_deref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 164 · function

```
iree_vm_abi_v_t * iree_vm_abi_v_checked_deref(iree_byte_span_t buffer)
```

AST · строки 164–167

```
166 Возвращает (iree_vm_abi_v_t*)buffer.data
```

<a id="sym-283517"></a>

## iree_vm_abi_v_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 168 · function

```
void iree_vm_abi_v_reset(iree_vm_abi_v_t * value)
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-283518"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 772 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(irIi,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283519"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 773 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(i,i)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283520"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 774 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(i,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283521"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 775 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(r,i)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283522"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 776 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(r,I)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283523"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 777 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(r,ii)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283524"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 778 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(r,iI)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283525"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 779 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(r,iii)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283526"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 780 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(r,iiii)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283527"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 781 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(r,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283528"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 782 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(r,rI)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283529"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 783 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(r,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283530"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 784 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rCiD,i)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283531"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 785 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rCrD,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283532"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 786 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(ri,i)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283533"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 787 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(ri,ii)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283534"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 788 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(ri,I)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283535"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 789 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(ri,f)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283536"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 790 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(ri,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283537"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 791 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(ri,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283538"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 792 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rI,i)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283539"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 793 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rI,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283540"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 794 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rI,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283541"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 795 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(riCiD,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283542"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 796 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIIiiCID,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283543"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 797 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(riCiiiD,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283544"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 798 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(riCrD,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283545"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 799 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIi,i)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283546"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 800 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIIrrii,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283547"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 801 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIirIIi,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283548"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 802 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rii,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283549"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 803 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rII,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283550"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 804 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rii,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283551"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 805 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rif,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283552"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 806 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(riii,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283553"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 807 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(riiI,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283554"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 808 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(riiI,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283555"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 809 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(riii,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283556"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 810 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(riiIi,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283557"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 811 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIiiI,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283558"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 812 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(riIiirII,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283559"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 813 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rriiiirrIIIII,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283560"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 814 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rrrr,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283561"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 815 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rrrrCrD,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283562"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 816 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(ririi,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283563"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 817 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rir,i)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283564"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 818 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rr,i)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283565"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 819 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rr,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283566"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 820 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rr,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283567"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 821 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rr,ii)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283568"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 822 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rr,iI)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283569"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 823 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rrr,iI)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283570"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 824 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rrr,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283571"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 825 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rrCrIID,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283572"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 826 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rriCiD,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283573"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 827 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rriiCID,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283574"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 828 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rriCiirIID,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283575"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 829 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rriiiiI,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283576"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 830 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rrIIiii,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283577"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 831 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rrirCID,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283578"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 832 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rrirI,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283579"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 833 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rriirII,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283580"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 834 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rrIrIIiI,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283581"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 835 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(riirIrIII,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283582"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 836 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rrIii,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283583"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 837 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rrrIii,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283584"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 838 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIrrIiiII,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283585"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 839 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rrIIIi,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283586"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 840 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rrIIiIiI,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283587"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 841 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIrrrIIIiI,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283588"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 842 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIrrrIrIII,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283589"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 843 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIrrrIrIIi,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283590"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 844 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIrrrrrrr,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283591"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 845 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIrrrIiirrr,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283592"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 846 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIrrI,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283593"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 847 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIrrr,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283594"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 848 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIrrr,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283595"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 849 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIrrrI,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283596"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 850 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIrrCrD,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283597"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 851 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(rIrrrICrIID,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283598"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 852 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(CrID,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283599"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 853 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(CrD,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283600"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 854 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(iICrD,i)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283601"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 855 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(ICrD,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283602"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 856 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(Ii,i)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283603"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 857 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(iI,I)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283604"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 858 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(iI,rr)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283605"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 859 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(iIi,I)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283606"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 860 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(iiir,i)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283607"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 861 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(ir,i)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283608"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 862 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(irII,rr)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283609"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 863 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(iiICrID,rI)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283610"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 864 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(v,i)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283611"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 865 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(v,r)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283612"></a>

## IREE_VM_ABI_DECLARE_SHIM

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims.h, строка 866 · prototype

```
IREE_VM_ABI_DECLARE_SHIM(v,v)
```

[Одноимённые определения макроса](macros.md#macro-701)

<a id="sym-283613"></a>

## iree_emitc_shim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/shims_emitc.h, строка 19 · function

```
iree_status_t iree_emitc_shim(iree_vm_stack_t * IREE_RESTRICT stack,iree_vm_native_function_flags_t flags,iree_byte_span_t args_storage,iree_byte_span_t rets_storage,iree_vm_native_function_target_emitc_t target_fn,void * IREE_RESTRICT module,void * IREE_RESTRICT module_state)
```

Возвращает результат target_fn с аргументами stack, flags, args_storage, rets_storage, module, module_state. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19–26

```
24 Возвращает target_fn(stack, flags, args_storage, rets_storage, module, module_state)
```

<a id="sym-283614"></a>

## iree_vm_wait_frame_t::IREE_TRACE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 126 · prototype

```
iree_vm_wait_frame_t::IREE_TRACE(iree_zone_id_t trace_zone;)
```

[Одноимённые определения макроса](macros.md#macro-699)

Комментарий исходника

```
Optional tracing zone that marks the beginning of the wait operation.
Waiters are expected to end this zone after leaving the wait frame.
```

<a id="sym-283615"></a>

## iree_vm_stack_frame_storage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 146 · function

```
void * iree_vm_stack_frame_storage(iree_vm_stack_frame_t * frame)
```

AST · строки 146–150

```
147 Вызывает IREE_ASSERT(frame)
148 Вызывает IREE_ASSERT_ALIGNED(frame, sizeof(iree_max_align_t))
149 Возвращает (void*)((uintptr_t)frame + sizeof(iree_vm_stack_frame_t))
```

<a id="sym-283616"></a>

## iree_vm_state_resolver_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 160 · prototype

```
iree_vm_state_resolver_t::iree_status_t(IREE_API_PTR * query_module_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-283617"></a>

## iree_vm_stack_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 210 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_stack_initialize(iree_byte_span_t storage,iree_vm_invocation_flags_t flags,iree_vm_state_resolver_t state_resolver,iree_allocator_t allocator,iree_vm_stack_t ** out_stack)
```

Комментарий исходника

```
Initializes a statically-allocated stack in |storage|.
The contents of the |storage| can be anything upon initialization and the
stack must be deinitialized with iree_vm_stack_deinitialize before the
storage is freed. The provided |allocator| is only used for stack growth
beyond the initial storage capacity and may be iree_allocator_null() to
prevent growth. Use IREE_VM_STACK_DEFAULT_SIZE for a reasonable default or
use iree_vm_stack_allocate if the input programs may exceed reason.

The provided |state_resolver| will be used to resolve a module to a module
state within a context. This will be called on function entry whenever module
transitions occur.

Example:
uint8_t stack_storage[IREE_VM_STACK_DEFAULT_SIZE];
iree_vm_stack_t* stack = NULL;
iree_vm_stack_initialize(stack_storage, ..., &stack);
...
iree_vm_stack_deinitialize(stack);
// stack_storage can now be reused/freed/etc
```

<a id="sym-283618"></a>

## iree_vm_stack_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 216 · prototype

```
IREE_API_EXPORT void iree_vm_stack_reset(iree_vm_stack_t * stack)
```

Комментарий исходника

```
Resets the stack to its initial state by popping all stack frames.
```

<a id="sym-283619"></a>

## iree_vm_stack_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 220 · prototype

```
IREE_API_EXPORT void iree_vm_stack_deinitialize(iree_vm_stack_t * stack)
```

Комментарий исходника

```
Deinitializes a statically-allocated |stack| previously initialized with
iree_vm_stack_initialize.
```

<a id="sym-283620"></a>

## iree_vm_stack_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 236 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_stack_allocate(iree_vm_invocation_flags_t flags,iree_vm_state_resolver_t state_resolver,iree_allocator_t allocator,iree_vm_stack_t ** out_stack)
```

Комментарий исходника

```
Allocates a dynamically-growable stack.

The provided |state_resolver| will be used to resolve a module to a module
state within a context. This will be called on function entry whenever module
transitions occur.

The stack will be allocated from |allocator| and returned in |out_stack|.
It must be freed with iree_vm_stack_free.

Example:
iree_vm_stack_t* stack = NULL;
iree_vm_stack_allocate(..., iree_allocator_system(), &stack);
...
iree_vm_stack_free(stack);
```

<a id="sym-283621"></a>

## iree_vm_stack_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 241 · prototype

```
IREE_API_EXPORT void iree_vm_stack_free(iree_vm_stack_t * stack)
```

Комментарий исходника

```
Frees a dynamically-allocated |stack| from iree_vm_stack_allocate.
```

<a id="sym-283622"></a>

## iree_vm_stack_allocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 245 · prototype

```
IREE_API_EXPORT iree_allocator_t iree_vm_stack_allocator(const iree_vm_stack_t * stack)
```

Реализация для этой записи пока не установлена.

<a id="sym-283623"></a>

## iree_vm_stack_invocation_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 249 · prototype

```
IREE_API_EXPORT iree_vm_invocation_flags_t iree_vm_stack_invocation_flags(const iree_vm_stack_t * stack)
```

Реализация для этой записи пока не установлена.

<a id="sym-283624"></a>

## iree_vm_stack_top

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 252 · prototype

```
IREE_API_EXPORT iree_vm_stack_frame_t * iree_vm_stack_top(iree_vm_stack_t * stack)
```

Комментарий исходника

```
Returns the top stack execution frame, ignore wait frames.
```

<a id="sym-283625"></a>

## iree_vm_stack_current_frame

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 256 · prototype

```
IREE_API_EXPORT iree_vm_stack_frame_t * iree_vm_stack_current_frame(iree_vm_stack_t * stack)
```

Комментарий исходника

```
Returns the current stack frame or nullptr if the stack is empty.
```

<a id="sym-283626"></a>

## iree_vm_stack_parent_frame

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 260 · prototype

```
IREE_API_EXPORT iree_vm_stack_frame_t * iree_vm_stack_parent_frame(iree_vm_stack_t * stack)
```

Комментарий исходника

```
Returns the parent stack frame or nullptr if the stack is empty.
```

<a id="sym-283627"></a>

## iree_vm_stack_query_module_state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 264 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_stack_query_module_state(iree_vm_stack_t * stack,iree_vm_module_t * module,iree_vm_module_state_t ** out_module_state)
```

Комментарий исходника

```
Queries the context-specific module state for the given module.
```

<a id="sym-283628"></a>

## iree_vm_stack_wait_enter

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 282 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_stack_wait_enter(iree_vm_stack_t * stack,iree_vm_wait_type_t wait_type,iree_host_size_t wait_count,iree_timeout_t timeout,iree_zone_id_t trace_zone,iree_vm_wait_frame_t ** out_wait_frame)
```

Комментарий исходника

```
Enters into the given |wait_type| operation with a capacity of |wait_count|.
May invalidate any pointers to stack frames and the only pointer that can
be assumed valid after return is the one in |out_wait_frame|.

The resulting |out_wait_frame| storage must have all wait sources populated
by the caller upon return. Callers should then return to the scheduling loop
by propagating an IREE_STATUS_DEFERRED result to ancestors.

If the caller has an open trace zone it can provide it here to then retrieve
it from iree_vm_stack_wait_leave in order to leave it.

After the wait has completed (successfully or otherwise) the scheduler must
call iree_vm_stack_wait_leave to pop the wait from the stack and resume
execution.
```

<a id="sym-283629"></a>

## iree_vm_stack_wait_leave

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 292 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_stack_wait_leave(iree_vm_stack_t * stack,iree_vm_wait_result_t * out_wait_result)
```

Комментарий исходника

```
Leaves the current wait frame on the top of the stack.
|out_wait_result| will be populated with the results of the wait, such as
IREE_STATUS_DEADLINE_EXCEEDED or IREE_STATUS_ABORTED if it failed.
If a trace zone was passed to the iree_vm_stack_wait_enter it will be
available for the caller to leave.
```

<a id="sym-283630"></a>

## iree_vm_stack_function_enter

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 303 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_stack_function_enter(iree_vm_stack_t * stack,const iree_vm_function_t * function,iree_vm_stack_frame_type_t frame_type,iree_host_size_t frame_size,iree_vm_stack_frame_cleanup_fn_t frame_cleanup_fn,iree_vm_stack_frame_t * IREE_RESTRICT * out_callee_frame)
```

Комментарий исходника

```
Enters into the given |function| and returns the callee stack frame.
May invalidate any pointers to stack frames and the only pointer that can be
assumed valid after return is the one in |out_callee_frame|.

|frame_size| can optionally be used to allocate storage within the stack for
callee data. |frame_cleanup_fn| will be called when the frame is left either
normally via an iree_vm_stack_function_leave call or if an error occurs and
the stack needs to be torn down.
```

<a id="sym-283631"></a>

## iree_vm_stack_function_leave

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 311 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_stack_function_leave(iree_vm_stack_t * stack)
```

Реализация для этой записи пока не установлена.

<a id="sym-283632"></a>

## iree_vm_stack_format_backtrace

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 314 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_stack_format_backtrace(iree_vm_stack_t * stack,iree_string_builder_t * builder)
```

Комментарий исходника

```
Formats a backtrace of the current stack to the given string |builder|.
```

<a id="sym-283633"></a>

## iree_vm_stack_annotate_backtrace

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 319 · prototype

```
IREE_API_EXPORT IREE_MUST_USE_RESULT iree_status_t iree_vm_stack_annotate_backtrace(iree_vm_stack_t * stack,iree_status_t base_status)
```

Реализация для этой записи пока не установлена.

<a id="sym-283634"></a>

## iree_vm_stack_suspend_trace_zones

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 351 · prototype

```
IREE_API_EXPORT void iree_vm_stack_suspend_trace_zones(iree_vm_stack_t * stack)
```

Комментарий исходника

```
Suspends active trace zones for all stack frames.
This returns the zone stack to a state before entering the stack. To restore
the zone stack use iree_vm_stack_resume_trace_zones.

Trace zone suspend/resume is only required if the tracing library doesn't
natively support fibers. By doing this manual zone suspend/resume we can
leave the zone stack empty and avoid out-of-order zone events.

At a yield point:
z0 = [invoke]
fiber:
z1 = [function]
z2 = [wait]
After suspend:
z0 = [invoke]
After resume:
z0 = [invoke]
fiber:
z1 = [function]
z2 = [wait]
```

<a id="sym-283635"></a>

## iree_vm_stack_resume_trace_zones

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/stack.h, строка 356 · prototype

```
IREE_API_EXPORT void iree_vm_stack_resume_trace_zones(iree_vm_stack_t * stack)
```

Комментарий исходника

```
Resumes trace zones for all stack frames.
This recovers the zone stack from a prior iree_vm_stack_suspend_trace_zones.
This is a no-op if the tracing library natively supports fibers.
```

<a id="sym-283636"></a>

## iree::vm::testing::operator <<

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/testing/test_runner.h, строка 59 · prototype

```
std::ostream & iree::vm::testing::operator <<(std::ostream & os,const VMTestParams & params)
```

Комментарий исходника

```
Allows test names to be printed nicely in gtest output.
```

<a id="sym-283637"></a>

## iree::vm::testing::VMTestRunner::SetUpTestSuite

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/testing/test_runner.h, строка 93 · function

```
void iree::vm::testing::VMTestRunner::SetUpTestSuite()
```

AST · строки 93–96

```
94 Вызывает IREE_ASSERT_OK(iree_vm_instance_create( IREE_VM_TYPE_CAPACITY_DEFAULT, iree_allocator_system(), &instance_))
```

<a id="sym-283638"></a>

## iree::vm::testing::VMTestRunner::TearDownTestSuite

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/testing/test_runner.h, строка 98 · function

```
void iree::vm::testing::VMTestRunner::TearDownTestSuite()
```

AST · строки 98–103

```
99 Если (instance_)
100   Вызывает iree_vm_instance_release(instance_)
101   Записывает в instance_ значение nullptr
```

<a id="sym-283639"></a>

## iree::vm::testing::VMTestRunner::SetUp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/testing/test_runner.h, строка 105 · function

```
void iree::vm::testing::VMTestRunner::SetUp()
```

AST · строки 105–126

```
106 Объявляет — const auto& params = this->GetParam();
109 Объявляет — std::vector<iree_vm_module_t*> modules;
112 Перебор — for (const auto& create_fn : params.prerequisite_modules)
113   Объявляет — iree_vm_module_t* prereq_module = nullptr;
114   Вызывает IREE_ASSERT_OK(create_fn(instance_, &prereq_module))
115   Вызывает prerequisite_modules_.push_back(prereq_module)
116   Вызывает modules.push_back(prereq_module)
120 Вызывает IREE_ASSERT_OK(params.create_module(instance_, &test_module_))
121 Вызывает modules.push_back(test_module_)
123 Вызывает IREE_ASSERT_OK(iree_vm_context_create_with_modules( instance_, IREE_VM_CONTEXT_FLAG_NONE, modules.size(), modules.data(), iree_allocator_system(), &context_))
```

<a id="sym-283640"></a>

## iree::vm::testing::VMTestRunner::TearDown

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/testing/test_runner.h, строка 128 · function

```
void iree::vm::testing::VMTestRunner::TearDown()
```

AST · строки 128–141

```
129 Если (context_)
130   Вызывает iree_vm_context_release(context_)
131   Записывает в context_ значение nullptr
133 Если (test_module_)
134   Вызывает iree_vm_module_release(test_module_)
135   Записывает в test_module_ значение nullptr
137 Перебор — for (auto* module : prerequisite_modules_)
138   Вызывает iree_vm_module_release(module)
140 Вызывает prerequisite_modules_.clear()
```

<a id="sym-283641"></a>

## iree::vm::testing::VMTestRunner::RunFunction

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/testing/test_runner.h, строка 147 · function

```
iree_status_t iree::vm::testing::VMTestRunner::RunFunction(const char * function_name)
```

AST · строки 147–184

```
148 Объявляет — iree_vm_function_t function;
149 Вызывает IREE_RETURN_IF_ERROR(iree_vm_module_lookup_function_by_name( test_module_, IREE_VM_FUNCTION_LINKAGE_EXPORT, iree_make_cstring_view(function_name), &function))
153 Вызывает IREE_VM_INLINE_STACK_INITIALIZE(stack, IREE_VM_CONTEXT_FLAG_NONE, iree_vm_context_state_resolver(context_), iree_allocator_system())
157 Объявляет — iree_vm_function_call_t call;
158 Вызывает memset(&call, 0, sizeof(call))
159 Записывает в call.function значение function
161 Объявляет — iree_status_t status = function.module->begin_call(function.module->self, stack, call);
166 Объявляет — constexpr int kMaxResumeCount = 10000;
167 Объявляет — int resume_count = 0;
168 Цикл с условием — while (iree_status_code(status) == IREE_STATUS_DEFERRED)
169   Вызывает iree_status_ignore(status)
170   Если (++resume_count > kMaxResumeCount)
171     Вызывает iree_vm_stack_deinitialize(stack)
172     Возвращает iree_make_status( IREE_STATUS_RESOURCE_EXHAUSTED, "resume limit (%d) exceeded for function '%s'; possible infinite " "yield loop", kMaxResumeCount, function_name)
178   Записывает в status значение function.module->resume_call(function.module->self, stack, call.results)
182 Вызывает iree_vm_stack_deinitialize(stack)
183 Возвращает status
```

<a id="sym-283642"></a>

## yieldable_test_module_yield_variadic_sum_shim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/testing/yieldable_test_module.h, строка 45 · function

```
iree_status_t yieldable_test_module_yield_variadic_sum_shim(iree_vm_stack_t * stack,iree_vm_native_function_flags_t flags,iree_byte_span_t args_storage,iree_byte_span_t rets_storage,void * target_fn,void * module,void * module_state_ptr)
```

AST с фрагментами · строки 45–133

```
49 Объявляет — yieldable_test_module_state_t* state = (yieldable_test_module_state_t*)module_state_ptr;
52 Если (flags == IREE_VM_NATIVE_FUNCTION_CALL_BEGIN)
58   Если (args_storage.data_length < sizeof(int32_t))
59     Возвращает iree_make_status( IREE_STATUS_INVALID_ARGUMENT, "argument buffer too small for segment_count; have %" PRIhsz " bytes, need at least %" PRIhsz, args_storage.data_length, sizeof(int32_t))
66   Объявляет — const uint8_t* p = args_storage.data;
67   Объявляет — int32_t segment_count;
68   Вызывает memcpy(&segment_count, p, sizeof(int32_t))
69   Обновляет p операцией += с sizeof(int32_t)
74   Если (segment_count < 0)
75     Возвращает iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "segment_count must be non-negative; got %d", segment_count)
79   Объявляет — iree_host_size_t required_size = (iree_host_size_t)(segment_count + 2) * sizeof(int32_t);
81   Если (args_storage.data_length < required_size)
82     Возвращает iree_make_status( IREE_STATUS_INVALID_ARGUMENT, "argument buffer too small for %d variadic args; have %" PRIhsz " bytes, need %" PRIhsz, segment_count, args_storage.data_length, required_size)
90   Объявляет — int32_t sum = 0;
91   Цикл — for (int32_t i = 0; i < segment_count; ++i)
92     Объявляет — int32_t value;
93     Вызывает memcpy(&value, p, sizeof(int32_t))
94     Обновляет sum операцией += с value
95     Обновляет p операцией += с sizeof(int32_t)
98   Объявляет — int32_t yield_count;
99   Вызывает memcpy(&yield_count, p, sizeof(int32_t))
102   Записывает в state->yield_count значение yield_count
103   Записывает в state->accumulator значение sum
105   Если (state->yield_count > 0)
106     Обновляет state->accumulator операцией += с 1
107     Обновляет state->yield_count операцией -= с 1
108     Возвращает iree_status_from_code(IREE_STATUS_DEFERRED)
111   Операция — typedef struct { int32_t ret; } results_t;
114   Объявляет — results_t* results = (results_t*)rets_storage.data;
115   Записывает в results->ret значение state->accumulator
116   Возвращает iree_ok_status()
120 Если (state->yield_count > 0)
121   Обновляет state->accumulator операцией += с 1
122   Обновляет state->yield_count операцией -= с 1
123   Возвращает iree_status_from_code(IREE_STATUS_DEFERRED)
127 Операция — typedef struct { int32_t ret; } results_t;
130 Объявляет — results_t* results = (results_t*)rets_storage.data;
131 Записывает в results->ret значение state->accumulator
132 Возвращает iree_ok_status()
```

<a id="sym-283643"></a>

## yieldable_test_module_yield_n_shim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/testing/yieldable_test_module.h, строка 137 · function

```
iree_status_t yieldable_test_module_yield_n_shim(iree_vm_stack_t * stack,iree_vm_native_function_flags_t flags,iree_byte_span_t args_storage,iree_byte_span_t rets_storage,void * target_fn,void * module,void * module_state_ptr)
```

AST с фрагментами · строки 137–195

```
141 Объявляет — yieldable_test_module_state_t* state = (yieldable_test_module_state_t*)module_state_ptr;
144 Если (flags == IREE_VM_NATIVE_FUNCTION_CALL_BEGIN)
146   Операция — typedef struct { int32_t arg; int32_t yield_count; } args_t;
152   Если (args_storage.data_length < sizeof(args_t))
153     Возвращает iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "argument buffer too small; have %" PRIhsz " bytes, need %" PRIhsz, args_storage.data_length, sizeof(args_t))
160   Объявляет — args_t args;
161   Вызывает memcpy(&args, args_storage.data, sizeof(args_t))
164   Записывает в state->yield_count значение args.yield_count
165   Записывает в state->accumulator значение args.arg
167   Если (state->yield_count > 0)
168     Обновляет state->accumulator операцией += с 1
169     Обновляет state->yield_count операцией -= с 1
170     Возвращает iree_status_from_code(IREE_STATUS_DEFERRED)
173   Операция — typedef struct { int32_t ret; } results_t;
176   Объявляет — results_t* results = (results_t*)rets_storage.data;
177   Записывает в results->ret значение state->accumulator
178   Возвращает iree_ok_status()
182 Если (state->yield_count > 0)
183   Обновляет state->accumulator операцией += с 1
184   Обновляет state->yield_count операцией -= с 1
185   Возвращает iree_status_from_code(IREE_STATUS_DEFERRED)
189 Операция — typedef struct { int32_t ret; } results_t;
192 Объявляет — results_t* results = (results_t*)rets_storage.data;
193 Записывает в results->ret значение state->accumulator
194 Возвращает iree_ok_status()
```

<a id="sym-283644"></a>

## yieldable_test_module_alloc_state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/testing/yieldable_test_module.h, строка 198 · function

```
iree_status_t IREE_API_PTR yieldable_test_module_alloc_state(void * self,iree_allocator_t allocator,iree_vm_module_state_t ** out_module_state)
```

AST · строки 198–207

```
200 Объявляет — yieldable_test_module_state_t* state = NULL;
201 Вызывает IREE_RETURN_IF_ERROR( iree_allocator_malloc(allocator, sizeof(*state), (void**)&state))
203 Вызывает memset(state, 0, sizeof(*state))
204 Записывает в state->allocator значение allocator
205 Записывает в *out_module_state значение (iree_vm_module_state_t*)state
206 Возвращает iree_ok_status()
```

<a id="sym-283645"></a>

## yieldable_test_module_free_state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/testing/yieldable_test_module.h, строка 209 · function

```
void IREE_API_PTR yieldable_test_module_free_state(void * self,iree_vm_module_state_t * module_state)
```

AST · строки 209–214

```
211 Объявляет — yieldable_test_module_state_t* state = (yieldable_test_module_state_t*)module_state;
213 Вызывает iree_allocator_free(state->allocator, state)
```

<a id="sym-283646"></a>

## IREE_ARRAYSIZE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/testing/yieldable_test_module.h, строка 231 · prototype

```
static_assert (==IREE_ARRAYSIZE (yieldable_test_module_exports_),"function pointer table must be 1:1 with exports") IREE_ARRAYSIZE(yieldable_test_module_funcs_)
```

[Одноимённые определения макроса](macros.md#macro-696)

<a id="sym-283647"></a>

## yieldable_test_module_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/testing/yieldable_test_module.h, строка 251 · function

```
iree_status_t yieldable_test_module_create(iree_vm_instance_t * instance,iree_allocator_t allocator,iree_vm_module_t ** out_module)
```

AST · строки 251–261

```
254 Объявляет — iree_vm_module_t interface;
255 Вызывает IREE_RETURN_IF_ERROR(iree_vm_module_initialize(&interface, NULL))
256 Записывает в interface.alloc_state значение yieldable_test_module_alloc_state
257 Записывает в interface.free_state значение yieldable_test_module_free_state
258 Возвращает iree_vm_native_module_create(&interface, &yieldable_test_module_descriptor_, instance, allocator, out_module)
```

<a id="sym-283648"></a>

## iree_vm_type_def_equal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/type_def.h, строка 55 · function

```
bool iree_vm_type_def_equal(iree_vm_type_def_t a,iree_vm_type_def_t b)
```

AST · строки 55–59

```
57 Возвращает a.value_type_bits == b.value_type_bits && a.ref_type_bits == b.ref_type_bits
```

<a id="sym-283649"></a>

## iree_vm_make_undefined_type_def

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/type_def.h, строка 61 · function

```
iree_vm_type_def_t iree_vm_make_undefined_type_def(void)
```

AST · строки 61–66

```
62 Объявляет — iree_vm_type_def_t result;
63 Записывает в result.value_type_bits значение IREE_VM_VALUE_TYPE_NONE
64 Записывает в result.ref_type_bits значение IREE_VM_REF_TYPE_NULL
65 Возвращает result
```

<a id="sym-283650"></a>

## iree_vm_make_value_type_def

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/type_def.h, строка 68 · function

```
iree_vm_type_def_t iree_vm_make_value_type_def(iree_vm_value_type_t value_type)
```

AST · строки 68–74

```
70 Объявляет — iree_vm_type_def_t result;
71 Записывает в result.value_type_bits значение value_type
72 Записывает в result.ref_type_bits значение IREE_VM_REF_TYPE_NULL
73 Возвращает result
```

<a id="sym-283651"></a>

## iree_vm_make_ref_type_def

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/type_def.h, строка 76 · function

```
iree_vm_type_def_t iree_vm_make_ref_type_def(iree_vm_ref_type_t ref_type)
```

AST · строки 76–82

```
78 Объявляет — iree_vm_type_def_t result;
79 Записывает в result.value_type_bits значение IREE_VM_VALUE_TYPE_NONE
80 Записывает в result.ref_type_bits значение ref_type >> IREE_VM_REF_TYPE_TAG_BITS
81 Возвращает result
```

<a id="sym-283652"></a>

## iree_vm_value_make_none

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/value.h, строка 64 · function

```
iree_vm_value_t iree_vm_value_make_none()
```

AST · строки 64–68

```
65 Объявляет — iree_vm_value_t result;
66 Записывает в result.type значение IREE_VM_VALUE_TYPE_NONE
67 Возвращает result
```

<a id="sym-283653"></a>

## iree_vm_value_make_i8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/value.h, строка 70 · function

```
iree_vm_value_t iree_vm_value_make_i8(int8_t value)
```

AST · строки 70–75

```
71 Объявляет — iree_vm_value_t result;
72 Записывает в result.type значение IREE_VM_VALUE_TYPE_I8
73 Записывает в result.i8 значение value
74 Возвращает result
```

<a id="sym-283654"></a>

## iree_vm_value_make_i16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/value.h, строка 77 · function

```
iree_vm_value_t iree_vm_value_make_i16(int16_t value)
```

AST · строки 77–82

```
78 Объявляет — iree_vm_value_t result;
79 Записывает в result.type значение IREE_VM_VALUE_TYPE_I16
80 Записывает в result.i16 значение value
81 Возвращает result
```

<a id="sym-283655"></a>

## iree_vm_value_make_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/value.h, строка 84 · function

```
iree_vm_value_t iree_vm_value_make_i32(int32_t value)
```

AST · строки 84–89

```
85 Объявляет — iree_vm_value_t result;
86 Записывает в result.type значение IREE_VM_VALUE_TYPE_I32
87 Записывает в result.i32 значение value
88 Возвращает result
```

<a id="sym-283656"></a>

## iree_vm_value_get_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/value.h, строка 92 · function

```
int32_t iree_vm_value_get_i32(iree_vm_value_t * value)
```

AST · строки 92–94

```
93 Возвращает value->i32
```

<a id="sym-283657"></a>

## iree_vm_value_make_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/value.h, строка 96 · function

```
iree_vm_value_t iree_vm_value_make_i64(int64_t value)
```

AST · строки 96–101

```
97 Объявляет — iree_vm_value_t result;
98 Записывает в result.type значение IREE_VM_VALUE_TYPE_I64
99 Записывает в result.i64 значение value
100 Возвращает result
```

<a id="sym-283658"></a>

## iree_vm_value_get_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/value.h, строка 104 · function

```
int64_t iree_vm_value_get_i64(iree_vm_value_t * value)
```

AST · строки 104–106

```
105 Возвращает value->i64
```

<a id="sym-283659"></a>

## iree_vm_value_make_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/value.h, строка 108 · function

```
iree_vm_value_t iree_vm_value_make_f32(float value)
```

AST · строки 108–113

```
109 Объявляет — iree_vm_value_t result;
110 Записывает в result.type значение IREE_VM_VALUE_TYPE_F32
111 Записывает в result.f32 значение value
112 Возвращает result
```

<a id="sym-283660"></a>

## iree_vm_value_get_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/value.h, строка 116 · function

```
float iree_vm_value_get_f32(iree_vm_value_t * value)
```

AST · строки 116–118

```
117 Возвращает value->f32
```

<a id="sym-283661"></a>

## iree_vm_value_make_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/value.h, строка 120 · function

```
iree_vm_value_t iree_vm_value_make_f64(double value)
```

AST · строки 120–125

```
121 Объявляет — iree_vm_value_t result;
122 Записывает в result.type значение IREE_VM_VALUE_TYPE_F64
123 Записывает в result.f64 значение value
124 Возвращает result
```

<a id="sym-283662"></a>

## iree_vm_value_get_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/value.h, строка 128 · function

```
double iree_vm_value_get_f64(iree_vm_value_t * value)
```

AST · строки 128–130

```
129 Возвращает value->f64
```

<a id="sym-283663"></a>

## iree_vm_variant_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/variant.h, строка 38 · function

```
iree_vm_variant_t iree_vm_variant_empty(void)
```

AST · строки 38–43

```
39 Объявляет — iree_vm_variant_t result;
40 Записывает в result.type значение iree_vm_make_undefined_type_def()
41 Записывает в result.ref значение iree_vm_ref_null()
42 Возвращает result
```

<a id="sym-283664"></a>

## iree_vm_variant_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/variant.h, строка 46 · function

```
bool iree_vm_variant_is_empty(iree_vm_variant_t variant)
```

Возвращает результат iree_vm_type_def_is_variant с аргументами variant.type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–48

```
47 Возвращает iree_vm_type_def_is_variant(variant.type)
```

<a id="sym-283665"></a>

## iree_vm_variant_is_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/variant.h, строка 51 · function

```
bool iree_vm_variant_is_value(iree_vm_variant_t variant)
```

Возвращает результат iree_vm_type_def_is_value с аргументами variant.type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–53

```
52 Возвращает iree_vm_type_def_is_value(variant.type)
```

<a id="sym-283666"></a>

## iree_vm_variant_is_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/variant.h, строка 56 · function

```
bool iree_vm_variant_is_ref(iree_vm_variant_t variant)
```

Возвращает результат iree_vm_type_def_is_ref с аргументами variant.type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает iree_vm_type_def_is_ref(variant.type)
```

<a id="sym-283667"></a>

## iree_vm_make_variant_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/variant.h, строка 61 · function

```
iree_vm_variant_t iree_vm_make_variant_value(iree_vm_value_t value)
```

AST · строки 61–68

```
63 Объявляет — iree_vm_variant_t result = iree_vm_variant_empty();
64 Записывает в result.type.value_type_bits значение value.type
65 Вызывает memcpy(result.value_storage, value.value_storage, sizeof(result.value_storage))
67 Возвращает result
```

<a id="sym-283668"></a>

## iree_vm_make_variant_ref_assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/variant.h, строка 71 · function

```
iree_vm_variant_t iree_vm_make_variant_ref_assign(iree_vm_ref_t ref)
```

AST · строки 71–77

```
73 Объявляет — iree_vm_variant_t result = iree_vm_variant_empty();
74 Записывает в result.type.ref_type_bits значение ref.type >> IREE_VM_REF_TYPE_TAG_BITS
75 Записывает в result.ref значение ref
76 Возвращает result
```

<a id="sym-283669"></a>

## iree_vm_variant_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/variant.h, строка 82 · function

```
iree_vm_value_t iree_vm_variant_value(iree_vm_variant_t variant)
```

AST · строки 82–88

```
83 Объявляет — iree_vm_value_t value;
84 Записывает в value.type значение (iree_vm_value_type_t)variant.type.value_type_bits
85 Вызывает memcpy(value.value_storage, variant.value_storage, sizeof(value.value_storage))
87 Возвращает value
```

<a id="sym-283670"></a>

## iree_vm_variant_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/variant.h, строка 91 · function

```
void iree_vm_variant_reset(iree_vm_variant_t * variant)
```

AST · строки 91–97

```
92 Если (!variant)
92   Завершает вызов без значения
93 Если (iree_vm_variant_is_ref(*variant))
94   Вызывает iree_vm_ref_release(&variant->ref)
96 Записывает в *variant значение iree_vm_variant_empty()
```

<a id="sym-283671"></a>

## NNEMlirApi::NNEMlirStatusCode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools.h, строка 59 · prototype

```
NNEMlirApi::NNEMlirStatusCode(NNEMLIR_CALL * GetStatusCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-283672"></a>

## NNEMlirApi::NNEMlirContext

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools.h, строка 62 · prototype

```
NNEMlirApi::NNEMlirContext(NNEMLIR_CALL * CreateContext)
```

Комментарий исходника

```
Context & parsing
```

<a id="sym-283673"></a>

## NNEMlirApi::NNEMlirStatus

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools.h, строка 63 · prototype

```
NNEMlirApi::NNEMlirStatus(NNEMLIR_CALL * ParseModuleFromBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-283674"></a>

## NNEMlirApi::NNEMlirStatus

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools.h, строка 64 · prototype

```
NNEMlirApi::NNEMlirStatus(NNEMLIR_CALL * ParseModuleFromFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-283675"></a>

## NNEMlirApi::size_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools.h, строка 67 · prototype

```
NNEMlirApi::size_t(NNEMLIR_CALL * GetPublicFunctionCount)
```

Комментарий исходника

```
Module-level introspection
```

<a id="sym-283676"></a>

## NNEMlirApi::NNEMlirFunction

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools.h, строка 68 · prototype

```
NNEMlirApi::NNEMlirFunction(NNEMLIR_CALL * GetPublicFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-283677"></a>

## NNEMlirApi::size_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools.h, строка 72 · prototype

```
NNEMlirApi::size_t(NNEMLIR_CALL * GetInputCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-283678"></a>

## NNEMlirApi::size_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools.h, строка 73 · prototype

```
NNEMlirApi::size_t(NNEMLIR_CALL * GetResultCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-283679"></a>

## NNEMlirApi::NNEMlirValue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools.h, строка 74 · prototype

```
NNEMlirApi::NNEMlirValue(NNEMLIR_CALL * GetInputValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-283680"></a>

## NNEMlirApi::NNEMlirValue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools.h, строка 75 · prototype

```
NNEMlirApi::NNEMlirValue(NNEMLIR_CALL * GetResultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-283681"></a>

## NNEMlirApi::size_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools.h, строка 81 · prototype

```
NNEMlirApi::size_t(NNEMLIR_CALL * GetShape)
```

Реализация для этой записи пока не установлена.

<a id="sym-283682"></a>

## NNEMlirGetInterface

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools.h, строка 93 · prototype

```
NNEMLIR_API const NNEMlirApi * NNEMLIR_CALL NNEMlirGetInterface(uint32_t MinVersion)
```

Комментарий исходника

```
Returns a pointer to the global NNEMlirApi or nullptr if the requested
minimum ABI version is newer than the implementation.
```

<a id="sym-283683"></a>

## NNEMlirTools::ThrowError

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 35 · function

```
void NNEMlirTools::ThrowError(const std::string & Message)
```

Передаёт управление NNEMLIR_CXX_API_THROW с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает NNEMLIR_CXX_API_THROW(Message)
```

<a id="sym-283684"></a>

## NNEMlirTools::Api::Instance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 43 · function

```
const Api & NNEMlirTools::Api::Instance()
```

Границы Ctags · строки 43–52

```
45 Если (!ApiPtr)
47   Вызывает ThrowError("Api::Initialize() has not been called")
50 Объявляет — static Api _Api;
51 Возвращает _Api
```

<a id="sym-283685"></a>

## NNEMlirTools::Api::Initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 54 · function

```
void NNEMlirTools::Api::Initialize(const NNEMlirApi * Ptr)
```

AST · строки 54–62

```
56 Если (ApiPtr && ApiPtr != Ptr)
58   Вызывает ThrowError("Api already initialised with a different table")
61 Записывает в ApiPtr значение Ptr
```

<a id="sym-283686"></a>

## NNEMlirTools::Api::operator ->

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 64 · function

```
const NNEMlirApi * NNEMlirTools::Api::operator ->() const
```

AST · строки 64–64

```
64 Возвращает ApiPtr
```

<a id="sym-283687"></a>

## NNEMlirTools::Api::Api

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 69 · function

```
NNEMlirTools::Api::Api()
```

AST · строки 69–71

```
69 Пустое тело функции.
```

<a id="sym-283688"></a>

## NNEMlirTools::Api::Api

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 74 · prototype

```
NNEMlirTools::Api::Api(const Api &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-283689"></a>

## NNEMlirTools::Api::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 75 · prototype

```
Api & NNEMlirTools::Api::operator =(const Api &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-283690"></a>

## NNEMlirTools::Release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 81 · function

```
void NNEMlirTools::Release(NNEMlirStatus Sts)
```

AST · строки 81–81

```
81 Вызывает Api::Instance()->ReleaseStatus(Sts)
```

<a id="sym-283691"></a>

## NNEMlirTools::Release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 82 · function

```
void NNEMlirTools::Release(NNEMlirContext Ctx)
```

AST · строки 82–82

```
82 Вызывает Api::Instance()->ReleaseContext(Ctx)
```

<a id="sym-283692"></a>

## NNEMlirTools::Release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 83 · function

```
void NNEMlirTools::Release(NNEMlirModule Mod)
```

AST · строки 83–83

```
83 Вызывает Api::Instance()->ReleaseModule(Mod)
```

<a id="sym-283693"></a>

## NNEMlirTools::Release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 84 · function

```
void NNEMlirTools::Release(NNEMlirFunction Func)
```

AST · строки 84–84

```
84 Вызывает Api::Instance()->ReleaseFunction(Func)
```

<a id="sym-283694"></a>

## NNEMlirTools::Release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 85 · function

```
void NNEMlirTools::Release(NNEMlirValue Val)
```

AST · строки 85–85

```
85 Вызывает Api::Instance()->ReleaseValue(Val)
```

<a id="sym-283695"></a>

## NNEMlirTools::UniqueHandle::UniqueHandle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 92 · prototype

```
NNEMlirTools::UniqueHandle::UniqueHandle()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-283696"></a>

## NNEMlirTools::UniqueHandle::UniqueHandle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 93 · function

```
NNEMlirTools::UniqueHandle::UniqueHandle(T Hdl)
```

AST · строки 93–93

```
93 Инициализирует — : Handle(Hdl)
93 Пустое тело функции.
```

<a id="sym-283697"></a>

## NNEMlirTools::UniqueHandle::~UniqueHandle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 95 · function

```
NNEMlirTools::UniqueHandle::~UniqueHandle()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Reset()
```

<a id="sym-283698"></a>

## NNEMlirTools::UniqueHandle::UniqueHandle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 100 · function

```
NNEMlirTools::UniqueHandle::UniqueHandle(UniqueHandle && Other)
```

AST · строки 100–100

```
100 Инициализирует — : Handle(std::exchange(Other.Handle, T{}))
100 Пустое тело функции.
```

<a id="sym-283699"></a>

## NNEMlirTools::UniqueHandle::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 102 · function

```
UniqueHandle & NNEMlirTools::UniqueHandle::operator =(UniqueHandle && Other)
```

Границы Ctags · строки 102–109

```
104 Если (this != &Other)
106   Вызывает Reset(Other.Release())
108 Возвращает *this
```

<a id="sym-283700"></a>

## NNEMlirTools::UniqueHandle::Reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 111 · function

```
void NNEMlirTools::UniqueHandle::Reset(T NewHandle=T{})
```

AST · строки 111–119

```
113 Если (Handle)
115   Вызывает NNEMlirTools::Release(Handle)
118 Записывает в Handle значение NewHandle
```

<a id="sym-283701"></a>

## NNEMlirTools::UniqueHandle::Release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 121 · function

```
T NNEMlirTools::UniqueHandle::Release()
```

Возвращает результат std::exchange с аргументами Handle, T{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает std::exchange(Handle, T{})
```

<a id="sym-283702"></a>

## NNEMlirTools::UniqueHandle::UniqueHandle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 127 · prototype

```
NNEMlirTools::UniqueHandle::UniqueHandle(const UniqueHandle &)
```

Явное объявление · строки 127–127

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-283703"></a>

## NNEMlirTools::UniqueHandle::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 128 · prototype

```
UniqueHandle & NNEMlirTools::UniqueHandle::operator =(const UniqueHandle &)
```

Явное объявление · строки 128–128

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-283704"></a>

## NNEMlirTools::UniqueHandle::Get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 130 · function

```
T NNEMlirTools::UniqueHandle::Get() const
```

AST · строки 130–130

```
130 Возвращает Handle
```

<a id="sym-283705"></a>

## NNEMlirTools::UniqueHandle::operator bool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 131 · function

```
NNEMlirTools::UniqueHandle::operator bool() const
```

Границы Ctags · строки 131–131

```
131 Возвращает Handle != T{}
```

<a id="sym-283706"></a>

## NNEMlirTools::Status::Status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 144 · function

```
NNEMlirTools::Status::Status(NNEMlirStatus Sts)
```

AST · строки 144–147

```
144 Инициализирует — : UniqueHandle<NNEMlirStatus>(Sts)
146 Вызывает assert(Sts && "NNEMlirStatus handle must not be null")
```

<a id="sym-283707"></a>

## NNEMlirTools::Status::operator bool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 150 · function

```
NNEMlirTools::Status::operator bool() const
```

Границы Ctags · строки 150–153

```
152 Возвращает Api::Instance()->GetStatusCode(Get()) == NNEMLIR_SUCCESS
```

<a id="sym-283708"></a>

## NNEMlirTools::Status::GetMessage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 156 · function

```
std::string NNEMlirTools::Status::GetMessage() const
```

AST · строки 156–159

```
158 Возвращает Api::Instance()->StatusToString(Get())
```

<a id="sym-283709"></a>

## NNEMlirTools::Context::Context

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 166 · function

```
NNEMlirTools::Context::Context()
```

AST · строки 166–172

```
166 Инициализирует — : UniqueHandle<NNEMlirContext>(Api::Instance()->CreateContext())
168 Если (!Get())
170   Вызывает ThrowError("Failed to create context.")
```

<a id="sym-283710"></a>

## NNEMlirTools::Module::ParseFromFile

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 179 · function

```
Module NNEMlirTools::Module::ParseFromFile(const Context & Ctx,const char * Path)
```

AST · строки 179–188

```
181 Объявляет — NNEMlirModule Mod{};
182 Объявляет — const Status Sts = Api::Instance()->ParseModuleFromFile(Ctx.Get(), Path, &Mod);
183 Если (!Sts)
185   Вызывает ThrowError(Sts.GetMessage())
187 Возвращает Module(Mod)
```

<a id="sym-283711"></a>

## NNEMlirTools::Module::ParseFromBuffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 191 · function

```
Module NNEMlirTools::Module::ParseFromBuffer(const Context & Ctx,const char * Data,size_t Length)
```

AST · строки 191–200

```
193 Объявляет — NNEMlirModule Mod{};
194 Объявляет — const Status Sts = Api::Instance()->ParseModuleFromBuffer(Ctx.Get(), Data, Length, &Mod);
195 Если (!Sts)
197   Вызывает ThrowError(Sts.GetMessage())
199 Возвращает Module(Mod)
```

<a id="sym-283712"></a>

## NNEMlirTools::Module::GetFunctionCount

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 203 · function

```
size_t NNEMlirTools::Module::GetFunctionCount() const
```

AST · строки 203–206

```
205 Возвращает Api::Instance()->GetPublicFunctionCount(Get())
```

<a id="sym-283713"></a>

## NNEMlirTools::Module::GetFunction

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 209 · prototype

```
Function NNEMlirTools::Module::GetFunction(size_t Index) const
```

[Разбор связанной реализации](symbols-0284.md#sym-283731)

Комментарий исходника

```
Retrieve a public function by index
```

<a id="sym-283714"></a>

## NNEMlirTools::Module::GetFunctions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 212 · prototype

```
std::vector<Function> NNEMlirTools::Module::GetFunctions() const
```

[Разбор связанной реализации](symbols-0284.md#sym-283732)

Комментарий исходника

```
Get a vector containing all public functions
```

<a id="sym-283715"></a>

## NNEMlirTools::Module::Module

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 215 · function

```
NNEMlirTools::Module::Module(NNEMlirModule Mod)
```

AST · строки 215–218

```
215 Инициализирует — : UniqueHandle<NNEMlirModule>(Mod)
217 Вызывает assert(Mod && "NNEMlirModule handle must not be null")
```

<a id="sym-283716"></a>

## NNEMlirTools::Function::GetName

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 226 · function

```
std::string NNEMlirTools::Function::GetName() const
```

AST · строки 226–230

```
228 Объявляет — const char* Name = Api::Instance()->GetFunctionName(Get());
229 Возвращает Name ? Name : ""
```

<a id="sym-283717"></a>

## NNEMlirTools::Function::GetInputCount

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 233 · function

```
size_t NNEMlirTools::Function::GetInputCount() const
```

AST · строки 233–236

```
235 Возвращает Api::Instance()->GetInputCount(Get())
```

<a id="sym-283718"></a>

## NNEMlirTools::Function::GetInput

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 239 · prototype

```
Value NNEMlirTools::Function::GetInput(size_t Index) const
```

[Разбор связанной реализации](symbols-0284.md#sym-283733)

Комментарий исходника

```
Get an input argument by index
```

<a id="sym-283719"></a>

## NNEMlirTools::Function::GetInputs

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 242 · prototype

```
std::vector<Value> NNEMlirTools::Function::GetInputs() const
```

[Разбор связанной реализации](symbols-0284.md#sym-283734)

Комментарий исходника

```
Get a vector with the input arguments
```

<a id="sym-283720"></a>

## NNEMlirTools::Function::GetResultCount

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 245 · function

```
size_t NNEMlirTools::Function::GetResultCount() const
```

AST · строки 245–248

```
247 Возвращает Api::Instance()->GetResultCount(Get())
```

<a id="sym-283721"></a>

## NNEMlirTools::Function::GetResult

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 251 · prototype

```
Value NNEMlirTools::Function::GetResult(size_t Index) const
```

[Разбор связанной реализации](symbols-0284.md#sym-283735)

Комментарий исходника

```
Get a result by index
```

<a id="sym-283722"></a>

## NNEMlirTools::Function::GetResults

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 254 · prototype

```
std::vector<Value> NNEMlirTools::Function::GetResults() const
```

[Разбор связанной реализации](symbols-0284.md#sym-283736)

Комментарий исходника

```
Get a vector with the results
```

<a id="sym-283723"></a>

## NNEMlirTools::Function::Function

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 258 · function

```
NNEMlirTools::Function::Function(NNEMlirFunction Fn)
```

AST · строки 258–261

```
258 Инициализирует — : UniqueHandle<NNEMlirFunction>(Fn)
260 Вызывает assert(Fn && "NNEMlirFunction handle must not be null")
```

<a id="sym-283724"></a>

## NNEMlirTools::Value::GetElementType

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 269 · function

```
std::string NNEMlirTools::Value::GetElementType() const
```

AST · строки 269–272

```
270 Объявляет — const char* Type = Api::Instance()->GetElementTypeText(Get());
271 Возвращает Type ? Type : ""
```

<a id="sym-283725"></a>

## NNEMlirTools::Value::GetShapeTypeText

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 275 · function

```
std::string NNEMlirTools::Value::GetShapeTypeText() const
```

AST · строки 275–289

```
276 Объявляет — const std::vector<int64_t> Shape = GetShape();
277 Объявляет — const std::string ElementType = GetElementType();
279 Объявляет — std::string Result;
280 Цикл — for (size_t i = 0; i < Shape.size(); i++)
282   Если (i)
282     Вызывает Result.push_back('x')
283   Обновляет Result операцией += с (Shape[i] < 0 ? "?" : std::to_string(Shape[i]))
285 Если (!Result.empty())
285   Вызывает Result.push_back('x')
286 Обновляет Result операцией += с ElementType
288 Возвращает Result
```

<a id="sym-283726"></a>

## NNEMlirTools::Value::GetName

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 292 · function

```
std::string NNEMlirTools::Value::GetName() const
```

AST · строки 292–295

```
293 Объявляет — const char* Name = Api::Instance()->GetValueName(Get());
294 Возвращает Name ? Name : ""
```

<a id="sym-283727"></a>

## NNEMlirTools::Value::GetRank

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 298 · function

```
size_t NNEMlirTools::Value::GetRank() const
```

AST · строки 298–301

```
300 Возвращает Api::Instance()->GetShape(Get(), nullptr, 0)
```

<a id="sym-283728"></a>

## NNEMlirTools::Value::GetShape

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 304 · function

```
std::vector<int64_t> NNEMlirTools::Value::GetShape() const
```

AST · строки 304–313

```
305 Объявляет — const size_t Rank = GetRank();
307 Объявляет — std::vector<int64_t> Result(Rank);
308 Если (Rank)
310   Вызывает Api::Instance()->GetShape(Get(), Result.data(), Rank)
312 Возвращает Result
```

<a id="sym-283729"></a>

## NNEMlirTools::Value::GetShape

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 316 · function

```
size_t NNEMlirTools::Value::GetShape(int64_t * ShapeArray,size_t Capacity) const
```

AST · строки 316–318

```
317 Возвращает Api::Instance()->GetShape(Get(), ShapeArray, Capacity)
```

<a id="sym-283730"></a>

## NNEMlirTools::Value::Value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 322 · function

```
NNEMlirTools::Value::Value(NNEMlirValue Val)
```

AST · строки 322–325

```
322 Инициализирует — : UniqueHandle<NNEMlirValue>(Val)
324 Вызывает assert(Val && "NNEMlirValue handle must not be null")
```

<a id="sym-283731"></a>

## NNEMlirTools::Module::GetFunction

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 328 · function

```
Function NNEMlirTools::Module::GetFunction(size_t Index) const
```

AST · строки 328–335

```
330 Если (Index >= GetFunctionCount())
332   Вызывает ThrowError("GetFunction index out of range")
334 Возвращает Function(Api::Instance()->GetPublicFunction(Get(), Index))
```

<a id="sym-283732"></a>

## NNEMlirTools::Module::GetFunctions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 337 · function

```
std::vector<Function> NNEMlirTools::Module::GetFunctions() const
```

AST · строки 337–349

```
339 Объявляет — const size_t NumFuns = GetFunctionCount();
341 Объявляет — std::vector<Function> Result;
342 Вызывает Result.reserve(NumFuns)
343 Цикл — for (size_t i = 0; i < NumFuns; i++)
345   Вызывает Result.push_back(GetFunction(i))
348 Возвращает Result
```

<a id="sym-283733"></a>

## NNEMlirTools::Function::GetInput

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 351 · function

```
Value NNEMlirTools::Function::GetInput(size_t Index) const
```

AST · строки 351–359

```
353 Если (Index >= GetInputCount())
355   Вызывает ThrowError("input index out of range")
358 Возвращает Value(Api::Instance()->GetInputValue(Get(), Index))
```

<a id="sym-283734"></a>

## NNEMlirTools::Function::GetInputs

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 361 · function

```
std::vector<Value> NNEMlirTools::Function::GetInputs() const
```

AST · строки 361–373

```
363 Объявляет — const size_t NumInputs = GetInputCount();
365 Объявляет — std::vector<Value> Result;
366 Вызывает Result.reserve(NumInputs)
367 Цикл — for (size_t i = 0; i < NumInputs; i++)
369   Вызывает Result.push_back(GetInput(i))
372 Возвращает Result
```

<a id="sym-283735"></a>

## NNEMlirTools::Function::GetResult

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 375 · function

```
Value NNEMlirTools::Function::GetResult(size_t Index) const
```

AST · строки 375–383

```
377 Если (Index >= GetResultCount())
379   Вызывает ThrowError("result index out of range")
382 Возвращает Value(Api::Instance()->GetResultValue(Get(), Index))
```

<a id="sym-283736"></a>

## NNEMlirTools::Function::GetResults

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/NNEMlirTools/Internal/NNEMlirTools_cxx_api.h, строка 385 · function

```
std::vector<Value> NNEMlirTools::Function::GetResults() const
```

AST · строки 385–397

```
387 Объявляет — const size_t NumResults = GetResultCount();
389 Объявляет — std::vector<Value> Result;
390 Вызывает Result.reserve(NumResults)
391 Цикл — for (size_t i = 0; i < NumResults; i++)
393   Вызывает Result.push_back(GetResult(i))
396 Возвращает Result
```

<a id="sym-283737"></a>

## ApplyBatchNormalization

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersBatchNormalization.usf, строка 19 · function

```
WORK_TYPE ApplyBatchNormalization(WORK_TYPE x,WORK_TYPE input_mean,WORK_TYPE input_var,WORK_TYPE scale,WORK_TYPE bias)
```

AST · строки 19–24

```
22 Возвращает (x - input_mean) / sqrt(input_var + Epsilon) * scale + bias
```

<a id="sym-283738"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersBroadcastHelper.ush, строка 5 · function

```
void DivMod(uint op1,uint op2,out uint q,out uint r)
```

AST · строки 5–9

```
7 Записывает в q значение op1 / op2
8 Записывает в r значение op1 - (q * op2)
```

<a id="sym-283739"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersConv.usf, строка 248 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Комментарий исходника

```
Sync the group before doing any computation
```

<a id="sym-283740"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersConv.usf, строка 293 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Комментарий исходника

```
Sync the group before continuing any load
```

<a id="sym-283741"></a>

## ReadLDSWeights

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersConvMatmul.usf, строка 39 · function

```
WORK_TYPE ReadLDSWeights(int inputChannel,int outputChannel)
```

AST · строки 39–42

```
41 Возвращает LDSBuffer[LDS_IC * TG_OP + inputChannel * TG_OC + outputChannel]
```

<a id="sym-283742"></a>

## WriteLDSWeights

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersConvMatmul.usf, строка 44 · function

```
void WriteLDSWeights(int inputChannel,int outputChannel,WORK_TYPE value)
```

AST · строки 44–47

```
46 Записывает в LDSBuffer[LDS_IC * TG_OP + inputChannel * TG_OC + outputChannel] значение value
```

<a id="sym-283743"></a>

## ReadLDSInputs

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersConvMatmul.usf, строка 49 · function

```
WORK_TYPE ReadLDSInputs(int inputChannel,int outputPixel)
```

AST · строки 49–52

```
51 Возвращает LDSBuffer[inputChannel * TG_OP + outputPixel]
```

<a id="sym-283744"></a>

## WriteLDSInputs

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersConvMatmul.usf, строка 54 · function

```
void WriteLDSInputs(int inputChannel,int outputPixel,WORK_TYPE value)
```

AST · строки 54–57

```
56 Записывает в LDSBuffer[inputChannel * TG_OP + outputPixel] значение value
```

<a id="sym-283745"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersConvMatmul.usf, строка 164 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-283746"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersConvMatmul.usf, строка 197 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-283747"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersConvMatmul.usf, строка 219 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-283748"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersConvTranspose.usf, строка 274 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Комментарий исходника

```
Sync the group before doing any computation
```

<a id="sym-283749"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersConvTranspose.usf, строка 323 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Комментарий исходника

```
Sync the group before continuing any load
```

<a id="sym-283750"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersConvWinogradMMM.usf, строка 101 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-283751"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersConvWinogradMMM.usf, строка 129 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-283752"></a>

## GetScanInput

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 102 · function

```
WORK_TYPE GetScanInput(uint IdxWithinAxis,uint ScanStartGlobalIdx)
```

AST · строки 102–105

```
104 Возвращает Input[ ScanStartGlobalIdx + IdxWithinAxis * AxisStride ]
```

<a id="sym-283753"></a>

## SetScanOutput

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 107 · function

```
void SetScanOutput(uint IdxWithinAxis,WORK_TYPE Value,uint ScanStartGlobalIdx)
```

AST · строки 107–110

```
109 Записывает в Output[ ScanStartGlobalIdx + IdxWithinAxis * AxisStride ] значение Value
```

<a id="sym-283754"></a>

## GetWaveIndex

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 112 · function

```
uint GetWaveIndex(uint GroupThreadID)
```

AST · строки 112–115

```
114 Возвращает GroupThreadID / WaveGetLaneCount()
```

<a id="sym-283755"></a>

## PartitionOffset

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 117 · function

```
uint PartitionOffset(uint PartitionIndex)
```

AST · строки 117–120

```
119 Возвращает PartitionIndex * PARTITION_SIZE
```

<a id="sym-283756"></a>

## WavePartitionOffset

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 122 · function

```
uint WavePartitionOffset(uint GroupThreadID)
```

AST · строки 122–125

```
124 Возвращает GetWaveIndex(GroupThreadID) * VALUES_PER_THREAD * WaveGetLaneCount()
```

<a id="sym-283757"></a>

## WaveScanReduce

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 132 · function

```
void WaveScanReduce(uint GroupThreadID,uint PartitionIndex,uint ScanStartGlobalIdx,bool bPartial)
```

AST с фрагментами · строки 132–154

```
134 Объявляет — const uint ShiftLaneIdx = WaveGetLaneIndex() != 0u ? (WaveGetLaneIndex() - 1u) : (WaveGetLaneCount() - 1u);
135 Объявляет — const uint PartialSize = NumScanValues - PartitionOffset(PartitionIndex);
136 Объявляет — WORK_TYPE Aggregate = 0;
138 Фрагмент с неоднозначным синтаксисом — [unroll]
139 Цикл — for (uint Idx = WaveGetLaneIndex() + WavePartitionOffset(GroupThreadID), WordIdx = 0; WordIdx < VALUES_PER_THREAD; Idx += WaveGetLaneCount(), ++WordIdx)
141   Объявляет — WORK_TYPE Value = !bPartial || Idx < PartialSize ? GetScanInput(Idx + PartitionOffset(PartitionIndex), ScanStartGlobalIdx) : 0;
145   Объявляет — const WORK_TYPE ShiftLaneValue = WaveReadLaneAt(Value + WavePrefixSum(Value), ShiftLaneIdx);
146   Записывает в LocalPrefix[Idx] значение Value + (WaveGetLaneIndex() != 0u ? ShiftLaneValue : 0) + Aggregate
147   Обновляет Aggregate операцией += с WaveReadLaneAt(ShiftLaneValue, 0)
150 Если (WaveGetLaneIndex() == 0u)
152   Записывает в WaveAggregate[GetWaveIndex(GroupThreadID)] значение Aggregate
```

<a id="sym-283758"></a>

## ScanWaveAggregate

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 159 · function

```
void ScanWaveAggregate(uint GroupThreadID)
```

AST · строки 159–181

```
161 Объявляет — const uint ScanSize = NUM_WAVEAGGREGATES;
163 Если (GroupThreadID < WaveGetLaneCount())
165   Обновляет WaveAggregate[GroupThreadID] операцией += с WavePrefixSum(WaveAggregate[GroupThreadID])
168   Цикл — for(uint AggregateOffset = WaveGetLaneCount(); AggregateOffset + GroupThreadID < ScanSize; AggregateOffset += WaveGetLaneCount())
170     Вызывает GroupMemoryBarrierWithGroupSync()
171     Если (WaveGetLaneIndex() == 0u)
173       Обновляет WaveAggregate[AggregateOffset] операцией += с WaveAggregate[AggregateOffset - 1u]
175     Вызывает GroupMemoryBarrierWithGroupSync()
176     Обновляет WaveAggregate[GroupThreadID + AggregateOffset] операцией += с WavePrefixSum(WaveAggregate[GroupThreadID + AggregateOffset])
```

<a id="sym-283759"></a>

## ReservePartitionIndex

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 184 · function

```
void ReservePartitionIndex(uint GroupThreadID,uint ScanID)
```

AST · строки 184–190

```
186 Если (GroupThreadID == 0)
188   Вызывает InterlockedAdd(GlobalPartitionIndex[ScanID], 1u, GroupPartitionIndex)
```

<a id="sym-283760"></a>

## SetPartitionInclusivePrefix

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 192 · function

```
void SetPartitionInclusivePrefix(uint PDIdx,WORK_TYPE Value)
```

AST · строки 192–197

```
194 Записывает в PartitionDescriptor[PDIdx].InclusivePrefix значение Value
195 Вызывает DeviceMemoryBarrier()
196 Записывает в PartitionDescriptor[PDIdx].StatusFlag значение STATUS_PREFIX_AVAILABLE
```

<a id="sym-283761"></a>

## SetPartitionAggregate

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 199 · function

```
void SetPartitionAggregate(uint PDIdx,WORK_TYPE Value)
```

AST · строки 199–204

```
201 Записывает в PartitionDescriptor[PDIdx].Aggregate значение Value
202 Вызывает DeviceMemoryBarrier()
203 Записывает в PartitionDescriptor[PDIdx].StatusFlag значение STATUS_AGGREGATE_AVAILABLE
```

<a id="sym-283762"></a>

## GetPDIdx

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 206 · function

```
uint GetPDIdx(uint PartitionIndex,uint ScanID)
```

AST · строки 206–209

```
208 Возвращает ScanID * NumThreadGroupsPerScan + PartitionIndex
```

<a id="sym-283763"></a>

## BroadcastGroupAggregate

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 213 · function

```
void BroadcastGroupAggregate(uint GroupThreadID,uint PartitionIndex,uint ScanID)
```

AST · строки 213–228

```
216 Если (GroupThreadID == LAST_WAVEAGGREGATE_ID)
218   Объявляет — const uint PDIdx = GetPDIdx(PartitionIndex, ScanID);
219   Если (PartitionIndex == 0)
221     Вызывает SetPartitionInclusivePrefix(PDIdx, WaveAggregate[GroupThreadID])
223   Иначе
225     Вызывает SetPartitionAggregate(PDIdx, WaveAggregate[GroupThreadID])
```

<a id="sym-283764"></a>

## DecoupledLookback

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 233 · function

```
void DecoupledLookback(uint PartitionIndex,uint ScanID)
```

AST · строки 233–267

```
235 Объявляет — WORK_TYPE PreviousReduction = (WORK_TYPE) 0;
236 Объявляет — int LookBackIndex = (int) PartitionIndex - 1;
238 Цикл с условием — while (LookBackIndex >= 0)
240   Объявляет — const FPartitionDescriptor LookBackPD = PartitionDescriptor[GetPDIdx(LookBackIndex, ScanID)];
242   Если (LookBackPD.StatusFlag == STATUS_PREFIX_AVAILABLE)
244     Вызывает DeviceMemoryBarrier()
245     Обновляет PreviousReduction операцией += с LookBackPD.InclusivePrefix
246     Записывает в GroupExclusivePrefix значение PreviousReduction
247     Вызывает SetPartitionInclusivePrefix( GetPDIdx(PartitionIndex, ScanID), PreviousReduction + WaveAggregate[LAST_WAVEAGGREGATE_ID] )
251     Завершает вызов без значения
253   Иначе
253     Если (LookBackPD.StatusFlag == STATUS_AGGREGATE_AVAILABLE)
255       Вызывает DeviceMemoryBarrier()
256       Обновляет PreviousReduction операцией += с LookBackPD.Aggregate
257       Операция — LookBackIndex--
262 Записывает в GroupExclusivePrefix значение PreviousReduction
263 Вызывает SetPartitionInclusivePrefix( GetPDIdx(PartitionIndex, ScanID), PreviousReduction + WaveAggregate[LAST_WAVEAGGREGATE_ID] )
```

<a id="sym-283765"></a>

## SeededWaveScan

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 271 · function

```
void SeededWaveScan(uint GroupThreadID,uint PartitionIndex,WORK_TYPE ExclusivePrefix,uint ScanStartGlobalIdx,bool bPartial)
```

AST с фрагментами · строки 271–281

```
273 Объявляет — const uint PartialSize = NumScanValues - PartitionOffset(PartitionIndex);
275 Фрагмент с неоднозначным синтаксисом — [unroll]
276 Цикл — for (uint Idx = WaveGetLaneIndex() + WavePartitionOffset(GroupThreadID), WordIdx = 0; WordIdx < VALUES_PER_THREAD && (!bPartial || Idx < PartialSize); Idx += WaveGetLaneCount(), ++WordIdx)
278   Вызывает SetScanOutput(Idx + PartitionOffset(PartitionIndex), LocalPrefix[Idx] + ExclusivePrefix, ScanStartGlobalIdx)
```

<a id="sym-283766"></a>

## ReservePartitionIndex

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 295 · prototype

```
ReservePartitionIndex(GroupThreadID,ScanID)
```

Вхождение вызова · строки 295–295

```
295 В теле другой функции вызывается ReservePartitionIndex(GroupThreadID, ScanID). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283767"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 296 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-283768"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 300 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-283769"></a>

## ScanWaveAggregate

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 301 · prototype

```
ScanWaveAggregate(GroupThreadID)
```

Вхождение вызова · строки 301–301

```
301 В теле другой функции вызывается ScanWaveAggregate(GroupThreadID). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283770"></a>

## BroadcastGroupAggregate

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 303 · prototype

```
BroadcastGroupAggregate(GroupThreadID,PartitionIndex,ScanID)
```

Вхождение вызова · строки 303–303

```
303 В теле другой функции вызывается BroadcastGroupAggregate(GroupThreadID, PartitionIndex, ScanID). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283771"></a>

## DecoupledLookback

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 309 · prototype

```
DecoupledLookback(PartitionIndex,ScanID)
```

Вхождение вызова · строки 309–309

```
309 В теле другой функции вызывается DecoupledLookback(PartitionIndex, ScanID). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283772"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersCumSum.usf, строка 311 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-283773"></a>

## prelu

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseBinary.usf, строка 14 · function

```
float prelu(float x,float slope)
```

AST · строки 14–17

```
16 Возвращает (x < 0.0f) ? (slope * x) : x
```

<a id="sym-283774"></a>

## safe_pow

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseBinary.usf, строка 19 · function

```
float safe_pow(float base,float xp)
```

AST · строки 19–36

```
21 Если (base >= 0.0f)
22   Возвращает pow(base, xp)
25 Если (round(xp) != xp)
28   Объявляет — const float nan = 0. / 0.;
29   Возвращает nan
33 Объявляет — int isExpOdd = (xp % 2);
34 Объявляет — float sign = isExpOdd ? -1.0f : 1.0f;
35 Возвращает sign * pow(-base, xp)
```

<a id="sym-283775"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseBinary.usf, строка 51 · prototype

```
DivMod(Offset,TensorInfo[dim][2],Q,R)
```

Вхождение вызова · строки 51–51

```
51 В теле другой функции вызывается DivMod(Offset, TensorInfo[dim][2], Q, R). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283776"></a>

## GetAlpha

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 15 · function

```
float GetAlpha()
```

AST · строки 15–22

```
17 Ветка препроцессора — #if ALPHA_ON_GPU == 0
18   Возвращает Alpha
19   Ветка препроцессора — #else
20     Возвращает AlphaTensor[0]
```

<a id="sym-283777"></a>

## GetBeta

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 24 · function

```
float GetBeta()
```

AST · строки 24–31

```
26 Ветка препроцессора — #if BETA_ON_GPU == 0
27   Возвращает Beta
28   Ветка препроцессора — #else
29     Возвращает BetaTensor[0]
```

<a id="sym-283778"></a>

## relu

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 34 · function

```
float relu(float x)
```

Возвращает результат max с аргументами 0.0f, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает max(0.0f, x)
```

<a id="sym-283779"></a>

## selu

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 40 · function

```
float selu(float x)
```

AST · строки 40–45

```
42 Объявляет — float yNegOrZero = Gamma * (GetAlpha() * exp(x) - GetAlpha());
43 Объявляет — float yPos = Gamma * x;
44 Возвращает (x > 0.0f) ? yPos : yNegOrZero
```

<a id="sym-283780"></a>

## sigmoid

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 48 · function

```
float sigmoid(float x)
```

AST · строки 48–51

```
50 Возвращает 1.0f / (1.0f + exp(-x))
```

<a id="sym-283781"></a>

## softplus

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 54 · function

```
float softplus(float x)
```

AST · строки 54–57

```
56 Возвращает log(exp(x) + 1.0f)
```

<a id="sym-283782"></a>

## softsign

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 60 · function

```
float softsign(float x)
```

AST · строки 60–63

```
62 Возвращает x/(1.0f+abs(x))
```

<a id="sym-283783"></a>

## acosh

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 66 · function

```
float acosh(float x)
```

AST · строки 66–72

```
69 Объявляет — const static float NaN = 0.0f / 0.0f;
70 Объявляет — float yAboveOne = log( x + sqrt( x + 1.0f ) + sqrt( x - 1.0f ) );
71 Возвращает (x == 1.0f) ? 0.0f : (x >= 1.0f) ? yAboveOne : NaN
```

<a id="sym-283784"></a>

## asinh

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 75 · function

```
float asinh(float x)
```

AST · строки 75–79

```
78 Возвращает log( x + sqrt( 1 + ( x * x ) ) )
```

<a id="sym-283785"></a>

## atanh

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 82 · function

```
float atanh(float x)
```

AST · строки 82–86

```
85 Возвращает 0.5f * ( log( 1 + x) - log ( 1 - x) )
```

<a id="sym-283786"></a>

## elu

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 89 · function

```
float elu(float x)
```

AST · строки 89–94

```
91 Объявляет — float yNeg = GetAlpha() * (exp(x) - 1.0f);
92 Объявляет — float yPosOrZero = x;
93 Возвращает (x >= 0.0f) ? yPosOrZero : yNeg
```

<a id="sym-283787"></a>

## erf

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 97 · function

```
float erf(float x)
```

AST · строки 97–110

```
101 Если (abs(x) >= 4.0f)
103   Возвращает asfloat((asuint(x) & 0x80000000) ^ asuint(1.0f))
106 Объявляет — float a = 167.0f/148.0f;
107 Объявляет — float b = 11.0f/109.0f;
108 Объявляет — float x3 = x*x*x;
109 Возвращает tanh( a*x + b*x3 )
```

<a id="sym-283788"></a>

## hardSigmoid

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 112 · function

```
float hardSigmoid(float x,float alpha,float beta)
```

AST · строки 112–115

```
114 Возвращает max(0.0f, min(1.0f, alpha * x + beta))
```

<a id="sym-283789"></a>

## hardSigmoid

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 118 · function

```
float hardSigmoid(float x)
```

AST · строки 118–121

```
120 Возвращает hardSigmoid(x, GetAlpha(), GetBeta())
```

<a id="sym-283790"></a>

## hardSwish

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 124 · function

```
float hardSwish(float x)
```

AST · строки 124–127

```
126 Возвращает x * hardSigmoid(x, 1.0f/6.0f, 0.5f)
```

<a id="sym-283791"></a>

## leakyRelu

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 130 · function

```
float leakyRelu(float x)
```

AST · строки 130–133

```
132 Возвращает (x >= 0.0f) ? x : GetAlpha() * x
```

<a id="sym-283792"></a>

## clipOp

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseUnary.usf, строка 137 · function

```
float clipOp(float x)
```

AST · строки 137–142

```
139 Объявляет — float min = GetAlpha();
140 Объявляет — float max = GetBeta();
141 Возвращает clamp(x, GetAlpha(), GetBeta())
```

<a id="sym-283793"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersElementWiseVariadic.usf, строка 34 · prototype

```
DivMod(Offset,OutputTensorInfo[dim][0],Q,R)
```

Вхождение вызова · строки 34–34

```
34 В теле другой функции вызывается DivMod(Offset, OutputTensorInfo[dim][0], Q, R). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283794"></a>

## NormalizeIdx

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersGather.usf, строка 18 · function

```
uint NormalizeIdx(int Idx,uint DimSize)
```

AST · строки 18–21

```
20 Возвращает Idx < 0 ? (uint) (Idx + DimSize) : (uint) Idx
```

<a id="sym-283795"></a>

## CastInt64ToInt32

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersGather.usf, строка 24 · function

```
int CastInt64ToInt32(uint LSW,int MSW)
```

AST · строки 24–27

```
26 Возвращает (MSW >> 31) == 1 ? - (int) LSW : (int) LSW
```

<a id="sym-283796"></a>

## GetMatrixStackOffsets

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersGemm.usf, строка 36 · function

```
uint3 GetMatrixStackOffsets(const uint3 GroupID)
```

AST · строки 36–76

```
39 Ветка препроцессора — #if NUM_STACK_DIMENSIONS == 0
40   Возвращает uint3(0, 0, 0)
41   Ветка препроцессора — #else
42     Объявляет — uint stackCoordA[NUM_STACK_DIMENSIONS];
43     Объявляет — uint stackCoordB[NUM_STACK_DIMENSIONS];
45     Объявляет — uint stackStrideOutput[NUM_STACK_DIMENSIONS];
46     Записывает в stackStrideOutput[NUM_STACK_DIMENSIONS - 1] значение 1
47     Цикл — for (int i = NUM_STACK_DIMENSIONS - 2; i >= 0; i--)
49       Объявляет — uint maxDim = max(StackShapeA_StackShapeB_StackStrideA_StackStrideB[i + 1][0], StackShapeA_StackShapeB_StackStrideA_StackStrideB[i + 1][1]);
50       Записывает в stackStrideOutput[i] значение maxDim * stackStrideOutput[i + 1]
53     Объявляет — uint idx = GroupID.z;
54     Цикл — for (int i = 0; i < NUM_STACK_DIMENSIONS; i++)
56       Объявляет — uint coord = idx / stackStrideOutput[i];
57       Записывает в stackCoordA[i] значение coord % StackShapeA_StackShapeB_StackStrideA_StackStrideB[i][0]
58       Записывает в stackCoordB[i] значение coord % StackShapeA_StackShapeB_StackStrideA_StackStrideB[i][1]
60       Записывает в idx значение idx % stackStrideOutput[i]
63     Объявляет — uint stackOffsetA = 0;
64     Объявляет — uint stackOffsetB = 0;
65     Цикл — for (int i = 0; i < NUM_STACK_DIMENSIONS; i++)
67       Обновляет stackOffsetA операцией += с stackCoordA[i] * StackShapeA_StackShapeB_StackStrideA_StackStrideB[i][2]
68       Обновляет stackOffsetB операцией += с stackCoordB[i] * StackShapeA_StackShapeB_StackStrideA_StackStrideB[i][3]
71     Возвращает uint3( stackOffsetA * MxK, stackOffsetB * KxN, GroupID.z * MxN)
```

<a id="sym-283797"></a>

## GetBetaTimesC

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersGemm.usf, строка 78 · function

```
WORK_TYPE GetBetaTimesC(const uint3 DispatchThreadID)
```

AST · строки 78–88

```
81 Ветка препроцессора — #if C_SCALAR == 0
82   Возвращает Beta * READ(C[(DispatchThreadID.y % CHeight) * N + (DispatchThreadID.x % CWidth)])
83   Ветка препроцессора — #elif C_SCALAR == 1
84     Возвращает Beta * CScalar
85     Ветка препроцессора — #else
86       Возвращает 0
```

<a id="sym-283798"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersGemm.usf, строка 218 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Комментарий исходника

```
Make sure computation is done in the whole group before overwriting shared memory
```

<a id="sym-283799"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersGemm.usf, строка 237 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Комментарий исходника

```
Make sure all memory has been loaded before running the multiplication
```

<a id="sym-283800"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersGemm.usf, строка 377 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Комментарий исходника

```
Make sure computation is done in the whole group before overwriting shared memory
```

<a id="sym-283801"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersGemm.usf, строка 408 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Комментарий исходника

```
Make sure all memory has been loaded before running the multiplication
```

<a id="sym-283802"></a>

## GetDimIterator

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersLayerNormalization.usf, строка 33 · function

```
void GetDimIterator(const uint GlobalIdx,const uint4 TensorInfo[NUM_DIMENSIONS],out uint DimIterator[NUM_DIMENSIONS])
```

AST с фрагментами · строки 33–42

```
35 Объявляет — uint Offset = GlobalIdx;
36 Вызывает STATIC_LOOP(DimIdx, 0, NUM_DIMENSIONS)
38 Объявляет — uint Remainder;
39 Вызывает DivMod(Offset, TensorInfo[DimIdx][STRIDE_IDX], DimIterator[DimIdx], Remainder)
40 Записывает в Offset значение Remainder
```

<a id="sym-283803"></a>

## GetInnerIdx

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersLayerNormalization.usf, строка 44 · function

```
uint GetInnerIdx(const uint DimIterator[NUM_DIMENSIONS],const uint4 TensorInfo[NUM_DIMENSIONS],const uint Axis)
```

AST · строки 44–52

```
46 Объявляет — uint Offset = 0;
47 Цикл — for(uint DimIdx = 0; DimIdx < NUM_DIMENSIONS - Axis; ++DimIdx)
49   Обновляет Offset операцией += с DimIterator[DimIdx + Axis] * TensorInfo[DimIdx][STRIDE_IDX]
51 Возвращает Offset
```

<a id="sym-283804"></a>

## GetDimIterator

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersLayerNormalization.usf, строка 69 · prototype

```
GetDimIterator(ElementIdx,InputTensorInfo,InputDimIterator)
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается GetDimIterator(ElementIdx, InputTensorInfo, InputDimIterator). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283805"></a>

## GetOutputDimIterator

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersPad.usf, строка 27 · function

```
void GetOutputDimIterator(const uint GlobalIdx,out uint DimIterator[NUM_DIMENSIONS])
```

AST с фрагментами · строки 27–36

```
29 Объявляет — uint Offset = GlobalIdx;
30 Вызывает STATIC_LOOP(DimIdx, 0, NUM_DIMENSIONS)
32 Объявляет — uint Remainder;
33 Вызывает DivMod(Offset, TensorInfo[DimIdx][OUTPUT_STRIDE], DimIterator[DimIdx], Remainder)
34 Записывает в Offset значение Remainder
```

<a id="sym-283806"></a>

## GetInputGlobalIdx

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersPad.usf, строка 38 · function

```
uint GetInputGlobalIdx(const uint DimIterator[NUM_DIMENSIONS])
```

AST с фрагментами · строки 38–46

```
40 Объявляет — uint Offset = 0;
41 Вызывает STATIC_LOOP(DimIdx, 0, NUM_DIMENSIONS)
43 Обновляет Offset операцией += с DimIterator[DimIdx] * TensorInfo[DimIdx][INPUT_STRIDE]
45 Возвращает Offset
```

<a id="sym-283807"></a>

## GetOutputDimIterator

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersPad.usf, строка 56 · prototype

```
GetOutputDimIterator(Index,OutputDimIterator)
```

Вхождение вызова · строки 56–56

```
56 В теле другой функции вызывается GetOutputDimIterator(Index, OutputDimIterator). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283808"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersPool.usf, строка 42 · prototype

```
DivMod(Offset,TensorInfo[dim][OUTPUT_STRIDE],OutputIndices[dim],R)
```

Реализация для этой записи пока не установлена.

<a id="sym-283809"></a>

## InitValue

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersReduce.usf, строка 38 · function

```
WORK_TYPE InitValue(WORK_TYPE FirstValue)
```

AST · строки 38–59

```
40 Ветка препроцессора — #if REDUCE_OPERATOR_TYPE == TYPE_AVERAGE
41   Возвращает 0
42   Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_L1
43     Возвращает 0
44     Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_L2
45       Возвращает 0
46       Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_LOGSUMEXP
47         Возвращает 0
48         Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_MAX
49           Возвращает FirstValue
50           Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_MIN
51             Возвращает FirstValue
52             Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_PROD
53               Возвращает 1
54               Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_SUM
55                 Возвращает 0
56                 Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_SUMEXP
57                   Возвращает 0
```

<a id="sym-283810"></a>

## ElementOp

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersReduce.usf, строка 61 · function

```
WORK_TYPE ElementOp(WORK_TYPE Value)
```

AST · строки 61–82

```
63 Ветка препроцессора — #if REDUCE_OPERATOR_TYPE == TYPE_AVERAGE
64   Возвращает Value
65   Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_L1
66     Возвращает abs(Value)
67     Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_L2
68       Возвращает Value*Value
69       Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_LOGSUMEXP
70         Возвращает exp(Value)
71         Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_MAX
72           Возвращает Value
73           Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_MIN
74             Возвращает Value
75             Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_PROD
76               Возвращает Value
77               Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_SUM
78                 Возвращает Value
79                 Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_SUMEXP
80                   Возвращает exp(Value)
```

<a id="sym-283811"></a>

## CombineOp

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersReduce.usf, строка 84 · function

```
WORK_TYPE CombineOp(WORK_TYPE ValueA,WORK_TYPE ValueB)
```

AST · строки 84–105

```
86 Ветка препроцессора — #if REDUCE_OPERATOR_TYPE == TYPE_AVERAGE
87   Возвращает ValueA+ValueB
88   Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_L1
89     Возвращает ValueA+ValueB
90     Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_L2
91       Возвращает ValueA+ValueB
92       Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_LOGSUMEXP
93         Возвращает ValueA+ValueB
94         Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_MAX
95           Возвращает max(ValueA, ValueB)
96           Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_MIN
97             Возвращает min(ValueA, ValueB)
98             Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_PROD
99               Возвращает ValueA*ValueB
100               Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_SUM
101                 Возвращает ValueA+ValueB
102                 Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_SUMEXP
103                   Возвращает ValueA+ValueB
```

<a id="sym-283812"></a>

## FinalOp

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersReduce.usf, строка 107 · function

```
WORK_TYPE FinalOp(WORK_TYPE Value)
```

AST · строки 107–128

```
109 Ветка препроцессора — #if REDUCE_OPERATOR_TYPE == TYPE_AVERAGE
110   Возвращает Value/AxisSize
111   Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_L1
112     Возвращает Value
113     Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_L2
114       Возвращает sqrt(Value)
115       Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_LOGSUMEXP
116         Возвращает log(Value)
117         Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_MAX
118           Возвращает Value
119           Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_MIN
120             Возвращает Value
121             Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_PROD
122               Возвращает Value
123               Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_SUM
124                 Возвращает Value
125                 Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_SUMEXP
126                   Возвращает Value
```

<a id="sym-283813"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersReduce.usf, строка 179 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Комментарий исходника

```
Wait until all threads wrote result to shared memory
```

<a id="sym-283814"></a>

## FromIdxToIterator

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersResize.usf, строка 48 · function

```
void FromIdxToIterator(const uint Idx,const uint4 TensorInfo[NUM_DIMENSIONS],out uint Iterator[NUM_DIMENSIONS])
```

AST с фрагментами · строки 48–57

```
50 Объявляет — uint Offset = Idx;
51 Вызывает STATIC_LOOP(DimIdx, 0, NUM_DIMENSIONS)
53 Объявляет — uint Remainder;
54 Вызывает DivMod(Offset, TensorInfo[DimIdx][STRIDE_IDX], Iterator[DimIdx], Remainder)
55 Записывает в Offset значение Remainder
```

<a id="sym-283815"></a>

## FromIteratorToIdx

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersResize.usf, строка 59 · function

```
uint FromIteratorToIdx(const uint4 TensorInfo[NUM_DIMENSIONS],const uint Iterator[NUM_DIMENSIONS])
```

AST с фрагментами · строки 59–67

```
61 Объявляет — uint Offset = 0;
62 Вызывает STATIC_LOOP(DimIdx, 0, NUM_DIMENSIONS)
64 Обновляет Offset операцией += с Iterator[DimIdx] * TensorInfo[DimIdx][STRIDE_IDX]
66 Возвращает Offset
```

<a id="sym-283816"></a>

## TransformCoord

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersResize.usf, строка 69 · function

```
float TransformCoord(float Resized,uint DimIdx)
```

AST · строки 69–99

```
71 Объявляет — float Scale = ScalesData[DimIdx][SCALES_IDX];
76 Ветка препроцессора — #if COORD_TRANS_MODE == COORD_TRANS_HALF_PIXEL
77   Возвращает DFSubtractDemote(DFDivide(DFTwoSum(Resized, 0.5f), Scale), 0.5f)
78   Ветка препроцессора — #elif COORD_TRANS_MODE == COORD_TRANS_HALF_PIXEL_SYMMETRIC
79     Объявляет — float Adjustment = asfloat(OutputTensorInfo[DimIdx][ADJUSTMENT_IDX]);
80     Объявляет — FDFScalar Center = DFDivide(InputTensorInfo[DimIdx][SIZE_IDX], 2.0f);
81     Возвращает DFSubtractDemote(DFAdd(DFMultiply(Center, DFSubtract(1.0f, Adjustment)), DFDivide(DFTwoSum(Resized, 0.5f), Scale)), 0.5f)
82     Ветка препроцессора — #elif COORD_TRANS_MODE == COORD_TRANS_PYTORCH_HALF_PIXEL
83       Возвращает OutputTensorInfo[DimIdx][SIZE_IDX] > 1 ? DFSubtractDemote(DFDivide(DFTwoSum(Resized, 0.5f), Scale), 0.5f) : 0.0f
84       Ветка препроцессора — #elif COORD_TRANS_MODE == COORD_TRANS_ALIGN_CORNERS
85         Возвращает DFMultiplyDemote(Resized, DFDivide((InputTensorInfo[DimIdx][SIZE_IDX] - 1), (OutputTensorInfo[DimIdx][SIZE_IDX] - 1)))
86         Ветка препроцессора — #elif COORD_TRANS_MODE == COORD_TRANS_ASYMMETRIC
87           Возвращает DFDemote(DFDivide(Resized, Scale))
88           Ветка препроцессора — #elif COORD_TRANS_MODE == COORD_TRANS_TF_HALF_PIXEL_FOR_NN
89             Возвращает DFDemote(DFDivide(DFTwoSum(Resized, 0.5f), Scale))
90             Ветка препроцессора — #else // COORD_TRANS_MODE == COORD_TRANS_TF_CROP_AND_RESIZE
91               Объявляет — float Start = asfloat(InputTensorInfo[DimIdx][ROI_START_IDX]);
92               Объявляет — float End = asfloat(InputTensorInfo[DimIdx][ROI_END_IDX]);
93               Возвращает OutputTensorInfo[DimIdx][SIZE_IDX] > 1 ? DFAddDemote(DFMultiply(Start, (InputTensorInfo[DimIdx][SIZE_IDX] - 1)), DFDivide(DFMultiply(DFMultiply(Resized, DFSubtract(End, Start)), (InputTensorInfo[DimIdx][SIZE_IDX] - 1)), (OutputTensorInfo[DimIdx][SIZE_IDX] - 1))) : DFMultiplyDemote(DFMultiply(0.5f, DFTwoSum(Start, End)), (InputTensorInfo[DimIdx][SIZE_IDX] - 1))
```

<a id="sym-283817"></a>

## GetNearestInput

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersResize.usf, строка 101 · function

```
void GetNearestInput(uint OutputIndex,out uint Iterator[NUM_DIMENSIONS])
```

AST с фрагментами · строки 101–128

```
103 Объявляет — uint OutputIterator[NUM_DIMENSIONS];
105 Вызывает FromIdxToIterator(OutputIndex, OutputTensorInfo, OutputIterator)
107 Вызывает STATIC_LOOP(DimIdx, 0, NUM_DIMENSIONS)
109 Объявляет — float InputCoord = TransformCoord((float) OutputIterator[DimIdx], DimIdx);
111 Объявляет — int Dim = (int) #if NEAREST_MODE == NEAREST_MODE_FLOOR floor(InputCoord) #elif NEAREST_MODE == NEAREST_MODE_CEIL ceil(InputCoord) #elif NEAREST_MODE == NEAREST_MODE_ROUND_PREFER_FLOOR ( InputCoord == (int) InputCoord + 0.5f ? floor(InputCoord) : round(InputCoord) ) #else // NEAREST_MODE == NEAREST_MODE_ROUND_PREFER_CEIL ( InputCoord == (int) InputCoord + 0.5f ? ceil(InputCoord) : round(InputCoord) ) #endif ;
123 Записывает в Dim значение clamp(Dim, 0, (int) InputTensorInfo[DimIdx][SIZE_IDX] - 1)
125 Записывает в Iterator[DimIdx] значение (uint) Dim
```

<a id="sym-283818"></a>

## GetNearestInput

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersResize.usf, строка 141 · prototype

```
GetNearestInput(OutputIndex,InputIterator)
```

Вхождение вызова · строки 141–141

```
141 В теле другой функции вызывается GetNearestInput(OutputIndex, InputIterator). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283819"></a>

## FromIdxToIterator

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersResize.usf, строка 165 · prototype

```
FromIdxToIterator(OutputIndex,OutputTensorInfo,OutputIterator)
```

Вхождение вызова · строки 165–165

```
165 В теле другой функции вызывается FromIdxToIterator(OutputIndex, OutputTensorInfo, OutputIterator). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283820"></a>

## NormalizeIdx

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersScatterND.usf, строка 31 · function

```
uint NormalizeIdx(int Idx,uint DimSize)
```

AST · строки 31–34

```
33 Возвращает Idx < 0 ? (uint) (Idx + DimSize) : (uint) Idx
```

<a id="sym-283821"></a>

## CastInt64ToInt32

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersScatterND.usf, строка 37 · function

```
int CastInt64ToInt32(uint LSW,int MSW)
```

AST · строки 37–40

```
39 Возвращает (MSW >> 31) == 1 ? - (int) LSW : (int) LSW
```

<a id="sym-283822"></a>

## FromIdxToIterator

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersScatterND.usf, строка 46 · function

```
void FromIdxToIterator(const uint Idx,const uint4 TensorInfo[NUM_DIMENSIONS],out uint Iterator[NUM_DIMENSIONS])
```

AST с фрагментами · строки 46–55

```
48 Объявляет — uint Offset = Idx;
49 Вызывает STATIC_LOOP(DimIdx, 0, NUM_DIMENSIONS)
51 Объявляет — uint Remainder;
52 Вызывает DivMod(Offset, TensorInfo[DimIdx][STRIDE_IDX], Iterator[DimIdx], Remainder)
53 Записывает в Offset значение Remainder
```

<a id="sym-283823"></a>

## FromIteratorToIdx

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersScatterND.usf, строка 57 · function

```
uint FromIteratorToIdx(const uint4 TensorInfo[NUM_DIMENSIONS],const uint Iterator[NUM_DIMENSIONS])
```

AST с фрагментами · строки 57–65

```
59 Объявляет — uint Offset = 0;
60 Вызывает STATIC_LOOP(DimIdx, 0, NUM_DIMENSIONS)
62 Обновляет Offset операцией += с Iterator[DimIdx] * TensorInfo[DimIdx][STRIDE_IDX]
64 Возвращает Offset
```

<a id="sym-283824"></a>

## ApplyReduction

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersScatterND.usf, строка 67 · function

```
void ApplyReduction(const uint OutputIdx,const uint UpdatesIdx)
```

AST · строки 67–80

```
69 Ветка препроцессора — #if REDUCE_OPERATOR_TYPE == TYPE_NONE
70   Записывает в Output[OutputIdx] значение WRITE(READ(InputUpdates[UpdatesIdx]))
71   Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_ADD
72     Записывает в Output[OutputIdx] значение WRITE(READ(Output[OutputIdx]) + READ(InputUpdates[UpdatesIdx]))
73     Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_MUL
74       Записывает в Output[OutputIdx] значение WRITE(READ(Output[OutputIdx]) * READ(InputUpdates[UpdatesIdx]))
75       Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_MAX
76         Записывает в Output[OutputIdx] значение WRITE(max(READ(Output[OutputIdx]), READ(InputUpdates[UpdatesIdx])))
77         Ветка препроцессора — #elif REDUCE_OPERATOR_TYPE == TYPE_MIN
78           Записывает в Output[OutputIdx] значение WRITE(min(READ(Output[OutputIdx]), READ(InputUpdates[UpdatesIdx])))
```

<a id="sym-283825"></a>

## FromIdxToIterator

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersScatterND.usf, строка 98 · prototype

```
FromIdxToIterator(ElemIdx,DataTensorInfo,OutputIterator)
```

Комментарий исходника

```
Set the index of the element within the slice
```

<a id="sym-283826"></a>

## ApplyReduction

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersScatterND.usf, строка 110 · prototype

```
ApplyReduction(OutputIdx,Idx)
```

Вхождение вызова · строки 110–110

```
110 В теле другой функции вызывается ApplyReduction(OutputIdx, Idx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283827"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersSlice.usf, строка 30 · prototype

```
DivMod(Offset,TensorInfo[dim][OUTPUT_STRIDE],OutDimIdx,R)
```

Вхождение вызова · строки 30–30

```
30 В теле другой функции вызывается DivMod(Offset, TensorInfo[dim][OUTPUT_STRIDE], OutDimIdx, R). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283828"></a>

## TEMPLATE_BUFFERS

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersSplit.usf, строка 20 · prototype

```
TEMPLATE_BUFFERS(RWBuffer<float> Output)
```

[Одноимённые определения макроса](macros.md#macro-1857)

<a id="sym-283829"></a>

## GetInputDimIterator

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersSplit.usf, строка 35 · function

```
void GetInputDimIterator(const uint GlobalIdx,out uint DimIterator[RANK])
```

AST с фрагментами · строки 35–44

```
37 Объявляет — uint Offset = GlobalIdx;
38 Вызывает STATIC_LOOP(DimIdx, 0, RANK)
40 Объявляет — uint Remainder;
41 Вызывает DivMod(Offset, InputTensorInfo[DimIdx][STRIDE_IDX], DimIterator[DimIdx], Remainder)
42 Записывает в Offset значение Remainder
```

<a id="sym-283830"></a>

## GetOutputIterator

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersSplit.usf, строка 52 · function

```
FOutputIterator GetOutputIterator(const uint InputAxisIterator)
```

AST с фрагментами · строки 52–71

```
54 Объявляет — FOutputIterator OutputIterator;
55 Объявляет — uint SplitIndex = 0;
56 Объявляет — uint PrevSplitIndex = 0;
58 Фрагмент с неоднозначным синтаксисом — [loop]
59 Цикл — for(OutputIterator.TensorIdx = 0; OutputIterator.TensorIdx < NUM_SPLITS; ++OutputIterator.TensorIdx)
61   Обновляет SplitIndex операцией += с OutputTensorInfo[OutputIterator.TensorIdx * MAX_NUM_DIMENSIONS + AXIS][SIZE_IDX]
62   Если (InputAxisIterator < SplitIndex)
64     Записывает в OutputIterator.AxisIterator значение InputAxisIterator - PrevSplitIndex
65     Возвращает OutputIterator
67   Записывает в PrevSplitIndex значение SplitIndex
70 Возвращает OutputIterator
```

<a id="sym-283831"></a>

## GetOutputGlobalIdx

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersSplit.usf, строка 73 · function

```
uint GetOutputGlobalIdx(const uint DimIterator[RANK],const uint OutputTensorIdx)
```

AST с фрагментами · строки 73–81

```
75 Объявляет — uint Offset = 0;
76 Вызывает STATIC_LOOP(DimIdx, 0, RANK)
78 Обновляет Offset операцией += с DimIterator[DimIdx] * OutputTensorInfo[OutputTensorIdx * MAX_NUM_DIMENSIONS + DimIdx][STRIDE_IDX]
80 Возвращает Offset
```

<a id="sym-283832"></a>

## GetInputDimIterator

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersSplit.usf, строка 92 · prototype

```
GetInputDimIterator(Index,DimIterator)
```

Вхождение вызова · строки 92–92

```
92 В теле другой функции вызывается GetInputDimIterator(Index, DimIterator). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283833"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersTranspose.usf, строка 28 · prototype

```
DivMod(Offset,TensorInfo[dim][OUTPUT_STRIDE],OutDimIdx,R)
```

Вхождение вызова · строки 28–28

```
28 В теле другой функции вызывается DivMod(Offset, TensorInfo[dim][OUTPUT_STRIDE], OutDimIdx, R). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283834"></a>

## GetInt32IndexFromBuffer

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersTypeHelper.ush, строка 9 · function

```
int GetInt32IndexFromBuffer(Buffer<int> IndexBuffer,int Index)
```

AST · строки 9–16

```
11 Ветка препроцессора — #if HAS_64BIT_INDICES
12   Возвращает IndexBuffer[Index * 2]
13   Ветка препроцессора — #else
14     Возвращает IndexBuffer[Index]
```

<a id="sym-283835"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 32 · prototype

```
DivMod(CurrIndex,TensorInfo[dim][OUTPUT_STRIDE],OutputCoord,OutputOffset)
```

Вхождение вызова · строки 32–32

```
32 В теле другой функции вызывается DivMod(CurrIndex, TensorInfo[dim][OUTPUT_STRIDE], OutputCoord, OutputOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283836"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 35 · prototype

```
DivMod(OutputCoord,TensorInfo[dim][SCALES_DIV],InputCoord,InputOffset)
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается DivMod(OutputCoord, TensorInfo[dim][SCALES_DIV], InputCoord, InputOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283837"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 60 · prototype

```
DivMod(CurrIndex,TensorInfo[dim][OUTPUT_STRIDE],OutputCoord,OutputOffset)
```

Вхождение вызова · строки 60–60

```
60 В теле другой функции вызывается DivMod(CurrIndex, TensorInfo[dim][OUTPUT_STRIDE], OutputCoord, OutputOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283838"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 63 · prototype

```
DivMod(OutputCoord,TensorInfo[dim][SCALES_DIV],InputCoord,InputOffset)
```

Вхождение вызова · строки 63–63

```
63 В теле другой функции вызывается DivMod(OutputCoord, TensorInfo[dim][SCALES_DIV], InputCoord, InputOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283839"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 73 · prototype

```
DivMod(CurrIndex,TensorInfo[dim0][OUTPUT_STRIDE],OutputCoord0,OutputCoord1)
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается DivMod(CurrIndex, TensorInfo[dim0][OUTPUT_STRIDE], OutputCoord0, OutputCoord1). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283840"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 76 · prototype

```
DivMod(OutputCoord0,TensorInfo[dim0][SCALES_DIV],InputCoord0,InputOffset0)
```

Вхождение вызова · строки 76–76

```
76 В теле другой функции вызывается DivMod(OutputCoord0, TensorInfo[dim0][SCALES_DIV], InputCoord0, InputOffset0). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283841"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 77 · prototype

```
DivMod(OutputCoord1,TensorInfo[dim1][SCALES_DIV],InputCoord1,InputOffset1)
```

Вхождение вызова · строки 77–77

```
77 В теле другой функции вызывается DivMod(OutputCoord1, TensorInfo[dim1][SCALES_DIV], InputCoord1, InputOffset1). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283842"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 128 · prototype

```
DivMod(CurrIndex,TensorInfo[dim][OUTPUT_STRIDE],OutputCoord,OutputOffset)
```

Вхождение вызова · строки 128–128

```
128 В теле другой функции вызывается DivMod(CurrIndex, TensorInfo[dim][OUTPUT_STRIDE], OutputCoord, OutputOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283843"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 131 · prototype

```
DivMod(OutputCoord,TensorInfo[dim][SCALES_DIV],InputCoord,InputOffset)
```

Вхождение вызова · строки 131–131

```
131 В теле другой функции вызывается DivMod(OutputCoord, TensorInfo[dim][SCALES_DIV], InputCoord, InputOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283844"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 142 · prototype

```
DivMod(CurrIndex,TensorInfo[dim0][OUTPUT_STRIDE],OutputCoord0,Mod)
```

Вхождение вызова · строки 142–142

```
142 В теле другой функции вызывается DivMod(CurrIndex, TensorInfo[dim0][OUTPUT_STRIDE], OutputCoord0, Mod). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283845"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 143 · prototype

```
DivMod(Mod,TensorInfo[dim0][OUTPUT_STRIDE],OutputCoord1,OutputCoord2)
```

Вхождение вызова · строки 143–143

```
143 В теле другой функции вызывается DivMod(Mod, TensorInfo[dim0][OUTPUT_STRIDE], OutputCoord1, OutputCoord2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283846"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 146 · prototype

```
DivMod(OutputCoord0,TensorInfo[dim0][SCALES_DIV],InputCoord0,InputOffset0)
```

Вхождение вызова · строки 146–146

```
146 В теле другой функции вызывается DivMod(OutputCoord0, TensorInfo[dim0][SCALES_DIV], InputCoord0, InputOffset0). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283847"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 147 · prototype

```
DivMod(OutputCoord1,TensorInfo[dim1][SCALES_DIV],InputCoord1,InputOffset1)
```

Вхождение вызова · строки 147–147

```
147 В теле другой функции вызывается DivMod(OutputCoord1, TensorInfo[dim1][SCALES_DIV], InputCoord1, InputOffset1). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283848"></a>

## DivMod

Plugins/Experimental/NNERuntimeRDG/Shaders/Private/NNEHlslShaders/NNEHlslShadersUpsample.usf, строка 148 · prototype

```
DivMod(OutputCoord2,TensorInfo[dim2][SCALES_DIV],InputCoord2,InputOffset2)
```

Вхождение вызова · строки 148–148

```
148 В теле другой функции вызывается DivMod(OutputCoord2, TensorInfo[dim2][SCALES_DIV], InputCoord2, InputOffset2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-283849"></a>

## UE::NNEHlslShaders::Internal::FHlslShaderBase::ShouldCompilePermutation

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersBase.h, строка 13 · prototype

```
bool UE::NNEHlslShaders::Internal::FHlslShaderBase::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0284.md#sym-283961)

<a id="sym-283850"></a>

## UE::NNEHlslShaders::Internal::FHlslShaderBase::FHlslShaderBase

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersBase.h, строка 15 · function

```
UE::NNEHlslShaders::Internal::FHlslShaderBase::FHlslShaderBase()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-283851"></a>

## UE::NNEHlslShaders::Internal::FHlslShaderBase::FHlslShaderBase

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersBase.h, строка 16 · function

```
UE::NNEHlslShaders::Internal::FHlslShaderBase::FHlslShaderBase(const ShaderMetaType::CompiledShaderInitializerType & initType)
```

AST · строки 16–16

```
16 Инициализирует — : FGlobalShader(initType)
16 Пустое тело функции.
```

<a id="sym-283852"></a>

## UE::NNEHlslShaders::Internal::TBatchNormalizationCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersBatchNormalizationCS.h, строка 21 · prototype

```
UE::NNEHlslShaders::Internal::TBatchNormalizationCS::DECLARE_GLOBAL_SHADER(TBatchNormalizationCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283853"></a>

## UE::NNEHlslShaders::Internal::TBatchNormalizationCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersBatchNormalizationCS.h, строка 27 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::TBatchNormalizationCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,X)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283854"></a>

## UE::NNEHlslShaders::Internal::TCastCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersCastCS.h, строка 20 · prototype

```
UE::NNEHlslShaders::Internal::TCastCS::DECLARE_GLOBAL_SHADER(TCastCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283855"></a>

## UE::NNEHlslShaders::Internal::TCastCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersCastCS.h, строка 31 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::TCastCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<uint>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283856"></a>

## UE::NNEHlslShaders::Internal::TCastCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersCastCS.h, строка 39 · prototype

```
void UE::NNEHlslShaders::Internal::TCastCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0284.md#sym-283965)

<a id="sym-283857"></a>

## UE::NNEHlslShaders::Internal::FConvCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvCS.h, строка 44 · prototype

```
UE::NNEHlslShaders::Internal::FConvCS::DECLARE_GLOBAL_SHADER(FConvCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283858"></a>

## UE::NNEHlslShaders::Internal::FConvCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvCS.h, строка 57 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FConvCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,X)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283859"></a>

## UE::NNEHlslShaders::Internal::FConvCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvCS.h, строка 82 · prototype

```
void UE::NNEHlslShaders::Internal::FConvCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0284.md#sym-283971)

<a id="sym-283860"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetOutputShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvCS.h, строка 85 · prototype

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvCS::GetOutputShape(TArrayView<const uint32> XShape,TArrayView<const uint32> WShape,EConvAutoPad AutoPad,TArrayView<const int32> Dilations,TArrayView<const int32> Strides,TArrayView<const int32> Pads)
```

[Разбор связанной реализации](symbols-0284.md#sym-283974)

<a id="sym-283861"></a>

## UE::NNEHlslShaders::Internal::FConvCS::FillInParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvCS.h, строка 87 · prototype

```
void UE::NNEHlslShaders::Internal::FConvCS::FillInParameters(EConvGroupSize GroupSize,TArrayView<const uint32> XShape,TArrayView<const uint32> WShape,bool HasB,EConvAutoPad AutoPad,int Group,TArrayView<const int32> Dilations,TArrayView<const int32> Strides,TArrayView<const int32> Pads,FConvCS::FParameters & Parameters)
```

[Разбор связанной реализации](symbols-0284.md#sym-283975)

<a id="sym-283862"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetNumReadsPerThread

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvCS.h, строка 90 · prototype

```
int32 UE::NNEHlslShaders::Internal::FConvCS::GetNumReadsPerThread(EConvGroupSize GroupSize,TArrayView<const uint32> WShape,TArrayView<const int32> Dilations,TArrayView<const int32> Strides)
```

[Разбор связанной реализации](symbols-0284.md#sym-283976)

<a id="sym-283863"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetGroupShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvCS.h, строка 99 · prototype

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvCS::GetGroupShape(EConvGroupSize GroupSize,int32 NumDimensions)
```

[Разбор связанной реализации](symbols-0284.md#sym-283977)

Комментарий исходника

```
@brief Computes the group shape such that all dimension have roughly equal sizes.

@param GroupSize The enum indicating the number of threads contained by a single group.
@param NumDimensions The number of dimensions.
@return TArray<int32> An array of size \p NumDimensions containing the number of threads in each dimension to form a volume of a total number of threads indicated by \p GroupSize
```

<a id="sym-283864"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetGroupCount

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvCS.h, строка 108 · prototype

```
FIntVector UE::NNEHlslShaders::Internal::FConvCS::GetGroupCount(TArrayView<const int32> YShape,TArrayView<const int32> GroupShape)
```

[Разбор связанной реализации](symbols-0284.md#sym-283978)

Комментарий исходника

```
@brief Get the group count vector used to launch the gpu shader thread groups

@param YShape The shape of the output as computed by GetOutputShape()
@param YShape The shape of a single thread group as computed by GetGroupShape()
@return FIntVector The number of thread groups to instantiate. z corresponds to the batch and y to the output kernel.
```

<a id="sym-283865"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetBiggestCompatibleGroupSize

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvCS.h, строка 110 · prototype

```
EConvGroupSize UE::NNEHlslShaders::Internal::FConvCS::GetBiggestCompatibleGroupSize(TArrayView<const uint32> WShape,TArrayView<const int32> Dilations,TArrayView<const int32> Strides)
```

[Разбор связанной реализации](symbols-0284.md#sym-283972)

<a id="sym-283866"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetMinimalGroupSize

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvCS.h, строка 111 · prototype

```
EConvGroupSize UE::NNEHlslShaders::Internal::FConvCS::GetMinimalGroupSize(TArrayView<const int32> WShape)
```

[Разбор связанной реализации](symbols-0284.md#sym-283979)

<a id="sym-283867"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetPadding

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvCS.h, строка 113 · prototype

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvCS::GetPadding(TArrayView<const uint32> XShape,TArrayView<const uint32> WShape,EConvAutoPad AutoPad,TArrayView<const int32> Dilations,TArrayView<const int32> Strides,TArrayView<const int32> Pads)
```

[Разбор связанной реализации](symbols-0284.md#sym-283973)

<a id="sym-283868"></a>

## UE::NNEHlslShaders::Internal::FConvCS::LexFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvCS.h, строка 115 · prototype

```
void UE::NNEHlslShaders::Internal::FConvCS::LexFromString(EConvAutoPad & OutValue,const TCHAR * StringVal)
```

[Разбор связанной реализации](symbols-0284.md#sym-283980)

<a id="sym-283869"></a>

## UE::NNEHlslShaders::Internal::FConvMatmulCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvMatmulCS.h, строка 13 · prototype

```
UE::NNEHlslShaders::Internal::FConvMatmulCS::DECLARE_GLOBAL_SHADER(FConvMatmulCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283870"></a>

## UE::NNEHlslShaders::Internal::FConvMatmulCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvMatmulCS.h, строка 22 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FConvMatmulCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283871"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 45 · prototype

```
UE::NNEHlslShaders::Internal::FConvTransposeCS::DECLARE_GLOBAL_SHADER(FConvTransposeCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283872"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 46 · prototype

```
UE::NNEHlslShaders::Internal::FConvTransposeCS::SHADER_USE_PARAMETER_STRUCT(FConvTransposeCS,FHlslShaderBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-283873"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 58 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FConvTransposeCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,X)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283874"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetOutputShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 85 · prototype

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvTransposeCS::GetOutputShape(TArrayView<const uint32> XShape,TArrayView<const uint32> WShape,EConvTransposeAutoPad AutoPad,TArrayView<const int32> Dilations,TArrayView<const int32> Strides,TArrayView<const int32> Pads,TArrayView<const int32> OutputPadding,int32 Group)
```

[Разбор связанной реализации](symbols-0284.md#sym-283983)

<a id="sym-283875"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::FillInParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 87 · prototype

```
void UE::NNEHlslShaders::Internal::FConvTransposeCS::FillInParameters(EConvTransposeGroupSize GroupSize,TArrayView<const uint32> XShape,TArrayView<const uint32> WShape,bool HasB,EConvTransposeAutoPad AutoPad,int32 Group,TArrayView<const int32> Dilations,TArrayView<const int32> Strides,TArrayView<const int32> Pads,TArrayView<const int32> OutputPadding,FConvTransposeCS::FParameters & Parameters)
```

[Разбор связанной реализации](symbols-0284.md#sym-283984)

<a id="sym-283876"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetNumReadsPerThread

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 89 · prototype

```
int32 UE::NNEHlslShaders::Internal::FConvTransposeCS::GetNumReadsPerThread(EConvTransposeGroupSize GroupSize,TArrayView<const uint32> WShape,TArrayView<const int32> Dilations,TArrayView<const int32> Strides)
```

[Разбор связанной реализации](symbols-0284.md#sym-283985)

<a id="sym-283877"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetGroupShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 91 · prototype

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvTransposeCS::GetGroupShape(EConvTransposeGroupSize GroupSize,int32 NumDimensions)
```

[Разбор связанной реализации](symbols-0284.md#sym-283986)

<a id="sym-283878"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetGroupCount

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 93 · prototype

```
FIntVector UE::NNEHlslShaders::Internal::FConvTransposeCS::GetGroupCount(TArrayView<const int32> YShape,TArrayView<const int32> GroupShape)
```

[Разбор связанной реализации](symbols-0284.md#sym-283987)

<a id="sym-283879"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetMinimalGroupSize

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 95 · prototype

```
EConvTransposeGroupSize UE::NNEHlslShaders::Internal::FConvTransposeCS::GetMinimalGroupSize(TArrayView<const uint32> WShape)
```

[Разбор связанной реализации](symbols-0284.md#sym-283988)

<a id="sym-283880"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::LexFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 97 · prototype

```
void UE::NNEHlslShaders::Internal::FConvTransposeCS::LexFromString(EConvTransposeAutoPad & OutValue,const TCHAR * StringVal)
```

[Разбор связанной реализации](symbols-0284.md#sym-283993)

<a id="sym-283881"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetXBlockShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 101 · prototype

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvTransposeCS::GetXBlockShape(TArrayView<const int32> GroupShape,TArrayView<const uint32> WShape,TArrayView<const int32> Dilations,TArrayView<const int32> Strides)
```

[Разбор связанной реализации](symbols-0284.md#sym-283989)

<a id="sym-283882"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetPadding

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 103 · prototype

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvTransposeCS::GetPadding(TArrayView<const uint32> WShape,EConvTransposeAutoPad AutoPad,TArrayView<const int32> Dilations,TArrayView<const int32> Strides,TArrayView<const int32> Pads,TArrayView<const int32> OutputPadding)
```

[Разбор связанной реализации](symbols-0284.md#sym-283990)

<a id="sym-283883"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetNumThreadsPerGroup

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 105 · prototype

```
int32 UE::NNEHlslShaders::Internal::FConvTransposeCS::GetNumThreadsPerGroup(EConvTransposeGroupSize GroupSize)
```

[Разбор связанной реализации](symbols-0284.md#sym-283991)

<a id="sym-283884"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetGridShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvTransposeCS.h, строка 107 · prototype

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvTransposeCS::GetGridShape(TArrayView<const int32> YShape,TArrayView<const int32> GroupShape)
```

[Разбор связанной реализации](symbols-0284.md#sym-283992)

<a id="sym-283885"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradInputCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvWinogradInputCS.h, строка 19 · prototype

```
UE::NNEHlslShaders::Internal::FConvWinogradInputCS::DECLARE_GLOBAL_SHADER(FConvWinogradInputCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283886"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradInputCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvWinogradInputCS.h, строка 24 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FConvWinogradInputCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283887"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvWinogradMMMCS.h, строка 14 · prototype

```
UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::DECLARE_GLOBAL_SHADER(FConvWinogradMMMCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283888"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvWinogradMMMCS.h, строка 23 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283889"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvWinogradMMMCS.h, строка 39 · prototype

```
void UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0284.md#sym-283996)

<a id="sym-283890"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::GetOptimalBlockSizeN

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvWinogradMMMCS.h, строка 41 · prototype

```
int UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::GetOptimalBlockSizeN(int M,int K,int N)
```

[Разбор связанной реализации](symbols-0284.md#sym-283997)

<a id="sym-283891"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradOutputCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvWinogradOutputCS.h, строка 21 · prototype

```
UE::NNEHlslShaders::Internal::FConvWinogradOutputCS::DECLARE_GLOBAL_SHADER(FConvWinogradOutputCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283892"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradOutputCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvWinogradOutputCS.h, строка 30 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FConvWinogradOutputCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283893"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradOutputCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvWinogradOutputCS.h, строка 47 · prototype

```
void UE::NNEHlslShaders::Internal::FConvWinogradOutputCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0284.md#sym-283999)

<a id="sym-283894"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradWeightsCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvWinogradWeightsCS.h, строка 19 · prototype

```
UE::NNEHlslShaders::Internal::FConvWinogradWeightsCS::DECLARE_GLOBAL_SHADER(FConvWinogradWeightsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283895"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradWeightsCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersConvWinogradWeightsCS.h, строка 24 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FConvWinogradWeightsCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283896"></a>

## UE::NNEHlslShaders::Internal::TInitCumSumCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersCumSumCS.h, строка 36 · prototype

```
UE::NNEHlslShaders::Internal::TInitCumSumCS::DECLARE_GLOBAL_SHADER(TInitCumSumCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283897"></a>

## UE::NNEHlslShaders::Internal::TInitCumSumCS::SHADER_PARAMETER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersCumSumCS.h, строка 44 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::TInitCumSumCS::SHADER_PARAMETER(uint32,NumThreadGroupsPerScan)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-283898"></a>

## UE::NNEHlslShaders::Internal::TCumSumCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersCumSumCS.h, строка 57 · prototype

```
UE::NNEHlslShaders::Internal::TCumSumCS::DECLARE_GLOBAL_SHADER(TCumSumCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283899"></a>

## UE::NNEHlslShaders::Internal::TCumSumCS::SHADER_PARAMETER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersCumSumCS.h, строка 65 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::TCumSumCS::SHADER_PARAMETER(uint32,NumThreadGroupsPerScan)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-283900"></a>

## UE::NNEHlslShaders::Internal::TElementWiseBinaryCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersElementWiseBinaryCS.h, строка 22 · prototype

```
UE::NNEHlslShaders::Internal::TElementWiseBinaryCS::DECLARE_GLOBAL_SHADER(TElementWiseBinaryCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283901"></a>

## UE::NNEHlslShaders::Internal::TElementWiseBinaryCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersElementWiseBinaryCS.h, строка 32 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::TElementWiseBinaryCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,LHSInput)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283902"></a>

## UE::NNEHlslShaders::Internal::TElementWiseBinaryCS::GetOpFunc

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersElementWiseBinaryCS.h, строка 44 · prototype

```
const FString UE::NNEHlslShaders::Internal::TElementWiseBinaryCS::GetOpFunc(EElementWiseBinaryOperatorType OpType)
```

[Разбор связанной реализации](symbols-0285.md#sym-284004)

<a id="sym-283903"></a>

## UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersElementWiseUnaryCS.h, строка 21 · prototype

```
UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::DECLARE_GLOBAL_SHADER(TElementWiseUnaryCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283904"></a>

## UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersElementWiseUnaryCS.h, строка 32 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283905"></a>

## UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersElementWiseUnaryCS.h, строка 45 · prototype

```
void UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0285.md#sym-284006)

<a id="sym-283906"></a>

## UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::GetOpFunc

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersElementWiseUnaryCS.h, строка 49 · prototype

```
const FString UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::GetOpFunc(EElementWiseUnaryOperatorType OpType)
```

[Разбор связанной реализации](symbols-0285.md#sym-284007)

<a id="sym-283907"></a>

## UE::NNEHlslShaders::Internal::TElementWiseVariadicCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersElementWiseVariadicCS.h, строка 23 · prototype

```
UE::NNEHlslShaders::Internal::TElementWiseVariadicCS::DECLARE_GLOBAL_SHADER(TElementWiseVariadicCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283908"></a>

## UE::NNEHlslShaders::Internal::TElementWiseVariadicCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersElementWiseVariadicCS.h, строка 36 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::TElementWiseVariadicCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input0)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283909"></a>

## UE::NNEHlslShaders::Internal::TElementWiseVariadicCS::GetOpFunc

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersElementWiseVariadicCS.h, строка 52 · prototype

```
const FString UE::NNEHlslShaders::Internal::TElementWiseVariadicCS::GetOpFunc(EElementWiseVariadicOperatorType OpType)
```

[Разбор связанной реализации](symbols-0285.md#sym-284009)

<a id="sym-283910"></a>

## UE::NNEHlslShaders::Internal::TGatherCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersGatherCS.h, строка 24 · prototype

```
UE::NNEHlslShaders::Internal::TGatherCS::DECLARE_GLOBAL_SHADER(TGatherCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283911"></a>

## UE::NNEHlslShaders::Internal::TGatherCS::SHADER_PARAMETER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersGatherCS.h, строка 34 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::TGatherCS::SHADER_PARAMETER(int32,Axis)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-283912"></a>

## UE::NNEHlslShaders::Internal::TGatherCS::FillInParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersGatherCS.h, строка 47 · prototype

```
void UE::NNEHlslShaders::Internal::TGatherCS::FillInParameters(int32 Axis,const NNE::FTensorShape & Data,const NNE::FTensorShape & Indices,FParameters & Parameters)
```

[Разбор связанной реализации](symbols-0285.md#sym-284011)

<a id="sym-283913"></a>

## UE::NNEHlslShaders::Internal::TGatherCS::GetGroupCount

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersGatherCS.h, строка 49 · prototype

```
FIntVector UE::NNEHlslShaders::Internal::TGatherCS::GetGroupCount(const FParameters & Parameters)
```

[Разбор связанной реализации](symbols-0285.md#sym-284012)

<a id="sym-283914"></a>

## UE::NNEHlslShaders::Internal::FGatherElementsCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersGatherElementsCS.h, строка 21 · prototype

```
UE::NNEHlslShaders::Internal::FGatherElementsCS::DECLARE_GLOBAL_SHADER(FGatherElementsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283915"></a>

## UE::NNEHlslShaders::Internal::FGatherElementsCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersGatherElementsCS.h, строка 30 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FGatherElementsCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283916"></a>

## UE::NNEHlslShaders::Internal::TGemmCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersGemmCS.h, строка 50 · prototype

```
UE::NNEHlslShaders::Internal::TGemmCS::DECLARE_GLOBAL_SHADER(TGemmCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283917"></a>

## UE::NNEHlslShaders::Internal::TGemmCS::SHADER_PARAMETER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersGemmCS.h, строка 61 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::TGemmCS::SHADER_PARAMETER(float,Alpha)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-283918"></a>

## UE::NNEHlslShaders::Internal::TGemmCS::FillInParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersGemmCS.h, строка 83 · prototype

```
void UE::NNEHlslShaders::Internal::TGemmCS::FillInParameters(float Alpha,float Beta,int32 TransA,int32 TransB,const NNE::FTensorShape & InputA,const NNE::FTensorShape & InputB,const NNE::FTensorShape * InputC,float CScalar,FParameters & Parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-283919"></a>

## UE::NNEHlslShaders::Internal::TGemmCS::FillInParametersMatMul

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersGemmCS.h, строка 85 · prototype

```
void UE::NNEHlslShaders::Internal::TGemmCS::FillInParametersMatMul(const NNE::FTensorShape & InputA,const NNE::FTensorShape & InputB,FParameters & Parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-283920"></a>

## UE::NNEHlslShaders::Internal::TGemmCS::GetGroupCount

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersGemmCS.h, строка 87 · prototype

```
FIntVector UE::NNEHlslShaders::Internal::TGemmCS::GetGroupCount(const FParameters & Parameters,EGemmAlgorithm Algorithm,int32 NumStackDimensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-283921"></a>

## UE::NNEHlslShaders::Internal::TGemmCS::GetAlgorithm

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersGemmCS.h, строка 88 · prototype

```
EGemmAlgorithm UE::NNEHlslShaders::Internal::TGemmCS::GetAlgorithm(const FParameters & Parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-283922"></a>

## UE::NNEHlslShaders::Internal::TInstanceNormalizationCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersInstanceNormalizationCS.h, строка 21 · prototype

```
UE::NNEHlslShaders::Internal::TInstanceNormalizationCS::DECLARE_GLOBAL_SHADER(TInstanceNormalizationCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283923"></a>

## UE::NNEHlslShaders::Internal::TInstanceNormalizationCS::SHADER_PARAMETER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersInstanceNormalizationCS.h, строка 27 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::TInstanceNormalizationCS::SHADER_PARAMETER(uint32,Num)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-283924"></a>

## UE::NNEHlslShaders::Internal::TLayerNormalizationCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersLayerNormalizationCS.h, строка 22 · prototype

```
UE::NNEHlslShaders::Internal::TLayerNormalizationCS::DECLARE_GLOBAL_SHADER(TLayerNormalizationCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283925"></a>

## UE::NNEHlslShaders::Internal::TLayerNormalizationCS::SHADER_PARAMETER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersLayerNormalizationCS.h, строка 32 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::TLayerNormalizationCS::SHADER_PARAMETER(uint32,Num)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-283926"></a>

## UE::NNEHlslShaders::Internal::TLayerNormalizationCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersLayerNormalizationCS.h, строка 49 · prototype

```
void UE::NNEHlslShaders::Internal::TLayerNormalizationCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0285.md#sym-284020)

<a id="sym-283927"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNNERuntimeRDGHlsl,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-283928"></a>

## UE::NNEHlslShaders::Internal::FPadCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersPadCS.h, строка 29 · prototype

```
UE::NNEHlslShaders::Internal::FPadCS::DECLARE_GLOBAL_SHADER(FPadCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283929"></a>

## UE::NNEHlslShaders::Internal::FPadCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersPadCS.h, строка 39 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FPadCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283930"></a>

## UE::NNEHlslShaders::Internal::FPadCS::LexFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersPadCS.h, строка 48 · prototype

```
void UE::NNEHlslShaders::Internal::FPadCS::LexFromString(EPadMode & OutValue,const TCHAR * StringVal)
```

[Разбор связанной реализации](symbols-0285.md#sym-284027)

<a id="sym-283931"></a>

## UE::NNEHlslShaders::Internal::FPoolCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersPoolCS.h, строка 29 · prototype

```
UE::NNEHlslShaders::Internal::FPoolCS::DECLARE_GLOBAL_SHADER(FPoolCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283932"></a>

## UE::NNEHlslShaders::Internal::FPoolCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersPoolCS.h, строка 39 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FPoolCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283933"></a>

## UE::NNEHlslShaders::Internal::TReduceCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersReduceCS.h, строка 39 · prototype

```
UE::NNEHlslShaders::Internal::TReduceCS::DECLARE_GLOBAL_SHADER(TReduceCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283934"></a>

## UE::NNEHlslShaders::Internal::TReduceCS::SHADER_PARAMETER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersReduceCS.h, строка 48 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::TReduceCS::SHADER_PARAMETER(int32,NumElemBeforeAxis)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-283935"></a>

## UE::NNEHlslShaders::Internal::TReduceCS::FillInParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersReduceCS.h, строка 59 · prototype

```
void UE::NNEHlslShaders::Internal::TReduceCS::FillInParameters(TConstArrayView<uint32> Shape,int32 Axis,FParameters * Parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-283936"></a>

## UE::NNEHlslShaders::Internal::TReduceCS::EnqueueRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersReduceCS.h, строка 60 · prototype

```
void UE::NNEHlslShaders::Internal::TReduceCS::EnqueueRDG(FRDGBuilder & GraphBuilder,FParameters * Parameters,FRDGBufferRef Input,FRDGBufferRef Output,EReduceOperatorType OperatorType,FRDGBufferRef Output2={})
```

Реализация для этой записи пока не установлена.

<a id="sym-283937"></a>

## UE::NNEHlslShaders::Internal::FResizeCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersResizeCS.h, строка 51 · prototype

```
UE::NNEHlslShaders::Internal::FResizeCS::DECLARE_GLOBAL_SHADER(FResizeCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283938"></a>

## UE::NNEHlslShaders::Internal::FResizeCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersResizeCS.h, строка 62 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FResizeCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283939"></a>

## UE::NNEHlslShaders::Internal::FResizeCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersResizeCS.h, строка 72 · prototype

```
void UE::NNEHlslShaders::Internal::FResizeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0285.md#sym-284033)

<a id="sym-283940"></a>

## UE::NNEHlslShaders::Internal::FResizeCS::CoordTransModeFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersResizeCS.h, строка 73 · prototype

```
ECoordTransMode UE::NNEHlslShaders::Internal::FResizeCS::CoordTransModeFromString(const TCHAR * StringVal)
```

[Разбор связанной реализации](symbols-0285.md#sym-284034)

<a id="sym-283941"></a>

## UE::NNEHlslShaders::Internal::FResizeCS::ModeFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersResizeCS.h, строка 74 · prototype

```
EMode UE::NNEHlslShaders::Internal::FResizeCS::ModeFromString(const TCHAR * StringVal)
```

[Разбор связанной реализации](symbols-0285.md#sym-284035)

<a id="sym-283942"></a>

## UE::NNEHlslShaders::Internal::FResizeCS::NearestModeFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersResizeCS.h, строка 75 · prototype

```
ENearestMode UE::NNEHlslShaders::Internal::FResizeCS::NearestModeFromString(const TCHAR * StringVal)
```

[Разбор связанной реализации](symbols-0285.md#sym-284036)

<a id="sym-283943"></a>

## UE::NNEHlslShaders::Internal::FScatterNDCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersScatterNDCS.h, строка 32 · prototype

```
UE::NNEHlslShaders::Internal::FScatterNDCS::DECLARE_GLOBAL_SHADER(FScatterNDCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283944"></a>

## UE::NNEHlslShaders::Internal::FScatterNDCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersScatterNDCS.h, строка 42 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FScatterNDCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<int>,InputIndices)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283945"></a>

## UE::NNEHlslShaders::Internal::FScatterNDCS::ReductionFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersScatterNDCS.h, строка 55 · prototype

```
EScatterNDReductionType UE::NNEHlslShaders::Internal::FScatterNDCS::ReductionFromString(const TCHAR * StringVal)
```

[Разбор связанной реализации](symbols-0285.md#sym-284038)

<a id="sym-283946"></a>

## UE::NNEHlslShaders::Internal::FSliceCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersSliceCS.h, строка 21 · prototype

```
UE::NNEHlslShaders::Internal::FSliceCS::DECLARE_GLOBAL_SHADER(FSliceCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283947"></a>

## UE::NNEHlslShaders::Internal::FSliceCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersSliceCS.h, строка 30 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FSliceCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283948"></a>

## UE::NNEHlslShaders::Internal::TSoftmaxCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersSoftmaxCS.h, строка 28 · prototype

```
UE::NNEHlslShaders::Internal::TSoftmaxCS::DECLARE_GLOBAL_SHADER(TSoftmaxCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283949"></a>

## UE::NNEHlslShaders::Internal::TSoftmaxCS::SHADER_PARAMETER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersSoftmaxCS.h, строка 38 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::TSoftmaxCS::SHADER_PARAMETER(uint32,Num)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-283950"></a>

## UE::NNEHlslShaders::Internal::FSplitCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersSplitCS.h, строка 23 · prototype

```
UE::NNEHlslShaders::Internal::FSplitCS::DECLARE_GLOBAL_SHADER(FSplitCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283951"></a>

## UE::NNEHlslShaders::Internal::FSplitCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersSplitCS.h, строка 34 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FSplitCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283952"></a>

## UE::NNEHlslShaders::Internal::FSplitCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersSplitCS.h, строка 43 · prototype

```
void UE::NNEHlslShaders::Internal::FSplitCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0285.md#sym-284042)

<a id="sym-283953"></a>

## UE::NNEHlslShaders::Internal::FTransposeCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersTransposeCS.h, строка 21 · prototype

```
UE::NNEHlslShaders::Internal::FTransposeCS::DECLARE_GLOBAL_SHADER(FTransposeCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283954"></a>

## UE::NNEHlslShaders::Internal::FTransposeCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersTransposeCS.h, строка 30 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FTransposeCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283955"></a>

## UE::NNEHlslShaders::Internal::ShaderDataTypeToName

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersTypeHelper.h, строка 25 · prototype

```
const TCHAR * UE::NNEHlslShaders::Internal::ShaderDataTypeToName(ENNEShaderDataType ShaderType)
```

[Разбор связанной реализации](symbols-0285.md#sym-284044)

<a id="sym-283956"></a>

## UE::NNEHlslShaders::Internal::TensorToShaderDataType

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersTypeHelper.h, строка 26 · prototype

```
ENNEShaderDataType UE::NNEHlslShaders::Internal::TensorToShaderDataType(ENNETensorDataType TensorType)
```

[Разбор связанной реализации](symbols-0285.md#sym-284045)

<a id="sym-283957"></a>

## UE::NNEHlslShaders::Internal::TensorDataTypeToPixelFormat

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersTypeHelper.h, строка 27 · prototype

```
EPixelFormat UE::NNEHlslShaders::Internal::TensorDataTypeToPixelFormat(ENNETensorDataType TensorType)
```

[Разбор связанной реализации](symbols-0285.md#sym-284046)

<a id="sym-283958"></a>

## UE::NNEHlslShaders::Internal::FUpsampleCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersUpsampleCS.h, строка 29 · prototype

```
UE::NNEHlslShaders::Internal::FUpsampleCS::DECLARE_GLOBAL_SHADER(FUpsampleCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-283959"></a>

## UE::NNEHlslShaders::Internal::FUpsampleCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersUpsampleCS.h, строка 39 · prototype

```
FParameters, UE::NNEHlslShaders::Internal::FUpsampleCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,Input)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-283960"></a>

## UE::NNEHlslShaders::Internal::FUpsampleCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Internal/NNEHlslShadersUpsampleCS.h, строка 48 · prototype

```
void UE::NNEHlslShaders::Internal::FUpsampleCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0285.md#sym-284048)

<a id="sym-283961"></a>

## UE::NNEHlslShaders::Internal::FHlslShaderBase::ShouldCompilePermutation

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShaderBase.cpp, строка 8 · function

```
bool UE::NNEHlslShaders::Internal::FHlslShaderBase::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsNNEShaders с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsNNEShaders(Parameters.Platform)
```

<a id="sym-283962"></a>

## UE::NNEHlslShaders::Internal::FGatherElementsCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShaderGatherElementsCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::FGatherElementsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–15

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
12 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FGatherElementsConstants::NUM_GROUP_THREADS)
14 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
```

<a id="sym-283963"></a>

## UE::NNEHlslShaders::Internal::TBatchNormalizationCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersBatchNormalizationCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::TBatchNormalizationCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–13

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
12 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FBatchNormalizationConstants::NUM_GROUP_THREADS)
```

<a id="sym-283964"></a>

## UE::NNEHlslShaders::Internal::TCastCS::ShouldCompilePermutation

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersCastCS.cpp, строка 11 · function

```
bool UE::NNEHlslShaders::Internal::TCastCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 11–30

```
13 Если (!FHlslShaderBase::ShouldCompilePermutation(Parameters))
15   Возвращает false
18 Объявляет — static TArray<ENNEShaderDataType> SupportedTypes = { ENNEShaderDataType::FLOAT16, ENNEShaderDataType::FLOAT32, ENNEShaderDataType::INT32 };
25 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
26 Объявляет — ENNEShaderDataType InputType = PermutationVector.Get<TCastCS::FInputType>();
27 Объявляет — ENNEShaderDataType OutputType = PermutationVector.Get<TCastCS::FOutputType>();
29 Возвращает SupportedTypes.Contains(InputType) && SupportedTypes.Contains(OutputType)
```

<a id="sym-283965"></a>

## UE::NNEHlslShaders::Internal::TCastCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersCastCS.cpp, строка 32 · function

```
void UE::NNEHlslShaders::Internal::TCastCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 32–45

```
34 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
36 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FCastConstants::NUM_GROUP_THREADS)
38 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
39 Объявляет — ENNEShaderDataType InputType = PermutationVector.Get<TCastCS::FInputType>();
40 Объявляет — ENNEShaderDataType OutputType = PermutationVector.Get<TCastCS::FOutputType>();
41 Вызывает OutEnvironment.SetDefine(TEXT("INPUT_TYPE"), ShaderDataTypeToName(InputType))
42 Вызывает OutEnvironment.SetDefine(TEXT("OUTPUT_TYPE"), ShaderDataTypeToName(OutputType))
44 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowRealTypes)
```

<a id="sym-283966"></a>

## UE::NNEHlslShaders::Internal::ConvUtils::GetXBlockShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 12 · function

```
TArray<int32> UE::NNEHlslShaders::Internal::ConvUtils::GetXBlockShape(TArrayView<const int32> GroupShape,TArrayView<const uint32> WShape,TArrayView<const int32> Dilations,TArrayView<const int32> Strides)
```

AST · строки 12–27

```
14 Вызывает check(WShape.Num() > 2)
15 Вызывает check(GroupShape.Num() == WShape.Num() - 2)
16 Вызывает check(Dilations.Num() == 0 || Dilations.Num() == GroupShape.Num())
17 Вызывает check(Strides.Num() == 0 || Strides.Num() == GroupShape.Num())
19 Объявляет — TArray<int32> Result;
20 Вызывает Result.SetNumUninitialized(GroupShape.Num())
21 Цикл — for (int32 i = 0; i < GroupShape.Num(); i++)
23   Объявляет — int32 DilatedKernelSize = (i < Dilations.Num() ? Dilations[i] : 1) * (WShape[2 + i] - 1) + 1;
24   Записывает в Result[i] значение DilatedKernelSize + (GroupShape[i] - 1) * (i < Strides.Num() ? Strides[i] : 1)
26 Возвращает Result
```

<a id="sym-283967"></a>

## UE::NNEHlslShaders::Internal::ConvUtils::GetNumThreadsPerGroup

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 29 · function

```
int32 UE::NNEHlslShaders::Internal::ConvUtils::GetNumThreadsPerGroup(EConvGroupSize GroupSize)
```

AST · строки 29–49

```
31 Объявляет — int32 NumThreadsPerGroup = 128;
32 Выбор ветви — switch (GroupSize)
34   Ветка EConvGroupSize::Size128
35     Записывает в NumThreadsPerGroup значение 128
36     Выходит из ближайшего цикла или switch — break;
37   Ветка EConvGroupSize::Size256
38     Записывает в NumThreadsPerGroup значение 256
39     Выходит из ближайшего цикла или switch — break;
40   Ветка EConvGroupSize::Size512
41     Записывает в NumThreadsPerGroup значение 512
42     Выходит из ближайшего цикла или switch — break;
43   Ветка default
44     Вызывает check(false)
45     Выходит из ближайшего цикла или switch — break;
47 Вызывает check(FMath::Log2((float)NumThreadsPerGroup) == FMath::Floor(FMath::Log2((float)NumThreadsPerGroup)))
48 Возвращает NumThreadsPerGroup
```

<a id="sym-283968"></a>

## UE::NNEHlslShaders::Internal::ConvUtils::GetGridShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 51 · function

```
TArray<int32> UE::NNEHlslShaders::Internal::ConvUtils::GetGridShape(TArrayView<const int32> YShape,TArrayView<const int32> GroupShape)
```

AST · строки 51–64

```
53 Вызывает check(YShape.Num() > 2)
54 Вызывает check(YShape.Num() == (GroupShape.Num() + 2))
56 Объявляет — TArray<int32> Result;
57 Вызывает Result.SetNumUninitialized(YShape.Num() - 2)
58 Цикл — for (int32 i = 2; i < YShape.Num(); i++)
60   Записывает в Result[i-2] значение FMath::DivideAndRoundUp(YShape[i], GroupShape[i-2])
63 Возвращает Result
```

<a id="sym-283969"></a>

## UE::NNEHlslShaders::Internal::ConvUtils::GetTotalSharedMemoryUsed

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 66 · function

```
uint32 UE::NNEHlslShaders::Internal::ConvUtils::GetTotalSharedMemoryUsed(uint32 ThreadGroupSize,uint32 Log2NumReadsPerThread)
```

AST · строки 66–69

```
68 Возвращает ThreadGroupSize * (1 + (1 << Log2NumReadsPerThread)) * sizeof(float)
```

<a id="sym-283970"></a>

## UE::NNEHlslShaders::Internal::FConvCS::ShouldCompilePermutation

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 73 · function

```
bool UE::NNEHlslShaders::Internal::FConvCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & InParameters)
```

AST · строки 73–91

```
75 Если (!FHlslShaderBase::ShouldCompilePermutation(InParameters))
77   Возвращает false
80 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
82 Объявляет — int Log2NumReadsPerThread = PermutationVector.Get<FConvNumReadsPerThread>();
83 Объявляет — int32 ConvGroupSize = ConvUtils::GetNumThreadsPerGroup(PermutationVector.Get<FConvGroupSize>());
85 Если (ConvUtils::GetTotalSharedMemoryUsed(ConvGroupSize, Log2NumReadsPerThread) > GetMaxComputeSharedMemory())
87   Возвращает false
90 Возвращает true
```

<a id="sym-283971"></a>

## UE::NNEHlslShaders::Internal::FConvCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 93 · function

```
void UE::NNEHlslShaders::Internal::FConvCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 93–97

```
95 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
96 Вызывает OutEnvironment.SetDefine(TEXT("MAX_NUM_DIMENSIONS"), FConvConstants::MAX_NUM_DIMENSIONS)
```

<a id="sym-283972"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetBiggestCompatibleGroupSize

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 101 · function

```
EConvGroupSize UE::NNEHlslShaders::Internal::FConvCS::GetBiggestCompatibleGroupSize(TArrayView<const uint32> WShape,TArrayView<const int32> Dilations,TArrayView<const int32> Strides)
```

AST · строки 101–128

```
103 Вызывает check(WShape.Num() > 2)
104 Вызывает check(Dilations.Num() == 0 || Dilations.Num() == WShape.Num() - 2)
105 Вызывает check(Strides.Num() == 0 || Strides.Num() == WShape.Num() - 2)
107 Цикл — for(EConvGroupSize TargetGroupSize = (EConvGroupSize)((uint8)EConvGroupSize::MAX - 1); (uint8)TargetGroupSize > 0; TargetGroupSize = (EConvGroupSize)((uint8)TargetGroupSize - 1))
109   Объявляет — const int32 NumDimensions = WShape.Num() - 2;
110   Объявляет — const TArray<int32> GroupShape = GetGroupShape(TargetGroupSize, NumDimensions);
111   Объявляет — TArray<int32> TargetXBlockShape = ConvUtils::GetXBlockShape(GroupShape, WShape, Dilations, Strides);
112   Объявляет — int32 XWindowSize = 1;
113   Цикл — for (int32 Idx = 0; Idx < NumDimensions; Idx++)
115     Обновляет XWindowSize операцией *= с TargetXBlockShape[Idx]
117   Объявляет — int32 NumReadsPerThread = FMath::DivideAndRoundUp(XWindowSize, ConvUtils::GetNumThreadsPerGroup(TargetGroupSize));
118   Объявляет — int32 Log2NumReadsPerThread = FMath::Max(FMath::RoundToPositiveInfinity(FMath::Log2((float)NumReadsPerThread)), FConvConstants::MIN_NUM_READS_PER_THREAD_POW2);
119   Объявляет — uint32 TotSharedMemoryUsed = ConvUtils::GetTotalSharedMemoryUsed(ConvUtils::GetNumThreadsPerGroup(TargetGroupSize), Log2NumReadsPerThread);
121   Если (TotSharedMemoryUsed <= GetMaxComputeSharedMemory() && Log2NumReadsPerThread <= FConvConstants::MAX_NUM_READS_PER_THREAD_POW2)
123     Возвращает TargetGroupSize
127 Возвращает EConvGroupSize::MAX
```

<a id="sym-283973"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetPadding

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 130 · function

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvCS::GetPadding(TArrayView<const uint32> XShape,TArrayView<const uint32> WShape,EConvAutoPad AutoPad,TArrayView<const int32> Dilations,TArrayView<const int32> Strides,TArrayView<const int32> Pads)
```

AST · строки 130–169

```
132 Вызывает check(XShape.Num() > 2)
133 Вызывает check(WShape.Num() == XShape.Num())
134 Вызывает check(Dilations.Num() == 0 || Dilations.Num() == WShape.Num() - 2)
135 Вызывает check(Strides.Num() == 0 || Strides.Num() == WShape.Num() - 2)
136 Вызывает check(AutoPad != EConvAutoPad::NOTSET || Pads.Num() == 2 * (WShape.Num() - 2))
138 Объявляет — int32 NumDimensions = XShape.Num() - 2;
139 Объявляет — TArray<int32> Result;
140 Вызывает Result.Init(0, 2 * NumDimensions)
142 Если (AutoPad == EConvAutoPad::NOTSET)
144   Возвращает TArray<int32>{Pads}
146 Иначе
146   Если (AutoPad == EConvAutoPad::VALID)
148     Возвращает Result
151 Цикл — for (int32 DimensionIndex = 0; DimensionIndex < NumDimensions; DimensionIndex++)
153   Объявляет — int32 DilatedKernelSize = (DimensionIndex < Dilations.Num() ? Dilations[DimensionIndex] : 1) * (WShape[DimensionIndex + 2] - 1) + 1;
154   Объявляет — int32 LastOutputIdx = ((int32) XShape[DimensionIndex + 2] + (DimensionIndex < Strides.Num() ? Strides[DimensionIndex] : 1) - 1) / (DimensionIndex < Strides.Num() ? Strides[DimensionIndex] : 1) - 1;
155   Объявляет — int32 TotalPad = LastOutputIdx * (DimensionIndex < Strides.Num() ? Strides[DimensionIndex] : 1) + DilatedKernelSize - XShape[DimensionIndex + 2];
156   Записывает в TotalPad значение TotalPad >= 0 ? TotalPad : 0
157   Если (AutoPad == EConvAutoPad::SAME_LOWER)
159     Записывает в Result[DimensionIndex] значение (TotalPad + 1) / 2
161   Иначе
163     Записывает в Result[DimensionIndex] значение TotalPad / 2
165   Записывает в Result[NumDimensions + DimensionIndex] значение TotalPad - Result[DimensionIndex]
168 Возвращает Result
```

<a id="sym-283974"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetOutputShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 171 · function

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvCS::GetOutputShape(TArrayView<const uint32> XShape,TArrayView<const uint32> WShape,EConvAutoPad AutoPad,TArrayView<const int32> Dilations,TArrayView<const int32> Strides,TArrayView<const int32> Pads)
```

AST · строки 171–197

```
173 Вызывает check(XShape.Num() > 2)
174 Вызывает check(WShape.Num() == XShape.Num())
175 Вызывает check(Dilations.Num() == 0 || Dilations.Num() == WShape.Num() - 2)
176 Вызывает check(Strides.Num() == 0 || Strides.Num() == WShape.Num() - 2)
177 Вызывает check(Pads.Num() == 0 || Pads.Num() == 2 * (WShape.Num() - 2))
179 Объявляет — TArray<int32> Padding = GetPadding(XShape, WShape, AutoPad, Dilations, Strides, Pads);
181 Объявляет — TArray<int32> Result;
182 Вызывает Result.SetNumUninitialized(XShape.Num())
183 Записывает в Result[0] значение XShape[0]
184 Записывает в Result[1] значение WShape[0]
186 Объявляет — int32 NumDimensions = XShape.Num() - 2;
187 Цикл — for (int32 DimensionIndex = 0; DimensionIndex < NumDimensions; DimensionIndex++)
189   Объявляет — int32 PaddedSize = XShape[2 + DimensionIndex] + Padding[DimensionIndex] + Padding[NumDimensions + DimensionIndex];
190   Объявляет — int32 DilatedKernelSize = (DimensionIndex < Dilations.Num() ? Dilations[DimensionIndex] : 1) * (WShape[2 + DimensionIndex] - 1) + 1;
191   Объявляет — float PaddeSizeMinusDilatedKernelSize = (float)(PaddedSize - DilatedKernelSize);
192   Объявляет — int32 OutputSize = (int32)(PaddeSizeMinusDilatedKernelSize / (DimensionIndex < Strides.Num() ? (float)Strides[DimensionIndex] : 1.0) + 1);
193   Записывает в Result[2 + DimensionIndex] значение OutputSize
196 Возвращает Result
```

<a id="sym-283975"></a>

## UE::NNEHlslShaders::Internal::FConvCS::FillInParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 199 · function

```
void UE::NNEHlslShaders::Internal::FConvCS::FillInParameters(EConvGroupSize GroupSize,TArrayView<const uint32> XShape,TArrayView<const uint32> WShape,bool HasB,EConvAutoPad AutoPad,int Group,TArrayView<const int32> Dilations,TArrayView<const int32> Strides,TArrayView<const int32> Pads,FConvCS::FParameters & Parameters)
```

AST с фрагментами · строки 199–263

```
202 Вызывает check(XShape.Num() > 2)
203 Вызывает check(WShape.Num() == XShape.Num())
204 Вызывает check(Dilations.Num() == 0 || Dilations.Num() == WShape.Num() - 2)
205 Вызывает check(Strides.Num() == 0 || Strides.Num() == WShape.Num() - 2)
206 Вызывает check(Pads.Num() == 0 || Pads.Num() == 2 * (WShape.Num() - 2))
207 Вызывает check(GroupSize != EConvGroupSize::MAX)
208 Вызывает check(WShape[0] > 0)
209 Вызывает check(WShape[1] > 0)
211 Объявляет — int32 NumDimensions = XShape.Num() - 2;
213 Объявляет — TArray<int32> Padding = GetPadding(XShape, WShape, AutoPad, Dilations, Strides, Pads);
214 Объявляет — TArray<int32> GroupShape = GetGroupShape(GroupSize, NumDimensions);
215 Объявляет — TArray<int32> YShape = GetOutputShape(XShape, WShape, AutoPad, Dilations, Strides, Pads);
216 Объявляет — TArray<int32> GridShape = ConvUtils::GetGridShape(YShape, GroupShape);
217 Объявляет — TArray<int32> XBlockShape = ConvUtils::GetXBlockShape(GroupShape, WShape, Dilations, Strides);
219 Объявляет — int32 GroupStride = 1;
220 Объявляет — int32 GroupThreadStride = 1;
221 Объявляет — int32 XBlockSize = 1;
222 Объявляет — int32 YMemoryStride = 1;
223 Объявляет — int32 XMemoryStride = 1;
224 Объявляет — int32 WChannelSize = 1;
225 Цикл — for (int32 i = NumDimensions-1; i >= 0; i--)
227   Объявляет — int32 Stride = i < Strides.Num() ? Strides[i] : 1;
228   Объявляет — int32 Dilation = i < Dilations.Num() ? Dilations[i] : 1;
229   Записывает в Parameters.Dilation_Stride_XBlockStartOffset_DilationXBlockStride[i] значение FIntVector4(Dilation, Stride, -Padding[i], Dilation * XBlockSize)
230   Записывает в Parameters.GroupStride_GroupShape_GroupThreadStride_StrideXBlockStride[i] значение FIntVector4(GroupStride, GroupShape[i], GroupThreadStride, Stride * XBlockSize)
231   Записывает в Parameters.YDimension_YMemoryStride_XDimension_XMemoryStride[i] значение FIntVector4(YShape[2 + i], YMemoryStride, XShape[2 + i], XMemoryStride)
232   Записывает в Parameters.XBlockStartStride_XBlockStride_WDimension_WDimensionDilationXBlockStride[i] значение FIntVector4(GroupShape[i] * Stride, XBlockSize, WShape[2 + i], WShape[2 + i] * Dilation * XBlockSize)
233   Записывает в Parameters.OneDiv_GroupStride_GroupThreadStride_XBlockStride[i] значение FVector4f(1.0/((float)GroupStride), 1.0/((float)GroupThreadStride), 1.0/((float)XBlockSize), 0.0)
235   Обновляет GroupStride операцией *= с GridShape[i]
236   Обновляет GroupThreadStride операцией *= с GroupShape[i]
237   Обновляет XBlockSize операцией *= с XBlockShape[i]
238   Обновляет YMemoryStride операцией *= с YShape[2 + i]
239   Обновляет XMemoryStride операцией *= с XShape[2 + i]
240   Обновляет WChannelSize операцией *= с WShape[2 + i]
243 Записывает в Parameters.NumWFeatures значение WShape[0]
244 Записывает в Parameters.NumWChannels значение WShape[1]
246 Записывает в Parameters.YBatchStride значение YShape[1] * YMemoryStride
247 Записывает в Parameters.YOutputKernelStride значение YMemoryStride
249 Записывает в Parameters.XBatchStride значение XShape[1] * XMemoryStride
250 Записывает в Parameters.XChannelStride значение XMemoryStride
252 Записывает в Parameters.XBlockSize значение XBlockSize
254 Записывает в Parameters.NumChannelsPerBatch значение FMath::Min((int32)((float)GroupThreadStride / (float)WChannelSize), (int32)WShape[1])
255 Записывает в check(Parameters.NumChannelsPerBatch > 0) Parameters.NumChannelBatches значение FMath::DivideAndRoundUp((int32)WShape[1], Parameters.NumChannelsPerBatch)
258 Записывает в Parameters.WOutputKernelStride значение WShape[1] * WChannelSize
259 Записывает в Parameters.WChannelBatchSize значение Parameters.NumChannelsPerBatch * WChannelSize
260 Записывает в Parameters.WChannelSize значение WChannelSize
262 Записывает в Parameters.GroupsDivM значение (float)Group / (float)WShape[0]
```

<a id="sym-283976"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetNumReadsPerThread

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 265 · function

```
int32 UE::NNEHlslShaders::Internal::FConvCS::GetNumReadsPerThread(EConvGroupSize GroupSize,TArrayView<const uint32> WShape,TArrayView<const int32> Dilations,TArrayView<const int32> Strides)
```

AST · строки 265–296

```
267 Вызывает check(WShape.Num() > 2)
268 Вызывает check(Dilations.Num() == 0 || Dilations.Num() == WShape.Num() - 2)
269 Вызывает check(Strides.Num() == 0 || Strides.Num() == WShape.Num() - 2)
271 Объявляет — int32 NumDimensions = WShape.Num() - 2;
273 Объявляет — TArray<int32> GroupShape = GetGroupShape(GroupSize, NumDimensions);
274 Объявляет — int32 NumThreadsPerGroup = 1;
275 Цикл — for (int32 i = 0; i < NumDimensions; i++)
277   Обновляет NumThreadsPerGroup операцией *= с GroupShape[i]
280 Объявляет — TArray<int32> XBlockShape = ConvUtils::GetXBlockShape(GroupShape, WShape, Dilations, Strides);
281 Объявляет — int32 NumXBlockElements = 1;
282 Цикл — for (int32 i = 0; i < NumDimensions; i++)
284   Обновляет NumXBlockElements операцией *= с XBlockShape[i]
287 Объявляет — int32 NumReads = FMath::DivideAndRoundUp(NumXBlockElements, NumThreadsPerGroup);
288 Объявляет — int32 NumReadsPow2 = FMath::Max(FMath::RoundToPositiveInfinity(FMath::Log2((float)NumReads)), FConvConstants::MIN_NUM_READS_PER_THREAD_POW2);
290 Если (NumReadsPow2 <= FConvConstants::MAX_NUM_READS_PER_THREAD_POW2)
292   Возвращает NumReadsPow2
295 Возвращает -1
```

<a id="sym-283977"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetGroupShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 298 · function

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvCS::GetGroupShape(EConvGroupSize GroupSize,int32 NumDimensions)
```

AST · строки 298–315

```
300 Вызывает check(NumDimensions > 0)
302 Объявляет — int32 NumThreadsPerGroup = ConvUtils::GetNumThreadsPerGroup(GroupSize);
304 Объявляет — int32 Power = (int32)FMath::Log2((float)NumThreadsPerGroup);
305 Объявляет — int32 MinPowerPerDim = (int32)((float)Power / (float)NumDimensions);
306 Объявляет — int32 PowerReminder = Power - NumDimensions * MinPowerPerDim;
308 Объявляет — TArray<int32> Result;
309 Вызывает Result.Init((int32)FMath::Pow((float)2.0, (float)MinPowerPerDim), NumDimensions)
310 Цикл — for (int32 i = 0; i < PowerReminder; i++)
312   Обновляет Result[NumDimensions-1-i] операцией *= с 2
314 Возвращает Result
```

<a id="sym-283978"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetGroupCount

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 317 · function

```
FIntVector UE::NNEHlslShaders::Internal::FConvCS::GetGroupCount(TArrayView<const int32> YShape,TArrayView<const int32> GroupShape)
```

AST · строки 317–329

```
319 Вызывает check(YShape.Num() > 2)
320 Вызывает check(YShape.Num() == (GroupShape.Num() + 2))
322 Объявляет — int32 ThreadGroupCountValueX = 1;
323 Цикл — for (int32 i = 2; i < YShape.Num(); i++)
325   Обновляет ThreadGroupCountValueX операцией *= с FMath::DivideAndRoundUp(YShape[i], GroupShape[i-2])
328 Возвращает FIntVector(ThreadGroupCountValueX, YShape[1], YShape[0])
```

<a id="sym-283979"></a>

## UE::NNEHlslShaders::Internal::FConvCS::GetMinimalGroupSize

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 331 · function

```
EConvGroupSize UE::NNEHlslShaders::Internal::FConvCS::GetMinimalGroupSize(TArrayView<const int32> WShape)
```

AST · строки 331–349

```
333 Объявляет — const int32 NumDimensions = WShape.Num() - 2;
334 Объявляет — int32 WChannelSize = 1;
335 Цикл — for (int32 i = 0; i < NumDimensions; i++)
337   Обновляет WChannelSize операцией *= с WShape[2 + i]
340 Цикл — for (int32 i = 0; i < (int32)EConvGroupSize::MAX; i++)
342   Если (ConvUtils::GetNumThreadsPerGroup((EConvGroupSize)i) >= WChannelSize)
344     Возвращает (EConvGroupSize)i
348 Возвращает EConvGroupSize::MAX
```

<a id="sym-283980"></a>

## UE::NNEHlslShaders::Internal::FConvCS::LexFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvCS.cpp, строка 351 · function

```
void UE::NNEHlslShaders::Internal::FConvCS::LexFromString(EConvAutoPad & OutValue,const TCHAR * StringVal)
```

AST · строки 351–358

```
353 Записывает в OutValue значение EConvAutoPad::NOTSET
354 Если (FCString::Stricmp(StringVal, TEXT("NOTSET")) == 0)
354   Записывает в OutValue значение EConvAutoPad::NOTSET
355 Иначе
355   Если (FCString::Stricmp(StringVal, TEXT("SAME_UPPER")) == 0)
355     Записывает в OutValue значение EConvAutoPad::SAME_UPPER
356   Иначе
356     Если (FCString::Stricmp(StringVal, TEXT("SAME_LOWER")) == 0)
356       Записывает в OutValue значение EConvAutoPad::SAME_LOWER
357     Иначе
357       Если (FCString::Stricmp(StringVal, TEXT("VALID")) == 0)
357         Записывает в OutValue значение EConvAutoPad::VALID
```

<a id="sym-283981"></a>

## UE::NNEHlslShaders::Internal::FConvMatmulCS::GetGroupCount

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvMatmulCS.cpp, строка 8 · function

```
FIntVector UE::NNEHlslShaders::Internal::FConvMatmulCS::GetGroupCount(TConstArrayView<uint32> OutputShape)
```

AST · строки 8–23

```
10 Объявляет — constexpr int32 NUM_PIXEL_PER_THREADGROUP = 32 ;
11 Объявляет — constexpr int32 NUM_CHANNEL_PER_THREADGROUP = 32 ;
13 Вызывает check(OutputShape.Num() == 4)
15 Объявляет — int32 NumBatch = OutputShape[0];
16 Объявляет — int32 NumChannel = OutputShape[1];
17 Объявляет — int32 NumPixel = OutputShape[2] * OutputShape[3];
19 Возвращает FIntVector( FMath::DivideAndRoundUp(NumPixel, NUM_PIXEL_PER_THREADGROUP), FMath::DivideAndRoundUp(NumChannel, NUM_CHANNEL_PER_THREADGROUP), NumBatch)
```

<a id="sym-283982"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvTransposeCS.cpp, строка 7 · function

```
void UE::NNEHlslShaders::Internal::FConvTransposeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 7–11

```
9 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
10 Вызывает OutEnvironment.SetDefine(TEXT("MAX_NUM_STACK_DIMENSIONS"), FConvTransposeConstants::MAX_NUM_DIMENSIONS)
```

<a id="sym-283983"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetOutputShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvTransposeCS.cpp, строка 13 · function

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvTransposeCS::GetOutputShape(TArrayView<const uint32> XShape,TArrayView<const uint32> WShape,EConvTransposeAutoPad AutoPad,TArrayView<const int32> Dilations,TArrayView<const int32> Strides,TArrayView<const int32> Pads,TArrayView<const int32> OutputPadding,int32 Group)
```

AST · строки 13–37

```
15 Вызывает check(XShape.Num() > 2)
16 Вызывает check(WShape.Num() == XShape.Num())
17 Вызывает check(Dilations.Num() == 0 || Dilations.Num() == WShape.Num() - 2)
18 Вызывает check(Strides.Num() == 0 || Strides.Num() == WShape.Num() - 2)
19 Вызывает check(AutoPad != EConvTransposeAutoPad::NOTSET || Pads.Num() == 2 * (WShape.Num() - 2))
21 Объявляет — TArray<int32> Padding = GetPadding(WShape, AutoPad, Dilations, Strides, Pads, OutputPadding);
23 Объявляет — TArray<int32> Result;
24 Вызывает Result.SetNumUninitialized(XShape.Num())
25 Записывает в Result[0] значение XShape[0]
26 Записывает в Result[1] значение WShape[1] * Group
28 Объявляет — int32 NumDimensions = XShape.Num() - 2;
29 Цикл — for (int32 DimensionIndex = 0; DimensionIndex < NumDimensions; DimensionIndex++)
31   Записывает в Result[DimensionIndex + 2] значение Strides[DimensionIndex] * (XShape[DimensionIndex + 2] - 1) + OutputPadding[DimensionIndex] + ((WShape[DimensionIndex + 2] - 1) * Dilations[DimensionIndex] + 1) - Padding[DimensionIndex] - Padding[Strides.Num() + DimensionIndex]
36 Возвращает Result
```

<a id="sym-283984"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::FillInParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvTransposeCS.cpp, строка 39 · function

```
void UE::NNEHlslShaders::Internal::FConvTransposeCS::FillInParameters(EConvTransposeGroupSize GroupSize,TArrayView<const uint32> XShape,TArrayView<const uint32> WShape,bool HasB,EConvTransposeAutoPad AutoPad,int32 Group,TArrayView<const int32> Dilations,TArrayView<const int32> Strides,TArrayView<const int32> Pads,TArrayView<const int32> OutputPadding,FConvTransposeCS::FParameters & Parameters)
```

AST с фрагментами · строки 39–103

```
41 Вызывает check(XShape.Num() > 2)
42 Вызывает check(WShape.Num() == XShape.Num())
43 Вызывает check(Dilations.Num() == 0 || Dilations.Num() == WShape.Num() - 2)
44 Вызывает check(Strides.Num() == 0 || Strides.Num() == WShape.Num() - 2)
45 Вызывает check(AutoPad != EConvTransposeAutoPad::NOTSET || Pads.Num() == 2 * (WShape.Num() - 2))
46 Вызывает check(GetNumReadsPerThread(GroupSize, WShape, Dilations, Strides) >= 0)
47 Вызывает check(WShape[0] > 0)
48 Вызывает check(WShape[1] > 0)
50 Объявляет — int32 NumDimensions = XShape.Num() - 2;
52 Объявляет — TArray<int32> Padding = GetPadding(WShape, AutoPad, Dilations, Strides, Pads, OutputPadding);
53 Объявляет — TArray<int32> GroupShape = GetGroupShape(GroupSize, NumDimensions);
54 Объявляет — TArray<int32> YShape = GetOutputShape(XShape, WShape, AutoPad, Dilations, Strides, Pads, OutputPadding, Group);
55 Объявляет — TArray<int32> GridShape = GetGridShape(YShape, GroupShape);
56 Объявляет — TArray<int32> XBlockShape = GetXBlockShape(GroupShape, WShape, Dilations, Strides);
58 Объявляет — int32 GroupStride = 1;
59 Объявляет — int32 GroupThreadStride = 1;
60 Объявляет — int32 XBlockSize = 1;
61 Объявляет — int32 YMemoryStride = 1;
62 Объявляет — int32 XMemoryStride = 1;
63 Объявляет — int32 WChannelSize = 1;
64 Цикл — for (int32 i = NumDimensions - 1; i >= 0; i--)
66   Объявляет — int32 Stride = i < Strides.Num() ? Strides[i] : 1;
67   Объявляет — int32 Dilation = i < Dilations.Num() ? Dilations[i] : 1;
68   Записывает в Parameters.Dilation_Stride_XBlockStartOffset_DilationXBlockStride[i] значение FIntVector4(Dilation, Stride, Padding[i] + Dilations[i] * (1 - WShape[2 + i]), Dilation * XBlockSize)
69   Записывает в Parameters.GroupStride_GroupShape_GroupThreadStride_StrideXBlockStride[i] значение FIntVector4(GroupStride, GroupShape[i], GroupThreadStride, XBlockSize)
70   Записывает в Parameters.YDimension_YMemoryStride_XDimension_XMemoryStride[i] значение FIntVector4(YShape[2 + i], YMemoryStride, XShape[2 + i], XMemoryStride)
71   Записывает в Parameters.XBlockStartStride_XBlockStride_WDimension_WDimensionDilationXBlockStride[i] значение FIntVector4(GroupShape[i], XBlockSize, WShape[2 + i], WShape[2 + i] * Dilation * XBlockSize)
72   Записывает в Parameters.OneDiv_GroupStride_GroupThreadStride_OneDivStride[i] значение FVector4f(1.0 / ((float)GroupStride), 1.0 / ((float)GroupThreadStride), 1.0 / ((float)XBlockSize), 1.0 / ((float)Stride))
74   Обновляет GroupStride операцией *= с GridShape[i]
75   Обновляет GroupThreadStride операцией *= с GroupShape[i]
76   Обновляет XBlockSize операцией *= с XBlockShape[i]
77   Обновляет YMemoryStride операцией *= с YShape[2 + i]
78   Обновляет XMemoryStride операцией *= с XShape[2 + i]
79   Обновляет WChannelSize операцией *= с WShape[2 + i]
82 Записывает в Parameters.NumWChannels значение WShape[0]
83 Записывает в Parameters.NumOutChannelsDivGroup значение WShape[1]
85 Записывает в Parameters.YBatchStride значение YShape[1] * YMemoryStride
86 Записывает в Parameters.YOutputKernelStride значение YMemoryStride
88 Записывает в Parameters.XBatchStride значение XShape[1] * XMemoryStride
89 Записывает в Parameters.XChannelStride значение XMemoryStride
91 Записывает в Parameters.XBlockSize значение XBlockSize
93 Записывает в Parameters.NumChannelsPerBatch значение FMath::Min((int32)((float)GroupThreadStride / (float)WChannelSize), (int32)WShape[0])
94 Записывает в check(Parameters.NumChannelsPerBatch > 0) Parameters.NumChannelBatches значение FMath::DivideAndRoundUp((int32)WShape[0], Parameters.NumChannelsPerBatch)
97 Записывает в Parameters.WOutputKernelStride значение WShape[1] * WChannelSize
98 Записывает в Parameters.WChannelBatchSize значение Parameters.NumChannelsPerBatch * WShape[1] * WChannelSize
99 Записывает в Parameters.WChannelSize значение WChannelSize
101 Записывает в Parameters.GroupsDivM значение 1.0 / ((float)WShape[1] * Group)
102 Записывает в Parameters.OneDivGroup значение 1.0 / (float)Group
```

<a id="sym-283985"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetNumReadsPerThread

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvTransposeCS.cpp, строка 105 · function

```
int32 UE::NNEHlslShaders::Internal::FConvTransposeCS::GetNumReadsPerThread(EConvTransposeGroupSize GroupSize,TArrayView<const uint32> WShape,TArrayView<const int32> Dilations,TArrayView<const int32> Strides)
```

AST · строки 105–136

```
107 Вызывает check(WShape.Num() > 2)
108 Вызывает check(Dilations.Num() == 0 || Dilations.Num() == WShape.Num() - 2)
109 Вызывает check(Strides.Num() == 0 || Strides.Num() == WShape.Num() - 2)
111 Объявляет — int32 NumDimensions = WShape.Num() - 2;
113 Объявляет — TArray<int32> GroupShape = GetGroupShape(GroupSize, NumDimensions);
114 Объявляет — int32 NumThreadsPerGroup = 1;
115 Цикл — for (int32 i = 0; i < NumDimensions; i++)
117   Обновляет NumThreadsPerGroup операцией *= с GroupShape[i]
120 Объявляет — TArray<int32> XBlockShape = GetXBlockShape(GroupShape, WShape, Dilations, Strides);
121 Объявляет — int32 NumXBlockElements = 1;
122 Цикл — for (int32 i = 0; i < NumDimensions; i++)
124   Обновляет NumXBlockElements операцией *= с XBlockShape[i]
127 Объявляет — int32 NumReads = FMath::DivideAndRoundUp(NumXBlockElements, NumThreadsPerGroup);
128 Объявляет — int32 NumReadsPow2 = FMath::Max(FMath::RoundToPositiveInfinity(FMath::Log2((float)NumReads)), FConvTransposeConstants::MIN_NUM_READS_PER_THREAD_POW2);
130 Если (NumReadsPow2 <= FConvTransposeConstants::MAX_NUM_READS_PER_THREAD_POW2)
132   Возвращает NumReadsPow2
135 Возвращает -1
```

<a id="sym-283986"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetGroupShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvTransposeCS.cpp, строка 138 · function

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvTransposeCS::GetGroupShape(EConvTransposeGroupSize GroupSize,int32 NumDimensions)
```

AST · строки 138–156

```
140 Вызывает check(NumDimensions > 0)
142 Объявляет — int32 NumThreadsPerGroup = GetNumThreadsPerGroup(GroupSize);
144 Объявляет — int32 Power = (int32)FMath::Log2((float)NumThreadsPerGroup);
145 Объявляет — int32 MinPowerPerDim = (int32)((float)Power / (float)NumDimensions);
146 Объявляет — int32 PowerReminder = Power - NumDimensions * MinPowerPerDim;
148 Объявляет — TArray<int32> Result;
149 Вызывает Result.Init((int32)FMath::Pow((float)2.0, (float)MinPowerPerDim), NumDimensions)
150 Цикл — for (int32 i = 0; i < PowerReminder; i++)
152   Обновляет Result[NumDimensions - 1 - i] операцией *= с 2
155 Возвращает Result
```

<a id="sym-283987"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetGroupCount

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvTransposeCS.cpp, строка 158 · function

```
FIntVector UE::NNEHlslShaders::Internal::FConvTransposeCS::GetGroupCount(TArrayView<const int32> YShape,TArrayView<const int32> GroupShape)
```

AST · строки 158–170

```
160 Вызывает check(YShape.Num() > 2)
161 Вызывает check(YShape.Num() == (GroupShape.Num() + 2))
163 Объявляет — int32 ThreadGroupCountValueX = 1;
164 Цикл — for (int32 i = 2; i < YShape.Num(); i++)
166   Обновляет ThreadGroupCountValueX операцией *= с FMath::DivideAndRoundUp(YShape[i], GroupShape[i - 2])
169 Возвращает FIntVector(ThreadGroupCountValueX, YShape[1], YShape[0])
```

<a id="sym-283988"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetMinimalGroupSize

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvTransposeCS.cpp, строка 172 · function

```
EConvTransposeGroupSize UE::NNEHlslShaders::Internal::FConvTransposeCS::GetMinimalGroupSize(TArrayView<const uint32> WShape)
```

AST · строки 172–190

```
174 Объявляет — int32 NumDimensions = WShape.Num() - 2;
175 Объявляет — int32 WChannelSize = 1;
176 Цикл — for (int32 i = 0; i < NumDimensions; i++)
178   Обновляет WChannelSize операцией *= с WShape[2 + i]
181 Цикл — for (int32 i = 0; i < (int32)EConvTransposeGroupSize::MAX; i++)
183   Если (GetNumThreadsPerGroup((EConvTransposeGroupSize)i) >= WChannelSize)
185     Возвращает (EConvTransposeGroupSize)i
189 Возвращает EConvTransposeGroupSize::MAX
```

<a id="sym-283989"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetXBlockShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvTransposeCS.cpp, строка 192 · function

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvTransposeCS::GetXBlockShape(TArrayView<const int32> GroupShape,TArrayView<const uint32> WShape,TArrayView<const int32> Dilations,TArrayView<const int32> Strides)
```

AST · строки 192–207

```
194 Вызывает check(WShape.Num() > 2)
195 Вызывает check(GroupShape.Num() == WShape.Num() - 2)
196 Вызывает check(Dilations.Num() == 0 || Dilations.Num() == GroupShape.Num())
197 Вызывает check(Strides.Num() == 0 || Strides.Num() == GroupShape.Num())
199 Объявляет — TArray<int32> Result;
200 Вызывает Result.SetNumUninitialized(GroupShape.Num())
201 Цикл — for (int32 i = 0; i < GroupShape.Num(); i++)
203   Объявляет — int32 DilatedKernelSize = (i < Dilations.Num() ? Dilations[i] : 1) * (WShape[2 + i] - 1) + 1;
204   Записывает в Result[i] значение DilatedKernelSize + (GroupShape[i] - 1)
206 Возвращает Result
```

<a id="sym-283990"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetPadding

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvTransposeCS.cpp, строка 209 · function

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvTransposeCS::GetPadding(TArrayView<const uint32> WShape,EConvTransposeAutoPad AutoPad,TArrayView<const int32> Dilations,TArrayView<const int32> Strides,TArrayView<const int32> Pads,TArrayView<const int32> OutputPadding)
```

AST · строки 209–245

```
211 Вызывает check(WShape.Num() > 2)
212 Вызывает check(Dilations.Num() == 0 || Dilations.Num() == WShape.Num() - 2)
213 Вызывает check(Strides.Num() == 0 || Strides.Num() == WShape.Num() - 2)
214 Вызывает check(AutoPad != EConvTransposeAutoPad::NOTSET || Pads.Num() == 2 * (WShape.Num() - 2))
216 Объявляет — int32 NumDimensions = WShape.Num() - 2;
217 Объявляет — TArray<int32> Result;
218 Вызывает Result.Init(0, 2 * NumDimensions)
220 Если (AutoPad == EConvTransposeAutoPad::NOTSET)
222   Возвращает TArray<int32>{Pads}
224 Иначе
224   Если (AutoPad == EConvTransposeAutoPad::VALID)
226     Возвращает Result
229 Цикл — for (int32 DimensionIndex = 0; DimensionIndex < NumDimensions; DimensionIndex++)
231   Объявляет — int32 TotalPad = (WShape[DimensionIndex + 2] - 1) * Dilations[DimensionIndex] - Strides[DimensionIndex] + OutputPadding[DimensionIndex] + 1;
233   Если (AutoPad == EConvTransposeAutoPad::SAME_LOWER)
235     Записывает в Result[DimensionIndex] значение (TotalPad + 1) / 2
237   Иначе
239     Записывает в Result[DimensionIndex] значение TotalPad / 2
241   Записывает в Result[NumDimensions + DimensionIndex] значение TotalPad - Result[DimensionIndex]
244 Возвращает Result
```

<a id="sym-283991"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetNumThreadsPerGroup

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvTransposeCS.cpp, строка 247 · function

```
int32 UE::NNEHlslShaders::Internal::FConvTransposeCS::GetNumThreadsPerGroup(EConvTransposeGroupSize GroupSize)
```

AST · строки 247–267

```
249 Объявляет — int32 NumThreadsPerGroup = 128;
250 Выбор ветви — switch (GroupSize)
252   Ветка EConvTransposeGroupSize::Size128
253     Записывает в NumThreadsPerGroup значение 128
254     Выходит из ближайшего цикла или switch — break;
255   Ветка EConvTransposeGroupSize::Size256
256     Записывает в NumThreadsPerGroup значение 256
257     Выходит из ближайшего цикла или switch — break;
258   Ветка EConvTransposeGroupSize::Size512
259     Записывает в NumThreadsPerGroup значение 512
260     Выходит из ближайшего цикла или switch — break;
261   Ветка default
262     Записывает в NumThreadsPerGroup значение 128
263     Выходит из ближайшего цикла или switch — break;
265 Вызывает check(FMath::Log2((float)NumThreadsPerGroup) == FMath::Floor(FMath::Log2((float)NumThreadsPerGroup)))
266 Возвращает NumThreadsPerGroup
```

<a id="sym-283992"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::GetGridShape

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvTransposeCS.cpp, строка 269 · function

```
TArray<int32> UE::NNEHlslShaders::Internal::FConvTransposeCS::GetGridShape(TArrayView<const int32> YShape,TArrayView<const int32> GroupShape)
```

AST · строки 269–282

```
271 Вызывает check(YShape.Num() > 2)
272 Вызывает check(YShape.Num() == (GroupShape.Num() + 2))
274 Объявляет — TArray<int32> Result;
275 Вызывает Result.SetNumUninitialized(YShape.Num() - 2)
276 Цикл — for (int32 i = 2; i < YShape.Num(); i++)
278   Записывает в Result[i - 2] значение FMath::DivideAndRoundUp(YShape[i], GroupShape[i - 2])
281 Возвращает Result
```

<a id="sym-283993"></a>

## UE::NNEHlslShaders::Internal::FConvTransposeCS::LexFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvTransposeCS.cpp, строка 284 · function

```
void UE::NNEHlslShaders::Internal::FConvTransposeCS::LexFromString(EConvTransposeAutoPad & OutValue,const TCHAR * StringVal)
```

AST · строки 284–291

```
286 Записывает в OutValue значение EConvTransposeAutoPad::NOTSET
287 Если (FCString::Stricmp(StringVal, TEXT("NOTSET")) == 0)
287   Записывает в OutValue значение EConvTransposeAutoPad::NOTSET
288 Иначе
288   Если (FCString::Stricmp(StringVal, TEXT("SAME_UPPER")) == 0)
288     Записывает в OutValue значение EConvTransposeAutoPad::SAME_UPPER
289   Иначе
289     Если (FCString::Stricmp(StringVal, TEXT("SAME_LOWER")) == 0)
289       Записывает в OutValue значение EConvTransposeAutoPad::SAME_LOWER
290     Иначе
290       Если (FCString::Stricmp(StringVal, TEXT("VALID")) == 0)
290         Записывает в OutValue значение EConvTransposeAutoPad::VALID
```

<a id="sym-283994"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradInputCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvWinogradInputCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::FConvWinogradInputCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–11

```
10 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FConvWinogradInputConstants::THREADGROUP_SIZE_X)
```

<a id="sym-283995"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::ShouldCompilePermutation

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvWinogradMMMCS.cpp, строка 12 · function

```
bool UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 12–25

```
14 Ветка препроцессора — #if PLATFORM_MAC
15   Возвращает false
16   Ветка препроцессора — #else
17     Если (!FHlslShaderBase::ShouldCompilePermutation(Parameters))
19       Возвращает false
21     Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
22     Объявляет — ENNEShaderDataType DataType = PermutationVector.Get<FConvWinogradMMMCS::FDataType>();
23     Возвращает DataType == ENNEShaderDataType::FLOAT16 || DataType == ENNEShaderDataType::FLOAT32
```

<a id="sym-283996"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvWinogradMMMCS.cpp, строка 27 · function

```
void UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 27–50

```
29 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
30 Объявляет — ENNEShaderDataType DataType = PermutationVector.Get<FConvWinogradMMMCS::FDataType>();
31 Вызывает OutEnvironment.SetDefine(TEXT("WORK_TYPE"), ShaderDataTypeToName(DataType))
35 Если (DataType == ENNEShaderDataType::FLOAT16)
37   Вызывает OutEnvironment.SetDefine(TEXT("WORK_TYPE_VECTOR"), TEXT("float16_t2"))
39 Иначе
39   Если (DataType == ENNEShaderDataType::FLOAT32)
41     Вызывает OutEnvironment.SetDefine(TEXT("WORK_TYPE_VECTOR"), TEXT("float2"))
43   Иначе
45     Вызывает OutEnvironment.SetDefine(TEXT("WORK_TYPE_VECTOR"), TEXT("UNSUPPORTED_DATA_TYPE"))
48 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
49 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowRealTypes)
```

<a id="sym-283997"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::GetOptimalBlockSizeN

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvWinogradMMMCS.cpp, строка 53 · function

```
int UE::NNEHlslShaders::Internal::FConvWinogradMMMCS::GetOptimalBlockSizeN(int M,int K,int N)
```

AST · строки 53–87

```
55 Операция — struct PerformanceData { int BlockSizeN; float LowFlops; float HighFlops; }
63 Объявляет — PerformanceData Performance[3] = { { 16, 125, 250 }, { 32, 200, 280 }, { 64, 290, 300 } };
70 Объявляет — bool UseHighFlops = M / N < 250;
71 Объявляет — float SmallestDuration = std::numeric_limits<float>::infinity();
72 Объявляет — int Result = 0;
73 Цикл — for (int i = 0; i < sizeof(Performance) / sizeof(Performance[0]); i++)
75   Объявляет — float Flops = UseHighFlops ? Performance[i].HighFlops : Performance[i].LowFlops;
76   Объявляет — int Mask = Performance[i].BlockSizeN - 1;
78   Объявляет — int NExtended = (N + Mask) & ~Mask;
79   Объявляет — float Duration = NExtended / Flops;
80   Если (SmallestDuration > Duration)
82     Записывает в SmallestDuration значение Duration
83     Записывает в Result значение Performance[i].BlockSizeN
86 Возвращает Result
```

<a id="sym-283998"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradOutputCS::ShouldCompilePermutation

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvWinogradOutputCS.cpp, строка 11 · function

```
bool UE::NNEHlslShaders::Internal::FConvWinogradOutputCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 11–20

```
13 Если (!FHlslShaderBase::ShouldCompilePermutation(Parameters))
15   Возвращает false
17 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
18 Объявляет — ENNEShaderDataType DataType = PermutationVector.Get<FConvWinogradOutputCS::FDataType>();
19 Возвращает DataType == ENNEShaderDataType::FLOAT16 || DataType == ENNEShaderDataType::FLOAT32
```

<a id="sym-283999"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradOutputCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvWinogradOutputCS.cpp, строка 22 · function

```
void UE::NNEHlslShaders::Internal::FConvWinogradOutputCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 22–31

```
24 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
25 Объявляет — ENNEShaderDataType DataType = PermutationVector.Get<FConvWinogradOutputCS::FDataType>();
26 Вызывает OutEnvironment.SetDefine(TEXT("WORK_TYPE"), ShaderDataTypeToName(DataType))
28 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FConvWinogradOutputConstants::THREADGROUP_SIZE_X)
29 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
30 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowRealTypes)
```

<a id="sym-284000"></a>

## UE::NNEHlslShaders::Internal::FConvWinogradWeightsCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersConvWinogradWeightsCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::FConvWinogradWeightsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–11

```
10 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FConvWinogradWeightsConstants::THREADGROUP_SIZE_X)
```

