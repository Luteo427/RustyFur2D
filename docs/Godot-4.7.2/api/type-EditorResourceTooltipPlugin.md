# EditorResourceTooltipPlugin

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorResourceTooltipPlugin.xml)

Плагин, который расширяет подсказки для обрабатываемого типа ресурса.

Плагины подсказок ресурсов используются [FileSystemDock](type-FileSystemDock.md) для создания настраиваемых подсказок для определенных ресурсов. Например, подсказка для [Texture2D](type-Texture2D.md) отображает увеличенный предварительный просмотр и размеры текстуры.
Плагин должен быть сначала зарегистрирован с помощью `FileSystemDock.add_resource_tooltip_plugin`. Когда пользователь наводит курсор на ресурс в доке файловой системы, который обрабатывается плагином, вызывается `_make_tooltip_for_path` для создания подсказки. Он работает аналогично `Control._make_custom_tooltip`.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-93203c0b8c61b2"></a>

### `_handles(type: String) → bool`

Модификаторы `virtual const`

Верните `true`, если плагин будет обрабатывать заданный [Resource](type-Resource.md) `type`.

<a id="entry-7683dfc9be478e"></a>

### `_make_tooltip_for_path(path: String, metadata: Dictionary, base: Control) → Control`

Модификаторы `virtual const`

Создайте и верните подсказку, которая будет отображаться, когда пользователь наводит курсор на ресурс под указанным `path` в доке файловой системы. 
Словарь `metadata` предоставляется генератором предварительного просмотра (см. `EditorResourcePreviewGenerator._generate`).
`base` — это базовая подсказка по умолчанию, которая представляет собой [VBoxContainer](type-VBoxContainer.md) с метками имени файла, типа и размера. Если другой плагин обработал тот же тип файла, `base` будет выведено из предыдущего плагина. Для достижения наилучшего результата убедитесь, что базовая подсказка является частью возвращаемого [Control](type-Control.md).
**Примечание:** Не рекомендуется использовать `ResourceLoader.load`, особенно с тяжелыми ресурсами, такими как модели или текстуры, поскольку это приведет к тому, что редактор перестанет реагировать при создании подсказки. Вы можете использовать `request_thumbnail`, если хотите отобразить предварительный просмотр в подсказке.
**Примечание:** Если вы решили отказаться от `base`, обязательно вызовите `Node.queue_free`, поскольку он не освобождается автоматически.


```
func _make_tooltip_for_path(path, metadata, base):
	var t_rect = TextureRect.new()
	request_thumbnail(path, t_rect)
	base.add_child(t_rect) # TextureRect появится в нижней части подсказки.
	return base
```

<a id="entry-403c26e2e04c64"></a>

### `request_thumbnail(path: String, control: TextureRect) → void`

[editor_resource_tooltip_plugins.cpp, строка 100](../source/editor/a590348164bbad.html#f3)

Модификаторы `const`

Запрашивает миниатюру для указанного [TextureRect](type-TextureRect.md). Миниатюра создается асинхронно [EditorResourcePreview](type-EditorResourcePreview.md) и автоматически устанавливается, когда доступна.

## Реализация в исходниках

- [editor/inspector/editor_resource_tooltip_plugins.cpp](../source/editor/a590348164bbad.html)
