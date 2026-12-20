# EditorResourcePreview

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorResourcePreview.xml)

Узел, используемый для создания предварительных просмотров ресурсов или файлов.

Этот узел используется для генерации предпросмотров ресурсов или файлов.
**Примечание:** Этот класс не следует создавать напрямую. Вместо этого обратитесь к синглтону с помощью `EditorInterface.get_resource_previewer`.

editor · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-7e5128f2b9f669"></a>

### `add_preview_generator(generator: EditorResourcePreviewGenerator) → void`

[editor_resource_preview.cpp, строка 531](../source/editor/27032d715cc8d3.html#f27)

Создайте собственный, настраиваемый генератор предварительного просмотра.

<a id="entry-e4e213d8e95b2f"></a>

### `check_for_invalidation(path: String) → void`

[editor_resource_preview.cpp, строка 561](../source/editor/27032d715cc8d3.html#f32)

Проверьте, изменился ли ресурс. Если это так, он будет признан недействительным и будет подан соответствующий сигнал.

<a id="entry-84428aa0632372"></a>

### `queue_edited_resource_preview(resource: Resource, receiver: Object, receiver_func: StringName, userdata: Variant) → void`

[editor_resource_preview.cpp, строка 478](../source/editor/27032d715cc8d3.html#f24)

Поставьте в очередь редактируемый `resource` для предварительного просмотра. После того, как предварительный просмотр будет готов, будет вызван `receiveer` `receiveer`. `receiveer_func` должен принимать следующие четыре аргумента: [String](type-String.md) path, [Texture2D](type-Texture2D.md) preview, [Texture2D](type-Texture2D.md) thumbnail_preview, [Variant](type-Variant.md) userdata. `userdata` может быть любым и будет возвращен при вызове `receiveer_func`.
**Примечание:** Если не удалось создать предварительный просмотр, `receiveer_func` все равно будет вызван, но предварительный просмотр будет `null`.

<a id="entry-29a7a15a1886ab"></a>

### `queue_resource_preview(path: String, receiver: Object, receiver_func: StringName, userdata: Variant) → void`

[editor_resource_preview.cpp, строка 511](../source/editor/27032d715cc8d3.html#f26)

Поставьте в очередь файл ресурсов, расположенный в `path`, для предварительного просмотра. После того, как предварительный просмотр будет готов, будет вызван `receiveer` `receiveer_func`. `receiveer_func` должен принимать следующие четыре аргумента: [String](type-String.md) path, [Texture2D](type-Texture2D.md) preview, [Texture2D](type-Texture2D.md) thumbnail_preview, [Variant](type-Variant.md) userdata. `userdata` может быть любым и будет возвращен при вызове `receiveer_func`.
**Примечание:** Если предварительный просмотр создать не удалось, `receiveer_func` все равно будет вызван, но предварительный просмотр будет `null`.

<a id="entry-72b89f48ac3dee"></a>

### `remove_preview_generator(generator: EditorResourcePreviewGenerator) → void`

[editor_resource_preview.cpp, строка 535](../source/editor/27032d715cc8d3.html#f28)

Удаляет пользовательский генератор предварительного просмотра.

## Сигналы

<a id="entry-b6fa23e54e5420"></a>

### `preview_invalidated(path: String)`

Выдается, если предварительный просмотр был признан недействительным (изменен). `path` соответствует пути к предварительному просмотру.

## Реализация в исходниках

- [editor/inspector/editor_resource_preview.cpp](../source/editor/27032d715cc8d3.html)
