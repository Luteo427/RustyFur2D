# GLTFObjectModelProperty

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFObjectModelProperty.xml)

Описывает, как получить доступ к свойству, определенному в объектной модели glTF.

GLTFObjectModelProperty определяет сопоставление между свойством в объектной модели glTF и NodePath в дереве сцены Godot. Это можно использовать для анимации свойств в файле glTF с помощью расширения `KHR_animation_pointer` или для доступа к ним через независимый от движка скрипт, такой как граф поведения, определенный расширением `KHR_interactivity`.
Свойство glTF идентифицируется указателем(ями) JSON, хранящимся в `json_pointers`, в то время как свойство Godot, с которым оно сопоставляется, определяется `node_paths`. В большинстве случаев `json_pointers` и `node_paths` будут иметь только один элемент, но в некоторых случаях один указатель glTF JSON будет сопоставляться с несколькими свойствами Godot, или одно свойство Godot будет сопоставляться с несколькими указателями glTF JSON, или это может быть отношение «многие ко многим».
Объекты [Expression](type-Expression.md) могут использоваться для определения преобразований между данными, например, когда glTF определяет угол в радианах, а Godot использует градусы. Свойство `object_model_type` определяет тип данных, хранящихся в файле glTF, как определено объектной моделью, см. `GLTFObjectModelType` для возможных значений.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [GLTF Object Model](https://github.com/KhronosGroup/glTF/blob/main/specification/2.0/ObjectModel.adoc)
- [KHR_animation_pointer GLTF extension](https://github.com/KhronosGroup/glTF/tree/main/extensions/2.0/Khronos/KHR_animation_pointer)

## Методы

<a id="entry-dc883967ed2ab8"></a>

### `append_node_path(node_path: NodePath) → void`

[gltf_object_model_property.cpp, строка 78](../source/modules/cce0cef93f39d0.html#f1)

Добавляет [NodePath](type-NodePath.md) к `node_paths`. Это может использоваться классами [GLTFDocumentExtension](type-GLTFDocumentExtension.md) для определения того, как свойство объектной модели glTF сопоставляется со свойством Godot или несколькими свойствами Godot. Предпочитайте использовать `append_path_to_property` для простых случаев. Обязательно также вызовите `set_types` один раз (порядок не имеет значения).

<a id="entry-fb8c2fc738a179"></a>

### `append_path_to_property(node_path: NodePath, prop_name: StringName) → void`

[gltf_object_model_property.cpp, строка 82](../source/modules/cce0cef93f39d0.html#f2)

Высокоуровневая оболочка над `append_node_path`, которая обрабатывает наиболее распространенные случаи. Она создает новый [NodePath](type-NodePath.md), используя `node_path` в качестве базы, и добавляет `prop_name` к подпути. Обязательно вызовите `set_types` один раз (порядок не имеет значения).

<a id="entry-820bca4e288ca9"></a>

### `get_accessor_type() → int`

[gltf_object_model_property.cpp, строка 89](../source/modules/cce0cef93f39d0.html#f3)

Модификаторы `const`

Перечисление результата `GLTFAccessor.GLTFAccessorType`

Тип аксессора GLTF, связанный с `object_model_type` этого свойства. См. `GLTFAccessor.accessor_type` для возможных значений и см. `GLTFObjectModelType` для того, чтобы понять как тип объектной модели сопоставляется с типами аксессора.

<a id="entry-6866d9dde8451f"></a>

### `has_json_pointers() → bool`

[gltf_object_model_property.cpp, строка 167](../source/modules/cce0cef93f39d0.html#f15)

Модификаторы `const`

Возвращает `true`, если `json_pointers` не пуст. Это используется во время экспорта, чтобы определить, может ли [GLTFObjectModelProperty](type-GLTFObjectModelProperty.md) обрабатывать преобразование свойства Godot в свойство объектной модели glTF.

<a id="entry-a44002b0ba3bba"></a>

### `has_node_paths() → bool`

[gltf_object_model_property.cpp, строка 147](../source/modules/cce0cef93f39d0.html#f10)

Модификаторы `const`

Возвращает `true`, если `node_paths` не пуст. Это используется во время импорта, чтобы определить, может ли [GLTFObjectModelProperty](type-GLTFObjectModelProperty.md) обрабатывать преобразование свойства модели объекта glTF в свойство Godot.

<a id="entry-a0dc46ff82166e"></a>

### `set_types(variant_type: int, obj_model_type: int) → void`

[gltf_object_model_property.cpp, строка 191](../source/modules/cce0cef93f39d0.html#f21)

Аргумент `variant_type` · Перечисление `Variant.Type`

Аргумент `obj_model_type` · Перечисление `GLTFObjectModelProperty.GLTFObjectModelType`

Устанавливает свойства `variant_type` и `object_model_type`. Это удобный метод для установки обоих свойств одновременно, поскольку они почти всегда известны в одно и то же время. Этот метод следует вызывать один раз. Повторный вызов с теми же значениями не даст никакого эффекта.

## Свойства

<a id="entry-a420adb864d1f5"></a>

### `gltf_to_godot_expression`

Тип `Expression` · Запись `set_gltf_to_godot_expression` · Чтение `get_gltf_to_godot_expression`

Если установлено, этот [Expression](type-Expression.md) будет использоваться для преобразования значения свойства из объектной модели glTF в значение, ожидаемое свойством Godot. Это полезно, когда объектная модель glTF использует другую систему единиц или когда данные необходимо преобразовать каким-либо образом. Если `null`, значение будет скопировано как есть.

<a id="entry-7f39faafa8076e"></a>

### `godot_to_gltf_expression`

Тип `Expression` · Запись `set_godot_to_gltf_expression` · Чтение `get_godot_to_gltf_expression`

Если установлено, это [Expression](type-Expression.md) будет использоваться для преобразования значения свойства из свойства Godot в значение, ожидаемое объектной моделью glTF. Это полезно, когда объектная модель glTF использует другую систему единиц или когда данные необходимо преобразовать каким-либо образом. Если `null`, значение будет скопировано как есть.

<a id="entry-4468b291852d42"></a>

### `json_pointers`

Тип `PackedStringArray[]` · Запись `set_json_pointers` · Чтение `get_json_pointers` · По умолчанию `[]`

Указатели JSON объектной модели glTF, используемые для идентификации свойства в объектной модели glTF. В большинстве случаев в этом массиве будет только один элемент, но в некоторых случаях может потребоваться несколько указателей. Элементы сами по себе являются массивами, которые представляют указатель JSON, разделенный на его компоненты.

<a id="entry-84c4dcd6f136d8"></a>

### `node_paths`

Тип `NodePath[]` · Запись `set_node_paths` · Чтение `get_node_paths` · По умолчанию `[]`

Массив [NodePath](type-NodePath.md), указывающий на свойство или несколько свойств в дереве сцены Godot. При импорте это будет установлено либо [GLTFDocument](type-GLTFDocument.md), либо классом [GLTFDocumentExtension](type-GLTFDocumentExtension.md). В простых случаях используйте `append_path_to_property`, чтобы добавить свойства в этот массив.
В большинстве случаев `node_paths` будет иметь только один элемент, но в некоторых случаях один указатель glTF JSON будет отображаться на несколько свойств Godot. Например, [GLTFCamera](type-GLTFCamera.md) или [GLTFLight](type-GLTFLight.md), используемые на нескольких узлах glTF, будут представлены несколькими узлами Godot.

<a id="entry-9741cc75091e55"></a>

### `object_model_type`

Тип `int` · Запись `set_object_model_type` · Чтение `get_object_model_type` · Перечисление `GLTFObjectModelProperty.GLTFObjectModelType` · По умолчанию `0`

Тип данных, хранящихся в файле glTF, как определено объектной моделью. Это надмножество доступных типов аксессоров, и определяет тип аксессора.

<a id="entry-4dcf345517ca87"></a>

### `variant_type`

Тип `int` · Запись `set_variant_type` · Чтение `get_variant_type` · Перечисление `Variant.Type` · По умолчанию `0`

Тип данных, хранящихся в свойстве Godot. Это тип свойства, на которое указывает `node_paths`.

## Константы и перечисления

<a id="entry-14d2566b6ed406"></a>

### `GLTF_OBJECT_MODEL_TYPE_UNKNOWN`

Значение `0` · Перечисление `GLTFObjectModelType`

Неизвестный или не установленный тип модели объекта. Если тип модели объекта установлен на это значение, реальный тип все еще необходимо определить.

<a id="entry-b90133c9b88e37"></a>

### `GLTF_OBJECT_MODEL_TYPE_BOOL`

Значение `1` · Перечисление `GLTFObjectModelType`

Тип модели объекта "bool". Представлен в glTF JSON как логическое значение и закодирован в [GLTFaccessor] как "SCALAR". При кодировании в accessor значение `0` равно `false`, а любое другое значение равно `true`.

<a id="entry-9d7a6ccb477c0c"></a>

### `GLTF_OBJECT_MODEL_TYPE_FLOAT`

Значение `2` · Перечисление `GLTFObjectModelType`

Тип модели объекта "float". Представлен в glTF JSON как число и закодирован в [GLTFaccessor] как "SCALAR".

<a id="entry-b7ddffa78019de"></a>

### `GLTF_OBJECT_MODEL_TYPE_FLOAT_ARRAY`

Значение `3` · Перечисление `GLTFObjectModelType`

Тип модели объекта "float[]". Представлен в glTF JSON как массив чисел и закодирован в [GLTFaccessor] как "SCALAR".

<a id="entry-962c1a4265b0c9"></a>

### `GLTF_OBJECT_MODEL_TYPE_FLOAT2`

Значение `4` · Перечисление `GLTFObjectModelType`

Тип модели объекта "float2". Представлен в glTF JSON как массив из двух чисел и закодирован в [GLTFaccessor] как "VEC2".

<a id="entry-fa855aa729dbb7"></a>

### `GLTF_OBJECT_MODEL_TYPE_FLOAT3`

Значение `5` · Перечисление `GLTFObjectModelType`

Тип модели объекта "float3". Представлен в glTF JSON как массив из трех чисел и закодирован в [GLTFaccessor] как "VEC3".

<a id="entry-93b6d91fb63d8d"></a>

### `GLTF_OBJECT_MODEL_TYPE_FLOAT4`

Значение `6` · Перечисление `GLTFObjectModelType`

Тип модели объекта "float4". Представлен в glTF JSON как массив из четырех чисел и закодирован в [GLTFaccessor] как "VEC4".

<a id="entry-5305a66dfafd70"></a>

### `GLTF_OBJECT_MODEL_TYPE_FLOAT2X2`

Значение `7` · Перечисление `GLTFObjectModelType`

Тип модели объекта "float2x2". Представлен в glTF JSON как массив из четырех чисел и закодирован в [GLTFaccessor] как "MAT2".

<a id="entry-a7f004df59d84e"></a>

### `GLTF_OBJECT_MODEL_TYPE_FLOAT3X3`

Значение `8` · Перечисление `GLTFObjectModelType`

Тип модели объекта "float3x3". Представлен в glTF JSON как массив из девяти чисел и закодирован в [GLTFaccessor] как "MAT3".

<a id="entry-ebb6007ee90394"></a>

### `GLTF_OBJECT_MODEL_TYPE_FLOAT4X4`

Значение `9` · Перечисление `GLTFObjectModelType`

Тип модели объекта "float4x4". Представлен в glTF JSON как массив из шестнадцати чисел и закодирован в [GLTFaccessor] как "MAT4".

<a id="entry-57b4c138d7bf1f"></a>

### `GLTF_OBJECT_MODEL_TYPE_INT`

Значение `10` · Перечисление `GLTFObjectModelType`

Тип модели объекта "int". Представлен в glTF JSON как число и закодирован в [GLTFaccessor] как "SCALAR". Диапазон значений ограничен целыми числами со знаком. Для `KHR_interactivity` поддерживаются только 32-битные целые числа.

## Дополнительные методы в дампе Windows

<a id="entry-3f9f6744156d4c"></a>

### `get_gltf_to_godot_expression() → Expression`

[gltf_object_model_property.cpp, строка 127](../source/modules/cce0cef93f39d0.html#f5)

Возвращает значение свойства `gltf_to_godot_expression`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b67262ab9fee68"></a>

### `set_gltf_to_godot_expression(gltf_to_godot_expr: Expression) → void`

[gltf_object_model_property.cpp, строка 131](../source/modules/cce0cef93f39d0.html#f6)

Записывает значение свойства `gltf_to_godot_expression`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-90fec061b312f3"></a>

### `get_godot_to_gltf_expression() → Expression`

[gltf_object_model_property.cpp, строка 135](../source/modules/cce0cef93f39d0.html#f7)

Возвращает значение свойства `godot_to_gltf_expression`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dc7fcfe76baff4"></a>

### `set_godot_to_gltf_expression(godot_to_gltf_expr: Expression) → void`

[gltf_object_model_property.cpp, строка 139](../source/modules/cce0cef93f39d0.html#f8)

Записывает значение свойства `godot_to_gltf_expression`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c7bccabbbfbeb7"></a>

### `get_node_paths() → typedarray::NodePath`

[gltf_object_model_property.cpp, строка 143](../source/modules/cce0cef93f39d0.html#f9)

Возвращает значение свойства `node_paths`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-81320c53d2452c"></a>

### `set_node_paths(node_paths: typedarray::NodePath) → void`

[gltf_object_model_property.cpp, строка 151](../source/modules/cce0cef93f39d0.html#f11)

Записывает значение свойства `node_paths`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-36a8320e55ba51"></a>

### `get_object_model_type() → enum::GLTFObjectModelProperty.GLTFObjectModelType`

[gltf_object_model_property.cpp, строка 155](../source/modules/cce0cef93f39d0.html#f12)

Возвращает значение свойства `object_model_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e7b34759cd3373"></a>

### `set_object_model_type(type: enum::GLTFObjectModelProperty.GLTFObjectModelType) → void`

[gltf_object_model_property.cpp, строка 159](../source/modules/cce0cef93f39d0.html#f13)

Записывает значение свойства `object_model_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-52d35c60abadb6"></a>

### `get_json_pointers() → typedarray::PackedStringArray`

[gltf_object_model_property.cpp, строка 163](../source/modules/cce0cef93f39d0.html#f14)

Возвращает значение свойства `json_pointers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-af2ea3394ced9c"></a>

### `set_json_pointers(json_pointers: typedarray::PackedStringArray) → void`

[gltf_object_model_property.cpp, строка 171](../source/modules/cce0cef93f39d0.html#f16)

Записывает значение свойства `json_pointers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6ed4178ddd6f1d"></a>

### `get_variant_type() → enum::Variant.Type`

[gltf_object_model_property.cpp, строка 183](../source/modules/cce0cef93f39d0.html#f19)

Возвращает значение свойства `variant_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7366aa7af0ed99"></a>

### `set_variant_type(variant_type: enum::Variant.Type) → void`

[gltf_object_model_property.cpp, строка 187](../source/modules/cce0cef93f39d0.html#f20)

Записывает значение свойства `variant_type`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/structures/gltf_object_model_property.cpp](../source/modules/cce0cef93f39d0.html)
