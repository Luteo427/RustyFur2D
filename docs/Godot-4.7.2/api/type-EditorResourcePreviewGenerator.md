# EditorResourcePreviewGenerator

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorResourcePreviewGenerator.xml)

Пользовательский генератор превью.

Пользовательский код для создания предпросмотров. Проверьте `EditorSettings.filesystem/file_dialog/thumbnail_size`, чтобы найти подходящий размер для создания предпросмотров.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-140c4c834f12dc"></a>

### `_can_generate_small_preview() → bool`

Модификаторы `virtual const`

Если эта функция возвращает `true`, генератор также вызовет `_generate` или `_generate_from_path` для небольших предпросмотров.
По умолчанию он возвращает `false`.

<a id="entry-47036048e088b1"></a>

### `_generate(resource: Resource, size: Vector2i, metadata: Dictionary) → Texture2D`

Модификаторы `virtual required const`

Сгенерировать предварительный просмотр из заданного ресурса с указанным размером. Это всегда должно быть реализовано.
Возврат `null` — это нормальный способ потерпеть неудачу и позволить другому генератору позаботиться об этом.
Необходимо соблюдать осторожность, поскольку эта функция всегда вызывается из потока (не основного потока).
Словарь `metadata` можно изменить для хранения метаданных, специфичных для файла, которые можно использовать в `EditorResourceTooltipPlugin._make_tooltip_for_path` (например, размер изображения, длина выборки и т. д.).

<a id="entry-42fddbf5af2e16"></a>

### `_generate_from_path(path: String, size: Vector2i, metadata: Dictionary) → Texture2D`

Модификаторы `virtual const`

Сгенерировать предварительный просмотр непосредственно из пути с указанным размером. Реализация этого необязательна, так как код по умолчанию загрузит и вызовет `_generate`.
Возврат `null` — это нормальный способ потерпеть неудачу и позволить другому генератору позаботиться об этом.
Необходимо соблюдать осторожность, поскольку эта функция всегда вызывается из потока (не основного потока).
Словарь `metadata` можно изменить для хранения метаданных, специфичных для файла, которые можно использовать в `EditorResourceTooltipPlugin._make_tooltip_for_path` (например, размер изображения, длина выборки и т. д.).

<a id="entry-f6786c7870ccf1"></a>

### `_generate_small_preview_automatically() → bool`

Модификаторы `virtual const`

Если эта функция возвращает `true`, генератор автоматически сгенерирует небольшие превью из обычной текстуры превью, сгенерированной методами `_generate` или `_generate_from_path`.
По умолчанию он возвращает `false`.

<a id="entry-93203c0b8c61b2"></a>

### `_handles(type: String) → bool`

Модификаторы `virtual required const`

Возвращает `true`, если ваш генератор поддерживает ресурс типа `type`.

<a id="entry-1c2a2356b2ef2a"></a>

### `request_draw_and_wait(viewport: RID) → void`

[editor_resource_preview.cpp, строка 126](../source/editor/27032d715cc8d3.html#f8)

Модификаторы `const`

Вызовите метод из `_generate`, чтобы запросить у сервера рендеринга отрисовку в `viewport`.

## Реализация в исходниках

- [editor/inspector/editor_resource_preview.cpp](../source/editor/27032d715cc8d3.html)
- [editor/inspector/editor_resource_preview.h](../source/editor/63922592a5199d.html)
