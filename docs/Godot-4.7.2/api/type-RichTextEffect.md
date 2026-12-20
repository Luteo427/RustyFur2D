# RichTextEffect

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RichTextEffect.xml)

Пользовательский эффект для [RichTextLabel](type-RichTextLabel.md).

Пользовательский эффект для [RichTextLabel](type-RichTextLabel.md), который можно загрузить в инспекторе [RichTextLabel](type-RichTextLabel.md) или с помощью `RichTextLabel.install_effect`.
**Примечание:** Чтобы [RichTextEffect](type-RichTextEffect.md) можно было использовать, тег BBCode должен быть определен как переменная-член с именем `bbcode` в скрипте.



```gdscript
# RichTextEffect можно будет использовать следующим образом: `[example]Some text[/example]`
var bbcode = "example"
```




```csharp
// RichTextEffect можно будет использовать следующим образом: `[example]Some text[/example]`
string bbcode = "example";
```



**Примечание:** Как только [RichTextLabel](type-RichTextLabel.md) содержит хотя бы один [RichTextEffect](type-RichTextEffect.md), он будет непрерывно обрабатывать эффект, если проект не будет приостановлен. Это может негативно повлиять на срок службы батареи (П.П.-?чего?).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [BBCode in RichTextLabel](../manual/tutorials/ui/bbcode_in_richtextlabel.html)

## Методы

<a id="entry-21fe745b562d9e"></a>

### `_process_custom_fx(char_fx: CharFXTransform) → bool`

Модификаторы `virtual const`

Переопределите этот метод для изменения свойств в `char_fx`. Метод должен возвращать `true`, если символ может быть успешно преобразован. Если метод возвращает `false`, он пропустит преобразование, чтобы избежать отображения сломанного текста.

## Реализация в исходниках

- [scene/gui/rich_text_effect.cpp](../source/scene/911d2bc5f6cc93.html)
