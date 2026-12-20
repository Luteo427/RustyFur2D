# ExternalTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ExternalTexture.xml)

Текстура, отображающая содержимое внешнего буфера.

Отображает содержимое внешнего буфера, предоставленного платформой.
Требуется расширение [OES_EGL_image_external](https://registry.khronos.org/OpenGL/extensions/OES/OES_EGL_image_external.txt) (OpenGL) или расширение [VK_ANDROID_external_memory_android_hardware_buffer](https://registry.khronos.org/vulkan/specs/1.1-extensions/html/vkspec.html#VK_ANDROID_external_memory_android_hardware_buffer) (Vulkan).
**Примечание:** В настоящее время поддерживается только в сборках Android.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-3336dff654b935"></a>

### `get_external_texture_id() → int`

[external_texture.cpp, строка 44](../source/scene/7f105616c9ad9e.html#f1)

Модификаторы `const`

Возвращает внешний идентификатор текстуры.
В зависимости от вашего варианта использования вам может потребоваться передать это API платформы, например, при создании `android.graphics.SurfaceTexture` на Android.

<a id="entry-edf7e8f2c283c5"></a>

### `set_external_buffer_id(external_buffer_id: int) → void`

[external_texture.cpp, строка 62](../source/scene/7f105616c9ad9e.html#f4)

Устанавливает идентификатор внешнего буфера.
В зависимости от вашего варианта использования вам может потребоваться вызвать его с данными, полученными от API платформы, например, `SurfaceTexture.getHardwareBuffer()` на Android.

## Свойства

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для ExternalTexture.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector2(256, 256)`

Внешний размер текстуры.

## Дополнительные методы в дампе Windows

<a id="entry-cd9b5d090621dc"></a>

### `set_size(size: Vector2) → void`

[external_texture.cpp, строка 49](../source/scene/7f105616c9ad9e.html#f2)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/external_texture.cpp](../source/scene/7f105616c9ad9e.html)
