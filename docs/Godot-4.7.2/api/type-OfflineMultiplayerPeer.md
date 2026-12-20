# OfflineMultiplayerPeer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [MultiplayerPeer](type-MultiplayerPeer.md) → [PacketPeer](type-PacketPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/multiplayer/doc_classes/OfflineMultiplayerPeer.xml)

[MultiplayerPeer](type-MultiplayerPeer.md), который всегда подключен и действует как сервер.

Это `MultiplayerAPI.multiplayer_peer` по умолчанию для `Node.multiplayer`. Он имитирует поведение сервера без подключенных пиров.
Это означает, что [SceneTree](type-SceneTree.md) будет действовать как многопользовательский по умолчанию. Вызовы `MultiplayerAPI.is_server` вернут `true`, а вызовы `MultiplayerAPI.get_unique_id` вернут `MultiplayerPeer.TARGET_PEER_SERVER`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/multiplayer/scene_multiplayer.h](../source/modules/130bcd6baed6c1.html)
