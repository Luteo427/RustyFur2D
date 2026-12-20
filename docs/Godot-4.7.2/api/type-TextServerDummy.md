# TextServerDummy

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [TextServerExtension](type-TextServerExtension.md) → [TextServer](type-TextServer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TextServerDummy.xml)

Фиктивный текстовый сервер, который не может отображать текст или управлять шрифтами.

Фиктивный интерфейс [TextServer](type-TextServer.md), который ничего не делает. Полезен для освобождения памяти, когда рендеринг текста не нужен, так как текстовые серверы ресурсоемки. Его также можно использовать для сравнения производительности в сложных графических интерфейсах, чтобы проверить влияние рендеринга текста. 
Фиктивный текстовый сервер всегда доступен в начале проекта. Вот как получить к нему доступ:


```
var dummy_text_server = TextServerManager.find_interface("Dummy")
if dummy_text_server != null:
	TextServerManager.set_primary_interface(dummy_text_server)
	# If the other text servers are unneeded, they can be removed:
	for i in TextServerManager.get_interface_count():
		var text_server = TextServerManager.get_interface(i)
		if text_server != dummy_text_server:
			TextServerManager.remove_interface(text_server)
```


Аргумент командной строки `--text-driver Dummy` (с учетом регистра) можно использовать для принудительного использования «Dummy» [TextServer](type-TextServer.md) в любом проекте.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [servers/text/text_server_dummy.h](../source/servers/05a999c5194b8b.html)
